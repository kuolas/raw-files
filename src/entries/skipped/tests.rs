// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn a_skipped_directory_gives_what_it_was_built_with() {
    let skipped = SkippedDirectory::new(
        Directory::Ifd(0),
        Some(0x014A),
        Some(1024),
        ErrorKind::Malformed,
    );
    assert_eq!(skipped.parent(), Directory::Ifd(0));
    assert_eq!(skipped.tag(), Some(0x014A));
    assert_eq!(skipped.offset(), Some(1024));
    assert_eq!(skipped.kind(), ErrorKind::Malformed);

    let next = SkippedDirectory::new(Directory::Ifd(1), None, None, ErrorKind::LimitExceeded);
    assert_eq!(next.tag(), None);
    assert_eq!(next.offset(), None);
    assert_eq!(next.kind(), ErrorKind::LimitExceeded);
}

#[test]
fn a_lookup_gives_what_it_found() {
    let skipped = SkippedDirectory::new(Directory::Exif, Some(0x927C), None, ErrorKind::Malformed);
    assert_eq!(Lookup::Found(3).found(), Some(3));
    assert_eq!(Lookup::<u8>::Absent.found(), None);
    assert_eq!(Lookup::<u8>::Skipped(skipped).found(), None);
    assert_eq!(Lookup::Found(3).map(|n| n * 2).found(), Some(6));
    assert!(matches!(
        Lookup::<u8>::Skipped(skipped).map(|n| n * 2),
        Lookup::Skipped(s) if s == skipped
    ));
    assert!(matches!(Lookup::<u8>::Absent.as_ref(), Lookup::Absent));
    assert_eq!(Lookup::Found(3).as_ref().found(), Some(&3));
}
