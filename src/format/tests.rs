// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::{assert_names, assert_ordered};

#[test]
fn every_format_name_is_the_one_documented_and_display_writes_it() {
    // The match has no wildcard arm, so a format added later does not
    // compile until it is named here, beside the list `all` must give.
    for &format in Format::all() {
        match format {
            Format::Nef
            | Format::Arw
            | Format::Jpeg
            | Format::Tiff
            | Format::Dng
            | Format::Cr3
            | Format::Cr2 => {}
        }
    }
    // `all` gives every format, in detection order, and that order is
    // the one the variants are declared in, which `Ord` follows.
    assert_eq!(
        Format::all(),
        &[
            Format::Nef,
            Format::Arw,
            Format::Jpeg,
            Format::Tiff,
            Format::Dng,
            Format::Cr3,
            Format::Cr2,
        ]
    );
    assert_names(
        Format::all(),
        Format::name,
        &[
            "Nikon NEF",
            "Sony ARW",
            "JPEG",
            "TIFF",
            "DNG",
            "Canon CR3",
            "Canon CR2",
        ],
    );
    assert_ordered(Format::all());
}

#[test]
fn every_format_has_well_formed_extensions() {
    for format in Format::all() {
        assert!(!format.extensions().is_empty());
        for ext in format.extensions() {
            assert!(!ext.is_empty());
            assert_eq!(*ext, ext.to_ascii_lowercase());
            assert!(!ext.contains('.'));
        }
    }
}

#[test]
fn extensions_are_those_of_each_formats_files() {
    assert_eq!(Format::Nef.extensions(), &["nef", "nrw"]);
    assert_eq!(Format::Arw.extensions(), &["arw", "srf", "sr2", "arq"]);
    assert_eq!(Format::Jpeg.extensions(), &["jpg", "jpeg"]);
    assert_eq!(Format::Tiff.extensions(), &["tif", "tiff"]);
    assert_eq!(Format::Dng.extensions(), &["dng", "gpr"]);
    assert_eq!(Format::Cr3.extensions(), &["cr3"]);
    assert_eq!(Format::Cr2.extensions(), &["cr2"]);
}

#[test]
fn the_extension_of_gopros_raw_files_names_dng() {
    for ext in ["gpr", "GPR", "Gpr", ".gpr", ".GPR"] {
        assert_eq!(Format::from_extension(ext), Some(Format::Dng), "{ext:?}");
    }
}

#[test]
fn is_raw_holds_for_every_format_but_jpeg_and_tiff() {
    assert!(Format::Nef.is_raw());
    assert!(Format::Arw.is_raw());
    assert!(Format::Dng.is_raw());
    assert!(Format::Cr3.is_raw());
    assert!(Format::Cr2.is_raw());
    assert!(!Format::Jpeg.is_raw());
    assert!(!Format::Tiff.is_raw());
}

#[test]
fn from_extension_round_trips_every_listed_extension() {
    for &format in Format::all() {
        for ext in format.extensions() {
            assert_eq!(Format::from_extension(ext), Some(format));
            assert_eq!(Format::from_extension(&ext.to_uppercase()), Some(format));
            assert_eq!(Format::from_extension(&format!(".{ext}")), Some(format));
        }
    }
}

#[test]
fn from_extension_rejects_everything_else() {
    for ext in [
        "", ".", "jp", "jpgx", ".jpe", "nef ", "..nef", "arw ", "..arw", "jpg ", "..jpg", "ti",
        "tifff", "tif ", "..tif", "gp", "gprs", "gpr ", "..gpr",
    ] {
        assert_eq!(Format::from_extension(ext), None, "{ext:?}");
    }
}
