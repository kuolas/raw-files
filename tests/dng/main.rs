// SPDX-License-Identifier: GPL-3.0-or-later

//! The DNG reader from outside the crate, on small files built in code:
//! which directory gives the raw size, which previews a file lists, and what
//! reading its raw data says. Then the real DNG sample files, when they have
//! been downloaded (see [`support::samples::path`]).
//!
//! The expected values of the real files are in files of their own:
//!
//! - `samples.rs`: the previews;
//! - `metadata.rs`: the metadata;
//! - `entries.rs`: the directories and the counts of their entries;
//! - `raw.rs`: the image the raw data decodes to, or what it is refused as.

mod entries;
mod metadata;
mod raw;
mod samples;
#[path = "../support/mod.rs"]
mod support;

use entries::ENTRIES;
use metadata::METADATA;
use raw::{ACTIVE_AREAS, OPCODE_LISTS, RAW};
use raw_files::{
    CameraFile, Directory, ErrorKind, Format, OpcodeParameters, OpcodeStage, Point, PreviewFormat,
    RawCompression, RawImage, Rectangle, Size, Xmp,
};
use samples::SAMPLES;
use support::dng::{CROP_SIZE, DngFile, EXPOSURE_TIME, PACKET, PREVIEW_SIZE, RAW_SIZE, dng_file};
use support::samples::{
    Folder, check, check_entries, check_every, check_metadata, check_raw, check_tables, path, sides,
};
use support::tiff_builder::ORDERS;

#[test]
fn a_dng_opens_as_one_whatever_its_make() {
    for order in ORDERS {
        for make in ["NIKON CORPORATION", "SONY", "HASSELBLAD", "Canon", ""] {
            let built = dng_file(order, make);
            let file = CameraFile::from_bytes(&built.bytes).unwrap();
            assert_eq!(file.format(), Format::Dng, "{order:?} {make}");
            assert!(file.format().is_raw());
        }
    }
}

#[test]
fn a_dng_gives_its_previews_its_metadata_and_its_entries() {
    for order in ORDERS {
        let DngFile {
            bytes,
            pixels,
            jpeg,
        } = dng_file(order, "SONY");
        let file = CameraFile::from_bytes(&bytes).unwrap();
        // The pixels of IFD0 and the JPEG of the second SubIFD. The enhanced
        // image, larger than the raw data, is neither a preview nor the raw
        // data.
        let given: Vec<_> = file
            .previews()
            .iter()
            .map(|preview| (preview.format(), preview.size(), preview.byte_range().start))
            .collect();
        let expected = [
            (PreviewFormat::Rgb8, size(PREVIEW_SIZE), pixels),
            (
                PreviewFormat::Jpeg,
                Size {
                    width: 160,
                    height: 120,
                },
                jpeg,
            ),
        ];
        assert_eq!(given, expected, "{order:?}");
        assert_eq!(file.metadata().raw_size(), Some(size(RAW_SIZE)));
        assert_eq!(file.metadata().image_size(), Some(size(CROP_SIZE)));
        let time = file.metadata().exposure().exposure_time().unwrap();
        assert_eq!((time.numerator, time.denominator), EXPOSURE_TIME);
        let packet = Xmp::from_bytes(PACKET.as_bytes()).unwrap();
        assert_eq!(file.metadata().xmp(), Some(&packet));
        let settings = file.metadata().camera_settings();
        assert_eq!(settings.raw_bit_depth(), Some(16));
        assert_eq!(settings.raw_compression(), Some(RawCompression::Lossless));
        assert_eq!(
            file.entries().directories(),
            [
                Directory::Ifd(0),
                Directory::SubIfd(0),
                Directory::SubIfd(1),
                Directory::SubIfd(2),
            ]
        );
    }
}

/// `(width, height)` as a [`Size`].
fn size((width, height): (u32, u32)) -> Size {
    Size { width, height }
}

#[test]
fn raw_data_that_is_refused_costs_nothing_else() {
    for order in ORDERS {
        let built = dng_file(order, "SONY");
        let file = CameraFile::from_bytes(&built.bytes).unwrap();
        let error = file.read_raw_image().unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Unsupported);
        assert_eq!(
            error.to_string(),
            "the raw data records no color filter pattern that raw-files reads"
        );
        let preview = file.largest_preview().unwrap();
        assert!(file.read_preview(&preview).is_ok());
    }
}

#[test]
fn every_dng_sample_opens_with_the_previews_the_notes_predict() {
    check_every(
        SAMPLES,
        |sample| sample.file,
        |sample| check(sample, Format::Dng, Folder::Samples),
    );
}

#[test]
fn every_dng_sample_gives_its_metadata() {
    check_every(
        METADATA,
        |expected| expected.file,
        |expected| check_metadata(expected, Format::Dng, Folder::Samples),
    );
}

#[test]
fn every_dng_samples_raw_data_decodes_or_is_refused_by_name() {
    check_every(RAW, |expected| expected.file, check_raw);
}

#[test]
fn every_dng_mosaic_gives_the_active_area_its_file_records() {
    check_every(
        ACTIVE_AREAS,
        |&(file, _)| file,
        |&(file, expected)| {
            let Some(path) = path(file) else {
                return;
            };
            let image = CameraFile::open(&path).unwrap().read_raw_image();
            let Ok(Some(RawImage::Mosaic(mosaic))) = image else {
                panic!("{file}: no mosaic");
            };
            let given = mosaic.active_area().map(sides);
            assert_eq!(given, expected, "{file}");
        },
    );
}

#[test]
fn every_dng_sample_gives_the_opcode_lists_its_file_holds() {
    for (file, _, _) in OPCODE_LISTS {
        assert!(RAW.iter().any(|row| row.file == *file), "{file}: no sample");
    }
    check_every(
        RAW,
        |expected| expected.file,
        |expected| {
            let file = expected.file;
            let Some(path) = path(file) else {
                return;
            };
            let Ok(Some(image)) = CameraFile::open(&path).unwrap().read_raw_image() else {
                return;
            };
            for stage in [
                OpcodeStage::Stored,
                OpcodeStage::Linearized,
                OpcodeStage::Demosaiced,
            ] {
                let list = match &image {
                    RawImage::Mosaic(mosaic) => mosaic.opcode_list(stage),
                    RawImage::LinearRaw(image) => image.opcode_list(stage),
                    RawImage::Monochrome(image) => image.opcode_list(stage),
                    other => panic!("{file}: a kind no DNG gives: {other:?}"),
                };
                let given = list.map(|list| {
                    assert_eq!(list.missing_opcodes(), 0, "{file}, {stage:?}");
                    let opcodes = list.opcodes().iter();
                    opcodes
                        .map(|opcode| {
                            let len = opcode.parameter_bytes().len();
                            (opcode.id(), opcode.version(), opcode.flags(), len)
                        })
                        .collect::<Vec<_>>()
                });
                let expected = OPCODE_LISTS
                    .iter()
                    .find(|row| (row.0, row.1) == (file, stage))
                    .map(|row| row.2.to_vec());
                assert_eq!(given, expected, "{file}, {stage:?}");
            }
        },
    );
}

/// The image of `file`, a sample. `None` when it is not downloaded.
fn image(file: &str) -> Option<RawImage> {
    let image = CameraFile::open(path(file)?).unwrap().read_raw_image();
    Some(image.unwrap().unwrap())
}

/// The numbers are from a script that reads the bytes apart from raw-files.
#[test]
fn the_dng_samples_opcodes_give_their_parameters() {
    if let Some(RawImage::Mosaic(mosaic)) = image("lg-h870.dng") {
        let list = mosaic.opcode_list(OpcodeStage::Stored).unwrap();
        let Some(OpcodeParameters::FixBadPixelsConstant(fix)) = list.opcodes()[0].parameters()
        else {
            panic!("no constant");
        };
        assert_eq!((fix.constant(), fix.bayer_phase()), (0, 1));
    }

    // A map for each place of a 2 × 2 tile, of one point, over an area larger than
    // the picture.
    if let Some(RawImage::LinearRaw(raw)) = image("samsung-galaxy-s23.dng") {
        let list = raw.opcode_list(OpcodeStage::Linearized).unwrap();
        let corners = list.opcodes().iter().map(|opcode| {
            let Some(OpcodeParameters::GainMap(map)) = opcode.parameters() else {
                panic!("no gain map");
            };
            assert_eq!((map.area().row_pitch(), map.area().column_pitch()), (2, 2));
            assert_eq!(map.gains(), [1.0]);
            let area = map.area().rectangle();
            let Point { x, y } = area.top_left;
            assert_eq!((x + area.size.width, y + area.size.height), (5327, 2999));
            assert_eq!(map.gain_at(x, y, 0, raw.active_area().unwrap()), Some(1.0));
            (x, y)
        });
        assert_eq!(
            corners.collect::<Vec<_>>(),
            [(1, 0), (0, 0), (1, 1), (0, 1)]
        );
    }

    if let Some(RawImage::Mosaic(mosaic)) = image("sigma-fp-8bit.dng") {
        let list = mosaic.opcode_list(OpcodeStage::Demosaiced).unwrap();
        let [warp, map] = list.opcodes() else {
            panic!("not two opcodes");
        };
        let (Some(OpcodeParameters::WarpRectilinear(warp)), Some(OpcodeParameters::GainMap(map))) =
            (warp.parameters(), map.parameters())
        else {
            panic!("not a warp and a gain map");
        };
        assert_eq!(warp.coefficients().len(), 3);
        for set in warp.coefficients() {
            assert_eq!(set.radial(), [1.0, 0.0, 0.0, 0.0]);
            assert_eq!(set.tangential(), [0.0, 0.0]);
        }
        assert_eq!((warp.center_x(), warp.center_y()), (0.5, 0.5));
        let area = Rectangle {
            top_left: Point { x: 8, y: 5 },
            size: Size {
                width: 1920,
                height: 1080,
            },
        };
        assert_eq!(map.area().rectangle(), area);
        assert_eq!(map.map_plane_count(), 3);
        assert_eq!(map.gains().len(), 32 * 32 * 3);
        assert_eq!((map.spacing_x(), map.spacing_y()), (1.0 / 31.0, 1.0 / 31.0));
        assert_eq!(
            map.gain_at(1000, 301, 2, mosaic.active_area().unwrap()),
            Some(1.0)
        );
    }
}

#[test]
fn every_samples_entries_are_its_directories_with_their_counts() {
    check_every(ENTRIES, |expected| expected.file, check_entries);
}

#[test]
fn the_sample_list_and_every_table_name_the_same_dng_files() {
    // The list is compiled in, so this runs without any download.
    let normal =
        |files: Vec<&'static str>| files.into_iter().map(|file| (file, "normal")).collect();
    check_tables(
        "dng",
        &[
            (
                "previews",
                normal(SAMPLES.iter().map(|row| row.file).collect()),
            ),
            (
                "metadata",
                normal(METADATA.iter().map(|row| row.file).collect()),
            ),
            (
                "entries",
                normal(ENTRIES.iter().map(|row| row.file).collect()),
            ),
            ("raw data", normal(RAW.iter().map(|row| row.file).collect())),
        ],
    );
}
