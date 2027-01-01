// SPDX-License-Identifier: GPL-3.0-or-later

//! The bits of one part of a packet
//! (`docs/formats/nef/high-efficiency.md`, section 6).

use super::packets::Fault;

/// How many bits [`Part::fill`] gives at least, while the part has them. It adds
/// whole bytes, and with 57 bits or more held, another does not fit in 64.
const FILLED: u32 = 57;

/// Reads the bits of a part in order, the most significant bit of each byte
/// first. A read that the part does not hold whole is a fault.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Part<'a> {
    /// The bytes after those held.
    bytes: &'a [u8],
    /// Where the part ends, counted from the first byte after the header of its
    /// precinct.
    end: usize,
    /// The bits held, from the most significant one down. Zeros follow them.
    bits: u64,
    held: u32,
}

impl<'a> Part<'a> {
    /// The part whose bytes are `bytes`, the last of which comes before byte `end`
    /// of its precinct's packets.
    pub(super) fn new(bytes: &'a [u8], end: usize) -> Self {
        Self {
            bytes,
            end,
            bits: 0,
            held: 0,
        }
    }

    /// Holds [`FILLED`] bits or more, or every bit the part has left.
    #[inline]
    fn fill(&mut self) {
        while self.held < FILLED
            && let Some((&byte, rest)) = self.bytes.split_first()
        {
            self.bits |= u64::from(byte) << (56 - self.held);
            self.held += 8;
            self.bytes = rest;
        }
    }

    /// Takes the next `count` bits, 1 to 32, as a number.
    ///
    /// # Errors
    ///
    /// When the part has fewer left.
    #[inline]
    pub(super) fn take(&mut self, count: u32) -> Result<u32, Fault> {
        if self.held < count {
            self.fill();
            if self.held < count {
                return Err(self.too_short());
            }
        }
        let taken = (self.bits >> (64 - count)) as u32;
        self.skip(count);
        Ok(taken)
    }

    /// How many 1 bits come before the next 0 bit. Nothing is taken. Of a run
    /// longer than 32 it may say less, and never less than 32.
    ///
    /// # Errors
    ///
    /// When the part ends before a 0 bit, after fewer than 32 bits.
    #[inline]
    pub(super) fn run(&mut self) -> Result<u32, Fault> {
        self.fill();
        let ones = self.bits.leading_ones();
        if ones == self.held && ones < 32 {
            return Err(self.too_short());
        }
        Ok(ones)
    }

    /// Passes over the next `count` bits, fewer than 64 and no more than are held.
    /// That many are after a [`run`](Self::run) of `count` - 1, if it is under 32.
    #[inline]
    pub(super) fn skip(&mut self, count: u32) {
        self.bits <<= count;
        self.held -= count;
    }

    /// The fault `message`, at the byte that holds the next bit.
    #[cold]
    pub(super) fn fault(&self, message: &'static str) -> Fault {
        let left = self.bytes.len() + self.held.div_ceil(8) as usize;
        Fault::new(message, self.end - left)
    }

    /// The fault of a part that ends before its bands do.
    #[cold]
    fn too_short(&self) -> Fault {
        self.fault("a part of a packet of the raw data is too short for its bands")
    }
}

#[cfg(test)]
mod tests;
