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
use std::ops::Range;

use self::layout::{PRECINCTS_A_SLICE, StreamLayout};
use self::packets::{Fault, PACKETS, PRECINCT_HEADER, PrecinctHeader};
use self::picture::Picture;
use self::values::LinesAbove;
use super::strips::{Strip, Strips};
use super::{Damage, RawDirectory, contradiction, pattern, sample_buffer, unsupported};
use crate::error::{Error, Result};
use crate::geometry::Size;
use crate::io::Source;
use crate::limits::Limits;
use crate::raw_image::mosaic::Mosaic;
use crate::raw_image::raw_damage::RawDamage;
use crate::raw_image::samples::Samples;

/// What a slice header starts with: its marker, and its length, which counts
/// itself and the slice's number.
const SLICE_START: [u8; 4] = [0xFF, 0x20, 0x00, 0x04];

/// How many bytes a slice header takes: [`SLICE_START`] and the slice's number.
const SLICE_HEADER: usize = SLICE_START.len() + 2;

/// The fewest bytes of a precinct: its header, and those of its packets.
const SHORTEST_PRECINCT: u64 = (PRECINCT_HEADER + PACKETS.len() * packets::PACKET_HEADER) as u64;

/// The mosaic of the raw data `raw` describes, read from `src`, with the damage
/// that [`decode_slices`] met on it.
///
/// # Errors
///
/// - `Unsupported` when the data is in more than one strip, when the header is
///   not the measured one, when the size is of a kind that no measured file
///   has ([`StreamLayout::new`]), and as for [`pattern::read`];
/// - `Malformed` when the header does not agree with the directory or the strip
///   ([`header::check`]), when the strip is too short for the size whatever it
///   holds, and as for [`Strips::read`] and [`pattern::read`];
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
    let pattern = pattern::read(src, raw)?;
    let header = header::LEN as u64;
    let slices = Strip {
        offset: strip.offset + header,
        len: strip.len - header,
    };
    let (samples, damage) = decode_slices(src, slices, raw.size, raw.ifd.offset(), limits)?;
    let mut mosaic = Mosaic::new(raw.size, Samples::U16(samples), output::BIT_DEPTH, pattern)
        .map_err(contradiction(raw))?;
    if let Some(damage) = damage {
        mosaic.set_damage(damage).map_err(contradiction(raw))?;
    }
    Ok(mosaic)
}

/// The samples of an image of `size`, and the damage that decoding them met, if
/// any. `strip`, which lies inside the file, is what follows the stream's header
/// in `src`. The directory at byte `described_at` states the size.
///
/// What is not sound in the slices is damage:
///
/// - A precinct that cannot be decoded ends its slice. So does one after which
///   the next cannot be found.
/// - The next slice is decoded when it starts where the lengths say. When it does
///   not, no later one can be found.
/// - What follows the last precinct is not read, so neither is the end marker. No
///   sample needs it.
///
/// Where precincts are lost, every row that they reach is zero, and its samples are
/// counted as missing. The other rows are as they would be in a sound stream.
///
/// # Errors
///
/// - `Unsupported` as for [`StreamLayout::new`];
/// - `Malformed`, at `described_at`, when the strip is too short for the size
///   whatever it holds;
/// - `LimitExceeded`, before anything is allocated, when the samples would take
///   more than [`Limits::max_raw_image_bytes`];
/// - `Io` when the reader fails.
pub(crate) fn decode_slices<R: Read + Seek>(
    src: &mut Source<R>,
    strip: Strip,
    size: Size,
    described_at: u64,
    limits: &Limits,
) -> Result<(Vec<u16>, Option<RawDamage>)> {
    let layout = StreamLayout::new(size)?;
    let shortest = u64::from(layout.precincts) * SHORTEST_PRECINCT
        + layout.slices().count() as u64 * SLICE_HEADER as u64;
    if shortest > strip.len {
        return Err(Error::malformed(
            "the raw data is too short for its width and height",
            described_at,
        ));
    }
    let mut samples = sample_buffer(size.area(), limits, strip.offset)?;
    let mut stream = Stream {
        src,
        at: strip.offset,
        end: strip.offset + strip.len,
    };
    let mut slice = Slice::new(&layout);
    let mut picture = Picture::new(&layout);
    // The precincts that are lost, in order, and where the fault is.
    let mut lost: Vec<(Range<u32>, u64)> = Vec::new();
    let mut first = 0;
    for (number, precincts) in (0_u16..).zip(layout.slices()) {
        let fault = slice.read(&mut stream, number, precincts, &layout)?;
        let end = first + precincts;
        // The precincts that go into the picture: every one of the slice, unless the
        // next slice cannot be found. Then none is needed after the fault.
        let mut count = precincts;
        let mut is_followed = true;
        if let Some(fault) = fault {
            is_followed = fault.is_followed;
            let lost_to = if is_followed { end } else { layout.precincts };
            lost.push((first + fault.decoded..lost_to, fault.at));
            if !is_followed {
                count = fault.decoded;
            }
        }
        for lines in slice.precincts(count, &layout) {
            picture.add(lines, &layout, &mut samples);
        }
        if !is_followed {
            break;
        }
        first = end;
    }
    picture.finish(&mut samples);
    // The rows after the last precinct that went into it.
    samples.resize(size.area() as usize, 0);

    let mut damage = Damage::default();
    let width = size.width as usize;
    let mut done = 0;
    for (precincts, at) in lost {
        let rows = picture::rows_reached(precincts, &layout);
        // Two slices reach some of the same rows, which count once.
        let rows = rows.start.max(done)..rows.end;
        done = rows.end;
        let missing = &mut samples[rows.start as usize * width..rows.end as usize * width];
        missing.fill(0);
        damage.missing(missing.len() as u64, at);
    }
    Ok((samples, damage.report()))
}

/// The coefficients of a slice, and what its precincts are decoded with.
struct Slice {
    /// The lines of each precinct, one after another: one a packet, with its bands
    /// one after another.
    coefficients: Vec<i32>,
    above: LinesAbove,
    /// The packets of the precinct read last.
    packets: Vec<u8>,
}

/// Where the decoding of a slice ends before the slice does.
struct SliceFault {
    /// How many of its precincts come before the fault, and were decoded.
    decoded: u32,
    /// The byte of the file where the fault is.
    at: u64,
    /// Whether the lengths still led to the end of the slice.
    is_followed: bool,
}

impl Slice {
    /// Room for any slice of a stream of `layout`.
    fn new(layout: &StreamLayout) -> Self {
        let precincts = layout.precincts.min(PRECINCTS_A_SLICE) as usize;
        Self {
            coefficients: vec![0; precincts * PACKETS.len() * layout.line],
            above: LinesAbove::new(layout),
            packets: Vec::new(),
        }
    }

    /// Reads slice `number`, of `precincts` precincts, which is next in `stream`.
    /// Its coefficients are then in [`precincts`](Self::precincts).
    ///
    /// Gives the first fault, if there is one. Nothing is decoded from its precinct
    /// on, since most faults reach the rest of the slice. Only the lengths are still
    /// followed, to the next slice. When they lead there, those precincts have
    /// coefficients of zero. When they do not, the image needs none of them.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    fn read<R: Read + Seek>(
        &mut self,
        stream: &mut Stream<'_, R>,
        number: u16,
        precincts: u32,
        layout: &StreamLayout,
    ) -> Result<Option<SliceFault>> {
        let at = stream.at;
        let [high, low] = number.to_be_bytes();
        let [a, b, c, d] = SLICE_START;
        if stream.take::<SLICE_HEADER>()? != Some([a, b, c, d, high, low]) {
            return Ok(Some(SliceFault {
                decoded: 0,
                at,
                is_followed: false,
            }));
        }
        self.above.start_slice();
        let mut fault: Option<SliceFault> = None;
        for precinct in 0..precincts {
            let at = stream.at;
            let found = match stream.take()? {
                Some(header) => stream
                    .pass(packets::precinct_len(header))
                    .map(|packets_at| (header, packets_at)),
                None => None,
            };
            let Some((header, packets_at)) = found else {
                // The first fault stays the one to report.
                fault
                    .get_or_insert(SliceFault {
                        decoded: precinct,
                        at,
                        is_followed: false,
                    })
                    .is_followed = false;
                break;
            };
            if fault.is_none() {
                let decoded = self.decode(stream, header, packets_at, precinct, layout)?;
                fault = decoded.err().map(|found| SliceFault {
                    decoded: precinct,
                    at: at + found.at as u64,
                    is_followed: true,
                });
            }
        }
        if let Some(fault) = &fault {
            // What is there is of an earlier slice, and has been through the wavelet.
            // Going through it again and again, it would grow past an `i32`.
            let decoded = fault.decoded as usize * PACKETS.len() * layout.line;
            self.coefficients[decoded..].fill(0);
        }
        Ok(fault)
    }

    /// Decodes the precinct at place `precinct` of the slice, which has `header`
    /// and whose packets start at byte `packets_at` of the file. The offset of a
    /// fault counts from the first byte of the header.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    fn decode<R: Read + Seek>(
        &mut self,
        stream: &mut Stream<'_, R>,
        header: [u8; PRECINCT_HEADER],
        packets_at: u64,
        precinct: u32,
        layout: &StreamLayout,
    ) -> Result<std::result::Result<(), Fault>> {
        let header = match PrecinctHeader::parse(header) {
            Ok(header) => header,
            Err(fault) => return Ok(Err(fault)),
        };
        // Under 2^20 bytes, which `parse` checks.
        let len = u64::from(header.len);
        stream.src.read_into(packets_at, len, &mut self.packets)?;
        let precinct_len = PACKETS.len() * layout.line;
        let lines = &mut self.coefficients[precinct as usize * precinct_len..][..precinct_len];
        let decoded = packets::split(&self.packets, &header, layout).and_then(|packets| {
            packets
                .into_iter()
                .zip(lines.chunks_exact_mut(layout.line))
                .try_for_each(|(packet, line)| {
                    values::decode(packet, &header, layout, &mut self.above, line)
                })
        });
        Ok(decoded.map_err(|fault| Fault {
            at: PRECINCT_HEADER + fault.at,
        }))
    }

    /// The coefficients of the first `precincts` precincts of the slice read last:
    /// for each, a line for each of its packets.
    fn precincts(
        &mut self,
        precincts: u32,
        layout: &StreamLayout,
    ) -> impl Iterator<Item = &mut [i32]> {
        let precinct_len = PACKETS.len() * layout.line;
        self.coefficients
            .chunks_exact_mut(precinct_len)
            .take(precincts as usize)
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
    /// The next `N` bytes. `None`, and nothing taken, when the strip does not hold
    /// them.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    fn take<const N: usize>(&mut self) -> Result<Option<[u8; N]>> {
        let len = N as u32;
        let Some(at) = self.pass(len) else {
            return Ok(None);
        };
        Ok(self.src.bytes(at, u64::from(len))?.try_into().ok())
    }

    /// Passes over the next `len` bytes, and gives where the first of them is in the
    /// file. `None`, and nothing passed, when the strip does not hold them.
    fn pass(&mut self, len: u32) -> Option<u64> {
        let (at, len) = (self.at, u64::from(len));
        (len <= self.end - at).then(|| {
            self.at += len;
            at
        })
    }
}
