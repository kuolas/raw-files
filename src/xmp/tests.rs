// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::namespaces::{DC, RDF, XML, XMP};
use crate::options::Options;

#[test]
fn a_simple_value_gives_its_text_and_nothing_of_another_form() {
    let value = XmpValue::simple("3");
    assert_eq!(value.form(), &XmpForm::Simple("3".to_owned()));
    assert_eq!(value.text(), Some("3"));
    assert!(value.fields().is_empty());
    assert!(value.items().is_empty());
    assert!(value.qualifiers().is_empty());
    assert_eq!(value.language(), None);
    assert_eq!(XmpValue::from("3"), value);
    assert_eq!(XmpValue::from(String::from("3")), value);
}

#[test]
fn a_uri_gives_its_text_and_is_not_a_simple_value() {
    let value = XmpValue::uri("https://example.com/");
    assert_eq!(
        value.form(),
        &XmpForm::Uri("https://example.com/".to_owned())
    );
    assert_eq!(value.text(), Some("https://example.com/"));
    assert_ne!(value, XmpValue::simple("https://example.com/"));
}

#[test]
fn a_structure_gives_its_fields_and_nothing_of_another_form() {
    let value = XmpValue::structure([
        XmpProperty::new(DC, "w", "8.5"),
        XmpProperty::new(DC, "h", "11.0"),
    ]);
    assert_eq!(value.text(), None);
    assert!(value.items().is_empty());
    let names: Vec<&str> = value.fields().iter().map(XmpProperty::name).collect();
    assert_eq!(names, ["w", "h"]);
    assert_eq!(value.field(DC, "h").and_then(XmpValue::text), Some("11.0"));
    assert_eq!(value.field(XMP, "h"), None);
    assert_eq!(value.field(DC, "unit"), None);
}

#[test]
fn a_structure_keeps_the_first_of_a_repeated_field() {
    let value = XmpValue::structure([
        XmpProperty::new(DC, "w", "first"),
        XmpProperty::new(XMP, "w", "other namespace"),
        XmpProperty::new(DC, "w", "repeat"),
    ]);
    assert_eq!(value.fields().len(), 2);
    assert_eq!(value.field(DC, "w").and_then(XmpValue::text), Some("first"));
    assert_eq!(
        value.field(XMP, "w").and_then(XmpValue::text),
        Some("other namespace")
    );
}

#[test]
fn an_array_gives_its_items_and_nothing_of_another_form() {
    let value = XmpValue::array(XmpArrayKind::Ordered, ["a".into(), "b".into()]);
    assert_eq!(value.text(), None);
    assert!(value.fields().is_empty());
    assert_eq!(value.field(DC, "a"), None);
    let items: Vec<&str> = value.items().iter().filter_map(XmpValue::text).collect();
    assert_eq!(items, ["a", "b"]);
    match value.form() {
        XmpForm::Array { kind, items } => {
            assert_eq!(*kind, XmpArrayKind::Ordered);
            assert_eq!(items.len(), 2);
        }
        other => panic!("not an array: {other:?}"),
    }
}

#[test]
fn an_array_kind_is_named_after_its_rdf_element_and_orders_as_listed() {
    let kinds = [
        XmpArrayKind::Unordered,
        XmpArrayKind::Ordered,
        XmpArrayKind::Alternative,
    ];
    let names: Vec<String> = kinds.iter().map(ToString::to_string).collect();
    assert_eq!(names, ["Bag", "Seq", "Alt"]);
    assert!(
        kinds
            .iter()
            .zip(&names)
            .all(|(kind, name)| kind.name() == name)
    );
    assert!(kinds.windows(2).all(|pair| pair[0] < pair[1]));
}

#[test]
fn an_empty_array_and_an_empty_structure_differ_from_each_other() {
    let array = XmpValue::array(XmpArrayKind::Unordered, []);
    let structure = XmpValue::structure([]);
    assert!(array.items().is_empty() && structure.fields().is_empty());
    assert_ne!(array, structure);
    assert_ne!(array, XmpValue::array(XmpArrayKind::Ordered, []));
}

#[test]
fn qualifiers_are_kept_in_order_and_a_name_set_again_replaces_its_value() {
    let value = XmpValue::simple("Monet")
        .with_qualifier(RDF, "type", XmpValue::uri("https://example.com/Person"))
        .with_language("fr")
        .with_qualifier(DC, "role", "painter")
        .with_language("en");
    let names: Vec<&str> = value.qualifiers().iter().map(XmpProperty::name).collect();
    assert_eq!(names, ["type", "lang", "role"]);
    assert_eq!(value.language(), Some("en"));
    assert_eq!(
        value.qualifier(XML, "lang").and_then(XmpValue::text),
        Some("en")
    );
    assert_eq!(
        value.qualifier(DC, "role").and_then(XmpValue::text),
        Some("painter")
    );
    assert_eq!(value.qualifier(DC, "lang"), None);
    // The value itself is unchanged by its qualifiers.
    assert_eq!(value.text(), Some("Monet"));
}

#[test]
fn language_gives_the_text_as_written_and_compares_nothing() {
    let value = XmpValue::simple("Hello").with_language("EN-us");
    assert_eq!(value.language(), Some("EN-us"));
    assert_ne!(value, XmpValue::simple("Hello").with_language("en-US"));
}

#[test]
fn an_empty_packet_has_no_property_toolkit_or_resource() {
    let xmp = Xmp::default();
    assert!(xmp.is_empty());
    assert_eq!(xmp.len(), 0);
    assert_eq!(xmp.iter().count(), 0);
    assert_eq!(xmp.property(XMP, "Rating"), None);
    assert_eq!(xmp.toolkit(), None);
    assert_eq!(xmp.about(), None);
}

#[test]
fn properties_iterate_in_the_order_built() {
    let xmp = Xmp::default()
        .with_property(XMP, "Rating", "3")
        .with_property(DC, "format", "image/jpeg")
        .with_property(XMP, "Label", "Red");
    let names: Vec<&str> = xmp.iter().map(XmpProperty::name).collect();
    assert_eq!(names, ["Rating", "format", "Label"]);
    let by_ref: Vec<&str> = (&xmp).into_iter().map(XmpProperty::name).collect();
    assert_eq!(by_ref, names);
    assert_eq!(xmp.len(), 3);
    assert!(!xmp.is_empty());
}

#[test]
fn with_property_replaces_a_property_of_the_same_name_in_place() {
    let xmp = Xmp::default()
        .with_property(XMP, "Rating", "3")
        .with_property(DC, "format", "image/jpeg")
        .with_property(XMP, "Rating", "5");
    let names: Vec<&str> = xmp.iter().map(XmpProperty::name).collect();
    assert_eq!(names, ["Rating", "format"]);
    assert_eq!(
        xmp.property(XMP, "Rating").and_then(XmpValue::text),
        Some("5")
    );
}

#[test]
fn property_finds_by_a_constant_or_the_same_uri_written_out_never_by_prefix() {
    let xmp = Xmp::default().with_property(XMP, "Rating", "3");
    let written_out = String::from("http://ns.adobe.com/xap/1.0/");
    assert_eq!(
        xmp.property(XMP, "Rating"),
        xmp.property(&written_out, "Rating")
    );
    assert!(xmp.property(XMP, "Rating").is_some());
    assert_eq!(xmp.property("xmp", "Rating"), None);
    assert_eq!(xmp.property("http://ns.adobe.com/xap/1.0", "Rating"), None);
    assert_eq!(xmp.property(XMP, "rating"), None);
}

#[test]
fn in_namespace_gives_one_namespace_in_order() {
    let xmp = Xmp::default()
        .with_property(XMP, "Rating", "3")
        .with_property(DC, "format", "image/jpeg")
        .with_property(XMP, "Label", "Red");
    let names: Vec<&str> = xmp.in_namespace(XMP).map(XmpProperty::name).collect();
    assert_eq!(names, ["Rating", "Label"]);
    assert_eq!(xmp.in_namespace(RDF).count(), 0);
}

#[test]
fn with_toolkit_and_with_about_set_what_their_getters_give() {
    let xmp = Xmp::default()
        .with_toolkit("first")
        .with_toolkit("XMP Core 4.4.0-Exiv2")
        .with_about("uuid:1");
    assert_eq!(xmp.toolkit(), Some("XMP Core 4.4.0-Exiv2"));
    assert_eq!(xmp.about(), Some("uuid:1"));
    assert!(xmp.is_empty());
    assert_ne!(xmp, Xmp::default());
}

/// A sidecar as darktable writes one: an XML declaration and no packet
/// wrapper, with Exiv2's toolkit.
const DARKTABLE: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
        <x:xmpmeta xmlns:x=\"adobe:ns:meta/\" x:xmptk=\"XMP Core 4.4.0-Exiv2\">\n\
         <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n\
          <rdf:Description rdf:about=\"\" xmlns:xmp=\"http://ns.adobe.com/xap/1.0/\" xmp:Rating=\"1\"/>\n\
         </rdf:RDF>\n\
        </x:xmpmeta>\n";

/// A path in the temporary folder for this test's file, removed when
/// dropped.
struct TempFile(std::path::PathBuf);

impl TempFile {
    fn new(name: &str, bytes: &[u8]) -> Self {
        let path = std::env::temp_dir().join(format!("raw-files-{}-{name}", std::process::id()));
        std::fs::write(&path, bytes).expect("a temporary file");
        Self(path)
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn with_cap(bytes: u64) -> Options {
    Options::new().with_limits(Limits::default().with_max_value_bytes(bytes))
}

#[test]
fn a_sidecar_with_a_declaration_and_no_wrapper_is_read() {
    let xmp = Xmp::from_reader(DARKTABLE.as_bytes()).expect("darktable's form");
    assert_eq!(xmp.toolkit(), Some("XMP Core 4.4.0-Exiv2"));
    assert_eq!(
        xmp.property(XMP, "Rating").and_then(XmpValue::text),
        Some("1")
    );
    assert_eq!(
        Xmp::from_bytes(DARKTABLE.as_bytes()).expect("the same"),
        xmp
    );
}

#[test]
fn open_reads_a_file_and_fails_on_a_missing_one() {
    let file = TempFile::new("open.xmp", DARKTABLE.as_bytes());
    let xmp = Xmp::open(&file.0).expect("the sidecar");
    assert_eq!(
        xmp.property(XMP, "Rating").and_then(XmpValue::text),
        Some("1")
    );
    let missing = std::env::temp_dir().join("raw-files-no-such-sidecar.xmp");
    let err = Xmp::open(missing).expect_err("no such file");
    assert_eq!(err.kind(), crate::ErrorKind::Io);
}

#[test]
fn a_sidecar_is_read_up_to_the_cap_on_one_value_and_no_further() {
    let len = u64::try_from(DARKTABLE.len()).expect("a short text");
    let file = TempFile::new("cap.xmp", DARKTABLE.as_bytes());
    assert!(with_cap(len).xmp_from_reader(DARKTABLE.as_bytes()).is_ok());
    assert!(with_cap(len).open_xmp(&file.0).is_ok());
    for err in [
        with_cap(len - 1).xmp_from_reader(DARKTABLE.as_bytes()),
        with_cap(len - 1).open_xmp(&file.0),
    ]
    .map(|result| result.expect_err("one byte past the cap"))
    {
        assert_eq!(err.kind(), crate::ErrorKind::LimitExceeded);
        assert_eq!(err.offset(), Some(len - 1));
    }
    // Bytes in memory are already read: the cap is on reading.
    assert!(
        with_cap(len - 1)
            .xmp_from_bytes(DARKTABLE.as_bytes())
            .is_ok()
    );
}

#[test]
fn a_reader_that_fails_is_an_io_error() {
    struct Failing;
    impl Read for Failing {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("the disk went away"))
        }
    }
    let err = Xmp::from_reader(Failing).expect_err("a failing reader");
    assert_eq!(err.kind(), crate::ErrorKind::Io);
}

#[test]
fn the_options_limits_reach_the_reader() {
    let options = Options::new().with_limits(Limits::default().with_max_xmp_values(0));
    let err = options
        .xmp_from_bytes(DARKTABLE.as_bytes())
        .expect_err("no value allowed");
    assert_eq!(err.kind(), crate::ErrorKind::LimitExceeded);
    let err = options
        .xmp_from_reader(DARKTABLE.as_bytes())
        .expect_err("no value allowed");
    assert_eq!(err.kind(), crate::ErrorKind::LimitExceeded);
    let shallow = Options::new().with_limits(Limits::default().with_max_xml_depth(2));
    let err = shallow
        .xmp_from_bytes(DARKTABLE.as_bytes())
        .expect_err("three levels");
    assert_eq!(err.kind(), crate::ErrorKind::LimitExceeded);
}

/// A packet whose one `rdf:Description` holds `attributes` and `body`.
fn packet(attributes: &str, body: &str) -> Xmp {
    let text = format!(
        "<x:xmpmeta xmlns:x='adobe:ns:meta/'>\
             <rdf:RDF xmlns:rdf='http://www.w3.org/1999/02/22-rdf-syntax-ns#'>\
             <rdf:Description rdf:about='' xmlns:xmp='http://ns.adobe.com/xap/1.0/' {attributes}>\
             {body}</rdf:Description></rdf:RDF></x:xmpmeta>"
    );
    Xmp::from_bytes(text.as_bytes()).expect("a packet")
}

#[test]
fn the_rating_is_read_as_an_attribute_and_as_an_element() {
    let stars = |n, d| {
        Some(Rating::Stars(
            crate::Rational::new(n, d).expect("a fraction"),
        ))
    };
    assert_eq!(packet("xmp:Rating='2.5'", "").rating(), stars(25, 10));
    assert_eq!(
        packet("", "<xmp:Rating>-1</xmp:Rating>").rating(),
        Some(Rating::Rejected)
    );
    assert_eq!(packet("xmp:Rating='0'", "").rating(), Some(Rating::Unrated));
    assert_eq!(packet("", "").rating(), None);
    assert_eq!(packet("xmp:Rating='6'", "").rating(), None);
    assert_eq!(packet("xmp:Rating=''", "").rating(), None);
}

#[test]
fn a_rating_that_is_not_simple_text_gives_none() {
    let uri = Xmp::default().with_property(XMP, "Rating", XmpValue::uri("3"));
    assert_eq!(uri.rating(), None);
    let array = Xmp::default().with_property(
        XMP,
        "Rating",
        XmpValue::array(XmpArrayKind::Ordered, ["3".into()]),
    );
    assert_eq!(array.rating(), None);
}

#[test]
fn the_label_is_read_as_an_attribute_and_as_an_element_and_cleaned() {
    assert_eq!(packet("xmp:Label='Red'", "").label(), Some("Red"));
    assert_eq!(
        packet("", "<xmp:Label>  Second pick </xmp:Label>").label(),
        Some("Second pick")
    );
    assert_eq!(packet("xmp:Label='   '", "").label(), None);
    assert_eq!(packet("", "").label(), None);
    let cut = Xmp::default().with_property(XMP, "Label", "Blue\0junk");
    assert_eq!(cut.label(), Some("Blue"));
    let uri = Xmp::default().with_property(XMP, "Label", XmpValue::uri("Red"));
    assert_eq!(uri.label(), None);
}

#[test]
fn a_damaged_rating_costs_only_itself() {
    let xmp = packet("xmp:Rating='1e0' xmp:Label='Green'", "");
    assert_eq!(xmp.rating(), None);
    assert_eq!(xmp.label(), Some("Green"));
    assert_eq!(
        xmp.property(XMP, "Rating").and_then(XmpValue::text),
        Some("1e0")
    );
}

#[test]
fn a_property_gives_its_name_and_value() {
    let property = XmpProperty::new(DC, "format", "image/jpeg");
    assert_eq!(property.namespace(), DC);
    assert_eq!(property.name(), "format");
    assert_eq!(property.value(), &XmpValue::simple("image/jpeg"));
}
