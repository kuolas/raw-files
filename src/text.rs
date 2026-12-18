// SPDX-License-Identifier: GPL-3.0-or-later

//! The rules of text that the readers of several formats share.
//!
//! Every text of the metadata is cleaned in the same way, whether it
//! comes from a TIFF tag, an XMP packet or an IIM dataset: it is cut at
//! its first NUL, which ends a C string and is often followed by garbage,
//! and the spaces at either end are dropped, which cameras write as
//! padding to fill a field of fixed length. [`clean`] applies this rule
//! to a text, and [`clean_lossy`] to the bytes of one, such as a TIFF
//! tag's; [`trim`] gives the bytes it keeps. [`XML_WHITE_SPACE`] lists
//! XML's white space, which the XML reader skips between the parts of a
//! packet, and which XMP's numbers and dates may be written with around
//! them.

use std::borrow::Cow;
use std::ops::Range;

/// XML's white space (XML 1.0, §2.3, `S`), which the XML reader skips
/// between the parts of a packet; and what a packet may write around a
/// number or a date in an element, which XML Schema ignores there.
pub(crate) const XML_WHITE_SPACE: [char; 4] = [' ', '\t', '\r', '\n'];

/// `text` cleaned as every text of the metadata is: cut at the first NUL,
/// with the spaces at either end dropped. `None` when nothing is left.
///
/// Only spaces are padding: any other blank, such as a tab, is kept, and
/// so are spaces inside the text.
pub(crate) fn clean(text: &str) -> Option<&str> {
    // The NUL and the space are one byte each in UTF-8, and no other
    // character holds either byte, so the range starts and ends between
    // two characters.
    let text = text.get(kept(text.as_bytes()))?;
    (!text.is_empty()).then_some(text)
}

/// The text that `bytes` holds, cleaned as [`clean`] cleans a text, and
/// with the bytes that are not UTF-8 replaced by U+FFFD, as
/// [`String::from_utf8_lossy`] replaces them. `None` when nothing is
/// left.
///
/// The text is borrowed from `bytes` when what cleaning keeps is UTF-8,
/// and owned when a byte had to be replaced.
///
/// Cleaning the bytes first and replacing them after gives the text that
/// replacing first and cleaning after would give: the NUL and the space
/// are never part of a sequence that is not UTF-8.
pub(crate) fn clean_lossy(bytes: &[u8]) -> Option<Cow<'_, str>> {
    let text = trim(bytes);
    (!text.is_empty()).then(|| String::from_utf8_lossy(text))
}

/// The bytes of the text that `bytes` holds, before they are read as
/// UTF-8: cut at the first NUL, with the spaces at either end dropped, as
/// [`clean`] cleans a text. Empty when nothing is left.
pub(crate) fn trim(bytes: &[u8]) -> &[u8] {
    bytes.get(kept(bytes)).unwrap_or_default()
}

/// Where the text that cleaning keeps lies in `bytes`: from the first
/// byte that is not a space to the last, before the first NUL. An empty
/// range when nothing is left.
fn kept(bytes: &[u8]) -> Range<usize> {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    let text = bytes.get(..end).unwrap_or_default();
    let start = text.iter().position(|&b| b != b' ').unwrap_or(end);
    let end = text
        .iter()
        .rposition(|&b| b != b' ')
        .map_or(start, |last| last + 1);
    start..end
}

#[cfg(test)]
mod tests;
