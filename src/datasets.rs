// SPDX-License-Identifier: GPL-3.0-or-later

//! The keys of the IIM datasets raw-files reads itself: the one that
//! declares an IPTC block's character set, and those of IPTC Core.
//!
//! IIM, the older form of what an editor adds to a picture, names a
//! dataset by two numbers, its record's and its own (IIM 4.2, §1.5,
//! p. 14). [`Iim::dataset`](crate::Iim::dataset) and
//! [`Iim::datasets`](crate::Iim::datasets) look a dataset up by the pair,
//! an [`IimKey`]. Each constant here is one such key, under the name IIM
//! gives the dataset, so that a lookup says what it looks for:
//! `datasets::KEYWORDS` rather than `IimKey { record: 2, number: 25 }`.
//!
//! A constant is IIM's name in capitals, with an underscore where a word
//! starts. A hyphen or a slash becomes an underscore: By-line is
//! [`BY_LINE`], and Caption/Abstract is [`CAPTION_ABSTRACT`].
//!
//! IIM's name is often not the one the IPTC Photo Metadata Standard gives
//! the same value: IIM's Object Name is IPTC Core's title. So the docs of
//! each constant of record 2 name the getter of
//! [`IptcCore`](crate::IptcCore) that its dataset feeds.
//!
//! There is a constant for each dataset raw-files reads itself: 1:90, and
//! the 21 of record 2 that [`Iim::iptc_core`](crate::Iim::iptc_core)
//! reads. The key of any other dataset a caller writes out, such as
//! `IimKey { record: 2, number: 63 }` for 2:63, Digital Creation Time.
//!
//! # Examples
//!
//! Look up the title and the keywords of a block:
//!
//! ```
//! use raw_files::{Iim, datasets};
//!
//! // A block as a caller's test builds it; a file's block reads the same.
//! let iim = Iim::default()
//!     .with_dataset(datasets::OBJECT_NAME, "Impression, Sunrise")
//!     .with_dataset(datasets::KEYWORDS, "harbor")
//!     .with_dataset(datasets::KEYWORDS, "sunrise");
//! let title = iim.dataset(datasets::OBJECT_NAME);
//! assert_eq!(title, Some(&b"Impression, Sunrise"[..]));
//! let keywords: Vec<&[u8]> = iim.datasets(datasets::KEYWORDS).collect();
//! assert_eq!(keywords, [&b"harbor"[..], &b"sunrise"[..]]);
//! ```
//!
//! Match a block's datasets against the keys a program knows, as
//! patterns:
//!
//! ```
//! use raw_files::{Iim, IimKey, datasets};
//!
//! let iim = Iim::default()
//!     .with_dataset(datasets::BY_LINE, "Claude Monet")
//!     .with_dataset(IimKey { record: 2, number: 63 }, "073000");
//! let labels: Vec<&str> = iim
//!     .iter()
//!     .map(|dataset| match dataset.key() {
//!         datasets::OBJECT_NAME => "Title",
//!         datasets::KEYWORDS => "Keyword",
//!         datasets::BY_LINE => "Creator",
//!         _ => "Other",
//!     })
//!     .collect();
//! assert_eq!(labels, ["Creator", "Other"]);
//! ```

use crate::iim::IimKey;

/// 1:90, Coded Character Set. [`Iim::is_utf8`](crate::Iim::is_utf8)
/// reads it.
pub const CODED_CHARACTER_SET: IimKey = IimKey {
    record: 1,
    number: 90,
};

/// 2:04, Object Attribute Reference. Feeds
/// [`IptcCore::intellectual_genre`](crate::IptcCore::intellectual_genre).
pub const OBJECT_ATTRIBUTE_REFERENCE: IimKey = IimKey {
    record: 2,
    number: 4,
};

/// 2:05, Object Name. Feeds
/// [`IptcCore::title`](crate::IptcCore::title).
pub const OBJECT_NAME: IimKey = IimKey {
    record: 2,
    number: 5,
};

/// 2:12, Subject Reference. Feeds
/// [`IptcCore::subject_codes`](crate::IptcCore::subject_codes).
pub const SUBJECT_REFERENCE: IimKey = IimKey {
    record: 2,
    number: 12,
};

/// 2:25, Keywords. Feeds
/// [`IptcCore::keywords`](crate::IptcCore::keywords).
pub const KEYWORDS: IimKey = IimKey {
    record: 2,
    number: 25,
};

/// 2:40, Special Instructions. Feeds
/// [`IptcCore::instructions`](crate::IptcCore::instructions).
pub const SPECIAL_INSTRUCTIONS: IimKey = IimKey {
    record: 2,
    number: 40,
};

/// 2:55, Date Created. With 2:60, it feeds
/// [`IptcCore::date_created`](crate::IptcCore::date_created).
pub const DATE_CREATED: IimKey = IimKey {
    record: 2,
    number: 55,
};

/// 2:60, Time Created. With 2:55, it feeds
/// [`IptcCore::date_created`](crate::IptcCore::date_created).
pub const TIME_CREATED: IimKey = IimKey {
    record: 2,
    number: 60,
};

/// 2:80, By-line. Feeds
/// [`IptcCore::creators`](crate::IptcCore::creators).
pub const BY_LINE: IimKey = IimKey {
    record: 2,
    number: 80,
};

/// 2:85, By-line Title. Feeds
/// [`IptcCore::creator_job_title`](crate::IptcCore::creator_job_title).
pub const BY_LINE_TITLE: IimKey = IimKey {
    record: 2,
    number: 85,
};

/// 2:90, City. Feeds [`IptcCore::city`](crate::IptcCore::city).
pub const CITY: IimKey = IimKey {
    record: 2,
    number: 90,
};

/// 2:92, Sub-location. Feeds
/// [`IptcCore::sublocation`](crate::IptcCore::sublocation).
pub const SUB_LOCATION: IimKey = IimKey {
    record: 2,
    number: 92,
};

/// 2:95, Province/State. Feeds
/// [`IptcCore::province_or_state`](crate::IptcCore::province_or_state).
pub const PROVINCE_STATE: IimKey = IimKey {
    record: 2,
    number: 95,
};

/// 2:100, Country/Primary Location Code. Feeds
/// [`IptcCore::country_code`](crate::IptcCore::country_code).
pub const COUNTRY_PRIMARY_LOCATION_CODE: IimKey = IimKey {
    record: 2,
    number: 100,
};

/// 2:101, Country/Primary Location Name. Feeds
/// [`IptcCore::country`](crate::IptcCore::country).
pub const COUNTRY_PRIMARY_LOCATION_NAME: IimKey = IimKey {
    record: 2,
    number: 101,
};

/// 2:103, Original Transmission Reference. Feeds
/// [`IptcCore::job_id`](crate::IptcCore::job_id).
pub const ORIGINAL_TRANSMISSION_REFERENCE: IimKey = IimKey {
    record: 2,
    number: 103,
};

/// 2:105, Headline. Feeds
/// [`IptcCore::headline`](crate::IptcCore::headline).
pub const HEADLINE: IimKey = IimKey {
    record: 2,
    number: 105,
};

/// 2:110, Credit. Feeds
/// [`IptcCore::credit_line`](crate::IptcCore::credit_line).
pub const CREDIT: IimKey = IimKey {
    record: 2,
    number: 110,
};

/// 2:115, Source. Feeds [`IptcCore::source`](crate::IptcCore::source).
pub const SOURCE: IimKey = IimKey {
    record: 2,
    number: 115,
};

/// 2:116, Copyright Notice. Feeds
/// [`IptcCore::copyright_notice`](crate::IptcCore::copyright_notice).
pub const COPYRIGHT_NOTICE: IimKey = IimKey {
    record: 2,
    number: 116,
};

/// 2:120, Caption/Abstract. Feeds
/// [`IptcCore::description`](crate::IptcCore::description).
pub const CAPTION_ABSTRACT: IimKey = IimKey {
    record: 2,
    number: 120,
};

/// 2:122, Writer/Editor. Feeds
/// [`IptcCore::description_writer`](crate::IptcCore::description_writer).
pub const WRITER_EDITOR: IimKey = IimKey {
    record: 2,
    number: 122,
};

#[cfg(test)]
mod tests;
