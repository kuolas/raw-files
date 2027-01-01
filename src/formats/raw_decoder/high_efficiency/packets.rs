// SPDX-License-Identifier: GPL-3.0-or-later

//! The packets of a precinct, found by their lengths
//! (`docs/formats/nef/high-efficiency.md`, sections 5 and 6).

use std::ops::Range;

use super::layout::{BANDS, StreamLayout};
use crate::error::Error;

/// How many bytes the header of a precinct takes.
pub(super) const PRECINCT_HEADER: usize = 12;

/// How many bytes the header of a packet takes.
const PACKET_HEADER: usize = 7;

/// The bands of each packet of a precinct. A packet holds one line of one
/// component: first the line 0 of each, then the line 1.
const PACKETS: [Range<usize>; 8] = [0..6, 6..12, 12..13, 13..19, 19..21, 21..23, 12..13, 23..25];

/// The two packets of component 2, whose one band has both lines.
const OF_ONE_BAND: [usize; 2] = [2, 6];

/// The bytes that a precinct's length stays under (ISO/IEC 21122-1, C.2).
const PRECINCT_LIMIT: u32 = 1 << 20;

/// The largest quantization and the largest refinement (C.2).
const LARGEST_QUANTIZATION: u8 = 31;
const LARGEST_REFINEMENT: u8 = 24;

/// How many coefficients one significance flag stands for.
const FLAGGED: u32 = 32;

/// What does not hold together, and where: counted from the first byte of what
/// was read.
#[derive(Debug)]
pub(super) struct Fault {
    message: &'static str,
    at: usize,
}

impl Fault {
    /// The error of the fault, where what was read starts at byte `start` of the
    /// file.
    pub(super) fn in_file(self, start: u64) -> Error {
        Error::malformed(self.message, start + self.at as u64)
    }
}

/// What the header of a precinct says.
#[derive(Debug)]
pub(super) struct PrecinctHeader {
    /// How many bytes follow the header: the packets, and then any filler.
    pub(super) len: u32,
    /// Whether each band has significance flags: the first bit of its coding
    /// mode.
    has_flags: [bool; BANDS],
}

impl PrecinctHeader {
    /// Reads the header from `bytes`.
    ///
    /// # Errors
    ///
    /// When the length, the quantization or the refinement is one that the
    /// standard rules out. The offset counts from the first of `bytes`.
    pub(super) fn parse(bytes: [u8; PRECINCT_HEADER]) -> Result<Self, Fault> {
        let [l0, l1, l2, quantization, refinement, modes @ ..] = bytes;
        let fault = |message, at| Err(Fault { message, at });
        let len = u32::from_be_bytes([0, l0, l1, l2]);
        if len >= PRECINCT_LIMIT {
            return fault("a precinct of the raw data is longer than any can be", 0);
        }
        if quantization > LARGEST_QUANTIZATION {
            return fault("the quantization of a precinct is out of range", 3);
        }
        if refinement > LARGEST_REFINEMENT {
            return fault("the refinement of a precinct is out of range", 4);
        }
        // Two bits a band, from the first bit on.
        let has_flags = std::array::from_fn(|band| modes[band / 4] << (band % 4 * 2) & 0x80 != 0);
        Ok(Self { len, has_flags })
    }
}

/// What the header of a packet says.
struct PacketHeader {
    /// Whether the bitplane counts are stored as they are. The packet then has no
    /// significance flags.
    raw_mode: bool,
    /// How many bytes the bitplane counts, the data and the signs take together.
    len: usize,
}

impl PacketHeader {
    /// Reads the header from `bytes`: a bit, then the lengths of the data, of the
    /// bitplane counts and of the signs, in 20, 20 and 15 bits.
    fn parse(bytes: [u8; PACKET_HEADER]) -> Self {
        let bits = bytes
            .iter()
            .fold(0_u64, |bits, &byte| bits << 8 | u64::from(byte));
        let field = |low: u32, count: u32| (bits >> low & ((1 << count) - 1)) as usize;
        Self {
            raw_mode: field(55, 1) == 1,
            len: field(35, 20) + field(15, 20) + field(0, 15),
        }
    }
}

/// Follows the eight packets of a precinct by their lengths. `bytes` is what
/// comes after its `header`. What is left after the last packet is filler, which
/// is not read.
///
/// # Errors
///
/// When a packet runs past `bytes`, at the packet; and when one alone of the two
/// packets of a band is in raw mode, at the second. The offset counts from the
/// first of `bytes`.
pub(super) fn follow(
    bytes: &[u8],
    header: &PrecinctHeader,
    layout: &StreamLayout,
) -> Result<(), Fault> {
    let mut at = 0;
    let mut raw_modes = [false; PACKETS.len()];
    for (number, bands) in PACKETS.iter().enumerate() {
        let past_the_end = Fault {
            message: "a packet of the raw data runs past the end of its precinct",
            at,
        };
        let Some(packet) = bytes[at..].first_chunk() else {
            return Err(past_the_end);
        };
        let packet = PacketHeader::parse(*packet);
        raw_modes[number] = packet.raw_mode;
        let [first, second] = OF_ONE_BAND;
        if number == second && raw_modes[first] != raw_modes[second] {
            return Err(Fault {
                message: "one of a band's two packets in a precinct is in raw mode, and one is not",
                at,
            });
        }
        let flags = if packet.raw_mode {
            0
        } else {
            flag_bytes(bands.clone(), header, layout)
        };
        at += PACKET_HEADER + flags + packet.len;
        if at > bytes.len() {
            return Err(past_the_end);
        }
    }
    Ok(())
}

/// How many bytes the significance flags of a packet of `bands` take, which no
/// length states: a bit for each 32 coefficients of each band that has flags, and
/// for what is left of it.
fn flag_bytes(bands: Range<usize>, header: &PrecinctHeader, layout: &StreamLayout) -> usize {
    let flags: u32 = bands
        .filter(|&band| header.has_flags[band])
        .map(|band| layout.widths[band].div_ceil(FLAGGED))
        .sum();
    flags.div_ceil(8) as usize
}
