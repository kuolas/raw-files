// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeSet;

use super::*;
use crate::testing::{all_makes, assert_names, assert_ordered, format_notes};

/// The camera of a Z 9 file, every value set, each one different from
/// the others, so that a getter reading the wrong value is caught.
fn z9_camera() -> Camera {
    Camera {
        recorded_make: Some("NIKON CORPORATION".to_owned()),
        recorded_model: Some("NIKON Z 9".to_owned()),
        serial_number: Some("3001234".to_owned()),
        owner_name: Some("Claude Monet".to_owned()),
    }
}

#[test]
fn default_camera_is_empty() {
    let camera = Camera::default();
    assert_eq!(camera.recorded_make(), None);
    assert_eq!(camera.recorded_model(), None);
    assert_eq!(camera.serial_number(), None);
    assert_eq!(camera.owner_name(), None);
}

#[test]
fn camera_getters_return_what_was_set() {
    let camera = z9_camera();
    assert_eq!(camera.recorded_make(), Some("NIKON CORPORATION"));
    assert_eq!(camera.recorded_model(), Some("NIKON Z 9"));
    assert_eq!(camera.serial_number(), Some("3001234"));
    assert_eq!(camera.owner_name(), Some("Claude Monet"));
}

#[test]
fn each_camera_builder_sets_its_own_value_and_no_other() {
    // From the empty camera, and from a full one whose every value
    // differs from the one set, so that a builder writing another
    // value, or clearing one, is caught. The expected value is built
    // field by field, not through the builders.
    for start in [Camera::default(), z9_camera()] {
        let cases = [
            (
                start.clone().with_recorded_make("Nikon"),
                Camera {
                    recorded_make: Some("Nikon".to_owned()),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_recorded_model("NIKON Z 8"),
                Camera {
                    recorded_model: Some("NIKON Z 8".to_owned()),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_serial_number("7654321"),
                Camera {
                    serial_number: Some("7654321".to_owned()),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_owner_name("Berthe Morisot"),
                Camera {
                    owner_name: Some("Berthe Morisot".to_owned()),
                    ..start.clone()
                },
            ),
        ];
        for (place, (built, expected)) in cases.into_iter().enumerate() {
            assert_eq!(built, expected, "builder {place} from {start:?}");
        }
    }
}

#[test]
fn every_camera_builder_in_a_chain_equals_the_value_built_field_by_field() {
    let built = Camera::default()
        .with_recorded_make("NIKON CORPORATION")
        .with_recorded_model("NIKON Z 9")
        .with_serial_number("3001234")
        .with_owner_name("Claude Monet");
    assert_eq!(built, z9_camera());
}

#[test]
fn a_later_camera_value_replaces_an_earlier_one() {
    let earlier = Camera::default()
        .with_recorded_make("A")
        .with_recorded_model("A")
        .with_serial_number("A")
        .with_owner_name("A");
    // The Z 9's values, each set after an earlier one.
    let camera = earlier
        .with_recorded_make("NIKON CORPORATION")
        .with_recorded_model("NIKON Z 9")
        .with_serial_number("3001234")
        .with_owner_name("Claude Monet");
    assert_eq!(camera, z9_camera());
}

#[test]
fn the_camera_builders_move_an_owned_text_rather_than_copy_it() {
    let make = String::from("NIKON CORPORATION");
    let model = String::from("NIKON Z 9");
    let serial_number = String::from("3001234");
    let owner_name = String::from("Claude Monet");
    let addresses = [
        make.as_ptr(),
        model.as_ptr(),
        serial_number.as_ptr(),
        owner_name.as_ptr(),
    ];
    let camera = Camera::default()
        .with_recorded_make(make)
        .with_recorded_model(model)
        .with_serial_number(serial_number)
        .with_owner_name(owner_name);
    let texts = [
        camera.recorded_make(),
        camera.recorded_model(),
        camera.serial_number(),
        camera.owner_name(),
    ];
    assert_eq!(
        texts,
        [
            Some("NIKON CORPORATION"),
            Some("NIKON Z 9"),
            Some("3001234"),
            Some("Claude Monet")
        ]
    );
    // The very texts given, not copies of them.
    assert_eq!(texts.map(|text| text.map(str::as_ptr)), addresses.map(Some));
}

#[test]
fn a_camera_keeps_its_texts_as_given() {
    // Neither cleaned nor refused, as the readers would a file's: a
    // padded text, one with its NUL padding, and an empty one.
    let camera = Camera::default()
        .with_recorded_make("  padded  ")
        .with_recorded_model("NIKON Z 9\0\0")
        .with_serial_number("");
    assert_eq!(camera.recorded_make(), Some("  padded  "));
    assert_eq!(camera.recorded_model(), Some("NIKON Z 9\0\0"));
    assert_eq!(camera.serial_number(), Some(""));
}

#[test]
fn cameras_collect_in_a_set() {
    // A culler listing the bodies of a folder puts them in a set.
    let camera = |model: &str| Camera::default().with_recorded_model(model);
    let cameras: std::collections::HashSet<Camera> = [camera("A"), camera("B"), camera("A")]
        .into_iter()
        .collect();
    assert_eq!(cameras.len(), 2);
}

#[test]
fn every_make_name_is_the_one_documented_and_display_writes_it() {
    // The names are stable once released: a program may show or store
    // them, so a changed one fails here.
    assert_names(
        &all_makes(),
        Make::name,
        &[
            "Nikon",
            "Sony",
            "Hasselblad",
            "Canon",
            "Sigma",
            "Fujifilm",
            "Leica",
            "Light",
            "Panasonic",
            "PENTAX",
            "Ricoh",
            "RICOH IMAGING",
            "Samsung",
            "YI",
        ],
    );
}

#[test]
fn makes_order_as_their_variants_are_listed() {
    // A program may key a sorted map by the maker, and the order is a
    // promise: a variant moved, or added before the others, fails.
    assert_ordered(&all_makes());
}

#[test]
fn every_make_text_of_the_notes_gives_its_maker() {
    // Every Make text the notes on camera names list, as the files
    // show it, set as the recorded make.
    let cases = [
        ("NIKON CORPORATION", Make::Nikon),
        ("NIKON", Make::Nikon),
        ("SONY", Make::Sony),
        ("HASSELBLAD", Make::Hasselblad),
        ("Hasselblad", Make::Hasselblad),
        ("Canon", Make::Canon),
        ("SIGMA", Make::Sigma),
        ("FUJIFILM", Make::Fujifilm),
        ("Leica Camera AG", Make::Leica),
        ("LEICA CAMERA AG", Make::Leica),
        ("Light", Make::Light),
        ("Panasonic", Make::Panasonic),
        ("PENTAX", Make::Pentax),
        ("PENTAX Corporation", Make::Pentax),
        ("RICOH", Make::Ricoh),
        ("RICOH IMAGING COMPANY, LTD.", Make::RicohImaging),
        ("PENTAX RICOH IMAGING", Make::RicohImaging),
        ("SAMSUNG TECHWIN Co.", Make::Samsung),
        ("YI TECHNOLOGY", Make::Yi),
    ];
    for (text, make) in cases {
        let camera = Camera::default().with_recorded_make(text);
        assert_eq!(camera.make(), Some(make), "{text:?}");
    }
}

#[test]
fn any_other_make_text_gives_no_maker() {
    // A maker is recognized from its whole text, case included: a
    // text in another case, a maker's name, a part of a text or more
    // than it, another field's text, and a text with the padding a
    // reader trims, which the setter stores as given.
    let texts = [
        "Sony",
        "sony",
        "nikon",
        "Nikon",
        "NIKON CORP",
        "NIKON CORPORATION INC",
        " SONY",
        "SONY ",
        "",
        "CANON",
        "hasselblad",
        "NIKON Z 9",
        "Sigma",
        "Leica",
        "Pentax",
        "RICOH IMAGING",
        "RICOH IMAGING COMPANY, LTD",
        "SAMSUNG",
        "samsung",
        "YI",
        "XIAOYI",
    ];
    for text in texts {
        let camera = Camera::default().with_recorded_make(text);
        assert_eq!(camera.make(), None, "{text:?}");
    }
}

#[test]
fn the_maker_is_read_from_the_recorded_make_each_time() {
    assert_eq!(Camera::default().make(), None);
    // A model alone gives no maker, even one that is a Make text.
    assert_eq!(Camera::default().with_recorded_model("NIKON").make(), None);
    let nikon = Camera::default().with_recorded_make("NIKON CORPORATION");
    assert_eq!(nikon.make(), Some(Make::Nikon));
    // No maker is kept beside the text: a new text gives its own.
    let sony = nikon.with_recorded_make("SONY");
    assert_eq!(sony.make(), Some(Make::Sony));
    let unknown = sony.with_recorded_make("Sony");
    assert_eq!(unknown.make(), None);
}

#[test]
fn every_recorded_model_is_named_once_for_its_maker() {
    // A Model text listed twice for one maker would give the first
    // entry's name and hide the second's.
    let mut seen = BTreeSet::new();
    for entry in NAMES {
        assert!(
            seen.insert((entry.make, entry.recorded_model)),
            "{} {:?} is listed twice",
            entry.make,
            entry.recorded_model
        );
    }
}

#[test]
fn every_name_is_written_as_a_name_without_its_brand() {
    // Not empty, with no space at either end and no two together, each
    // space a plain one, and without its maker's name before it in any
    // case: the brand is `make()`'s, and a name that began with it
    // would show twice when `display_name` joins the two.
    for entry in NAMES {
        let (name, model) = (entry.name, entry.recorded_model);
        assert!(!name.is_empty(), "{model:?}: an empty name");
        assert_eq!(name, name.trim(), "{model:?}: spaces at an end");
        assert!(!name.contains("  "), "{model:?}: two spaces together");
        assert!(
            name.chars().filter(|c| c.is_whitespace()).all(|c| c == ' '),
            "{model:?}: a space other than U+0020"
        );
        assert!(
            !name
                .to_lowercase()
                .starts_with(&entry.make.name().to_lowercase()),
            "{model:?}: the name {name:?} starts with its maker's"
        );
    }
}

#[test]
fn the_name_needs_the_maker_and_the_model() {
    // A Model text another maker might write gives no name under it,
    // and neither text gives one alone.
    let model_alone = Camera::default().with_recorded_model("ILCE-7M2");
    assert_eq!(model_alone.model(), None);
    let other_maker = model_alone.clone().with_recorded_make("NIKON CORPORATION");
    assert_eq!(other_maker.model(), None);
    assert_eq!(Camera::default().with_recorded_make("SONY").model(), None);
    let sony = model_alone.with_recorded_make("SONY");
    assert_eq!(sony.model(), Some("α7 II"));
}

#[test]
fn the_name_needs_the_whole_model_text_case_included() {
    // As the maker is recognized: a text in another case, part of a
    // text or more than it, and a text with the padding a reader trims,
    // which the setter stores as given.
    let cases = [
        ("SONY", "ILCE-7M2 "),
        ("SONY", " ILCE-7M2"),
        ("SONY", "ilce-7m2"),
        ("SONY", "ILCE-7M"),
        ("SONY", "ILCE-7M2V"),
        ("NIKON CORPORATION", "NIKON Z 9 "),
        ("NIKON CORPORATION", "NIKON Z9"),
        ("NIKON CORPORATION", "nikon z 9"),
        ("NIKON CORPORATION", "Z 9"),
    ];
    for (make, model) in cases {
        let camera = Camera::default()
            .with_recorded_make(make)
            .with_recorded_model(model);
        assert_eq!(camera.model(), None, "{make:?} {model:?}");
    }
}

#[test]
fn the_name_is_read_from_the_recorded_texts_each_time() {
    assert_eq!(Camera::default().model(), None);
    let z9 = Camera::default()
        .with_recorded_make("NIKON CORPORATION")
        .with_recorded_model("NIKON Z 9");
    assert_eq!(z9.model(), Some("Z 9"));
    // No name is kept beside the texts: a new text gives its own.
    let z6iii = z9.with_recorded_model("NIKON Z6_3");
    assert_eq!(z6iii.model(), Some("Z6III"));
    let unlisted = z6iii.with_recorded_model("NIKON D7200");
    assert_eq!(unlisted.model(), None);
    let sony = unlisted
        .with_recorded_make("SONY")
        .with_recorded_model("ILCE-9M3");
    assert_eq!(sony.model(), Some("α9 III"));
    let unknown = sony.with_recorded_make("Sony");
    assert_eq!(unknown.model(), None);
}

/// The text to show of a camera whose file records `make` and `model`.
fn display_name(make: &str, model: &str) -> Option<String> {
    Camera::default()
        .with_recorded_make(make)
        .with_recorded_model(model)
        .display_name()
}

#[test]
fn a_body_of_the_table_shows_its_makers_names() {
    let cases = [
        ("NIKON CORPORATION", "NIKON Z6_3", "Nikon Z6III"),
        ("NIKON CORPORATION", "NIKON Z 9", "Nikon Z 9"),
        ("SONY", "ILCE-7M2", "Sony α7 II"),
    ];
    for (make, model, shown) in cases {
        assert_eq!(
            display_name(make, model).as_deref(),
            Some(shown),
            "{make:?} {model:?}"
        );
    }
}

#[test]
fn every_body_of_the_table_shows_its_maker_and_its_name() {
    // Each entry as a file of the body records it: one of its maker's
    // Make texts and its Model text.
    for entry in NAMES {
        let make = MAKE_TEXTS
            .iter()
            .find(|&&(_, make)| make == entry.make)
            .map(|&(text, _)| text)
            .unwrap_or_else(|| panic!("no Make text for {}", entry.make));
        assert_eq!(
            display_name(make, entry.recorded_model),
            Some(format!("{} {}", entry.make, entry.name)),
            "{make:?} {:?}",
            entry.recorded_model
        );
    }
}

#[test]
fn a_body_outside_the_table_shows_its_model_as_recorded() {
    // Never the maker's name before it: "Nikon NIKON D7200" would show
    // the brand twice. The text keeps what the setter was given.
    let cases = [
        ("NIKON CORPORATION", "NIKON D7200"),
        ("SONY", "ILCE-7RM4"),
        ("NIKON CORPORATION", "NIKON Z 9 "),
    ];
    for (make, model) in cases {
        assert_eq!(
            display_name(make, model).as_deref(),
            Some(model),
            "{make:?} {model:?}"
        );
    }
}

#[test]
fn a_make_raw_files_does_not_recognize_shows_the_model_alone() {
    // A Model of the table under a Make no maker is recognized from.
    for (make, model) in [("Sony", "ILCE-7M2"), ("Nikon", "NIKON Z 9")] {
        assert_eq!(
            display_name(make, model).as_deref(),
            Some(model),
            "{make:?} {model:?}"
        );
    }
}

#[test]
fn the_text_to_show_needs_a_recorded_model() {
    let model_alone = Camera::default().with_recorded_model("NIKON Z 9");
    assert_eq!(model_alone.display_name().as_deref(), Some("NIKON Z 9"));
    let make_alone = Camera::default().with_recorded_make("NIKON CORPORATION");
    assert_eq!(make_alone.display_name(), None);
    assert_eq!(Camera::default().display_name(), None);
}

#[test]
fn the_text_to_show_is_read_from_the_recorded_texts_each_time() {
    // No text is kept beside the recorded ones: a new text gives its
    // own.
    let z9 = Camera::default()
        .with_recorded_make("NIKON CORPORATION")
        .with_recorded_model("NIKON Z 9");
    assert_eq!(z9.display_name().as_deref(), Some("Nikon Z 9"));
    let d7200 = z9.with_recorded_model("NIKON D7200");
    assert_eq!(d7200.display_name().as_deref(), Some("NIKON D7200"));
    let unknown = d7200
        .with_recorded_model("NIKON Z 9")
        .with_recorded_make("Nikon");
    assert_eq!(unknown.display_name().as_deref(), Some("NIKON Z 9"));
}

/// The rows of the table under the heading `## {heading}` of the notes
/// on camera names, in their order: each row's first cell, a text in
/// backticks, and its third, the name. No cell before the name holds a
/// `|`, so a row splits on it.
fn rows_under(notes: &str, heading: &str) -> Vec<(String, String)> {
    cells_under(notes, heading)
        .into_iter()
        .map(|(text, cells)| {
            let Some(name) = cells.get(1).cloned() else {
                panic!("the row of {text:?} has fewer than three cells");
            };
            (text, name)
        })
        .collect()
}

/// The rows of the tables under the heading `## {heading}` of the notes
/// on camera names, in their order: each row's first cell, a text in
/// backticks, and its other cells, trimmed. A cell that holds a `|`
/// splits, so only the cells before the first such one are sound.
fn cells_under(notes: &str, heading: &str) -> Vec<(String, Vec<String>)> {
    let mut rows = Vec::new();
    let mut inside = false;
    for line in notes.lines() {
        if let Some(title) = line.strip_prefix("## ") {
            inside = title == heading;
            continue;
        }
        if !inside || !line.starts_with('|') {
            continue;
        }
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        // The header, whose first cell names the column, and the line
        // under it; every other line of the table is a row.
        if line.starts_with("|---") || cells.get(1).is_some_and(|cell| cell.ends_with(" text")) {
            continue;
        }
        let (Some(text), true) = (cells.get(1), line.ends_with('|')) else {
            panic!("a row with no cell, or not closed by a `|`: {line}");
        };
        let text = text
            .strip_prefix('`')
            .and_then(|cell| cell.strip_suffix('`'))
            .unwrap_or_else(|| panic!("a row whose first cell is not in backticks: {line}"));
        // The cells between the first and the line's closing `|`.
        let rest = &cells[2..cells.len() - 1];
        rows.push((
            text.to_owned(),
            rest.iter().map(|&cell| cell.to_owned()).collect(),
        ));
    }
    assert!(!rows.is_empty(), "no rows under \"## {heading}\"");
    rows
}

/// The notes on camera names, or `None` in the packaged crate.
fn notes() -> Option<String> {
    format_notes("camera-names.md")
}

#[test]
fn the_table_holds_the_bodies_the_notes_list_in_their_order() {
    let Some(notes) = notes() else {
        return;
    };
    let mut listed = Vec::new();
    for (heading, make) in [
        ("3. Nikon bodies", Make::Nikon),
        ("4. Sony bodies", Make::Sony),
        ("5. Canon bodies", Make::Canon),
    ] {
        for (model, name) in rows_under(&notes, heading) {
            listed.push((make, model, name));
        }
    }
    let table: Vec<(Make, String, String)> = NAMES
        .iter()
        .map(|entry| {
            (
                entry.make,
                entry.recorded_model.to_owned(),
                entry.name.to_owned(),
            )
        })
        .collect();
    // Both ways, and in order: every row is an entry with its name, and
    // every entry a row.
    assert_eq!(table, listed);
}

/// The name of the Canon body whose files record the Model text `recorded_model`.
fn canon_name(recorded_model: &str) -> Option<&'static str> {
    Camera::default()
        .with_recorded_make("Canon")
        .with_recorded_model(recorded_model)
        .model()
}

#[test]
fn every_body_of_the_public_cr3_files_has_its_name() {
    // The 29 Model texts of the 110 files on raw.pixls.us.
    let bodies = [
        ("Canon EOS R", "EOS R"),
        ("Canon EOS RP", "EOS RP"),
        ("Canon EOS R5", "EOS R5"),
        ("Canon EOS R6", "EOS R6"),
        ("Canon EOS R3", "EOS R3"),
        ("Canon EOS R7", "EOS R7"),
        ("Canon EOS R10", "EOS R10"),
        ("Canon EOS R6m2", "EOS R6 Mark II"),
        ("Canon EOS R50", "EOS R50"),
        ("Canon EOS R8", "EOS R8"),
        ("Canon EOS R100", "EOS R100"),
        ("Canon EOS R5m2", "EOS R5 Mark II"),
        ("Canon EOS R50 V", "EOS R50 V"),
        ("Canon EOS R6 Mark III", "EOS R6 Mark III"),
        ("Canon EOS KISS M", "EOS Kiss M"),
        ("Canon EOS M50", "EOS M50"),
        ("Canon EOS M6 Mark II", "EOS M6 Mark II"),
        ("Canon EOS M200", "EOS M200"),
        ("Canon EOS M50m2", "EOS M50 Mark II"),
        ("Canon EOS Rebel SL3", "EOS REBEL SL3"),
        ("Canon EOS 250D", "EOS 250D"),
        ("Canon EOS 200D II", "EOS 200D II"),
        ("Canon EOS 90D", "EOS 90D"),
        ("Canon EOS-1D X Mark III", "EOS-1D X Mark III"),
        ("Canon EOS 850D", "EOS 850D"),
        ("Canon PowerShot SX70 HS", "PowerShot SX70 HS"),
        ("Canon PowerShot G7 X Mark III", "PowerShot G7 X Mark III"),
        ("Canon PowerShot G5 X Mark II", "PowerShot G5 X Mark II"),
        ("Canon PowerShot V1", "PowerShot V1"),
    ];
    for (recorded_model, name) in bodies {
        assert_eq!(canon_name(recorded_model), Some(name), "{recorded_model}");
    }
}

#[test]
fn a_canon_body_has_the_name_of_the_region_its_text_is_for() {
    // One body, on one page of Canon's, with three texts in the files.
    assert_eq!(canon_name("Canon EOS 800D"), Some("EOS 800D"));
    assert_eq!(canon_name("Canon EOS REBEL T7i"), Some("EOS Rebel T7i"));
    assert_eq!(canon_name("Canon EOS Rebel T7i"), Some("EOS Rebel T7i"));
    // The name itself is no text of a file, and a text no page of Canon's names
    // gives none.
    assert_eq!(canon_name("EOS 800D"), None);
    assert_eq!(canon_name("Canon EOS 4000D"), None);
}

#[test]
fn the_facts_are_the_ones_the_notes_list_in_their_order() {
    let Some(notes) = notes() else {
        return;
    };
    // Both ways, and in order: every row of section 6 is a body of the
    // table with those facts, and every body with facts a row, but for
    // Canon's, whose own table has them. Each
    // fact is written as the notes write it: the sensor format by
    // Nikon's name, and "none" for a body that offers no raw sizes.
    let table: Vec<(String, Vec<String>)> = NAMES
        .iter()
        .filter(|entry| entry.make != Make::Canon && entry.facts != BodyFacts::NONE)
        .map(|entry| {
            let sensor = match entry.facts.sensor {
                Some(ImageArea::FullFrame) => "FX",
                Some(ImageArea::ApsC) => "DX",
                other => panic!("{:?}: {other:?} is no sensor format", entry.recorded_model),
            };
            let raw_sizes = match entry.facts.offers_raw_sizes {
                Some(true) => "offered",
                Some(false) => "none",
                None => panic!("{:?}: no word on raw sizes", entry.recorded_model),
            };
            (
                entry.recorded_model.to_owned(),
                vec![sensor.to_owned(), raw_sizes.to_owned()],
            )
        })
        .collect();
    let listed: Vec<(String, Vec<String>)> = cells_under(&notes, "6. Sensor format and raw sizes")
        .into_iter()
        .map(|(model, cells)| {
            let Some(facts) = cells.get(..2) else {
                panic!("the row of {model:?} has fewer than three cells");
            };
            (model, facts.to_vec())
        })
        .collect();
    assert_eq!(table, listed);
}

#[test]
fn the_sensor_formats_of_canons_bodies_are_the_ones_the_notes_list() {
    let Some(notes) = notes() else {
        return;
    };
    // A dash is a format that the page does not say or an image area has no
    // word for, and APS-H one with no word.
    let listed: Vec<(String, Option<ImageArea>)> = cells_under(&notes, "5. Canon bodies")
        .into_iter()
        .map(|(model, cells)| {
            let sensor = match cells.get(2).map(String::as_str) {
                Some("full-frame") => Some(ImageArea::FullFrame),
                Some("APS-C") => Some(ImageArea::ApsC),
                Some("APS-H" | "—") => None,
                other => panic!("the row of {model:?} has the sensor format {other:?}"),
            };
            (model, sensor)
        })
        .collect();
    let canon = NAMES.iter().filter(|entry| entry.make == Make::Canon);
    let table: Vec<(String, Option<ImageArea>)> = canon
        .map(|entry| {
            let BodyFacts {
                sensor,
                offers_raw_sizes,
            } = entry.facts;
            assert_eq!(offers_raw_sizes, None, "{:?}", entry.recorded_model);
            (entry.recorded_model.to_owned(), sensor)
        })
        .collect();
    assert_eq!(table, listed);
}

#[test]
fn every_body_of_the_table_gives_its_facts_by_its_texts() {
    // Each entry as a file of the body records it, as for its name: a
    // body with facts gives them, and any other none.
    for entry in NAMES {
        let make = MAKE_TEXTS
            .iter()
            .find(|&&(_, make)| make == entry.make)
            .map(|&(text, _)| text)
            .unwrap_or_else(|| panic!("no Make text for {}", entry.make));
        let camera = Camera::default()
            .with_recorded_make(make)
            .with_recorded_model(entry.recorded_model);
        assert_eq!(camera.body_facts(), entry.facts, "{}", entry.recorded_model);
    }
}

#[test]
fn the_facts_need_the_maker_and_the_whole_model_text() {
    let d600 = BodyFacts {
        sensor: Some(ImageArea::FullFrame),
        offers_raw_sizes: Some(false),
    };
    let camera = |make: Option<&str>, model: Option<&str>| {
        let mut camera = Camera::default();
        if let Some(make) = make {
            camera = camera.with_recorded_make(make);
        }
        if let Some(model) = model {
            camera = camera.with_recorded_model(model);
        }
        camera.body_facts()
    };
    assert_eq!(camera(Some("NIKON CORPORATION"), Some("NIKON D600")), d600);
    assert_eq!(camera(Some("NIKON"), Some("NIKON D600")), d600);
    // Under another maker, under a Make no maker is recognized from,
    // without a Make or a Model, and for a text in another case, part
    // of the text or more than it: none.
    let none = [
        (Some("SONY"), Some("NIKON D600")),
        (Some("Nikon"), Some("NIKON D600")),
        (None, Some("NIKON D600")),
        (Some("NIKON CORPORATION"), None),
        (Some("NIKON CORPORATION"), Some("nikon d600")),
        (Some("NIKON CORPORATION"), Some("NIKON D60")),
        (Some("NIKON CORPORATION"), Some("NIKON D600 ")),
    ];
    for (make, model) in none {
        assert_eq!(camera(make, model), BodyFacts::NONE, "{make:?} {model:?}");
    }
    // A body with a name and no facts, and one with neither.
    assert_eq!(
        camera(Some("NIKON CORPORATION"), Some("NIKON Z 9")),
        BodyFacts::NONE
    );
    assert_eq!(camera(Some("SONY"), Some("ILCE-7M2")), BodyFacts::NONE);
    assert_eq!(
        camera(Some("NIKON CORPORATION"), Some("NIKON D7200")),
        BodyFacts::NONE
    );
}

#[test]
fn the_make_texts_are_the_ones_the_notes_list_in_their_order() {
    let Some(notes) = notes() else {
        return;
    };
    // Both ways, and in order: every row of the makers' table is a text
    // a maker is recognized from, with that maker's name, and every
    // such text a row.
    let texts: Vec<(String, String)> = MAKE_TEXTS
        .iter()
        .map(|&(text, make)| (text.to_owned(), make.name().to_owned()))
        .collect();
    assert_eq!(texts, rows_under(&notes, "2. Makers"));
}

#[test]
fn every_make_text_the_notes_list_without_a_maker_gives_none() {
    let Some(notes) = notes() else {
        return;
    };
    let listed = cells_under(&notes, "8. Make texts that name no maker");
    assert!(!listed.is_empty(), "the notes list no text");
    for (text, _) in listed {
        let camera = Camera::default().with_recorded_make(text.as_str());
        assert_eq!(camera.make(), None, "{text:?}");
    }
}

#[test]
fn the_makers_of_lenses_alone_are_the_ones_the_lens_notes_list_in_their_order() {
    let Some(notes) = format_notes("lens-names.md") else {
        return;
    };
    // Both ways, and in order: every maker no Make text gives is a row
    // of the makers' table of the notes on lens names, by its name,
    // and every row such a maker. The rows' first cell is the name;
    // the header's is "Name".
    let alone: Vec<&str> = all_makes()
        .into_iter()
        .filter(|&make| MAKE_TEXTS.iter().all(|&(_, other)| other != make))
        .map(Make::name)
        .collect();
    let mut listed = Vec::new();
    let mut inside = false;
    for line in notes.lines() {
        if let Some(title) = line.strip_prefix("## ") {
            inside = title == "2. Makers";
            continue;
        }
        if !inside || !line.starts_with('|') || line.starts_with("|---") {
            continue;
        }
        let Some(name) = line.split('|').nth(1).map(str::trim) else {
            panic!("a row with no cell: {line}");
        };
        if name != "Name" {
            listed.push(name);
        }
    }
    assert_eq!(alone, listed);
}
