// SPDX-License-Identifier: MIT OR Apache-2.0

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

use crate::error::{Error, Result};
use crate::iptc_core::{self as iptc, IptcCore};
use crate::limits::Limits;

/// The byte that starts every dataset, IIM's tag marker (IIM 4.2, §1.5,
/// p. 13).
const TAG_MARKER: u8 = 0x1C;

/// The bytes before a dataset's data: the tag marker, the record number,
/// the dataset number and the two bytes of the data's length.
const HEADER_LEN: usize = 5;

/// The bit of the length that flags IIM's extended form, in which the
/// length's other 15 bits count the bytes of a further length field
/// (IIM 4.2, §1.5 (c), p. 13).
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
/// photographer or an editor writes. [`dataset`](Self::dataset) gives the
/// bytes of one by the two numbers, and [`all`](Self::all) those of every
/// one of them, as keywords and creators repeat. [`iter`](Self::iter)
/// gives every dataset, in the block's order, as
/// [`Entries`](crate::Entries) gives a file's entries.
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
/// use raw_files::Iim;
///
/// // 1:90 declares UTF-8; 2:25 is a keyword, twice.
/// let block = b"\x1C\x01\x5A\x00\x03\x1B\x25\x47\
///               \x1C\x02\x19\x00\x06harbor\
///               \x1C\x02\x19\x00\x07sunrise";
/// let iim = Iim::from_bytes(block)?;
/// assert_eq!(iim.len(), 3);
/// assert!(iim.is_utf8());
/// assert_eq!(iim.dataset(2, 25), Some(&b"harbor"[..]));
/// let keywords: Vec<&[u8]> = iim.all(2, 25).collect();
/// assert_eq!(keywords, [&b"harbor"[..], &b"sunrise"[..]]);
/// for dataset in &iim {
///     println!("{}:{} {} bytes", dataset.record(), dataset.number(), dataset.bytes().len());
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
    ///   block holds more datasets than [`Limits::max_iim_datasets`].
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
                record,
                number,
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
    pub fn len(&self) -> usize {
        self.datasets.len()
    }

    /// Whether the block holds no dataset.
    pub fn is_empty(&self) -> bool {
        self.datasets.is_empty()
    }

    /// The bytes of the first dataset numbered `number` in record
    /// `record`, such as 2 and 5 for the object name, a title, as
    /// recorded. `None` when the block holds none.
    ///
    /// Where the block repeats the dataset, as it repeats keywords, this
    /// is the first, as `http::HeaderMap::get` gives the first of several
    /// values; [`all`](Self::all) gives every one.
    pub fn dataset(&self, record: u8, number: u8) -> Option<&[u8]> {
        self.all(record, number).next()
    }

    /// The bytes of every dataset numbered `number` in record `record`,
    /// in the block's order; none when the block holds none. Keywords
    /// (2:25) and creators (2:80) repeat, one dataset for each.
    pub fn all(&self, record: u8, number: u8) -> impl Iterator<Item = &[u8]> {
        self.datasets
            .iter()
            .filter(move |dataset| dataset.record == record && dataset.number == number)
            .map(IimDataset::bytes)
    }

    /// Whether the block declares its texts UTF-8: its dataset 1:90, the
    /// coded character set, holds exactly the escape sequence `1B 25 47`
    /// (IIM 4.2, 1:90, p. 20).
    ///
    /// A block without it declares no character set, and its texts are,
    /// by IIM, in a 7-bit or 8-bit set of ISO 646 or ISO 4873. Editors
    /// write UTF-8 to such blocks too.
    pub fn is_utf8(&self) -> bool {
        self.dataset(1, 90) == Some(&UTF8_DESIGNATION[..])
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
    /// The values come from this block alone: they are not merged with
    /// Exif's texts, the XMP packet's or a sidecar's, and Photoshop's MD5
    /// digest of the block, its resource 1061, is not checked. The
    /// Metadata Working Group's guidelines give a rule for a caller that
    /// wants one value: prefer XMP's, unless the digest shows that a
    /// program unaware of XMP changed the block.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::Iim;
    ///
    /// let iim = Iim::default()
    ///     .with_dataset(1, 90, *b"\x1B\x25\x47")
    ///     .with_dataset(2, 5, "Impression, Sunrise")
    ///     .with_dataset(2, 25, "harbor")
    ///     .with_dataset(2, 25, "sunrise")
    ///     .with_dataset(2, 55, "18720513")
    ///     .with_dataset(2, 60, "073000+0000");
    /// let iptc = iim.iptc_core();
    /// assert_eq!(iptc.keywords(), ["harbor", "sunrise"]);
    /// let title = iptc.title().map(|title| title.default_text());
    /// assert_eq!(title, Some("Impression, Sunrise"));
    /// let created = iptc.date_created().map(|time| time.to_string());
    /// assert_eq!(created.as_deref(), Some("1872-05-13T07:30:00+00:00"));
    /// ```
    #[doc(alias = "IPTC")]
    pub fn iptc_core(&self) -> &IptcCore {
        self.iptc_core.as_deref().unwrap_or(&iptc::EMPTY)
    }

    /// Adds a dataset numbered `number` in record `record`, holding
    /// `bytes`, after the others.
    ///
    /// For a caller's tests, as the `with_…` methods of every record.
    /// Datasets repeat, so this adds one and replaces none.
    /// The typed values, such as [`iptc_core`](Self::iptc_core), follow
    /// the dataset added.
    #[must_use]
    pub fn with_dataset(mut self, record: u8, number: u8, bytes: impl Into<Vec<u8>>) -> Self {
        self.datasets.push(IimDataset {
            record,
            number,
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

/// One dataset of an IPTC block: a record number, a dataset number and
/// the data, as recorded.
///
/// [`Iim::iter`] gives every dataset of a block, and
/// [`Iim::with_dataset`] adds one.
///
/// # Examples
///
/// List a block's datasets as `record:number` and their length:
///
/// ```
/// use raw_files::Iim;
///
/// let iim = Iim::default()
///     .with_dataset(2, 5, "Impression, Sunrise")
///     .with_dataset(2, 25, "harbor");
/// let listed: Vec<String> = iim
///     .iter()
///     .map(|dataset| {
///         let (record, number) = (dataset.record(), dataset.number());
///         format!("{record}:{number:02} {} bytes", dataset.bytes().len())
///     })
///     .collect();
/// assert_eq!(listed, ["2:05 19 bytes", "2:25 6 bytes"]);
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct IimDataset {
    record: u8,
    number: u8,
    bytes: Vec<u8>,
}

impl IimDataset {
    /// The record the dataset belongs to: 1 for the envelope, which says
    /// how the block is coded, 2 for the application record, which holds
    /// the picture's title, keywords and the rest.
    pub fn record(&self) -> u8 {
        self.record
    }

    /// The dataset's number within its record, such as 25 for a keyword
    /// in record 2.
    pub fn number(&self) -> u8 {
        self.number
    }

    /// The data, as recorded. A text is not cleaned or decoded here:
    /// [`Iim::is_utf8`] says whether the block declares UTF-8.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// `at`, a position in a block, as an error's offset.
fn offset(at: usize) -> u64 {
    u64::try_from(at).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ErrorKind;
    use crate::options::Options;

    /// The bytes of a dataset numbered `number` in record `record`, holding
    /// `data`.
    fn dataset(record: u8, number: u8, data: &[u8]) -> Vec<u8> {
        let len = u16::try_from(data.len()).unwrap();
        let mut bytes = vec![TAG_MARKER, record, number];
        bytes.extend_from_slice(&len.to_be_bytes());
        bytes.extend_from_slice(data);
        bytes
    }

    /// The block of `datasets`, one after the other.
    fn block(datasets: &[Vec<u8>]) -> Vec<u8> {
        datasets.concat()
    }

    fn malformed_at(bytes: &[u8]) -> u64 {
        let err = Iim::from_bytes(bytes).expect_err("damage");
        assert_eq!(err.kind(), ErrorKind::Malformed);
        err.offset().expect("an offset")
    }

    #[test]
    fn each_dataset_is_read_in_the_blocks_order() {
        let bytes = block(&[
            dataset(1, 90, &UTF8_DESIGNATION),
            dataset(2, 0, &[0, 4]),
            dataset(2, 25, b"harbor"),
            dataset(2, 120, b""),
            dataset(2, 25, b"sunrise"),
        ]);
        let iim = Iim::from_bytes(&bytes).unwrap();
        let read: Vec<(u8, u8, &[u8])> = iim
            .iter()
            .map(|d| (d.record(), d.number(), d.bytes()))
            .collect();
        assert_eq!(
            read,
            [
                (1, 90, &UTF8_DESIGNATION[..]),
                (2, 0, &[0, 4][..]),
                (2, 25, &b"harbor"[..]),
                (2, 120, &b""[..]),
                (2, 25, &b"sunrise"[..]),
            ]
        );
        assert_eq!(iim.len(), 5);
        assert!(!iim.is_empty());
        assert_eq!((&iim).into_iter().count(), 5);
    }

    #[test]
    fn no_bytes_and_padding_alone_are_an_empty_block() {
        for bytes in [&b""[..], b"\0", b"\0\0\0\0"] {
            let iim = Iim::from_bytes(bytes).unwrap();
            assert!(iim.is_empty(), "{bytes:?}");
            assert_eq!(iim, Iim::default());
        }
    }

    #[test]
    fn nul_padding_after_the_last_dataset_ends_the_block() {
        let mut bytes = dataset(2, 5, b"Title");
        let iim = Iim::from_bytes(&bytes).unwrap();
        for padding in 1..=3 {
            bytes.push(0);
            assert_eq!(Iim::from_bytes(&bytes).unwrap(), iim, "{padding}");
        }
    }

    #[test]
    fn a_byte_after_the_padding_is_damage() {
        let mut bytes = dataset(2, 5, b"Title");
        let pad = bytes.len();
        bytes.extend_from_slice(&[0, 0, TAG_MARKER]);
        assert_eq!(malformed_at(&bytes), offset(pad + 2));
    }

    #[test]
    fn a_byte_other_than_the_tag_marker_is_damage() {
        let first = dataset(2, 5, b"Title");
        let mut bytes = first.clone();
        bytes.extend_from_slice(&dataset(2, 25, b"harbor"));
        bytes[first.len()] = 0x1D;
        assert_eq!(malformed_at(&bytes), offset(first.len()));
        // At the start too.
        assert_eq!(malformed_at(b"\x1D\x02\x05\x00\x00"), 0);
    }

    #[test]
    fn an_extended_length_is_damage() {
        // A length with its high bit set: the 15 bits count the bytes of a
        // length that follows, 2 here.
        // Enough bytes follow that a reader taking the length as a standard
        // one, 32,770, would find them all.
        let mut bytes = dataset(2, 5, b"Title");
        let at = bytes.len();
        bytes.extend_from_slice(&[TAG_MARKER, 2, 120, 0x80, 0x02, 0x80, 0x02]);
        bytes.resize(at + HEADER_LEN + 0x8002, b'x');
        assert_eq!(malformed_at(&bytes), offset(at));
    }

    #[test]
    fn a_dataset_one_byte_past_the_end_is_damage() {
        let mut bytes = dataset(2, 5, b"Title");
        let whole = Iim::from_bytes(&bytes).unwrap();
        assert_eq!(whole.len(), 1);
        bytes.pop();
        assert_eq!(malformed_at(&bytes), 0);
        // A header cut short is damage too, wherever it is cut.
        let first = dataset(2, 5, b"Title");
        let second = dataset(2, 25, b"harbor");
        for cut in 1..HEADER_LEN {
            let mut bytes = first.clone();
            bytes.extend_from_slice(&second[..cut]);
            assert_eq!(malformed_at(&bytes), offset(first.len()), "{cut}");
        }
    }

    #[test]
    fn dataset_gives_the_first_and_all_gives_every_one() {
        let iim = Iim::default()
            .with_dataset(2, 25, "harbor")
            .with_dataset(2, 5, "Title")
            .with_dataset(2, 25, "sunrise")
            .with_dataset(3, 25, "another record");
        assert_eq!(iim.dataset(2, 25), Some(&b"harbor"[..]));
        let all: Vec<&[u8]> = iim.all(2, 25).collect();
        assert_eq!(all, [&b"harbor"[..], &b"sunrise"[..]]);
        assert_eq!(iim.dataset(2, 26), None);
        assert_eq!(iim.all(2, 26).count(), 0);
        assert_eq!(iim.dataset(3, 25), Some(&b"another record"[..]));
    }

    #[test]
    fn with_dataset_builds_what_from_bytes_reads() {
        let bytes = block(&[dataset(2, 25, b"harbor"), dataset(2, 25, b"sunrise")]);
        let built = Iim::default()
            .with_dataset(2, 25, b"harbor".to_vec())
            .with_dataset(2, 25, &b"sunrise"[..]);
        assert_eq!(Iim::from_bytes(&bytes).unwrap(), built);
    }

    #[test]
    fn utf8_is_declared_by_the_escape_sequence_alone() {
        let declared = Iim::default().with_dataset(1, 90, UTF8_DESIGNATION);
        assert!(declared.is_utf8());
        // None, another sequence, the sequence with more after it, or in
        // another record: none declares UTF-8.
        assert!(!Iim::default().is_utf8());
        assert!(
            !Iim::default()
                .with_dataset(1, 90, *b"\x1B\x2D\x41")
                .is_utf8()
        );
        assert!(
            !Iim::default()
                .with_dataset(1, 90, *b"\x1B\x25\x47\0")
                .is_utf8()
        );
        assert!(
            !Iim::default()
                .with_dataset(2, 90, UTF8_DESIGNATION)
                .is_utf8()
        );
        // The first 1:90 stands.
        let first = Iim::default()
            .with_dataset(1, 90, *b"\x1B\x2D\x41")
            .with_dataset(1, 90, UTF8_DESIGNATION);
        assert!(!first.is_utf8());
    }

    #[test]
    fn the_dataset_cap_holds_at_the_limit_and_refuses_one_past() {
        let bytes = block(&[
            dataset(2, 25, b"a"),
            dataset(2, 25, b"b"),
            dataset(2, 25, b"c"),
        ]);
        let at_cap = Options::new().with_limits(Limits::default().with_max_iim_datasets(3));
        assert_eq!(at_cap.iim_from_bytes(&bytes).unwrap().len(), 3);
        let below = Options::new().with_limits(Limits::default().with_max_iim_datasets(2));
        let err = below.iim_from_bytes(&bytes).expect_err("over the cap");
        assert_eq!(err.kind(), ErrorKind::LimitExceeded);
        // The third dataset, which crosses the cap, starts at 12.
        assert_eq!(err.offset(), Some(12));
        // Padding is no dataset.
        let mut padded = bytes.clone();
        padded.extend_from_slice(&[0; 4]);
        assert_eq!(at_cap.iim_from_bytes(&padded).unwrap().len(), 3);
    }

    #[test]
    fn the_default_cap_is_a_thousand_datasets() {
        let one = dataset(2, 25, b"k");
        let bytes: Vec<u8> = one.repeat(1_000);
        assert_eq!(Iim::from_bytes(&bytes).unwrap().len(), 1_000);
        let bytes: Vec<u8> = one.repeat(1_001);
        let err = Iim::from_bytes(&bytes).expect_err("over the cap");
        assert_eq!(err.kind(), ErrorKind::LimitExceeded);
    }

    #[test]
    fn a_dataset_of_the_longest_standard_length_is_read() {
        let data = vec![b'x'; 0x7FFF];
        let bytes = dataset(2, 120, &data);
        let iim = Iim::from_bytes(&bytes).unwrap();
        assert_eq!(iim.dataset(2, 120).map(<[u8]>::len), Some(0x7FFF));
    }
}
