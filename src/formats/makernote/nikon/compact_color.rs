// SPDX-License-Identifier: GPL-3.0-or-later

//! The record of a compact camera's raw data in its MakerNote, tag 0x0014: the
//! levels of the white balance, and the black level.
//!
//! ExifTool documents three forms of it, and the public files show all three:
//!
//! - **2560 bytes with no mark**, of the E5400, E8400 and E8800: red and blue,
//!   16-bit big-endian numbers in a little-endian file, over a green of 256;
//! - **`NRW 0100`**, of the P6000: red, two greens and blue, 32-bit little-endian
//!   numbers;
//! - **`NRW 0101`, `0102` and `0104`**, of later NRW files: the same in another
//!   place, and a black level, a 16-bit number.
//!
//! In the two NRW forms red and blue are on half the scale of the greens. The
//! five files of version 0104 show it: they have WB_RBLevels too, which says the
//! same gains. So this record's are read for the versions of the others alone.
//! The picture in each of the six files confirms them.
//!
//! The E5700 writes a record of another form, 1280 bytes that nothing documents.
//!
//! The NEF notes give each place, with the files that showed it
//! (`docs/formats/nef/makernote-and-metadata.md`, section 6, and
//! `docs/formats/nef/raw-data.md`, "Black level").

use std::io::{Read, Seek};

use super::COMPACT_COLOR;
use crate::containers::tiff::Ifd;
use crate::error::Result;
use crate::io::{ByteOrder, Source};

/// How the NRW forms start. Four digits of a version follow.
const NRW: &[u8] = b"NRW ";

/// How many bytes the form with no mark takes, which is all that tells it.
const UNMARKED_LEN: u32 = 2560;

/// The levels of the white balance as shot in the record of `ifd`, red, green
/// and blue, read from `src`. `None` when there is no record, and for a form or a
/// version not read here.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn white_balance<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
) -> Result<Option<[f64; 3]>> {
    let is_unmarked = ifd
        .entry(COMPACT_COLOR)
        .is_some_and(|entry| entry.count() == UNMARKED_LEN);
    if is_unmarked {
        let levels = ifd.part(src, COMPACT_COLOR, 1248, 4)?;
        return Ok(levels.as_deref().and_then(|levels| {
            let (&[red, blue], []) = levels.as_chunks::<2>() else {
                return None;
            };
            let [red, blue] = [red, blue].map(|level| f64::from(ByteOrder::Big.u16(level)));
            Some([red, 256.0, blue])
        }));
    }
    let at = match nrw_version(src, ifd)?.as_ref() {
        Some(b"0100") => 5096,
        Some(b"0101" | b"0102") => 56,
        _ => return Ok(None),
    };
    let levels = ifd.part(src, COMPACT_COLOR, at, 16)?;
    Ok(levels.as_deref().and_then(|levels| {
        let (&[red, green, _, blue], []) = levels.as_chunks::<4>() else {
            return None;
        };
        let [red, green, blue] =
            [red, green, blue].map(|level| f64::from(ByteOrder::Little.u32(level)));
        Some([red * 2.0, green, blue * 2.0])
    }))
}

/// The black level in the record of `ifd`, on the scale of samples of 12 bits,
/// read from `src`. `None` when there is no record, and for a form or a version
/// that is not known to hold one.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn black_level<R: Read + Seek>(src: &mut Source<R>, ifd: &Ifd) -> Result<Option<u16>> {
    let Some(b"0101" | b"0102" | b"0104") = nrw_version(src, ifd)?.as_ref() else {
        return Ok(None);
    };
    let level = ifd.part(src, COMPACT_COLOR, 32, 2)?;
    Ok(level
        .as_deref()
        .and_then(<[u8]>::first_chunk)
        .map(|&level| ByteOrder::Little.u16(level)))
}

/// The version of the record of `ifd`, when it is one of the NRW forms.
///
/// # Errors
///
/// `Io` when the reader fails.
fn nrw_version<R: Read + Seek>(src: &mut Source<R>, ifd: &Ifd) -> Result<Option<[u8; 4]>> {
    let head = ifd.head(src, COMPACT_COLOR, 8)?;
    Ok(head
        .as_deref()
        .and_then(|head| head.strip_prefix(NRW))
        .and_then(|version| version.first_chunk().copied()))
}
