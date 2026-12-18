// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::read;
use super::super::testing::{z9_except, z9_expected, z9_time};
use crate::containers::tiff::tags::*;
use crate::formats::testing;
use crate::metadata::Metadata;

/// When the file was last changed (DateTime), an IFD0 tag the reader
/// must never take the capture time from.
const DATE_TIME: u16 = 0x0132;

#[test]
fn a_date_time_original_of_type_undefined_is_ignored() {
    let metadata = z9_except(DATE_TIME_ORIGINAL, |builder, _, exif| {
        builder.undefined(exif, DATE_TIME_ORIGINAL, b"2022:02:05 13:46:41\0");
    });
    assert_eq!(
        metadata,
        Metadata {
            capture_time: None,
            ..z9_expected()
        }
    );
}

#[test]
fn sub_seconds_without_a_date_time_original_give_no_time() {
    // The Z 9 file without its DateTimeOriginal, which keeps its
    // SubSecTimeOriginal and its OffsetTimeOriginal; then a file whose
    // Exif IFD holds the SubSecTimeOriginal alone.
    let metadata = z9_except(DATE_TIME_ORIGINAL, |_, _, _| {});
    assert_eq!(metadata.capture_time(), None);
    let (mut src, tree) = testing::file(|builder, ifd| {
        let exif = builder.ifd();
        builder.exif(ifd, exif);
        builder.ascii(exif, SUB_SEC_TIME_ORIGINAL, "85");
    });
    assert_eq!(read(&mut src, &tree).unwrap().metadata.capture_time(), None);
}

#[test]
fn an_offset_without_a_date_time_original_gives_no_time() {
    let (mut src, tree) = testing::file(|builder, ifd| {
        let exif = builder.ifd();
        builder.exif(ifd, exif);
        builder.ascii(exif, OFFSET_TIME_ORIGINAL, "-05:00");
    });
    assert_eq!(read(&mut src, &tree).unwrap().metadata.capture_time(), None);
}

#[test]
fn the_time_is_never_taken_from_date_time_digitized_or_ifd0s_date_time() {
    // The Z 9 file keeps its digitized time, which is read as itself.
    let metadata = z9_except(DATE_TIME_ORIGINAL, |builder, ifd0, _| {
        builder.ascii(ifd0, DATE_TIME, "2022:02:05 13:46:41");
    });
    assert_eq!(metadata.capture_time(), None);
    assert_eq!(
        metadata.digitized_time(),
        z9_time(Some(b"85"), Some(b"-05:00"))
    );
}

#[test]
fn the_digitized_time_takes_its_own_sub_seconds_and_offset() {
    // A JPEG the camera made later, from a raw file it held: each time
    // keeps its own three tags.
    let (mut src, tree) = testing::file(|builder, ifd| {
        let exif = builder.ifd();
        builder.exif(ifd, exif);
        builder
            .ascii(exif, DATE_TIME_ORIGINAL, "2020:07:28 16:57:07")
            .ascii(exif, SUB_SEC_TIME_ORIGINAL, "70")
            .ascii(exif, OFFSET_TIME_ORIGINAL, "-04:00")
            .ascii(exif, DATE_TIME_DIGITIZED, "2020:08:07 16:27:04")
            .ascii(exif, SUB_SEC_TIME_DIGITIZED, "87")
            .ascii(exif, OFFSET_TIME_DIGITIZED, "-03:00");
    });
    let metadata = read(&mut src, &tree).unwrap().metadata;
    assert_eq!(
        metadata
            .capture_time()
            .map(|time| time.to_string())
            .as_deref(),
        Some("2020-07-28T16:57:07.70-04:00")
    );
    assert_eq!(
        metadata
            .digitized_time()
            .map(|time| time.to_string())
            .as_deref(),
        Some("2020-08-07T16:27:04.87-03:00")
    );
}

#[test]
fn the_digitized_time_never_borrows_the_capture_times_parts() {
    // The Z 9 file's digitized time without its own fraction of a
    // second and offset: it does not take the capture time's.
    let metadata = z9_except(SUB_SEC_TIME_DIGITIZED, |_, _, _| {});
    assert_eq!(metadata.digitized_time(), z9_time(None, Some(b"-05:00")));
    let metadata = z9_except(OFFSET_TIME_DIGITIZED, |_, _, _| {});
    assert_eq!(metadata.digitized_time(), z9_time(Some(b"85"), None));
    // Its sub-seconds and offset alone give no time.
    let metadata = z9_except(DATE_TIME_DIGITIZED, |_, _, _| {});
    assert_eq!(metadata.digitized_time(), None);
    assert_eq!(
        metadata.capture_time(),
        z9_time(Some(b"85"), Some(b"-05:00"))
    );
}
