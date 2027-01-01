// SPDX-License-Identifier: GPL-3.0-or-later

//! The last step, from a value of the mosaic to a sample
//! (`docs/formats/nef/high-efficiency.md`, section 11). It is measured: no clause
//! of the standard gives it.

/// How many bits a sample has.
pub(super) const BIT_DEPTH: u32 = 14;

/// The value, moved up to be positive, where the two branches of the curve meet.
const TURNING_POINT: i32 = 16255;

/// The scale of the upper branch, in 65536ths.
const UPPER_SCALE: u32 = 84429;

/// The sample at the turning point.
const BLACK: i32 = 1008;

/// The sample of `value`. Both are held to a range, as a step of the decoding: the
/// value, moved up by half of it, to 16 bits, and the sample to 14.
#[inline]
pub(super) fn sample(value: i32) -> u16 {
    let value = value.saturating_add(1 << 15).clamp(0, 0xFFFF);
    let distance = value - TURNING_POINT;
    // A square is under 2^32, and one below the turning point under 2^29. Half of
    // the divisor is added, and 2^15 more.
    let rise = if distance < 0 {
        (ROUNDING - distance * distance) >> SHIFT
    } else {
        let scaled = (distance as u32 * UPPER_SCALE + (1 << 15)) >> 16;
        ((scaled * scaled + ROUNDING as u32) >> SHIFT) as i32
    };
    (BLACK + rise).clamp(0, (1 << BIT_DEPTH) - 1) as u16
}

/// What a square is divided by, as a power of 2, and what is added to it before.
const SHIFT: u32 = 18;
const ROUNDING: i32 = (1 << 17) + (1 << 15);

#[cfg(test)]
mod tests;
