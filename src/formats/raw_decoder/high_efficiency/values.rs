// SPDX-License-Identifier: GPL-3.0-or-later

//! The values of a packet: the entropy coding
//! (`docs/formats/nef/high-efficiency.md`, section 7).
//!
//! Four coefficients of a band are a code group. Its bitplane count says how many
//! bits their magnitudes need, and the band's truncation position how many of
//! those, from the lowest, were not stored. The counts are stored as their
//! differences from a prediction, which a slice takes from the line above.

use super::coefficients;
use super::layout::{BANDS, StreamLayout};
use super::packets::{Fault, Packet, PrecinctHeader};
use super::part::Part;

/// How many coefficients a code group has.
const CODE_GROUP: usize = 4;

/// How many code groups one significance flag stands for.
const SIGNIFICANCE_GROUP: usize = 8;

/// The largest bitplane count (ISO/IEC 21122-1, C.6.5).
const LARGEST_COUNT: u32 = 15;

/// How many bits a bitplane count takes in raw mode.
const RAW_COUNT_BITS: u32 = 4;

/// What the lines of a slice leave for the lines below them.
#[derive(Debug)]
pub(super) struct LinesAbove([LineAbove; BANDS]);

/// The last line read of a band in the slice.
#[derive(Debug)]
struct LineAbove {
    /// The bitplane count of each of its code groups.
    counts: Vec<u8>,
    /// Its truncation position. `None` before the slice's first line of the band.
    truncation: Option<u8>,
}

impl LinesAbove {
    /// Those of a slice that no line was read of.
    pub(super) fn new(layout: &StreamLayout) -> Self {
        Self(layout.widths.map(|width| LineAbove {
            counts: vec![0; (width as usize).div_ceil(CODE_GROUP)],
            truncation: None,
        }))
    }

    /// Forgets the lines, for the start of a slice: its first line of a band is
    /// not predicted from the slice above.
    pub(super) fn start_slice(&mut self) {
        for line in &mut self.0 {
            line.truncation = None;
        }
    }
}

/// Decodes `packet`, of the precinct with `header`, to its coefficients, times 16.
/// They go to `line`, band after band, each as wide as `layout` says. `above` holds
/// what the packets before it in the slice left.
///
/// # Errors
///
/// When a part of the packet is too short for its bands, or a bitplane count is
/// over 15. The offset is that of the value that cannot be read.
pub(super) fn decode(
    mut packet: Packet<'_>,
    header: &PrecinctHeader,
    layout: &StreamLayout,
    above: &mut LinesAbove,
    line: &mut [i32],
) -> Result<(), Fault> {
    let mut rest = line;
    for band in packet.bands() {
        let coefficients;
        (coefficients, rest) = rest.split_at_mut(layout.widths[band] as usize);
        let truncation = header.truncation(band);
        let above = &mut above.0[band];
        read_counts(&mut packet, header, band, above)?;
        above.truncation = Some(truncation);
        for (group, &count) in coefficients.chunks_mut(CODE_GROUP).zip(&above.counts) {
            read_group(&mut packet, truncation, count, group)?;
        }
    }
    Ok(())
}

/// Reads the bitplane count of each code group of a line of `band` from `packet`.
/// `line` holds those of the line above, and is given those of this one.
///
/// # Errors
///
/// As for [`decode`].
#[inline]
fn read_counts(
    packet: &mut Packet<'_>,
    header: &PrecinctHeader,
    band: usize,
    line: &mut LineAbove,
) -> Result<(), Fault> {
    if packet.raw_mode {
        for count in &mut line.counts {
            *count = packet.counts.take(RAW_COUNT_BITS)? as u8;
        }
        return Ok(());
    }
    let (mode, truncation) = (header.modes[band], header.truncation(band));
    // What the line above makes the least prediction, when it makes one.
    let least = line
        .truncation
        .filter(|_| mode.is_predicted)
        .map(|above| above.max(truncation));
    for counts in line.counts.chunks_mut(SIGNIFICANCE_GROUP) {
        let is_as_predicted = mode.has_flags && packet.flags.take(1)? == 1;
        for count in counts {
            let prediction = least.map_or(truncation, |least| least.max(*count));
            *count = if is_as_predicted {
                prediction
            } else {
                next_count(&mut packet.counts, truncation, prediction)?
            };
        }
    }
    Ok(())
}

/// Takes the next code from `codes`, and gives the bitplane count it stands for
/// where `prediction` was predicted. Neither is under the truncation position.
///
/// # Errors
///
/// When the part ends inside the code, or the count is over 15. A run of 32 bits
/// or more, which the standard calls an error, always gives such a count.
#[inline]
fn next_count(codes: &mut Part<'_>, truncation: u8, prediction: u8) -> Result<u8, Fault> {
    let ones = codes.run()?;
    let (truncation, prediction) = (u32::from(truncation), u32::from(prediction));
    // How far a count can lie under its prediction. Up to there, the codes stand
    // for a difference of 0, -1, 1, -2, 2 and so on. After it, only for more.
    let room = prediction - truncation;
    let count = if ones > 2 * room {
        truncation + ones
    } else if ones.is_multiple_of(2) {
        prediction + ones / 2
    } else {
        prediction - ones.div_ceil(2)
    };
    if count > LARGEST_COUNT {
        return Err(codes.fault("a bitplane count of the raw data is over 15"));
    }
    codes.skip(ones + 1);
    Ok(count as u8)
}

/// Reads the coefficients of a code group from `packet`: its magnitudes, a plane of
/// four bits at a time from the highest, and the sign of each that is not zero. The
/// last group of a band can have fewer than four. The others are stored all the
/// same, and dropped.
///
/// # Errors
///
/// When the data or the signs end before those of the group.
#[inline]
fn read_group(
    packet: &mut Packet<'_>,
    truncation: u8,
    count: u8,
    group: &mut [i32],
) -> Result<(), Fault> {
    let mut magnitudes = [0; CODE_GROUP];
    for _ in truncation..count {
        let plane = packet.data.take(CODE_GROUP as u32)?;
        for (place, magnitude) in magnitudes.iter_mut().enumerate() {
            *magnitude = *magnitude << 1 | plane >> (CODE_GROUP - 1 - place) & 1;
        }
    }
    let mut coefficients = [0; CODE_GROUP];
    for (coefficient, magnitude) in coefficients.iter_mut().zip(magnitudes) {
        if magnitude != 0 {
            let size = coefficients::magnitude(magnitude, truncation, count);
            let is_negative = packet.signs.take(1)? == 1;
            *coefficient = if is_negative { -size } else { size };
        }
    }
    group.copy_from_slice(&coefficients[..group.len()]);
    Ok(())
}

#[cfg(test)]
mod tests;
