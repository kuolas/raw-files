// SPDX-License-Identifier: GPL-3.0-or-later

//! IPTC Core's values read from an IIM block's datasets.
//!
//! The IPTC Photo Metadata Standard 2025.1 names the IIM dataset of each
//! Core property that has one (§7, each property's "IIM Specs"). Every
//! such dataset is a text in record 2. A property IIM has no dataset for
//! (the creator's contact info, the rights usage terms, the scene codes
//! and the two accessibility texts) is `None` or empty.

use std::borrow::Cow;

use crate::datasets::{
    BY_LINE, BY_LINE_TITLE, CAPTION_ABSTRACT, CITY, COPYRIGHT_NOTICE,
    COUNTRY_PRIMARY_LOCATION_CODE, COUNTRY_PRIMARY_LOCATION_NAME, CREDIT, DATE_CREATED, HEADLINE,
    KEYWORDS, OBJECT_ATTRIBUTE_REFERENCE, OBJECT_NAME, ORIGINAL_TRANSMISSION_REFERENCE,
    PROVINCE_STATE, SOURCE, SPECIAL_INSTRUCTIONS, SUB_LOCATION, SUBJECT_REFERENCE, TIME_CREATED,
    WRITER_EDITOR,
};
use crate::datetime::DateTime;
use crate::iim::{IimDataset, IimKey};
use crate::iptc_core::{IptcCore, LanguageAlternative};
use crate::text::{clean, clean_lossy};

/// The IPTC Core values `datasets` hold.
pub(super) fn read(datasets: &[IimDataset]) -> IptcCore {
    let all = |key: IimKey| datasets.iter().filter(move |dataset| dataset.key == key);
    let first = |key: IimKey| all(key).next();
    let single = |key: IimKey| first(key).and_then(|dataset| text(&dataset.bytes));
    let list = |key: IimKey| -> Vec<String> {
        all(key)
            .filter_map(|dataset| text(&dataset.bytes))
            .collect()
    };
    let alternative = |key: IimKey| single(key).and_then(one_language);
    IptcCore {
        title: alternative(OBJECT_NAME),
        description: alternative(CAPTION_ABSTRACT),
        keywords: list(KEYWORDS),
        creators: list(BY_LINE),
        copyright_notice: alternative(COPYRIGHT_NOTICE),
        creator_contact_info: None,
        creator_job_title: single(BY_LINE_TITLE),
        credit_line: single(CREDIT),
        date_created: first(DATE_CREATED)
            .zip(first(TIME_CREATED))
            .and_then(|(date, time)| DateTime::from_iim(&date.bytes, &time.bytes)),
        description_writer: single(WRITER_EDITOR),
        headline: single(HEADLINE),
        instructions: single(SPECIAL_INSTRUCTIONS),
        intellectual_genre: single(OBJECT_ATTRIBUTE_REFERENCE)
            .and_then(|reference| after_colon(&reference)),
        job_id: single(ORIGINAL_TRANSMISSION_REFERENCE),
        rights_usage_terms: None,
        scene_codes: Vec::new(),
        source: single(SOURCE),
        subject_codes: list(SUBJECT_REFERENCE)
            .iter()
            .filter_map(|reference| second_field(reference))
            .collect(),
        sublocation: single(SUB_LOCATION),
        city: single(CITY),
        province_or_state: single(PROVINCE_STATE),
        country: single(COUNTRY_PRIMARY_LOCATION_NAME),
        country_code: single(COUNTRY_PRIMARY_LOCATION_CODE),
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
