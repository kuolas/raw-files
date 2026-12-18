// SPDX-License-Identifier: GPL-3.0-or-later

use crate::datasets;
use crate::datetime::DateTime;
use crate::iim::{Iim, IimKey};
use crate::iptc_core::{IptcCore, LanguageAlternative};

/// The IPTC Core values of a block of record 2's `datasets`.
fn read(datasets: &[(u8, &[u8])]) -> IptcCore {
    datasets
        .iter()
        .fold(Iim::default(), |iim, &(number, bytes)| {
            iim.with_dataset(IimKey { record: 2, number }, bytes)
        })
        .iptc_core()
        .clone()
}

fn one(text: &str) -> Option<LanguageAlternative> {
    Some(LanguageAlternative::new(text))
}

#[test]
fn each_text_dataset_is_read_alone() {
    type Getter = fn(&IptcCore) -> Option<&str>;
    type Setter = fn(IptcCore, &'static str) -> IptcCore;
    let cases: [(u8, Getter, Setter); 13] = [
        (
            85,
            IptcCore::creator_job_title,
            IptcCore::with_creator_job_title,
        ),
        (110, IptcCore::credit_line, IptcCore::with_credit_line),
        (
            122,
            IptcCore::description_writer,
            IptcCore::with_description_writer,
        ),
        (105, IptcCore::headline, IptcCore::with_headline),
        (40, IptcCore::instructions, IptcCore::with_instructions),
        (103, IptcCore::job_id, IptcCore::with_job_id),
        (115, IptcCore::source, IptcCore::with_source),
        (92, IptcCore::sublocation, IptcCore::with_sublocation),
        (90, IptcCore::city, IptcCore::with_city),
        (
            95,
            IptcCore::province_or_state,
            IptcCore::with_province_or_state,
        ),
        (101, IptcCore::country, IptcCore::with_country),
        (100, IptcCore::country_code, IptcCore::with_country_code),
        (
            4,
            IptcCore::intellectual_genre,
            IptcCore::with_intellectual_genre,
        ),
    ];
    for (number, getter, setter) in cases {
        // The genre is the name after the reference's number.
        let bytes: &[u8] = if number == 4 { b"000:value" } else { b"value" };
        let iptc = read(&[(number, bytes)]);
        assert_eq!(getter(&iptc), Some("value"), "2:{number}");
        assert_eq!(iptc, setter(IptcCore::default(), "value"), "2:{number}");
    }
}

#[test]
fn each_language_alternative_is_one_default_item() {
    type Getter = fn(&IptcCore) -> Option<&LanguageAlternative>;
    let cases: [(u8, Getter); 3] = [
        (5, IptcCore::title),
        (120, IptcCore::description),
        (116, IptcCore::copyright_notice),
    ];
    for (number, getter) in cases {
        let iptc = read(&[(number, b"Impression, Sunrise")]);
        let text = getter(&iptc).expect("a text");
        assert_eq!(Some(text.clone()), one("Impression, Sunrise"), "2:{number}");
        assert_eq!(
            text.iter().collect::<Vec<_>>(),
            [("x-default", "Impression, Sunrise")]
        );
        // Nothing else is read from it.
        let only = match number {
            5 => IptcCore::default().with_title(LanguageAlternative::new("Impression, Sunrise")),
            120 => IptcCore::default()
                .with_description(LanguageAlternative::new("Impression, Sunrise")),
            _ => IptcCore::default()
                .with_copyright_notice(LanguageAlternative::new("Impression, Sunrise")),
        };
        assert_eq!(iptc, only, "2:{number}");
    }
}

#[test]
fn repeated_keywords_and_creators_are_lists_in_the_blocks_order() {
    let iptc = read(&[
        (25, b"harbor"),
        (80, b"Claude Monet"),
        (25, b"sunrise"),
        (25, b"  "),
        (80, b"Camille Pissarro"),
        (25, b"Le Havre"),
    ]);
    assert_eq!(iptc.keywords(), ["harbor", "sunrise", "Le Havre"]);
    assert_eq!(iptc.creators(), ["Claude Monet", "Camille Pissarro"]);
    assert_eq!(
        iptc,
        IptcCore::default()
            .with_keywords(["harbor", "sunrise", "Le Havre"])
            .with_creators(["Claude Monet", "Camille Pissarro"])
    );
}

#[test]
fn the_first_of_a_repeated_text_stands() {
    let iptc = read(&[(90, b"Le Havre"), (90, b"Paris"), (5, b""), (5, b"Title")]);
    assert_eq!(iptc.city(), Some("Le Havre"));
    // An empty first one is no value, and the second is not looked at.
    assert_eq!(iptc.title(), None);
}

#[test]
fn datasets_of_another_record_are_not_read() {
    let iim = Iim::default()
        .with_dataset(datasets::CODED_CHARACTER_SET, *b"\x1B\x25\x47")
        .with_dataset(
            IimKey {
                record: 3,
                number: 5,
            },
            "Title",
        )
        .with_dataset(
            IimKey {
                record: 1,
                number: 25,
            },
            "harbor",
        );
    assert_eq!(*iim.iptc_core(), IptcCore::default());
}

#[test]
fn texts_are_cleaned_and_bytes_that_are_not_utf8_become_replacement_characters() {
    // UTF-8, declared or not, reads the same.
    let declared = Iim::default()
        .with_dataset(datasets::CODED_CHARACTER_SET, *b"\x1B\x25\x47")
        .with_dataset(datasets::CITY, "Saint-\u{c9}tienne".as_bytes());
    assert_eq!(declared.iptc_core().city(), Some("Saint-\u{c9}tienne"));
    let undeclared = Iim::default().with_dataset(datasets::CITY, "Saint-\u{c9}tienne".as_bytes());
    assert_eq!(undeclared.iptc_core().city(), Some("Saint-\u{c9}tienne"));
    // A Latin-1 byte, which is not UTF-8, becomes U+FFFD.
    let latin1 = Iim::default().with_dataset(datasets::CITY, *b"Saint-\xC9tienne");
    assert_eq!(latin1.iptc_core().city(), Some("Saint-\u{FFFD}tienne"));
    let latin1 = latin1.with_dataset(datasets::CODED_CHARACTER_SET, *b"\x1B\x25\x47");
    assert_eq!(latin1.iptc_core().city(), Some("Saint-\u{FFFD}tienne"));
    // Beside the padding too, and a sequence cut short by the NUL.
    let iptc = read(&[(90, b" Rouen\xC9 \0"), (95, b"Normandi\xC3\0e")]);
    assert_eq!(iptc.city(), Some("Rouen\u{FFFD}"));
    assert_eq!(iptc.province_or_state(), Some("Normandi\u{FFFD}"));
    // Cut at the first NUL, with spaces at either end dropped; nothing
    // left is no value.
    let iptc = read(&[
        (90, b"  Le Havre \0junk"),
        (95, b"   \0Normandy"),
        (101, b""),
    ]);
    assert_eq!(iptc.city(), Some("Le Havre"));
    assert_eq!(iptc.province_or_state(), None);
    assert_eq!(iptc.country(), None);
}

#[test]
fn the_genre_is_the_name_after_the_references_number() {
    for (bytes, genre) in [
        (&b"000:Actuality"[..], Some("Actuality")),
        (b"001:Current", Some("Current")),
        (b"011:Interview: two voices", Some("Interview: two voices")),
        (b" 000: Actuality ", Some("Actuality")),
        (b"Actuality", None),
        (b"000:", None),
        (b"000:  ", None),
    ] {
        let iptc = read(&[(4, bytes)]);
        assert_eq!(
            iptc.intellectual_genre(),
            genre,
            "{:?}",
            String::from_utf8_lossy(bytes)
        );
    }
}

#[test]
fn a_subject_code_is_the_second_field_of_its_reference() {
    let iptc = read(&[
        (12, b"IPTC:01002003"),
        (12, b"IPTC:15000000:sport"),
        (12, b"IPTC:04000000:economy, business and finance:"),
        (12, b"01002003"),
        (12, b"IPTC::sport"),
        (12, b"XYZ: 17000000 "),
    ]);
    assert_eq!(
        iptc.subject_codes(),
        ["01002003", "15000000", "04000000", "17000000"]
    );
}

#[test]
fn the_date_created_needs_the_date_and_the_time() {
    let base = DateTime::new(1990, 1, 27, 13, 30, 15).unwrap();
    let iptc = read(&[(55, b"19900127"), (60, b"133015+0100")]);
    assert_eq!(iptc.date_created(), base.with_offset_minutes(60).ok());
    assert_eq!(
        iptc,
        IptcCore::default().with_date_created(base.with_offset_minutes(60).unwrap())
    );
    // In either order.
    let iptc = read(&[(60, b"133015"), (55, b"19900127")]);
    assert_eq!(iptc.date_created(), Some(base));
    // A date alone, or a time alone, is no value.
    assert_eq!(read(&[(55, b"19900127")]).date_created(), None);
    assert_eq!(read(&[(60, b"133015")]).date_created(), None);
    // A form IIM does not define, which some editors write.
    let other = read(&[(55, b"1990-1-27"), (60, b"13:30:15-05:00")]);
    assert_eq!(other.date_created(), None);
}

#[test]
fn the_values_iim_has_no_dataset_for_stay_empty() {
    // Every dataset IPTC Core reads, at once.
    let mut datasets: Vec<(u8, &[u8])> = [
        5, 120, 25, 80, 116, 85, 110, 122, 105, 40, 103, 115, 92, 90, 95, 101, 100,
    ]
    .into_iter()
    .map(|number| (number, &b"text"[..]))
    .collect();
    datasets.extend([
        (4, &b"000:text"[..]),
        (12, b"IPTC:01000000"),
        (55, b"19900127"),
        (60, b"133015"),
    ]);
    let iptc = read(&datasets);
    assert_eq!(iptc.creator_contact_info(), None);
    assert_eq!(iptc.rights_usage_terms(), None);
    assert!(iptc.scene_codes().is_empty());
    assert_eq!(iptc.alt_text(), None);
    assert_eq!(iptc.extended_description(), None);
    // And every other value is given.
    assert!(iptc.title().is_some() && iptc.date_created().is_some());
    assert_eq!(iptc.subject_codes(), ["01000000"]);
    assert_eq!(iptc.intellectual_genre(), Some("text"));
}
