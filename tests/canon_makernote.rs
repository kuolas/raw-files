// SPDX-License-Identifier: GPL-3.0-or-later

//! Canon's MakerNote through the public API, in each way a file holds one: a JPEG,
//! a TIFF picture, a DNG that a program merged, a DNG that Adobe's converter made
//! and a CR3. The files are built in code around one MakerNote
//! (`tests/support/canon_files.rs`), so each has to give the same values and the
//! same entries.

mod support;

use raw_files::{CameraFile, Directory, Format, Lens, LensIdentifier, Metadata, Value};
use support::canon::{EF_NUMBER, Note, RF_NUMBER, SERIAL, older, rf};
use support::canon_files::{converted_dng, in_every_file, merged_dng};
use support::dng::converted_file;
use support::fraction;
use support::tiff_builder::{Order, TiffBuilder};

/// The lens of 24 to 105 mm that both notes describe, with its name and number.
fn lens(name: &str, identifier: LensIdentifier) -> Lens {
    Lens::default()
        .with_recorded_model(name)
        .with_identifier(identifier)
        .with_min_focal_length(fraction(24, 1))
        .with_max_focal_length(fraction(105, 1))
}

/// Checks the values of `note` in every file by `check`, and that every file has the
/// entries of the first with the same values.
fn in_each(note: Note, check: fn(&Metadata, &str)) {
    let mut first: Option<Vec<(u16, Value)>> = None;
    for (name, bytes) in in_every_file(note) {
        let file = CameraFile::from_bytes(&bytes).unwrap();
        check(file.metadata(), name);
        let entries = file.entries().in_directory(Directory::MakerNote);
        let values: Vec<(u16, Value)> = entries
            .iter()
            .map(|entry| (entry.tag(), file.read_value(entry).unwrap()))
            .collect();
        assert_eq!(values.len(), first.as_ref().map_or(values.len(), Vec::len));
        assert!(values.len() >= 4, "{name}");
        assert_eq!(
            *first.get_or_insert_with(|| values.clone()),
            values,
            "{name}"
        );
        assert!(file.entries().skipped_directories().is_empty(), "{name}");
        // A CR3 lists the box's directory once, though its reader reads it twice over.
        let listed = file.entries().directories().iter();
        let listed = listed.filter(|&&listed| listed == Directory::MakerNote);
        assert_eq!(listed.count(), 1, "{name}");
    }
}

#[test]
fn an_early_bodys_makernote_gives_the_same_in_every_file() {
    in_each(older, |metadata, name| {
        let camera = metadata.camera();
        let serial = SERIAL.to_string();
        assert_eq!(camera.serial_number(), Some(serial.as_str()), "{name}");
        assert_eq!(camera.owner_name(), Some("Claude Monet"), "{name}");
        let identifier = LensIdentifier::CanonEf(EF_NUMBER);
        let expected = lens("EF24-105mm f/4L IS USM", identifier);
        assert_eq!(metadata.lens(), &expected, "{name}");
        let shown = metadata.lens().display_name();
        assert_eq!(shown.as_deref(), Some("EF24-105mm f/4L IS USM"), "{name}");
    });
}

#[test]
fn an_rf_bodys_makernote_gives_the_same_in_every_file() {
    in_each(rf, |metadata, name| {
        assert_eq!(metadata.camera().serial_number(), None, "{name}");
        assert_eq!(metadata.camera().owner_name(), None, "{name}");
        let identifier = LensIdentifier::CanonRf(RF_NUMBER);
        let expected = lens("RF24-105mm F4 L IS USM", identifier);
        assert_eq!(metadata.lens(), &expected, "{name}");
    });
}

#[test]
fn each_file_is_of_its_format() {
    let formats = in_every_file(rf).map(|(_, bytes)| {
        let file = CameraFile::from_bytes(&bytes).unwrap();
        file.format()
    });
    let expected = [
        Format::Jpeg,
        Format::Tiff,
        Format::Dng,
        Format::Dng,
        Format::Cr3,
    ];
    assert_eq!(formats, expected);
}

#[test]
fn a_dng_reads_the_makernote_under_exifs_tag_where_the_private_data_has_none() {
    let exif_tag = |bytes: &[u8]| {
        let file = CameraFile::from_bytes(bytes).unwrap();
        file.entries().entry(Directory::Exif, 0x927C).is_some()
    };
    assert!(exif_tag(&merged_dng(older)));
    assert!(!exif_tag(&converted_dng(older)));
    // Private data of another writer's holds none.
    let other = TiffBuilder::new(Order::Little);
    let file = support::dng::dng_file_with(other, "Canon", |tiff, ifd0| {
        let (exif, makernote) = (tiff.ifd(), tiff.ifd());
        older(tiff, makernote);
        tiff.byte(ifd0, 0xC634, b"Another writer's bytes, no block")
            .exif(ifd0, exif)
            .undefined_ifd(exif, 0x927C, makernote);
    });
    let file = CameraFile::from_bytes(&file.bytes).unwrap();
    let identifier = file.metadata().lens().identifier();
    assert_eq!(identifier, Some(LensIdentifier::CanonEf(EF_NUMBER)));
}

#[test]
fn the_makernote_in_the_private_data_comes_before_the_one_under_exifs_tag() {
    let bytes = converted_file(Order::Little, &merged_dng(older), |tiff, ifd0, _| {
        let (exif, makernote) = (tiff.ifd(), tiff.ifd());
        rf(tiff, makernote);
        tiff.exif(ifd0, exif).undefined_ifd(exif, 0x927C, makernote);
    });
    let file = CameraFile::from_bytes(&bytes).unwrap();
    assert!(file.entries().entry(Directory::Exif, 0x927C).is_some());
    let identifier = file.metadata().lens().identifier();
    assert_eq!(identifier, Some(LensIdentifier::CanonEf(EF_NUMBER)));
}
