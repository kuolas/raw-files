// SPDX-License-Identifier: GPL-3.0-or-later

//! IPTC Core's values read from a packet's properties.
//!
//! The IPTC Photo Metadata Standard 2025.1 gives each Core property an
//! XMP form (§7): a text, a list (an unordered or ordered array of
//! texts), or a language alternative (an alternative array whose items
//! carry `xml:lang`). Each value is read from its property alone, so a
//! property in another form than the standard's costs only that value.

use crate::datetime::DateTime;
use crate::iptc_core::{CreatorContactInfo, IptcCore, LanguageAlternative};
use crate::namespaces::{DC, IPTC_CORE, PHOTOSHOP, XMP_RIGHTS};
use crate::text::clean;
use crate::xmp::{XmpArrayKind, XmpForm, XmpProperty, XmpValue, find};

/// The IPTC Core values `properties` hold.
pub(super) fn read(properties: &[XmpProperty]) -> IptcCore {
    let get = |namespace: &str, name: &str| find(properties, namespace, name);
    let text = |namespace: &str, name: &str| get(namespace, name).and_then(text);
    let list = |namespace: &str, name: &str| get(namespace, name).map(list).unwrap_or_default();
    let alternative = |namespace: &str, name: &str| get(namespace, name).and_then(alternative);
    IptcCore {
        title: alternative(DC, "title"),
        description: alternative(DC, "description"),
        keywords: list(DC, "subject"),
        creators: list(DC, "creator"),
        copyright_notice: alternative(DC, "rights"),
        creator_contact_info: get(IPTC_CORE, "CreatorContactInfo").and_then(contact_info),
        creator_job_title: text(PHOTOSHOP, "AuthorsPosition"),
        credit_line: text(PHOTOSHOP, "Credit"),
        date_created: get(PHOTOSHOP, "DateCreated")
            .and_then(XmpValue::simple_text)
            .and_then(DateTime::from_xmp),
        description_writer: text(PHOTOSHOP, "CaptionWriter"),
        headline: text(PHOTOSHOP, "Headline"),
        instructions: text(PHOTOSHOP, "Instructions"),
        intellectual_genre: text(IPTC_CORE, "IntellectualGenre"),
        job_id: text(PHOTOSHOP, "TransmissionReference"),
        rights_usage_terms: alternative(XMP_RIGHTS, "UsageTerms"),
        scene_codes: list(IPTC_CORE, "Scene"),
        source: text(PHOTOSHOP, "Source"),
        subject_codes: list(IPTC_CORE, "SubjectCode"),
        sublocation: text(IPTC_CORE, "Location"),
        city: text(PHOTOSHOP, "City"),
        province_or_state: text(PHOTOSHOP, "State"),
        country: text(PHOTOSHOP, "Country"),
        country_code: text(IPTC_CORE, "CountryCode"),
        alt_text: alternative(IPTC_CORE, "AltTextAccessibility"),
        extended_description: alternative(IPTC_CORE, "ExtDescrAccessibility"),
    }
}

/// The cleaned text of a simple value; `None` for any other form, or
/// when nothing is left once it is cleaned.
fn text(value: &XmpValue) -> Option<String> {
    value.simple_text().and_then(clean).map(str::to_owned)
}

/// The texts of an unordered or ordered array, in order, each cleaned,
/// an item that is not simple text or is empty left out; a simple value
/// as a list of one. Nothing for an alternative array, a structure or a
/// URI.
fn list(value: &XmpValue) -> Vec<String> {
    match value.form() {
        XmpForm::Simple(_) => text(value).into_iter().collect(),
        XmpForm::Array {
            kind: XmpArrayKind::Unordered | XmpArrayKind::Ordered,
            items,
        } => items.iter().filter_map(text).collect(),
        XmpForm::Array {
            kind: XmpArrayKind::Alternative,
            ..
        }
        | XmpForm::Uri(_)
        | XmpForm::Structure(_) => Vec::new(),
    }
}

/// The creator's contact info a structure gives, each part from its field
/// in the IPTC Core namespace; `None` when no part is left, as for any
/// other form, which has no field.
fn contact_info(value: &XmpValue) -> Option<CreatorContactInfo> {
    let part = |name: &str| value.field(IPTC_CORE, name).and_then(text);
    let info = CreatorContactInfo {
        address: part("CiAdrExtadr"),
        city: part("CiAdrCity"),
        province_or_state: part("CiAdrRegion"),
        postal_code: part("CiAdrPcode"),
        country: part("CiAdrCtry"),
        phone: part("CiTelWork"),
        email: part("CiEmailWork"),
        web_url: part("CiUrlWork"),
    };
    (info != CreatorContactInfo::default()).then_some(info)
}

/// The language `value` sets, cleaned; `None` when it sets none or an
/// empty one.
fn language(value: &XmpValue) -> Option<&str> {
    value.language().and_then(clean)
}

/// The language alternative an alternative array gives: each item of
/// simple text with a language, cleaned, in order, the first of a
/// language standing. An item with no language of its own takes the
/// array's, as XML's `xml:lang` is inherited. A simple value is one item,
/// of its own language where it has one, else `x-default`. An empty
/// language counts as none. `None` for any other form, or when no item is
/// left.
fn alternative(value: &XmpValue) -> Option<LanguageAlternative> {
    match value.form() {
        XmpForm::Simple(_) => {
            let own = language(value).unwrap_or("x-default");
            LanguageAlternative::from_items([(own.to_owned(), text(value)?)])
        }
        XmpForm::Array {
            kind: XmpArrayKind::Alternative,
            items,
        } => {
            let inherited = language(value);
            LanguageAlternative::from_items(items.iter().filter_map(|item| {
                let own = language(item).or(inherited)?;
                Some((own.to_owned(), text(item)?))
            }))
        }
        XmpForm::Array { .. } | XmpForm::Uri(_) | XmpForm::Structure(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::datetime::DateTime;
    use crate::iptc_core::{CreatorContactInfo, IptcCore, LanguageAlternative};
    use crate::namespaces::{DC, IPTC_CORE};
    use crate::xmp::{Xmp, XmpArrayKind, XmpValue};

    /// The IPTC Core values of a packet whose one `rdf:Description` holds
    /// `body`.
    fn read(body: &str) -> IptcCore {
        packet(body).iptc_core().clone()
    }

    fn packet(body: &str) -> Xmp {
        let text = format!(
            "<x:xmpmeta xmlns:x='adobe:ns:meta/'>\
             <rdf:RDF xmlns:rdf='http://www.w3.org/1999/02/22-rdf-syntax-ns#'>\
             <rdf:Description rdf:about='' \
              xmlns:dc='http://purl.org/dc/elements/1.1/' \
              xmlns:photoshop='http://ns.adobe.com/photoshop/1.0/' \
              xmlns:xmpRights='http://ns.adobe.com/xap/1.0/rights/' \
              xmlns:Iptc4xmpCore='http://iptc.org/std/Iptc4xmpCore/1.0/xmlns/'>\
             {body}</rdf:Description></rdf:RDF></x:xmpmeta>"
        );
        Xmp::from_bytes(text.as_bytes()).expect("a packet")
    }

    /// `name` as an alternative array of one `x-default` item.
    fn alt(name: &str, text: &str) -> String {
        format!("<{name}><rdf:Alt><rdf:li xml:lang='x-default'>{text}</rdf:li></rdf:Alt></{name}>")
    }

    /// `name` as an array of `kind` holding `items`.
    fn array(name: &str, kind: &str, items: &[&str]) -> String {
        let items: String = items
            .iter()
            .map(|item| format!("<rdf:li>{item}</rdf:li>"))
            .collect();
        format!("<{name}><rdf:{kind}>{items}</rdf:{kind}></{name}>")
    }

    fn one(text: &str) -> Option<LanguageAlternative> {
        Some(LanguageAlternative::new(text))
    }

    #[test]
    fn each_language_alternative_is_read_alone() {
        type Getter = fn(&IptcCore) -> Option<&LanguageAlternative>;
        let cases: [(&str, Getter); 6] = [
            ("dc:title", IptcCore::title),
            ("dc:description", IptcCore::description),
            ("dc:rights", IptcCore::copyright_notice),
            ("xmpRights:UsageTerms", IptcCore::rights_usage_terms),
            ("Iptc4xmpCore:AltTextAccessibility", IptcCore::alt_text),
            (
                "Iptc4xmpCore:ExtDescrAccessibility",
                IptcCore::extended_description,
            ),
        ];
        for (name, getter) in cases {
            let iptc = read(&alt(name, "text"));
            assert_eq!(getter(&iptc).cloned(), one("text"), "{name}");
            // Every other value stays empty.
            let only =
                match name {
                    "dc:title" => IptcCore::default().with_title(LanguageAlternative::new("text")),
                    "dc:description" => {
                        IptcCore::default().with_description(LanguageAlternative::new("text"))
                    }
                    "dc:rights" => {
                        IptcCore::default().with_copyright_notice(LanguageAlternative::new("text"))
                    }
                    "xmpRights:UsageTerms" => IptcCore::default()
                        .with_rights_usage_terms(LanguageAlternative::new("text")),
                    "Iptc4xmpCore:AltTextAccessibility" => {
                        IptcCore::default().with_alt_text(LanguageAlternative::new("text"))
                    }
                    _ => IptcCore::default()
                        .with_extended_description(LanguageAlternative::new("text")),
                };
            assert_eq!(iptc, only, "{name}");
        }
    }

    #[test]
    fn each_list_is_read_alone() {
        type Getter = fn(&IptcCore) -> &[String];
        let cases: [(&str, &str, Getter); 4] = [
            ("dc:subject", "Bag", IptcCore::keywords),
            ("dc:creator", "Seq", IptcCore::creators),
            ("Iptc4xmpCore:Scene", "Bag", IptcCore::scene_codes),
            ("Iptc4xmpCore:SubjectCode", "Bag", IptcCore::subject_codes),
        ];
        for (name, kind, getter) in cases {
            let iptc = read(&array(name, kind, &["a", "b"]));
            assert_eq!(getter(&iptc), ["a", "b"], "{name}");
            let others = [
                IptcCore::keywords as Getter,
                IptcCore::creators,
                IptcCore::scene_codes,
                IptcCore::subject_codes,
            ];
            let filled = others
                .iter()
                .filter(|other| !other(&iptc).is_empty())
                .count();
            assert_eq!(filled, 1, "{name}");
            assert_eq!(iptc.title(), None, "{name}");
        }
    }

    #[test]
    fn each_text_is_read_alone_as_an_attribute_and_as_an_element() {
        type Getter = fn(&IptcCore) -> Option<&str>;
        let cases: [(&str, Getter); 13] = [
            ("photoshop:AuthorsPosition", IptcCore::creator_job_title),
            ("photoshop:Credit", IptcCore::credit_line),
            ("photoshop:CaptionWriter", IptcCore::description_writer),
            ("photoshop:Headline", IptcCore::headline),
            ("photoshop:Instructions", IptcCore::instructions),
            (
                "Iptc4xmpCore:IntellectualGenre",
                IptcCore::intellectual_genre,
            ),
            ("photoshop:TransmissionReference", IptcCore::job_id),
            ("photoshop:Source", IptcCore::source),
            ("Iptc4xmpCore:Location", IptcCore::sublocation),
            ("photoshop:City", IptcCore::city),
            ("photoshop:State", IptcCore::province_or_state),
            ("photoshop:Country", IptcCore::country),
            ("Iptc4xmpCore:CountryCode", IptcCore::country_code),
        ];
        for (name, getter) in cases {
            let element = read(&format!("<{name}>value</{name}>"));
            assert_eq!(getter(&element), Some("value"), "{name}");
            let filled = cases
                .iter()
                .filter(|(_, other)| other(&element).is_some())
                .count();
            assert_eq!(filled, 1, "{name}");
            assert!(element.keywords().is_empty() && element.title().is_none());
            // As an attribute of the description, the same value.
            let text = format!(
                "<x:xmpmeta xmlns:x='adobe:ns:meta/'>\
                 <rdf:RDF xmlns:rdf='http://www.w3.org/1999/02/22-rdf-syntax-ns#'>\
                 <rdf:Description rdf:about='' \
                  xmlns:photoshop='http://ns.adobe.com/photoshop/1.0/' \
                  xmlns:Iptc4xmpCore='http://iptc.org/std/Iptc4xmpCore/1.0/xmlns/' \
                  {name}='value'/></rdf:RDF></x:xmpmeta>"
            );
            let attribute = Xmp::from_bytes(text.as_bytes()).expect("a packet");
            assert_eq!(attribute.iptc_core(), &element, "{name}");
        }
    }

    #[test]
    fn a_title_in_two_languages_and_as_one_simple_text() {
        let iptc = read(
            "<dc:title><rdf:Alt>\
             <rdf:li xml:lang='x-default'>Impression</rdf:li>\
             <rdf:li xml:lang='fr'>Impression, soleil levant</rdf:li>\
             </rdf:Alt></dc:title>",
        );
        let title = iptc.title().expect("a title");
        assert_eq!(title.default_text(), "Impression");
        assert_eq!(title.text("FR"), Some("Impression, soleil levant"));
        assert_eq!(title.iter().len(), 2);

        let simple = read("<dc:title>Impression</dc:title>");
        assert_eq!(simple.title().cloned(), one("Impression"));
        let with_language = read("<dc:title xml:lang='fr'>Impression</dc:title>");
        let title = with_language.title().expect("a title");
        assert_eq!(title.iter().collect::<Vec<_>>(), [("fr", "Impression")]);
        assert_eq!(title.default_text(), "Impression");
    }

    #[test]
    fn creators_as_an_ordered_array_of_three_and_as_one_simple_text() {
        let iptc = read(&array(
            "dc:creator",
            "Seq",
            &["Claude Monet", "Berthe Morisot", "Edgar Degas"],
        ));
        assert_eq!(
            iptc.creators(),
            ["Claude Monet", "Berthe Morisot", "Edgar Degas"]
        );
        let simple = read("<dc:creator>Claude Monet</dc:creator>");
        assert_eq!(simple.creators(), ["Claude Monet"]);
        // An unordered array is read too, in the packet's order.
        let bag = read(&array("dc:creator", "Bag", &["b", "a"]));
        assert_eq!(bag.creators(), ["b", "a"]);
    }

    #[test]
    fn an_empty_item_text_or_language_is_left_out() {
        let iptc = read(&format!(
            "{}{}<dc:title><rdf:Alt>\
             <rdf:li xml:lang='x-default'>   </rdf:li>\
             <rdf:li xml:lang='fr'>Aube</rdf:li>\
             <rdf:li xml:lang=''>no language</rdf:li>\
             <rdf:li>none at all</rdf:li>\
             </rdf:Alt></dc:title>\
             <photoshop:City>  </photoshop:City>",
            array("dc:subject", "Bag", &["harbor", " ", "", "sunrise"]),
            alt("dc:description", " "),
        ));
        assert_eq!(iptc.keywords(), ["harbor", "sunrise"]);
        assert_eq!(iptc.description(), None);
        let title = iptc.title().expect("one item left");
        assert_eq!(title.iter().collect::<Vec<_>>(), [("fr", "Aube")]);
        assert_eq!(iptc.city(), None);
    }

    #[test]
    fn an_item_with_no_language_takes_the_arrays() {
        let iptc = read(
            "<dc:title xml:lang='x-default'><rdf:Alt>\
             <rdf:li>Impression</rdf:li>\
             <rdf:li xml:lang='fr'>Impression, soleil levant</rdf:li>\
             </rdf:Alt></dc:title>",
        );
        let title = iptc.title().expect("a title");
        assert_eq!(
            title.iter().collect::<Vec<_>>(),
            [
                ("x-default", "Impression"),
                ("fr", "Impression, soleil levant")
            ]
        );
        // An empty language counts as none, on an item and on a text.
        let empty = read(
            "<dc:description xml:lang='en'><rdf:Alt><rdf:li xml:lang=''>Harbor</rdf:li>\
             </rdf:Alt></dc:description><dc:title xml:lang=''>Impression</dc:title>",
        );
        let description = empty.description().expect("a description");
        assert_eq!(description.iter().collect::<Vec<_>>(), [("en", "Harbor")]);
        assert_eq!(empty.title().cloned(), one("Impression"));
    }

    #[test]
    fn texts_are_cleaned_and_kept_whole() {
        let iptc = read(&format!(
            "<photoshop:Headline>  Harbor at dawn  </photoshop:Headline>{}",
            alt("dc:description", "Line one\nline two")
        ));
        assert_eq!(iptc.headline(), Some("Harbor at dawn"));
        assert_eq!(
            iptc.description().map(LanguageAlternative::default_text),
            Some("Line one\nline two")
        );
    }

    #[test]
    fn a_value_in_another_form_costs_only_itself() {
        let iptc = read(&format!(
            "{}{}{}<photoshop:City><rdf:Bag><rdf:li>Le Havre</rdf:li></rdf:Bag></photoshop:City>\
             <dc:rights rdf:resource='https://example.com/rights'/>\
             <photoshop:Country>France</photoshop:Country>",
            array("dc:subject", "Alt", &["harbor"]),
            array("dc:title", "Bag", &["Impression"]),
            array("dc:creator", "Seq", &["Claude Monet"]),
        ));
        assert!(iptc.keywords().is_empty());
        assert_eq!(iptc.title(), None);
        assert_eq!(iptc.city(), None);
        assert_eq!(iptc.copyright_notice(), None);
        assert_eq!(iptc.creators(), ["Claude Monet"]);
        assert_eq!(iptc.country(), Some("France"));
        // An item that is a structure is left out of a list.
        let structure = Xmp::default().with_property(
            DC,
            "subject",
            XmpValue::array(
                XmpArrayKind::Unordered,
                [XmpValue::structure([]), "harbor".into()],
            ),
        );
        assert_eq!(structure.iptc_core().keywords(), ["harbor"]);
    }

    #[test]
    fn with_property_reads_the_values_again() {
        let keywords = XmpValue::array(XmpArrayKind::Unordered, ["harbor".into()]);
        let xmp = Xmp::default().with_property(DC, "subject", keywords);
        assert_eq!(xmp.iptc_core().keywords(), ["harbor"]);
        let xmp = xmp.with_property(DC, "subject", "sunrise");
        assert_eq!(xmp.iptc_core().keywords(), ["sunrise"]);
        let xmp = xmp.with_property(IPTC_CORE, "CountryCode", "FR");
        assert_eq!(xmp.iptc_core().country_code(), Some("FR"));
        assert_eq!(xmp.iptc_core().keywords(), ["sunrise"]);
    }

    #[test]
    fn a_packet_without_iptc_core_values_holds_no_record() {
        let xmp = packet("<dc:format>image/jpeg</dc:format>");
        assert!(xmp.iptc_core.is_none());
        assert_eq!(xmp.iptc_core(), &IptcCore::default());
        assert!(packet(&alt("dc:title", "t")).iptc_core.is_some());
        // The record follows the properties, so two packets alike are
        // equal whichever way they were built.
        assert_eq!(
            packet("<dc:creator>Claude Monet</dc:creator>"),
            Xmp::default().with_property(DC, "creator", "Claude Monet")
        );
    }

    /// The eight parts of a contact info, as fields written as elements.
    const PARTS: &str = "<Iptc4xmpCore:CiAdrExtadr>84 rue Claude Monet</Iptc4xmpCore:CiAdrExtadr>\
        <Iptc4xmpCore:CiAdrCity>Giverny</Iptc4xmpCore:CiAdrCity>\
        <Iptc4xmpCore:CiAdrRegion>Normandy</Iptc4xmpCore:CiAdrRegion>\
        <Iptc4xmpCore:CiAdrPcode>27620</Iptc4xmpCore:CiAdrPcode>\
        <Iptc4xmpCore:CiAdrCtry>France</Iptc4xmpCore:CiAdrCtry>\
        <Iptc4xmpCore:CiTelWork>+33 2 00 00 00 00</Iptc4xmpCore:CiTelWork>\
        <Iptc4xmpCore:CiEmailWork>claude@example.com</Iptc4xmpCore:CiEmailWork>\
        <Iptc4xmpCore:CiUrlWork>https://example.com/</Iptc4xmpCore:CiUrlWork>";

    fn every_part() -> CreatorContactInfo {
        CreatorContactInfo::default()
            .with_address("84 rue Claude Monet")
            .with_city("Giverny")
            .with_province_or_state("Normandy")
            .with_postal_code("27620")
            .with_country("France")
            .with_phone("+33 2 00 00 00 00")
            .with_email("claude@example.com")
            .with_web_url("https://example.com/")
    }

    #[test]
    fn the_contact_info_is_read_in_each_of_the_three_forms_of_a_structure() {
        let description = read(&format!(
            "<Iptc4xmpCore:CreatorContactInfo><rdf:Description>{PARTS}</rdf:Description>\
             </Iptc4xmpCore:CreatorContactInfo>"
        ));
        let resource = read(&format!(
            "<Iptc4xmpCore:CreatorContactInfo rdf:parseType='Resource'>{PARTS}\
             </Iptc4xmpCore:CreatorContactInfo>"
        ));
        let attributes = read(
            "<Iptc4xmpCore:CreatorContactInfo Iptc4xmpCore:CiAdrExtadr='84 rue Claude Monet' \
             Iptc4xmpCore:CiAdrCity='Giverny' Iptc4xmpCore:CiAdrRegion='Normandy' \
             Iptc4xmpCore:CiAdrPcode='27620' Iptc4xmpCore:CiAdrCtry='France' \
             Iptc4xmpCore:CiTelWork='+33 2 00 00 00 00' \
             Iptc4xmpCore:CiEmailWork='claude@example.com' \
             Iptc4xmpCore:CiUrlWork='https://example.com/'/>",
        );
        for iptc in [&description, &resource, &attributes] {
            assert_eq!(iptc.creator_contact_info(), Some(&every_part()));
            assert_eq!(
                iptc,
                &IptcCore::default().with_creator_contact_info(every_part())
            );
        }
    }

    #[test]
    fn a_contact_info_keeps_each_part_as_one_text() {
        let iptc = read(
            "<Iptc4xmpCore:CreatorContactInfo rdf:parseType='Resource'>\
             <Iptc4xmpCore:CiEmailWork> a@example.com, b@example.com </Iptc4xmpCore:CiEmailWork>\
             <Iptc4xmpCore:CiAdrExtadr>1 Main Street\nFloor 2</Iptc4xmpCore:CiAdrExtadr>\
             </Iptc4xmpCore:CreatorContactInfo>",
        );
        let contact = iptc.creator_contact_info().expect("contact info");
        assert_eq!(contact.email(), Some("a@example.com, b@example.com"));
        assert_eq!(contact.address(), Some("1 Main Street\nFloor 2"));
        assert_eq!(contact.city(), None);
    }

    #[test]
    fn a_contact_info_with_no_part_left_or_in_another_form_gives_none() {
        let blank = read(
            "<Iptc4xmpCore:CreatorContactInfo rdf:parseType='Resource'>\
             <Iptc4xmpCore:CiAdrCity>  </Iptc4xmpCore:CiAdrCity>\
             <dc:format>image/jpeg</dc:format>\
             </Iptc4xmpCore:CreatorContactInfo>",
        );
        assert_eq!(blank.creator_contact_info(), None);
        let text =
            read("<Iptc4xmpCore:CreatorContactInfo>Giverny</Iptc4xmpCore:CreatorContactInfo>");
        assert_eq!(text.creator_contact_info(), None);
        // A part that is not text costs that part alone.
        let nested = read(
            "<Iptc4xmpCore:CreatorContactInfo rdf:parseType='Resource'>\
             <Iptc4xmpCore:CiAdrCity><rdf:Bag><rdf:li>Giverny</rdf:li></rdf:Bag></Iptc4xmpCore:CiAdrCity>\
             <Iptc4xmpCore:CiAdrCtry>France</Iptc4xmpCore:CiAdrCtry>\
             </Iptc4xmpCore:CreatorContactInfo>",
        );
        let contact = nested.creator_contact_info().expect("the country");
        assert_eq!(contact.city(), None);
        assert_eq!(contact.country(), Some("France"));
    }

    #[test]
    fn the_date_created_is_read_alone_to_the_second() {
        let element = read("<photoshop:DateCreated>2026-11-28T09:30:00.25</photoshop:DateCreated>");
        let time = DateTime::new(2026, 11, 28, 9, 30, 0)
            .and_then(|time| time.with_subseconds(250_000_000, 2))
            .expect("a time");
        assert_eq!(element, IptcCore::default().with_date_created(time));
        let truncated = read("<photoshop:DateCreated>2026-11-28</photoshop:DateCreated>");
        assert_eq!(truncated.date_created(), None);
        let array = read(
            "<photoshop:DateCreated><rdf:Seq><rdf:li>2026-11-28T09:30:00</rdf:li></rdf:Seq>\
             </photoshop:DateCreated><photoshop:City>Le Havre</photoshop:City>",
        );
        assert_eq!(array.date_created(), None);
        assert_eq!(array.city(), Some("Le Havre"));
    }
}
