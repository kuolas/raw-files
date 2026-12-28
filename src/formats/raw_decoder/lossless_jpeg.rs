// SPDX-License-Identifier: GPL-3.0-or-later

//! The reader of lossless JPEG: ITU-T Recommendation T.81, Annex H, with
//! Huffman codes. Raw data is stored in such streams, one a tile.
//!
//! A stream codes each sample as the difference from a prediction. This
//! reader gives what every stream has alike: what its headers say, and the
//! differences in the order they are stored. The caller checks the headers
//! against what it decodes, predicts, and puts each sample in its place.
//!
//! - [`LosslessJpeg::parse`] reads the headers, up to the coded samples.
//! - [`LosslessJpeg::differences`] then builds the codes the scan names and
//!   gives the [`Differences`].
//!
//! It works on bytes in memory: a tile is small, and the caller bounds how
//! many of its bytes are read. Every step goes forward in them, so it ends on
//! any input. A table of codes is built only when the scan names it, so a
//! stream of nothing but tables costs no more than its bytes.

use std::ops::Range;

/// The codes of the markers read here (T.81 Table B.1). The first is the
/// start of a lossless frame with Huffman codes.
const SOF3: u8 = 0xC3;
const DHT: u8 = 0xC4;
const SOI: u8 = 0xD8;
const EOI: u8 = 0xD9;
const SOS: u8 = 0xDA;
const DRI: u8 = 0xDD;

/// The most components a scan can have (T.81 Table B.3).
const MOST_COMPONENTS: usize = 4;

/// How many tables of codes a stream can hold at once (T.81 B.2.4.2).
const DESTINATIONS: usize = 4;

/// The length of the longest code, in bits (T.81 B.2.4.2).
const LONGEST: usize = 16;

/// The highest category of a difference, the one whose code no bits follow
/// (T.81 Table H.2).
const HIGHEST_CATEGORY: u8 = 16;

/// The most bits a difference takes: the longest code, and those of the
/// category under the highest.
const MOST_BITS: u32 = LONGEST as u32 + HIGHEST_CATEGORY as u32 - 1;

/// Why the headers of a stream give no image to decode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Refusal {
    /// The stream is sound as far as it was read, and is of another kind: its
    /// frame is not of the lossless process with Huffman codes, or its scan
    /// does not hold the frame's components in their order.
    AnotherKind,
    /// The headers do not hold together, at this byte of the stream.
    Broken(usize),
}

/// One component of the image, as the frame header describes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Component {
    /// Its name in the scan header.
    id: u8,
    /// How many samples of it are together in one unit of the scan, across
    /// and down.
    pub(super) sampling: (u8, u8),
}

/// What the headers of a lossless JPEG say of its image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Header {
    /// The bits of a sample.
    pub(super) precision: u8,
    /// How many samples there are across, in the component with the most.
    pub(super) width: u16,
    /// The same down.
    pub(super) height: u16,
    /// The components, in the order in which the scan holds them.
    pub(super) components: Vec<Component>,
    /// Which neighbors a sample is told from: 1 is the one to its left.
    pub(super) predictor: u8,
    /// How many low bits of each sample were left out.
    pub(super) point_transform: u8,
    /// After how many units the prediction starts again; 0 for never.
    pub(super) restart_interval: u16,
}

/// A lossless JPEG whose headers were read.
#[derive(Debug)]
pub(super) struct LosslessJpeg<'a> {
    stream: &'a [u8],
    pub(super) header: Header,
    /// Which table each component's codes are in.
    destinations: Vec<usize>,
    /// Where the specification of each table is: 16 counts, then what each
    /// code stands for.
    tables: [Option<Range<usize>>; DESTINATIONS],
    /// Where the coded samples start.
    scan_at: usize,
}

impl<'a> LosslessJpeg<'a> {
    /// Reads the headers of `stream`, from SOI to the header of its first
    /// scan.
    ///
    /// The segments may come in any order that T.81 allows, and those that
    /// say nothing of the samples, such as a comment, are passed over.
    ///
    /// # Errors
    ///
    /// [`Refusal::AnotherKind`] and [`Refusal::Broken`], as they say.
    pub(super) fn parse(stream: &'a [u8]) -> Result<Self, Refusal> {
        if !stream.starts_with(&[0xFF, SOI]) {
            return Err(Refusal::Broken(0));
        }
        let mut at = 2;
        let mut frame = None;
        let mut tables = [const { None }; DESTINATIONS];
        let mut restart_interval = 0;
        loop {
            let broken = Refusal::Broken(at);
            let (marker, payload) = segment(stream, at).ok_or(broken)?;
            let bytes = &stream[payload.clone()];
            at = payload.end;
            match marker {
                SOF3 if frame.is_none() => frame = Some(read_frame(bytes).ok_or(broken)?),
                // A second frame, or a frame of another process. C8 is
                // reserved, and CC says how arithmetic codes are read.
                0xC0..=0xCF if marker != DHT => return Err(Refusal::AnotherKind),
                DHT => find_tables(bytes, payload.start, &mut tables).ok_or(broken)?,
                DRI => {
                    let interval = bytes.try_into().map_err(|_| broken)?;
                    restart_interval = u16::from_be_bytes(interval);
                }
                SOS => {
                    let mut header: Header = frame.ok_or(broken)?;
                    header.restart_interval = restart_interval;
                    let destinations = read_scan(bytes, &mut header, broken)?;
                    return Ok(Self {
                        stream,
                        header,
                        destinations,
                        tables,
                        scan_at: at,
                    });
                }
                _ => {}
            }
        }
    }

    /// The differences of the samples. `None` when a table that the scan
    /// names is missing, or holds more codes than its lengths have room for.
    pub(super) fn differences(&self) -> Option<Differences<'a>> {
        let mut codes: Vec<Codes> = Vec::new();
        let mut built = [None; DESTINATIONS];
        let mut of_component = [0; MOST_COMPONENTS];
        for (component, &destination) in of_component.iter_mut().zip(&self.destinations) {
            if built[destination].is_none() {
                let table = self.tables[destination].clone()?;
                codes.push(Codes::new(&self.stream[table])?);
                built[destination] = Some(codes.len() - 1);
            }
            *component = built[destination]?;
        }
        Some(Differences {
            codes,
            of_component,
            bits: Bits {
                stream: self.stream,
                first: self.scan_at,
                next: self.scan_at,
                bits: 0,
                held: 0,
            },
        })
    }
}

/// The marker at `at` in `stream`, after any fill bytes, and where the
/// payload of its segment is. `None` when there is no marker, when it is one
/// that has no segment, and when the segment runs past the end.
fn segment(stream: &[u8], at: usize) -> Option<(u8, Range<usize>)> {
    let rest = stream.get(at..)?;
    let fill = rest.iter().take_while(|&&byte| byte == 0xFF).count();
    if fill == 0 {
        return None;
    }
    let marker = *rest.get(fill)?;
    // A stuffed byte, TEM, and the restart markers with SOI and EOI.
    if matches!(marker, 0x00 | 0x01 | 0xD0..=EOI) {
        return None;
    }
    let length_at = at + fill + 1;
    let length = stream.get(length_at..)?.first_chunk::<2>()?;
    let end = length_at + usize::from(u16::from_be_bytes(*length));
    // The length counts its own two bytes.
    let payload = length_at + 2..end;
    stream.get(payload.clone())?;
    Some((marker, payload))
}

/// What the payload of a frame header says (T.81 B.2.2). `None` when it does
/// not have the length that its count of components gives, when a side is
/// zero, and when the precision or a sampling factor is none that T.81 has.
fn read_frame(payload: &[u8]) -> Option<Header> {
    let (&[precision, y0, y1, x0, x1, count], rest) = payload.split_first_chunk::<6>()?;
    let (specified, []) = rest.as_chunks::<3>() else {
        return None;
    };
    let components: Vec<Component> = specified
        .iter()
        .map(|&[id, sampling, _]| Component {
            id,
            sampling: (sampling >> 4, sampling & 0xF),
        })
        .collect();
    let (width, height) = (u16::from_be_bytes([x0, x1]), u16::from_be_bytes([y0, y1]));
    let sound = components.len() == usize::from(count)
        && count > 0
        && width > 0
        && height > 0
        && (2..=16).contains(&precision)
        && components.iter().all(|&Component { sampling, .. }| {
            [sampling.0, sampling.1]
                .iter()
                .all(|side| (1..=4).contains(side))
        });
    sound.then_some(Header {
        precision,
        width,
        height,
        components,
        predictor: 0,
        point_transform: 0,
        restart_interval: 0,
    })
}

/// Finds the tables in the payload of a DHT segment, which starts at byte
/// `start` of the stream, and puts the place of each in `tables`. A later one
/// takes the place of an earlier one of its destination. `None` when a table
/// runs past the segment or has no destination of T.81's.
fn find_tables(
    payload: &[u8],
    start: usize,
    tables: &mut [Option<Range<usize>>; DESTINATIONS],
) -> Option<()> {
    let mut at = 0;
    while let Some(&class_and_destination) = payload.get(at) {
        let counts = payload.get(at + 1..)?.first_chunk::<LONGEST>()?;
        let codes: usize = counts.iter().map(|&count| usize::from(count)).sum();
        let end = at + 1 + LONGEST + codes;
        payload.get(at..end)?;
        // The class in the high bits is 0, or 1 for a table that only the
        // other processes use.
        match class_and_destination {
            0..=3 => {
                let table = start + at + 1..start + end;
                tables[usize::from(class_and_destination)] = Some(table);
            }
            0x10..=0x13 => {}
            _ => return None,
        }
        at = end;
    }
    Some(())
}

/// Reads the payload of a scan header (T.81 B.2.3) into `header`, and gives
/// the table of each component.
///
/// # Errors
///
/// `broken` when the payload does not have the length that its count of
/// components gives, or names a table past the last;
/// [`Refusal::AnotherKind`] when its components are not the frame's.
fn read_scan(payload: &[u8], header: &mut Header, broken: Refusal) -> Result<Vec<usize>, Refusal> {
    let (&count, rest) = payload.split_first().ok_or(broken)?;
    let (specified, &[predictor, _, transforms]) = rest.split_last_chunk::<3>().ok_or(broken)?;
    let (specified, []) = specified.as_chunks::<2>() else {
        return Err(broken);
    };
    if specified.len() != usize::from(count) {
        return Err(broken);
    }
    let ids = specified.iter().map(|&[id, _]| id);
    let in_order = ids.eq(header.components.iter().map(|component| component.id));
    if !in_order || specified.len() > MOST_COMPONENTS {
        return Err(Refusal::AnotherKind);
    }
    header.predictor = predictor;
    header.point_transform = transforms & 0xF;
    let table = |&[_, tables]: &[u8; 2]| usize::from(tables >> 4);
    let destinations: Vec<usize> = specified.iter().map(table).collect();
    if destinations.iter().any(|&table| table >= DESTINATIONS) {
        return Err(broken);
    }
    Ok(destinations)
}

/// One table of codes, by the next bits of the stream, as many as its longest
/// code has.
#[derive(Debug)]
struct Codes {
    /// How long the code is that the bits start with, and the category it
    /// stands for. The length is zero for bits that start none.
    table: Vec<(u8, u8)>,
    longest: u32,
}

impl Codes {
    /// The codes of `specification`, the 16 counts and what each code stands
    /// for (T.81 C.2). The codes of one length follow one another, and the
    /// first of the next length goes on from the last.
    ///
    /// `None` when there is no code, when there are more than the lengths
    /// have room for, and when one stands for no category.
    fn new(specification: &[u8]) -> Option<Self> {
        let (counts, categories) = specification.split_first_chunk::<LONGEST>()?;
        let longest = 1 + counts.iter().rposition(|&count| count > 0)?;
        if categories
            .iter()
            .any(|&category| category > HIGHEST_CATEGORY)
        {
            return None;
        }
        let room = 1 << longest;
        let mut table = Vec::with_capacity(room);
        let mut categories = categories.iter();
        for (length, &count) in (1..=longest).zip(counts) {
            for &category in categories.by_ref().take(usize::from(count)) {
                // Every value of the bits after the code leads to it.
                let end = table.len() + (1 << (longest - length));
                if end > room {
                    return None;
                }
                table.resize(end, (length as u8, category));
            }
        }
        table.resize(room, (0, 0));
        Some(Self {
            table,
            longest: longest as u32,
        })
    }
}

/// The differences between the samples and their predictions, in the order in
/// which the stream stores them.
#[derive(Debug)]
pub(super) struct Differences<'a> {
    /// The tables the scan names, each once.
    codes: Vec<Codes>,
    /// Which of them holds each component's codes.
    of_component: [usize; MOST_COMPONENTS],
    bits: Bits<'a>,
}

impl Differences<'_> {
    /// Takes the next difference, which is a sample of the component at
    /// `component` in the header's list. It counts modulo 2^16, as T.81
    /// H.1.2.1 has it: adding it to the prediction with
    /// [`u16::wrapping_add`] gives the sample.
    ///
    /// `None`, and nothing taken, where the coded samples end: at a marker, at
    /// the end of the stream and at bits that are no code.
    #[inline]
    pub(super) fn next(&mut self, component: usize) -> Option<u16> {
        let codes = &self.codes[self.of_component[component]];
        if self.bits.held < MOST_BITS {
            self.bits.fill();
        }
        let (length, category) = codes.table[self.bits.peek(codes.longest) as usize];
        // Nothing follows the code of the highest category.
        let rest = u32::from(category % HIGHEST_CATEGORY);
        if length == 0 || u32::from(length) + rest > self.bits.held {
            return None;
        }
        self.bits.take(u32::from(length));
        let value = self.bits.take(rest);
        Some(match category {
            0 => 0,
            HIGHEST_CATEGORY => 1 << 15,
            // A first bit of 0 is a negative difference, one less than the
            // bits say (T.81 Figure F.12). At most 15 bits.
            _ if value >> (rest - 1) == 0 => (value as u16).wrapping_sub((1 << rest) - 1),
            _ => value as u16,
        })
    }

    /// Where in the stream the byte is that holds the next bit.
    pub(super) fn position(&self) -> usize {
        self.bits.position()
    }
}

/// The bits of the coded samples, the most significant bit of each byte
/// first, without the zero byte that follows each `FF` (T.81 B.1.1.5).
#[derive(Debug)]
struct Bits<'a> {
    stream: &'a [u8],
    /// Where the coded samples start.
    first: usize,
    /// Where the next byte to take is.
    next: usize,
    /// The bits held, from the most significant one down, and zeros below
    /// them.
    bits: u64,
    held: u32,
}

impl Bits<'_> {
    /// Holds 57 bits or more, or every bit there is before a marker or the
    /// end of the stream.
    #[inline]
    fn fill(&mut self) {
        if let Some(bytes) = self.stream[self.next..].first_chunk::<8>() {
            let bytes = u64::from_be_bytes(*bytes);
            let whole = (64 - self.held) / 8;
            // Whether one of the eight is `FF`: whether one of the others is
            // zero.
            let others = !bytes;
            let zero = others.wrapping_sub(0x0101_0101_0101_0101) & !others & 0x8080_8080_8080_8080;
            if zero == 0 && whole > 0 {
                // Only as many whole bytes as there is room for.
                let kept = bytes >> (64 - whole * 8) << (64 - whole * 8);
                self.bits |= kept >> self.held;
                self.held += whole * 8;
                self.next += whole as usize;
                return;
            }
        }
        self.fill_by_bytes();
    }

    /// [`fill`](Self::fill) where an `FF` or the end is near, a byte at a time.
    fn fill_by_bytes(&mut self) {
        while self.held <= 56 {
            let taken = match self.stream[self.next..] {
                [0xFF, 0x00, ..] => 2,
                // A marker, or an `FF` that nothing follows.
                [0xFF, ..] | [] => return,
                _ => 1,
            };
            self.bits |= u64::from(self.stream[self.next]) << (56 - self.held);
            self.held += 8;
            self.next += taken;
        }
    }

    /// The next `count` bits, 1 to 16, as a number, with zeros for those
    /// past the last one held.
    #[inline]
    fn peek(&self, count: u32) -> u32 {
        (self.bits >> (64 - count)) as u32
    }

    /// Takes the next `count` bits, at most 16 and no more than are held.
    #[inline]
    fn take(&mut self, count: u32) -> u32 {
        // In two steps, since a shift by 64 is not one.
        let taken = (self.bits >> 1 >> (63 - count)) as u32;
        self.bits <<= count;
        self.held -= count;
        taken
    }

    /// Where the byte is that holds the next bit. Counted back from the next
    /// byte to take, over the zero after each `FF`.
    fn position(&self) -> usize {
        let mut at = self.next;
        for _ in 0..self.held.div_ceil(8) {
            // A header can end in `FF`, and the first byte after it be zero.
            at -= if self.stream[self.first..at].ends_with(&[0xFF, 0x00]) {
                2
            } else {
                1
            };
        }
        at
    }
}

#[cfg(test)]
mod tests;
