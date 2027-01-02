// SPDX-License-Identifier: GPL-3.0-or-later

//! The decoder of raw data: from the directory that describes it to a
//! [`RawImage`] (ADR026).
//!
//! The parts, in the order they are used:
//!
//! - [`RawDirectories`] is what a file's handle keeps from when it was
//!   opened: the directory of each raw frame, the first of which is the one
//!   [`Metadata::raw_size`](crate::Metadata::raw_size) comes from, and what
//!   its maker records elsewhere about how the data is stored.
//! - Each maker's table tells how the data is laid out, by the directory's
//!   tags and the size of the data: [`nef::raw_layout`] and
//!   [`arw::raw_layout`]. A DNG's is told by its specification
//!   ([`dng::raw_layout`]), and a CR2's by the header of its JPEG
//!   ([`cr2::raw_layout`]). A table gives a [`Layout`], one for each row of the
//!   format notes, whether or not the crate decodes it.
//! - [`RawDirectories::read`] matches on the layout once. Each layout the
//!   crate decodes has an arm of its own, which calls its decoder:
//!   [`words`], [`packed`], [`nikon_huffman`], [`sony_arw1`], [`sony_blocks`],
//!   [`sony_tiles`], [`canon_slices`] or [`dng_pieces`]. The others share the last
//!   arm, which refuses them by name.
//! - Nikon's High Efficiency has an arm in each build. With the Cargo feature
//!   `jpeg-xs`, `high_efficiency` decodes it. Without it, the refusal names the
//!   feature.
//! - [`strips`] reads where the data lies, for the tables and the decoders,
//!   [`bits`] the bits of codes of any length, [`lossless_jpeg`] a lossless
//!   JPEG, and [`pattern`] the color filter array's pattern. A decoder takes the
//!   memory for its samples from [`sample_buffer`], or for three planes from
//!   [`sample_buffers`], which hold it to the cap, and counts what is not sound in a [`Damage`].
//! - [`nef::raw_pattern`] puts right the pattern of the two bodies whose tag is
//!   wrong.
//! - [`Maker::set_levels`] adds the levels and the gains a file records to
//!   its image, whichever decoder gave it, and a DNG's active area, layout and opcode
//!   lists.
//!   [`gains`] turns recorded numbers into gains, for every maker. Then [`MeasuredLevels`] adds the levels
//!   raw-files measured, where the file records none, and `read` adds the
//!   picture's place.
//!
//! Every number read from the file is checked before it is used. A wrong
//! structure is `Malformed`, and gives no image. Damage inside the data does
//! not fail the read: the image reports it. A layout that is not decoded is
//! `Unsupported`, and costs the file nothing else: its previews and its
//! metadata were read when it was opened.
//!
//! The format notes give each layout and the files that show it
//! (`docs/formats/nef/raw-data.md`, `docs/formats/arw/raw-data.md`,
//! `docs/formats/cr2/raw-data.md` and `docs/formats/dng/raw-data.md`).

mod bits;
mod canon_slices;
pub(super) mod dng_pieces;
pub(super) mod gains;
#[cfg(feature = "jpeg-xs")]
pub(crate) mod high_efficiency;
pub(crate) mod lossless_jpeg;
mod measured_levels;
mod nikon_huffman;
pub(super) mod packed;
pub(super) mod pattern;
pub(super) mod sony_arw1;
pub(super) mod sony_blocks;
pub(super) mod sony_tiles;
pub(crate) mod strips;
pub(super) mod words;

use std::io::{Read, Seek};

use self::dng_pieces::DngLayout;
use self::lossless_jpeg::HighestCategory;
use self::measured_levels::MeasuredLevels;
use self::packed::Packing;
use self::sony_arw1::Stream;
use self::words::Words;
use super::arw::encrypted_ifd::EncryptedIfd;
use super::makernote::nikon::cipher::Key;
use super::makernote::nikon::compression_block::CompressionBlock;
use super::makernote::{Cipher, canon, nikon, sony};
use super::{arw, cr2, dng, nef, standard_tags};
use crate::containers::tiff::tags::{EXIF_IFD, MAKER_NOTE, SUB_IFDS};
use crate::containers::tiff::{Held, Ifd, Link, Tree};
use crate::entries::{Entries, Lookup};
use crate::error::{Error, ErrorKind, Result};
use crate::geometry::{Rectangle, Size};
use crate::io::Source;
use crate::limits::Limits;
use crate::metadata::Metadata;
use crate::raw_frame::RawFrame;
use crate::raw_image::RawImage;
use crate::raw_image::raw_damage::RawDamage;
use crate::value_error::ValueError;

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
    pub(in crate::formats) const ROWS_PER_STRIP: Held<[u32; 1]> =
        Held::new(tags::ROWS_PER_STRIP, NUMBER);
    pub(in crate::formats) const TILE_WIDTH: Held<[u32; 1]> = Held::new(tags::TILE_WIDTH, NUMBER);
    pub(in crate::formats) const TILE_LENGTH: Held<[u32; 1]> = Held::new(tags::TILE_LENGTH, NUMBER);
    /// SonyRawFileType, which names the layout of Sony's raw data.
    pub(in crate::formats) const SONY_RAW_FILE_TYPE: Held<[u32; 1]> =
        Held::new(0x7000, &[FieldType::Short]);
}

/// The Compression of samples stored uncompressed, whatever the maker.
pub(super) const UNCOMPRESSED: u32 = 1;

/// The SonyRawFileType of the layout of the first ARW files, whose coding is
/// lossless, on every measured file that has a raw directory, and on no other.
pub(super) const SONY_ARW_1: u32 = 3;

/// The Model of the one camera whose raw files have no raw directory: its
/// IFD0 points at the samples themselves
/// (`docs/formats/arw/raw-data.md`, "Where the raw data lives").
const DSLR_A100: &str = "DSLR-A100";

/// The directory that describes a file's raw data, as the reader of the
/// standard tags chose it.
#[derive(Clone, Debug)]
pub(super) struct RawDirectory {
    /// How the walk reached it: IFD0 itself, a SubIFD, or in a CR2 the chain.
    pub(super) link: Link,
    /// The directory, whose entries say how the data is stored.
    pub(super) ifd: Ifd,
    /// Its ImageWidth and ImageLength. In a CR2 it is the raw size too, since most of
    /// those files have neither tag.
    pub(super) stored: Size,
    /// The raw size: neither side is zero. It is `stored`, unless the maker
    /// records the size of the raw data apart.
    pub(super) size: Size,
}

impl RawDirectory {
    /// The number the tag `rule` names holds, when it holds one.
    pub(super) fn number(&self, rule: Held<[u32; 1]>) -> Option<u32> {
        self.ifd.held(rule).map(|[number]| number)
    }
}

/// The maker of a raw file, whose table tells its layouts apart, with what
/// the maker's decoders read outside the raw directory.
#[derive(Debug)]
pub(super) enum Maker {
    /// Nikon ([`nef::raw_layout`]).
    Nikon {
        /// The file's MakerNote as it was looked up at open. It says how
        /// compressed data is to be read, and records what develops it.
        makernote: Lookup<nikon::MakerNote>,
        /// The key of the MakerNote's encrypted records, if the file gives
        /// one.
        key: Option<Key>,
    },
    /// Sony ([`arw::raw_layout`]).
    Sony {
        /// Where the encrypted directory of what develops the raw data is.
        /// `None` when the file has none: an SRF file or a DSLR-A100's.
        encrypted: Option<EncryptedIfd>,
    },
    /// None: the file is a DNG, whose own tags say all its raw data needs,
    /// whatever the camera.
    Dng {
        /// The version of the DNG specification that reading the raw data
        /// takes, when it is newer than the one raw-files follows
        /// ([`dng::newer_version`]).
        newer: Option<[u8; 4]>,
        /// What follows a code of the highest category in its lossless JPEG,
        /// which its version decides ([`dng::highest_category`]).
        highest: HighestCategory,
        /// Its first directory, which records the white balance as shot.
        first: Ifd,
    },
    /// Canon: the file is a CR2 ([`cr2::raw_layout`]).
    Canon {
        /// The file's MakerNote as it was looked up at open, which records what develops
        /// the raw data.
        makernote: Lookup<canon::MakerNote>,
    },
}

/// The curve that gave the samples of a mosaic, where one did. A level that the
/// file records is put on its steps.
#[derive(Debug)]
enum AppliedCurve {
    /// That of Sony's lossy compression.
    Sony(Box<sony_blocks::curve::Curve>),
    /// A DNG's linearization table, with the entries that a stored number
    /// reaches.
    Dng(dng_pieces::curve::Curve),
}

impl Maker {
    /// The maker of a file whose Nikon MakerNote is `makernote`, with what
    /// `cipher` holds to decrypt it. A NEF has no private directory.
    pub(super) fn nikon(
        makernote: Lookup<nikon::MakerNote>,
        cipher: Cipher,
        _private: Lookup<Ifd>,
    ) -> Self {
        let key = match cipher {
            Cipher::Nikon(key) => key,
            Cipher::None | Cipher::Sony => None,
        };
        Self::Nikon { makernote, key }
    }

    /// The maker of a file whose private directory, Sony's SR2Private, is
    /// `private`. Sony's MakerNote says nothing the raw data needs.
    pub(super) fn sony(
        _makernote: Lookup<sony::MakerNote>,
        _cipher: Cipher,
        private: Lookup<Ifd>,
    ) -> Self {
        Self::Sony {
            encrypted: private.found().as_ref().and_then(EncryptedIfd::locate),
        }
    }

    /// Sets the levels and the gains that the file of `image`, the raw data
    /// `raw` describes, records, read from `src` within `limits`, and a DNG's
    /// opcode lists. Those of NEF, ARW and CR2 files are for a mosaic alone. `model` is
    /// the camera's Model, and `curve` the one that gave the samples, if one did. A MakerNote or an
    /// encrypted directory that cannot be read costs the values, not the image.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    fn set_levels<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
        raw: &RawDirectory,
        model: Option<&str>,
        curve: Option<&AppliedCurve>,
        limits: &Limits,
        image: &mut RawImage,
    ) -> Result<()> {
        match (self, image) {
            (
                Self::Nikon {
                    makernote: Lookup::Found(makernote),
                    key,
                },
                RawImage::Mosaic(mosaic),
            ) => makernote.set_levels(src, *key, model, mosaic),
            (Self::Dng { first, .. }, image) => {
                let table = match curve {
                    Some(AppliedCurve::Dng(table)) => Some(table),
                    _ => None,
                };
                dng::raw_levels::set_levels(src, raw, first, table, image)?;
                dng::opcode_lists::set_opcode_lists(src, &raw.ifd, image)
            }
            (Self::Sony { encrypted }, RawImage::Mosaic(mosaic)) => {
                let curve = match curve {
                    Some(AppliedCurve::Sony(curve)) => Some(&**curve),
                    _ => None,
                };
                arw::raw_levels::set_levels(src, &raw.ifd, *encrypted, curve, limits, mosaic)
            }
            (
                Self::Canon {
                    makernote: Lookup::Found(makernote),
                },
                RawImage::Mosaic(mosaic),
            ) => makernote.set_levels(src, mosaic),
            (Self::Nikon { .. } | Self::Sony { .. } | Self::Canon { .. }, _) => Ok(()),
        }
    }

    /// The block of the MakerNote that says how the raw data is compressed,
    /// read from `src`. `None` when the file has none.
    ///
    /// # Errors
    ///
    /// - `Malformed` or `LimitExceeded`, as the MakerNote was left out for,
    ///   when its directory could not be read, and as for
    ///   [`nikon::MakerNote::compression_block`];
    /// - `Io` when the reader fails.
    fn compression_block<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
    ) -> Result<Option<CompressionBlock>> {
        let Self::Nikon { makernote, .. } = self else {
            return Ok(None);
        };
        match makernote {
            Lookup::Found(makernote) => makernote.compression_block(src),
            Lookup::Skipped(skipped) => {
                let offset = skipped.offset().unwrap_or_default();
                Err(match skipped.kind() {
                    ErrorKind::LimitExceeded => Error::limit(
                        "a limit stopped the reading of the MakerNote, which says how \
                         the raw data is compressed",
                        offset,
                    ),
                    _ => Error::malformed(
                        "the MakerNote, which says how the raw data is compressed, \
                         cannot be read",
                        offset,
                    ),
                })
            }
            Lookup::Absent => Ok(None),
        }
    }
}

/// What describes a file's raw data.
#[derive(Debug)]
enum RawData {
    /// A directory, as in every file but a DSLR-A100's.
    Directory(RawDirectory),
    /// A DSLR-A100's tags and block, already read into what its decoder needs.
    DslrA100(Stream),
}

impl RawData {
    /// Where the directory is that describes the data, for an error.
    fn offset(&self) -> u64 {
        match self {
            Self::Directory(raw) => raw.ifd.offset(),
            Self::DslrA100(stream) => stream.described_at,
        }
    }
}

/// Why a raw file gives no directory of raw data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Missing {
    /// It is a DSLR-A100's, which writes none, and what stands in for one is
    /// missing or is not that of the measured file.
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
    /// It is a CR2 whose header leads to no directory of raw data, or whose MakerNote
    /// does not give the size of the data.
    Cr2 {
        /// Where IFD0 is.
        offset: u64,
    },
}

/// What the handle of a raw file keeps to read its raw data later: the
/// directory that describes each raw frame, and what its maker records
/// elsewhere.
#[derive(Debug)]
pub(crate) struct RawDirectories {
    maker: Maker,
    /// The camera's Model, as the metadata records it: two of Sony's bodies
    /// and Nikon's compact cameras store their raw data in a way no tag of
    /// the raw directory says, and one of Nikon's records gains that are not
    /// its raw data's.
    model: Option<String>,
    /// The levels measured on files such as this one, if any were. None were on
    /// a DNG.
    measured: Option<&'static MeasuredLevels>,
    /// The raw frames, as a caller sees them.
    frames: Vec<RawFrame>,
    /// What describes each of `frames`, at the same position. Only
    /// [`push`](Self::push) adds to the two, one item to each, so that they
    /// cannot fall out of step.
    raw: Vec<RawData>,
    /// Why there is no raw frame, for a file that has none.
    missing: Missing,
    /// Where the picture lies in the first raw frame, checked against its
    /// size: the rectangle whose size
    /// [`Metadata::image_size`](crate::Metadata::image_size) gives. Another
    /// frame's is found with its raw data ([`later_crop`](Self::later_crop)).
    crop: Option<Rectangle>,
}

impl RawDirectories {
    /// What to keep of a file of `maker` whose IFDs are `tree`, listed in
    /// `entries`, whose metadata is `metadata`. Each directory of `raw`
    /// describes a raw frame, and is named as `entries` names it. The picture
    /// lies at `crop` in the first.
    pub(super) fn new(
        maker: Maker,
        raw: Vec<RawDirectory>,
        crop: Option<Rectangle>,
        tree: &Tree,
        entries: &Entries,
        metadata: &Metadata,
    ) -> Self {
        let model = metadata.camera.recorded_model.clone();
        let missing = if matches!(maker, Maker::Sony { .. }) && model.as_deref() == Some(DSLR_A100)
        {
            Missing::DslrA100
        } else if matches!(maker, Maker::Canon { .. }) {
            // Its raw directory is in the chain, and its raw size in the MakerNote, which
            // the Exif directory leads to. A cap that left out one of them says why.
            let hides = |tag| matches!(tag, None | Some(EXIF_IFD | MAKER_NOTE));
            let mut skipped = entries.skipped_directories().iter();
            let skipped = skipped
                .find(|skipped| skipped.kind() == ErrorKind::LimitExceeded && hides(skipped.tag()));
            match skipped {
                Some(skipped) => Missing::Unreadable {
                    kind: skipped.kind(),
                    offset: skipped.offset().unwrap_or(tree.ifd0().offset()),
                },
                None => Missing::Cr2 {
                    offset: tree.ifd0().offset(),
                },
            }
        } else {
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
        };
        // Those are of the samples as the camera stores them. A DNG can have
        // another scale, and its specification says what its levels are.
        let measured = match maker {
            Maker::Dng { .. } => None,
            _ => MeasuredLevels::of(metadata),
        };
        let mut directories = Self {
            maker,
            model,
            measured,
            frames: Vec::with_capacity(raw.len()),
            raw: Vec::with_capacity(raw.len()),
            missing,
            crop,
        };
        for raw in raw {
            let directory = entries.directory_at(raw.ifd.offset());
            directories.push(RawFrame::new(raw.size, directory), RawData::Directory(raw));
        }
        directories
    }

    /// Whether the file is a DSLR-A100's and has no directory of raw data.
    pub(super) fn is_dslr_a100_without_directory(&self) -> bool {
        self.frames.is_empty() && self.missing == Missing::DslrA100
    }

    /// Takes `stream` for the raw data of a DSLR-A100's file, which has no
    /// directory of raw data: its one raw frame.
    pub(super) fn set_stream(&mut self, stream: Stream) {
        self.push(RawFrame::new(stream.size, None), RawData::DslrA100(stream));
    }

    /// Adds `frame`, which `raw` describes, after those added before.
    fn push(&mut self, frame: RawFrame, raw: RawData) {
        self.frames.push(frame);
        self.raw.push(raw);
    }

    /// The file's raw frames, in the order of its directories. No two are
    /// equal, since each has a directory of its own.
    pub(crate) fn frames(&self) -> &[RawFrame] {
        &self.frames
    }

    /// Decodes the first raw frame from `src`, the file these directories
    /// came from, within `limits`.
    ///
    /// # Errors
    ///
    /// - `Unsupported` when its layout is not decoded, with a message that
    ///   names the layout, or when a DNG takes a reader of a newer version of
    ///   its specification, with a message that names the version;
    /// - `Malformed` when the file has no raw directory, or when the
    ///   directory contradicts itself or the file;
    /// - `LimitExceeded` when a cap stopped the walk before the raw
    ///   directory, when a list of strips or tiles is longer than the cap on one
    ///   value, or when the samples would take more bytes than the cap on
    ///   them;
    /// - either of the two for a MakerNote that should say how the data is
    ///   compressed and could not be read;
    /// - `Io` when the reader fails.
    pub(crate) fn read<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
        limits: &Limits,
    ) -> Result<RawImage> {
        // Before the directory: a newer version may describe its raw data in
        // a way that raw-files does not find.
        self.check_version()?;
        let first = self.raw.first().ok_or_else(|| self.missing.error())?;
        let image = self.decode(src, first, limits)?;
        placed(image, self.crop, first)
    }

    /// Decodes `frame` from `src`, as [`read`](Self::read) does the first.
    ///
    /// The frame is found by what it says of itself, its size and its
    /// directory. So one that another file gave reads this file's frame that
    /// says the same.
    ///
    /// # Errors
    ///
    /// - `Malformed`, with no offset, when no frame of this file is equal to
    ///   `frame`. That comes first, whether or not this file's raw data could
    ///   be decoded;
    /// - as for [`read`](Self::read).
    pub(crate) fn read_frame<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
        frame: &RawFrame,
        limits: &Limits,
    ) -> Result<RawImage> {
        let mut described = self.frames.iter().zip(&self.raw);
        let (_, raw) = described
            .find(|&(listed, _)| listed == frame)
            .ok_or_else(foreign_frame)?;
        if self.frames.first() == Some(frame) {
            return self.read(src, limits);
        }
        self.check_version()?;
        let image = self.decode(src, raw, limits)?;
        let crop = match raw {
            RawData::Directory(raw) => self.later_crop(src, raw)?,
            RawData::DslrA100(_) => None,
        };
        placed(image, crop, raw)
    }

    /// Where the picture lies in a raw frame after the first, which `raw`
    /// describes.
    ///
    /// - A DNG's own tags say it for each frame ([`standard_tags::dng_crop`]).
    /// - In a CR2, Canon's SensorInfo gives the picture's place in an image of the
    ///   size that it gives too, which is the first frame's. So it holds for a second
    ///   one of that size, and says nothing of one of another size.
    /// - No other format has a second frame.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    fn later_crop<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
        raw: &RawDirectory,
    ) -> Result<Option<Rectangle>> {
        match self.maker {
            Maker::Dng { .. } => standard_tags::dng_crop(src, &raw.ifd, raw.size),
            Maker::Canon { .. } => {
                let first = self.frames.first().map(RawFrame::size);
                Ok(self.crop.filter(|_| first == Some(raw.size)))
            }
            Maker::Nikon { .. } | Maker::Sony { .. } => Ok(None),
        }
    }

    /// Refuses the raw data of a DNG that takes a reader of a newer version of
    /// the specification.
    ///
    /// # Errors
    ///
    /// `Unsupported`, with the version.
    fn check_version(&self) -> Result<()> {
        match self.maker {
            Maker::Dng {
                newer: Some(version),
                ..
            } => Err(dng::too_new(version)),
            _ => Ok(()),
        }
    }

    /// Decodes the raw data that `raw` describes from `src`, within `limits`,
    /// with its levels, recorded or measured.
    ///
    /// # Errors
    ///
    /// As for [`read`](Self::read).
    fn decode<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
        raw: &RawData,
        limits: &Limits,
    ) -> Result<RawImage> {
        let mut image = match raw {
            RawData::Directory(raw) => self.read_directory(src, raw, limits)?,
            RawData::DslrA100(stream) => {
                RawImage::Mosaic(sony_arw1::decode_stream(src, stream, limits)?)
            }
        };
        if let (RawImage::Mosaic(mosaic), Some(measured)) = (&mut image, self.measured) {
            measured
                .complete(mosaic)
                .map_err(contradiction_at(raw.offset()))?;
        }
        Ok(image)
    }

    /// Decodes the raw data that the directory `raw` describes from `src`,
    /// within `limits`, with the levels and the gains the file records.
    ///
    /// # Errors
    ///
    /// As for [`read`](Self::read).
    fn read_directory<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
        raw: &RawDirectory,
        limits: &Limits,
    ) -> Result<RawImage> {
        let layout = match &self.maker {
            Maker::Nikon { .. } => nef::raw_layout::layout(src, raw, self.model.as_deref())?,
            Maker::Sony { .. } => arw::raw_layout::layout(src, raw, self.model.as_deref())?,
            Maker::Dng { .. } => dng::raw_layout::layout(src, raw)?,
            Maker::Canon { .. } => cr2::raw_layout::layout(src, raw)?,
        };
        let mut curve = None;
        // An arm for each layout the crate decodes, before the last.
        let mut image = match layout {
            Layout::Words(words) => RawImage::Mosaic(words::decode(src, raw, words, limits)?),
            Layout::Packed(packing) => RawImage::Mosaic(packed::decode(src, raw, packing, limits)?),
            Layout::NikonFields => RawImage::Mosaic(packed::decode_fields(src, raw, limits)?),
            Layout::NikonYCbCr => RawImage::YCbCr(packed::decode_ycbcr(src, raw, limits)?),
            Layout::NikonHuffman => {
                let block = self.maker.compression_block(src)?;
                RawImage::Mosaic(nikon_huffman::decode(src, raw, block.as_ref(), limits)?)
            }
            Layout::CanonMosaic => {
                RawImage::Mosaic(canon_slices::mosaic::decode(src, raw, limits)?)
            }
            Layout::SonyArw1 => RawImage::Mosaic(sony_arw1::decode(src, raw, limits)?),
            Layout::SonyBlocks => {
                let of_codes = sony_blocks::curve::Curve::read(src, raw)?;
                let mosaic = sony_blocks::decode(src, raw, &of_codes, limits)?;
                curve = Some(AppliedCurve::Sony(Box::new(of_codes)));
                RawImage::Mosaic(mosaic)
            }
            Layout::SonyLosslessYCbCr => {
                RawImage::YCbCr(sony_tiles::ycbcr::decode(src, raw, limits)?)
            }
            Layout::SonyLossless => RawImage::Mosaic(sony_tiles::mosaic::decode(src, raw, limits)?),
            Layout::Dng(layout) => {
                let highest = match self.maker {
                    Maker::Dng { highest, .. } => highest,
                    _ => HighestCategory::NoBits,
                };
                let (image, table) = dng_pieces::decode(src, raw, layout, highest, limits)?;
                curve = table.map(AppliedCurve::Dng);
                image
            }
            #[cfg(feature = "jpeg-xs")]
            Layout::HighEfficiency => RawImage::Mosaic(high_efficiency::decode(src, raw, limits)?),
            #[cfg(not(feature = "jpeg-xs"))]
            Layout::HighEfficiency => return Err(left_out(layout.name(), "jpeg-xs")),
            refused => return Err(unsupported(refused.name())),
        };
        let model = self.model.as_deref();
        if let (Maker::Nikon { .. }, RawImage::Mosaic(mosaic)) = (&self.maker, &mut image)
            && let Some(pattern) = nef::raw_pattern::of_samples(model, mosaic.pattern())
        {
            mosaic.set_pattern(pattern);
        }
        self.maker
            .set_levels(src, raw, model, curve.as_ref(), limits, &mut image)?;
        Ok(image)
    }
}

/// `image`, which `raw` describes, with its picture at `crop`.
///
/// # Errors
///
/// `Malformed` when the picture does not lie in the image.
fn placed(mut image: RawImage, crop: Option<Rectangle>, raw: &RawData) -> Result<RawImage> {
    if let Some(crop) = crop {
        match &mut image {
            RawImage::Mosaic(mosaic) => mosaic.set_default_crop(crop),
            RawImage::YCbCr(image) => image.set_default_crop(crop),
            RawImage::LinearRaw(image) => image.set_default_crop(crop),
            RawImage::Monochrome(image) => image.set_default_crop(crop),
        }
        .map_err(contradiction_at(raw.offset()))?;
    }
    Ok(image)
}

/// The error of a read of a raw frame that the file does not have.
pub(crate) fn foreign_frame() -> Error {
    Error::of_another_file("the raw frame is not one of this file's")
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
                "a limit stopped the reading of the file before all that describes its raw data",
                offset,
            ),
            Self::Unreadable { offset, .. } => Error::malformed(
                "no directory of the raw file describes raw data of a width and a height",
                offset,
            ),
            Self::Cr2 { offset } => Error::malformed(
                "the CR2's header leads to no directory of raw data, or its MakerNote gives \
                 no size of the data",
                offset,
            ),
        }
    }
}

/// The error of raw data that is `name`, a phrase that says how it is
/// stored.
pub(super) fn unsupported(name: &str) -> Error {
    Error::unsupported(format!(
        "the raw data is {name}, which this version does not decode"
    ))
}

/// The error of raw data that is `name`, a phrase that says how it is stored,
/// where the decoder of it is behind the Cargo feature `feature`, which is off.
#[cfg(not(feature = "jpeg-xs"))]
fn left_out(name: &str, feature: &str) -> Error {
    Error::unsupported(format!(
        "the raw data is {name}, which this build does not decode: the Cargo feature \
         `{feature}` is off"
    ))
}

/// What turns the refusal of a value of a raw image into the error of the
/// file whose raw data `raw` describes. The decoders check what they read
/// before they build an image from it, so no file is known to reach this.
fn contradiction(raw: &RawDirectory) -> impl Fn(ValueError) -> Error {
    contradiction_at(raw.ifd.offset())
}

/// [`contradiction`] for raw data that something at byte `offset` of the file
/// describes.
fn contradiction_at(offset: u64) -> impl Fn(ValueError) -> Error {
    move |refused| Error::malformed(refused.to_string(), offset)
}

/// An empty buffer with room for `count` samples. With [`sample_buffers`], it is
/// the one place where a decoder allocates by the size a file declares.
/// `offset` is where the raw data starts, for the error.
///
/// # Errors
///
/// `LimitExceeded` when the samples would take more bytes than
/// [`Limits::max_raw_image_bytes`], before anything is allocated, or more
/// than this platform can give.
fn sample_buffer(count: u64, limits: &Limits, offset: u64) -> Result<Vec<u16>> {
    sample_buffers([count], limits, offset).map(|[samples]| samples)
}

/// Empty buffers with room for `counts` samples, one a plane: as
/// [`sample_buffer`], under one cap for them all.
///
/// # Errors
///
/// As for [`sample_buffer`].
fn sample_buffers<const PLANES: usize>(
    counts: [u64; PLANES],
    limits: &Limits,
    offset: u64,
) -> Result<[Vec<u16>; PLANES]> {
    let bytes = counts
        .iter()
        .try_fold(0_u64, |sum, &count| sum.checked_add(count))
        .and_then(|count| count.checked_mul(size_of::<u16>() as u64));
    if bytes.is_none_or(|bytes| bytes > limits.max_raw_image_bytes()) {
        return Err(Error::limit(
            "the raw image is larger than max_raw_image_bytes allows",
            offset,
        ));
    }
    let too_large = || Error::limit("the raw image is too large for this platform", offset);
    let mut planes = [const { Vec::new() }; PLANES];
    for (samples, count) in planes.iter_mut().zip(counts) {
        let count = usize::try_from(count).map_err(|_| too_large())?;
        samples.try_reserve_exact(count).map_err(|_| too_large())?;
    }
    Ok(planes)
}

/// The damage a decoder meets, counted as it goes.
#[derive(Debug, Default)]
struct Damage {
    out_of_range: u64,
    missing: u64,
    /// Where the first damage was met.
    offset: Option<u64>,
}

impl Damage {
    /// Counts a sample whose value at byte `offset` of the file was out of
    /// range, and was given the nearest value in it.
    fn out_of_range(&mut self, offset: u64) {
        self.out_of_range += 1;
        self.offset.get_or_insert(offset);
    }

    /// Counts `count` such samples, the first of them at the byte that `offset`
    /// finds. It is asked only for the first damage of the image.
    fn several_out_of_range(&mut self, count: u64, offset: impl FnOnce() -> u64) {
        self.out_of_range += count;
        self.offset.get_or_insert_with(offset);
    }

    /// Counts the `count` samples left zero because the data ends, or cannot
    /// be read on, at byte `offset` of the file.
    fn missing(&mut self, count: u64, offset: u64) {
        self.missing += count;
        self.offset.get_or_insert(offset);
    }

    /// What to say of it on the image; `None` when the decoder met none.
    fn report(self) -> Option<RawDamage> {
        let damage = RawDamage::new(self.out_of_range, self.missing).ok()?;
        Some(match self.offset {
            Some(offset) => damage.with_offset(offset),
            None => damage,
        })
    }
}

/// How a file lays its raw samples out: one for each row of the tables in the
/// NEF and the ARW notes, and five more. One is for all the packed data that is
/// decoded, one for such data in two fields, one for Nikon's small raw where
/// it is, and two for data that fits no row, or more than one. A DNG's are fewer
/// than its notes have rows: one for each way to refuse it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Layout {
    /// One sample to each 16-bit word.
    Words(Words),
    /// Samples of 12 or 14 bits with no bits between them, of either maker.
    Packed(Packing),
    /// Packed samples of 12 bits, the even rows first and then the odd ones: the
    /// NEF files of Nikon's first compact cameras.
    NikonFields,
    /// Nikon's High Efficiency and High Efficiency\*, a form of JPEG XS.
    HighEfficiency,
    /// The red, green and blue of a film scanner's pixels.
    ScannerRgb,
    /// Nikon's Huffman-coded differences.
    NikonHuffman,
    /// The size of the D100's 12-bit samples, ten to 16 bytes, in a file
    /// that is not known to pack them so.
    NikonPacked12Padded,
    /// The size of 12-bit samples at 1.5 bytes each, in rows with no padding,
    /// in a file that is not known to pack them as [`Layout::Packed`] does.
    NikonPacked12,
    /// The same in rows padded to 16 bytes.
    NikonPacked12Rows,
    /// The size of 14-bit samples in rows padded to 16 bytes, in a file that
    /// is not known to pack them so.
    NikonPacked14,
    /// Three such frames, one after the other.
    NikonPacked14Frames,
    /// Nikon's small raw: YCbCr, 3 bytes a pixel.
    NikonYCbCr,
    /// The size of that, in a file that is not known to hold it.
    NikonSmall,
    /// The size of one sample to each 16-bit word, in a file that is not known to
    /// hold them as [`Layout::Words`] does.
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
    /// The coded differences of the first ARW files, by columns.
    SonyArw1,
    /// A DNG's mosaic or linear raw, uncompressed or as JPEG that should be
    /// lossless.
    Dng(DngLayout),
    /// A DNG's samples in blocks (SubTileBlockSize), where the specification does
    /// not say how those lie.
    DngBlocks,
    /// JPEG with loss, in a DNG that names it so.
    DngLossyJpeg,
    /// JPEG XL, in a DNG.
    DngJpegXl,
    /// VC-5, in a DNG of a GoPro camera: a GPR file.
    DngVc5,
    /// The floating-point numbers of a DNG.
    DngFloatingPoint,
    /// The whole numbers of a DNG that fit in no 16 bits, or have fewer than the
    /// 8 that the specification asks for.
    DngOtherDepth,
    /// A CR2's mosaic: lossless JPEG of two or four components.
    CanonMosaic,
    /// A CR2's small raw: luma and two color differences, in lossless JPEG.
    CanonSmallRaw,
    /// Data whose size fits more than one row of the table.
    Several,
    /// Data that fits no row of the table.
    Unknown,
}

impl Layout {
    /// What a refusal says the raw data is, after "the raw data is".
    fn name(self) -> &'static str {
        match self {
            Self::Words(_) => "samples in 16-bit words",
            Self::Packed(_) => "packed samples",
            Self::NikonFields => "packed samples in two fields",
            Self::HighEfficiency => "compressed as High Efficiency",
            Self::ScannerRgb => "a film scanner's RGB pixels",
            Self::NikonHuffman => "compressed with Nikon's Huffman codes",
            Self::NikonPacked12Padded => "12-bit samples packed ten to 16 bytes",
            Self::NikonPacked12 => "12-bit samples in 1.5 bytes each",
            Self::NikonPacked12Rows => "12-bit samples in rows padded to 16 bytes",
            Self::NikonPacked14 => "14-bit samples in rows padded to 16 bytes",
            Self::NikonPacked14Frames => "three frames of packed 14-bit samples",
            Self::NikonYCbCr => "a small raw in YCbCr",
            Self::NikonSmall => "3 bytes a pixel, the size of a small raw in YCbCr",
            Self::NikonWords => "16-bit words other than uncompressed 14-bit samples",
            Self::SonyArw6 => "compressed as ARW 6.0",
            Self::SonyLossless => "compressed as lossless JPEG tiles",
            Self::SonyLosslessYCbCr => "a YCbCr raw in lossless JPEG tiles",
            Self::SonyFourSamples => "four samples a pixel, merged from several shots",
            Self::SonyEncrypted => "encrypted, as in SRF files",
            Self::SonyBlocks => "compressed in Sony's blocks of 16 samples",
            Self::SonyArw1 => "compressed as in the first ARW files",
            Self::Dng(_) => "a DNG's, of whole numbers without loss",
            Self::DngBlocks => "a DNG's, in blocks that its specification does not describe",
            Self::DngLossyJpeg => "a DNG's, compressed as JPEG with loss",
            Self::DngJpegXl => "a DNG's, compressed as JPEG XL",
            Self::DngVc5 => "VC-5, the compression of GoPro's GPR files",
            Self::DngFloatingPoint => "a DNG's, in floating-point numbers",
            Self::DngOtherDepth => "a DNG's, of a depth other than 8 to 16 bits",
            Self::CanonMosaic => "a CR2's mosaic, in lossless JPEG",
            Self::CanonSmallRaw => "a CR2's small raw, in lossless JPEG",
            Self::Several => "of a size that fits more than one known layout",
            Self::Unknown => "in a layout raw-files does not know",
        }
    }
}

#[cfg(test)]
mod tests;
