// SPDX-License-Identifier: GPL-3.0-or-later

//! What unit tests of any module share, whatever its layer: a reader that
//! fails past the first block the source caches, as a disk or a network
//! reader can fail, so that a test can tell a reader's failure from damage
//! in the file; the checks of an enum's names and order, that each name is
//! the one documented, that `Display` writes it, that they are distinct,
//! ASCII and in sentence case, and that the variants order as they are
//! listed; the fixtures the tests of the focus, the metadata and the
//! readers share: a size, a point, a fraction of each sign, a Z 9's focus
//! and a Z lens; every maker; and a page of the format notes, for the
//! tests that check a table of names against the page it is written from.
//!
//! It stands at the crate's top, outside `containers` and `formats`, so
//! that tests of either may use it without a container module's tests
//! depending on `formats`.

use std::fmt;
use std::io::{self, Cursor, Read, Seek, SeekFrom};
use std::path::Path;

use crate::geometry::{Point, Size};
use crate::io::BLOCK_SIZE;
use crate::metadata::camera::Make;
use crate::metadata::focus::{Focus, FocusOrigin};
use crate::metadata::lens::{FirmwareVersion, Lens, LensIdentifier};
use crate::rational::{Rational, SignedRational};

/// The first byte of the second block the source caches: a [`FailsFar`]
/// still serves everything the first block holds, such as a file's header
/// and its first IFD, and fails on the next block it must read.
pub(crate) const FAR: u64 = BLOCK_SIZE;

/// A reader over bytes in memory that fails every read from [`FAR`] on
/// with an I/O error, for the tests that a failure of the reader is passed
/// up as an I/O error, never taken for damage or for the end of the data.
pub(crate) struct FailsFar(pub(crate) Cursor<Vec<u8>>);

impl Read for FailsFar {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.0.position() >= FAR {
            return Err(io::Error::from(io::ErrorKind::PermissionDenied));
        }
        self.0.read(buf)
    }
}

impl Seek for FailsFar {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.0.seek(pos)
    }
}

/// A reader over bytes in memory that serves `far` reads from [`FAR`] on,
/// and fails every one after them with an I/O error, for the tests that
/// a value is read from the file no more than so many times.
pub(crate) struct FarReads {
    pub(crate) inner: Cursor<Vec<u8>>,
    pub(crate) far: usize,
}

impl Read for FarReads {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.inner.position() >= FAR {
            if self.far == 0 {
                return Err(io::Error::from(io::ErrorKind::PermissionDenied));
            }
            self.far -= 1;
        }
        self.inner.read(buf)
    }
}

impl Seek for FarReads {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.inner.seek(pos)
    }
}

/// Checks that `all`'s names are `expected`, in order, and so as many,
/// that `Display` writes each name, and that every name is distinct,
/// ASCII and in sentence case.
pub(crate) fn assert_names<T: Copy + fmt::Debug + fmt::Display>(
    all: &[T],
    name: fn(T) -> &'static str,
    expected: &[&str],
) {
    let names: Vec<&str> = all.iter().map(|&value| name(value)).collect();
    assert_eq!(names, expected);
    for &value in all {
        let text = name(value);
        assert_eq!(value.to_string(), text, "{value:?}");
        assert!(text.is_ascii(), "{value:?}");
        // Sentence case: a capital first, or a digit. "sRGB" is the one
        // name whose own spelling starts in lower case.
        let capital = text.starts_with(|c: char| c.is_ascii_uppercase() || c.is_ascii_digit());
        assert!(capital || text == "sRGB", "{value:?}");
    }
    let distinct: std::collections::HashSet<&str> = names.iter().copied().collect();
    assert_eq!(distinct.len(), names.len(), "{names:?}");
}

/// Checks that `all`, the variants in declaration order, is strictly
/// increasing.
pub(crate) fn assert_ordered<T: Copy + Ord + fmt::Debug>(all: &[T]) {
    assert!(all.windows(2).all(|pair| pair[0] < pair[1]), "{all:?}");
}

/// The page `page` of the format notes, `docs/formats/{page}`, or `None`
/// in the packaged crate, which leaves `docs/` out. The skip is keyed on
/// `fuzz/Cargo.toml`, which the repository has and the packaged crate
/// leaves out too, as the tables of autofocus points key theirs, so that a
/// renamed or deleted page fails instead of silently skipping.
pub(crate) fn format_notes(page: &str) -> Option<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let fuzz_manifest = root.join("fuzz/Cargo.toml");
    if !fuzz_manifest.is_file() {
        eprintln!(
            "notes skipped: {} does not exist, as in the packaged crate",
            fuzz_manifest.display()
        );
        return None;
    }
    let path = root.join("docs/formats").join(page);
    let notes = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    Some(notes)
}

/// Every variant of [`Make`], in the order of its declaration, for the
/// tests of the makers' names and of the names of lenses. The `match` has
/// no wildcard arm, so a variant added later does not compile until it is
/// listed here too, and the test of the makers' names then fails until its
/// name is listed there.
pub(crate) fn all_makes() -> [Make; 14] {
    let all = [
        Make::Nikon,
        Make::Sony,
        Make::Hasselblad,
        Make::Canon,
        Make::Sigma,
        Make::Fujifilm,
        Make::Leica,
        Make::Light,
        Make::Panasonic,
        Make::Pentax,
        Make::Ricoh,
        Make::RicohImaging,
        Make::Samsung,
        Make::Yi,
    ];
    for make in all {
        match make {
            Make::Nikon
            | Make::Sony
            | Make::Hasselblad
            | Make::Canon
            | Make::Sigma
            | Make::Fujifilm
            | Make::Leica
            | Make::Light
            | Make::Panasonic
            | Make::Pentax
            | Make::Ricoh
            | Make::RicohImaging
            | Make::Samsung
            | Make::Yi => {}
        }
    }
    all
}

/// A size of `width` by `height` pixels.
pub(crate) fn size(width: u32, height: u32) -> Size {
    Size { width, height }
}

/// The point `x` pixels from the left and `y` from the top.
pub(crate) fn point(x: u32, y: u32) -> Point {
    Point { x, y }
}

/// The fraction `numerator`/`denominator`, as stored.
pub(crate) fn fraction(numerator: u32, denominator: u32) -> Rational {
    Rational {
        numerator,
        denominator,
    }
}

/// The signed fraction `numerator`/`denominator`, as stored.
pub(crate) fn signed_fraction(numerator: i32, denominator: i32) -> SignedRational {
    SignedRational {
        numerator,
        denominator,
    }
}

/// Where a Nikon Z 9 focused: a 291 × 323 area right of and above the
/// center of its 8256 × 5504 frame, with focus confirmed, as the camera
/// recorded it.
pub(crate) fn z9_focus() -> Focus {
    z9_focus_from(FocusOrigin::Recorded)
}

/// The Z 9's focus of [`z9_focus`], from `origin`, for the tests that
/// check a value of each origin.
pub(crate) fn z9_focus_from(origin: FocusOrigin) -> Focus {
    Focus::new(size(8_256, 5_504), point(4_905, 2_461), origin)
        .unwrap()
        .with_size(size(291, 323))
        .unwrap()
        .with_in_focus(true)
}

/// A NIKKOR Z 14-30mm f/4 S, every value set, the fractions as a Z 9
/// stores them.
pub(crate) fn z_lens() -> Lens {
    Lens {
        recorded_make: Some("Nikon".to_owned()),
        recorded_model: Some("NIKKOR Z 14-30mm f/4 S".to_owned()),
        serial_number: Some("20012345".to_owned()),
        min_focal_length: Some(fraction(140, 10)),
        max_focal_length: Some(fraction(300, 10)),
        f_number_at_min_focal_length: Some(fraction(400, 100)),
        f_number_at_max_focal_length: Some(fraction(400, 100)),
        firmware: Some(FirmwareVersion { major: 1, minor: 1 }),
        identifier: Some(LensIdentifier::NikonZ(2)),
    }
}
