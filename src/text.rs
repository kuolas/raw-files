// SPDX-License-Identifier: GPL-3.0-or-later

//! The rules of text that the readers of several formats share.
//!
//! Every text of the metadata is cleaned in the same way, whether it
//! comes from a TIFF tag, an XMP packet or an IIM dataset: it is cut at
//! its first NUL, which ends a C string and is often followed by garbage,
//! and the spaces at either end are dropped, which cameras write as
//! padding to fill a field of fixed length. [`clean`] applies this rule.
//! XMP's numbers and dates may also be written with XML's white space
//! around them, which [`XML_WHITE_SPACE`] lists.

/// XML's white space: what a packet may write around a number or a date
/// in an element, which XML Schema ignores there.
pub(crate) const XML_WHITE_SPACE: [char; 4] = [' ', '\t', '\r', '\n'];

/// `text` cleaned as every text of the metadata is: cut at the first NUL,
/// with the spaces at either end dropped. `None` when nothing is left.
pub(crate) fn clean(text: &str) -> Option<&str> {
    let text = text
        .split('\0')
        .next()
        .unwrap_or_default()
        .trim_matches(' ');
    (!text.is_empty()).then_some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_is_cut_at_its_first_nul_and_trimmed_of_spaces() {
        assert_eq!(clean("NIKON\0garbage"), Some("NIKON"));
        assert_eq!(clean("SONY       \0"), Some("SONY"));
        assert_eq!(clean("  a b  "), Some("a b"));
        assert_eq!(clean("  Zoë\0"), Some("Zoë"));
    }

    #[test]
    fn only_spaces_are_padding() {
        assert_eq!(clean("\ttab\t\0"), Some("\ttab\t"));
        assert_eq!(clean("\u{A0}a\u{A0}"), Some("\u{A0}a\u{A0}"));
        assert_eq!(clean("\na\r"), Some("\na\r"));
    }

    #[test]
    fn nothing_left_is_none() {
        assert_eq!(clean(""), None);
        assert_eq!(clean("   "), None);
        assert_eq!(clean("   \0"), None);
        assert_eq!(clean("\0NIKON"), None);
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
