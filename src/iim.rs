// SPDX-License-Identifier: GPL-3.0-or-later

//! IIM: the IPTC block, the older form of what a program adds to a
//! picture.
//!
//! The IPTC and the NAA defined the Information Interchange Model for
//! news agencies; IIM 4.2 is its last version. Photoshop wrote it into
//! pictures before XMP existed, and editors still write it beside XMP.
//! A block of it is a list of datasets, each a record number, a dataset
//! number and its bytes:
//!
//! - [`Iim`]: every dataset of one block, in the block's order.
//! - [`IimDataset`]: one dataset.
//! - [`IimKey`]: the two numbers that name a dataset.
//!
//! [`datasets`] has the key of each dataset raw-files reads itself.
//!
//! [`Iim::iptc_core`] gives the IPTC Core values a block holds, in the
//! [`IptcCore`] type that [`Xmp::iptc_core`](crate::Xmp::iptc_core) gives
//! them in from an XMP packet.
//!
//! A block lies in IFD0's tag 0x83BB of a TIFF-based file, and in
//! Photoshop's image resources, as resource 1028: in IFD0's tag 0x8649,
//! or in a JPEG file's APP13 segments.
//!
//! Every value can be built without a block, for a caller's tests, as
//! every record of raw-files can.

mod iptc_core;

use std::fmt;

use crate::datasets;
use crate::error::{Error, Result};
use crate::iptc_core::{self as iptc, IptcCore};
use crate::limits::Limits;

/// The byte that starts every dataset, IIM's tag marker (IIM 4.2, §1.5,
/// p. 14).
const TAG_MARKER: u8 = 0x1C;

/// The bytes before a dataset's data: the tag marker, the record number,
/// the dataset number and the two bytes of the data's length.
const HEADER_LEN: usize = 5;

/// The bit of the length that flags IIM's extended form, in which the
/// length's other 15 bits count the bytes of a further length field
/// (IIM 4.2, §1.5 (c), p. 14).
const EXTENDED: u16 = 0x8000;

/// What dataset 1:90 holds when the block's texts are UTF-8: the ISO 2022
/// escape sequence that designates it (IIM 4.2, §1.6 and 1:90, p. 20).
const UTF8_DESIGNATION: [u8; 3] = [0x1B, 0x25, 0x47];

/// An IPTC block: the datasets of the Information Interchange Model, as
/// IIM 4.2 defines them.
///
/// A dataset is named by two numbers, written `record:number`: 2:25 is
/// record 2's dataset 25, a keyword. Record 1, the envelope, says how
/// the block is coded; record 2, the application record, holds what a
/// photographer or an editor writes. An [`IimKey`] holds the two numbers,
/// and the module [`datasets`] has the key of each dataset raw-files
/// reads itself.
///
/// - [`dataset`](Self::dataset) gives the bytes of the first dataset of
///   a key.
/// - [`datasets`](Self::datasets) gives those of every one, as keywords
///   and creators repeat.
/// - [`iter`](Self::iter) gives every dataset, in the block's order, as
///   [`Entries`](crate::Entries) gives a file's entries.
///
/// The block is given apart from the file's Exif values and its XMP
/// packet: raw-files merges nothing between them.
///
/// `Iim::default()` is a block with no dataset. A caller's tests start
/// from it and add datasets with [`with_dataset`](Self::with_dataset).
/// `Iim` has no `FromIterator` or `Extend`, as [`Xmp`](crate::Xmp) has
/// none: it is a record, built as every record of raw-files is.
///
/// # Examples
///
/// Read a block and look up its datasets:
///
/// ```
/// use raw_files::{Iim, datasets};
///
/// // 1:90 declares UTF-8; 2:25 is a keyword, twice.
/// let block = b"\x1C\x01\x5A\x00\x03\x1B\x25\x47\
///               \x1C\x02\x19\x00\x06harbor\
///               \x1C\x02\x19\x00\x07sunrise";
/// let iim = Iim::from_bytes(block)?;
/// assert_eq!(iim.len(), 3);
/// assert!(iim.is_utf8());
/// assert_eq!(iim.dataset(datasets::KEYWORDS), Some(&b"harbor"[..]));
/// let keywords: Vec<&[u8]> = iim.datasets(datasets::KEYWORDS).collect();
/// assert_eq!(keywords, [&b"harbor"[..], &b"sunrise"[..]]);
/// for dataset in &iim {
///     println!("{} {} bytes", dataset.key(), dataset.bytes().len());
/// }
/// # Ok::<(), raw_files::Error>(())
/// ```
#[doc(alias = "IPTC")]
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Iim {
    datasets: Vec<IimDataset>,
    /// The IPTC Core values of `datasets`, read from them whenever they
    /// change, so that the two never disagree; `None` when there is none,
    /// so that a block without them stays small.
    iptc_core: Option<Box<IptcCore>>,
}

impl Iim {
    /// Reads an IIM block from `bytes`, with the default [`Limits`].
    ///
    /// `bytes` are the block alone: the value of a file's tag 0x83BB, or
    /// the data of Photoshop's resource 1028. Each dataset is the byte
    /// 0x1C, its record number, its dataset number, the length of its
    /// data as two bytes, most significant first, then the data. NUL bytes
    /// after the last dataset are padding, as files write them to an even
    /// length, and end the block.
    ///
    /// # Errors
    ///
    /// - [`Malformed`](crate::ErrorKind::Malformed) when a byte other
    ///   than 0x1C stands where a dataset should start, a byte other than
    ///   NUL follows the padding, a dataset runs past the end of `bytes`,
    ///   or a dataset uses IIM's extended length, which only a dataset of
    ///   over 32,767 bytes needs and no measured block holds. The error's
    ///   [`offset`](crate::Error::offset) is where in `bytes` the damage
    ///   starts. Damage costs the whole block: a dataset past it could not
    ///   be found.
    /// - [`LimitExceeded`](crate::ErrorKind::LimitExceeded) when the
    ///   block holds more datasets than [`Limits::max_iim_datasets`]. The
    ///   error's [`offset`](crate::Error::offset) is where in `bytes` the
    ///   first dataset past the cap starts.
    ///   [`Options::iim_from_bytes`](crate::Options::iim_from_bytes)
    ///   reads under other limits.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::{ErrorKind, Iim};
    ///
    /// let iim = Iim::from_bytes(b"\x1C\x02\x05\x00\x05Title\0\0")?;
    /// assert_eq!(iim.len(), 1);
    ///
    /// // The length says 9 bytes, and 5 follow.
    /// let err = Iim::from_bytes(b"\x1C\x02\x05\x00\x09Title").unwrap_err();
    /// assert_eq!(err.kind(), ErrorKind::Malformed);
    /// assert_eq!(err.offset(), Some(0));
    /// # Ok::<(), raw_files::Error>(())
    /// ```
    #[doc(alias = "IPTC")]
    pub fn from_bytes(bytes: &[u8]) -> Result<Iim> {
        Self::read(bytes, &Limits::default())
    }

    /// Reads the block in `bytes` under `limits`.
    pub(crate) fn read(bytes: &[u8], limits: &Limits) -> Result<Iim> {
        let cap = usize::try_from(limits.max_iim_datasets()).unwrap_or(usize::MAX);
        let mut datasets = Vec::new();
        let mut at = 0;
        while let Some(&marker) = bytes.get(at) {
            if marker == 0 {
                if let Some(extra) = bytes[at..].iter().position(|&b| b != 0) {
                    return Err(Error::malformed(
                        "a byte other than NUL follows the IIM block's padding",
                        offset(at + extra),
                    ));
                }
                break;
            }
            if marker != TAG_MARKER {
                return Err(Error::malformed(
                    "a byte other than 0x1C where an IIM dataset should start",
                    offset(at),
                ));
            }
            let Some(&[_, record, number, len0, len1]) = bytes
                .get(at..at.saturating_add(HEADER_LEN))
                .and_then(|header| <&[u8; HEADER_LEN]>::try_from(header).ok())
            else {
                return Err(Error::malformed(
                    "an IIM dataset's header runs past the end of the block",
                    offset(at),
                ));
            };
            let len = u16::from_be_bytes([len0, len1]);
            if len & EXTENDED != 0 {
                return Err(Error::malformed(
                    "an IIM dataset with an extended length",
                    offset(at),
                ));
            }
            let start = at + HEADER_LEN;
            let end = start + usize::from(len);
            let Some(data) = bytes.get(start..end) else {
                return Err(Error::malformed(
                    "an IIM dataset runs past the end of the block",
                    offset(at),
                ));
            };
            if datasets.len() == cap {
                return Err(Error::limit(
                    "the IIM block holds more datasets than the cap",
                    offset(at),
                ));
            }
            datasets.push(IimDataset {
                key: IimKey { record, number },
                bytes: data.to_vec(),
            });
            at = end;
        }
        Ok(Iim::assembled(datasets))
    }

    /// The block of `datasets`, with its IPTC Core values read from them.
    fn assembled(datasets: Vec<IimDataset>) -> Iim {
        let mut iim = Iim {
            datasets,
            iptc_core: None,
        };
        iim.read_iptc_core();
        iim
    }

    /// Reads the IPTC Core values of the datasets again.
    fn read_iptc_core(&mut self) {
        let read = iptc_core::read(&self.datasets);
        self.iptc_core = (read != iptc::EMPTY).then(|| Box::new(read));
    }

    /// Every dataset, in the block's order.
    pub fn iter(&self) -> std::slice::Iter<'_, IimDataset> {
        self.datasets.iter()
    }

    /// The number of datasets, each repeated one counted.
    #[must_use]
    pub fn len(&self) -> usize {
        self.datasets.len()
    }

    /// Whether the block holds no dataset.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.datasets.is_empty()
    }

    /// The bytes of the first dataset of `key`, as recorded, such as
    /// [`datasets::OBJECT_NAME`] for a title. `None` when the block holds
    /// none.
    ///
    /// Where the block repeats the dataset, as it repeats keywords, this
    /// is the first, as `http::HeaderMap::get` gives the first of several
    /// values; [`datasets`](Self::datasets) gives every one.
    #[must_use]
    pub fn dataset(&self, key: IimKey) -> Option<&[u8]> {
        self.datasets(key).next()
    }

    /// The bytes of every dataset of `key`, in the block's order; none
    /// when the block holds none. [`datasets::KEYWORDS`] and
    /// [`datasets::BY_LINE`], the creators, repeat, one dataset for each.
    pub fn datasets(&self, key: IimKey) -> impl Iterator<Item = &[u8]> {
        self.datasets
            .iter()
            .filter(move |dataset| dataset.key == key)
            .map(IimDataset::bytes)
    }

    /// Whether the block declares its texts UTF-8: its dataset 1:90, the
    /// coded character set, holds exactly the escape sequence `1B 25 47`
    /// (IIM 4.2, 1:90, p. 20).
    ///
    /// A block without it declares no character set, and its texts are,
    /// by IIM, in a 7-bit or 8-bit set of ISO 646 or ISO 4873. Editors
    /// write UTF-8 to such blocks too.
    ///
    /// The answer is read from dataset 1:90, which
    /// [`with_dataset`](Self::with_dataset) adds.
    #[must_use]
    pub fn is_utf8(&self) -> bool {
        self.dataset(datasets::CODED_CHARACTER_SET) == Some(&UTF8_DESIGNATION[..])
    }

    /// The IPTC Photo Metadata Standard's Core properties this block
    /// holds, under the IPTC's names, each from the dataset the standard
    /// gives it (IPTC 2025.1, §7). Each of [`IptcCore`]'s getters names
    /// its dataset.
    ///
    /// Every dataset IPTC Core reads is a text in record 2:
    ///
    /// - Its bytes are read as UTF-8, whether or not
    ///   [`is_utf8`](Self::is_utf8) says the block declares it, and those
    ///   that are not UTF-8 become U+FFFD: a Latin-1 `é` shows as `�`.
    ///   raw-files guesses no other character set.
    /// - It is cleaned as every text of the metadata is: cut at the first
    ///   NUL, with spaces at either end dropped. An empty text, or an
    ///   empty keyword or creator, is left out.
    /// - Where a dataset repeats, the first stands, but for the keywords
    ///   (2:25), the creators (2:80) and the subject codes (2:12), which
    ///   are lists, one dataset for each item.
    /// - The title (2:05), the description (2:120) and the copyright
    ///   notice (2:116) are each a
    ///   [`LanguageAlternative`](crate::LanguageAlternative) of one
    ///   `x-default` text: IIM names no language.
    /// - The intellectual genre is the name after the colon of 2:04, the
    ///   object attribute reference, such as `Actuality` from
    ///   `000:Actuality`. A subject code is the code after the first
    ///   colon of 2:12, the subject reference, such as `01002003` from
    ///   `IPTC:01002003`. A reference without a colon gives none.
    /// - The date created needs both 2:55, `CCYYMMDD`, and 2:60, `HHMMSS`
    ///   with or without `+HHMM` or `-HHMM`. A date alone, a month or
    ///   day of `00`, or either in another form gives `None`.
    ///
    /// The creator's contact info, the rights usage terms, the scene codes
    /// and the two accessibility texts have no dataset, and are always
    /// `None` or empty here.
    ///
    /// # One source, never merged
    ///
    /// The values are read from the datasets, which
    /// [`with_dataset`](Self::with_dataset) adds. They come from this block
    /// alone: they are not merged with
    /// Exif's texts, the XMP packet's or a sidecar's, and Photoshop's MD5
    /// digest of the block, its resource 1061, is not checked. The
    /// Metadata Working Group's guidelines give a rule for a caller that
    /// wants one value: prefer XMP's, unless the digest shows that a
    /// program unaware of XMP changed the block.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::{Iim, datasets};
    ///
    /// let iim = Iim::default()
    ///     .with_dataset(datasets::CODED_CHARACTER_SET, *b"\x1B\x25\x47")
    ///     .with_dataset(datasets::OBJECT_NAME, "Impression, Sunrise")
    ///     .with_dataset(datasets::KEYWORDS, "harbor")
    ///     .with_dataset(datasets::KEYWORDS, "sunrise")
    ///     .with_dataset(datasets::DATE_CREATED, "18720513")
    ///     .with_dataset(datasets::TIME_CREATED, "073000+0000");
    /// let iptc = iim.iptc_core();
    /// assert_eq!(iptc.keywords(), ["harbor", "sunrise"]);
    /// let title = iptc.title().map(|title| title.default_text());
    /// assert_eq!(title, Some("Impression, Sunrise"));
    /// let created = iptc.date_created().map(|time| time.to_string());
    /// assert_eq!(created.as_deref(), Some("1872-05-13T07:30:00+00:00"));
    /// ```
    #[doc(alias = "IPTC")]
    #[must_use]
    pub fn iptc_core(&self) -> &IptcCore {
        self.iptc_core.as_deref().unwrap_or(&iptc::EMPTY)
    }

    /// Adds a dataset of `key`, holding `bytes`, after the others.
    ///
    /// For a caller's tests, as the `with_…` methods of every record.
    /// Datasets repeat, so this adds one and replaces none.
    /// The typed values, such as [`iptc_core`](Self::iptc_core), follow
    /// the dataset added.
    #[must_use]
    pub fn with_dataset(mut self, key: IimKey, bytes: impl Into<Vec<u8>>) -> Self {
        self.datasets.push(IimDataset {
            key,
            bytes: bytes.into(),
        });
        self.read_iptc_core();
        self
    }
}

impl<'a> IntoIterator for &'a Iim {
    type Item = &'a IimDataset;
    type IntoIter = std::slice::Iter<'a, IimDataset>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// The key of a dataset of an IPTC block: its record number and its
/// dataset number, which together name what the dataset holds.
///
/// IIM writes both in the tag that starts every dataset (IIM 4.2, §1.5,
/// p. 14). Record 1 is the envelope and record 2 the application record,
/// so 2:25 is the application record's dataset 25, the keywords.
/// [`datasets`] has a constant for each dataset raw-files reads itself;
/// the key of any other is written out. [`Iim::dataset`] and
/// [`Iim::datasets`] look a dataset up by its key.
///
/// As text ([`Display`](fmt::Display)), a key is written as IIM writes
/// it, such as `2:05` or `2:120`. That is the record number, a colon and
/// the dataset number, in two digits at least. Keys order by record, then
/// by dataset number.
///
/// Its fields are public: the standard fixes the pair, and the type keeps
/// no rule between the two. Each is set by its name, so the two cannot be
/// swapped unseen. There is no `Default`: IIM numbers its records from 1,
/// so a key of two zeros names nothing.
///
/// # Examples
///
/// ```
/// use raw_files::{IimKey, datasets};
///
/// assert_eq!(datasets::OBJECT_NAME, IimKey { record: 2, number: 5 });
/// assert_eq!(datasets::OBJECT_NAME.to_string(), "2:05");
///
/// // 2:63, Digital Creation Time, which raw-files does not read itself.
/// let digitized = IimKey { record: 2, number: 63 };
/// assert_eq!(digitized.to_string(), "2:63");
/// assert!(digitized > datasets::OBJECT_NAME);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IimKey {
    /// The number of the record the dataset belongs to. Record 1 is the
    /// envelope, which says how the block is coded. Record 2 is the
    /// application record, which holds the picture's title, keywords and
    /// the rest.
    pub record: u8,
    /// The dataset's number within its record, such as 25 for the
    /// keywords in record 2.
    pub number: u8,
}

impl fmt::Display for IimKey {
    /// Writes the record number, a colon and the dataset number in two
    /// digits at least: `2:05`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{:02}", self.record, self.number)
    }
}

/// One dataset of an IPTC block: its key, the record number and the
/// dataset number, and the data, as recorded.
///
/// [`Iim::iter`] gives every dataset of a block, and
/// [`Iim::with_dataset`] adds one.
///
/// # Examples
///
/// List a block's datasets by their keys, each with its length:
///
/// ```
/// use raw_files::{Iim, datasets};
///
/// let iim = Iim::default()
///     .with_dataset(datasets::OBJECT_NAME, "Impression, Sunrise")
///     .with_dataset(datasets::KEYWORDS, "harbor");
/// let listed: Vec<String> = iim
///     .iter()
///     .map(|dataset| format!("{} {} bytes", dataset.key(), dataset.bytes().len()))
///     .collect();
/// assert_eq!(listed, ["2:05 19 bytes", "2:25 6 bytes"]);
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct IimDataset {
    key: IimKey,
    bytes: Vec<u8>,
}

impl IimDataset {
    /// The dataset's key: the number of its record and its own number in
    /// it, such as [`datasets::KEYWORDS`] for a keyword.
    #[must_use]
    pub fn key(&self) -> IimKey {
        self.key
    }

    /// The data, as recorded. A text is not cleaned or decoded here:
    /// [`Iim::is_utf8`] says whether the block declares UTF-8. Empty for a
    /// dataset recorded with no data.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// `at`, a position in a block, as an error's offset.
fn offset(at: usize) -> u64 {
    u64::try_from(at).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests;
