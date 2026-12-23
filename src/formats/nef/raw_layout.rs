// SPDX-License-Identifier: GPL-3.0-or-later

//! How a NEF or NRW file lays its raw samples out: the table of the NEF
//! notes (`docs/formats/nef/raw-data.md`, "Telling the layouts apart").
//!
//! No tag names the layout. Compression 34713 covers Huffman codes, High
//! Efficiency and packed samples alike, and most files of Compression 1
//! hold no NEFCompression. So the data's first bytes and its size decide,
//! as the notes measured them on 289 files. For packed samples and the small
//! raw, the file's byte order, its Compression and its Model decide with them.

use std::io::{Read, Seek};

use crate::containers::tiff::{Held, Link};
use crate::error::Result;
use crate::formats::preview_finder::{CFA, RGB};
use crate::formats::raw_decoder::packed::Packing;
use crate::formats::raw_decoder::strips::Strips;
use crate::formats::raw_decoder::words::Words;
use crate::formats::raw_decoder::{Layout, RawDirectory, UNCOMPRESSED, rules};
use crate::formats::standard_tags::{Candidate, recorded_model};
use crate::geometry::Size;
use crate::io::{ByteOrder, Source};

/// The Compression of Nikon's own layouts.
const NIKON_COMPRESSED: u32 = 34713;

/// The first bytes of High Efficiency data: the two markers that start a
/// JPEG XS stream.
const HIGH_EFFICIENCY: [u8; 4] = [0xFF, 0x10, 0xFF, 0x50];

/// How the Model of a DSLR, a Z or a Nikon 1 body starts. A film scanner's
/// starts with `Nikon`.
const NIKON: &str = "NIKON ";

/// How the Model of a compact camera starts, but that of the first ones, such
/// as `E5700`.
const COOLPIX: &str = "COOLPIX ";

/// What the length of the data of three compact cameras is a multiple of
/// ([`has_tail`]).
const TAIL_BLOCK: u128 = 4096;

/// The Models of the first compact cameras, whose raw data is in two fields:
/// those that a file shows (samples 212, 4456, 2082 and 2769). No tag says so, and
/// a file of another such body would come out with its rows out of place.
const IN_FIELDS: [&str; 4] = ["E5400", E5700, "E8400", "E8800"];

/// The Model of the one body that writes a small copy of its raw data without
/// saying that it is reduced (sample 4456).
const E5700: &str = "E5700";

/// The size of the raw data that `candidate` describes: the IFD's ImageWidth
/// and ImageLength.
///
/// `None` for an E5700's IFD that is not the second SubIFD, where that body
/// describes its raw data. The first SubIFD is a small copy's. It is the
/// largest left when the second cannot be read, and must not stand in for it.
/// The Model is read only for an IFD in another place, which few files have.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn raw_size<R: Read + Seek>(
    src: &mut Source<R>,
    candidate: Candidate<'_>,
) -> Result<Option<Size>> {
    let is_second = matches!(
        candidate.link,
        Link::Sub {
            parent: 0,
            index: 1
        }
    );
    let is_copy = !is_second && recorded_model(src, candidate.ifd0)?.as_deref() == Some(E5700);
    Ok((!is_copy).then_some(candidate.stored))
}

/// The layout of the raw data that `raw` describes, read from `src`, in a
/// file whose Model is `model`.
///
/// High Efficiency is told first, by its first bytes, whatever the rest of
/// the directory says, so that no other reader is ever given it. Then:
///
/// - a directory whose PhotometricInterpretation is RGB is a film
///   scanner's; one that is no color filter array is of no known layout;
/// - else the size of the data decides ([`by_size`]). A size of packed
///   samples does not say in which order their bits are, and [`of_a_body`]
///   does, or [`of_a_compact`].
///
/// # Errors
///
/// As for [`Strips::read`].
pub(in crate::formats) fn layout<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
    model: Option<&str>,
) -> Result<Layout> {
    let strips = Strips::read(src, raw)?;
    let first = strips.first();
    let head_len = first.len.min(HIGH_EFFICIENCY.len() as u64);
    if src.bytes(first.offset, head_len)? == HIGH_EFFICIENCY {
        return Ok(Layout::HighEfficiency);
    }
    let number = |rule: Held<[u32; 1]>| raw.number(rule);
    match number(rules::PHOTOMETRIC_INTERPRETATION) {
        Some(CFA) => {}
        Some(RGB) => return Ok(Layout::ScannerRgb),
        _ => return Ok(Layout::Unknown),
    }
    let compression = number(rules::COMPRESSION);
    Ok(match by_size(raw.size, strips.byte_len()) {
        // Only compact cameras' files of words say 12 (samples 912, 1425, 4337
        // and 5495).
        Layout::NikonWords
            if compression == Some(UNCOMPRESSED) && number(rules::BITS_PER_SAMPLE) == Some(14) =>
        {
            Layout::Words(Words::of_14_bits(raw.ifd.order()))
        }
        // Codes have no size of their own.
        Layout::Unknown if compression == Some(NIKON_COMPRESSED) => Layout::NikonHuffman,
        layout => {
            let is = |start| model.is_some_and(|model| model.starts_with(start));
            let decoded = if is(NIKON) {
                of_a_body(layout, raw.ifd.order(), compression)
            } else if is(COOLPIX) && number(rules::BITS_PER_SAMPLE) == Some(12) {
                let layout = match layout {
                    Layout::Unknown if has_tail(raw.size, &strips) => Layout::NikonPacked12,
                    layout => layout,
                };
                of_a_compact(layout, raw.ifd.order(), compression)
            } else if model.is_some_and(|model| IN_FIELDS.contains(&model)) {
                of_an_early_compact(raw, layout, compression)
            } else {
                None
            };
            decoded.unwrap_or(layout)
        }
    })
}

/// What `layout`, the size of packed samples or of a small raw, holds. The file
/// is in byte order `order`, and its raw directory has `compression`. `None` for
/// a combination that no measured file has, and for any other size.
///
/// It holds for the bodies whose Model starts with [`NIKON`] alone. A compact
/// camera's file can have the same tags and pack its samples in another way
/// ([`of_a_compact`]).
fn of_a_body(layout: Layout, order: ByteOrder, compression: Option<u32>) -> Option<Layout> {
    use ByteOrder::{Big, Little};
    let packing = match (layout, order, compression?) {
        (Layout::NikonSmall, Little, NIKON_COMPRESSED) => return Some(Layout::NikonYCbCr),
        (Layout::NikonPacked12, Big, UNCOMPRESSED) => Packing::TwelveBits(Big),
        (Layout::NikonPacked12 | Layout::NikonPacked12Rows, Little, NIKON_COMPRESSED) => {
            Packing::TwelveBits(Little)
        }
        (Layout::NikonPacked12Padded, Big, NIKON_COMPRESSED) => Packing::TwelveBitsWithPadByte,
        (Layout::NikonPacked14, Little, NIKON_COMPRESSED) => Packing::FourteenBits,
        _ => return None,
    };
    Some(Layout::Packed(packing))
}

/// What `layout`, the size of 12-bit samples at 1.5 or at 2 bytes each, holds in
/// the file of a compact camera whose Model starts with [`COOLPIX`]. The file is
/// in byte order `order`, says that its samples take 12 bits, and its raw
/// directory has `compression`. `None` for a combination that no measured file
/// has, and for any other size.
///
/// Every measured file is little-endian. Compression tells apart the two ways to
/// lay out each size:
///
/// - at 1.5 bytes, 32-bit words when uncompressed (samples 1621 and 3806 among
///   seven), and else packed samples in the order of a big-endian DSLR's, as
///   the P340's are (619);
/// - at 2 bytes, words that hold the sample as it is when uncompressed, as the
///   A1000's do (4337). Else, on the P330, P7700 and P7800 (912, 5495 and
///   1425), the words are big-endian and hold the sample in their upper 12 bits.
///   The lower four are not always zero. Where the camera filled in a sample with
///   the mean of its two neighbors, they hold the half. So the depth is 16.
fn of_a_compact(layout: Layout, order: ByteOrder, compression: Option<u32>) -> Option<Layout> {
    use ByteOrder::{Big, Little};
    Some(match (layout, order, compression?) {
        (Layout::NikonPacked12, Little, UNCOMPRESSED) => Layout::Packed(Packing::TwelveBitsInWords),
        (Layout::NikonPacked12, Little, NIKON_COMPRESSED) => {
            Layout::Packed(Packing::TwelveBits(Big))
        }
        (Layout::NikonWords, Little, UNCOMPRESSED) => Layout::Words(Words {
            order: Little,
            bit_depth: 12,
        }),
        (Layout::NikonWords, Little, NIKON_COMPRESSED) => Layout::Words(Words {
            order: Big,
            bit_depth: 16,
        }),
        _ => return None,
    })
}

/// What `layout`, the size of 12-bit samples at 1.5 bytes each, holds in the file
/// of a compact camera of [`IN_FIELDS`], whose raw directory is `raw` and has
/// `compression`: packed samples in two fields. `None` for a combination that
/// none of the four measured files has, and for any other size.
fn of_an_early_compact(
    raw: &RawDirectory,
    layout: Layout,
    compression: Option<u32>,
) -> Option<Layout> {
    let is_measured = raw.ifd.order() == ByteOrder::Little
        && compression == Some(UNCOMPRESSED)
        && raw.number(rules::BITS_PER_SAMPLE) == Some(12);
    (layout == Layout::NikonPacked12 && is_measured).then_some(Layout::NikonFields)
}

/// Whether `strips` hold samples of 12 bits at 1.5 bytes each for a grid of
/// `size`, and then a tail that fills them up to a multiple of [`TAIL_BLOCK`]
/// bytes. The one strip of the P6000, the P7000 and the P7100 does (samples 651,
/// 598 and 585). Their rows have no padding, and the tail holds no sample.
///
/// It is asked after the sizes of every other layout, and where no other fits.
fn has_tail(size: Size, strips: &Strips) -> bool {
    let samples = u128::from(size.width) * 3 * u128::from(size.height);
    samples.is_multiple_of(2)
        && strips.iter().count() == 1
        && u128::from(strips.byte_len()) == (samples / 2).next_multiple_of(TAIL_BLOCK)
}

/// The layout whose size is `len` bytes for a grid of `size`.
/// [`Layout::Several`] when more than one has it, and [`Layout::Unknown`]
/// when none does.
///
/// The products are of `u128`s, which no file's numbers can overflow.
fn by_size(size: Size, len: u64) -> Layout {
    let (width, height, len) = (
        u128::from(size.width),
        u128::from(size.height),
        u128::from(len),
    );
    let padded = |row: u128| row.div_ceil(16) * 16;
    let row_of_12_bits = (width * 3).div_ceil(2);
    let row_of_14_bits = (width * 14).div_ceil(8);
    let rows = [
        (
            Layout::NikonPacked12Padded,
            len == width.div_ceil(10) * 16 * height,
        ),
        (Layout::NikonPacked12, len * 2 == width * 3 * height),
        (
            Layout::NikonPacked12Rows,
            row_of_12_bits % 16 != 0 && len == padded(row_of_12_bits) * height,
        ),
        (Layout::NikonSmall, len == width * 3 * height),
        (Layout::NikonWords, len == width * 2 * height),
        (
            Layout::NikonPacked14,
            len == padded(row_of_14_bits) * height,
        ),
        (
            Layout::NikonPacked14Frames,
            len == padded(row_of_14_bits) * 3 * height,
        ),
    ];
    let mut fitting = rows.iter().filter(|(_, fits)| *fits);
    match (fitting.next(), fitting.next()) {
        (Some(&(layout, _)), None) => layout,
        (Some(_), Some(_)) => Layout::Several,
        (None, _) => Layout::Unknown,
    }
}

#[cfg(test)]
mod tests;
