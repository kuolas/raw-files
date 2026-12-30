// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn every_row_names_its_constant_in_a_directory_of_its_kind() {
    for (directory, table) in [
        (Directory::Ifd(0), tags::tiff::NAMES),
        (Directory::SubIfd(0), tags::tiff::NAMES),
        (Directory::Exif, tags::exif::NAMES),
        (Directory::Gps, tags::gps::NAMES),
        (Directory::Interop, tags::interop::NAMES),
        (Directory::MpIndex, tags::mp_index::NAMES),
        (Directory::TimedExif(7), tags::exif::NAMES),
    ] {
        for &(tag, expected) in table {
            assert_eq!(
                name(directory, tag),
                Some(expected),
                "{directory} {tag:#06X}"
            );
        }
    }
}

#[test]
fn a_tag_is_named_in_its_kind_of_directory() {
    for (directory, tag, expected) in [
        (Directory::Ifd(0), 0x010F, "Make"),
        (Directory::Ifd(1), 0x0201, "JPEGInterchangeFormat"),
        (Directory::SubIfd(2), 0x0202, "JPEGInterchangeFormatLength"),
        (Directory::Ifd(0), 0x0107, "Threshholding"),
        (Directory::Ifd(0), 0x8769, "Exif IFD Pointer"),
        (Directory::Ifd(0), 0x8825, "GPS Info IFD Pointer"),
        (Directory::Ifd(0), 0xC634, "DNGPrivateData"),
        (Directory::SubIfd(0), 0xC61D, "WhiteLevel"),
        (Directory::Ifd(0), 0xCD4A, "JXLEffort"),
        (Directory::Ifd(0), 0x014A, "SubIFDs"),
        (Directory::SubIfd(0), 0x014A, "SubIFDs"),
        (Directory::Exif, 0x9003, "DateTimeOriginal"),
        (Directory::Exif, 0x927C, "MakerNote"),
        (Directory::Exif, 0xA005, "Interoperability IFD Pointer"),
        (Directory::Exif, 0xA500, "Gamma"),
        (Directory::Gps, 0x0000, "GPSVersionID"),
        (Directory::Gps, 0x001F, "GPSHPositioningError"),
        (Directory::Interop, 0x0001, "InteroperabilityIndex"),
        (Directory::Interop, 0x1002, "RelatedImageLength"),
        (Directory::MpIndex, 0xB002, "MPEntry"),
        (Directory::TimedExif(7), 0xA406, "SceneCaptureType"),
    ] {
        assert_eq!(
            name(directory, tag),
            Some(expected),
            "{directory} {tag:#06X}"
        );
    }
}

#[test]
fn a_tag_no_document_names_in_that_kind_of_directory_has_no_name() {
    for (directory, tag) in [
        // Exif's tags written in IFD0, and TIFF's in the Exif IFD.
        (Directory::Ifd(0), 0x9003),
        (Directory::Ifd(0), 0xA401),
        (Directory::Exif, 0x010D),
        // Numbers shared between kinds: a GPS tag outside the GPS IFD,
        // an Interoperability tag outside its IFD.
        (Directory::Exif, 0x0001),
        (Directory::Ifd(0), 0x0000),
        (Directory::Gps, 0x1001),
        // Tags no document read names: XMP, and Sony's and Nikon's own.
        (Directory::Ifd(0), 0x02BC),
        (Directory::SubIfd(0), 0x7000),
        (Directory::SubIfd(0), 0xC7D5),
        (Directory::MpIndex, 0xB005),
        // A maker's directories, whatever the tag: not even one a
        // standard names elsewhere, as Make in IFD0.
        (Directory::MakerNote, 0x010F),
        (Directory::MakerNote, 0x0011),
        (Directory::MakerNoteSub(0x0011), 0x0201),
        (Directory::TimedMakerNote(7), 0x0001),
        (Directory::TimedMakerNote(7), 0x010F),
        // An Exif directory of a record has the names of Exif's alone.
        (Directory::TimedExif(7), 0x010F),
        (Directory::Private, 0x7200),
        (Directory::Private, 0x0100),
    ] {
        assert_eq!(name(directory, tag), None, "{directory} {tag:#06X}");
    }
}
