// SPDX-License-Identifier: GPL-3.0-or-later

//! What the unit tests of more than one file of the standard tags' reader
//! share, with the helpers those build on: the file of a Z 9 and what it
//! gives, values too long to read, and readers of files built in code.

use super::{Standard, read};
// The fixtures name each tag by its number, as a file stores it; the
// reader names it by its rule.
use crate::containers::tiff::tags::*;
use crate::containers::tiff::{Block, walk};
use crate::datetime::DateTime;
use crate::formats::testing;
use crate::io::Source;
use crate::limits::Limits;
use crate::metadata::Metadata;
use crate::metadata::camera::Camera;
use crate::metadata::camera_settings::CameraSettings;
use crate::metadata::camera_settings::exposure_control::{ExposureProgram, MeteringMode};
use crate::metadata::camera_settings::flash::Flash;
use crate::metadata::camera_settings::white_balance::{WhiteBalance, WhiteBalanceMode};
use crate::metadata::exposure::Exposure;
use crate::metadata::lens::Lens;
use crate::orientation::Orientation;
use crate::rational::Rational;
use crate::testing::{fraction, signed_fraction};
use crate::tiff_builder::{ASCII, IfdId, Order, RawValue, TiffBuilder};
use std::io::Cursor;

/// The text values of a Z 9 file, each with its tag: IFD0's, then the
/// Exif IFD's. The software, the time and the lens are those of the
/// public Z 9 sample 5147; the serial numbers are made up, the lens's
/// with the two spaces the Z 9 pads its eight digits with.
pub(super) const IFD0_TEXT: [(u16, &str); 3] = [
    (MAKE, "NIKON CORPORATION"),
    (MODEL, "NIKON Z 9"),
    (SOFTWARE, "Ver.01.00"),
];
/// See [`IFD0_TEXT`]. The LensModel is stored padded, as
/// [`z9_bytes_except`] says. The digitized time repeats the capture
/// time, as the Z 9 writes it.
pub(super) const EXIF_TEXT: [(u16, &str); 10] = [
    (BODY_SERIAL_NUMBER, "1234567"),
    (DATE_TIME_ORIGINAL, "2022:02:05 13:46:41"),
    (SUB_SEC_TIME_ORIGINAL, "85"),
    (OFFSET_TIME_ORIGINAL, "-05:00"),
    (DATE_TIME_DIGITIZED, "2022:02:05 13:46:41"),
    (SUB_SEC_TIME_DIGITIZED, "85"),
    (OFFSET_TIME_DIGITIZED, "-05:00"),
    (LENS_MAKE, "NIKON"),
    (LENS_MODEL, "NIKKOR Z 14-30mm f/4 S"),
    (LENS_SERIAL_NUMBER, "12345678  "),
];

/// The Z 9 file's LensSpecification: 14-30 mm, f/4 at both ends, as
/// the public sample 5147 records it.
pub(super) const Z9_LENS_SPECIFICATION: [(u32, u32); 4] =
    [(140, 10), (300, 10), (400, 100), (400, 100)];

/// How many bytes, with the NULs that end and pad it, the Z 9 stores
/// its LensModel in: 65 on the public sample 5147, whatever the name.
const Z9_LENS_MODEL_COUNT: usize = 65;

/// `model` as the Z 9 stores a LensModel: followed by NULs up to
/// [`Z9_LENS_MODEL_COUNT`] bytes, less the NUL the builder adds.
pub(super) fn padded_lens_model(model: &str) -> String {
    let mut padded = model.to_owned();
    padded.extend(std::iter::repeat_n(
        '\0',
        Z9_LENS_MODEL_COUNT - 1 - model.len(),
    ));
    padded
}

/// What adds one exposure value to the Exif IFD: given the builder,
/// the Exif IFD and the value's tag.
type AddExposure = fn(&mut TiffBuilder, IfdId, u16);

/// The exposure values of the Z 9 file's Exif IFD, each with its tag
/// and what adds it: those of the public Z 9 sample 5147, each of the
/// type the Z 9 writes.
pub(super) const EXIF_EXPOSURE: [(u16, AddExposure); 7] = [
    (EXPOSURE_TIME, |builder, exif, tag| {
        builder.rational(exif, tag, &[(10, 3200)]);
    }),
    (F_NUMBER, |builder, exif, tag| {
        builder.rational(exif, tag, &[(900, 100)]);
    }),
    (PHOTOGRAPHIC_SENSITIVITY, |builder, exif, tag| {
        builder.short(exif, tag, &[64]);
    }),
    (RECOMMENDED_EXPOSURE_INDEX, |builder, exif, tag| {
        builder.long(exif, tag, &[64]);
    }),
    (EXPOSURE_BIAS_VALUE, |builder, exif, tag| {
        builder.srational(exif, tag, &[(0, 6)]);
    }),
    (FOCAL_LENGTH, |builder, exif, tag| {
        builder.rational(exif, tag, &[(180, 10)]);
    }),
    (FOCAL_LENGTH_IN_35MM_FILM, |builder, exif, tag| {
        builder.short(exif, tag, &[18]);
    }),
];

/// The camera settings of the Z 9 file's Exif IFD, each with its tag,
/// each one SHORT: those of the public Z 9 sample 5147, the program 2,
/// center-weighted metering, a flash that did not fire and recorded no
/// mode, and auto white balance, with the LightSource 0, "unknown",
/// beside it. Like every Nikon raw file checked, the sample records no
/// ColorSpace.
pub(super) const EXIF_SETTINGS: [(u16, u16); 5] = [
    (EXPOSURE_PROGRAM, 2),
    (METERING_MODE, 2),
    (FLASH, 0),
    (WHITE_BALANCE, 0),
    (LIGHT_SOURCE, 0),
];

/// The camera settings of the Z 9 file, as [`EXIF_SETTINGS`] records
/// them.
fn z9_settings() -> CameraSettings {
    CameraSettings {
        exposure_program: Some(ExposureProgram::Program),
        metering_mode: Some(MeteringMode::CenterWeighted),
        flash: Some(Flash::not_fired()),
        white_balance: WhiteBalance {
            mode: Some(WhiteBalanceMode::Auto),
            ..WhiteBalance::default()
        },
        ..CameraSettings::default()
    }
}

/// More bytes than the 1 MiB one value may take under the default
/// limits.
pub(super) const TOO_LONG: u32 = 1024 * 1024 + 1;

/// A little-endian file whose IFD0 holds the Orientation 8 and
/// [`IFD0_TEXT`], and whose Exif IFD holds [`EXIF_TEXT`], with the
/// LensModel padded by [`padded_lens_model`], [`EXIF_EXPOSURE`],
/// [`EXIF_SETTINGS`] and [`Z9_LENS_SPECIFICATION`], all but tag
/// `except`. `change` is then given the builder and the IDs of IFD0 and
/// of the Exif IFD, to add what the test needs in its place.
pub(super) fn z9_bytes_except(
    except: u16,
    change: impl FnOnce(&mut TiffBuilder, IfdId, IfdId),
) -> Vec<u8> {
    let mut builder = TiffBuilder::new(Order::Little);
    let ifd0 = builder.ifd();
    let exif = builder.ifd();
    builder.exif(ifd0, exif).short(ifd0, ORIENTATION, &[8]);
    for (ifd, values) in [(ifd0, &IFD0_TEXT[..]), (exif, &EXIF_TEXT[..])] {
        for &(tag, text) in values.iter().filter(|(tag, _)| *tag != except) {
            if tag == LENS_MODEL {
                builder.ascii(ifd, tag, &padded_lens_model(text));
            } else {
                builder.ascii(ifd, tag, text);
            }
        }
    }
    for &(tag, add) in EXIF_EXPOSURE.iter().filter(|(tag, _)| *tag != except) {
        add(&mut builder, exif, tag);
    }
    for &(tag, code) in EXIF_SETTINGS.iter().filter(|(tag, _)| *tag != except) {
        builder.short(exif, tag, &[code]);
    }
    if except != LENS_SPECIFICATION {
        builder.rational(exif, LENS_SPECIFICATION, &Z9_LENS_SPECIFICATION);
    }
    change(&mut builder, ifd0, exif);
    builder.build().bytes
}

/// The metadata read from `bytes`; the reader must succeed.
pub(super) fn read_bytes(bytes: Vec<u8>) -> Metadata {
    let mut src = Source::new(Cursor::new(bytes)).unwrap();
    let file_block = Block::file(src.len());
    let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
    read(&mut src, &tree).unwrap().metadata
}

/// The metadata of [`z9_bytes_except`]'s file.
pub(super) fn z9_except(
    except: u16,
    change: impl FnOnce(&mut TiffBuilder, IfdId, IfdId),
) -> Metadata {
    read_bytes(z9_bytes_except(except, change))
}

/// The metadata of the Z 9 file whole: tag 0, which it does not hold,
/// is the one left out.
pub(super) fn z9_file() -> Metadata {
    z9_except(0, |_, _, _| {})
}

/// The capture time of the Z 9 file, with the fraction of a second and
/// the offset from UTC each when `Some`.
pub(super) fn z9_time(subsec: Option<&[u8]>, offset: Option<&[u8]>) -> Option<DateTime> {
    DateTime::from_exif(b"2022:02:05 13:46:41", subsec, offset)
}

/// The exposure of the Z 9 file, as [`EXIF_EXPOSURE`] records it:
/// 1/320 s at f/9, 18 mm, 18 mm in 35 mm terms too, and ISO 64, with no
/// compensation.
pub(super) fn z9_exposure() -> Exposure {
    Exposure {
        iso: Some(64),
        exposure_time: Some(fraction(10, 3200)),
        f_number: Some(fraction(900, 100)),
        focal_length: Some(fraction(180, 10)),
        focal_length_in_35mm_film: Some(18),
        exposure_bias: Some(signed_fraction(0, 6)),
        subject_distance: None,
    }
}

/// The lens of the Z 9 file, as [`EXIF_TEXT`] and
/// [`Z9_LENS_SPECIFICATION`] record it, with `change` made to its
/// values.
pub(super) fn z9_lens_with(change: impl FnOnce(&mut LensValues)) -> Lens {
    let mut values = LensValues {
        recorded_make: Some("NIKON".to_owned()),
        recorded_model: Some("NIKKOR Z 14-30mm f/4 S".to_owned()),
        serial_number: Some("12345678".to_owned()),
        range: [
            Some(fraction(140, 10)),
            Some(fraction(300, 10)),
            Some(fraction(400, 100)),
            Some(fraction(400, 100)),
        ],
    };
    change(&mut values);
    values.lens()
}

/// The lens of the Z 9 file, every value read.
fn z9_lens() -> Lens {
    z9_lens_with(|_| {})
}

/// The values a [`Lens`] is built from, for a test to change one.
pub(super) struct LensValues {
    pub(super) recorded_make: Option<String>,
    pub(super) recorded_model: Option<String>,
    pub(super) serial_number: Option<String>,
    /// The shortest and longest focal length, then the f-number at
    /// each.
    pub(super) range: [Option<Rational>; 4],
}

impl LensValues {
    /// No value: the values of a file that describes no lens.
    pub(super) fn none() -> Self {
        Self {
            recorded_make: None,
            recorded_model: None,
            serial_number: None,
            range: [None; 4],
        }
    }

    /// The lens these values describe.
    pub(super) fn lens(self) -> Lens {
        let mut lens = Lens {
            recorded_make: self.recorded_make,
            recorded_model: self.recorded_model,
            serial_number: self.serial_number,
            ..Lens::default()
        };
        lens.set_range(self.range);
        lens
    }
}

/// The camera the Z 9 file names: its Make, its Model and its serial
/// number.
pub(super) fn z9_camera() -> Camera {
    Camera {
        recorded_make: Some("NIKON CORPORATION".to_owned()),
        recorded_model: Some("NIKON Z 9".to_owned()),
        serial_number: Some("1234567".to_owned()),
        owner_name: None,
    }
}

/// What the Z 9 file gives, every value read.
pub(super) fn z9_expected() -> Metadata {
    Metadata {
        camera: z9_camera(),
        software: Some("Ver.01.00".to_owned()),
        capture_time: z9_time(Some(b"85"), Some(b"-05:00")),
        digitized_time: z9_time(Some(b"85"), Some(b"-05:00")),
        orientation: Orientation::Rotate270,
        exposure: z9_exposure(),
        camera_settings: z9_settings(),
        lens: z9_lens(),
        ..Metadata::default()
    }
}

/// The Z 9 file's metadata with the lens `lens` instead of its own.
pub(super) fn z9_expected_with_lens(lens: Lens) -> Metadata {
    Metadata {
        lens,
        ..z9_expected()
    }
}

/// The Z 9 file's metadata with the exposure `exposure` instead of its
/// own.
pub(super) fn z9_expected_with(exposure: Exposure) -> Metadata {
    Metadata {
        exposure,
        ..z9_expected()
    }
}

/// Where a text is read from: IFD0 or the Exif IFD.
#[derive(Clone, Copy, Debug)]
pub(super) enum In {
    Ifd0,
    Exif,
}

/// The metadata of a file whose IFD or Exif IFD, as `at` says, holds
/// what `add` adds, given the builder and that IFD's ID.
pub(super) fn with_text(at: In, add: impl FnOnce(&mut TiffBuilder, IfdId)) -> Metadata {
    let (mut src, tree) = testing::file(|builder, ifd0| {
        let exif = builder.ifd();
        builder.exif(ifd0, exif);
        add(builder, if matches!(at, In::Ifd0) { ifd0 } else { exif });
    });
    read(&mut src, &tree).unwrap().metadata
}

/// Gives `ifd` tag `tag` as ASCII with [`TOO_LONG`] bytes at offset
/// 4096, and makes the file long enough to hold them: a value that lies
/// inside the file and cannot be read.
pub(super) fn too_long(builder: &mut TiffBuilder, ifd: IfdId, tag: u16) {
    too_long_of(builder, ifd, tag, ASCII, 1);
}

/// As [`too_long`], with values of type `typ`, of `size` bytes each:
/// as many as take at least [`TOO_LONG`] bytes.
pub(super) fn too_long_of(builder: &mut TiffBuilder, ifd: IfdId, tag: u16, typ: u16, size: u32) {
    let count = TOO_LONG.div_ceil(size);
    builder.raw(ifd, tag, typ, count, RawValue::Offset(4096));
    builder.pad_to(4096 + u64::from(count) * u64::from(size));
}

/// What [`read`] reads from a little-endian file whose IFD0 holds the
/// Make `SONY` and what `build` adds, given the builder and IFD0.
pub(super) fn standard_of(build: impl FnOnce(&mut TiffBuilder, IfdId)) -> Standard {
    let (mut src, tree) = testing::file(|builder, ifd| {
        builder.ascii(ifd, MAKE, "SONY");
        build(builder, ifd);
    });
    read(&mut src, &tree).unwrap()
}

/// The metadata of [`standard_of`]'s file.
pub(super) fn metadata_of(build: impl FnOnce(&mut TiffBuilder, IfdId)) -> Metadata {
    standard_of(build).metadata
}
