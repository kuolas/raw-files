// SPDX-License-Identifier: GPL-3.0-or-later

//! Photoshop's image resources: the list in which Photoshop and the editors
//! after it keep, among much else, the IIM block.
//!
//! A JPEG file holds the list in its APP13 segments whose payload starts
//! with `Photoshop 3.0` and a NUL; a TIFF-based file, as the value of
//! IFD0's tag 0x8649 (XMP Part 3, §3.1.3, p. 66). raw-files reads one
//! resource of the list, 1028, the IIM block, and walks past the others:
//! thumbnails, print settings, slices and the rest are not metadata it
//! gives.
//!
//! Each resource is (Table 33, p. 66):
//!
//! - a type of four bytes, `8BIM` for the resources described there;
//! - its number, two bytes, most significant first;
//! - a name, a Pascal string: a byte of length, then that many bytes;
//! - the length of its data, four bytes, most significant first;
//! - the data.
//!
//! The name and the data are each followed by a NUL where needed to make
//! their length even, counted from the start of the list (p. 67). The XMP
//! and IPTC notes describe where the list lies and the files that repeat
//! it (`docs/formats/xmp-and-iptc.md`, sections 2 and 9).

use std::ops::Range;

use crate::error::{Error, Result};

/// The type of every resource Photoshop writes, and the only one whose
/// numbers raw-files reads (XMP Part 3, Table 33, p. 66). Part 3 asks
/// readers to tolerate others (Table 19, p. 39), so a resource of another
/// type is walked past.
const TYPE: &[u8; 4] = b"8BIM";

/// The number of the resource that holds the IIM block (XMP Part 3,
/// §3.1.4 and Table 36, p. 68).
const IPTC_RESOURCE: u16 = 1028;

/// Where in `resources`, a list of Photoshop's image resources, the data
/// of the first resource 1028 of type `8BIM` lies; `None` when the list
/// holds none.
///
/// The first stands, as for every repeated segment and resource: a JPEG
/// whose APP13 segments each hold a whole list, as 11 measured files do,
/// gives the first segment's block. The walk stops there, so damage after
/// it costs nothing. NUL bytes after the last resource end the list, as
/// padding.
///
/// # Errors
///
/// `Malformed`, with the offset in `resources` where the resource starts,
/// when a resource before the first 1028 runs past the end of the list,
/// or bytes other than NUL stand where a resource should start but are
/// too few to hold one. The walk cannot find what lies past such damage.
pub(crate) fn iptc_block(resources: &[u8]) -> Result<Option<Range<usize>>> {
    // Where the NUL padding after the last resource starts, found once: a
    // resource that starts there or later is padding. Looking for it at
    // each resource would scan to the end each time, which a list of
    // empty resources of type 0000 would make quadratic.
    let end = resources
        .iter()
        .rposition(|&b| b != 0)
        .map_or(0, |last| last + 1);
    let mut at = 0;
    while at < end {
        let rest = &resources[at..];
        let damage = || {
            Error::malformed(
                "a Photoshop image resource runs past the end of the list",
                u64::try_from(at).unwrap_or(u64::MAX),
            )
        };
        // The type, the number and the name's length byte.
        let Some((&[t0, t1, t2, t3, n0, n1, name_len], _)) = rest.split_first_chunk::<7>() else {
            return Err(damage());
        };
        // The name's length byte and the name, after the type and the
        // number, padded to an even length.
        let name_end = even(7 + usize::from(name_len)).ok_or_else(damage)?;
        let size_end = name_end.checked_add(4).ok_or_else(damage)?;
        let Some(&[s0, s1, s2, s3]) = rest.get(name_end..size_end) else {
            return Err(damage());
        };
        let size = usize::try_from(u32::from_be_bytes([s0, s1, s2, s3])).map_err(|_| damage())?;
        let data_end = size_end.checked_add(size).ok_or_else(damage)?;
        if data_end > rest.len() {
            return Err(damage());
        }
        if [t0, t1, t2, t3] == *TYPE && u16::from_be_bytes([n0, n1]) == IPTC_RESOURCE {
            return Ok(Some(at + size_end..at + data_end));
        }
        // The data, padded to an even length; a list may end without the
        // last pad.
        at = match even(data_end) {
            Some(next) => at.saturating_add(next),
            None => break,
        };
    }
    Ok(None)
}

/// `len` rounded up to an even number; `None` when that overflows.
fn even(len: usize) -> Option<usize> {
    len.checked_add(len % 2)
}

#[cfg(test)]
mod tests;
