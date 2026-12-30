// SPDX-License-Identifier: GPL-3.0-or-later

//! What the unit tests of more than one file of the Sony reader share,
//! with the helpers those build on: Sony files and MakerNotes built in
//! code, the tags and the settings they hold, and the plain 0x9050 record
//! that the tests of that record and of the lens start from.

use super::{
    AF_AREA_MODE, AUTO_HDR, CHROMATIC_ABERRATION_COMPENSATION, COLOR_TEMPERATURE, CONTRAST,
    DISTORTION_COMPENSATION, DYNAMIC_RANGE_OPTIMIZER, ELECTRONIC_FRONT_CURTAIN, FINE_TUNE,
    FLASH_ACTION, FLASH_EXPOSURE_COMP, FOCUS_FRAME_SIZE, FOCUS_LOCATION, FOCUS_MODE,
    HIGH_ISO_NOISE_REDUCTION, IMAGE_STABILIZATION, JPEG_QUALITY, LONG_EXPOSURE_NOISE_REDUCTION,
    MULTI_FRAME_NOISE_REDUCTION, MakerNote, QUALITY, RELEASE_MODE, SATURATION, SCENE_MODE,
    SHADING_COMPENSATION, SHARPNESS, WHITE_BALANCE, read,
};
use crate::containers::tiff::tags::{MAKE, MAKER_NOTE};
use crate::containers::tiff::{Block, Tree, walk};
use crate::formats::testing::Src;
use crate::geometry::{Point, Size};
use crate::io::Source;
use crate::limits::Limits;
use crate::metadata::camera_settings::CameraSettings;
use crate::metadata::camera_settings::dynamic_range_optimization::DRangeOptimizer;
use crate::metadata::camera_settings::exposure_control::{ExposureProgram, MeteringMode};
use crate::metadata::camera_settings::flash::{Flash, FlashMode};
use crate::metadata::camera_settings::focusing::{FocusAreaMode, FocusMode};
use crate::metadata::camera_settings::high_dynamic_range::AutoHdr;
use crate::metadata::camera_settings::image_quality::ColorSpace;
use crate::metadata::camera_settings::lens_corrections::LensCompensation;
use crate::metadata::camera_settings::noise_reduction::LongExposureNoiseReduction;
use crate::metadata::camera_settings::picture_style::CreativeStyle;
use crate::metadata::camera_settings::shutter_release::{Bracketing, ReleaseMode};
use crate::metadata::camera_settings::stabilization::Stabilization;
use crate::metadata::camera_settings::white_balance::{
    WhiteBalance, WhiteBalanceFineTune, WhiteBalanceMode,
};
use crate::metadata::focus::{Focus, FocusOrigin};
use crate::rational::{Rational, SignedRational};
use crate::tiff_builder::{Built, IfdId, Order, RawValue, TiffBuilder};
use std::io::Cursor;

// Tags that mean nothing here, for entries the tests read back by tag,
// in the order an IFD sorts them in.
pub(super) const FIRST: u16 = 0x0101;
pub(super) const SECOND: u16 = 0x0102;
pub(super) const THIRD: u16 = 0x0103;
pub(super) const FOURTH: u16 = 0x0104;

/// The four SHORTs of the sound MakerNote's second entry, stored out of
/// line.
pub(super) const SHORTS: [u16; 4] = [10, 20, 30, 40];

/// A Sony file in byte order `order`, as a builder: IFD0 holds Make and
/// points at an Exif IFD, which holds ExifVersion; and IFD0 and the
/// Exif IFD.
pub(super) fn sony(order: Order) -> (TiffBuilder, IfdId, IfdId) {
    let mut builder = TiffBuilder::new(order);
    let ifd0 = builder.ifd();
    let exif = builder.ifd();
    builder.ascii(ifd0, MAKE, "SONY").exif(ifd0, exif);
    builder.undefined(exif, 0x9000, b"0231");
    (builder, ifd0, exif)
}

/// Adds to `builder` a MakerNote IFD after `prefix`, that nothing points
/// at, holding a SHORT under [`FIRST`], which the entry holds, and
/// [`SHORTS`] under [`SECOND`], stored out of line; and returns it.
pub(super) fn sound_ifd(builder: &mut TiffBuilder, prefix: &[u8]) -> IfdId {
    let makernote = builder.ifd();
    builder
        .prefix(makernote, prefix)
        .short(makernote, FIRST, &[7])
        .short(makernote, SECOND, &SHORTS);
    makernote
}

/// Adds to `exif` a MakerNote of type `typ` and `count` values, whose
/// value field holds `at`.
pub(super) fn makernote_at(builder: &mut TiffBuilder, exif: IfdId, typ: u16, count: u64, at: u64) {
    let count = u32::try_from(count).unwrap();
    let at = u32::try_from(at).unwrap();
    builder.raw(exif, MAKER_NOTE, typ, count, RawValue::Offset(at));
}

/// The file `bytes`, read into a source and a tree as opening a file
/// reads it.
pub(super) fn opened(bytes: Vec<u8>) -> (Src, Tree) {
    let mut src = Source::new(Cursor::new(bytes)).unwrap();
    let file_block = Block::file(src.len());
    let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
    (src, tree)
}

/// What [`read`] gives for the file `bytes` under `limits`, which must
/// not be an error, and the source to read its values through.
pub(super) fn read_with(bytes: Vec<u8>, limits: &Limits) -> (Src, Option<MakerNote>) {
    let (mut src, tree) = opened(bytes);
    let makernote = read(&mut src, &tree, limits).unwrap();
    (src, makernote)
}

/// As [`read_with`], under the default limits.
pub(super) fn read_file(bytes: Vec<u8>) -> (Src, Option<MakerNote>) {
    read_with(bytes, &Limits::default())
}

/// A Sony file in byte order `order` whose MakerNote, a sound IFD after
/// the `SONY DSC` header, starts at `start`, an even offset: an IFD
/// that nothing points at, before the MakerNote, holds bytes that push
/// it there.
pub(super) fn far_file(order: Order, start: u64) -> (Built, IfdId) {
    far_file_with(order, start, |builder| {
        sound_ifd(builder, b"SONY DSC \0\0\0")
    })
}

/// As [`far_file`], with the MakerNote IFD that `makernote` adds to the
/// builder and returns, after its prefix, if it has one.
pub(super) fn far_file_with(
    order: Order,
    start: u64,
    makernote: impl FnOnce(&mut TiffBuilder) -> IfdId,
) -> (Built, IfdId) {
    let filler_entry = |builder: &mut TiffBuilder, filler: IfdId, len: u64| {
        let len = usize::try_from(len).unwrap();
        builder.undefined(filler, FIRST, &vec![0; len]);
    };
    let (mut builder, _, exif) = sony(order);
    let filler = builder.ifd();
    let ifd = makernote(&mut builder);
    builder.undefined_ifd(exif, MAKER_NOTE, ifd);
    let mut probe = builder.clone();
    filler_entry(&mut probe, filler, 8);
    // The filler's bytes start after its one entry, at an even offset,
    // and the MakerNote's block right after them.
    let bytes_at = probe.build().ifd_offset(filler) + 2 + 12 + 4;
    filler_entry(&mut builder, filler, start - bytes_at);
    let built = builder.build();
    assert_eq!(built.ifd_block(ifd).start, start);
    (built, ifd)
}

/// What a test adds to a MakerNote IFD, one of several cases.
pub(super) type Tags<'a> = &'a dyn Fn(&mut TiffBuilder, IfdId);

/// The frame that the ILCE-7M4's FocusLocation records, its width and
/// height (public sample 6929).
pub(super) const FRAME_7M4: [u16; 2] = [7008, 4672];

/// The center that the ILCE-7M4's FocusLocation records in
/// [`FRAME_7M4`], its x and y (sample 6929).
pub(super) const CENTER_7M4: [u16; 2] = [3832, 2102];

/// The area that the ILCE-7M4's FocusFrameSize records, its width and
/// height (sample 6929).
pub(super) const AREA_7M4: [u16; 2] = [350, 351];

/// FocusFrameSize's six bytes for an area of `width` by `height`, then
/// `third`, as 16-bit numbers in byte order `order`.
pub(super) fn frame_size(order: Order, [width, height]: [u16; 2], third: u16) -> Vec<u8> {
    [order.u16(width), order.u16(height), order.u16(third)].concat()
}

/// FocusLocation's four SHORTs for a frame `frame` and a center
/// `center`.
pub(super) fn location_of([width, height]: [u16; 2], [x, y]: [u16; 2]) -> [u16; 4] {
    [width, height, x, y]
}

/// Adds to `makernote`, in a file of byte order `order`, the ILCE-7M4's
/// tags as the sample 6929 has them: FocusMode 3 (AF-C), FocusLocation,
/// FocusFrameSize with 257 as its third number, FileFormat and
/// SonyModelID.
pub(super) fn tags_7m4(builder: &mut TiffBuilder, makernote: IfdId, order: Order) {
    tags_7m4_with(builder, makernote, order, Some(3), AREA_7M4);
}

/// As [`tags_7m4`], with FocusMode `mode`, or none, and an area of
/// `area` in FocusFrameSize. An IFD keeps every entry it is given, so a
/// test that wants another value of a tag writes it here, never a
/// second entry of the same tag.
pub(super) fn tags_7m4_with(
    builder: &mut TiffBuilder,
    makernote: IfdId,
    order: Order,
    mode: Option<u8>,
    area: [u16; 2],
) {
    if let Some(mode) = mode {
        builder.byte(makernote, FOCUS_MODE, &[mode]);
    }
    builder
        .short(
            makernote,
            FOCUS_LOCATION,
            &location_of(FRAME_7M4, CENTER_7M4),
        )
        .undefined(makernote, FOCUS_FRAME_SIZE, &frame_size(order, area, 257))
        // FileFormat and SonyModelID, which are not read.
        .byte(makernote, 0xB000, &[4, 0, 1, 0])
        .short(makernote, 0xB001, &[388]);
}

/// A Sony file in byte order `order` whose MakerNote, after `prefix`,
/// holds what `tags` adds to its IFD: the file, read into a source, and
/// its MakerNote, which must be one.
pub(super) fn focus_file(
    order: Order,
    prefix: &[u8],
    tags: impl FnOnce(&mut TiffBuilder, IfdId),
) -> (Src, MakerNote) {
    let (mut builder, _, exif) = sony(order);
    let makernote = builder.ifd();
    builder.prefix(makernote, prefix);
    tags(&mut builder, makernote);
    builder.undefined_ifd(exif, MAKER_NOTE, makernote);
    let (src, found) = read_file(builder.build().bytes);
    (src, found.expect("a MakerNote"))
}

/// The focus centered at `center` in `frame`, with an area of `area`
/// when there is one, and nothing said about whether focus was
/// confirmed.
pub(super) fn expected(frame: [u16; 2], center: [u16; 2], area: Option<[u16; 2]>) -> Focus {
    let [width, height] = frame.map(u32::from);
    let [x, y] = center.map(u32::from);
    let focus = Focus::new(
        Size { width, height },
        Point { x, y },
        FocusOrigin::Recorded,
    )
    .expect("a usable center");
    match area.map(|area| area.map(u32::from)) {
        Some([width, height]) => focus
            .with_size(Size { width, height })
            .expect("a usable area"),
        None => focus,
    }
}

/// The ILCE-7M4's focus point: [`FRAME_7M4`], [`CENTER_7M4`] and
/// [`AREA_7M4`].
pub(super) fn focus_7m4() -> Focus {
    expected(FRAME_7M4, CENTER_7M4, Some(AREA_7M4))
}

/// The settings that the standard tags of a file set to daylight might
/// give: Exif's daylight white balance, aperture priority,
/// multi-segment metering, a flash that did not fire, set off, and
/// sRGB.
pub(super) fn exif_settings() -> CameraSettings {
    CameraSettings::default()
        .with_white_balance(WhiteBalance::default().with_mode(WhiteBalanceMode::Daylight))
        .with_exposure_program(ExposureProgram::AperturePriority)
        .with_metering_mode(MeteringMode::MultiSegment)
        .with_flash(Flash::not_fired().with_mode(FlashMode::Off))
        .with_color_space(ColorSpace::Srgb)
}

/// The fine-tuning of `amber_blue` and `green_magenta` whole steps,
/// each over 1, as Sony's are read.
pub(super) fn steps(amber_blue: i32, green_magenta: i32) -> WhiteBalanceFineTune {
    let step = |n| SignedRational::new(n, 1).expect("a denominator of 1");
    WhiteBalanceFineTune::new(step(amber_blue), step(green_magenta))
}

/// Adds to `ifd` every settings tag the reader reads that the ILCE-7M2
/// records, as one of its frames might record them: shot under a
/// chosen color temperature of 3200 K, shifted three steps towards
/// amber, with the electronic front curtain on, in AF-C with the
/// flexible spot, the stabilization on, one frame for each press, the
/// flash not fired and its compensation at zero, as a raw file written
/// with a JPEG beside it, whose JPEG quality the body records in no
/// plain tag, under a Creative Style with its contrast, saturation and
/// sharpness at 0, with the shading and chromatic aberration
/// compensations on auto and the distortion compensation off, as most
/// of its files hold them, and with no scene, in one of the program,
/// priority and manual modes.
///
/// The ILCE-7M2 records no ExposureStandardAdjustment and no Quality2,
/// so neither is added: the tests of the exposure fine-tuning and the
/// JPEG quality add them. CreativeStyle's text, which the body records,
/// is not added either: its value would lie after the fine-tuning's,
/// which a test needs to be the block's last. The tests of the picture
/// style add it.
pub(super) fn settings_tags(builder: &mut TiffBuilder, ifd: IfdId) {
    builder
        .long(ifd, QUALITY, &[6])
        .srational(ifd, FLASH_EXPOSURE_COMP, &[(0, 10)])
        .long(ifd, WHITE_BALANCE, &[1])
        .slong(ifd, FINE_TUNE, &[3, 0])
        .long(ifd, FLASH_ACTION, &[0])
        .long(ifd, ELECTRONIC_FRONT_CURTAIN, &[1])
        .byte(ifd, FOCUS_MODE, &[3])
        .byte(ifd, AF_AREA_MODE, &[1])
        .long(ifd, COLOR_TEMPERATURE, &[3200])
        .long(ifd, IMAGE_STABILIZATION, &[1])
        .short(ifd, JPEG_QUALITY, &[65535])
        .short(ifd, RELEASE_MODE, &[0])
        .slong(ifd, CONTRAST, &[0])
        .slong(ifd, SATURATION, &[0])
        .slong(ifd, SHARPNESS, &[0])
        .long(ifd, DYNAMIC_RANGE_OPTIMIZER, &[3])
        .long(ifd, AUTO_HDR, &[0])
        .short(ifd, HIGH_ISO_NOISE_REDUCTION, &[0])
        .long(ifd, LONG_EXPOSURE_NOISE_REDUCTION, &[1])
        .long(ifd, MULTI_FRAME_NOISE_REDUCTION, &[0])
        .long(ifd, SHADING_COMPENSATION, &[2])
        .long(ifd, CHROMATIC_ABERRATION_COMPENSATION, &[2])
        .long(ifd, DISTORTION_COMPENSATION, &[0])
        .long(ifd, SCENE_MODE, &[0]);
}

/// What [`settings_tags`] gives, from `settings`, for an E-mount body
/// such as the ILCE-7M2: AF-C, the flexible spot as a single point,
/// the stabilization on, a single frame and no bracketing, and, where
/// `settings` holds a flash, a compensation of zero, a Creative Style
/// at 0, with no name, the D-Range Optimizer on auto and Auto HDR off.
/// The high ISO noise reduction's 0, which a raw file holds where its
/// JPEG holds the step, gives none. The long exposure noise reduction
/// is on, as the ILCE-7M2's 1 records it, and the multi-frame one
/// off. The shading and chromatic aberration compensations are auto,
/// and the distortion compensation off. FlashAction's 0 names no
/// source, Quality's 6 and JPEGQuality's 65535 no JPEG quality, and
/// SceneMode's 0 no scene.
pub(super) fn with_settings_tags(settings: CameraSettings) -> CameraSettings {
    let white_balance = WhiteBalance::default()
        .with_mode(WhiteBalanceMode::ColorTemperature)
        .with_color_temperature(3200)
        .with_fine_tune(steps(-3, 0));
    let mut settings = settings
        .with_white_balance(white_balance)
        .with_electronic_front_curtain_setting(true)
        .with_focus_mode(FocusMode::Continuous)
        .with_focus_area_mode(FocusAreaMode::Single)
        .with_stabilization(Stabilization::on())
        .with_release_mode(ReleaseMode::Single)
        .with_bracketing(Bracketing::Off)
        .with_picture_style(
            CreativeStyle {
                name: None,
                contrast: Some(0),
                saturation: Some(0),
                sharpness: Some(0),
            }
            .into(),
        )
        .with_dynamic_range_optimization(DRangeOptimizer::Auto.into())
        .with_high_dynamic_range(AutoHdr::off().into())
        .with_long_exposure_noise_reduction(LongExposureNoiseReduction::On)
        .with_multi_frame_noise_reduction(false)
        .with_vignetting_correction(LensCompensation::Auto.into())
        .with_chromatic_aberration_correction(LensCompensation::Auto.into())
        .with_distortion_correction(LensCompensation::Off.into());
    if let Some(flash) = settings.flash {
        let zero = SignedRational::new(0, 10).expect("a denominator of 10");
        settings = settings.with_flash(flash.with_compensation(zero));
    }
    settings
}

/// The exposure time 1/256 s as 0x9050 stores it, 6144 little-endian:
/// 2^(16 − 6144/256) seconds. Exif's nominal 1/250 s, [`EXIF_TIME`],
/// agrees with it.
pub(super) const STORED_TIME: [u8; 2] = [0x00, 0x18];

/// The exposure time Exif records for the records below: 10/2500 s.
pub(super) const EXIF_TIME: Rational = Rational {
    numerator: 10,
    denominator: 2500,
};

/// 12,345 in the low 24 bits, little-endian, under a high byte of 7,
/// which is not part of the count.
pub(super) const COUNT: [u8; 4] = [0x39, 0x30, 0x00, 0x07];

/// A plain 0x9050 record of 300 bytes, all 0x11, so that a count
/// read at a wrong place is 0x111111, but [`STORED_TIME`] at
/// `time_at` and `count`'s four bytes at `count_at`.
pub(super) fn plain_9050(time_at: usize, count_at: usize, count: [u8; 4]) -> Vec<u8> {
    let mut plain = vec![0x11; 300];
    plain[time_at..time_at + 2].copy_from_slice(&STORED_TIME);
    plain[count_at..count_at + 4].copy_from_slice(&count);
    plain
}
