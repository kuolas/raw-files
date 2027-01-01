// SPDX-License-Identifier: GPL-3.0-or-later

//! From a quantization index to a coefficient of the wavelet
//! (`docs/formats/nef/high-efficiency.md`, section 8).

/// The bits of a coefficient under its whole number. Each coefficient is
/// multiplied by 16 before the wavelet (section 9 of the notes).
const FRACTION_BITS: u32 = 4;

/// The size of the coefficient, times 16, whose index has the size `magnitude`.
/// Its code group has the bitplane count `count`, and its band the truncation
/// position `truncation`, which is not over it. `magnitude` has at most the
/// `count` - `truncation` bits that were stored of it.
///
/// The index stands for a range of coefficients. The sum puts the result inside
/// that range, by the series that the notes give.
///
/// With a count of up to 15, the result is under 2^19.
#[inline]
pub(super) fn magnitude(magnitude: u32, truncation: u8, count: u8) -> i32 {
    let step = u32::from(count - truncation) + 1;
    let mut term = magnitude << truncation;
    let mut sum = 0;
    while term != 0 {
        sum += term;
        term >>= step;
    }
    (sum << FRACTION_BITS) as i32
}

#[cfg(test)]
mod tests;
