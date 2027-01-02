// SPDX-License-Identifier: GPL-3.0-or-later

//! The samples of a lossless JPEG, a row at a time, as T.81 predicts them
//! (H.1.2.1).
//!
//! A row holds the samples of one place after those of the place before it, a
//! sample of each component together. This is the order in which the stream
//! codes them, and in which a DNG's strip or tile holds its own, whose width
//! and height can be others (`docs/formats/dng/raw-data.md`, section 4).
//!
//! A stream can hold a whole image. So it is read from the file in pieces, and
//! never held whole.

use std::io::{Read, Seek};
use std::mem;

use super::{Bits, Header, HighestCategory, LosslessJpeg, MOST_BITS, MOST_FILL, Refusal, Tables};
use crate::error::Result;
use crate::formats::raw_decoder::strips::Strip;
use crate::io::Source;

/// How many bytes are read from the file at a time. The headers must end within
/// the first of them.
const PIECE: u64 = 1024 * 1024;

/// How many bytes before the next one are kept: those that can hold bits not
/// taken yet, eight with a zero after each.
const KEPT: usize = 16;

/// The bytes of a row beside those of its samples: a restart marker before it
/// with its fill bytes, and the eight that are looked at together after it.
const BESIDE: usize = MOST_FILL + 2 + 8;

/// The memory that decoding a stream takes, for one stream after another. A
/// stream of a few bytes can say that its rows are long, and a file can hold
/// many such streams. So the rows are never cleared for the next stream.
#[derive(Debug, Default)]
pub(crate) struct Buffers {
    window: Vec<u8>,
    row: Vec<u16>,
    above: Vec<u16>,
}

/// The rows of a stream's samples, from the top.
pub(crate) struct Rows<'s, R> {
    header: Header,
    tables: Tables,
    /// What the first sample of each component is told from, at the start of
    /// the stream and after each restart.
    start: u16,
    /// How many rows were begun. All of them, once the samples ended.
    begun: usize,
    /// After how many rows the prediction starts again; `None` for never.
    interval: Option<usize>,
    /// The last row, and the one above it, both as long as a row or longer. What
    /// they hold past what was decoded means nothing.
    row: &'s mut Vec<u16>,
    above: &'s mut Vec<u16>,
    /// How many samples a row has.
    len: usize,
    window: Window<'s, R>,
    /// The next bits, and those that the last row starts with.
    at: Held,
    row_at: Held,
}

/// The part of a stream that is in memory.
struct Window<'s, R> {
    src: &'s mut Source<R>,
    bytes: &'s mut Vec<u8>,
    /// Where the coded samples start in `bytes`, or 0 when they started before.
    first: usize,
    /// What of the stream is after `bytes`.
    rest: Strip,
}

/// Where [`Bits`] were in the window.
#[derive(Clone, Copy, Debug)]
struct Held {
    next: usize,
    bits: u64,
    held: u32,
}

impl Held {
    fn of(bits: &Bits<'_>) -> Self {
        Self {
            next: bits.next,
            bits: bits.bits,
            held: bits.held,
        }
    }

    /// The bits from here on, in `window`.
    fn on<'a, R>(self, window: &'a Window<'_, R>) -> Bits<'a> {
        Bits {
            stream: window.bytes,
            first: window.first,
            next: self.next,
            bits: self.bits,
            held: self.held,
        }
    }
}

/// What the headers say of the stream that is in `strip` of `src`, by the bytes that
/// [`Rows::read`] finds them in. The inner result is that of [`LosslessJpeg::parse`]. So
/// it gives the headers of a stream that [`Rows`] does not decode too, such as one with
/// several samples of a component at a place.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(crate) fn header<R: Read + Seek>(
    src: &mut Source<R>,
    strip: Strip,
) -> Result<std::result::Result<Header, Refusal>> {
    let mut bytes = Vec::new();
    src.read_into(strip.offset, strip.len.min(PIECE), &mut bytes)?;
    Ok(LosslessJpeg::parse(&bytes).map(|jpeg| jpeg.header))
}

impl<'s, R: Read + Seek> Rows<'s, R> {
    /// The rows of the stream that is in `strip` of `src`, whose codes of the
    /// highest category are followed by `highest`, decoded in `buffers`. The inner
    /// result says why the stream gives none:
    ///
    /// - [`Refusal::AnotherKind`] as for [`LosslessJpeg::parse`], and when the
    ///   stream has several components and one of them has more than one sample
    ///   a place. No raw data that is read by rows is stored so;
    /// - [`Refusal::Broken`] as for [`LosslessJpeg::parse`]; and when its
    ///   predictor is not 1 to 7, when it leaves out every bit of a sample, when
    ///   a restart interval does not hold whole rows, which T.81 has it do
    ///   (H.1.1), and when a table is missing or is none.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    pub(crate) fn read(
        src: &'s mut Source<R>,
        strip: Strip,
        highest: HighestCategory,
        buffers: &'s mut Buffers,
    ) -> Result<std::result::Result<Self, Refusal>> {
        let Buffers { window, row, above } = buffers;
        let len = strip.len.min(PIECE);
        src.read_into(strip.offset, len, window)?;
        let rest = Strip {
            offset: strip.offset + len,
            len: strip.len - len,
        };
        let window = Window {
            src,
            bytes: window,
            first: 0,
            rest,
        };
        Ok(Self::of(window, highest, [row, above]))
    }

    /// [`read`](Self::read), once the first bytes are in `window`.
    fn of(
        mut window: Window<'s, R>,
        highest: HighestCategory,
        [row, above]: [&'s mut Vec<u16>; 2],
    ) -> std::result::Result<Self, Refusal> {
        let jpeg = LosslessJpeg::parse(window.bytes)?;
        let broken = Refusal::Broken(0);
        let tables = jpeg.tables(highest);
        let (header, next) = (jpeg.header, jpeg.scan_at);
        // One component alone is in rows, whatever its factors (T.81 A.2.2).
        let mut factors = header.components.iter().map(|component| component.sampling);
        if header.components.len() > 1 && factors.any(|factors| factors != (1, 1)) {
            return Err(Refusal::AnotherKind);
        }
        let depth = header
            .precision
            .checked_sub(header.point_transform)
            .filter(|&depth| depth > 0)
            .ok_or(broken)?;
        let (width, interval) = (header.width, header.restart_interval);
        if !(1..=7).contains(&header.predictor) || interval % width != 0 {
            return Err(broken);
        }
        let at = Held {
            next,
            bits: 0,
            held: 0,
        };
        window.first = next;
        let len = usize::from(width) * header.components.len();
        for row in [&mut *row, &mut *above] {
            row.resize(row.len().max(len), 0);
        }
        Ok(Self {
            tables: tables.ok_or(broken)?,
            header,
            start: 1 << (depth - 1),
            begun: 0,
            interval: (interval > 0).then_some((interval / width).into()),
            row,
            above,
            len,
            window,
            at,
            row_at: at,
        })
    }

    /// What the stream's headers say.
    pub(crate) fn header(&self) -> &Header {
        &self.header
    }

    /// The next row. It is shorter where the coded samples end inside it, and
    /// then the last. `None` after the last. The samples end where a marker, or
    /// the end of the stream, comes before the last of them, at bits that are
    /// no code, and where a restart marker is missing or has another number
    /// than its turn.
    ///
    /// The samples are as coded: without the low bits that the header says were
    /// left out, and not checked against its precision.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    pub(crate) fn next(&mut self) -> Result<Option<&[u16]>> {
        let height = usize::from(self.header.height);
        if self.begun == height {
            return Ok(None);
        }
        // Every byte the row can take, each with a zero after it.
        let most = self.len * MOST_BITS as usize / 8 * 2 + BESIDE;
        self.at.next = self.window.hold(self.at.next, most)?;
        self.row_at = self.at;
        let mut bits = self.at.on(&self.window);
        let first = match self.interval {
            _ if self.begun == 0 => true,
            Some(interval) if self.begun.is_multiple_of(interval) => {
                // The first interval ends with the marker of number 0.
                if !bits.restart(self.begun / interval - 1) {
                    self.begun = height;
                    return Ok(None);
                }
                true
            }
            _ => false,
        };
        self.begun += 1;
        mem::swap(self.row, self.above);
        self.row_at = Held::of(&bits);
        let row = Row {
            tables: &self.tables,
            components: self.header.components.len(),
            row: &mut self.row[..self.len],
            above: &self.above[..self.len],
        };
        let decoded = row.decode(
            &mut bits,
            self.header.predictor,
            first.then_some(self.start),
        );
        self.at = Held::of(&bits);
        if decoded < self.len {
            self.begun = height;
        }
        Ok(Some(&self.row[..decoded]).filter(|row| !row.is_empty()))
    }

    /// Where in the file the next code is. After the last row it is where the
    /// coded samples end, or cannot be read on.
    pub(crate) fn position(&self) -> u64 {
        self.window.offset(&self.at.on(&self.window))
    }

    /// Where in the file the code is of the sample at `index` of the last row.
    /// It reads the row's codes again.
    pub(crate) fn position_in_row(&self, index: usize) -> u64 {
        let mut bits = self.row_at.on(&self.window);
        for at in 0..index {
            let _ = self
                .tables
                .next(&mut bits, at % self.header.components.len());
        }
        self.window.offset(&bits)
    }
}

impl<R: Read + Seek> Window<'_, R> {
    /// Holds `count` bytes from the one at `next` on, or every one that is left,
    /// and says where that byte is then. It drops those far enough before it.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    fn hold(&mut self, next: usize, count: usize) -> Result<usize> {
        if self.bytes.len() - next >= count || self.rest.len == 0 {
            return Ok(next);
        }
        let dropped = next.saturating_sub(KEPT);
        self.bytes.drain(..dropped);
        self.first = self.first.saturating_sub(dropped);
        let len = PIECE.max(count as u64).min(self.rest.len);
        let mut read = Vec::new();
        self.src.read_into(self.rest.offset, len, &mut read)?;
        self.bytes.extend_from_slice(&read);
        self.rest.offset += len;
        self.rest.len -= len;
        Ok(next - dropped)
    }

    /// Where in the file the byte is that holds the next of `bits`.
    fn offset(&self, bits: &Bits<'_>) -> u64 {
        self.rest.offset - (self.bytes.len() - bits.position()) as u64
    }
}

/// A row to decode.
struct Row<'a> {
    tables: &'a Tables,
    components: usize,
    row: &'a mut [u16],
    above: &'a [u16],
}

impl Row<'_> {
    /// Decodes the row from `bits`, and says how many of its samples there are.
    /// `start` is given for the first row of the stream or of an interval.
    fn decode(self, bits: &mut Bits<'_>, predictor: u8, start: Option<u16>) -> usize {
        for component in 0..self.components {
            let prediction = start.unwrap_or(self.above[component]);
            let Some(difference) = self.tables.next(bits, component) else {
                return component;
            };
            self.row[component] = prediction.wrapping_add(difference);
        }
        // T.81 Table H.1: `a` is the sample to the left, `b` the one above and
        // `c` the one above that to the left. Nothing is cut to the precision,
        // and the shifts keep the sign.
        match predictor {
            _ if start.is_some() => self.rest(bits, |a, _, _| a),
            2 => self.rest(bits, |_, b, _| b),
            3 => self.rest(bits, |_, _, c| c),
            4 => self.rest(bits, |a, b, c| a + b - c),
            5 => self.rest(bits, |a, b, c| a + ((b - c) >> 1)),
            6 => self.rest(bits, |a, b, c| b + ((a - c) >> 1)),
            7 => self.rest(bits, |a, b, _| (a + b) >> 1),
            _ => self.rest(bits, |a, _, _| a),
        }
    }

    /// [`decode`](Self::decode) after the first place, where `predict` tells
    /// each sample from its neighbors.
    #[inline]
    fn rest(self, bits: &mut Bits<'_>, predict: impl Fn(i32, i32, i32) -> i32) -> usize {
        let Self {
            tables,
            components,
            row,
            above,
        } = self;
        let len = row.len();
        let above = &above[..len];
        let mut at = components;
        while at < len {
            for component in 0..components {
                let [a, b, c] = [row[at - components], above[at], above[at - components]];
                let Some(difference) = tables.next(bits, component) else {
                    return at;
                };
                // The difference counts modulo 2^16, and so does the sum.
                let prediction = predict(a.into(), b.into(), c.into()) as u16;
                row[at] = prediction.wrapping_add(difference);
                at += 1;
            }
        }
        len
    }
}

#[cfg(test)]
mod tests;
