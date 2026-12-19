// SPDX-License-Identifier: GPL-3.0-or-later

//! The IPTC Photo Metadata Standard's Core properties: who made a picture,
//! what it shows and how it may be used, as a photographer or an editor
//! records them.
//!
//! The IPTC, the International Press Telecommunications Council, defines
//! 25 Core properties in its Photo Metadata Standard 2025.1. Each is an
//! XMP property, and most also have an older IIM dataset. [`IptcCore`]
//! holds them under the IPTC's own names, from one source:
//! [`Xmp::iptc_core`](crate::Xmp::iptc_core) gives them from an XMP
//! packet or sidecar, and [`Iim::iptc_core`](crate::Iim::iptc_core) from
//! an IIM block.
//!
//! [`LanguageAlternative`] holds a text in several languages, such as a
//! title or a copyright notice.

use std::iter::FusedIterator;

use crate::datetime::DateTime;

/// The IPTC Photo Metadata Standard 2025.1's Core properties, from one
/// source, under the IPTC's own names.
///
/// [`Xmp::iptc_core`](crate::Xmp::iptc_core) gives the values an XMP
/// packet or sidecar holds, and [`Iim::iptc_core`](crate::Iim::iptc_core)
/// those an IIM block holds. Each getter names its XMP property and the
/// IIM dataset that holds the same value in an IIM block;
/// `Iim::iptc_core` says how a block's datasets are read.
///
/// Every value is optional, and a list may be empty. Cameras write none
/// of them: an editor, or a photographer through one, writes them. A
/// text is cleaned as every text of the metadata is: cut at the first
/// NUL, with spaces at either end dropped. An empty text or list item
/// is left out, and an empty language counts as none. No length limit
/// applies beyond the cap on the packet or the block.
///
/// A getter that gives one text, as a `&str`, gives `None` when:
///
/// - the packet or the block does not hold the value;
/// - the packet holds it in another form than simple text;
/// - nothing is left once it is cleaned.
///
/// Each of the other getters lists what gives `None` or an empty list in a
/// packet.
///
/// # One source, never merged
///
/// The values come from the one packet or block they were read from.
/// raw-files merges nothing between Exif, XMP and IIM: [`Authorship`]
/// keeps Exif's texts, and a sidecar's values stay apart from a file's
/// packet's. The
/// Metadata Working Group's guidelines give a rule for a caller that
/// wants one value. Where Exif and XMP both record the creator, the
/// copyright notice or the description, prefer Exif's. Between XMP and
/// IIM, prefer XMP's, unless the IIM block's MD5 digest shows that a
/// program unaware of XMP changed it.
///
/// # Building one
///
/// `IptcCore::default()` holds no value. A caller's tests set the values
/// they need with the `with_…` methods, each named after the getter that
/// reads the value back and each replacing what was set before. They
/// store each text as given, uncleaned.
///
/// # Examples
///
/// The keywords and the title an XMP sidecar records:
///
/// ```
/// use raw_files::Xmp;
///
/// let sidecar = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/">
///  <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
///   <rdf:Description rdf:about="" xmlns:dc="http://purl.org/dc/elements/1.1/">
///    <dc:subject><rdf:Bag><rdf:li>harbor</rdf:li><rdf:li>sunrise</rdf:li></rdf:Bag></dc:subject>
///    <dc:title><rdf:Alt>
///     <rdf:li xml:lang="x-default">Impression, Sunrise</rdf:li>
///     <rdf:li xml:lang="fr">Impression, soleil levant</rdf:li>
///    </rdf:Alt></dc:title>
///   </rdf:Description>
///  </rdf:RDF>
/// </x:xmpmeta>"#;
/// let xmp = Xmp::from_bytes(sidecar.as_bytes())?;
/// let iptc = xmp.iptc_core();
/// assert_eq!(iptc.keywords(), ["harbor", "sunrise"]);
/// let title = iptc.title();
/// assert_eq!(title.map(|title| title.default_text()), Some("Impression, Sunrise"));
/// assert_eq!(title.and_then(|title| title.text("fr")), Some("Impression, soleil levant"));
/// # Ok::<(), raw_files::Error>(())
/// ```
///
/// A program's tests build the values of a picture. A text is given as it
/// is where it has one language, and as a [`LanguageAlternative`] where it
/// has more:
///
/// ```
/// use raw_files::{IptcCore, LanguageAlternative};
///
/// let title = LanguageAlternative::new("Impression, Sunrise")
///     .with_text("fr", "Impression, soleil levant");
/// let iptc = IptcCore::default()
///     .with_title(title)
///     .with_creators(["Claude Monet"])
///     .with_copyright_notice("Public domain")
///     .with_city("Le Havre");
/// assert_eq!(iptc.creators(), ["Claude Monet"]);
/// let notice = iptc.copyright_notice().map(|notice| notice.default_text());
/// assert_eq!(notice, Some("Public domain"));
/// assert_eq!(iptc.city(), Some("Le Havre"));
/// assert!(iptc.keywords().is_empty());
/// ```
///
/// [`Authorship`]: crate::Authorship
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct IptcCore {
    pub(crate) title: Option<LanguageAlternative>,
    pub(crate) description: Option<LanguageAlternative>,
    pub(crate) keywords: Vec<String>,
    pub(crate) creators: Vec<String>,
    pub(crate) copyright_notice: Option<LanguageAlternative>,
    pub(crate) creator_contact_info: Option<CreatorContactInfo>,
    pub(crate) creator_job_title: Option<String>,
    pub(crate) credit_line: Option<String>,
    pub(crate) date_created: Option<DateTime>,
    pub(crate) description_writer: Option<String>,
    pub(crate) headline: Option<String>,
    pub(crate) instructions: Option<String>,
    pub(crate) intellectual_genre: Option<String>,
    pub(crate) job_id: Option<String>,
    pub(crate) rights_usage_terms: Option<LanguageAlternative>,
    pub(crate) scene_codes: Vec<String>,
    pub(crate) source: Option<String>,
    pub(crate) subject_codes: Vec<String>,
    pub(crate) sublocation: Option<String>,
    pub(crate) city: Option<String>,
    pub(crate) province_or_state: Option<String>,
    pub(crate) country: Option<String>,
    pub(crate) country_code: Option<String>,
    pub(crate) alt_text: Option<LanguageAlternative>,
    pub(crate) extended_description: Option<LanguageAlternative>,
}

/// The record with no value, which a packet or a block without IPTC Core
/// values gives by reference.
pub(crate) static EMPTY: IptcCore = IptcCore {
    title: None,
    description: None,
    keywords: Vec::new(),
    creators: Vec::new(),
    copyright_notice: None,
    creator_contact_info: None,
    creator_job_title: None,
    credit_line: None,
    date_created: None,
    description_writer: None,
    headline: None,
    instructions: None,
    intellectual_genre: None,
    job_id: None,
    rights_usage_terms: None,
    scene_codes: Vec::new(),
    source: None,
    subject_codes: Vec::new(),
    sublocation: None,
    city: None,
    province_or_state: None,
    country: None,
    country_code: None,
    alt_text: None,
    extended_description: None,
};

impl IptcCore {
    /// The picture's title, a short name for it: XMP's `dc:title`, a
    /// language alternative. In IIM, dataset 2:05, Object Name.
    ///
    /// `None` when the packet holds no `dc:title`, or when no text is
    /// left of it: [`LanguageAlternative`] says which items count.
    #[must_use]
    pub fn title(&self) -> Option<&LanguageAlternative> {
        self.title.as_ref()
    }

    /// What the picture shows, a caption: XMP's `dc:description`, a
    /// language alternative. In IIM, dataset 2:120, Caption/Abstract.
    ///
    /// `None` when the packet holds no `dc:description`, or when no text
    /// is left of it, as when an editor writes a blank caption.
    #[must_use]
    pub fn description(&self) -> Option<&LanguageAlternative> {
        self.description.as_ref()
    }

    /// The keywords, in the packet's or the block's order: XMP's
    /// `dc:subject`, an unordered array of texts. In IIM, dataset 2:25,
    /// once per keyword.
    ///
    /// An ordered array is read as well, and a single text is a list of
    /// one. An item that is not text, or is empty, is left out. Empty
    /// when:
    ///
    /// - the packet holds no `dc:subject`;
    /// - its value is an alternative array, a structure or a URI;
    /// - no text is left of it.
    #[must_use]
    pub fn keywords(&self) -> &[String] {
        &self.keywords
    }

    /// The people or organizations who made the picture, in order: XMP's
    /// `dc:creator`, an ordered array of names. In IIM, dataset 2:80,
    /// By-line, once per creator.
    ///
    /// Empty in the cases [`keywords`](Self::keywords) lists.
    ///
    /// Exif's Artist, which [`Authorship::artist`](crate::Authorship::artist)
    /// gives, is one text and stays apart from this list.
    #[must_use]
    pub fn creators(&self) -> &[String] {
        &self.creators
    }

    /// The copyright notice: XMP's `dc:rights`, a language alternative.
    /// In IIM, dataset 2:116, Copyright Notice.
    ///
    /// `None` in the cases [`title`](Self::title) lists. Exif's
    /// Copyright, which
    /// [`Authorship::copyright`](crate::Authorship::copyright) gives,
    /// stays apart.
    #[must_use]
    pub fn copyright_notice(&self) -> Option<&LanguageAlternative> {
        self.copyright_notice.as_ref()
    }

    /// How to reach the creator, the first of
    /// [`creators`](Self::creators): XMP's
    /// `Iptc4xmpCore:CreatorContactInfo`, a structure of eight texts.
    /// IIM has no dataset for it.
    ///
    /// `None` when:
    ///
    /// - the packet holds no such property;
    /// - its value is not a structure;
    /// - none of the eight parts is left once cleaned.
    ///
    /// [`CreatorContactInfo`] says which part is which.
    #[must_use]
    pub fn creator_contact_info(&self) -> Option<&CreatorContactInfo> {
        self.creator_contact_info.as_ref()
    }

    /// The job title of the creator, the first of
    /// [`creators`](Self::creators): XMP's `photoshop:AuthorsPosition`, a
    /// text. In IIM, dataset 2:85, By-line Title.
    #[must_use]
    pub fn creator_job_title(&self) -> Option<&str> {
        self.creator_job_title.as_deref()
    }

    /// How the provider wants to be credited when the picture is
    /// published: XMP's `photoshop:Credit`, a text. In IIM, dataset 2:110,
    /// Credit.
    #[must_use]
    pub fn credit_line(&self) -> Option<&str> {
        self.credit_line.as_deref()
    }

    /// When the picture was created, which may differ from when the file
    /// was, as for a scan of an old print: XMP's `photoshop:DateCreated`,
    /// an XMP date. In IIM, datasets 2:55, Date Created, and 2:60, Time
    /// Created, both needed: `CCYYMMDD` and `HHMMSS`, with `+HHMM` or
    /// `-HHMM` for the offset or none.
    ///
    /// The date and the time are as written, to the second, with white
    /// space at either end dropped. A fraction of
    /// a second gives the [`DateTime`]'s subseconds, with its digits, up
    /// to nine; `Z` gives an offset of zero, and `+hh:mm` or `-hh:mm`
    /// that offset. A time written without an offset has none.
    ///
    /// `None` when:
    ///
    /// - the packet holds no `photoshop:DateCreated`, or its value is not
    ///   simple text;
    /// - the date is truncated, as XMP allows: a year alone, a year and a
    ///   month, a date alone, or a time to the minute. No measured file
    ///   holds one;
    /// - the text is in any other form, such as one with a space in place
    ///   of the `T`, or names a date or time that does not exist, or an
    ///   offset more than 14 hours from UTC.
    #[must_use]
    pub fn date_created(&self) -> Option<DateTime> {
        self.date_created
    }

    /// Who wrote or edited the description: XMP's
    /// `photoshop:CaptionWriter`, a text. In IIM, dataset 2:122,
    /// Writer/Editor.
    #[must_use]
    pub fn description_writer(&self) -> Option<&str> {
        self.description_writer.as_deref()
    }

    /// A short summary of what the picture shows, a publishable entry:
    /// XMP's `photoshop:Headline`, a text. In IIM, dataset 2:105,
    /// Headline.
    #[must_use]
    pub fn headline(&self) -> Option<&str> {
        self.headline.as_deref()
    }

    /// Instructions for the picture's use, such as an embargo: XMP's
    /// `photoshop:Instructions`, a text. In IIM, dataset 2:40, Special
    /// Instructions.
    #[must_use]
    pub fn instructions(&self) -> Option<&str> {
        self.instructions.as_deref()
    }

    /// The picture's nature or genre, such as a profile or an interview,
    /// as a code or a text: XMP's `Iptc4xmpCore:IntellectualGenre`, a
    /// text. In IIM, dataset 2:04, Object Attribute Reference, whose name
    /// after a number and a colon is the genre: `000:Actuality` gives
    /// `Actuality`. A reference with no colon, or with nothing after it,
    /// gives `None`.
    #[must_use]
    pub fn intellectual_genre(&self) -> Option<&str> {
        self.intellectual_genre.as_deref()
    }

    /// An identifier of the job the picture was made for: XMP's
    /// `photoshop:TransmissionReference`, a text. In IIM, dataset 2:103,
    /// Original Transmission Reference.
    #[must_use]
    pub fn job_id(&self) -> Option<&str> {
        self.job_id.as_deref()
    }

    /// The terms under which the picture may be used: XMP's
    /// `xmpRights:UsageTerms`, a language alternative. IIM has no dataset
    /// for it.
    ///
    /// `None` in the cases [`title`](Self::title) lists.
    #[must_use]
    pub fn rights_usage_terms(&self) -> Option<&LanguageAlternative> {
        self.rights_usage_terms.as_ref()
    }

    /// The scene the picture shows, as codes of the IPTC Scene
    /// vocabulary, such as `011100`: XMP's `Iptc4xmpCore:Scene`, an
    /// unordered array of texts. IIM has no dataset for it.
    ///
    /// Empty in the cases [`keywords`](Self::keywords) lists.
    #[must_use]
    pub fn scene_codes(&self) -> &[String] {
        &self.scene_codes
    }

    /// Who holds the original of the picture, or supplied it: XMP's
    /// `photoshop:Source`, a text. In IIM, dataset 2:115, Source.
    #[must_use]
    pub fn source(&self) -> Option<&str> {
        self.source.as_deref()
    }

    /// The picture's subject, as codes of the IPTC Subject NewsCodes:
    /// XMP's `Iptc4xmpCore:SubjectCode`, an unordered array of texts. In
    /// IIM, dataset 2:12, Subject Reference, once per code, whose field
    /// after the first colon is the code: `IPTC:01002003` gives
    /// `01002003`. A reference with no colon, or with no code after it, is
    /// left out.
    ///
    /// Empty in the cases [`keywords`](Self::keywords) lists.
    #[must_use]
    pub fn subject_codes(&self) -> &[String] {
        &self.subject_codes
    }

    /// The place within the city that the picture shows, such as a
    /// district or a building: XMP's `Iptc4xmpCore:Location`, a text. In
    /// IIM, dataset 2:92, Sub-location.
    #[must_use]
    pub fn sublocation(&self) -> Option<&str> {
        self.sublocation.as_deref()
    }

    /// The city the picture shows: XMP's `photoshop:City`, a text. In IIM,
    /// dataset 2:90, City.
    #[must_use]
    pub fn city(&self) -> Option<&str> {
        self.city.as_deref()
    }

    /// The province or state the picture shows: XMP's `photoshop:State`,
    /// a text. In IIM, dataset 2:95, Province/State.
    #[must_use]
    pub fn province_or_state(&self) -> Option<&str> {
        self.province_or_state.as_deref()
    }

    /// The country the picture shows, by its name: XMP's
    /// `photoshop:Country`, a text. In IIM, dataset 2:101,
    /// Country/Primary Location Name.
    #[must_use]
    pub fn country(&self) -> Option<&str> {
        self.country.as_deref()
    }

    /// The country the picture shows, by its ISO 3166 code, as written:
    /// XMP's `Iptc4xmpCore:CountryCode`, a text. In IIM, dataset 2:100,
    /// Country/Primary Location Code.
    #[must_use]
    pub fn country_code(&self) -> Option<&str> {
        self.country_code.as_deref()
    }

    /// A short text that stands for the picture for someone who cannot
    /// see it: XMP's `Iptc4xmpCore:AltTextAccessibility`, a language
    /// alternative. IIM has no dataset for it.
    ///
    /// `None` in the cases [`title`](Self::title) lists.
    #[must_use]
    pub fn alt_text(&self) -> Option<&LanguageAlternative> {
        self.alt_text.as_ref()
    }

    /// A longer description of the picture for someone who cannot see
    /// it, beyond its [`alt_text`](Self::alt_text): XMP's
    /// `Iptc4xmpCore:ExtDescrAccessibility`, a language alternative. IIM
    /// has no dataset for it.
    ///
    /// `None` in the cases [`title`](Self::title) lists.
    #[must_use]
    pub fn extended_description(&self) -> Option<&LanguageAlternative> {
        self.extended_description.as_ref()
    }

    /// Sets the title that [`title`](Self::title) gives.
    #[must_use]
    pub fn with_title(mut self, title: impl Into<LanguageAlternative>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the description that [`description`](Self::description)
    /// gives.
    #[must_use]
    pub fn with_description(mut self, description: impl Into<LanguageAlternative>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the keywords that [`keywords`](Self::keywords) gives, in the
    /// order given.
    #[must_use]
    pub fn with_keywords(mut self, keywords: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.keywords = strings(keywords);
        self
    }

    /// Sets the creators that [`creators`](Self::creators) gives, in the
    /// order given.
    #[must_use]
    pub fn with_creators(mut self, creators: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.creators = strings(creators);
        self
    }

    /// Sets the copyright notice that
    /// [`copyright_notice`](Self::copyright_notice) gives.
    #[must_use]
    pub fn with_copyright_notice(mut self, notice: impl Into<LanguageAlternative>) -> Self {
        self.copyright_notice = Some(notice.into());
        self
    }

    /// Sets the contact info that
    /// [`creator_contact_info`](Self::creator_contact_info) gives.
    #[must_use]
    pub fn with_creator_contact_info(mut self, info: CreatorContactInfo) -> Self {
        self.creator_contact_info = Some(info);
        self
    }

    /// Sets the job title that
    /// [`creator_job_title`](Self::creator_job_title) gives.
    #[must_use]
    pub fn with_creator_job_title(mut self, title: impl Into<String>) -> Self {
        self.creator_job_title = Some(title.into());
        self
    }

    /// Sets the credit line that [`credit_line`](Self::credit_line)
    /// gives.
    #[must_use]
    pub fn with_credit_line(mut self, credit: impl Into<String>) -> Self {
        self.credit_line = Some(credit.into());
        self
    }

    /// Sets the time that [`date_created`](Self::date_created) gives.
    #[must_use]
    pub fn with_date_created(mut self, time: DateTime) -> Self {
        self.date_created = Some(time);
        self
    }

    /// Sets the description writer that
    /// [`description_writer`](Self::description_writer) gives.
    #[must_use]
    pub fn with_description_writer(mut self, writer: impl Into<String>) -> Self {
        self.description_writer = Some(writer.into());
        self
    }

    /// Sets the headline that [`headline`](Self::headline) gives.
    #[must_use]
    pub fn with_headline(mut self, headline: impl Into<String>) -> Self {
        self.headline = Some(headline.into());
        self
    }

    /// Sets the instructions that [`instructions`](Self::instructions)
    /// gives.
    #[must_use]
    pub fn with_instructions(mut self, instructions: impl Into<String>) -> Self {
        self.instructions = Some(instructions.into());
        self
    }

    /// Sets the genre that
    /// [`intellectual_genre`](Self::intellectual_genre) gives.
    #[must_use]
    pub fn with_intellectual_genre(mut self, genre: impl Into<String>) -> Self {
        self.intellectual_genre = Some(genre.into());
        self
    }

    /// Sets the job identifier that [`job_id`](Self::job_id) gives.
    #[must_use]
    pub fn with_job_id(mut self, id: impl Into<String>) -> Self {
        self.job_id = Some(id.into());
        self
    }

    /// Sets the terms that
    /// [`rights_usage_terms`](Self::rights_usage_terms) gives.
    #[must_use]
    pub fn with_rights_usage_terms(mut self, terms: impl Into<LanguageAlternative>) -> Self {
        self.rights_usage_terms = Some(terms.into());
        self
    }

    /// Sets the codes that [`scene_codes`](Self::scene_codes) gives, in
    /// the order given.
    #[must_use]
    pub fn with_scene_codes(mut self, codes: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.scene_codes = strings(codes);
        self
    }

    /// Sets the source that [`source`](Self::source) gives.
    #[must_use]
    pub fn with_source(mut self, source: impl Into<String>) -> Self {
        self.source = Some(source.into());
        self
    }

    /// Sets the codes that [`subject_codes`](Self::subject_codes) gives,
    /// in the order given.
    #[must_use]
    pub fn with_subject_codes(
        mut self,
        codes: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.subject_codes = strings(codes);
        self
    }

    /// Sets the sublocation that [`sublocation`](Self::sublocation)
    /// gives.
    #[must_use]
    pub fn with_sublocation(mut self, sublocation: impl Into<String>) -> Self {
        self.sublocation = Some(sublocation.into());
        self
    }

    /// Sets the city that [`city`](Self::city) gives.
    #[must_use]
    pub fn with_city(mut self, city: impl Into<String>) -> Self {
        self.city = Some(city.into());
        self
    }

    /// Sets the province or state that
    /// [`province_or_state`](Self::province_or_state) gives.
    #[must_use]
    pub fn with_province_or_state(mut self, province: impl Into<String>) -> Self {
        self.province_or_state = Some(province.into());
        self
    }

    /// Sets the country that [`country`](Self::country) gives.
    #[must_use]
    pub fn with_country(mut self, country: impl Into<String>) -> Self {
        self.country = Some(country.into());
        self
    }

    /// Sets the country code that [`country_code`](Self::country_code)
    /// gives.
    #[must_use]
    pub fn with_country_code(mut self, code: impl Into<String>) -> Self {
        self.country_code = Some(code.into());
        self
    }

    /// Sets the text that [`alt_text`](Self::alt_text) gives.
    #[must_use]
    pub fn with_alt_text(mut self, text: impl Into<LanguageAlternative>) -> Self {
        self.alt_text = Some(text.into());
        self
    }

    /// Sets the text that
    /// [`extended_description`](Self::extended_description) gives.
    #[must_use]
    pub fn with_extended_description(mut self, text: impl Into<LanguageAlternative>) -> Self {
        self.extended_description = Some(text.into());
        self
    }
}

/// How to reach the creator of a picture: the IPTC's Contact Information
/// structure (IPTC Photo Metadata Standard 2025.1, §8.1), as
/// [`IptcCore::creator_contact_info`] gives it.
///
/// Each part is one text, as recorded, from one field of the structure,
/// in the IPTC Core namespace. The standard lets a part hold several
/// addresses, numbers or URLs, and leaves how they are separated to the
/// program that shows them, so raw-files does not split them. Each text
/// is cleaned as every text of the metadata is. A part is `None` when:
///
/// - the structure has no such field;
/// - the field is not simple text;
/// - nothing is left once it is cleaned.
///
/// A structure may be written in any of XMP Part 1's three forms: an
/// `rdf:Description` inside the property, `rdf:parseType="Resource"`, or
/// its fields as attributes of the property. All three give the same
/// value.
///
/// `CreatorContactInfo::default()` holds no part. A caller's tests set
/// the parts they need with the `with_…` methods.
///
/// # Examples
///
/// ```
/// use raw_files::{CreatorContactInfo, IptcCore};
///
/// let contact = CreatorContactInfo::default()
///     .with_city("Giverny")
///     .with_country("France")
///     .with_web_url("https://example.com/");
/// let iptc = IptcCore::default().with_creator_contact_info(contact);
/// let contact = iptc.creator_contact_info();
/// assert_eq!(contact.and_then(|contact| contact.city()), Some("Giverny"));
/// assert_eq!(contact.and_then(|contact| contact.email()), None);
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct CreatorContactInfo {
    pub(crate) address: Option<String>,
    pub(crate) city: Option<String>,
    pub(crate) province_or_state: Option<String>,
    pub(crate) postal_code: Option<String>,
    pub(crate) country: Option<String>,
    pub(crate) phone: Option<String>,
    pub(crate) email: Option<String>,
    pub(crate) web_url: Option<String>,
}

impl CreatorContactInfo {
    /// The street address, possibly on several lines: the field
    /// `CiAdrExtadr`.
    #[must_use]
    pub fn address(&self) -> Option<&str> {
        self.address.as_deref()
    }

    /// The city: the field `CiAdrCity`.
    #[must_use]
    pub fn city(&self) -> Option<&str> {
        self.city.as_deref()
    }

    /// The province or state, which the standard calls the region: the
    /// field `CiAdrRegion`.
    #[must_use]
    pub fn province_or_state(&self) -> Option<&str> {
        self.province_or_state.as_deref()
    }

    /// The postal code: the field `CiAdrPcode`.
    #[must_use]
    pub fn postal_code(&self) -> Option<&str> {
        self.postal_code.as_deref()
    }

    /// The country, by its name: the field `CiAdrCtry`.
    #[must_use]
    pub fn country(&self) -> Option<&str> {
        self.country.as_deref()
    }

    /// The phone number, or numbers: the field `CiTelWork`.
    #[must_use]
    pub fn phone(&self) -> Option<&str> {
        self.phone.as_deref()
    }

    /// The email address, or addresses: the field `CiEmailWork`.
    #[must_use]
    pub fn email(&self) -> Option<&str> {
        self.email.as_deref()
    }

    /// The web address, or addresses: the field `CiUrlWork`.
    #[must_use]
    pub fn web_url(&self) -> Option<&str> {
        self.web_url.as_deref()
    }

    /// Sets the address that [`address`](Self::address) gives.
    #[must_use]
    pub fn with_address(mut self, address: impl Into<String>) -> Self {
        self.address = Some(address.into());
        self
    }

    /// Sets the city that [`city`](Self::city) gives.
    #[must_use]
    pub fn with_city(mut self, city: impl Into<String>) -> Self {
        self.city = Some(city.into());
        self
    }

    /// Sets the province or state that
    /// [`province_or_state`](Self::province_or_state) gives.
    #[must_use]
    pub fn with_province_or_state(mut self, province: impl Into<String>) -> Self {
        self.province_or_state = Some(province.into());
        self
    }

    /// Sets the postal code that [`postal_code`](Self::postal_code)
    /// gives.
    #[must_use]
    pub fn with_postal_code(mut self, code: impl Into<String>) -> Self {
        self.postal_code = Some(code.into());
        self
    }

    /// Sets the country that [`country`](Self::country) gives.
    #[must_use]
    pub fn with_country(mut self, country: impl Into<String>) -> Self {
        self.country = Some(country.into());
        self
    }

    /// Sets the phone number that [`phone`](Self::phone) gives.
    #[must_use]
    pub fn with_phone(mut self, phone: impl Into<String>) -> Self {
        self.phone = Some(phone.into());
        self
    }

    /// Sets the email address that [`email`](Self::email) gives.
    #[must_use]
    pub fn with_email(mut self, email: impl Into<String>) -> Self {
        self.email = Some(email.into());
        self
    }

    /// Sets the web address that [`web_url`](Self::web_url) gives.
    #[must_use]
    pub fn with_web_url(mut self, url: impl Into<String>) -> Self {
        self.web_url = Some(url.into());
        self
    }
}

/// Each of `items` as a `String`, in order.
fn strings(items: impl IntoIterator<Item = impl Into<String>>) -> Vec<String> {
    items.into_iter().map(Into::into).collect()
}

/// A text in one or more languages: an XMP language alternative, an
/// alternative array whose items each carry a language (XMP Part 1,
/// §8.2.2.4).
///
/// Each item is a language tag, such as `en-US`, with its text, in the
/// packet's order. The tag `x-default` marks the text to show when no
/// language is asked for. XMP asks a writer to put it first, but the
/// items keep the order they were written or added in, so it may not be
/// first.
/// [`default_text`](Self::default_text) gives it, and
/// [`text`](Self::text) the text of one language. Language tags are
/// kept as written and compared without regard to case, as XMP Part 1
/// (§6.4) says, so `text("FR")` finds the item written `fr`.
///
/// A language alternative is never empty. The reader leaves out an item
/// that is not simple text, has no language, or has no text left once it
/// is cleaned, and the first of two items of one language stands. An item
/// with no language of its own takes the array's, where the property sets
/// one, as XML's `xml:lang` is inherited; an empty language counts as
/// none. A property given as one simple text is read as one item, of its
/// own language where it has one, else `x-default`.
///
/// It has no text form: it holds several texts, and no one of them is
/// the value. [`default_text`](Self::default_text) is the text to show.
///
/// # Examples
///
/// ```
/// use raw_files::LanguageAlternative;
///
/// let title = LanguageAlternative::new("Impression, Sunrise")
///     .with_text("fr", "Impression, soleil levant");
/// assert_eq!(title.default_text(), "Impression, Sunrise");
/// assert_eq!(title.text("FR"), Some("Impression, soleil levant"));
/// assert_eq!(title.text("de"), None);
/// for (language, text) in &title {
///     println!("{language}: {text}");
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LanguageAlternative {
    /// Never empty: each language with its text, in order.
    items: Vec<(String, String)>,
}

/// The language tag of the default item.
const DEFAULT_LANGUAGE: &str = "x-default";

impl LanguageAlternative {
    /// One text, in the default language `x-default`. Add other
    /// languages with [`with_text`](Self::with_text). A text converts into
    /// the same value with `From`, so a setter of [`IptcCore`] takes one as
    /// it is.
    #[must_use]
    pub fn new(default: impl Into<String>) -> Self {
        Self {
            items: vec![(DEFAULT_LANGUAGE.to_owned(), default.into())],
        }
    }

    /// The language alternative of `items`, each a language and its text,
    /// in order; `None` when there is none. The first of two items whose
    /// languages differ only by case stands.
    pub(crate) fn from_items(items: impl IntoIterator<Item = (String, String)>) -> Option<Self> {
        let mut kept: Vec<(String, String)> = Vec::new();
        for (language, text) in items {
            if position(&kept, &language).is_none() {
                kept.push((language, text));
            }
        }
        (!kept.is_empty()).then_some(Self { items: kept })
    }

    /// Sets the text of `language`, in place of the text of a language
    /// that differs from it at most by case, which keeps its position and
    /// takes the tag as now written; else after the others. `x-default`
    /// replaces the default text.
    #[must_use]
    pub fn with_text(mut self, language: impl Into<String>, text: impl Into<String>) -> Self {
        let language = language.into();
        let text = text.into();
        match position(&self.items, &language) {
            Some(index) => {
                if let Some(item) = self.items.get_mut(index) {
                    *item = (language, text);
                }
            }
            None => self.items.push((language, text)),
        }
        self
    }

    /// The text to show when no language is asked for: the item of
    /// `x-default`, else the first, as XMP Part 1 (§8.2.2.4) says.
    #[must_use]
    pub fn default_text(&self) -> &str {
        self.text(DEFAULT_LANGUAGE)
            .or_else(|| self.items.first().map(|(_, text)| text.as_str()))
            .unwrap_or_default()
    }

    /// The text of `language`, compared without regard to case: `None`
    /// when no item has that language. It does not fall back to a
    /// related language: `en` does not find `en-US`.
    #[must_use]
    pub fn text(&self, language: &str) -> Option<&str> {
        let index = position(&self.items, language)?;
        self.items.get(index).map(|(_, text)| text.as_str())
    }

    /// Each language with its text, in the packet's order.
    pub fn iter(&self) -> LanguageAlternativeIter<'_> {
        LanguageAlternativeIter {
            items: self.items.iter(),
        }
    }
}

/// The text in the default language, as [`LanguageAlternative::new`] gives
/// it.
impl From<&str> for LanguageAlternative {
    fn from(text: &str) -> Self {
        Self::new(text)
    }
}

/// The text in the default language, as [`LanguageAlternative::new`] gives
/// it.
impl From<String> for LanguageAlternative {
    fn from(text: String) -> Self {
        Self::new(text)
    }
}

impl<'a> IntoIterator for &'a LanguageAlternative {
    type Item = (&'a str, &'a str);
    type IntoIter = LanguageAlternativeIter<'a>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// Where in `items` the item of `language` is, compared without regard to
/// case.
fn position(items: &[(String, String)], language: &str) -> Option<usize> {
    items
        .iter()
        .position(|(tag, _)| tag.eq_ignore_ascii_case(language))
}

/// An iterator over the languages and texts of a [`LanguageAlternative`],
/// in order, which [`LanguageAlternative::iter`] gives. Each item is a
/// language tag and its text.
///
/// # Examples
///
/// ```
/// use raw_files::LanguageAlternative;
///
/// let title = LanguageAlternative::new("Sunrise").with_text("fr", "Lever du soleil");
/// assert_eq!(title.iter().next_back(), Some(("fr", "Lever du soleil")));
/// ```
#[derive(Clone, Debug)]
#[must_use = "an iterator does nothing until it is advanced"]
pub struct LanguageAlternativeIter<'a> {
    items: std::slice::Iter<'a, (String, String)>,
}

impl<'a> Iterator for LanguageAlternativeIter<'a> {
    type Item = (&'a str, &'a str);

    fn next(&mut self) -> Option<Self::Item> {
        self.items
            .next()
            .map(|(language, text)| (language.as_str(), text.as_str()))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.items.size_hint()
    }
}

impl DoubleEndedIterator for LanguageAlternativeIter<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.items
            .next_back()
            .map(|(language, text)| (language.as_str(), text.as_str()))
    }
}

impl ExactSizeIterator for LanguageAlternativeIter<'_> {}

impl FusedIterator for LanguageAlternativeIter<'_> {}

#[cfg(test)]
mod tests;
