// SPDX-License-Identifier: GPL-3.0-or-later

//! The decoder of raw data: from the directory that describes it to a
//! [`RawImage`] (ADR026).
//!
//! The parts, in the order they are used:
//!
//! - [`RawDirectories`] is what a file's handle keeps from when it was
//!   opened: the directory of the raw data, the one
//!   [`Metadata::raw_size`](crate::Metadata::raw_size) comes from, and what
//!   its maker records elsewhere about how the data is stored.
//! - Each maker's table tells how the data is laid out, by the directory's
//!   tags and the size of the data: [`nef::raw_layout`] and
//!   [`arw::raw_layout`]. A table gives a [`Layout`], one for each row of
//!   the format notes, whether or not the crate decodes it.
//! - [`RawDirectories::read`] refuses the layout by name.
//! - [`strips`] reads where the data lies, for the tables and the decoders.
//!
//! Every number read from the file is checked before it is used. A wrong
//! structure is `Malformed`. A layout that is not decoded is `Unsupported`,
//! and costs the file nothing else: its previews and its metadata were read
//! when it was opened.
//!
//! The format notes give each layout and the files that show it
//! (`docs/formats/nef/raw-data.md` and `docs/formats/arw/raw-data.md`).

pub(super) mod strips;

use std::io::{Read, Seek};

use super::{arw, nef};
use crate::containers::tiff::tags::SUB_IFDS;
use crate::containers::tiff::{Held, Ifd, Link, Tree};
use crate::error::{Error, ErrorKind, Result};
use crate::geometry::Size;
use crate::io::{ByteOrder, Source};
use crate::raw_image::RawImage;

/// The rules of the tags of a raw directory that the layout tables read:
/// one number each, held in its entry. A tag of another type or count says
/// nothing, as a missing one does.
pub(super) mod rules {
    use crate::containers::tiff::tags;
    use crate::containers::tiff::{FieldType, Held};

    /// One unsigned number, a SHORT or a LONG.
    const NUMBER: &[FieldType] = &[FieldType::Short, FieldType::Long];

    pub(in crate::formats) const COMPRESSION: Held<[u32; 1]> = Held::new(tags::COMPRESSION, NUMBER);
    pub(in crate::formats) const PHOTOMETRIC_INTERPRETATION: Held<[u32; 1]> =
        Held::new(tags::PHOTOMETRIC_INTERPRETATION, NUMBER);
    pub(in crate::formats) const SAMPLES_PER_PIXEL: Held<[u32; 1]> =
        Held::new(tags::SAMPLES_PER_PIXEL, NUMBER);
    pub(in crate::formats) const BITS_PER_SAMPLE: Held<[u32; 1]> =
        Held::new(tags::BITS_PER_SAMPLE, NUMBER);
}

/// The Compression of samples stored uncompressed, whatever the maker.
pub(super) const UNCOMPRESSED: u32 = 1;

/// The Model of the one camera whose raw files have no raw directory: its
/// IFD0 points at the samples themselves
/// (`docs/formats/arw/raw-data.md`, "Where the raw data lives").
const DSLR_A100: &str = "DSLR-A100";

/// The directory that describes a file's raw data, as the reader of the
/// standard tags chose it.
#[derive(Clone, Debug)]
pub(super) struct RawDirectory {
    /// How the walk reached it: IFD0 itself, or a SubIFD.
    pub(super) link: Link,
    /// The directory, whose entries say how the data is stored.
    pub(super) ifd: Ifd,
    /// The raw size: neither side is zero.
    pub(super) size: Size,
}

impl RawDirectory {
    /// The number the tag `rule` names holds, when it holds one.
    pub(super) fn number(&self, rule: Held<[u32; 1]>) -> Option<u32> {
        self.ifd.held(rule).map(|[number]| number)
    }
}

/// The maker of a raw file, whose table tells its layouts apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Maker {
    /// Nikon ([`nef::raw_layout`]).
    Nikon,
    /// Sony ([`arw::raw_layout`]).
    Sony,
}

/// Why a raw file gives no directory of raw data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Missing {
    /// It is a DSLR-A100's, which writes none.
    DslrA100,
    /// No directory of the file describes raw data with a width and a
    /// height, or the one that would could not be read.
    Unreadable {
        /// `LimitExceeded` when a cap stopped the walk before it, else
        /// `Malformed`.
        kind: ErrorKind,
        /// Where that directory is, or IFD0 when that is not known.
        offset: u64,
    },
}

/// What the handle of a raw file keeps to read its raw data later: the
/// directory that describes the data, and what its maker records elsewhere.
#[derive(Debug)]
pub(crate) struct RawDirectories {
    maker: Maker,
    /// The camera's Model, as the metadata records it: two of Sony's bodies
    /// store their raw data in a way no tag of the raw directory says.
    model: Option<String>,
    raw: std::result::Result<RawDirectory, Missing>,
}

impl RawDirectories {
    /// What to keep of a file of `maker` whose IFDs are `tree`, whose raw
    /// data `raw` describes, if a directory does, and whose Model is
    /// `model`.
    pub(super) fn new(
        maker: Maker,
        raw: Option<RawDirectory>,
        tree: &Tree,
        model: Option<String>,
    ) -> Self {
        let raw = raw.ok_or_else(|| {
            if maker == Maker::Sony && model.as_deref() == Some(DSLR_A100) {
                return Missing::DslrA100;
            }
            // Raw data is described in a SubIFD, so the first one that
            // could not be read says why.
            let skipped = tree
                .skipped()
                .iter()
                .find(|skipped| skipped.tag == Some(SUB_IFDS));
            Missing::Unreadable {
                kind: skipped.map_or(ErrorKind::Malformed, |skipped| skipped.kind),
                offset: skipped
                    .and_then(|skipped| skipped.offset)
                    .unwrap_or(tree.ifd0().offset()),
            }
        });
        Self { maker, model, raw }
    }

    /// Decodes the raw data from `src`, the file these directories came
    /// from.
    ///
    /// # Errors
    ///
    /// - `Unsupported` when its layout is not decoded, with a message that
    ///   names the layout;
    /// - `Malformed` when the file has no raw directory, or when the
    ///   directory contradicts itself or the file;
    /// - `LimitExceeded` when a cap stopped the walk before the raw
    ///   directory, or when a list of strips is longer than the cap on one
    ///   value;
    /// - `Io` when the reader fails.
    pub(crate) fn read<R: Read + Seek>(&self, src: &mut Source<R>) -> Result<RawImage> {
        let raw = self.raw.as_ref().map_err(|missing| missing.error())?;
        let layout = match self.maker {
            Maker::Nikon => nef::raw_layout::layout(src, raw)?,
            Maker::Sony => arw::raw_layout::layout(src, raw, self.model.as_deref())?,
        };
        Err(unsupported(layout.name()))
    }
}

impl Missing {
    /// The error of a read of the raw data this file does not describe.
    fn error(self) -> Error {
        match self {
            Self::DslrA100 => unsupported("stored as only the DSLR-A100 stores it"),
            Self::Unreadable {
                kind: ErrorKind::LimitExceeded,
                offset,
            } => Error::limit(
                "a limit stopped the reading of the file before its raw data's directory",
                offset,
            ),
            Self::Unreadable { offset, .. } => Error::malformed(
                "no directory of the raw file describes raw data of a width and a height",
                offset,
            ),
        }
    }
}

/// The error of raw data that is `name`, a phrase that says how it is
/// stored.
fn unsupported(name: &str) -> Error {
    Error::unsupported(format!(
        "the raw data is {name}, which this version does not decode"
    ))
}

/// How a file lays its raw samples out: one for each row of the tables in
/// the format notes, and two for data that fits none of them, or more than
/// one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Layout {
    /// One 14-bit sample to each 16-bit word, in words of this byte order.
    Words(ByteOrder),
    /// Nikon's High Efficiency and High Efficiency\*, a form of JPEG XS.
    HighEfficiency,
    /// The red, green and blue of a film scanner's pixels.
    ScannerRgb,
    /// Nikon's Huffman-coded differences.
    NikonHuffman,
    /// 12-bit samples, ten to 16 bytes, the last a pad byte: the D100's.
    NikonPacked12Padded,
    /// 12-bit samples at 1.5 bytes each, in rows with no padding.
    NikonPacked12,
    /// The same in rows padded to 16 bytes.
    NikonPacked12Rows,
    /// 14-bit samples packed in rows padded to 16 bytes.
    NikonPacked14,
    /// Three such frames, one after the other.
    NikonPacked14Frames,
    /// Nikon's small raw: YCbCr, 3 bytes a pixel.
    NikonSmall,
    /// One sample to each 16-bit word, compressed by the directory's word or
    /// not of 14 bits by its BitsPerSample, as Nikon's compact cameras
    /// store samples of 12 bits.
    NikonWords,
    /// The wavelet codec of ARW 6.0.
    SonyArw6,
    /// Tiles of lossless JPEG that hold a color filter array.
    SonyLossless,
    /// Tiles of lossless JPEG that hold YCbCr: a medium or a small raw.
    SonyLosslessYCbCr,
    /// Four samples a pixel, merged from several shots: an ARQ file.
    SonyFourSamples,
    /// The encrypted samples of an SRF file.
    SonyEncrypted,
    /// Sony's blocks of 16 samples in 16 bytes.
    SonyBlocks,
    /// 12-bit samples at 1.5 bytes each.
    SonyPacked12,
    /// The coded differences of the earliest ARW files, by columns.
    SonyArw1,
    /// Data whose size fits more than one row of the table.
    Several,
    /// Data that fits no row of the table.
    Unknown,
}

impl Layout {
    /// What a refusal says the raw data is, after "the raw data is".
    fn name(self) -> &'static str {
        match self {
            Self::Words(_) => "14-bit samples in 16-bit words",
            Self::HighEfficiency => "compressed as High Efficiency",
            Self::ScannerRgb => "a film scanner's RGB pixels",
            Self::NikonHuffman => "compressed with Nikon's Huffman codes",
            Self::NikonPacked12Padded => "12-bit samples packed ten to 16 bytes",
            Self::NikonPacked12 => "12-bit samples in 1.5 bytes each",
            Self::NikonPacked12Rows => "12-bit samples in rows padded to 16 bytes",
            Self::NikonPacked14 => "14-bit samples in rows padded to 16 bytes",
            Self::NikonPacked14Frames => "three frames of packed 14-bit samples",
            Self::NikonSmall => "a small raw in YCbCr",
            Self::NikonWords => "16-bit words other than uncompressed 14-bit samples",
            Self::SonyArw6 => "compressed as ARW 6.0",
            Self::SonyLossless => "compressed as lossless JPEG tiles",
            Self::SonyLosslessYCbCr => "a YCbCr raw in lossless JPEG tiles",
            Self::SonyFourSamples => "four samples a pixel, merged from several shots",
            Self::SonyEncrypted => "encrypted, as in SRF files",
            Self::SonyBlocks => "compressed in Sony's blocks of 16 samples",
            Self::SonyPacked12 => "12-bit samples in 1.5 bytes each",
            Self::SonyArw1 => "compressed as in the first ARW files",
            Self::Several => "of a size that fits more than one known layout",
            Self::Unknown => "in a layout raw-files does not know",
        }
    }
}
