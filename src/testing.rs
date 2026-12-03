// SPDX-License-Identifier: MIT OR Apache-2.0

//! What unit tests of any module share, whatever its layer: a reader that
//! fails past the first block the source caches, as a disk or a network
//! reader can fail, so that a test can tell a reader's failure from damage
//! in the file; the checks of an enum's names and order, that each name is
//! the one documented, that `Display` writes it, that they are distinct,
//! ASCII and in sentence case, and that the variants order as they are
//! listed; the fixtures the tests of the focus, the metadata and the
//! readers share: a size, a point, a fraction of each sign, a Z 9's focus
//! and a Z lens; and the downloaded sample files, for a test that checks a
//! value no public getter gives, found as the integration tests find them.
//!
//! It stands at the crate's top, outside `container` and `formats`, so
//! that tests of either may use it without a container module's tests
//! depending on `formats`.

use std::env;
use std::fmt;
use std::io::{self, Cursor, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use crate::focus::{Focus, FocusOrigin};
use crate::geometry::{Point, Size};
use crate::io::BLOCK_SIZE;
use crate::lens::{FirmwareVersion, Lens};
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

/// The path of the downloaded sample `name`, found as the integration
/// tests find it (`tests/support/samples.rs`): in `RAW_FILES_SAMPLES`, or
/// in `raw-samples` at the crate's root. `None`, with a note, when it has
/// not been downloaded, unless `RAW_FILES_REQUIRE_SAMPLES=1` asks for the
/// samples ([`samples_required`]): then a missing file fails, but a
/// `large` one, such as the ARQ, only with `RAW_FILES_LARGE=1` too, since
/// without it `scripts/fetch-samples.sh` does not fetch one.
pub(crate) fn sample(name: &str, large: bool) -> Option<PathBuf> {
    let dir = match env::var_os("RAW_FILES_SAMPLES") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => Path::new(env!("CARGO_MANIFEST_DIR")).join("raw-samples"),
    };
    let path = dir.join(name);
    if path.is_file() {
        return Some(path);
    }
    let note = format!(
        "sample file {} is missing; scripts/fetch-samples.sh downloads it",
        path.display()
    );
    let fetched = !large || env::var_os("RAW_FILES_LARGE").is_some_and(|value| value == "1");
    assert!(
        !(samples_required() && fetched),
        "{note}, and RAW_FILES_REQUIRE_SAMPLES=1 requires it"
    );
    eprintln!("skipped: {note}");
    None
}

/// Whether `RAW_FILES_REQUIRE_SAMPLES` asks for the samples, read as the
/// integration tests read it: unset or empty is no, `1` is yes, and any
/// other value is a mistake, which fails rather than lets a run meant to
/// require the samples pass without them.
pub(crate) fn samples_required() -> bool {
    match env::var_os("RAW_FILES_REQUIRE_SAMPLES") {
        None => false,
        Some(value) if value.is_empty() => false,
        Some(value) if value == "1" => true,
        Some(value) => {
            panic!("RAW_FILES_REQUIRE_SAMPLES is {value:?}; set it to 1, or leave it unset")
        }
    }
}

/// The names of the files of `tests/samples.tsv` that start with
/// `prefix`, such as `"sony"`, in the list's order, each with whether it
/// is of the large tier, which [`sample`] takes. `None` in the packaged
/// crate, which leaves `tests/` out but for three builders. The skip is
/// keyed on `fuzz/Cargo.toml`, as the focus tables' frames are, so that in
/// the repository a missing list fails rather than skips.
pub(crate) fn listed_samples(prefix: &str) -> Option<Vec<(String, bool)>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("fuzz/Cargo.toml").is_file() {
        eprintln!("skipped: the list of samples is not in the packaged crate");
        return None;
    }
    let list = std::fs::read_to_string(root.join("tests/samples.tsv")).unwrap();
    Some(
        list.lines()
            .filter_map(|line| {
                let mut fields = line.split('\t').skip(3);
                Some((fields.next()?, fields.next()?))
            })
            .filter(|(name, _)| name.starts_with(prefix))
            .map(|(name, tier)| (name.to_owned(), tier == "large"))
            .collect(),
    )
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
        identifier: None,
    }
}
