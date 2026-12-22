// SPDX-License-Identifier: GPL-3.0-or-later

//! The bits of raw data stored as codes of any length, read in pieces.

use std::io::{Read, Seek};

use super::strips::Strip;
use crate::error::Result;
use crate::io::Source;

/// How many bytes are read from the file at a time.
const PIECE: u64 = 1024 * 1024;

/// How many bits [`BitReader::fill`] gives at least, while the strip has
/// them. It adds whole bytes, and with 57 bits or more held, another does
/// not fit in 64.
pub(super) const FILLED: u32 = 57;

/// Reads the bits of one strip in order, the most significant bit of each
/// byte first.
///
/// It holds up to 64 bits at once. A decoder calls [`fill`](Self::fill),
/// looks at the next bits, and takes as many as its code turns out to have.
/// The end of the strip is never hidden: [`held`](Self::held) says how many
/// bits there really are, and the zeros that [`peek`](Self::peek) shows
/// after them are not data.
pub(super) struct BitReader<'a, R> {
    src: &'a mut Source<R>,
    /// The bytes read last, of which the first `used` were taken.
    piece: Vec<u8>,
    used: usize,
    /// Where the next piece starts, and where the strip ends.
    next: u64,
    end: u64,
    /// The bits held, from the most significant one down. Below them may be
    /// more of the strip's bits, never wrong ones: the next `fill` puts the
    /// same bits there again.
    bits: u64,
    held: u32,
}

impl<'a, R: Read + Seek> BitReader<'a, R> {
    /// A reader of the bits of `strip`, which lies inside the file.
    pub(super) fn new(src: &'a mut Source<R>, strip: Strip) -> Self {
        Self {
            src,
            piece: Vec::new(),
            used: 0,
            next: strip.offset,
            end: strip.offset + strip.len,
            bits: 0,
            held: 0,
        }
    }

    /// Holds [`FILLED`] bits or more, or every bit the strip has left.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    #[inline]
    pub(super) fn fill(&mut self) -> Result<()> {
        if self.held >= FILLED {
            return Ok(());
        }
        let Some(bytes) = self.piece[self.used..].first_chunk::<8>() else {
            return self.fill_by_bytes();
        };
        self.bits |= u64::from_be_bytes(*bytes) >> self.held;
        let whole = (64 - self.held) / 8;
        self.used += whole as usize;
        self.held += whole * 8;
        Ok(())
    }

    /// [`fill`](Self::fill) near the end of a piece, a byte at a time.
    #[cold]
    fn fill_by_bytes(&mut self) -> Result<()> {
        while self.held < FILLED {
            let Some(&byte) = self.piece.get(self.used) else {
                if self.next == self.end {
                    return Ok(());
                }
                let len = (self.end - self.next).min(PIECE);
                self.src.read_into(self.next, len, &mut self.piece)?;
                self.used = 0;
                self.next += len;
                continue;
            };
            self.bits |= u64::from(byte) << (56 - self.held);
            self.used += 1;
            self.held += 8;
        }
        Ok(())
    }

    /// How many bits are held.
    #[inline]
    pub(super) fn held(&self) -> u32 {
        self.held
    }

    /// The next `count` bits, at most 32, as a number. Those past the last
    /// one held mean nothing.
    #[inline]
    pub(super) fn peek(&self, count: u32) -> u32 {
        // In two steps, since a shift by 64 is not one.
        ((self.bits >> 1) >> (63 - count)) as u32
    }

    /// Takes the next `count` bits, at most 32 and no more than are held.
    #[inline]
    pub(super) fn take(&mut self, count: u32) -> u32 {
        let taken = self.peek(count);
        self.bits <<= count;
        self.held -= count;
        taken
    }

    /// Where in the file the byte is that holds the bit `back` bits before
    /// the next one.
    pub(super) fn offset(&self, back: u32) -> u64 {
        let unused = (self.piece.len() - self.used) as u64;
        let bit = (self.next - unused) * 8 - u64::from(self.held) - u64::from(back);
        bit / 8
    }
}

#[cfg(test)]
mod tests;
