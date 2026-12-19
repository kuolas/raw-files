// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::error::ErrorKind;
use crate::namespaces::{DC, XMP};
use crate::xmp::XmpForm;

/// The `xmlns` declarations a packet's tests use.
const NS: &str = "xmlns:rdf='http://www.w3.org/1999/02/22-rdf-syntax-ns#' \
        xmlns:xmp='http://ns.adobe.com/xap/1.0/' xmlns:dc='http://purl.org/dc/elements/1.1/' \
        xmlns:ex='urn:example:'";

/// A packet of `descriptions` in `rdf:RDF` in `x:xmpmeta`.
fn packet(descriptions: &str) -> String {
    format!(
        "<x:xmpmeta xmlns:x='adobe:ns:meta/' x:xmptk='test'><rdf:RDF {NS}>{descriptions}</rdf:RDF></x:xmpmeta>"
    )
}

/// The properties of one `rdf:Description` holding `body`.
fn read_body(body: &str) -> Xmp {
    let text = packet(&format!(
        "<rdf:Description rdf:about=''>{body}</rdf:Description>"
    ));
    Xmp::from_bytes(text.as_bytes()).expect("a packet")
}

fn text<'a>(xmp: &'a Xmp, namespace: &str, name: &str) -> Option<&'a str> {
    xmp.property(namespace, name).and_then(XmpValue::text)
}

fn names(xmp: &Xmp) -> Vec<&str> {
    xmp.iter().map(XmpProperty::name).collect()
}

#[test]
fn a_packet_in_xmpmeta_gives_its_toolkit_and_properties() {
    let xmp = read_body("<xmp:Rating>3</xmp:Rating>");
    assert_eq!(xmp.toolkit(), Some("test"));
    assert_eq!(xmp.about(), None);
    assert_eq!(text(&xmp, XMP, "Rating"), Some("3"));
    assert_eq!(xmp.len(), 1);
}

#[test]
fn a_bare_rdf_element_is_a_packet_with_no_toolkit() {
    let text = format!("<rdf:RDF {NS}><rdf:Description xmp:Rating='2'/></rdf:RDF>");
    let xmp = Xmp::from_bytes(text.as_bytes()).expect("a packet");
    assert_eq!(xmp.toolkit(), None);
    assert_eq!(names(&xmp), ["Rating"]);
}

#[test]
fn the_first_rdf_element_is_read_wherever_it_lies() {
    // XMP Part 1, section 7.3.1, allows other XML around rdf:RDF.
    let text = format!(
        "<doc xmlns:x='adobe:ns:meta/'><other/><x:xmpmeta x:xmptk='inner'><wrap><rdf:RDF {NS}>\
             <rdf:Description xmp:Rating='4'/></rdf:RDF></wrap></x:xmpmeta>\
             <rdf:RDF {NS}><rdf:Description xmp:Label='second'/></rdf:RDF></doc>"
    );
    let xmp = Xmp::from_bytes(text.as_bytes()).expect("a packet");
    assert_eq!(xmp.toolkit(), Some("inner"));
    assert_eq!(names(&xmp), ["Rating"]);
}

#[test]
fn xml_with_no_rdf_element_is_damage() {
    let err = Xmp::from_bytes(b"<x:xmpmeta xmlns:x='adobe:ns:meta/'/>").expect_err("damage");
    assert_eq!(err.kind(), ErrorKind::Malformed);
    assert_eq!(
        err.to_string(),
        "the XML holds no rdf:RDF element at byte 0"
    );
}

#[test]
fn an_empty_rdf_element_is_an_empty_packet() {
    // As the D600 and other Nikon bodies write.
    let xmp = Xmp::from_bytes(packet("").as_bytes()).expect("a packet");
    assert!(xmp.is_empty());
    assert_eq!(xmp.toolkit(), Some("test"));
    let empty = Xmp::from_bytes(packet("<rdf:Description rdf:about=''/>").as_bytes());
    assert!(empty.expect("a packet").is_empty());
}

#[test]
fn a_property_as_an_attribute_and_as_an_element_gives_a_simple_value() {
    let text = packet(
        "<rdf:Description rdf:about='' xmp:Rating='3'><xmp:Label>Red</xmp:Label></rdf:Description>",
    );
    let xmp = Xmp::from_bytes(text.as_bytes()).expect("a packet");
    assert_eq!(names(&xmp), ["Rating", "Label"]);
    assert_eq!(xmp.property(XMP, "Rating"), Some(&XmpValue::simple("3")));
    assert_eq!(xmp.property(XMP, "Label"), Some(&XmpValue::simple("Red")));
}

#[test]
fn a_simple_value_keeps_its_white_space_and_may_be_empty() {
    let xmp = read_body("<dc:format>  image/jpeg\n</dc:format><xmp:Label/><ex:a></ex:a>");
    assert_eq!(text(&xmp, DC, "format"), Some("  image/jpeg\n"));
    assert_eq!(text(&xmp, XMP, "Label"), Some(""));
    assert_eq!(text(&xmp, "urn:example:", "a"), Some(""));
}

#[test]
fn an_rdf_resource_gives_a_uri() {
    let xmp = read_body("<xmp:BaseURL rdf:resource='https://example.com/'/>");
    assert_eq!(
        xmp.property(XMP, "BaseURL").map(XmpValue::form),
        Some(&XmpForm::Uri("https://example.com/".to_owned()))
    );
    // Text beside the resource breaks section 7.5.
    let xmp = read_body(
        "<xmp:BaseURL rdf:resource='https://example.com/'>text</xmp:BaseURL><xmp:Label>kept</xmp:Label>",
    );
    assert_eq!(names(&xmp), ["Label"]);
}

#[test]
fn several_descriptions_are_one_property_set_in_document_order() {
    let text = packet(
        "<rdf:Description rdf:about='' xmp:Rating='1'/>\
             <rdf:Description rdf:about=''><dc:format>image/jpeg</dc:format></rdf:Description>\
             <rdf:Description rdf:about='' xmp:Label='Red'/>",
    );
    let xmp = Xmp::from_bytes(text.as_bytes()).expect("a packet");
    assert_eq!(names(&xmp), ["Rating", "format", "Label"]);
}

#[test]
fn a_repeated_property_gives_its_first_value() {
    let xmp = read_body("<xmp:Label>first</xmp:Label><xmp:Label>second</xmp:Label>");
    assert_eq!(text(&xmp, XMP, "Label"), Some("first"));
    assert_eq!(xmp.len(), 1);
    // As an attribute, then an element: the attribute comes first.
    let text = packet(
        "<rdf:Description rdf:about='' xmp:Rating='3'><xmp:Rating>5</xmp:Rating></rdf:Description>\
             <rdf:Description rdf:about='' xmp:Rating='4'/>",
    );
    let xmp = Xmp::from_bytes(text.as_bytes()).expect("a packet");
    assert_eq!(xmp.property(XMP, "Rating"), Some(&XmpValue::simple("3")));
    assert_eq!(xmp.len(), 1);
}

#[test]
fn the_xmp_namespace_under_any_prefix_is_found_by_one_lookup() {
    // The Nikon 1 bodies bind the XMP namespace to `xap`.
    let xap = "<x:xmpmeta xmlns:x='adobe:ns:meta/'><rdf:RDF \
            xmlns:rdf='http://www.w3.org/1999/02/22-rdf-syntax-ns#'>\
            <rdf:Description rdf:about='' xmlns:xap='http://ns.adobe.com/xap/1.0/' xap:Rating='0'/>\
            </rdf:RDF></x:xmpmeta>";
    let xmp = Xmp::from_bytes(xap.as_bytes()).expect("a packet");
    assert_eq!(text(&xmp, XMP, "Rating"), Some("0"));
}

#[test]
fn about_gives_the_first_resource_that_is_not_empty() {
    let text = packet(
        "<rdf:Description rdf:about=''/><rdf:Description xmp:Rating='1'/>\
             <rdf:Description rdf:about='uuid:1'/><rdf:Description rdf:about='uuid:2'/>",
    );
    let xmp = Xmp::from_bytes(text.as_bytes()).expect("a packet");
    assert_eq!(xmp.about(), Some("uuid:1"));
}

#[test]
fn a_name_xmp_forbids_for_a_property_costs_that_property_alone() {
    let xmp = read_body(
        "<rdf:li>no array</rdf:li><rdf:value>v</rdf:value><xml:space>s</xml:space>\
             <plain>no namespace</plain><rdf:type rdf:resource='urn:example:Kind'/>\
             <xmp:Label>kept</xmp:Label>",
    );
    assert_eq!(names(&xmp), ["type", "Label"]);
    assert_eq!(text(&xmp, RDF, "type"), Some("urn:example:Kind"));
}

#[test]
fn a_description_that_breaks_the_rules_costs_its_own_properties() {
    let text = packet(
        "<rdf:Description rdf:about='' xmp:Rating='1'>stray text</rdf:Description>\
             <rdf:Description rdf:ID='d' xmp:Label='a'/>\
             <rdf:Description rdf:nodeID='n' xmp:Label='b'/>\
             <rdf:Description xml:lang='en' xmp:Label='c'/>\
             <ex:typed xmp:Label='d'/>\
             <rdf:Description rdf:about='uuid:ignored' rdf:ID='x'/>\
             <rdf:Description rdf:about=''><dc:format>kept</dc:format></rdf:Description>",
    );
    let xmp = Xmp::from_bytes(text.as_bytes()).expect("a packet");
    assert_eq!(names(&xmp), ["format"]);
    assert_eq!(xmp.about(), None);
}

#[test]
fn an_rdf_type_attribute_is_a_uri() {
    let text = packet("<rdf:Description rdf:type='urn:example:Kind' xmp:Rating='1'/>");
    let xmp = Xmp::from_bytes(text.as_bytes()).expect("a packet");
    assert_eq!(
        xmp.property(RDF, "type"),
        Some(&XmpValue::uri("urn:example:Kind"))
    );
    assert_eq!(xmp.property(XMP, "Rating"), Some(&XmpValue::simple("1")));
}

#[test]
fn attributes_with_no_namespace_or_of_the_xml_namespace_are_ignored() {
    let text = packet("<rdf:Description about='' xml:space='preserve' xmp:Rating='1'/>");
    let xmp = Xmp::from_bytes(text.as_bytes()).expect("a packet");
    assert_eq!(names(&xmp), ["Rating"]);
}

#[test]
fn values_are_read_to_the_limit_and_no_further() {
    let text = packet(
        "<rdf:Description rdf:about='' xmp:Rating='1' xmp:Label='Red'><dc:format>f</dc:format></rdf:Description>",
    );
    let at_limit = Limits::default().with_max_xmp_values(3);
    let xmp = Xmp::read(text.as_bytes(), &at_limit).expect("three values");
    assert_eq!(xmp.len(), 3);
    let past = Limits::default().with_max_xmp_values(2);
    let err = Xmp::read(text.as_bytes(), &past).expect_err("past the limit");
    assert_eq!(err.kind(), ErrorKind::LimitExceeded);
    assert!(
        err.to_string()
            .starts_with("the XMP packet gives more values than the limit")
    );
    // The offset is of the element that gives the value too many, whether
    // as its text or as its attribute.
    let start = |tag: &str| text.find(tag).and_then(|at| u64::try_from(at).ok());
    assert_eq!(err.offset(), start("<dc:format>"));
    let one = Limits::default().with_max_xmp_values(1);
    let err = Xmp::read(text.as_bytes(), &one).expect_err("past the limit");
    assert_eq!(err.offset(), start("<rdf:Description"));
    // An array is a value too, counted after its items, at the element
    // that holds it.
    let text = packet(
        "<rdf:Description><dc:subject><rdf:Bag><rdf:li>a</rdf:li><rdf:li>b</rdf:li></rdf:Bag></dc:subject></rdf:Description>",
    );
    let err = Xmp::read(text.as_bytes(), &past).expect_err("past the limit");
    let start = text
        .find("<dc:subject>")
        .and_then(|at| u64::try_from(at).ok());
    assert_eq!(err.offset(), start);
    // A repeated property counts, though it is left out.
    let repeated = packet("<rdf:Description xmp:Rating='1'/><rdf:Description xmp:Rating='2'/>");
    let one = Limits::default().with_max_xmp_values(1);
    assert!(Xmp::read(repeated.as_bytes(), &one).is_err());
}

/// The structure `{stDim:w: 8.5, stDim:h: 11.0}`, in the example
/// namespace.
fn page_size() -> XmpValue {
    XmpValue::structure([
        XmpProperty::new("urn:example:", "w", "8.5"),
        XmpProperty::new("urn:example:", "h", "11.0"),
    ])
}

#[test]
fn a_structure_in_each_of_its_three_forms_gives_one_value() {
    let xmp = read_body(
        "<ex:a rdf:parseType='Resource'><ex:w>8.5</ex:w><ex:h>11.0</ex:h></ex:a>\
             <ex:b><rdf:Description><ex:w>8.5</ex:w><ex:h>11.0</ex:h></rdf:Description></ex:b>\
             <ex:c ex:w='8.5' ex:h='11.0'/>\
             <ex:d><rdf:Description ex:w='8.5'><ex:h>11.0</ex:h></rdf:Description></ex:d>",
    );
    assert_eq!(names(&xmp), ["a", "b", "c", "d"]);
    for property in &xmp {
        assert_eq!(property.value(), &page_size(), "{}", property.name());
    }
}

#[test]
fn an_empty_structure_is_a_structure() {
    let xmp = read_body("<ex:a rdf:parseType='Resource'/><ex:b><rdf:Description/></ex:b>");
    for property in &xmp {
        assert_eq!(property.value().form(), &XmpForm::Structure(Vec::new()));
    }
    assert_eq!(xmp.len(), 2);
}

#[test]
fn bag_seq_and_alt_give_the_three_kinds_of_array() {
    let xmp = read_body(
        "<dc:subject><rdf:Bag><rdf:li>harbor</rdf:li><rdf:li>sunrise</rdf:li></rdf:Bag></dc:subject>\
             <dc:creator><rdf:Seq><rdf:li>Claude Monet</rdf:li></rdf:Seq></dc:creator>\
             <dc:rights><rdf:Alt><rdf:li>Public domain</rdf:li></rdf:Alt></dc:rights>",
    );
    let kinds = [
        (
            "subject",
            XmpArrayKind::Unordered,
            vec!["harbor", "sunrise"],
        ),
        ("creator", XmpArrayKind::Ordered, vec!["Claude Monet"]),
        ("rights", XmpArrayKind::Alternative, vec!["Public domain"]),
    ];
    for (name, kind, items) in kinds {
        let value = xmp.property(DC, name).expect(name);
        let expected = XmpValue::array(kind, items.into_iter().map(XmpValue::from));
        assert_eq!(value, &expected, "{name}");
    }
}

#[test]
fn an_empty_bag_is_an_empty_array() {
    // As editors write dc:subject with no keyword.
    let xmp = read_body("<dc:subject><rdf:Bag/></dc:subject>");
    let subject = xmp.property(DC, "subject").expect("subject");
    assert_eq!(subject, &XmpValue::array(XmpArrayKind::Unordered, []));
    assert!(subject.items().is_empty());
}

#[test]
fn values_nest_in_any_form() {
    let xmp = read_body(
        "<ex:list><rdf:Seq>\
               <rdf:li rdf:parseType='Resource'><ex:w>8.5</ex:w><ex:h>11.0</ex:h></rdf:li>\
               <rdf:li ex:w='8.5' ex:h='11.0'/>\
               <rdf:li rdf:resource='urn:example:item'/>\
               <rdf:li><rdf:Bag><rdf:li>inner</rdf:li></rdf:Bag></rdf:li>\
             </rdf:Seq></ex:list>\
             <ex:outer rdf:parseType='Resource'><ex:tags><rdf:Bag><rdf:li>t</rdf:li></rdf:Bag></ex:tags>\
               <ex:inner rdf:parseType='Resource'><ex:leaf>deep</ex:leaf></ex:inner></ex:outer>",
    );
    let expected = XmpValue::array(
        XmpArrayKind::Ordered,
        [
            page_size(),
            page_size(),
            XmpValue::uri("urn:example:item"),
            XmpValue::array(XmpArrayKind::Unordered, ["inner".into()]),
        ],
    );
    assert_eq!(xmp.property("urn:example:", "list"), Some(&expected));
    let outer = xmp.property("urn:example:", "outer").expect("outer");
    let tags = outer.field("urn:example:", "tags").expect("tags");
    assert_eq!(tags.items(), [XmpValue::simple("t")]);
    let leaf = outer
        .field("urn:example:", "inner")
        .and_then(|inner| inner.field("urn:example:", "leaf"));
    assert_eq!(leaf.and_then(XmpValue::text), Some("deep"));
}

#[test]
fn a_repeated_field_gives_its_first_value() {
    let xmp = read_body(
        "<ex:a rdf:parseType='Resource'><ex:w>first</ex:w><ex:w>second</ex:w></ex:a>\
             <ex:b><rdf:Description ex:w='attribute'><ex:w>element</ex:w></rdf:Description></ex:b>",
    );
    let a = xmp.property("urn:example:", "a").expect("a");
    assert_eq!(a.fields().len(), 1);
    assert_eq!(
        a.field("urn:example:", "w").and_then(XmpValue::text),
        Some("first")
    );
    let b = xmp.property("urn:example:", "b").expect("b");
    assert_eq!(
        b.field("urn:example:", "w").and_then(XmpValue::text),
        Some("attribute")
    );
}

#[test]
fn each_form_xmp_forbids_costs_its_property_and_no_other() {
    for (form, broken) in [
        (
            "parseType Literal",
            "<ex:p rdf:parseType='Literal'><b>x</b></ex:p>",
        ),
        (
            "parseType Collection",
            "<ex:p rdf:parseType='Collection'><ex:i/></ex:p>",
        ),
        ("rdf:ID", "<ex:p rdf:ID='id'>x</ex:p>"),
        ("rdf:nodeID", "<ex:p rdf:nodeID='n'/>"),
        ("rdf:datatype", "<ex:p rdf:datatype='urn:t'>1</ex:p>"),
        (
            "rdf:li outside an array",
            "<ex:p rdf:parseType='Resource'><rdf:li>x</rdf:li></ex:p>",
        ),
        ("text beside an element", "<ex:p>text<rdf:Bag/></ex:p>"),
        (
            "text in a structure",
            "<ex:p rdf:parseType='Resource'>text<ex:f>x</ex:f></ex:p>",
        ),
        (
            "text in an array",
            "<ex:p><rdf:Bag>text<rdf:li>x</rdf:li></rdf:Bag></ex:p>",
        ),
        ("two elements", "<ex:p><rdf:Bag/><rdf:Bag/></ex:p>"),
        (
            "rdf:about inside",
            "<ex:p><rdf:Description rdf:about=''><ex:f>x</ex:f></rdf:Description></ex:p>",
        ),
        (
            "xml:lang on rdf:Description",
            "<ex:p><rdf:Description xml:lang='en'><ex:f>x</ex:f></rdf:Description></ex:p>",
        ),
        (
            "fields as attributes and elements",
            "<ex:p ex:f='1'><ex:g>2</ex:g></ex:p>",
        ),
        (
            "fields as attributes with parseType",
            "<ex:p rdf:parseType='Resource' ex:f='1'/>",
        ),
        (
            "fields as attributes with text",
            "<ex:p ex:f='1'>text</ex:p>",
        ),
        (
            "a resource with fields",
            "<ex:p rdf:resource='urn:x' ex:f='1'/>",
        ),
        (
            "a resource with parseType",
            "<ex:p rdf:resource='urn:x' rdf:parseType='Resource'/>",
        ),
        (
            "an array item not rdf:li",
            "<ex:p><rdf:Bag><ex:i>x</ex:i></rdf:Bag></ex:p>",
        ),
        (
            "rdf:_1",
            "<ex:p><rdf:Seq><rdf:_1>x</rdf:_1></rdf:Seq></ex:p>",
        ),
        (
            "an attribute on an array",
            "<ex:p><rdf:Bag ex:a='1'><rdf:li>x</rdf:li></rdf:Bag></ex:p>",
        ),
        (
            "xml:lang on an array",
            "<ex:p><rdf:Alt xml:lang='en'><rdf:li>x</rdf:li></rdf:Alt></ex:p>",
        ),
        ("an RDF element in a value", "<ex:p><rdf:Statement/></ex:p>"),
        (
            "a field with no namespace",
            "<ex:p rdf:parseType='Resource'><f>x</f></ex:p>",
        ),
        (
            "a field in the XML namespace",
            "<ex:p rdf:parseType='Resource'><xml:f>x</xml:f></ex:p>",
        ),
        (
            "damage deep inside",
            "<ex:p rdf:parseType='Resource'><ex:q><rdf:Bag><rdf:li rdf:ID='i'/></rdf:Bag></ex:q></ex:p>",
        ),
    ] {
        let xmp = read_body(&format!(
            "<xmp:Label>before</xmp:Label>{broken}<xmp:Rating>3</xmp:Rating>"
        ));
        assert_eq!(names(&xmp), ["Label", "Rating"], "{form}");
    }
}

#[test]
fn white_space_and_comments_between_elements_are_no_text() {
    let xmp = read_body(
        "<dc:subject>\n  <!-- keywords -->\n  <rdf:Bag>\n    <rdf:li>a</rdf:li>\n  </rdf:Bag>\n</dc:subject>",
    );
    let subject = xmp.property(DC, "subject").expect("subject");
    assert_eq!(subject.items(), [XmpValue::simple("a")]);
}

#[test]
fn nested_values_count_toward_the_limit() {
    // The property, its two fields, the second an array, and that
    // array's two items: 5 values.
    let body = "<ex:p rdf:parseType='Resource'><ex:a>1</ex:a>\
            <ex:b><rdf:Bag><rdf:li>x</rdf:li><rdf:li>y</rdf:li></rdf:Bag></ex:b></ex:p>";
    let text = packet(&format!("<rdf:Description>{body}</rdf:Description>"));
    let five = Limits::default().with_max_xmp_values(5);
    let xmp = Xmp::read(text.as_bytes(), &five).expect("five values");
    assert_eq!(xmp.len(), 1);
    let four = Limits::default().with_max_xmp_values(4);
    let err = Xmp::read(text.as_bytes(), &four).expect_err("past the limit");
    assert_eq!(err.kind(), ErrorKind::LimitExceeded);
    // Fields as attributes count too: the structure and its two fields.
    let attributes = packet("<rdf:Description><ex:p ex:a='1' ex:b='2'/></rdf:Description>");
    let two = Limits::default().with_max_xmp_values(2);
    assert!(Xmp::read(attributes.as_bytes(), &two).is_err());
    let three = Limits::default().with_max_xmp_values(3);
    assert!(Xmp::read(attributes.as_bytes(), &three).is_ok());
}

#[test]
fn values_nest_as_deep_as_the_xml_limit_allows() {
    // x:xmpmeta, rdf:RDF and rdf:Description, then 61 property levels.
    let levels = 61;
    let body = format!(
        "{}x{}",
        "<ex:p rdf:parseType='Resource'>".repeat(levels - 1) + "<ex:p>",
        "</ex:p>".repeat(levels)
    );
    let text = packet(&format!("<rdf:Description>{body}</rdf:Description>"));
    let xmp = Xmp::from_bytes(text.as_bytes()).expect("64 levels");
    let mut value = xmp.property("urn:example:", "p");
    for _ in 1..levels {
        value = value.and_then(|value| value.field("urn:example:", "p"));
    }
    assert_eq!(value.and_then(XmpValue::text), Some("x"));
    let deeper = text.replacen("<ex:p>", "<ex:p rdf:parseType='Resource'><ex:p>", 1);
    let err = Xmp::from_bytes(deeper.as_bytes()).expect_err("65 levels");
    assert_eq!(err.kind(), ErrorKind::LimitExceeded);
}

#[test]
fn xml_lang_gives_a_language_to_a_value_of_any_form() {
    let xmp = read_body(
        "<dc:source xml:lang='en-US'>A book</dc:source>\
             <xmp:BaseURL rdf:resource='https://example.com/' xml:lang='en'/>\
             <ex:s xml:lang='fr' rdf:parseType='Resource'><ex:f>x</ex:f></ex:s>\
             <ex:t xml:lang='de' ex:f='x'/>\
             <dc:subject xml:lang='en'><rdf:Bag><rdf:li>XMP</rdf:li>\
               <rdf:li xml:lang='fr'>Norme</rdf:li></rdf:Bag></dc:subject>\
             <ex:u rdf:parseType='Resource'><ex:f xml:lang='it'>y</ex:f></ex:u>",
    );
    let language = |name: &str| {
        let namespace = if name == "source" || name == "subject" {
            DC
        } else if name == "BaseURL" {
            XMP
        } else {
            "urn:example:"
        };
        xmp.property(namespace, name).and_then(XmpValue::language)
    };
    assert_eq!(language("source"), Some("en-US"));
    assert_eq!(language("BaseURL"), Some("en"));
    assert_eq!(language("s"), Some("fr"));
    assert_eq!(language("t"), Some("de"));
    assert_eq!(language("subject"), Some("en"));
    assert_eq!(
        xmp.property(DC, "source").and_then(XmpValue::text),
        Some("A book")
    );
    assert_eq!(
        xmp.property(XMP, "BaseURL").map(XmpValue::form),
        Some(&XmpForm::Uri("https://example.com/".to_owned()))
    );
    let subject = xmp.property(DC, "subject").expect("subject");
    // A language on the array is the default of its items, not copied
    // to them.
    let items: Vec<Option<&str>> = subject.items().iter().map(XmpValue::language).collect();
    assert_eq!(items, [None, Some("fr")]);
    let field = xmp
        .property("urn:example:", "u")
        .and_then(|u| u.field("urn:example:", "f"));
    assert_eq!(field.and_then(XmpValue::language), Some("it"));
}

#[test]
fn an_alt_of_languages_keeps_its_order_with_x_default_first_or_not() {
    for (order, body) in [
        (
            ["x-default", "en", "fr"],
            "<rdf:li xml:lang='x-default'>Hi</rdf:li><rdf:li xml:lang='en'>Hi</rdf:li><rdf:li xml:lang='fr'>Salut</rdf:li>",
        ),
        (
            ["en", "fr", "x-default"],
            "<rdf:li xml:lang='en'>Hi</rdf:li><rdf:li xml:lang='fr'>Salut</rdf:li><rdf:li xml:lang='x-default'>Hi</rdf:li>",
        ),
    ] {
        let xmp = read_body(&format!("<dc:title><rdf:Alt>{body}</rdf:Alt></dc:title>"));
        let title = xmp.property(DC, "title").expect("title");
        let languages: Vec<&str> = title
            .items()
            .iter()
            .filter_map(XmpValue::language)
            .collect();
        assert_eq!(languages, order);
        let default = title
            .items()
            .iter()
            .find(|item| item.language() == Some("x-default"));
        assert_eq!(default.and_then(XmpValue::text), Some("Hi"));
    }
}

#[test]
fn rdf_value_gives_a_value_with_general_qualifiers_in_each_form() {
    let expected = XmpValue::simple("Adobe XMP Specification").with_qualifier(
        "urn:example:",
        "qualifier",
        "artificial example",
    );
    let xmp = read_body(
        "<ex:a><rdf:Description><rdf:value>Adobe XMP Specification</rdf:value>\
               <ex:qualifier>artificial example</ex:qualifier></rdf:Description></ex:a>\
             <ex:b rdf:parseType='Resource'><ex:qualifier>artificial example</ex:qualifier>\
               <rdf:value>Adobe XMP Specification</rdf:value></ex:b>\
             <ex:c><rdf:Description rdf:value='Adobe XMP Specification' ex:qualifier='artificial example'/></ex:c>\
             <ex:d rdf:value='Adobe XMP Specification' ex:qualifier='artificial example'/>",
    );
    assert_eq!(names(&xmp), ["a", "b", "c", "d"]);
    for property in &xmp {
        assert_eq!(property.value(), &expected, "{}", property.name());
    }
}

#[test]
fn a_qualified_value_keeps_its_own_form_and_its_language_first() {
    let xmp = read_body(
        "<xmp:BaseURL xml:lang='en'><rdf:Description><rdf:value rdf:resource='https://example.com/'/>\
               <ex:q rdf:parseType='Resource'><ex:f>structured</ex:f></ex:q></rdf:Description></xmp:BaseURL>\
             <ex:list rdf:parseType='Resource'><rdf:value><rdf:Seq><rdf:li>a</rdf:li></rdf:Seq></rdf:value>\
               <ex:q>about the list</ex:q></ex:list>",
    );
    let url = xmp.property(XMP, "BaseURL").expect("BaseURL");
    assert_eq!(url.form(), &XmpForm::Uri("https://example.com/".to_owned()));
    let names: Vec<&str> = url.qualifiers().iter().map(XmpProperty::name).collect();
    assert_eq!(names, ["lang", "q"]);
    let q = url.qualifier("urn:example:", "q").expect("q");
    assert_eq!(
        q.field("urn:example:", "f").and_then(XmpValue::text),
        Some("structured")
    );
    let list = xmp.property("urn:example:", "list").expect("list");
    assert_eq!(list.items(), [XmpValue::simple("a")]);
    assert_eq!(
        list.qualifier("urn:example:", "q").and_then(XmpValue::text),
        Some("about the list")
    );
}

#[test]
fn a_qualifier_on_an_item_stays_with_the_item() {
    let xmp = read_body(
        "<dc:creator><rdf:Seq>\
               <rdf:li><rdf:Description><rdf:value>William Gilbert</rdf:value><ex:role>lyricist</ex:role></rdf:Description></rdf:li>\
               <rdf:li rdf:parseType='Resource'><rdf:value>Arthur Sullivan</rdf:value><ex:role>composer</ex:role></rdf:li>\
             </rdf:Seq></dc:creator>",
    );
    let creators = xmp.property(DC, "creator").expect("creator");
    let roles: Vec<(Option<&str>, Option<&str>)> = creators
        .items()
        .iter()
        .map(|item| {
            (
                item.text(),
                item.qualifier("urn:example:", "role")
                    .and_then(XmpValue::text),
            )
        })
        .collect();
    assert_eq!(
        roles,
        [
            (Some("William Gilbert"), Some("lyricist")),
            (Some("Arthur Sullivan"), Some("composer"))
        ]
    );
    assert!(creators.qualifiers().is_empty());
}

#[test]
fn a_typed_node_keeps_its_type_as_a_qualifier() {
    let xmp = read_body(
        "<ex:Prop1><ex:myType><ex:Field>value</ex:Field></ex:myType></ex:Prop1>\
             <ex:Prop2><ex:myType ex:Field='value'><rdf:value>v</rdf:value></ex:myType></ex:Prop2>\
             <ex:Prop3><ex:myType><rdf:type rdf:resource='urn:example:other'/></ex:myType></ex:Prop3>\
             <ex:Prop4><rdf:Description><ex:Field>value</ex:Field><rdf:type rdf:resource='urn:example:myType'/></rdf:Description></ex:Prop4>",
    );
    let kind = XmpValue::uri("urn:example:myType");
    let prop1 = xmp.property("urn:example:", "Prop1").expect("Prop1");
    assert_eq!(
        prop1
            .field("urn:example:", "Field")
            .and_then(XmpValue::text),
        Some("value")
    );
    assert_eq!(prop1.qualifier(RDF, "type"), Some(&kind));
    let prop2 = xmp.property("urn:example:", "Prop2").expect("Prop2");
    assert_eq!(prop2.text(), Some("v"));
    let names: Vec<&str> = prop2.qualifiers().iter().map(XmpProperty::name).collect();
    assert_eq!(names, ["type", "Field"]);
    // A typed node's type is a qualifier, and an rdf:type field a field.
    let prop3 = xmp.property("urn:example:", "Prop3").expect("Prop3");
    assert_eq!(prop3.qualifier(RDF, "type"), Some(&kind));
    assert_eq!(
        prop3.field(RDF, "type"),
        Some(&XmpValue::uri("urn:example:other"))
    );
    let prop4 = xmp.property("urn:example:", "Prop4").expect("Prop4");
    assert!(prop4.qualifiers().is_empty());
    assert_eq!(prop4.field(RDF, "type"), Some(&kind));
}

#[test]
fn an_rdf_type_attribute_gives_the_type_a_typed_node_gives() {
    let xmp = read_body(
        "<ex:a><ex:T ex:f='1'><rdf:value>v</rdf:value></ex:T></ex:a>\
             <ex:b><rdf:Description rdf:type='urn:example:T' ex:f='1'><rdf:value>v</rdf:value></rdf:Description></ex:b>\
             <ex:c rdf:value='v' rdf:type='urn:example:T'/>\
             <ex:d rdf:type='urn:example:T' ex:f='1'/>",
    );
    let kind = XmpValue::uri("urn:example:T");
    for name in ["a", "b", "c"] {
        let value = xmp.property("urn:example:", name).expect(name);
        assert_eq!(value.qualifier(RDF, "type"), Some(&kind), "{name}");
    }
    let d = xmp.property("urn:example:", "d").expect("d");
    assert_eq!(d.field(RDF, "type"), Some(&kind));
}

#[test]
fn a_repeated_qualifier_gives_its_first_value() {
    let xmp = read_body(
        "<ex:p><ex:myType><rdf:value>v</rdf:value><rdf:type rdf:resource='urn:example:other'/>\
               <ex:q>first</ex:q><ex:q>second</ex:q></ex:myType></ex:p>",
    );
    let p = xmp.property("urn:example:", "p").expect("p");
    assert_eq!(
        p.qualifier(RDF, "type"),
        Some(&XmpValue::uri("urn:example:myType"))
    );
    assert_eq!(
        p.qualifier("urn:example:", "q").and_then(XmpValue::text),
        Some("first")
    );
    assert_eq!(p.qualifiers().len(), 2);
}

#[test]
fn each_qualifier_form_xmp_forbids_costs_its_property_and_no_other() {
    for (form, broken) in [
        (
            "xml:lang on rdf:value",
            "<ex:p><rdf:Description><rdf:value xml:lang='en'>x</rdf:value><ex:q>y</ex:q></rdf:Description></ex:p>",
        ),
        (
            "nested general qualifiers",
            "<ex:p><rdf:Description><ex:q1>one</ex:q1><rdf:value><rdf:Description><ex:q2>two</ex:q2><rdf:value>v</rdf:value></rdf:Description></rdf:value></rdf:Description></ex:p>",
        ),
        (
            "two rdf:value elements",
            "<ex:p rdf:parseType='Resource'><rdf:value>a</rdf:value><rdf:value>b</rdf:value></ex:p>",
        ),
        (
            "rdf:value as attribute and element",
            "<ex:p><rdf:Description rdf:value='a'><rdf:value>b</rdf:value></rdf:Description></ex:p>",
        ),
        (
            "rdf:value with parseType",
            "<ex:p rdf:parseType='Resource' rdf:value='a'/>",
        ),
        (
            "rdf:value with a resource",
            "<ex:p rdf:resource='urn:x' rdf:value='a'/>",
        ),
        ("rdf:value with content", "<ex:p rdf:value='a'>text</ex:p>"),
        (
            "xml:lang on a typed node",
            "<ex:p><ex:myType xml:lang='en'><ex:f>x</ex:f></ex:myType></ex:p>",
        ),
        (
            "a typed node with no namespace",
            "<ex:p xmlns=''><myType><ex:f>x</ex:f></myType></ex:p>",
        ),
        (
            "a typed node of the XML namespace",
            "<ex:p><xml:myType ex:f='1'/></ex:p>",
        ),
        (
            "rdf:about on a typed node",
            "<ex:p><ex:myType rdf:about=''><ex:f>x</ex:f></ex:myType></ex:p>",
        ),
        (
            "a qualifier named rdf:li",
            "<ex:p rdf:parseType='Resource'><rdf:value>v</rdf:value><rdf:li>x</rdf:li></ex:p>",
        ),
    ] {
        let xmp = read_body(&format!(
            "<xmp:Label>before</xmp:Label>{broken}<xmp:Rating>3</xmp:Rating>"
        ));
        assert_eq!(names(&xmp), ["Label", "Rating"], "{form}");
    }
}

#[test]
fn qualifiers_count_toward_the_limit() {
    // The structure, its language, its type and its field: 4 values.
    let text = packet(
        "<rdf:Description><ex:p xml:lang='en'><ex:T><ex:f>x</ex:f></ex:T></ex:p></rdf:Description>",
    );
    let four = Limits::default().with_max_xmp_values(4);
    assert!(Xmp::read(text.as_bytes(), &four).is_ok());
    let three = Limits::default().with_max_xmp_values(3);
    let err = Xmp::read(text.as_bytes(), &three).expect_err("past the limit");
    assert_eq!(err.kind(), ErrorKind::LimitExceeded);
    // An rdf:value and its qualifier are two values, not three.
    let qualified = packet(
        "<rdf:Description><ex:p rdf:parseType='Resource'><rdf:value>v</rdf:value><ex:q>w</ex:q></ex:p></rdf:Description>",
    );
    let two = Limits::default().with_max_xmp_values(2);
    assert!(Xmp::read(qualified.as_bytes(), &two).is_ok());
    let one = Limits::default().with_max_xmp_values(1);
    assert!(Xmp::read(qualified.as_bytes(), &one).is_err());
}

#[test]
fn damaged_xml_costs_the_packet() {
    let err = Xmp::from_bytes(packet("<rdf:Description><xmp:Label>x</rdf:Description>").as_bytes())
        .expect_err("damage");
    assert_eq!(err.kind(), ErrorKind::Malformed);
}
