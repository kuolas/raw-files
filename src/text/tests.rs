// SPDX-License-Identifier: GPL-3.0-or-later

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
