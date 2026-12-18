// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::error::ErrorKind;

fn read(text: &str) -> Document<'_> {
    parse(text.as_bytes(), &Limits::default()).expect("well-formed XML")
}

/// The error `bytes` give, which must be damage.
fn damage(bytes: &[u8]) -> Error {
    let err = parse(bytes, &Limits::default()).err().expect("damage");
    assert_eq!(err.kind(), ErrorKind::Malformed, "{err}");
    err
}

/// The runs of text of the root element, joined.
fn text(document: &Document<'_>) -> String {
    document
        .root()
        .children()
        .filter_map(|child| match child {
            Child::Text(run) => Some(run),
            Child::Element(_) => None,
        })
        .collect()
}

/// The child elements of `element`.
fn elements(element: Element<'_>) -> Vec<Element<'_>> {
    element
        .children()
        .filter_map(|child| match child {
            Child::Element(element) => Some(element),
            Child::Text(_) => None,
        })
        .collect()
}

#[test]
fn the_predefined_entities_and_both_reference_forms_give_their_characters() {
    let document = read(
        "<a b='&lt;&gt;&amp;&apos;&quot;&#65;&#x42;'>&lt;&gt;&amp;&apos;&quot;&#65;&#x42;&#x1F600;</a>",
    );
    assert_eq!(text(&document), "<>&'\"AB\u{1F600}");
    assert_eq!(document.root().attribute(None, "b"), Some("<>&'\"AB"));
}

#[test]
fn a_reference_to_a_character_xml_does_not_allow_is_damage() {
    for packet in [
        "<a>&#0;</a>",
        "<a>&#x0;</a>",
        "<a>&#x110000;</a>",
        "<a>&#xD800;</a>",
        "<a>&#xFFFE;</a>",
        "<a>&#99999999999999999999;</a>",
    ] {
        let err = damage(packet.as_bytes());
        assert_eq!(err.offset(), Some(3), "{packet}");
    }
    let err = damage(b"<a b='&#1;'/>");
    assert_eq!(err.offset(), Some(6));
}

#[test]
fn a_malformed_reference_is_damage() {
    for packet in [
        "<a>&#;</a>",
        "<a>&#x;</a>",
        "<a>&#X41;</a>",
        "<a>&#65</a>",
        "<a>&lt</a>",
        "<a>& b</a>",
    ] {
        damage(packet.as_bytes());
    }
}

#[test]
fn an_entity_that_is_not_predefined_is_damage() {
    let err = damage(b"<a>caf&eacute;</a>");
    assert_eq!(
        err.to_string(),
        "an entity that is not predefined at byte 6"
    );
    damage(b"<a b='&nbsp;'/>");
}

#[test]
fn cdata_keeps_its_text_as_written() {
    let document = read("<a>x <![CDATA[< y ]] & z]]> w</a>");
    assert_eq!(text(&document), "x < y ]] & z w");
    assert_eq!(elements(document.root()).len(), 0);
    damage(b"<a><![CDATA[never closed</a>");
    damage(b"<![CDATA[outside]]><a/>");
}

#[test]
fn comments_and_processing_instructions_are_skipped_anywhere() {
    let document = read(
        "<?pi before?><!-- before --><a><!-- c --><b/><?pi data?><c/>t<!--x-->u<?p?>v</a><!-- after --><?pi after?>",
    );
    let names: Vec<&str> = elements(document.root())
        .iter()
        .map(|e| e.local())
        .collect();
    assert_eq!(names, ["b", "c"]);
    assert_eq!(text(&document), "tuv");
}

#[test]
fn a_comment_holding_two_dashes_or_never_closed_is_damage() {
    damage(b"<a><!-- a -- b --></a>");
    damage(b"<a><!-- ends with three ---></a>");
    damage(b"<a><!-- never closed</a>");
    read("<a><!----></a>");
}

#[test]
fn a_processing_instruction_named_xml_past_the_start_is_damage() {
    damage(b"<a><?xml version='1.0'?></a>");
    damage(b"<!-- c --><?xml version='1.0'?><a/>");
    damage(b"<a><?XmL x?></a>");
    damage(b"<a><?never closed</a>");
}

#[test]
fn line_ends_become_lf_in_text_and_spaces_in_attributes() {
    let document = read("<a b='1\r\n2\r3\n4'>1\r\n2\r3\n4<![CDATA[\r\n5\r]]></a>");
    assert_eq!(text(&document), "1\n2\n3\n4\n5\n");
    assert_eq!(document.root().attribute(None, "b"), Some("1 2 3 4"));
}

#[test]
fn a_tab_or_newline_in_an_attribute_becomes_a_space_but_not_through_a_reference() {
    let document = read("<a b='x\ty\nz  w' c='x&#9;y&#10;z'/>");
    assert_eq!(document.root().attribute(None, "b"), Some("x y z  w"));
    assert_eq!(document.root().attribute(None, "c"), Some("x\ty\nz"));
}

#[test]
fn attributes_take_either_quote() {
    let document = read(r#"<a b='say "hi"' c="it's"/>"#);
    assert_eq!(document.root().attribute(None, "b"), Some("say \"hi\""));
    assert_eq!(document.root().attribute(None, "c"), Some("it's"));
    damage(b"<a b=1/>");
    damage(b"<a b='1/>");
}

#[test]
fn a_leading_byte_order_mark_is_skipped() {
    let document = read("\u{FEFF}<a>x</a>");
    assert_eq!(document.root().local(), "a");
    assert_eq!(text(&document), "x");
    read("\u{FEFF}<?xml version='1.0' encoding='UTF-8'?><a/>");
}

#[test]
fn a_name_may_hold_letters_outside_ascii() {
    let document = read("<é:ö xmlns:é='urn:x' é:ü='1'/>");
    let root = document.root();
    assert_eq!(root.namespace(), Some("urn:x"));
    assert_eq!(root.local(), "ö");
    assert_eq!(root.attribute(Some("urn:x"), "ü"), Some("1"));
    // U+00D7, the multiplication sign, is no letter.
    damage("<a\u{D7}b/>".as_bytes());
    damage(b"<1a/>");
}

#[test]
fn bytes_that_are_not_utf8_are_damage_at_their_offset() {
    let err = damage(b"<a>caf\xE9</a>");
    assert_eq!(err.to_string(), "the XML is not UTF-8 at byte 6");
}

#[test]
fn utf16_and_utf32_are_damage() {
    let utf16le: Vec<u8> = "\u{FEFF}<a/>"
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    let utf16be: Vec<u8> = "<a/>".encode_utf16().flat_map(u16::to_be_bytes).collect();
    let utf32be: Vec<u8> = "<a/>"
        .chars()
        .flat_map(|c| u32::from(c).to_be_bytes())
        .collect();
    for bytes in [utf16le, utf16be, utf32be] {
        let err = damage(&bytes);
        assert_eq!(
            err.to_string(),
            "the XML is in UTF-16 or UTF-32, not UTF-8 at byte 0"
        );
    }
}

#[test]
fn a_character_xml_does_not_allow_is_damage() {
    let err = damage(b"<a>\x01</a>");
    assert_eq!(err.offset(), Some(3));
    damage(b"<a>\0</a>");
    damage("<a>\u{FFFF}</a>".as_bytes());
}

#[test]
fn an_xml_declaration_must_name_utf8_and_xml_1_0() {
    read("<?xml version=\"1.0\" encoding=\"UTF-8\"?><a/>");
    read("<?xml version='1.0' encoding='utf-8' standalone='yes'?>\n<a/>");
    read("<?xml version = '1.0' ?><a/>");
    // A later 1.x version is read as 1.0 (XML 1.0, section 2.8).
    read("<?xml version='1.2'?><a/>");
    for (packet, message) in [
        (
            "<?xml version='1.0' encoding='ISO-8859-1'?><a/>",
            "the XML declaration names an encoding other than UTF-8",
        ),
        (
            "<?xml version='1.0' encoding='UTF-16'?><a/>",
            "the XML declaration names an encoding other than UTF-8",
        ),
        (
            "<?xml version='1.1'?><a/>",
            "the XML declaration names version 1.1",
        ),
        (
            "<?xml version='2.0'?><a/>",
            "an XML declaration with a malformed version",
        ),
        (
            "<?xml encoding='UTF-8'?><a/>",
            "an XML declaration without its version",
        ),
        (
            "<?xml version='1.0' standalone='maybe'?><a/>",
            "an XML declaration with a malformed standalone",
        ),
        (
            "<?xml version='1.0' encoding='8bit'?><a/>",
            "an XML declaration with a malformed encoding name",
        ),
        (
            "<?xml version='1.0'encoding='UTF-8'?><a/>",
            "a malformed XML declaration",
        ),
    ] {
        let err = damage(packet.as_bytes());
        assert_eq!(err.to_string(), format!("{message} at byte 0"), "{packet}");
    }
}

#[test]
fn a_doctype_is_damage() {
    let err = damage(b"<!DOCTYPE a [<!ENTITY e 'x'>]><a>&e;</a>");
    assert_eq!(err.to_string(), "the XML has a DOCTYPE at byte 0");
    damage(b"<a><!DOCTYPE a></a>");
    damage(b"<a><!ELEMENT a ANY></a>");
}

#[test]
fn an_undeclared_prefix_is_damage() {
    // As Sony Ericsson phones write `cell:`.
    let err = damage(b"<x:xmpmeta xmlns:x='adobe:ns:meta/'><cell:Model/></x:xmpmeta>");
    assert_eq!(err.to_string(), "a prefix that is not declared at byte 36");
    damage(b"<a cell:b='1'/>");
    damage(b"<p:a xmlns:p='urn:1'/><p:b/>");
}

#[test]
fn a_default_namespace_holds_elements_but_not_attributes() {
    let document = read("<a xmlns='urn:d' c='1'><b/></a>");
    let root = document.root();
    assert!(root.is("urn:d", "a"));
    assert_eq!(root.attribute(None, "c"), Some("1"));
    assert_eq!(root.attribute(Some("urn:d"), "c"), None);
    assert!(elements(root)[0].is("urn:d", "b"));
}

#[test]
fn a_prefix_declared_again_in_a_child_holds_only_there() {
    let document = read("<p:a xmlns:p='urn:1'><p:b xmlns:p='urn:2'/><p:c/></p:a>");
    let children = elements(document.root());
    assert!(children[0].is("urn:2", "b"));
    assert!(children[1].is("urn:1", "c"));
    assert!(document.root().is("urn:1", "a"));
}

#[test]
fn an_empty_default_namespace_undeclares_it() {
    let document = read("<a xmlns='urn:d'><b xmlns=''><c/></b><d/></a>");
    let children = elements(document.root());
    assert_eq!(children[0].namespace(), None);
    assert_eq!(elements(children[0])[0].namespace(), None);
    assert_eq!(children[1].namespace(), Some("urn:d"));
}

#[test]
fn the_xml_prefix_needs_no_declaration() {
    let document = read("<a xml:lang='en'/>");
    assert_eq!(
        document.root().attribute(Some(namespaces::XML), "lang"),
        Some("en")
    );
    read("<a xmlns:xml='http://www.w3.org/XML/1998/namespace' xml:lang='en'/>");
}

#[test]
fn a_declaration_namespaces_in_xml_forbids_is_damage() {
    for packet in [
        "<a xmlns:p=''/>",
        "<a xmlns:xml='urn:x'/>",
        "<a xmlns:p='http://www.w3.org/XML/1998/namespace'/>",
        "<a xmlns='http://www.w3.org/XML/1998/namespace'/>",
        "<a xmlns:xmlns='urn:x'/>",
        "<a xmlns:p='http://www.w3.org/2000/xmlns/'/>",
        "<xmlns:a/>",
    ] {
        damage(packet.as_bytes());
    }
}

#[test]
fn an_attribute_repeated_after_its_prefix_is_resolved_is_damage() {
    let err = damage(b"<a xmlns:p='urn:1' xmlns:q='urn:1' p:b='1' q:b='2'/>");
    assert_eq!(
        err.to_string(),
        "an attribute repeated in one tag at byte 43"
    );
    damage(b"<a b='1' b='2'/>");
    damage(b"<a xmlns:p='urn:1' xmlns:p='urn:2'/>");
    // The same local name in two namespaces, or in none and one, is two
    // attributes.
    read("<a xmlns:p='urn:1' xmlns:q='urn:2' p:b='1' q:b='2' b='3'/>");
}

#[test]
fn a_less_than_sign_in_an_attribute_is_damage() {
    let err = damage(b"<a b='x<y'/>");
    assert_eq!(err.to_string(), "< in an attribute value at byte 7");
    read("<a b='x&lt;y &gt; z'/>");
}

#[test]
fn a_name_with_a_misplaced_colon_is_damage() {
    for packet in [
        "<a:b:c xmlns:a='urn:1'/>",
        "<:a/>",
        "<a: />",
        "<a xmlns:p='urn:1' p:b:c='1'/>",
        "<a xmlns:p:q='urn:1'/>",
        "<p:1 xmlns:p='urn:1'/>",
    ] {
        let err = damage(packet.as_bytes());
        assert_eq!(
            err.to_string().split(" at byte").next(),
            Some("a name with a misplaced colon"),
            "{packet}"
        );
    }
}

#[test]
fn elements_nest_to_the_limit_on_depth_and_no_deeper() {
    let limits = Limits::default().with_max_xml_depth(3);
    assert!(parse(b"<a><b><c/></b></a>", &limits).is_ok());
    let err = parse(b"<a><b><c><d/></c></b></a>", &limits)
        .err()
        .expect("past the limit");
    assert_eq!(err.kind(), ErrorKind::LimitExceeded);
    assert_eq!(
        err.to_string(),
        "the XML nests deeper than the limit at byte 9"
    );
    // 64 levels by default.
    let deep = format!("{}{}", "<a>".repeat(64), "</a>".repeat(64));
    read(&deep);
    let deeper = format!("{}{}", "<a>".repeat(65), "</a>".repeat(65));
    let err = parse(deeper.as_bytes(), &Limits::default())
        .err()
        .expect("past the limit");
    assert_eq!(err.kind(), ErrorKind::LimitExceeded);
}

#[test]
fn an_element_not_closed_at_the_end_is_damage() {
    let err = damage(b"<a><b></b><c>");
    assert_eq!(err.to_string(), "an element is not closed at byte 10");
    damage(b"<a");
    damage(b"<a b='1'");
}

#[test]
fn nuls_and_spaces_after_the_packet_wrapper_are_padding() {
    // A Z 9 pads its packet to 32,768 bytes with spaces inside the
    // wrapper. NULs after the wrapper, which a value in a file may
    // hold past the packet's text, are no part of the XML either.
    let mut packet = "<?xpacket begin='\u{FEFF}' id='W5M0MpCehiHzreSzNTczkc9d'?>\n<a>x</a>\n"
        .to_owned()
        .into_bytes();
    packet.extend_from_slice(&[b' '; 300]);
    packet.extend_from_slice(b"\n<?xpacket end='w'?>");
    packet.extend_from_slice(&[0; 200]);
    let document = parse(&packet, &Limits::default()).expect("padded packet");
    assert_eq!(text(&document), "x");
    // A NUL inside the packet is no padding.
    damage(b"<a>x</a>\0 ");
    // NULs alone are an empty packet, not UTF-16.
    let err = damage(b"\0\0\0");
    assert_eq!(err.to_string(), "the XML has no element at byte 0");
}

#[test]
fn an_end_tag_that_does_not_match_is_damage() {
    let err = damage(b"<a><b></a></b>");
    assert_eq!(
        err.to_string(),
        "an end tag does not match its start tag at byte 6"
    );
    damage(b"<p:a xmlns:p='urn:1' xmlns:q='urn:1'></q:a>");
    damage(b"<a></a ");
}

#[test]
fn anything_but_markup_outside_the_root_is_damage() {
    for packet in [
        "<a/><b/>",
        "<a/>x",
        "x<a/>",
        "</a>",
        "",
        "   ",
        "<!-- only a comment -->",
    ] {
        damage(packet.as_bytes());
    }
}

#[test]
fn a_closing_cdata_delimiter_in_text_is_damage() {
    damage(b"<a>x ]]> y</a>");
    read("<a>x ]] > y</a>");
}

#[test]
fn attributes_must_be_apart_and_have_values() {
    damage(b"<a b='1'c='2'/>");
    damage(b"<a b/>");
    read("<a b = '1'\n\tc='2' />");
}

#[test]
fn text_between_elements_is_kept_in_order() {
    let document = read("<a>x<b>y</b>z</a>");
    let children: Vec<String> = document
        .root()
        .children()
        .map(|child| match child {
            Child::Text(run) => format!("text {run}"),
            Child::Element(element) => format!("element {}", element.local()),
        })
        .collect();
    assert_eq!(children, ["text x", "element b", "text z"]);
    let b = elements(document.root())[0];
    assert_eq!(b.parent().map(Element::local), Some("a"));
    assert!(document.root().parent().is_none());
    let names: Vec<&str> = document.elements().map(Element::local).collect();
    assert_eq!(names, ["a", "b"]);
}

#[test]
fn every_cut_of_a_packet_parses_or_fails_without_panicking() {
    let packet = "\u{FEFF}<?xml version='1.0' encoding='UTF-8'?>\
            <x:xmpmeta xmlns:x='adobe:ns:meta/' x:xmptk='t'><!-- c -->\
            <rdf:RDF xmlns:rdf='http://www.w3.org/1999/02/22-rdf-syntax-ns#'>\
            <rdf:Description rdf:about='' xmlns:dc='http://purl.org/dc/elements/1.1/'>\
            <dc:title><rdf:Alt><rdf:li xml:lang='x-default'>&lt;caf&#xE9;&gt;\r\n<![CDATA[]]]]></rdf:li>\
            </rdf:Alt></dc:title><?pi x?></rdf:Description></rdf:RDF></x:xmpmeta>";
    let bytes = packet.as_bytes();
    assert!(parse(bytes, &Limits::default()).is_ok());
    for len in 0..bytes.len() {
        let _ = parse(&bytes[..len], &Limits::default());
    }
}
