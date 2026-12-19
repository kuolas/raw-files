// SPDX-License-Identifier: GPL-3.0-or-later

//! XMP: the properties a program adds to a picture, in XMP Part 1's data
//! model.
//!
//! XMP, the Extensible Metadata Platform, is XML. A packet of it lies
//! inside a file, or in a sidecar file beside it. Editors write ratings,
//! keywords, titles and who made the picture there; cameras write a few
//! values of their own. XMP Part 1, which is ISO 16684-1, defines the
//! data model, and this module gives it as types:
//!
//! - [`Xmp`]: every property of one packet, in the packet's order.
//! - [`XmpProperty`]: one property, a structure's field or a qualifier, a
//!   value under a name. The name is a namespace URI and a local name,
//!   never the prefix the packet writes.
//! - [`XmpValue`]: a value, in one of the [`XmpForm`]s, with its
//!   qualifiers, such as its language.
//! - [`XmpForm`]: simple text, a URI, a structure of named fields, or an
//!   array of items of one [`XmpArrayKind`].
//!
//! [`namespaces`](crate::namespaces) gives the URIs of the namespaces of
//! the rating, the label, IPTC Core and two qualifiers, so that a lookup
//! says what it looks for.
//!
//! Every value can be built without a packet, for a caller's tests, as
//! every record of raw-files can.
//!
//! What reads a packet is in this module's folder, in the order a packet
//! goes through it:
//!
//! - [`xml`] reads the XML into a tree;
//! - [`rdf`] reads the tree's properties;
//! - [`iptc_core`] reads the IPTC Core values from them, and [`rating`]
//!   the rating.

mod iptc_core;
pub(crate) mod rating;
mod rdf;
mod xml;

use std::fmt;
use std::io::Read;
use std::path::Path;

use crate::error::{Error, Result};
use crate::iptc_core::{self as iptc, IptcCore};
use crate::limits::Limits;
use crate::text::clean;
use rating::Rating;

/// Every property of an XMP packet, in XMP Part 1's data model.
///
/// A property is named by its namespace URI and its local name, never by
/// the prefix the packet writes. Where both prefixes are bound to
/// [`namespaces::DC`](crate::namespaces::DC), `dc:subject` and
/// `x:subject` are one property. [`property`](Self::property) looks one
/// up by the two. [`iter`](Self::iter) gives every one, in the packet's
/// order, as [`Entries`](crate::Entries) gives a file's entries.
///
/// XMP Part 1 allows a property's name once in a packet. Where a packet
/// repeats one, the first stands, and the later ones are left out.
///
/// `Xmp` has no order and no text form: properties have no order but the
/// packet's, and a tree of values has no one way to print. It is equal to
/// another when both hold the same properties in the same order, each
/// value as recorded, and the same [`toolkit`](Self::toolkit) and
/// [`about`](Self::about).
///
/// `Xmp::default()` is an empty packet. A caller's tests start from it
/// and add properties with [`with_property`](Self::with_property), each
/// replacing one of the same name. `Xmp` has no `FromIterator` or
/// `Extend`: it is a record, built as every record of raw-files is, and a
/// repeated name would need a rule of its own, where the reader keeps the
/// first and `with_property` replaces.
///
/// # Examples
///
/// Build a packet and look up its values:
///
/// ```
/// use raw_files::{Xmp, XmpArrayKind, XmpValue, namespaces};
///
/// let title = XmpValue::array(
///     XmpArrayKind::Alternative,
///     [XmpValue::simple("Impression, soleil levant").with_language("x-default")],
/// );
/// let xmp = Xmp::default()
///     .with_toolkit("XMP Core 6.0.0")
///     .with_property(namespaces::XMP, "Rating", "5")
///     .with_property(namespaces::DC, "title", title);
/// assert_eq!(xmp.len(), 2);
/// assert_eq!(xmp.toolkit(), Some("XMP Core 6.0.0"));
/// let rating = xmp.property(namespaces::XMP, "Rating");
/// assert_eq!(rating.and_then(|value| value.text()), Some("5"));
/// for property in &xmp {
///     println!("{} {}", property.namespace(), property.name());
/// }
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Xmp {
    properties: Vec<XmpProperty>,
    toolkit: Option<String>,
    about: Option<String>,
    /// The IPTC Core values of `properties`, read from them whenever they
    /// change, so that the two never disagree; `None` when there is none,
    /// so that a packet without them stays small.
    iptc_core: Option<Box<IptcCore>>,
}

impl Xmp {
    /// The packet of `properties`, written by `toolkit` and describing
    /// `about`, with its IPTC Core values read from the properties.
    fn assembled(
        properties: Vec<XmpProperty>,
        toolkit: Option<String>,
        about: Option<String>,
    ) -> Xmp {
        let mut xmp = Xmp {
            properties,
            toolkit,
            about,
            iptc_core: None,
        };
        xmp.read_iptc_core();
        xmp
    }

    /// Reads the IPTC Core values of the properties again.
    fn read_iptc_core(&mut self) {
        let read = iptc_core::read(&self.properties);
        self.iptc_core = (read != iptc::EMPTY).then(|| Box::new(read));
    }

    /// Reads the XMP sidecar file at `path`, with the default [`Limits`].
    ///
    /// A sidecar is an XMP file beside a picture, which an editor writes
    /// instead of changing the picture. raw-files never looks for one:
    /// opening a camera file reads that file alone, and the caller names
    /// the sidecar. Tools name it in one of two ways, after the picture
    /// `DSC_0001.NEF`:
    ///
    /// - `DSC_0001.xmp`, the picture's name with `.xmp` in place of its
    ///   extension, as XMP Part 3 says and Lightroom writes;
    /// - `DSC_0001.NEF.xmp`, the picture's whole name and `.xmp`, as
    ///   darktable writes.
    ///
    /// A caller that finds both, or a sidecar and the packet inside the
    /// picture, chooses between them: raw-files decides nothing.
    ///
    /// At most [`Limits::max_value_bytes`] are read, 1 MiB by default,
    /// well above the 8,088 bytes of the largest sidecar measured.
    /// [`Options::open_xmp`](crate::Options::open_xmp) opens a sidecar
    /// under other limits.
    ///
    /// # Errors
    ///
    /// - [`Io`](crate::ErrorKind::Io) when the file cannot be opened or
    ///   read.
    /// - [`LimitExceeded`](crate::ErrorKind::LimitExceeded) when the file
    ///   is longer than [`Limits::max_value_bytes`]. The error's
    ///   [`offset`](crate::Error::offset) is the limit itself, the place
    ///   of the first byte too many.
    /// - Otherwise as for [`from_bytes`](Self::from_bytes).
    ///
    /// # Examples
    ///
    /// Read the sidecar of a picture under either name, and say its
    /// rating:
    ///
    /// ```no_run
    /// use std::path::{Path, PathBuf};
    ///
    /// use raw_files::{Xmp, namespaces};
    ///
    /// /// The two names tools give the sidecar of `picture`: darktable's,
    /// /// then XMP Part 3's.
    /// fn sidecar_names(picture: &Path) -> [PathBuf; 2] {
    ///     let mut darktable = picture.as_os_str().to_owned();
    ///     darktable.push(".xmp");
    ///     [PathBuf::from(darktable), picture.with_extension("xmp")]
    /// }
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let picture = Path::new("DSC_0001.NEF");
    /// // This caller prefers darktable's sidecar where both exist.
    /// if let Some(path) = sidecar_names(picture).iter().find(|path| path.is_file()) {
    ///     let xmp = Xmp::open(path)?;
    ///     if let Some(rating) = xmp.property(namespaces::XMP, "Rating").and_then(|v| v.text()) {
    ///         println!("{}: rated {rating}", path.display());
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[doc(alias = "sidecar")]
    pub fn open(path: impl AsRef<Path>) -> Result<Xmp> {
        Self::read_from(std::fs::File::open(path)?, &Limits::default())
    }

    /// Reads an XMP packet, or a sidecar file's whole text, from `bytes`,
    /// with the default [`Limits`].
    ///
    /// `bytes` are XML in UTF-8. The packet wrapper and an XML
    /// declaration may come with it, as cameras and editors write them,
    /// and NUL bytes after the end are ignored. The properties are read
    /// from the first
    /// `rdf:RDF` element, inside an `x:xmpmeta` element or not.
    ///
    /// Damage has two reaches. XML that is not well-formed costs the
    /// whole packet, and this fails. A property whose RDF breaks XMP Part
    /// 1, §7, costs that property alone: it is left out, and the others
    /// stand. A top-level `rdf:Description` that breaks §7.4 itself, with
    /// text of its own, an `xml:lang` or an RDF attribute other than
    /// `rdf:about` and `rdf:type`, costs every property it holds.
    ///
    /// # Errors
    ///
    /// - [`Malformed`](crate::ErrorKind::Malformed) when `bytes` are not
    ///   well-formed XML in UTF-8, or hold no `rdf:RDF` element. The
    ///   message names what was found, and the error's
    ///   [`offset`](crate::Error::offset) where in `bytes` it starts.
    /// - [`LimitExceeded`](crate::ErrorKind::LimitExceeded) when the XML
    ///   nests deeper than [`Limits::max_xml_depth`], or the packet gives
    ///   more values than [`Limits::max_xmp_values`]. The error's
    ///   [`offset`](crate::Error::offset) is where in `bytes` an element's
    ///   start tag begins. That element is the first to nest too deep, or
    ///   the one that gives the first value too many. An array or a
    ///   structure is a value too, counted after its items or fields, at
    ///   the element that holds it.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::{Xmp, namespaces};
    ///
    /// let packet = br#"<x:xmpmeta xmlns:x="adobe:ns:meta/" x:xmptk="XMP Core 6.0.0">
    ///   <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
    ///     <rdf:Description rdf:about="" xmlns:xmp="http://ns.adobe.com/xap/1.0/"
    ///         xmp:Rating="3">
    ///       <xmp:Label>Red</xmp:Label>
    ///     </rdf:Description>
    ///   </rdf:RDF>
    /// </x:xmpmeta>"#;
    /// let xmp = Xmp::from_bytes(packet)?;
    /// assert_eq!(xmp.toolkit(), Some("XMP Core 6.0.0"));
    /// let rating = xmp.property(namespaces::XMP, "Rating");
    /// assert_eq!(rating.and_then(|value| value.text()), Some("3"));
    /// let label = xmp.property(namespaces::XMP, "Label");
    /// assert_eq!(label.and_then(|value| value.text()), Some("Red"));
    /// # Ok::<(), raw_files::Error>(())
    /// ```
    #[doc(alias = "sidecar")]
    pub fn from_bytes(bytes: &[u8]) -> Result<Xmp> {
        Self::read(bytes, &Limits::default())
    }

    /// Reads an XMP packet, or a sidecar file's whole text, from
    /// `reader`, with the default [`Limits`].
    ///
    /// At most [`Limits::max_value_bytes`] are read, 1 MiB by default.
    /// [`open`](Self::open) says how a sidecar is named, and
    /// [`Options::xmp_from_reader`](crate::Options::xmp_from_reader)
    /// reads under other limits. The reader is taken by value; pass
    /// `&mut reader` to keep it.
    ///
    /// # Errors
    ///
    /// - [`Io`](crate::ErrorKind::Io) when `reader` fails.
    /// - [`LimitExceeded`](crate::ErrorKind::LimitExceeded) when `reader`
    ///   gives more than [`Limits::max_value_bytes`]. The error's
    ///   [`offset`](crate::Error::offset) is the limit itself, the place
    ///   of the first byte too many, counted from where `reader` started.
    /// - Otherwise as for [`from_bytes`](Self::from_bytes).
    ///
    /// # Examples
    ///
    /// Read a sidecar that darktable wrote, a whole XML document with no
    /// packet wrapper, and keep the reader:
    ///
    /// ```
    /// use std::io::Cursor;
    ///
    /// use raw_files::{Xmp, namespaces};
    ///
    /// let sidecar = r#"<?xml version="1.0" encoding="UTF-8"?>
    /// <x:xmpmeta xmlns:x="adobe:ns:meta/" x:xmptk="XMP Core 4.4.0-Exiv2">
    ///  <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
    ///   <rdf:Description rdf:about="" xmlns:xmp="http://ns.adobe.com/xap/1.0/"
    ///     xmlns:dc="http://purl.org/dc/elements/1.1/" xmp:Rating="1">
    ///    <dc:subject><rdf:Bag><rdf:li>harbor</rdf:li></rdf:Bag></dc:subject>
    ///   </rdf:Description>
    ///  </rdf:RDF>
    /// </x:xmpmeta>
    /// "#;
    /// let mut reader = Cursor::new(sidecar);
    /// let xmp = Xmp::from_reader(&mut reader)?;
    /// assert_eq!(xmp.toolkit(), Some("XMP Core 4.4.0-Exiv2"));
    /// let subject = xmp.property(namespaces::DC, "subject").map(|v| v.items().len());
    /// assert_eq!(subject, Some(1));
    /// // The reader is still the caller's, at the end of what was read.
    /// assert_eq!(usize::try_from(reader.position()), Ok(sidecar.len()));
    /// # Ok::<(), raw_files::Error>(())
    /// ```
    #[doc(alias = "sidecar")]
    pub fn from_reader(reader: impl Read) -> Result<Xmp> {
        Self::read_from(reader, &Limits::default())
    }

    /// Reads `bytes` under `limits`: the XML, then the RDF walk over it.
    pub(crate) fn read(bytes: &[u8], limits: &Limits) -> Result<Xmp> {
        let document = xml::parse(bytes, limits)?;
        rdf::read(&document, limits)
    }

    /// Reads what `reader` gives under `limits`, refusing more than
    /// [`Limits::max_value_bytes`] before any of it is parsed.
    pub(crate) fn read_from(reader: impl Read, limits: &Limits) -> Result<Xmp> {
        let cap = limits.max_value_bytes();
        let mut bytes = Vec::new();
        reader.take(cap.saturating_add(1)).read_to_end(&mut bytes)?;
        if u64::try_from(bytes.len()).map_or(true, |len| len > cap) {
            return Err(Error::limit(
                "the XMP file is longer than the cap on one value",
                cap,
            ));
        }
        Self::read(&bytes, limits)
    }

    /// Every property, in the packet's order: the order of the elements
    /// that hold them, each `rdf:Description`'s attributes before its
    /// elements.
    pub fn iter(&self) -> std::slice::Iter<'_, XmpProperty> {
        self.properties.iter()
    }

    /// The number of properties. A structure's fields, an array's items
    /// and a value's qualifiers are not counted: they belong to their
    /// property.
    #[must_use]
    pub fn len(&self) -> usize {
        self.properties.len()
    }

    /// Whether the packet holds no property, as the packets of some Nikon
    /// bodies hold none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.properties.is_empty()
    }

    /// The value of the property named `name` in the namespace whose URI
    /// is `namespace`, such as [`namespaces::DC`](crate::namespaces::DC)
    /// and `"subject"`. `None` when the packet holds no such property.
    ///
    /// The two are compared byte for byte, as XMP Part 1 compares names:
    /// a namespace URI with or without its final slash names two
    /// namespaces.
    #[must_use]
    pub fn property(&self, namespace: &str, name: &str) -> Option<&XmpValue> {
        find(&self.properties, namespace, name)
    }

    /// The properties in the namespace whose URI is `namespace`, in the
    /// packet's order; none when the packet holds none of them.
    pub fn in_namespace<'a>(
        &'a self,
        namespace: &'a str,
    ) -> impl Iterator<Item = &'a XmpProperty> + 'a {
        self.properties
            .iter()
            .filter(move |property| property.namespace == namespace)
    }

    /// The toolkit that wrote the packet, as it names itself in the
    /// `x:xmptk` attribute of the `x:xmpmeta` element around the
    /// properties, such as `XMP Core 4.4.0-Exiv2`. `None` when the packet
    /// names none, or names it with an empty text.
    #[must_use]
    pub fn toolkit(&self) -> Option<&str> {
        self.toolkit.as_deref()
    }

    /// The resource the packet describes, from the `rdf:about` attribute
    /// of its `rdf:Description` elements, the first that is not empty.
    /// `None` when every one is empty or missing, as in most packets: the
    /// packet describes the file that holds it.
    #[must_use]
    pub fn about(&self) -> Option<&str> {
        self.about.as_deref()
    }

    /// The rating a photographer gave the picture, from the property
    /// `xmp:Rating` (XMP Part 1, §8.4).
    ///
    /// -1 is [`Rating::Rejected`], 0 [`Rating::Unrated`], and a number
    /// above 0 and at most 5 [`Rating::Stars`], kept as written: `2.5` is
    /// 25/10, `3` is 3/1 and `3.0` is 30/10. The text must be a plain
    /// decimal, digits with or without a point and more digits. White
    /// space at either end, such as the line breaks of a packet written
    /// on several lines, is dropped.
    ///
    /// `None` when:
    ///
    /// - the packet holds no `xmp:Rating`. XMP Part 1 says to read a
    ///   missing rating as 0, which is [`Rating::default`]; a caller that
    ///   wants that writes `rating().unwrap_or_default()`;
    /// - the value is not simple text, or not a plain decimal: an
    ///   exponent, a plus sign, a minus sign on any number but 1, or a
    ///   space inside;
    /// - the number is out of range: below -1, between -1 and 0, or above
    ///   5. The Metadata Working Group advises a reader to clamp such a
    ///   number into range; that is the caller's choice, from the
    ///   property's text;
    /// - the number has more than nine digits after the point, or is too
    ///   long to keep as a [`Rational`](crate::Rational).
    ///
    /// The rating is read from the property, which
    /// [`with_property`](Self::with_property) sets. It comes from this
    /// packet alone. IIM has no rating, and
    /// raw-files merges nothing between a file's packet, a sidecar and
    /// Exif: a caller holding both a sidecar and a file's packet chooses
    /// between their ratings.
    ///
    /// # Examples
    ///
    /// Read the rating a sidecar records:
    ///
    /// ```
    /// use raw_files::{Rating, Xmp};
    ///
    /// let sidecar = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/">
    ///  <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
    ///   <rdf:Description rdf:about="" xmlns:xmp="http://ns.adobe.com/xap/1.0/"
    ///     xmp:Rating="4"/>
    ///  </rdf:RDF>
    /// </x:xmpmeta>"#;
    /// let xmp = Xmp::from_bytes(sidecar.as_bytes())?;
    /// match xmp.rating() {
    ///     Some(Rating::Rejected) => println!("rejected"),
    ///     Some(Rating::Unrated) | None => println!("not rated"),
    ///     Some(Rating::Stars(stars)) => println!("{} stars", stars.to_f64()),
    /// }
    /// assert_eq!(xmp.rating().map(Rating::to_f64), Some(4.0));
    /// # Ok::<(), raw_files::Error>(())
    /// ```
    #[doc(alias = "stars")]
    #[must_use]
    pub fn rating(&self) -> Option<Rating> {
        let text = self
            .property(crate::namespaces::XMP, "Rating")?
            .simple_text()?;
        Rating::from_xmp(text)
    }

    /// The label a photographer gave the picture, from the property
    /// `xmp:Label` (XMP Part 1, §8.4), as written: often a color's name,
    /// such as `Red`, which the editor that wrote it chose.
    ///
    /// The text is cleaned as every text of the metadata is: cut at the
    /// first NUL, with spaces at either end dropped.
    ///
    /// `None` when:
    ///
    /// - the packet holds no `xmp:Label`;
    /// - its value is not simple text;
    /// - nothing is left once it is cleaned.
    ///
    /// The label is read from the property, which
    /// [`with_property`](Self::with_property) sets. It comes from this
    /// packet alone: IIM has none, and nothing is merged with a sidecar or
    /// Exif.
    #[must_use]
    pub fn label(&self) -> Option<&str> {
        clean(
            self.property(crate::namespaces::XMP, "Label")?
                .simple_text()?,
        )
    }

    /// The IPTC Photo Metadata Standard's Core properties this packet
    /// holds: the title, the keywords, the creators and the rest, under
    /// the IPTC's names. Each of [`IptcCore`]'s getters names the property
    /// it reads.
    ///
    /// The values come from this packet alone: they are not merged with
    /// Exif's texts, an IIM block's or a sidecar's. A packet that holds
    /// none of them, as every camera's does, gives an `IptcCore` with no
    /// value.
    ///
    /// The values are read when the packet is, and again whenever
    /// [`with_property`](Self::with_property) sets a property, so they
    /// always agree with the properties.
    ///
    /// # Examples
    ///
    /// The creators and the copyright notice a darktable sidecar records:
    ///
    /// ```
    /// use raw_files::Xmp;
    ///
    /// let sidecar = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/">
    ///  <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
    ///   <rdf:Description rdf:about="" xmlns:dc="http://purl.org/dc/elements/1.1/">
    ///    <dc:creator><rdf:Seq><rdf:li>Claude Monet</rdf:li></rdf:Seq></dc:creator>
    ///    <dc:rights><rdf:Alt>
    ///     <rdf:li xml:lang="x-default">Public domain</rdf:li>
    ///    </rdf:Alt></dc:rights>
    ///   </rdf:Description>
    ///  </rdf:RDF>
    /// </x:xmpmeta>"#;
    /// let xmp = Xmp::from_bytes(sidecar.as_bytes())?;
    /// let iptc = xmp.iptc_core();
    /// assert_eq!(iptc.creators(), ["Claude Monet"]);
    /// let notice = iptc.copyright_notice().map(|notice| notice.default_text());
    /// assert_eq!(notice, Some("Public domain"));
    /// # Ok::<(), raw_files::Error>(())
    /// ```
    #[doc(alias = "IPTC")]
    #[must_use]
    pub fn iptc_core(&self) -> &IptcCore {
        self.iptc_core.as_deref().unwrap_or(&iptc::EMPTY)
    }

    /// Sets the property `name` of the namespace `namespace`, in place of
    /// one of the same namespace and name, which keeps its position; else
    /// after the others. A text may be given for a simple value.
    ///
    /// For a caller's tests, as the `with_…` methods of every record.
    /// The typed values, such as [`iptc_core`](Self::iptc_core), follow
    /// the property set.
    #[must_use]
    pub fn with_property(
        mut self,
        namespace: impl Into<String>,
        name: impl Into<String>,
        value: impl Into<XmpValue>,
    ) -> Self {
        set(
            &mut self.properties,
            XmpProperty::new(namespace, name, value),
        );
        self.read_iptc_core();
        self
    }

    /// Sets the toolkit that [`toolkit`](Self::toolkit) gives, in place of
    /// one set before.
    #[must_use]
    pub fn with_toolkit(mut self, toolkit: impl Into<String>) -> Self {
        self.toolkit = Some(toolkit.into());
        self
    }

    /// Sets the resource that [`about`](Self::about) gives, in place of
    /// one set before.
    #[must_use]
    pub fn with_about(mut self, about: impl Into<String>) -> Self {
        self.about = Some(about.into());
        self
    }
}

impl<'a> IntoIterator for &'a Xmp {
    type Item = &'a XmpProperty;
    type IntoIter = std::slice::Iter<'a, XmpProperty>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// A value under a name: a property of an [`Xmp`], a field of a
/// structure, or a qualifier of a value.
///
/// The name is an XML expanded name: a namespace URI, such as
/// [`namespaces::DC`](crate::namespaces::DC), and a local name, such as
/// `"creator"`. The prefix a packet writes for the namespace is not kept:
/// it only stands for the URI.
///
/// # Examples
///
/// ```
/// use raw_files::{XmpProperty, namespaces};
///
/// let property = XmpProperty::new(namespaces::XMP, "Label", "Red");
/// assert_eq!(property.namespace(), namespaces::XMP);
/// assert_eq!(property.name(), "Label");
/// assert_eq!(property.value().text(), Some("Red"));
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct XmpProperty {
    namespace: String,
    name: String,
    value: XmpValue,
}

impl XmpProperty {
    /// A property of the namespace whose URI is `namespace`, named `name`,
    /// with `value`. A text may be given for a simple value.
    #[must_use]
    pub fn new(
        namespace: impl Into<String>,
        name: impl Into<String>,
        value: impl Into<XmpValue>,
    ) -> Self {
        Self {
            namespace: namespace.into(),
            name: name.into(),
            value: value.into(),
        }
    }

    /// The URI of the property's namespace.
    #[must_use]
    pub fn namespace(&self) -> &str {
        &self.namespace
    }

    /// The property's local name, its name within its namespace.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The property's value.
    #[must_use]
    pub fn value(&self) -> &XmpValue {
        &self.value
    }
}

/// A value of XMP, in one of the four [`XmpForm`]s, with its qualifiers.
///
/// A qualifier is a value about the value, under a name of its own, such
/// as the language of a text, `xml:lang`. Any value may have qualifiers,
/// and a qualifier may have qualifiers in turn (XMP Part 1, §6.4).
///
/// [`form`](Self::form) gives the form, to match on. The getters beside it
/// read one form each, and give nothing for the others, so a lookup needs
/// no match:
///
/// - [`text`](Self::text) gives a simple value's text;
/// - [`fields`](Self::fields) gives a structure's fields;
/// - [`items`](Self::items) gives an array's items.
///
/// `XmpValue` has no order and no text form, as [`Xmp`] has none. It is
/// equal to another when both have the same form, the same contents in
/// the same order, and the same qualifiers in the same order.
///
/// # Examples
///
/// The creators of a picture, an ordered array of names, and the text
/// of its description in the default language:
///
/// ```
/// use raw_files::{XmpArrayKind, XmpValue};
///
/// let creators = XmpValue::array(
///     XmpArrayKind::Ordered,
///     ["Claude Monet".into(), "Berthe Morisot".into()],
/// );
/// let names: Vec<&str> = creators.items().iter().filter_map(XmpValue::text).collect();
/// assert_eq!(names, ["Claude Monet", "Berthe Morisot"]);
///
/// let description = XmpValue::array(
///     XmpArrayKind::Alternative,
///     [
///         XmpValue::simple("A harbor at sunrise").with_language("x-default"),
///         XmpValue::simple("Un port au lever du soleil").with_language("fr"),
///     ],
/// );
/// let default = description
///     .items()
///     .iter()
///     .find(|item| item.language() == Some("x-default"))
///     .and_then(XmpValue::text);
/// assert_eq!(default, Some("A harbor at sunrise"));
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct XmpValue {
    form: XmpForm,
    qualifiers: Vec<XmpProperty>,
}

impl XmpValue {
    /// A simple value: a text, which may be empty.
    #[must_use]
    pub fn simple(text: impl Into<String>) -> Self {
        Self::of(XmpForm::Simple(text.into()))
    }

    /// A simple value that is a URI, written with `rdf:resource` in a
    /// packet.
    #[must_use]
    pub fn uri(uri: impl Into<String>) -> Self {
        Self::of(XmpForm::Uri(uri.into()))
    }

    /// A structure of named fields, in the order given.
    ///
    /// XMP Part 1 allows a name once in a structure. So a field whose
    /// namespace and name repeat an earlier field's is left out, as the
    /// reader leaves it out.
    #[must_use]
    pub fn structure(fields: impl IntoIterator<Item = XmpProperty>) -> Self {
        let mut kept: Vec<XmpProperty> = Vec::new();
        for field in fields {
            if find(&kept, &field.namespace, &field.name).is_none() {
                kept.push(field);
            }
        }
        Self::of(XmpForm::Structure(kept))
    }

    /// An array of `kind`, of `items` in the order given. The items may be
    /// of any form.
    #[must_use]
    pub fn array(kind: XmpArrayKind, items: impl IntoIterator<Item = XmpValue>) -> Self {
        Self::of(XmpForm::Array {
            kind,
            items: items.into_iter().collect(),
        })
    }

    /// A value of `form`, with no qualifier.
    fn of(form: XmpForm) -> Self {
        Self {
            form,
            qualifiers: Vec::new(),
        }
    }

    /// Sets the value's language, the qualifier `xml:lang`, in place of
    /// one set before. `language` is a language tag, such as `en-US`, or
    /// `x-default` for the default item of an alternative array; it is
    /// stored as given.
    #[must_use]
    pub fn with_language(self, language: impl Into<String>) -> Self {
        self.with_qualifier(crate::namespaces::XML, "lang", Self::simple(language))
    }

    /// Sets the qualifier `name` of the namespace `namespace`, in place of
    /// one of the same namespace and name, which keeps its position; else
    /// after the others. A text may be given for a simple value.
    #[must_use]
    pub fn with_qualifier(
        mut self,
        namespace: impl Into<String>,
        name: impl Into<String>,
        value: impl Into<XmpValue>,
    ) -> Self {
        set(
            &mut self.qualifiers,
            XmpProperty::new(namespace, name, value),
        );
        self
    }

    /// The value's form, to match on. Every form is listed, so a match
    /// needs no wildcard arm.
    #[must_use]
    pub fn form(&self) -> &XmpForm {
        &self.form
    }

    /// The text of a simple value, or the URI of a URI value. `None` for a
    /// structure or an array.
    #[must_use]
    pub fn text(&self) -> Option<&str> {
        match &self.form {
            XmpForm::Simple(text) | XmpForm::Uri(text) => Some(text),
            XmpForm::Structure(_) | XmpForm::Array { .. } => None,
        }
    }

    /// The text of a simple value; `None` for a URI, a structure or an
    /// array.
    pub(crate) fn simple_text(&self) -> Option<&str> {
        match &self.form {
            XmpForm::Simple(text) => Some(text),
            _ => None,
        }
    }

    /// The fields of a structure, in the packet's order; empty for any
    /// other form. [`form`](Self::form) tells an empty structure from a
    /// value that is none.
    #[must_use]
    pub fn fields(&self) -> &[XmpProperty] {
        match &self.form {
            XmpForm::Structure(fields) => fields,
            _ => &[],
        }
    }

    /// The value of a structure's field named `name` in the namespace
    /// `namespace`. `None` when the value is no structure, or has no such
    /// field.
    #[must_use]
    pub fn field(&self, namespace: &str, name: &str) -> Option<&XmpValue> {
        find(self.fields(), namespace, name)
    }

    /// The items of an array, in the packet's order; empty for any other
    /// form. [`form`](Self::form) tells an empty array from a value that
    /// is none.
    #[must_use]
    pub fn items(&self) -> &[XmpValue] {
        match &self.form {
            XmpForm::Array { items, .. } => items,
            _ => &[],
        }
    }

    /// Every qualifier of the value, in the packet's order, `xml:lang`
    /// among them; empty when the value has none.
    #[must_use]
    pub fn qualifiers(&self) -> &[XmpProperty] {
        &self.qualifiers
    }

    /// The value of the qualifier named `name` in the namespace
    /// `namespace`. `None` when the value has no such qualifier.
    #[must_use]
    pub fn qualifier(&self, namespace: &str, name: &str) -> Option<&XmpValue> {
        find(&self.qualifiers, namespace, name)
    }

    /// The value's language: the text of its qualifier `xml:lang`, as
    /// written, such as `en-US` or `x-default`. `None` when the value has
    /// no language of its own.
    ///
    /// The text is given as the packet writes it. Language tags compare
    /// without regard to case (XMP Part 1, §6.4), so a caller compares
    /// them with [`str::eq_ignore_ascii_case`]. A language set on a
    /// structure or an array is the default of its fields or items, and
    /// is not repeated on them.
    #[must_use]
    pub fn language(&self) -> Option<&str> {
        self.qualifier(crate::namespaces::XML, "lang")
            .and_then(XmpValue::text)
    }
}

/// A simple value of the text.
impl From<&str> for XmpValue {
    fn from(text: &str) -> Self {
        Self::simple(text)
    }
}

/// A simple value of the text.
impl From<String> for XmpValue {
    fn from(text: String) -> Self {
        Self::simple(text)
    }
}

/// The form of an [`XmpValue`], one of XMP Part 1's value forms (§6.3).
///
/// ISO 16684-1 fixes the data model at these four forms, so the enum is
/// not marked `#[non_exhaustive]`: a match on it needs no wildcard arm.
/// It has no order and no text form, as [`XmpValue`] has none.
///
/// # Examples
///
/// ```
/// use raw_files::{XmpArrayKind, XmpForm, XmpValue};
///
/// /// A short description of a value's form, as a viewer's tree shows it.
/// fn describe(value: &XmpValue) -> String {
///     match value.form() {
///         XmpForm::Simple(text) => format!("\"{text}\""),
///         XmpForm::Uri(uri) => format!("<{uri}>"),
///         XmpForm::Structure(fields) => format!("{} fields", fields.len()),
///         XmpForm::Array { kind, items } => format!("{kind} of {}", items.len()),
///     }
/// }
///
/// assert_eq!(describe(&"3".into()), "\"3\"");
/// assert_eq!(describe(&XmpValue::uri("https://example.com/")), "<https://example.com/>");
/// let keywords = XmpValue::array(XmpArrayKind::Unordered, ["harbor".into()]);
/// assert_eq!(describe(&keywords), "Bag of 1");
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum XmpForm {
    /// A text, which may be empty.
    Simple(String),
    /// A text that is a URI, written with `rdf:resource` in a packet.
    Uri(String),
    /// Named fields, in the packet's order, each name once.
    Structure(Vec<XmpProperty>),
    /// Items of any form, in the packet's order.
    Array {
        /// What the order of the items means.
        kind: XmpArrayKind,
        /// The items.
        items: Vec<XmpValue>,
    },
}

/// The kind of an XMP array: what the order of its items means (XMP
/// Part 1, §6.3.4).
///
/// XMP Part 1 defines these three kinds and no other, so the enum is not
/// marked `#[non_exhaustive]`: a match on it needs no wildcard arm. It
/// orders as its variants are listed. Its [`name`](Self::name)s, which
/// `Display` writes too, are the local names of the RDF elements a packet
/// writes the arrays with, `rdf:Bag`, `rdf:Seq` and `rdf:Alt`: "Bag",
/// "Seq" and "Alt".
///
/// # Examples
///
/// ```
/// use raw_files::{XmpArrayKind, XmpForm, XmpValue};
///
/// let keywords = XmpValue::array(XmpArrayKind::Unordered, ["harbor".into()]);
/// if let XmpForm::Array { kind, items } = keywords.form() {
///     assert_eq!(*kind, XmpArrayKind::Unordered);
///     println!("{kind} of {} items", items.len());
/// }
/// assert_eq!(XmpArrayKind::Unordered.name(), "Bag");
/// assert_eq!(XmpArrayKind::Alternative.to_string(), "Alt");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum XmpArrayKind {
    /// An unordered array, `rdf:Bag`: the order of its items means
    /// nothing, as for keywords.
    Unordered,
    /// An ordered array, `rdf:Seq`: the order of its items means
    /// something, as for the authors of a work.
    Ordered,
    /// An alternative array, `rdf:Alt`: one of its items is chosen, as one
    /// of a text's languages. The first item is the default, where one is.
    Alternative,
}

impl XmpArrayKind {
    /// The kind's name, the RDF element a packet writes the array with:
    /// "Bag", "Seq" or "Alt".
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            XmpArrayKind::Unordered => "Bag",
            XmpArrayKind::Ordered => "Seq",
            XmpArrayKind::Alternative => "Alt",
        }
    }
}

impl fmt::Display for XmpArrayKind {
    /// Writes [`name`](XmpArrayKind::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The value of the first of `properties` named `name` in the namespace
/// `namespace`.
fn find<'a>(properties: &'a [XmpProperty], namespace: &str, name: &str) -> Option<&'a XmpValue> {
    properties
        .iter()
        .find(|property| property.namespace == namespace && property.name == name)
        .map(XmpProperty::value)
}

/// Sets `property` among `properties`, in place of one of the same
/// namespace and name, else after the others.
fn set(properties: &mut Vec<XmpProperty>, property: XmpProperty) {
    match properties
        .iter_mut()
        .find(|old| old.namespace == property.namespace && old.name == property.name)
    {
        Some(old) => *old = property,
        None => properties.push(property),
    }
}

#[cfg(test)]
mod tests;
