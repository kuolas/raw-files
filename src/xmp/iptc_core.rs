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
mod tests;
