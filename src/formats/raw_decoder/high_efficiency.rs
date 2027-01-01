// SPDX-License-Identifier: GPL-3.0-or-later

//! The decoder of Nikon's High Efficiency and High Efficiency\* raw data, a form
//! of JPEG XS (`docs/formats/nef/high-efficiency.md`, ADR029).
//!
//! One strip holds one stream. It starts with a header that is the same in every
//! measured file but for three numbers. Slices follow, each of up to 16
//! precincts. A precinct is four rows of the image, in eight packets. The parts,
//! in the order they are used:
//!
//! - [`header`] checks the stream's first 149 bytes, and holds the weight of each
//!   band.
//! - [`layout`] gives what the size of the image decides: how wide each band is,
//!   and how many precincts each slice has.
//! - [`packets`] finds the eight packets of a precinct and their parts by their
//!   lengths, and [`part`] reads the bits of one.
//! - [`values`] decodes the values of a packet, and [`coefficients`] turns each
//!   into a coefficient of the wavelet.
//! - [`picture`] puts the precincts together, with the three steps that are left:
//!   [`wavelet`] gives the rows of four components, [`components`] makes the colors
//!   of them, and [`output`] the samples of 14 bits.
//!
//! The coefficients of a slice are decoded with nothing of another one. The steps
//! after them run on over the whole image.
//!
//! The module is compiled with the Cargo feature `jpeg-xs` alone.

mod coefficients;
mod components;
mod header;
mod layout;
mod output;
mod packets;
mod part;
mod picture;
mod values;
mod wavelet;

use std::io::{Read, Seek};

use self::layout::{PRECINCTS_A_SLICE, StreamLayout};
use self::packets::{PACKETS, PRECINCT_HEADER, PrecinctHeader};
use self::picture::Picture;
use self::values::LinesAbove;
use super::strips::Strips;
use super::{RawDirectory, contradiction, pattern, sample_buffer, unsupported};
use crate::error::{Error, Result};
use crate::io::Source;
use crate::limits::Limits;
use crate::raw_image::mosaic::Mosaic;
use crate::raw_image::samples::Samples;

/// What a slice header starts with: its marker, and its length, which counts
/// itself and the slice's number.
const SLICE_START: [u8; 4] = [0xFF, 0x20, 0x00, 0x04];

/// The marker that ends the stream.
const END: [u8; 2] = [0xFF, 0x11];

/// The fewest bytes of a precinct: its header, and those of its packets.
const SHORTEST_PRECINCT: u64 = (PRECINCT_HEADER + PACKETS.len() * packets::PACKET_HEADER) as u64;

/// The mosaic of the raw data `raw` describes, read from `src`.
///
/// A fault inside a slice is an error. That is for now: ADR029 makes it damage on
/// the image. See #461.
///
/// # Errors
///
/// - `Unsupported` when the data is in more than one strip, when the header is
///   not the measured one, when the size is of a kind that no measured file
///   has ([`StreamLayout::new`]), and as for [`pattern::read`];
/// - `Malformed` when the header does not agree with the directory or the strip
///   ([`header::check`]), when the strip is too short for the size whatever it
///   holds, and as for [`Strips::read`] and [`pattern::read`];
/// - `Malformed` too, at the place where it is found, when a slice does not start
///   where the lengths say, a precinct or a packet runs past what holds it, a
///   number in their headers is out of its range, a value of a packet cannot be
///   read, or the stream does not end with the strip;
/// - `LimitExceeded`, before anything is allocated, when the samples would take
///   more than [`Limits::max_raw_image_bytes`];
/// - `Io` when the reader fails.
pub(super) fn decode<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
    limits: &Limits,
) -> Result<Mosaic> {
    let strips = Strips::read(src, raw)?;
    if strips.iter().count() != 1 {
        return Err(unsupported(
            "compressed as High Efficiency in more than one strip",
        ));
    }
    let strip = strips.first();
    header::check(src, strip, raw.size)?;
    let layout = StreamLayout::new(raw.size)?;
    let pattern = pattern::read(src, raw)?;
    if u64::from(layout.precincts) * SHORTEST_PRECINCT > strip.len {
        return Err(Error::malformed(TOO_SHORT, raw.ifd.offset()));
    }
    let mut samples = sample_buffer(raw.size.area(), limits, strip.offset)?;
    let mut stream = Stream {
        src,
        at: strip.offset + header::LEN as u64,
        end: strip.offset + strip.len,
    };
    let mut slice = Slice::new(&layout);
    let mut picture = Picture::new(&layout);
    for (number, precincts) in (0_u16..).zip(layout.slices()) {
        for lines in slice.read(&mut stream, number, precincts, &layout)? {
            picture.add(lines, &layout, &mut samples);
        }
    }
    picture.finish(&mut samples);
    let at = stream.at;
    if stream.take()? != END || stream.at != stream.end {
        return Err(Error::malformed(
            "the raw data does not end where its lengths say",
            at,
        ));
    }
    Mosaic::new(raw.size, Samples::U16(samples), output::BIT_DEPTH, pattern)
        .map_err(contradiction(raw))
}

/// What the error says when the strip ends before the image does.
const TOO_SHORT: &str = "the raw data is too short for its width and height";

/// The coefficients of a slice, and what its precincts are decoded with.
struct Slice {
    /// The lines of each precinct, one after another: one a packet, with its bands
    /// one after another.
    coefficients: Vec<i32>,
    above: LinesAbove,
    /// The bytes of the precinct read last.
    precinct: Vec<u8>,
}

impl Slice {
    /// Room for any slice of a stream of `layout`.
    fn new(layout: &StreamLayout) -> Self {
        let precincts = layout.precincts.min(PRECINCTS_A_SLICE) as usize;
        Self {
            coefficients: vec![0; precincts * PACKETS.len() * layout.line],
            above: LinesAbove::new(layout),
            precinct: Vec::new(),
        }
    }

    /// Reads slice `number`, of `precincts` precincts, which is next in `stream`.
    /// Gives the coefficients of each precinct, a line for each of its packets.
    ///
    /// # Errors
    ///
    /// `Malformed` and `Io`, as for [`decode`].
    fn read<R: Read + Seek>(
        &mut self,
        stream: &mut Stream<'_, R>,
        number: u16,
        precincts: u32,
        layout: &StreamLayout,
    ) -> Result<impl Iterator<Item = &mut [i32]>> {
        let at = stream.at;
        let start = stream.take::<6>()?;
        let [high, low] = number.to_be_bytes();
        let [a, b, c, d] = SLICE_START;
        if start != [a, b, c, d, high, low] {
            return Err(Error::malformed(
                "a slice of the raw data does not start where the lengths before it say",
                at,
            ));
        }
        self.above.start_slice();
        let precinct_len = PACKETS.len() * layout.line;
        let coefficients = &mut self.coefficients[..precincts as usize * precinct_len];
        for lines in coefficients.chunks_exact_mut(precinct_len) {
            let at = stream.at;
            let header = PrecinctHeader::parse(stream.take()?);
            let header = header.map_err(|fault| fault.in_file(at))?;
            stream.take_into(header.len, at, &mut self.precinct)?;
            let packets = packets::split(&self.precinct, &header, layout);
            packets
                .and_then(|packets| {
                    let mut lines = lines.chunks_exact_mut(layout.line);
                    packets
                        .into_iter()
                        .zip(&mut lines)
                        .try_for_each(|(packet, line)| {
                            values::decode(packet, &header, layout, &mut self.above, line)
                        })
                })
                .map_err(|fault| fault.in_file(at + PRECINCT_HEADER as u64))?;
        }
        Ok(coefficients.chunks_exact_mut(precinct_len))
    }
}

/// The bytes of the strip, taken in order.
struct Stream<'a, R> {
    src: &'a mut Source<R>,
    /// Where the next byte is in the file, and where the strip ends.
    at: u64,
    end: u64,
}

impl<R: Read + Seek> Stream<'_, R> {
    /// The next `N` bytes.
    ///
    /// # Errors
    ///
    /// - `Malformed`, at the first of them, when the strip does not hold them;
    /// - `Io` when the reader fails.
    fn take<const N: usize>(&mut self) -> Result<[u8; N]> {
        let len = N as u64;
        let bytes = if len <= self.end - self.at {
            self.src.bytes(self.at, len)?
        } else {
            Vec::new()
        };
        let Ok(bytes) = bytes.try_into() else {
            return Err(Error::malformed(TOO_SHORT, self.at));
        };
        self.at += len;
        Ok(bytes)
    }

    /// Reads the next `len` bytes into `buf`: those of the precinct whose header
    /// is at byte `header_at` of the file.
    ///
    /// # Errors
    ///
    /// - `Malformed`, at the header, when the strip does not hold them;
    /// - `Io` when the reader fails.
    fn take_into(&mut self, len: u32, header_at: u64, buf: &mut Vec<u8>) -> Result<()> {
        let len = u64::from(len);
        if len > self.end - self.at {
            return Err(Error::malformed(
                "a precinct of the raw data runs past the end of its strip",
                header_at,
            ));
        }
        self.src.read_into(self.at, len, buf)?;
        self.at += len;
        Ok(())
    }
}
