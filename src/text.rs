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
/// Cleaning the bytes first and replacing them after gives the text that
/// replacing first and cleaning after would give: the NUL and the space
/// are never part of a sequence that is not UTF-8.
pub(crate) fn clean_lossy(bytes: &[u8]) -> Option<String> {
    let text = trim(bytes);
    (!text.is_empty()).then(|| String::from_utf8_lossy(text).into_owned())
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
mod tests {
    use super::*;

    /// Texts with what cleaning keeps of each. Only spaces are padding:
    /// a tab, a no-break space or a line end is kept.
    const TABLE: [(&str, Option<&str>); 13] = [
        ("NIKON\0garbage", Some("NIKON")),
        ("SONY       \0", Some("SONY")),
        ("  a b  ", Some("a b")),
        ("\ttab\t\0", Some("\ttab\t")),
        ("\u{A0}a\u{A0}", Some("\u{A0}a\u{A0}")),
        ("\na\r", Some("\na\r")),
        ("  Zoë\0", Some("Zoë")),
        ("é \0é", Some("é")),
        ("", None),
        ("   ", None),
        ("   \0", None),
        ("  \0 a", None),
        ("\0NIKON", None),
    ];

    #[test]
    fn the_bytes_of_a_text_are_cleaned_as_the_text() {
        for (text, cleaned) in TABLE {
            assert_eq!(clean(text), cleaned, "{text:?}");
            assert_eq!(clean_lossy(text.as_bytes()).as_deref(), cleaned, "{text:?}");
            assert_eq!(
                trim(text.as_bytes()),
                cleaned.unwrap_or_default().as_bytes(),
                "{text:?}"
            );
        }
    }

    #[test]
    fn bytes_that_are_not_utf8_are_replaced_after_cleaning() {
        assert_eq!(clean_lossy(b" caf\xE9 \0").as_deref(), Some("caf\u{FFFD}"));
        // A sequence cut short by the padding: its two bytes become one
        // U+FFFD, and the space after them is still padding.
        assert_eq!(
            clean_lossy(b"caf\xE2\x82 \0x").as_deref(),
            Some("caf\u{FFFD}")
        );
        assert_eq!(clean_lossy(b"\xFF\0").as_deref(), Some("\u{FFFD}"));
        assert_eq!(trim(b" \xFF\xFE "), b"\xFF\xFE");
    }

    #[test]
    fn xml_white_space_is_space_tab_and_the_two_line_ends() {
        assert_eq!(" \t\r\n5\n\r\t ".trim_matches(XML_WHITE_SPACE), "5");
        // Other blanks are not XML's white space.
        assert_eq!("\u{A0}5\u{C}".trim_matches(XML_WHITE_SPACE), "\u{A0}5\u{C}");
        assert_eq!(
            "\u{85}5\u{2028}".trim_matches(XML_WHITE_SPACE),
            "\u{85}5\u{2028}"
        );
    }
}
