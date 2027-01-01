// SPDX-License-Identifier: GPL-3.0-or-later

//! The entry points of the fuzz targets in `fuzz/`.
//!
//! A fuzz target feeds a parser arbitrary bytes, again and again, and
//! reports any input that makes it panic, run without end or allocate past
//! the fuzzer's memory limit. Each function here reads its input as a
//! caller would, so that one call reaches the whole of a reader, and the
//! fuzz target is a single line.
//!
//! The module is compiled only with `--cfg fuzzing`, which cargo-fuzz sets:
//! normal builds and the documentation never see it, and it is not part of
//! the API. The file still ships in the package, because cargo-fuzz sets
//! that flag for every crate it builds: a project that fuzzes its own code
//! compiles this module in its copy of raw-files too.

use std::io::{Cursor, Read, Seek};

use crate::containers::boxes;
use crate::containers::jpeg::{mpf, probe, segments};
use crate::containers::photoshop;
use crate::containers::tiff::{FieldType, First, Held, Ifd, Rule, Text, Tree, walk, walk_file};
use crate::datetime::DateTime;
use crate::entries::{Entries, Entry, Value};
use crate::file_box::{self, BoxType, FileBox};
use crate::formats::BRANDS;
use crate::formats::dng::opcode_lists;
use crate::formats::raw_decoder::lossless_jpeg::HighestCategory;
use crate::formats::raw_decoder::lossless_jpeg::rows::{Buffers, Rows};
use crate::formats::raw_decoder::strips::Strip;
use crate::geometry::{Point, Rectangle, Size};
use crate::iim::{Iim, IimDataset};
use crate::io::Source;
use crate::iptc_core::IptcCore;
use crate::limits::Limits;
use crate::metadata::Metadata;
use crate::metadata::camera_settings::dynamic_range_optimization::DynamicRangeOptimization;
use crate::metadata::camera_settings::high_dynamic_range::{
    AutoHdrExposureDifference, HdrExposureDifferential, HighDynamicRange,
};
use crate::metadata::camera_settings::lens_corrections::{
    ChromaticAberrationCorrection, DistortionCorrection, VignettingCorrection,
};
use crate::metadata::camera_settings::picture_style::{
    PictureControlValue, PictureStyle, SonyPictureStyle,
};
use crate::metadata::camera_settings::scene::Scene;
use crate::metadata::exposure::SubjectDistance;
use crate::metadata::focus::{Focus, FocusLayout, FocusPoints, PlacedFocusLayout};
use crate::metadata::location::Location;
use crate::options::Options;
use crate::orientation::Orientation;
use crate::rational::{Rational, SignedRational};
use crate::raw_frame::RawFrame;
use crate::raw_image::RawImage;
use crate::raw_image::black_levels::BlackLevels;
use crate::raw_image::cfa_pattern::{CfaColor, CfaPattern};
use crate::raw_image::linear_raw::LinearRaw;
use crate::raw_image::monochrome::Monochrome;
use crate::raw_image::mosaic::Mosaic;
use crate::raw_image::opcode_list::Opcode;
use crate::raw_image::opcode_parameters::{OpcodeArea, OpcodeParameters};
use crate::raw_image::plane::Plane;
use crate::raw_image::raw_damage::RawDamage;
use crate::raw_image::samples::Samples;
use crate::raw_image::white_balance_gains::WhiteBalanceGains;
use crate::raw_image::ycbcr::{ChromaSubsampling, YCbCr};
use crate::xmp::{Xmp, XmpForm, XmpProperty, XmpValue};

/// The cap on a decoded raw image that the targets open files under, 64 MiB,
/// well below the 256 MiB at which the fuzzer takes one allocation for a
/// finding. The default cap is above it.
const RAW_IMAGE_CAP: u64 = 64 * 1024 * 1024;

/// The limits the targets open a camera file under: the defaults, but for
/// [`RAW_IMAGE_CAP`].
fn limits() -> Limits {
    Limits::default().with_max_raw_image_bytes(RAW_IMAGE_CAP)
}

/// The numbers a fuzz target takes from its input, one after the other.
/// Past the end of the input, every number is zero.
struct Numbers<'a>(&'a [u8]);

impl Numbers<'_> {
    /// The next `N` bytes.
    fn bytes<const N: usize>(&mut self) -> [u8; N] {
        let mut bytes = [0; N];
        let (taken, rest) = self.0.split_at(N.min(self.0.len()));
        bytes[..taken.len()].copy_from_slice(taken);
        self.0 = rest;
        bytes
    }

    /// A number from 0 to `largest`.
    fn up_to(&mut self, largest: u8) -> u8 {
        let [byte] = self.bytes();
        byte % (largest + 1)
    }

    /// A number of 32 bits.
    fn wide(&mut self) -> u32 {
        u32::from_le_bytes(self.bytes())
    }

    /// Any floating-point number, a NaN and the infinities among them.
    fn float(&mut self) -> f32 {
        f32::from_le_bytes(self.bytes())
    }

    /// A size whose sides are each 0 to `largest`.
    fn size(&mut self, largest: u8) -> Size {
        Size {
            width: self.up_to(largest).into(),
            height: self.up_to(largest).into(),
        }
    }

    /// How many values to give a grid of `size`: most often as many as it
    /// has places, and else one more.
    fn count(&mut self, size: Size) -> usize {
        size.area() as usize + usize::from(self.up_to(15) == 15)
    }

    /// The samples of a grid of `size`, each most often below 2 to the
    /// power of `bit_depth`.
    fn samples(&mut self, size: Size, bit_depth: u32) -> Samples {
        let count = self.count(size);
        let shift = if self.up_to(15) == 15 {
            0
        } else {
            16_u32.saturating_sub(bit_depth)
        };
        let sample = |_| u16::from_le_bytes(self.bytes()) >> shift.min(15);
        Samples::U16((0..count).map(sample).collect())
    }

    /// A color of a color filter array.
    fn color(&mut self) -> CfaColor {
        match self.up_to(5) {
            0 => CfaColor::Red,
            1 => CfaColor::Green,
            2 => CfaColor::Blue,
            3 => CfaColor::Cyan,
            4 => CfaColor::Magenta,
            _ => CfaColor::Yellow,
        }
    }

    /// A tile of colors, when the numbers make one.
    fn pattern(&mut self) -> Option<CfaPattern> {
        let size = self.size(7);
        let colors: Vec<CfaColor> = (0..self.count(size)).map(|_| self.color()).collect();
        let pattern = CfaPattern::new(size, &colors).ok()?;
        let _ = pattern.color_at(self.wide(), self.wide());
        let _ = format!("{pattern} {pattern:?}");
        Some(pattern)
    }

    /// A tile of levels, when the numbers make one.
    fn levels(&mut self) -> Option<BlackLevels> {
        let size = self.size(7);
        let levels: Vec<f32> = (0..self.count(size)).map(|_| self.float()).collect();
        let levels = BlackLevels::new(size, &levels).ok()?;
        let level = levels.level_at(self.wide(), self.wide());
        assert!(level.is_finite() && level >= 0.0);
        // As many as the widest grid has columns, or a few more.
        let mut deltas = || -> Vec<f32> {
            let count = self.up_to(20);
            (0..count).map(|_| self.float()).collect()
        };
        let (columns, rows) = (deltas(), deltas());
        let levels = levels
            .clone()
            .with_column_deltas(&columns)
            .unwrap_or(levels);
        let levels = levels.clone().with_row_deltas(&rows).unwrap_or(levels);
        assert!(levels.level_at(self.wide(), self.wide()).is_finite());
        let _ = format!("{levels:?}");
        Some(levels)
    }

    /// The gains of up to seven colors, those that are refused left out.
    fn gains(&mut self) -> WhiteBalanceGains {
        (0..self.up_to(7)).fold(WhiteBalanceGains::default(), |gains, _| {
            let color = self.color();
            gains.with_gain(color, self.float()).unwrap_or(gains)
        })
    }

    /// A rectangle of small numbers, or of any.
    fn rectangle(&mut self) -> Rectangle {
        let any = self.up_to(15) == 15;
        let mut side = || {
            if any {
                self.wide()
            } else {
                self.up_to(16).into()
            }
        };
        Rectangle {
            top_left: Point {
                x: side(),
                y: side(),
            },
            size: Size {
                width: side(),
                height: side(),
            },
        }
    }

    /// Damage to a few samples, or to any number of them.
    fn damage(&mut self) -> Option<RawDamage> {
        let any = self.up_to(15) == 15;
        let mut number = || {
            if any {
                u64::from_le_bytes(self.bytes())
            } else {
                self.up_to(200).into()
            }
        };
        let damage = RawDamage::new(number(), number()).ok()?;
        Some(damage.with_offset(number()))
    }

    /// A mosaic, when the numbers make one, with each value it accepts.
    fn mosaic(&mut self) -> Option<Mosaic> {
        let pattern = self.pattern()?;
        let (size, bit_depth) = (self.size(16), self.up_to(17).into());
        let samples = self.samples(size, bit_depth);
        let mut mosaic = Mosaic::new(size, samples, bit_depth, pattern.clone()).ok()?;
        let samples = mosaic.samples().as_u16().unwrap_or_default();
        assert_eq!(samples.len() as u64, size.area());
        assert!(
            samples
                .iter()
                .all(|&sample| u32::from(sample) >> bit_depth == 0)
        );
        // A refused value leaves the mosaic as it was, so the next one is
        // set on it either way.
        if let Some(levels) = self.levels() {
            mosaic.set_black_levels(levels.clone());
            mosaic.set_recorded_black_levels(levels);
        }
        let (white, recorded) = (self.float(), self.float());
        let set = mosaic.set_white_level(white).is_ok();
        assert_eq!(mosaic.white_level(), set.then_some(white));
        let set = mosaic.set_recorded_white_level(recorded).is_ok();
        assert_eq!(mosaic.recorded_white_level(), set.then_some(recorded));
        let gains = self.gains();
        let set = mosaic.set_white_balance_gains(gains).is_ok();
        assert_eq!(mosaic.white_balance_gains(), set.then_some(gains));
        if let Some(gains) = mosaic.white_balance_gains() {
            assert!(
                pattern
                    .colors()
                    .iter()
                    .all(|&color| gains.gain(color).is_some())
            );
        }
        let area = self.rectangle();
        let set = mosaic.set_active_area(area).is_ok();
        assert_eq!(mosaic.active_area(), set.then_some(area));
        let crop = self.rectangle();
        let set = mosaic.set_default_crop(crop).is_ok();
        assert_eq!(mosaic.default_crop(), set.then_some(crop));
        if let Some(damage) = self.damage() {
            let set = mosaic.set_damage(damage).is_ok();
            assert_eq!(mosaic.damage().is_some(), set);
        }
        let _ = (mosaic.black_levels(), mosaic.recorded_black_levels());
        let _ = (mosaic.white_level(), mosaic.recorded_white_level());
        assert_eq!(
            (mosaic.bit_depth(), mosaic.pattern()),
            (bit_depth, &pattern)
        );
        check_damage(mosaic.damage(), size.area());
        let samples = mosaic.samples().clone();
        assert_eq!(mosaic.clone().into_samples(), samples);
        check_balanced(&mosaic, &gains, &limits());
        Some(mosaic)
    }

    /// An image with every color at each pixel, when the numbers make one, with
    /// each value it accepts.
    fn linear_raw(&mut self) -> Option<LinearRaw> {
        let colors: Vec<CfaColor> = (0..self.up_to(5)).map(|_| self.color()).collect();
        let (size, bit_depth) = (self.size(8), self.up_to(17).into());
        let wide = Size {
            width: size.width * colors.len() as u32,
            ..size
        };
        let samples = self.samples(wide, bit_depth);
        let mut image = LinearRaw::new(size, samples, bit_depth, &colors).ok()?;
        assert!((1..=4).contains(&colors.len()));
        assert_eq!(image.samples().len() as u64, wide.area());
        let levels: Vec<BlackLevels> = (0..self.up_to(4)).filter_map(|_| self.levels()).collect();
        let set = image.set_black_levels(levels.clone()).is_ok();
        assert_eq!(image.black_levels(), set.then_some(&levels[..]));
        let set = image.set_recorded_black_levels(levels.clone()).is_ok();
        assert_eq!(image.recorded_black_levels(), set.then_some(&levels[..]));
        let white: Vec<f32> = (0..self.up_to(4)).map(|_| self.float()).collect();
        let set = image.set_white_levels(&white).is_ok();
        assert_eq!(image.white_levels(), set.then_some(&white[..]));
        let set = image.set_recorded_white_levels(&white).is_ok();
        assert_eq!(image.recorded_white_levels(), set.then_some(&white[..]));
        let gains = self.gains();
        let set = image.set_white_balance_gains(gains).is_ok();
        assert_eq!(image.white_balance_gains(), set.then_some(gains));
        let area = self.rectangle();
        let set = image.set_active_area(area).is_ok();
        assert_eq!(image.active_area(), set.then_some(area));
        let crop = self.rectangle();
        let set = image.set_default_crop(crop).is_ok();
        assert_eq!(image.default_crop(), set.then_some(crop));
        if let Some(damage) = self.damage() {
            let set = image.set_damage(damage).is_ok();
            assert_eq!(image.damage().is_some(), set);
        }
        check_damage(image.damage(), wide.area());
        assert_eq!(
            (image.bit_depth(), image.colors()),
            (bit_depth, &colors[..])
        );
        let samples = image.samples().clone();
        assert_eq!(image.clone().into_samples(), samples);
        Some(image)
    }

    /// An image with no color filter, when the numbers make one, with each
    /// value it accepts.
    fn monochrome(&mut self) -> Option<Monochrome> {
        let (size, bit_depth) = (self.size(16), self.up_to(17).into());
        let samples = self.samples(size, bit_depth);
        let mut image = Monochrome::new(size, samples, bit_depth).ok()?;
        assert_eq!(image.samples().len() as u64, size.area());
        if let Some(levels) = self.levels() {
            image.set_black_levels(levels.clone());
            image.set_recorded_black_levels(levels);
        }
        let (white, recorded) = (self.float(), self.float());
        let set = image.set_white_level(white).is_ok();
        assert_eq!(image.white_level(), set.then_some(white));
        let set = image.set_recorded_white_level(recorded).is_ok();
        assert_eq!(image.recorded_white_level(), set.then_some(recorded));
        let area = self.rectangle();
        let set = image.set_active_area(area).is_ok();
        assert_eq!(image.active_area(), set.then_some(area));
        let crop = self.rectangle();
        let set = image.set_default_crop(crop).is_ok();
        assert_eq!(image.default_crop(), set.then_some(crop));
        if let Some(damage) = self.damage() {
            let set = image.set_damage(damage).is_ok();
            assert_eq!(image.damage().is_some(), set);
        }
        check_damage(image.damage(), size.area());
        assert_eq!(image.black_levels(), image.recorded_black_levels());
        let samples = image.samples().clone();
        assert_eq!(image.clone().into_samples(), samples);
        Some(image)
    }

    /// A YCbCr image, when the numbers make one, with each value it accepts.
    fn ycbcr(&mut self) -> Option<YCbCr> {
        let subsampling = match self.up_to(1) {
            0 => ChromaSubsampling::HalfWidth,
            _ => ChromaSubsampling::HalfWidthAndHeight,
        };
        let bit_depth = self.up_to(17).into();
        let mut plane = |size| Plane::new(size, self.samples(size, bit_depth)).ok();
        let [luma, blue, red] = {
            let chroma = Size {
                width: 3,
                height: 2,
            };
            let rows = if subsampling == ChromaSubsampling::HalfWidth {
                2
            } else {
                4
            };
            [
                plane(Size {
                    width: 6,
                    height: rows,
                })?,
                plane(chroma)?,
                plane(chroma)?,
            ]
        };
        let mut image = YCbCr::new(luma, blue, red, subsampling, bit_depth).ok()?;
        let crop = self.rectangle();
        let set = image.set_default_crop(crop).is_ok();
        assert_eq!(image.default_crop(), set.then_some(crop));
        if let Some(damage) = self.damage() {
            let set = image.set_damage(damage).is_ok();
            assert_eq!(image.damage().is_some(), set);
        }
        let zero = self.float();
        let set = image.set_chroma_zero(zero).is_ok();
        assert_eq!(image.chroma_zero(), set.then_some(zero));
        assert!(
            image
                .chroma_zero()
                .is_none_or(|zero| zero.is_finite() && zero >= 0.0)
        );
        assert_eq!(image.subsampling(), subsampling);
        let planes = [image.luma(), image.chroma_blue(), image.chroma_red()];
        for plane in planes {
            let samples = plane.samples().as_u16().unwrap_or_default();
            assert_eq!(samples.len() as u64, plane.size().area());
            let largest = samples.iter().copied().max().unwrap_or_default();
            assert!(u32::from(largest) >> image.bit_depth() == 0);
        }
        let held = planes.map(|plane| plane.size().area()).iter().sum();
        check_damage(image.damage(), held);
        assert_eq!(image.clone().into_planes().each_ref(), planes);
        Some(image)
    }
}

/// Balances `mosaic` with `white`, and checks the result, or that it was
/// refused, against what [`Mosaic::balanced`] promises.
fn check_balanced(mosaic: &Mosaic, white: &WhiteBalanceGains, limits: &Limits) {
    let colors = mosaic.pattern();
    let allowed = mosaic
        .black_levels()
        .zip(mosaic.white_level())
        .is_some_and(|(black, white)| {
            let Size { width, height } = mosaic.size();
            (0..height).all(|y| (0..width).all(|x| black.level_at(x, y) < white))
        })
        && colors
            .colors()
            .iter()
            .all(|&color| white.gain(color).is_some())
        && mosaic.size().area() * 4 <= limits.max_raw_image_bytes();
    let balanced = mosaic.balanced(white, limits);
    assert_eq!(balanced.is_ok(), allowed);
    let Ok(balanced) = balanced else {
        return;
    };
    assert_eq!(
        (balanced.size(), balanced.pattern(), balanced.default_crop()),
        (mosaic.size(), colors, mosaic.default_crop())
    );
    assert_eq!(balanced.layout(), mosaic.layout());
    assert_eq!(balanced.active_area(), mosaic.active_area());
    assert_eq!(balanced.damage(), mosaic.damage());
    for &color in colors.colors() {
        assert_eq!(balanced.clip_point(color), white.gain(color));
    }
    assert_eq!(balanced.samples().len() as u64, mosaic.size().area());
    assert!(balanced.samples().iter().all(|sample| !sample.is_nan()));
    let _ = format!("{balanced:?}");
}

/// Checks that `damage` is to some sample, and to no more than the `held`
/// ones of its image.
fn check_damage(damage: Option<&RawDamage>, held: u64) {
    if let Some(damage) = damage {
        let damaged = damage.out_of_range_samples() + damage.missing_samples();
        assert!(damaged > 0 && damaged <= held);
        let _ = damage.offset();
    }
}

/// Builds the values of a raw image from the numbers `data` holds, as a
/// program builds them without a file: a mosaic, with its pattern, levels,
/// gains, crop and damage, or an image of another kind. Then it reads every getter of
/// what was accepted, and checks it against the main rules of the docs.
///
/// Whatever `data` holds, this must return, never panic, and do so in
/// bounded time and memory. What it builds is thrown away: a refusal is an
/// expected outcome for arbitrary numbers.
pub fn raw_image_values(data: &[u8]) {
    let mut numbers = Numbers(data);
    let image = match numbers.up_to(3) {
        0 => numbers.mosaic().map(RawImage::Mosaic),
        1 => numbers.ycbcr().map(RawImage::YCbCr),
        2 => numbers.linear_raw().map(RawImage::LinearRaw),
        _ => numbers.monochrome().map(RawImage::Monochrome),
    };
    let Some(image) = image else {
        return;
    };
    if let Some(crop) = image.default_crop() {
        assert!(crop.top_left.x + crop.size.width <= image.size().width);
        assert!(crop.top_left.y + crop.size.height <= image.size().height);
        let _ = crop.to_string();
    }
    let _ = image.damage();
    let _ = format!("{image:?}");
}

/// Opens `data` as a camera file and decodes its raw data, as a caller would,
/// under [`limits`]. Then it checks the image against what
/// [`CameraFile::read_raw_image`](crate::CameraFile::read_raw_image) and the
/// image's own docs promise: its size is the metadata's, every sample is in
/// its depth, the picture lies in the grid, and the samples take no more
/// than the cap.
///
/// Whatever `data` holds, this must return, never panic, and do so in
/// bounded time and memory. An error is an expected outcome for arbitrary
/// bytes.
pub fn raw_image(data: &[u8]) {
    let Ok(file) = Options::new().with_limits(limits()).from_bytes(data) else {
        return;
    };
    let first = file.raw_frames().first();
    assert_eq!(first.map(RawFrame::size), file.metadata().raw_size());
    // A file can list as many as it has directories, each up to the cap.
    for frame in file.raw_frames().iter().skip(1).take(3) {
        if let Ok(image) = file.read_raw_frame(frame) {
            assert_eq!(image.size(), frame.size());
        }
    }
    let Ok(Some(image)) = file.read_raw_image() else {
        return;
    };
    let size = image.size();
    assert_eq!(Some(size), file.metadata().raw_size());
    if let Some(crop) = image.default_crop() {
        assert!(crop.fits_inside(size));
        assert_eq!(Some(crop.size), file.metadata().image_size());
    }
    if let RawImage::Mosaic(mosaic) = &image {
        let white = mosaic.white_balance_gains().unwrap_or_default();
        check_balanced(mosaic, &white, &limits());
    }
    let (planes, bit_depth): (Vec<&Samples>, u32) = match &image {
        RawImage::Mosaic(mosaic) => (vec![mosaic.samples()], mosaic.bit_depth()),
        RawImage::LinearRaw(image) => (vec![image.samples()], image.bit_depth()),
        RawImage::Monochrome(image) => (vec![image.samples()], image.bit_depth()),
        RawImage::YCbCr(image) => (
            [image.luma(), image.chroma_blue(), image.chroma_red()]
                .map(Plane::samples)
                .to_vec(),
            image.bit_depth(),
        ),
    };
    let mut held = 0;
    for samples in planes {
        let samples = samples.as_u16().unwrap_or_default();
        held += samples.len() as u64;
        let largest = samples.iter().copied().max().unwrap_or_default();
        assert!(u32::from(largest) >> bit_depth == 0);
    }
    assert!(held * 2 <= RAW_IMAGE_CAP);
    check_damage(image.damage(), held);
}

/// Reads `data` as an opcode list of a DNG, and checks it against what the docs of
/// [`OpcodeList`](crate::OpcodeList) promise: the opcodes written again are the
/// bytes that were read, none of the count is lost, and an opcode is missing only
/// where the bytes do not hold it.
///
/// Whatever `data` holds, this must return, never panic, and do so in
/// bounded time and memory.
pub fn opcode_list(data: &[u8]) {
    let Some(list) = opcode_lists::parse(data) else {
        assert!(data.len() < 4);
        return;
    };
    let given = list.opcodes().len() as u64;
    let count = u32::try_from(given + u64::from(list.missing_opcodes())).unwrap();
    let mut written = count.to_be_bytes().to_vec();
    for opcode in list.opcodes() {
        let parameters = opcode.parameter_bytes();
        written.extend(opcode.id().to_be_bytes());
        written.extend(opcode.version());
        written.extend(opcode.flags().to_be_bytes());
        written.extend((parameters.len() as u32).to_be_bytes());
        written.extend(parameters);
        assert!(opcode.kind().is_none_or(|kind| kind.to_id() == opcode.id()));
        check_opcode_parameters(opcode);
    }
    let rest = data.strip_prefix(&written[..]).unwrap();
    if list.missing_opcodes() > 0
        && let Some((head, parameters)) = rest.split_first_chunk::<16>()
    {
        let [.., a, b, c, d] = *head;
        assert!((parameters.len() as u64) < u64::from(u32::from_be_bytes([a, b, c, d])));
    }
    let _ = format!("{list:?}");
}

/// Checks the parameters of `opcode` against what the docs of their types promise,
/// and asks a gain map for the gain at the corners of its area.
fn check_opcode_parameters(opcode: &Opcode) {
    let len = opcode.parameter_bytes().len();
    let check_area = |area: OpcodeArea| assert!(area.row_pitch() > 0 && area.column_pitch() > 0);
    match opcode.parameters() {
        Some(OpcodeParameters::WarpRectilinear(warp)) => {
            assert_eq!(len, 20 + 48 * warp.coefficients().len());
            assert!(!warp.coefficients().is_empty());
        }
        Some(OpcodeParameters::FixBadPixelsList(fix)) => {
            assert_eq!(
                len,
                12 + 8 * fix.points().len() + 16 * fix.rectangles().len()
            );
        }
        Some(OpcodeParameters::MapTable(map)) => {
            assert_eq!(len, 36 + 2 * map.table().len());
            check_area(map.area());
        }
        Some(OpcodeParameters::GainMap(map)) => {
            assert_eq!(len, 76 + 4 * map.gains().len());
            check_area(map.area());
            let Rectangle { top_left, size } = map.area().rectangle();
            let whole = Rectangle::from_size(Size {
                width: u32::MAX,
                height: u32::MAX,
            });
            // The number of the last row or column that a step from `start` meets.
            let last = |start: u32, count: u32, pitch: u32| start + (count - 1) / pitch * pitch;
            if size.area() > 0 && map.area().plane_count() > 0 {
                let plane = map.area().first_plane();
                let right = last(top_left.x, size.width, map.area().column_pitch());
                let bottom = last(top_left.y, size.height, map.area().row_pitch());
                for (x, y) in [(top_left.x, top_left.y), (right, bottom)] {
                    assert!(map.gain_at(x, y, plane, whole).unwrap().is_finite());
                }
            }
        }
        _ => {}
    }
    let _ = format!("{:?}", opcode.parameters());
}

/// Decodes `data` as a lossless JPEG, a row at a time, as the decoder of a DNG's
/// strips and tiles does. The first byte says whether 16 bits follow a code of
/// the highest category, and the stream is after it. Each row is checked against
/// what the headers and the docs of [`Rows`] promise: no row is longer than the
/// stream's, only the last is shorter, there are no more than its height, and the
/// places given in the file lie inside the stream and only go forward.
///
/// Whatever `data` holds, this must return, never panic, and do so in
/// bounded time and memory. No rows are an expected outcome for arbitrary
/// bytes.
pub fn lossless_jpeg(data: &[u8]) {
    let Some((first, stream)) = data.split_first() else {
        return;
    };
    let highest = if first % 2 == 0 {
        HighestCategory::NoBits
    } else {
        HighestCategory::SixteenBits
    };
    let Ok(mut src) = Source::new(Cursor::new(data)) else {
        return;
    };
    let strip = Strip {
        offset: 1,
        len: stream.len() as u64,
    };
    let mut buffers = Buffers::default();
    let Ok(Ok(mut rows)) = Rows::read(&mut src, strip, highest, &mut buffers) else {
        return;
    };
    let whole = usize::from(rows.header().width) * rows.header().components.len();
    let height = usize::from(rows.header().height);
    let (mut count, mut ended, mut last) = (0, false, strip.offset);
    while let Ok(Some(row)) = rows.next() {
        let len = row.len();
        assert!(!ended && len > 0 && len <= whole);
        ended = len < whole;
        count += 1;
        let [start, end] = [rows.position_in_row(0), rows.position()];
        let inside = rows.position_in_row(len - 1);
        assert!(last <= start && start <= inside && inside <= end);
        last = end;
    }
    assert!(count <= height && last <= data.len() as u64);
}

/// Decodes `data` as the slices of a High Efficiency stream, under [`limits`]. The
/// stream's header is left out, since it is the same in every file but for the
/// length and the size, and no mutation would pass its check. The first two bytes
/// pick the size in its place: a width and a height, in steps of 8, of up to three
/// slices. The rest is what follows the header.
///
/// The image is checked against what the decoder's docs promise:
///
/// - it has every sample, of 14 bits;
/// - what is missing is whole rows, and those are zero;
/// - the damage starts inside the input;
/// - the input is long enough to hold a picture of its size.
///
/// Whatever `data` holds, this must return, never panic, and do so in
/// bounded time and memory. An error is an expected outcome for arbitrary
/// bytes.
#[cfg(feature = "jpeg-xs")]
pub fn high_efficiency(data: &[u8]) {
    use crate::formats::raw_decoder::high_efficiency::decode_slices;

    let Some((&[width, height], slices)) = data.split_first_chunk() else {
        return;
    };
    let size = Size {
        width: 40 + 8 * u32::from(width % 32),
        height: 8 + 8 * u32::from(height % 20),
    };
    let Ok(mut src) = Source::new(Cursor::new(data)) else {
        return;
    };
    let strip = Strip {
        offset: 2,
        len: slices.len() as u64,
    };
    let Ok((samples, damage)) = decode_slices(&mut src, strip, size, 0, &limits()) else {
        return;
    };
    assert_eq!(samples.len() as u64, size.area());
    assert!(samples.iter().all(|sample| sample >> 14 == 0));
    check_damage(damage.as_ref(), size.area());
    // The shortest precinct has 68 bytes, and each slice six more.
    let precincts = size.height / 4;
    let shortest = precincts * 68 + precincts.div_ceil(16) * 6;
    assert!(strip.len >= u64::from(shortest));
    if let Some(damage) = damage {
        let row = size.width as usize;
        let zero = samples
            .chunks(row)
            .filter(|samples| samples.iter().all(|&sample| sample == 0))
            .count();
        let missing = damage.missing_samples();
        assert!(missing % row as u64 == 0 && missing / row as u64 <= zero as u64);
        assert_eq!(damage.out_of_range_samples(), 0);
        let offset = damage.offset().unwrap();
        assert!(offset >= strip.offset && offset <= data.len() as u64);
    }
}

/// Reads `data` as a TIFF file of either form: the walk with the default
/// limits, header first, then every value of every IFD the walk found,
/// through each accessor.
///
/// Whatever `data` holds, this must return, never panic, and do so in
/// bounded time and memory. What it reads is thrown away: an error is an
/// expected outcome for arbitrary bytes, so every `Result` is ignored.
pub fn tiff_walk(data: &[u8]) {
    let Ok(mut src) = Source::new(Cursor::new(data)) else {
        return;
    };
    let limits = Limits::default();
    let Ok(tree) = walk_file(&mut src, &limits) else {
        return;
    };
    // The tree and the links it lists keep to the total cap together.
    let cap = usize::try_from(limits.max_ifds()).unwrap_or(usize::MAX);
    assert!(tree.iter().count() + tree.skipped().len() <= cap);
    for skipped in tree.skipped() {
        let _ = (skipped.parent, skipped.tag, skipped.offset, skipped.kind);
    }
    read_values(&mut src, &tree);
}

/// Reads every value of every IFD of `tree` through each typed accessor,
/// whatever the tag and its type. First by rules, every shape of every
/// element: any count, the first value alone, an exact count, and held in
/// the entry; then text. Then through the accessors that read by tag
/// number: unsigned numbers, all of them and the first alone, and text,
/// ASCII or UTF-8. Each refuses the types it does not read, so every one
/// is asked of every tag. Then this lists the tree's
/// entries, as opening a file does, and reads and formats each one's
/// value under the default cap.
fn read_values<R: Read + Seek>(src: &mut Source<R>, tree: &Tree) {
    const NUMBERS: &[FieldType] = &[FieldType::Short, FieldType::Long, FieldType::Ifd];
    const OFFSETS: &[FieldType] = Ifd::U64S_TYPES;
    const SSHORT: &[FieldType] = &[FieldType::SShort];
    const SLONG: &[FieldType] = &[FieldType::SLong];
    const RATIONAL: &[FieldType] = &[FieldType::Rational];
    const SRATIONAL: &[FieldType] = &[FieldType::SRational];
    const BYTES: &[FieldType] = &[FieldType::Byte, FieldType::Undefined];
    const TEXT: &[FieldType] = &[FieldType::Ascii, FieldType::Utf8];
    for (_, ifd) in tree.iter() {
        for tag in ifd.tags() {
            // The rules are built here for each tag, so that every tag is
            // read by each; their checks pass, since each names its own
            // element's types.
            let _ = ifd.get(src, Rule::<Vec<u32>>::new(tag, NUMBERS));
            let _ = ifd.get(src, Rule::<First<u32>>::new(tag, NUMBERS));
            let _ = ifd.get(src, Rule::<[u32; 4]>::new(tag, NUMBERS));
            let _ = ifd.held(Held::<[u32; 1]>::new(tag, NUMBERS));
            let _ = ifd.get(src, Rule::<Vec<u64>>::new(tag, OFFSETS));
            let _ = ifd.get(src, Rule::<First<u64>>::new(tag, OFFSETS));
            let _ = ifd.held(Held::<[u64; 1]>::new(tag, OFFSETS));
            let _ = ifd.get(src, Rule::<Vec<i16>>::new(tag, SSHORT));
            let _ = ifd.get(src, Rule::<First<i16>>::new(tag, SSHORT));
            let _ = ifd.held(Held::<[i16; 2]>::new(tag, SSHORT));
            let _ = ifd.get(src, Rule::<Vec<i32>>::new(tag, SLONG));
            let _ = ifd.get(src, Rule::<[i32; 2]>::new(tag, SLONG));
            let _ = ifd.held(Held::<[i32; 1]>::new(tag, SLONG));
            let _ = ifd.get(src, Rule::<Vec<Rational>>::new(tag, RATIONAL));
            let _ = ifd.get(src, Rule::<First<Rational>>::new(tag, RATIONAL));
            let _ = ifd.get(src, Rule::<[Rational; 3]>::new(tag, RATIONAL));
            let _ = ifd.get(src, Rule::<Vec<SignedRational>>::new(tag, SRATIONAL));
            let _ = ifd.get(src, Rule::<First<SignedRational>>::new(tag, SRATIONAL));
            let _ = ifd.get(src, Rule::<[SignedRational; 2]>::new(tag, SRATIONAL));
            let _ = ifd.get(src, Rule::<Vec<u8>>::new(tag, BYTES));
            let _ = ifd.get(src, Rule::<First<u8>>::new(tag, BYTES));
            let _ = ifd.get(src, Rule::<[u8; 6]>::new(tag, BYTES));
            let _ = ifd.held(Held::<[u8; 4]>::new(tag, BYTES));
            let _ = ifd.get(src, Rule::<Text>::new(tag, TEXT));

            let _ = ifd.u32s(src, tag);
            let _ = ifd.u64s(src, tag);
            let _ = ifd.u32(src, tag);
            let _ = ifd.text_bytes(src, tag);
        }
    }
    let cap = Limits::default().max_value_bytes();
    for entry in &Entries::of_tree(tree) {
        read_entry(entry);
        if let Ok(value) = entry.read(src, cap) {
            read_value(&value);
        }
    }
}

/// Reads `data` as a JPEG stream: the probe for its frame header, with the
/// default limits, over the whole of `data`, then over a range inside it
/// that the first two bytes choose, and whether each frame found is
/// lossless.
///
/// The second range tests the probe's bounds, which a caller sets from a
/// preview's tags: the first byte is where it starts, the second how many
/// bytes it leaves off the end, so that the fuzzer also probes ranges that
/// start inside the bytes or end before them.
///
/// Whatever `data` holds, this must return, never panic, and do so in
/// bounded time and memory. What it reads is thrown away: an error or no
/// frame is an expected outcome for arbitrary bytes, so every result is
/// ignored.
pub fn jpeg_probe(data: &[u8]) {
    let Ok(mut src) = Source::new(Cursor::new(data)) else {
        return;
    };
    let Ok(len) = u64::try_from(data.len()) else {
        return;
    };
    let limits = Limits::default();
    if let Ok(Some(frame)) = probe(&mut src, 0, len, &limits) {
        let _ = frame.is_lossless();
    }
    let [start, cut, ..] = data else {
        return;
    };
    let offset = u64::from(*start);
    let Some(sub_len) = len
        .checked_sub(u64::from(*cut))
        .and_then(|end| end.checked_sub(offset))
        .filter(|&sub_len| sub_len > 0)
    else {
        return;
    };
    if let Ok(Some(frame)) = probe(&mut src, offset, sub_len, &limits) {
        let _ = frame.is_lossless();
    }
}

/// Reads `data` as a JPEG file, all of it with the default limits: the walk
/// over its segments, then whether the frame header it kept is lossless;
/// the TIFF structure of its Exif segment, with every value of every IFD
/// read through each accessor, as [`tiff_walk`] reads a TIFF file; the
/// packet of its XMP segment, walked as the `xmp` target walks one; the
/// index of its MPF segment; and its segments of Photoshop's image
/// resources, joined and walked as the `photoshop` target walks a list.
///
/// Whatever `data` holds, this must return, never panic, and do so in
/// bounded time and memory. What it reads is thrown away: an error or a
/// missing segment is an expected outcome for arbitrary bytes, so every
/// result is ignored.
pub fn jpeg_segments(data: &[u8]) {
    let Ok(mut src) = Source::new(Cursor::new(data)) else {
        return;
    };
    let limits = Limits::default();
    let Ok(Some(found)) = segments(&mut src, &limits) else {
        return;
    };
    if let Some(frame) = found.frame {
        let _ = frame.is_lossless();
    }
    if let Some(exif) = &found.exif
        && let Ok(tree) = walk(&mut src, exif, &limits)
    {
        read_values(&mut src, &tree);
    }
    // The packet lies inside one segment, at most 65,533 bytes.
    if let Some(packet) = &found.xmp
        && let Ok(bytes) = src.bytes_once(packet.start, packet.end.saturating_sub(packet.start))
        && let Ok(xmp) = Xmp::read(&bytes, &limits)
    {
        read_xmp(&xmp);
    }
    if let Some(index) = &found.mpf {
        let _ = mpf::index(&mut src, index, &limits);
    }
    // Each segment lies inside the input, so the joined list is no longer
    // than the input.
    let mut resources = Vec::new();
    for part in &found.photoshop {
        let Ok(bytes) = src.bytes_once(part.start, part.end.saturating_sub(part.start)) else {
            return;
        };
        resources.extend(bytes);
    }
    photoshop_resources(&resources);
}

/// Reads `data` as a file built from boxes, with the default limits. Checks the
/// boxes against what the docs of [`FileBox`] promise ([`check_boxes`]), and
/// their number and depth against the caps.
///
/// Whatever `data` holds, this must return, never panic, and do so in bounded
/// time and memory. The boxes of a file of no brand that a format reads are not
/// read, so every seed is a CR3.
pub fn file_boxes(data: &[u8]) {
    let Ok(mut src) = Source::new(Cursor::new(data)) else {
        return;
    };
    let limits = Limits::default();
    let Ok(Some(found)) = boxes::walk(&mut src, BRANDS, &limits) else {
        return;
    };
    let cap = usize::try_from(limits.max_boxes()).unwrap_or(usize::MAX);
    assert!(file_box::count(&found.list) <= cap);
    check_boxes(&found.list, 0, src.len(), limits.max_box_depth());
}

/// Checks `boxes`, which lie in the bytes from `start` to `end`, and those
/// inside each. Each is shown too.
///
/// - They come in the order of the file and do not overlap.
/// - Each holds its payload.
/// - They nest at most `depth` deep.
/// - None has the type `uuid`, which stands for an extended one.
///
/// # Panics
///
/// When one of these does not hold: a finding.
fn check_boxes(boxes: &[FileBox], start: u64, end: u64, depth: u32) {
    assert!(boxes.is_empty() || depth > 0);
    let mut free = start;
    for file_box in boxes {
        let (bytes, payload) = (file_box.byte_range(), file_box.payload_range());
        assert!(free <= bytes.start && bytes.end <= end);
        assert!(bytes.start + 8 <= payload.start && payload.start <= payload.end);
        assert_eq!(payload.end, bytes.end);
        let box_type = file_box.box_type();
        assert_ne!(box_type, BoxType::Compact(*b"uuid"));
        let _ = (box_type.to_string(), format!("{box_type:?}"));
        check_boxes(
            file_box.children(),
            payload.start,
            payload.end,
            depth.saturating_sub(1),
        );
        free = bytes.end;
    }
}

/// Opens `data` as a camera file, a RAW file, a JPEG or a TIFF picture, as a
/// caller would, then asks it everything the handle
/// answers: its format, every value of its metadata, formatted as a caller
/// would print it, its largest preview and the focus point, the focus points
/// and the layout placed on the picture each placed on it, the smallest
/// preview at least 1 by 1, the bytes of every preview, read into one buffer,
/// every entry, with its value read and formatted, and deciphered where its
/// maker hides it, every box, read, and the raw data, decoded. The options are the default
/// ones but for the cap on a raw image ([`limits`]).
///
/// Whatever `data` holds, this must return, never panic, and do so in
/// bounded time and memory. What it reads is thrown away: an error is an
/// expected outcome for arbitrary bytes, so every `Result` is ignored.
pub fn open(data: &[u8]) {
    let Ok(file) = Options::new().with_limits(limits()).from_bytes(data) else {
        return;
    };
    let _ = file.format();
    read_metadata(file.metadata());
    let largest = file.largest_preview();
    if let (Some(focus), Some(preview)) = (
        file.metadata()
            .focus_points()
            .and_then(FocusPoints::primary_focus),
        largest,
    ) && let Ok(on_preview) = focus.scaled_to(preview.size())
    {
        read_focus(&on_preview);
        for orientation in orientations() {
            read_focus(&on_preview.turned_by(orientation));
        }
    }
    if let (Some(points), Some(preview)) = (file.metadata().focus_points(), largest)
        && let Ok(on_preview) = points.scaled_to(preview.size())
    {
        read_focus_points(&on_preview);
        for orientation in orientations() {
            read_focus_points(&on_preview.turned_by(orientation));
        }
    }
    if let (Some(layout), Some(preview)) = (file.metadata().placed_focus_layout(), largest)
        && let Ok(on_preview) = layout.scaled_to(preview.size())
    {
        read_placed_focus_layout(&on_preview);
        for orientation in orientations() {
            read_placed_focus_layout(&on_preview.turned_by(orientation));
        }
    }
    let _ = file.preview_at_least(Size {
        width: 1,
        height: 1,
    });
    let mut buf = Vec::new();
    for preview in file.previews() {
        let _ = file.read_preview_into(preview, &mut buf);
    }
    let entries = file.entries();
    for &directory in entries.directories() {
        let _ = (directory.to_string(), entries.skipped_entries(directory));
        let _ = entries.in_directory(directory).len();
    }
    for skipped in entries.skipped_directories() {
        let _ = (
            skipped.parent().to_string(),
            skipped.tag(),
            skipped.offset(),
            skipped.kind(),
        );
    }
    for entry in entries {
        read_entry(entry);
        let _ = entries.entry(entry.directory(), entry.tag());
        if let Ok(value) = file.read_value(entry) {
            read_value(&value);
        }
        if let Ok(Some(value)) = file.read_deciphered_value(entry) {
            read_value(&value);
        }
    }
    let mut boxes: Vec<&FileBox> = file.boxes().iter().collect();
    while let Some(file_box) = boxes.pop() {
        let _ = file.read_box(file_box);
        boxes.extend(file_box.children());
    }
    let _ = file.read_raw_image();
}

/// Deciphers `data` as the MakerNote records a maker hides: whole by
/// Sony's cipher, then split into a Nikon file's serial number, shutter
/// count, range, lens model, Software and three records, whose key is
/// searched for, and each record decrypted with the key found
/// (`formats::makernote::nikon::cipher::fuzz` says how the input is
/// split).
///
/// Whatever `data` holds, this must return, never panic, and do so in
/// bounded time and memory. A deciphered Sony record enciphered again
/// must be `data`, and a Nikon record decrypted twice must be the record.
pub fn decipher(data: &[u8]) {
    crate::formats::fuzz_ciphers(data);
}

/// Reads `data` as Nikon's plain record of menu settings, 0x004E: its
/// first byte picks the body the codes are named for and the byte order,
/// and the rest is the record
/// (`formats::makernote::nikon::menu_settings::fuzz` says how). Then it
/// asks every setting for everything it gives.
///
/// Whatever `data` holds, this must return, never panic, and do so in
/// bounded time and memory. The list must hold at most one setting per
/// item, in the order of the items.
pub fn menu_settings(data: &[u8]) {
    crate::formats::fuzz_menu_settings(data);
}

/// Reads `data` as a directory of Canon's MakerNote with its values, as a CR3 holds
/// them after a header of 8 bytes (`formats::makernote::canon::fuzz`). Then it asks
/// the metadata for everything it gives.
///
/// Whatever `data` holds, this must return, never panic, and do so in
/// bounded time and memory.
pub fn canon_makernote(data: &[u8]) {
    if let Some(metadata) = crate::formats::fuzz_canon_makernote(data) {
        read_metadata(&metadata);
    }
}

/// Reads `data` as a Z body's decrypted menu block: its first byte picks
/// the layout and which plain values the file records, the next seven
/// give them, and the rest is the block
/// (`formats::makernote::nikon::menu_block::fuzz` says how). Then it asks
/// every setting for everything it gives.
///
/// Whatever `data` holds, this must return, never panic, and do so in
/// bounded time and memory. The list must hold at most one setting per
/// item, in the order of the items, each value within its field's width.
pub fn menu_block(data: &[u8]) {
    crate::formats::fuzz_menu_block(data);
}

/// Reads `data` as an XMP packet with the default limits, as a caller
/// reading a sidecar would. Then it asks the packet for everything it
/// gives: each property looked up by its own name, and every value at
/// every depth through each getter. Last, it clones, compares and formats
/// the packet, which go as deep as the reader let it nest.
///
/// Whatever `data` holds, this must return, never panic, and do so in
/// bounded time and memory. What it reads is thrown away: an error is an
/// expected outcome for arbitrary bytes.
pub fn xmp(data: &[u8]) {
    let Ok(xmp) = Xmp::from_bytes(data) else {
        return;
    };
    read_xmp(&xmp);
}

/// Reads `data` as an IIM block with the default limits, as a caller
/// holding a block's bytes would. Then it asks the block for everything it
/// gives: each dataset looked up by its record and number, the character
/// set, and the IPTC Core values, checked against what their docs promise.
/// Last, it clones, compares and formats the block.
///
/// Whatever `data` holds, this must return, never panic, and do so in
/// bounded time and memory. What it reads is thrown away: an error is an
/// expected outcome for arbitrary bytes.
pub fn iim(data: &[u8]) {
    let Ok(iim) = Iim::from_bytes(data) else {
        return;
    };
    read_iim(&iim);
}

/// Reads `data` as a list of Photoshop's image resources, as a JPEG file's
/// joined APP13 segments or a TIFF file's tag 0x8649 hold it: the walk
/// that finds resource 1028, then the block it holds, read and asked for
/// everything as the `iim` target does.
///
/// Whatever `data` holds, this must return, never panic, and do so in
/// bounded time and memory. What it reads is thrown away: an error or a
/// missing block is an expected outcome for arbitrary bytes.
pub fn photoshop(data: &[u8]) {
    photoshop_resources(data);
}

/// Walks `resources` for resource 1028, checks that what the walk gives
/// lies inside them, and reads the block there as [`iim`] does.
fn photoshop_resources(resources: &[u8]) {
    let Ok(Some(block)) = photoshop::iptc_block(resources) else {
        return;
    };
    let Some(bytes) = resources.get(block) else {
        panic!("the block lies outside the resources");
    };
    if let Ok(iim) = Iim::read(bytes, &Limits::default()) {
        read_iim(&iim);
    }
}

/// Asks `iim` for everything it gives, as [`iim`] describes, and checks
/// that each lookup agrees with the datasets and that the values IIM has
/// no dataset for are never given.
fn read_iim(iim: &Iim) {
    let _ = (iim.len(), iim.is_empty(), iim.is_utf8());
    assert_eq!(iim.iter().count(), iim.len());
    for dataset in iim {
        let key = dataset.key();
        let matching = || {
            iim.iter()
                .filter(move |d| d.key() == key)
                .map(IimDataset::bytes)
        };
        assert_eq!(iim.dataset(key), matching().next());
        assert!(iim.dataset(key).is_some(), "a dataset finds itself");
        assert!(iim.datasets(key).eq(matching()));
        let _ = dataset.bytes().len();
    }
    let iptc = iim.iptc_core();
    read_iptc_core(iptc);
    assert_eq!(iptc.creator_contact_info(), None);
    assert_eq!(iptc.rights_usage_terms(), None);
    assert!(iptc.scene_codes().is_empty());
    assert_eq!(iptc.alt_text(), None);
    assert_eq!(iptc.extended_description(), None);
    // Every language alternative is one text, IIM naming no language.
    for alternative in [iptc.title(), iptc.description(), iptc.copyright_notice()]
        .into_iter()
        .flatten()
    {
        let items: Vec<_> = alternative.iter().collect();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].0, "x-default");
    }
    // A block built again from its datasets is the same block. Each
    // `with_dataset` reads IPTC Core again, so a large block is not
    // rebuilt: the time would go to the rebuild, not the reader.
    if iim.len() <= 64 {
        let rebuilt = iim.iter().fold(Iim::default(), |rebuilt, dataset| {
            rebuilt.with_dataset(dataset.key(), dataset.bytes())
        });
        assert_eq!(&rebuilt, iim);
    }
    let copy = iim.clone();
    assert_eq!(&copy, iim);
    let _ = format!("{iim:?}");
}

/// Asks `xmp` for everything it gives, as [`xmp`] describes: each property
/// looked up by its own name, every value at every depth through each
/// getter, then a clone, a comparison and the `Debug` form.
fn read_xmp(xmp: &Xmp) {
    let _ = (xmp.toolkit(), xmp.about(), xmp.len(), xmp.is_empty());
    for property in xmp {
        // The first of a name is the one a lookup finds, and the reader
        // keeps no repeat.
        let found = xmp.property(property.namespace(), property.name());
        assert_eq!(found, Some(property.value()));
        assert!(xmp.in_namespace(property.namespace()).count() >= 1);
    }
    // Every value, without recursion, as the reader built it.
    let mut values: Vec<&XmpValue> = xmp.iter().map(XmpProperty::value).collect();
    while let Some(value) = values.pop() {
        let _ = (value.text(), value.language());
        match value.form() {
            XmpForm::Simple(text) | XmpForm::Uri(text) => {
                let _ = text.len();
            }
            XmpForm::Structure(fields) => {
                for field in fields {
                    let _ = value.field(field.namespace(), field.name());
                }
            }
            XmpForm::Array { kind, items } => {
                let _ = (kind, items.len());
            }
        }
        for qualifier in value.qualifiers() {
            let _ = value.qualifier(qualifier.namespace(), qualifier.name());
        }
        values.extend(value.fields().iter().map(XmpProperty::value));
        values.extend(value.items());
        values.extend(value.qualifiers().iter().map(XmpProperty::value));
    }
    read_typed(xmp);
    let copy = xmp.clone();
    assert_eq!(&copy, xmp);
    let _ = format!("{xmp:?}");
}

/// Asks `xmp` for its typed values, and checks what their docs promise:
/// stars above 0 and at most 5, and a label left cleaned and not empty.
fn read_typed(xmp: &Xmp) {
    if let Some(rating) = xmp.rating() {
        let number = rating.to_f64();
        if let crate::Rating::Stars(_) = rating {
            assert!(number > 0.0 && number <= 5.0, "{rating:?}");
        }
    }
    if let Some(label) = xmp.label() {
        assert!(!label.is_empty() && label.trim_matches(' ') == label);
    }
    read_iptc_core(xmp.iptc_core());
}

/// Asks `iptc` for every value, from a packet or a block, and checks what
/// their docs promise: no text, list item, language or language
/// alternative empty, every language finding its text, and a contact info
/// with at least one part.
fn read_iptc_core(iptc: &IptcCore) {
    let texts = [
        iptc.creator_job_title(),
        iptc.credit_line(),
        iptc.description_writer(),
        iptc.headline(),
        iptc.instructions(),
        iptc.intellectual_genre(),
        iptc.job_id(),
        iptc.source(),
        iptc.sublocation(),
        iptc.city(),
        iptc.province_or_state(),
        iptc.country(),
        iptc.country_code(),
    ];
    let lists = [
        iptc.keywords(),
        iptc.creators(),
        iptc.scene_codes(),
        iptc.subject_codes(),
    ];
    for text in texts
        .into_iter()
        .flatten()
        .chain(lists.into_iter().flatten().map(String::as_str))
    {
        assert!(!text.is_empty());
    }
    let alternatives = [
        iptc.title(),
        iptc.description(),
        iptc.copyright_notice(),
        iptc.rights_usage_terms(),
        iptc.alt_text(),
        iptc.extended_description(),
    ];
    for alternative in alternatives.into_iter().flatten() {
        // Never empty, and every language finds a text.
        assert!(alternative.iter().len() > 0);
        let _ = alternative.default_text();
        for (language, text) in alternative {
            assert!(!language.is_empty() && !text.is_empty());
            assert!(alternative.text(language).is_some());
        }
    }
    if let Some(contact) = iptc.creator_contact_info() {
        let parts = [
            contact.address(),
            contact.city(),
            contact.province_or_state(),
            contact.postal_code(),
            contact.country(),
            contact.phone(),
            contact.email(),
            contact.web_url(),
        ];
        // At least one part, and no part empty.
        assert!(parts.iter().any(Option::is_some));
        assert!(parts.into_iter().flatten().all(|part| !part.is_empty()));
    }
    if let Some(time) = iptc.date_created() {
        let _ = time.to_string();
    }
}

/// Asks `entry` for each of its values and its `Debug` form, as a caller
/// listing it would.
fn read_entry(entry: &Entry) {
    let _ = entry.directory().to_string();
    let _ = (entry.tag(), entry.name(), entry.count(), entry.value_len());
    let _ = entry.field_type().to_string();
    let _ = entry.byte_range();
    let _ = format!("{entry:?}");
}

/// Asks `value` for each of its forms, as a caller showing it would: its
/// type, its length, its bytes, its text, its short form, cut by default
/// and at no value, its `Debug` form, and each fraction's forms.
fn read_value(value: &Value) {
    let _ = value.field_type();
    let _ = (value.len(), value.is_empty());
    let _ = value.as_bytes();
    let _ = value.to_text();
    let _ = format!("{} {:.0}", value.display(), value.display());
    let _ = format!("{value:?}");
    // A file's fractions, as stored: a zero denominator can occur here.
    match value {
        Value::Rational(fractions) => fractions.iter().copied().for_each(read_fraction),
        Value::SRational(fractions) => fractions.iter().copied().for_each(read_signed_fraction),
        _ => {}
    }
}

/// Prints `fraction` as stored, in lowest terms, as a decimal, as an
/// exposure time and as a number of EV, as a caller showing it would.
fn read_fraction(fraction: Rational) {
    let _ = fraction.to_string();
    let _ = fraction.reduced();
    let _ = fraction.to_f64();
    let _ = fraction.display_exposure_time().to_string();
    let _ = fraction.display_ev().to_string();
}

/// Prints `fraction` as stored, in lowest terms, as a decimal and as a
/// number of EV, as a caller showing it would.
fn read_signed_fraction(fraction: SignedRational) {
    let _ = fraction.to_string();
    let _ = fraction.reduced();
    let _ = fraction.to_f64();
    let _ = fraction.display_ev().to_string();
}

/// Asks `location` for every part, and converts each coordinate and the
/// altitude to a decimal as a map would, so that the conversions are
/// fuzzed on values the reader built from arbitrary bytes.
fn read_location(location: &Location) {
    let latitude = location.latitude();
    let _ = (latitude.is_south(), latitude.to_decimal_degrees());
    let longitude = location.longitude();
    let _ = (longitude.is_west(), longitude.to_decimal_degrees());
    // A zero is a real value here, unlike in the exposure.
    for fraction in [
        latitude.degrees(),
        latitude.minutes(),
        latitude.seconds(),
        longitude.degrees(),
        longitude.minutes(),
        longitude.seconds(),
    ] {
        read_fraction(fraction);
    }
    if let Some(altitude) = location.altitude() {
        read_fraction(altitude.meters());
        let _ = (altitude.is_below(), altitude.to_meters());
    }
    if let Some(time) = location.time() {
        read_time(&time);
    }
    if let Some(direction) = location.image_direction() {
        let north = direction.north();
        let _ = (direction.degrees(), north.name(), north.to_string());
    }
    let _ = location.map_datum();
}

/// Asks `time` for every value, and formats it as a caller showing it
/// would.
fn read_time(time: &DateTime) {
    let _ = time.to_string();
    let _ = (
        time.year(),
        time.month(),
        time.day(),
        time.hour(),
        time.minute(),
        time.second(),
        time.nanosecond(),
        time.subsecond_digits(),
        time.offset_minutes(),
    );
}

/// Asks `metadata` for every value, and formats, reduces and converts
/// each time and fraction as a caller showing it would, so that what those
/// types do with values the reader built from arbitrary bytes is fuzzed
/// too, not only the reading. The focus point and the focus points are
/// read, then placed on a frame of 1 by 1 pixel and read again, since a
/// tiny frame is where their rounding and trimming do the most; the layout
/// of the body's points is read as it is. The XMP packet is walked as the
/// `xmp` target walks one ([`read_xmp`]). A `Debug` form of the whole
/// covers whatever a later value adds.
fn read_metadata(metadata: &Metadata) {
    let camera = metadata.camera();
    let _ = camera.make().map(|make| (make.name(), make.to_string()));
    let _ = camera.model();
    let _ = camera.display_name();
    let _ = camera.recorded_make();
    let _ = camera.recorded_model();
    let _ = camera.serial_number();
    let _ = camera.owner_name();
    let authorship = metadata.authorship();
    let _ = (
        authorship.artist(),
        authorship.copyright(),
        authorship.photographer(),
        authorship.editor(),
        authorship.title(),
        authorship.description(),
        authorship.comment(),
    );
    if let Some(location) = metadata.location() {
        read_location(location);
    }
    if let Some(xmp) = metadata.xmp() {
        read_xmp(xmp);
    }
    if let Some(iim) = metadata.iim() {
        read_iim(iim);
    }
    for time in [metadata.capture_time(), metadata.digitized_time()]
        .into_iter()
        .flatten()
    {
        read_time(&time);
    }
    let _ = metadata.orientation();
    let exposure = metadata.exposure();
    let _ = exposure.iso();
    let mut fractions = vec![
        exposure.exposure_time(),
        exposure.f_number(),
        exposure.focal_length(),
    ];
    if let Some(bias) = exposure.exposure_bias() {
        read_signed_fraction(bias);
    }
    if let Some(distance) = exposure.subject_distance() {
        let _ = distance.to_meters();
        if let SubjectDistance::Meters(meters) = distance {
            fractions.push(Some(meters));
        }
    }
    let lens = metadata.lens();
    let _ = lens.recorded_make();
    let _ = lens.recorded_model();
    let _ = lens.serial_number();
    let _ = lens.firmware();
    let _ = lens.identifier();
    let _ = (lens.make(), lens.model());
    let _ = lens.display_name();
    fractions.extend([
        lens.min_focal_length(),
        lens.max_focal_length(),
        lens.f_number_at_min_focal_length(),
        lens.f_number_at_max_focal_length(),
    ]);
    for fraction in fractions.into_iter().flatten() {
        read_fraction(fraction);
    }
    let _ = metadata.raw_size();
    let _ = metadata.image_size();
    if let Some(crop) = metadata.aspect_crop() {
        // It is a part of the picture, and not the whole.
        let size = metadata.image_size().expect("a picture");
        assert!(crop.size.area() > 0 && crop.size.area() < size.area());
        assert!(crop.top_left.x < size.width && crop.top_left.y < size.height);
    }
    let state = metadata.camera_state();
    let _ = (state.shutter_count(), state.mechanical_shutter_count());
    let _ = (state.ambient_temperature(), state.camera_temperature());
    let _ = (state.battery_level(), state.sequence_number());
    let _ = state.shots_since_power_up();
    for angle in [state.roll(), state.pitch(), state.yaw()]
        .into_iter()
        .flatten()
    {
        read_fraction(angle);
    }
    let mut origins = metadata
        .menu_settings()
        .iter()
        .map(|setting| setting.origin());
    if let Some(first) = origins.next() {
        // A file takes its list from one place.
        assert!(origins.all(|origin| origin == first), "{first:?}");
    }
    for setting in metadata.menu_settings() {
        let item = setting.item();
        let _ = (
            setting.value(),
            setting.value_name(),
            setting.origin().to_string(),
            item.menu(),
            item.under(),
            item.path(),
        );
        let _ = (item.to_string(), item.menu().to_string());
    }
    let settings = metadata.camera_settings();
    if let Some(flash) = settings.flash() {
        let _ = (
            flash.has_fired(),
            flash.mode().map(|mode| mode.to_string()),
            flash.red_eye_reduction(),
            flash.return_light(),
            flash.source().map(|source| source.to_string()),
            flash.control().map(|control| control.to_string()),
            flash.sync().map(|sync| sync.to_string()),
        );
        if let Some(compensation) = flash.compensation() {
            read_signed_fraction(compensation);
        }
    }
    let _ = settings.focus_mode().map(|mode| mode.to_string());
    let _ = settings.focus_area_mode().map(|mode| mode.to_string());
    let _ = settings
        .af_fine_tune()
        .map(|fine_tune| (fine_tune.is_on(), fine_tune.value(), fine_tune.tele_value()));
    let _ = settings.stabilization().map(|stabilization| {
        (
            stabilization.is_on(),
            stabilization.mode().map(|mode| mode.to_string()),
        )
    });
    let _ = settings.auto_iso();
    if let Some(fine_tune) = settings.exposure_fine_tune() {
        read_signed_fraction(fine_tune);
    }
    let _ = settings.release_mode().map(|mode| mode.to_string());
    let _ = settings
        .bracketing()
        .map(|bracketing| bracketing.to_string());
    let _ = settings.daylight_saving_time();
    let _ = settings.raw_bit_depth();
    let _ = settings
        .raw_compression()
        .map(|compression| compression.to_string());
    let _ = settings.jpeg_quality().map(|quality| quality.to_string());
    let white_balance = settings.white_balance();
    let _ = white_balance.preset_slot();
    let _ = white_balance
        .fluorescent_lamp()
        .map(|lamp| lamp.to_string());
    let _ = settings
        .jpeg_compression()
        .map(|compression| compression.to_string());
    let _ = settings.contrast().map(|contrast| contrast.to_string());
    let _ = settings
        .saturation()
        .map(|saturation| saturation.to_string());
    let _ = settings.sharpness().map(|sharpness| sharpness.to_string());
    let _ = settings.scene_capture_type().map(|scene| scene.to_string());
    let _ = settings.custom_rendered();
    let _ = settings.gain_control().map(|gain| gain.to_string());
    if let Some(style) = settings.picture_style() {
        read_picture_style(style);
    }
    if let Some(optimization) = settings.dynamic_range_optimization() {
        read_dynamic_range_optimization(optimization);
    }
    if let Some(setting) = settings.high_dynamic_range() {
        read_high_dynamic_range(setting);
    }
    let _ = settings
        .high_iso_noise_reduction()
        .map(|step| step.to_string());
    let _ = settings.long_exposure_noise_reduction();
    let _ = settings
        .highlight_tone_priority()
        .map(|value| value.to_string());
    let _ = settings.hdr_pq();
    let _ = settings
        .digital_lens_optimizer()
        .map(|value| value.to_string());
    let _ = settings.anti_flicker_shooting();
    let _ = settings.multiple_exposure().map(|value| {
        (
            value.is_on(),
            value.blend_mode().map(|mode| mode.to_string()),
            value.exposure_count(),
        )
    });
    let _ = settings.dual_pixel_raw();
    let _ = settings.clarity();
    let _ = settings.multi_frame_noise_reduction();
    if let Some(correction) = settings.vignetting_correction() {
        read_vignetting_correction(correction);
    }
    if let Some(correction) = settings.distortion_correction() {
        read_distortion_correction(correction);
    }
    if let Some(correction) = settings.chromatic_aberration_correction() {
        read_chromatic_aberration_correction(correction);
    }
    let _ = settings.diffraction_compensation();
    if let Some(scene) = settings.scene() {
        read_scene(scene);
    }
    let tiny = Size {
        width: 1,
        height: 1,
    };
    if let Some(focus) = metadata.focus_points().and_then(FocusPoints::primary_focus) {
        read_focus(&focus);
        if let Ok(on_tiny) = focus.scaled_to(tiny) {
            read_focus(&on_tiny);
            for orientation in orientations() {
                read_focus(&on_tiny.turned_by(orientation));
            }
        }
    }
    if let Some(points) = metadata.focus_points() {
        read_focus_points(points);
        if let Ok(on_tiny) = points.scaled_to(tiny) {
            read_focus_points(&on_tiny);
            for orientation in orientations() {
                read_focus_points(&on_tiny.turned_by(orientation));
            }
        }
    }
    if let Some(layout) = metadata.focus_layout() {
        read_focus_layout(layout);
    }
    if let Some(layout) = metadata.placed_focus_layout() {
        read_placed_focus_layout(layout);
        if let Ok(on_tiny) = layout.scaled_to(tiny) {
            read_placed_focus_layout(&on_tiny);
            for orientation in orientations() {
                read_placed_focus_layout(&on_tiny.turned_by(orientation));
            }
        }
    }
    let _ = format!("{metadata:?}");
}

/// The eight orientations Exif defines, numbered 1 to 8, which a focus
/// read from arbitrary bytes is turned by.
fn orientations() -> impl Iterator<Item = Orientation> {
    (1..=8).filter_map(Orientation::from_exif)
}

/// Asks `focus` for each of its values and its `Debug` form, as a caller
/// showing it would.
fn read_focus(focus: &Focus) {
    let _ = focus.frame();
    let _ = focus.center();
    let _ = focus.size();
    let _ = focus.in_focus();
    let _ = format!("{focus:?}");
}

/// Asks `points` for each of its values, each point's and its primary's
/// among them, and its `Debug` form, as a caller showing them would.
fn read_focus_points(points: &FocusPoints) {
    let _ = points.frame();
    let _ = points.origin();
    for point in points.points() {
        let _ = point.number();
        let _ = point.center();
        let _ = point.size();
        let _ = point.in_focus();
    }
    let _ = points.primary();
    let _ = format!("{points:?}");
}

/// Asks `layout` for each of its values, each point's among them, the
/// point numbered 1, and its `Debug` form, as a caller drawing it would.
fn read_focus_layout(layout: FocusLayout) {
    let _ = layout.recorded_model();
    let _ = layout.frame();
    for point in layout.points() {
        let _ = point.number();
        let _ = point.center();
        let _ = point.size();
    }
    let _ = layout.point(1);
    let _ = format!("{layout:?}");
}

/// Asks `layout`, placed on a picture, for each of its values, each
/// point's among them, the point numbered 1, and its `Debug` form, as a
/// caller drawing it would.
fn read_placed_focus_layout(layout: &PlacedFocusLayout) {
    let _ = layout.frame();
    for point in layout.points() {
        let _ = point.number();
        let _ = point.center();
        let _ = point.size();
    }
    let _ = layout.point(1);
    let _ = format!("{layout:?}");
}

/// Calls every getter of the picture style `style`, whichever maker's it
/// is.
fn read_picture_style(style: &PictureStyle) {
    let _ = (style.setting_name(), style.name());
    match style {
        PictureStyle::Nikon(control) => {
            let _ = (control.name(), control.base());
            let _ = control
                .adjustment()
                .map(|adjustment| adjustment.to_string());
            let _ = control.filter_effect().map(|effect| effect.to_string());
            let _ = control.toning().map(|toning| toning.to_string());
            let values = [
                control.quick_adjust(),
                control.quick_sharp(),
                control.sharpening(),
                control.mid_range_sharpening(),
                control.clarity(),
                control.contrast(),
                control.brightness(),
                control.saturation(),
                control.hue(),
                control.toning_saturation(),
            ];
            for value in values.into_iter().flatten() {
                if let PictureControlValue::Steps(steps) = value {
                    read_signed_fraction(steps);
                }
            }
        }
        PictureStyle::Sony(style) => read_sony_picture_style(style),
        PictureStyle::Canon(style) => {
            let _ = (style.kind(), style.kind().to_string(), style.name());
            let _ = style.base().map(|base| base.to_string());
            let _ = (
                style.sharpness(),
                style.sharpness_fineness(),
                style.sharpness_threshold(),
                style.contrast(),
                style.saturation(),
                style.color_tone(),
            );
            let _ = style.filter_effect().map(|effect| effect.to_string());
            let _ = style.toning_effect().map(|effect| effect.to_string());
        }
    }
}

/// Calls every getter of Sony's picture style `style`, whichever of its two
/// settings it is.
fn read_sony_picture_style(style: &SonyPictureStyle) {
    let _ = (style.setting_name(), style.name());
    match style {
        SonyPictureStyle::CreativeStyle(style) => {
            let _ = (
                style.name(),
                style.contrast(),
                style.saturation(),
                style.sharpness(),
            );
        }
        SonyPictureStyle::CreativeLook(look) => {
            let _ = (
                look.name(),
                look.contrast(),
                look.saturation(),
                look.sharpness(),
            );
        }
    }
}

/// Calls every getter of the dynamic range optimization `optimization`,
/// whichever maker's it is.
fn read_dynamic_range_optimization(optimization: DynamicRangeOptimization) {
    let _ = (
        optimization.setting_name(),
        optimization.name(),
        optimization.is_on(),
    );
    match optimization {
        DynamicRangeOptimization::Nikon(step) => {
            let _ = step.to_string();
        }
        DynamicRangeOptimization::Sony(step) => {
            let _ = step.to_string();
        }
        DynamicRangeOptimization::Canon(step) => {
            let _ = step.to_string();
        }
    }
}

/// Calls every getter of the vignetting correction `correction`,
/// whichever maker's it is.
fn read_vignetting_correction(correction: VignettingCorrection) {
    let _ = (
        correction.setting_name(),
        correction.name(),
        correction.is_on(),
    );
    match correction {
        VignettingCorrection::Nikon(step) => {
            let _ = step.to_string();
        }
        VignettingCorrection::Sony(compensation) => {
            let _ = compensation.to_string();
        }
        VignettingCorrection::Canon(correction) => {
            let _ = correction.to_string();
        }
    }
}

/// Calls every getter of the distortion correction `correction`,
/// whichever maker's it is.
fn read_distortion_correction(correction: DistortionCorrection) {
    let _ = (
        correction.setting_name(),
        correction.name(),
        correction.is_on(),
    );
    match correction {
        DistortionCorrection::Nikon(control) => {
            let _ = control.to_string();
        }
        DistortionCorrection::Sony(compensation) => {
            let _ = compensation.to_string();
        }
        DistortionCorrection::Canon(correction) => {
            let _ = correction.to_string();
        }
    }
}

/// Calls every getter of the chromatic aberration correction `correction`,
/// whichever maker's it is.
fn read_chromatic_aberration_correction(correction: ChromaticAberrationCorrection) {
    let _ = (
        correction.setting_name(),
        correction.name(),
        correction.is_on(),
    );
    match correction {
        ChromaticAberrationCorrection::Sony(compensation) => {
            let _ = compensation.to_string();
        }
        ChromaticAberrationCorrection::Canon(correction) => {
            let _ = correction.to_string();
        }
    }
}

/// Calls every getter of the scene `scene`, whichever maker's it is.
fn read_scene(scene: &Scene) {
    let _ = (scene.setting_name(), scene.name());
    match scene {
        Scene::Nikon(text) => {
            let _ = text.len();
        }
        Scene::Sony(selection) => {
            let _ = selection.to_string();
        }
        Scene::Canon(mode) => {
            let _ = mode.to_string();
        }
    }
}

/// Calls every getter of the high dynamic range setting `setting`,
/// whichever maker's it is.
fn read_high_dynamic_range(setting: HighDynamicRange) {
    let _ = (setting.setting_name(), setting.is_on());
    match setting {
        HighDynamicRange::Nikon(hdr) => {
            let _ = hdr.is_on();
            let _ = hdr.strength().map(|strength| strength.to_string());
            let _ = hdr.smoothing().map(|smoothing| smoothing.to_string());
            if let Some(HdrExposureDifferential::Ev(ev)) = hdr.exposure_differential() {
                read_fraction(ev);
            }
        }
        HighDynamicRange::Sony(auto_hdr) => {
            let _ = auto_hdr.is_on();
            if let Some(AutoHdrExposureDifference::Ev(ev)) = auto_hdr.exposure_difference() {
                read_fraction(ev);
            }
        }
        HighDynamicRange::Canon(hdr_mode) => {
            let _ = hdr_mode.is_on();
        }
    }
}
