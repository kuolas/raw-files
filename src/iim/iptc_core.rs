// SPDX-License-Identifier: GPL-3.0-or-later

//! IPTC Core's values read from an IIM block's datasets.
//!
//! The IPTC Photo Metadata Standard 2025.1 names the IIM dataset of each
//! Core property that has one (§7, each property's "IIM Specs"). Every
//! such dataset is a text in record 2. A property IIM has no dataset for
//! (the creator's contact info, the rights usage terms, the scene codes
//! and the two accessibility texts) is `None` or empty.

use std::borrow::Cow;

use crate::datetime::DateTime;
use crate::iim::IimDataset;
use crate::iptc_core::{IptcCore, LanguageAlternative};
use crate::text::{clean, clean_lossy};

/// The application record, which holds every dataset IPTC Core reads.
const RECORD: u8 = 2;

/// The IPTC Core values `datasets` hold.
pub(super) fn read(datasets: &[IimDataset]) -> IptcCore {
    let all = |number: u8| {
        datasets
            .iter()
            .filter(move |dataset| dataset.record == RECORD && dataset.number == number)
    };
    let first = |number: u8| all(number).next();
    let single = |number: u8| first(number).and_then(|dataset| text(&dataset.bytes));
    let list = |number: u8| -> Vec<String> {
        all(number)
            .filter_map(|dataset| text(&dataset.bytes))
            .collect()
    };
    let alternative = |number: u8| single(number).and_then(one_language);
    IptcCore {
        title: alternative(5),
        description: alternative(120),
        keywords: list(25),
        creators: list(80),
        copyright_notice: alternative(116),
        creator_contact_info: None,
        creator_job_title: single(85),
        credit_line: single(110),
        date_created: first(55)
            .zip(first(60))
            .and_then(|(date, time)| DateTime::from_iim(&date.bytes, &time.bytes)),
        description_writer: single(122),
        headline: single(105),
        instructions: single(40),
        intellectual_genre: single(4).and_then(|reference| after_colon(&reference)),
        job_id: single(103),
        rights_usage_terms: None,
        scene_codes: Vec::new(),
        source: single(115),
        subject_codes: list(12)
            .iter()
            .filter_map(|reference| second_field(reference))
            .collect(),
        sublocation: single(92),
        city: single(90),
        province_or_state: single(95),
        country: single(101),
        country_code: single(100),
        alt_text: None,
        extended_description: None,
    }
}

/// The text of a dataset's bytes, cleaned as every text of the metadata
/// is, cut at its first NUL with the spaces at either end dropped, and
/// with the bytes that are not UTF-8 replaced by U+FFFD, whether or not
/// the block declares UTF-8. `None` when nothing is left.
fn text(bytes: &[u8]) -> Option<String> {
    clean_lossy(bytes).map(Cow::into_owned)
}

/// The language alternative of one text in no named language, as IIM
/// records every text: one `x-default` item.
fn one_language(text: String) -> Option<LanguageAlternative> {
    LanguageAlternative::from_items([("x-default".to_owned(), text)])
}

/// What follows the first colon of an object attribute reference, IIM's
/// dataset 2:04, cleaned: its name. IIM 4.2 writes the reference as a
/// number of three digits, a colon and a name (p. 25), and IPTC 2025.1
/// writes a genre as `000:` and the genre (§7.16). `None` when there is no
/// colon, or no name after it.
fn after_colon(reference: &str) -> Option<String> {
    let (_, name) = reference.split_once(':')?;
    clean(name).map(str::to_owned)
}

/// The second colon-separated field of a subject reference, IIM's
/// dataset 2:12, cleaned: its code. IIM 4.2 writes the reference as the
/// provider, `IPTC` for the IPTC's codes, a colon, the code of eight
/// digits, then optional names, each after a colon (p. 27); IPTC 2025.1
/// writes `IPTC:` and the code (§7.23). `None` when there is no colon, or
/// no code after it.
fn second_field(reference: &str) -> Option<String> {
    let code = reference.split(':').nth(1)?;
    clean(code).map(str::to_owned)
}

#[cfg(test)]
mod tests;
