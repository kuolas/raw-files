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

/// How the Model of a DSLR, a Z or a Nikon 1 body starts. A compact camera's
/// starts with `COOLPIX` or `E`, and a film scanner's with `Nikon`.
const NIKON: &str = "NIKON ";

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
///   does.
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
        // The compact cameras' words hold samples of 12 bits, and theirs
        // are the only files that say so (samples 912, 1425, 4337, 5495).
        Layout::NikonWords
            if compression == Some(UNCOMPRESSED) && number(rules::BITS_PER_SAMPLE) == Some(14) =>
        {
            Layout::Words(Words::of_14_bits(raw.ifd.order()))
        }
        // Codes have no size of their own.
        Layout::Unknown if compression == Some(NIKON_COMPRESSED) => Layout::NikonHuffman,
        layout if model.is_some_and(|model| model.starts_with(NIKON)) => {
            of_a_body(layout, raw.ifd.order(), compression).unwrap_or(layout)
        }
        layout => layout,
    })
}

/// What `layout`, the size of packed samples or of a small raw, holds. The file
/// is in byte order `order`, and its raw directory has `compression`. `None` for
/// a combination that no measured file has, and for any other size.
///
/// It holds for the bodies whose Model starts with [`NIKON`] alone. The
/// Coolpix P340's file has the tags of the D850's, and its size by the same
/// rule, and packs its samples in the other order (sample 619).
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
