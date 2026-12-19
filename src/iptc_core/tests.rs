// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn the_empty_record_is_the_default() {
    assert_eq!(EMPTY, IptcCore::default());
}

#[test]
fn each_with_method_sets_what_its_getter_gives() {
    let alt = |text: &str| LanguageAlternative::new(text);
    let iptc = IptcCore::default()
        .with_title(alt("title"))
        .with_description(alt("description"))
        .with_keywords(["a", "b"])
        .with_creators(vec![String::from("Claude Monet")])
        .with_copyright_notice(alt("notice"))
        .with_creator_contact_info(CreatorContactInfo::default().with_city("Giverny"))
        .with_creator_job_title("painter")
        .with_credit_line("credit")
        .with_date_created(DateTime::new(1872, 11, 13, 7, 35, 0).expect("a time"))
        .with_description_writer("writer")
        .with_headline("headline")
        .with_instructions("instructions")
        .with_intellectual_genre("genre")
        .with_job_id("job")
        .with_rights_usage_terms(alt("terms"))
        .with_scene_codes(["011100"])
        .with_source("source")
        .with_subject_codes(["01000000"])
        .with_sublocation("harbor")
        .with_city("Le Havre")
        .with_province_or_state("Normandy")
        .with_country("France")
        .with_country_code("FR")
        .with_alt_text(alt("alt"))
        .with_extended_description(alt("extended"));
    assert_eq!(iptc.title(), Some(&alt("title")));
    assert_eq!(iptc.description(), Some(&alt("description")));
    assert_eq!(iptc.keywords(), ["a", "b"]);
    assert_eq!(iptc.creators(), ["Claude Monet"]);
    assert_eq!(iptc.copyright_notice(), Some(&alt("notice")));
    assert_eq!(
        iptc.creator_contact_info()
            .and_then(CreatorContactInfo::city),
        Some("Giverny")
    );
    assert_eq!(iptc.creator_job_title(), Some("painter"));
    assert_eq!(iptc.credit_line(), Some("credit"));
    assert_eq!(
        iptc.date_created(),
        DateTime::new(1872, 11, 13, 7, 35, 0).ok()
    );
    assert_eq!(iptc.description_writer(), Some("writer"));
    assert_eq!(iptc.headline(), Some("headline"));
    assert_eq!(iptc.instructions(), Some("instructions"));
    assert_eq!(iptc.intellectual_genre(), Some("genre"));
    assert_eq!(iptc.job_id(), Some("job"));
    assert_eq!(iptc.rights_usage_terms(), Some(&alt("terms")));
    assert_eq!(iptc.scene_codes(), ["011100"]);
    assert_eq!(iptc.source(), Some("source"));
    assert_eq!(iptc.subject_codes(), ["01000000"]);
    assert_eq!(iptc.sublocation(), Some("harbor"));
    assert_eq!(iptc.city(), Some("Le Havre"));
    assert_eq!(iptc.province_or_state(), Some("Normandy"));
    assert_eq!(iptc.country(), Some("France"));
    assert_eq!(iptc.country_code(), Some("FR"));
    assert_eq!(iptc.alt_text(), Some(&alt("alt")));
    assert_eq!(iptc.extended_description(), Some(&alt("extended")));
    // Set again, a value replaces the one before.
    let iptc = iptc.with_keywords(["c"]).with_city("Paris");
    assert_eq!(iptc.keywords(), ["c"]);
    assert_eq!(iptc.city(), Some("Paris"));
}

#[test]
fn each_contact_info_with_method_sets_what_its_getter_gives() {
    let contact = CreatorContactInfo::default()
        .with_address("84 rue Claude Monet")
        .with_city("Giverny")
        .with_province_or_state("Normandy")
        .with_postal_code("27620")
        .with_country("France")
        .with_phone("+33 2 00 00 00 00")
        .with_email("claude@example.com")
        .with_web_url("https://example.com/");
    assert_eq!(contact.address(), Some("84 rue Claude Monet"));
    assert_eq!(contact.city(), Some("Giverny"));
    assert_eq!(contact.province_or_state(), Some("Normandy"));
    assert_eq!(contact.postal_code(), Some("27620"));
    assert_eq!(contact.country(), Some("France"));
    assert_eq!(contact.phone(), Some("+33 2 00 00 00 00"));
    assert_eq!(contact.email(), Some("claude@example.com"));
    assert_eq!(contact.web_url(), Some("https://example.com/"));
    assert_eq!(CreatorContactInfo::default().city(), None);
}

#[test]
fn a_text_given_as_it_is_becomes_the_default_text() {
    let title = IptcCore::default().with_title(LanguageAlternative::new("A title"));
    assert_eq!(IptcCore::default().with_title("A title"), title);
    let owned = String::from("A title");
    assert_eq!(IptcCore::default().with_title(owned), title);
    let alternative = title.title().expect("a title");
    let items: Vec<(&str, &str)> = alternative.iter().collect();
    assert_eq!(items, [("x-default", "A title")]);
}

#[test]
fn a_language_alternative_finds_its_texts_without_case() {
    let title = LanguageAlternative::new("Sunrise").with_text("fr", "Lever du soleil");
    assert_eq!(title.default_text(), "Sunrise");
    assert_eq!(title.text("x-default"), Some("Sunrise"));
    assert_eq!(title.text("X-Default"), Some("Sunrise"));
    assert_eq!(title.text("FR"), Some("Lever du soleil"));
    assert_eq!(title.text("fr-CA"), None);
    let items: Vec<(&str, &str)> = title.iter().collect();
    assert_eq!(items, [("x-default", "Sunrise"), ("fr", "Lever du soleil")]);
    let by_ref: Vec<(&str, &str)> = (&title).into_iter().collect();
    assert_eq!(by_ref, items);
}

#[test]
fn with_text_replaces_a_language_that_differs_by_case_in_place() {
    let title = LanguageAlternative::new("Sunrise")
        .with_text("fr", "Aube")
        .with_text("de", "Sonnenaufgang")
        .with_text("FR", "Lever du soleil")
        .with_text("x-default", "Dawn");
    let items: Vec<(&str, &str)> = title.iter().collect();
    assert_eq!(
        items,
        [
            ("x-default", "Dawn"),
            ("FR", "Lever du soleil"),
            ("de", "Sonnenaufgang")
        ]
    );
}

#[test]
fn the_default_text_is_the_first_where_no_item_is_x_default() {
    let items = [("fr", "Aube"), ("en", "Dawn")]
        .map(|(language, text)| (language.to_owned(), text.to_owned()));
    let alt = LanguageAlternative::from_items(items).expect("two items");
    assert_eq!(alt.default_text(), "Aube");
    assert_eq!(alt.text("x-default"), None);
    // An x-default item later in the list is still the default.
    let alt = alt.with_text("x-default", "Morning");
    assert_eq!(alt.default_text(), "Morning");
}

#[test]
fn from_items_keeps_the_first_of_a_language_and_refuses_none() {
    let items = [("en", "first"), ("EN", "second"), ("fr", "third")]
        .map(|(language, text)| (language.to_owned(), text.to_owned()));
    let alt = LanguageAlternative::from_items(items).expect("items");
    assert_eq!(alt.iter().len(), 2);
    assert_eq!(alt.text("en"), Some("first"));
    assert_eq!(LanguageAlternative::from_items([]), None);
}

#[test]
fn the_iterator_runs_both_ways_and_knows_its_length() {
    let alt = LanguageAlternative::new("a")
        .with_text("fr", "b")
        .with_text("de", "c");
    let mut iter = alt.iter();
    assert_eq!(iter.len(), 3);
    assert_eq!(iter.next_back(), Some(("de", "c")));
    assert_eq!(iter.next(), Some(("x-default", "a")));
    assert_eq!(iter.len(), 1);
    assert_eq!(iter.next(), Some(("fr", "b")));
    assert_eq!(iter.next(), None);
    assert_eq!(iter.next(), None);
}
