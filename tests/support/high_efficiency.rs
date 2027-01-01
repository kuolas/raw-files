// SPDX-License-Identifier: GPL-3.0-or-later

//! Writes small streams of Nikon's High Efficiency raw data, for the tests of
//! the reader that the Cargo feature `jpeg-xs` adds.
//!
//! It is written from the format notes
//! (`docs/formats/nef/high-efficiency.md`), and shares no formula with the reader.
//! A stream is sound until a test changes a length, a number or the bytes
//! themselves. What its packets hold is either of two:
//!
//! - bytes of `FF` alone ([`Precinct::new`]). The flags then mark every group, and
//!   the rest is filler, so every index is zero. A length that is wrong leads to a
//!   header that cannot be right;
//! - the quantization indices a test gives ([`Precinct::of_indices`]), in any way
//!   of coding. This is an encoder of the entropy coding, and of nothing else.

/// How many bands a precinct has, and how many packets.
pub const BANDS: usize = 25;
pub const PACKETS: usize = 8;

/// The first and the last band of each packet.
pub const BANDS_OF_PACKETS: [(usize, usize); PACKETS] = [
    (0, 5),
    (6, 11),
    (12, 12),
    (13, 18),
    (19, 20),
    (21, 22),
    (12, 12),
    (23, 24),
];

/// The coding mode of every band in the files: with significance flags, and
/// predicted from the line above.
pub const MODE: u8 = 3;

/// A stream to write.
#[derive(Clone)]
pub struct HighEfficiency {
    /// The width and the height that the header states.
    pub size: (u16, u16),
    /// The precincts, from the top. A new slice starts after every 16.
    pub precincts: Vec<Precinct>,
}

/// The gain and the priority of each band.
const WEIGHTS: [(u8, u8); BANDS] = [
    (3, 2),
    (3, 19),
    (2, 9),
    (2, 22),
    (1, 10),
    (1, 21),
    (2, 5),
    (1, 3),
    (1, 17),
    (0, 1),
    (0, 7),
    (0, 13),
    (0, 11),
    (2, 6),
    (1, 4),
    (1, 16),
    (0, 0),
    (0, 8),
    (0, 14),
    (1, 20),
    (0, 18),
    (0, 15),
    (0, 23),
    (0, 12),
    (0, 24),
];

/// A precinct to write.
#[derive(Clone)]
pub struct Precinct {
    /// What is added to the length that its header states.
    pub length_off_by: i32,
    pub quantization: u8,
    pub refinement: u8,
    /// The coding mode of each band, in two bits.
    pub modes: [u8; BANDS],
    pub packets: [Packet; PACKETS],
    /// How many bytes follow the packets.
    pub filler: usize,
}

/// A packet to write: the bytes of each of its parts.
#[derive(Clone)]
pub struct Packet {
    pub raw_mode: bool,
    /// The significance flags, whose length no header states.
    pub flags: Vec<u8>,
    pub counts: Vec<u8>,
    pub data: Vec<u8>,
    pub signs: Vec<u8>,
    /// What is added to the lengths that the header states: of the data, of the
    /// bitplane counts and of the signs.
    pub lengths_off_by: [i32; 3],
}

/// A written stream, and where its parts start.
pub struct Written {
    pub bytes: Vec<u8>,
    pub slices: Vec<usize>,
    pub precincts: Vec<usize>,
    /// Those of each precinct.
    pub packets: Vec<[usize; PACKETS]>,
}

impl Precinct {
    /// A precinct with the modes of the files, where the flags of each packet take
    /// `flags` bytes. Every byte of its packets is `FF`.
    pub fn new(flags: [usize; PACKETS]) -> Self {
        let packets = flags.map(|flags| Packet {
            raw_mode: false,
            flags: vec![0xFF; flags],
            counts: vec![0xFF; 3],
            data: vec![0xFF; 5],
            signs: vec![0xFF; 2],
            lengths_off_by: [0; 3],
        });
        Self {
            length_off_by: 0,
            quantization: 2,
            refinement: 7,
            modes: [MODE; BANDS],
            packets,
            filler: 0,
        }
    }
}

/// How the precincts of a slice are to be coded.
#[derive(Clone, Copy)]
pub struct Coding {
    pub quantization: u8,
    pub refinement: u8,
    /// The coding mode of each band, in two bits.
    pub modes: [u8; BANDS],
    /// Whether each packet is in raw mode.
    pub raw_modes: [bool; PACKETS],
}

impl Coding {
    /// That of the files, with the quantization and the refinement given.
    pub fn new(quantization: u8, refinement: u8) -> Self {
        Self {
            quantization,
            refinement,
            modes: [MODE; BANDS],
            raw_modes: [false; PACKETS],
        }
    }

    /// The truncation position of `band`.
    pub fn truncation(&self, band: usize) -> i32 {
        let (gain, priority) = WEIGHTS[band];
        let refined = priority < self.refinement;
        (i32::from(self.quantization) - i32::from(gain) - i32::from(refined)).clamp(0, 15)
    }
}

/// How many coefficients a line of `band` has in an image `width` wide.
pub fn band_width(band: usize, width: u16) -> usize {
    let mut low = usize::from(width) / 2;
    // The level of the band across, and whether it is a low part.
    let (level, is_low) = match band {
        12 => return low,
        0 | 6 | 13 => (5, true),
        1 | 7 | 14 => (5, false),
        2 | 8 | 15 => (4, false),
        3 | 9 | 16 => (3, false),
        4 | 10 | 17 => (2, false),
        5 | 11 | 18 => (1, false),
        19 | 21 | 23 => (1, true),
        _ => (1, false),
    };
    for _ in 1..level {
        low -= low / 2;
    }
    if is_low { low - low / 2 } else { low / 2 }
}

/// The line of a band in a slice that the next one is predicted from: its bitplane
/// counts and its truncation position.
pub type LineAbove = Option<(Vec<i32>, i32)>;

/// The bits of a part, the first one in the highest bit of a byte.
#[derive(Default)]
struct Bits {
    bytes: Vec<u8>,
    count: usize,
}

impl Bits {
    fn push(&mut self, bit: bool) {
        if self.count % 8 == 0 {
            self.bytes.push(0);
        }
        *self.bytes.last_mut().unwrap() |= u8::from(bit) << (7 - self.count % 8);
        self.count += 1;
    }

    /// Adds the lowest `count` bits of `value`, the highest of them first.
    fn push_number(&mut self, value: i32, count: i32) {
        for bit in (0..count).rev() {
            self.push(value >> bit & 1 == 1);
        }
    }
}

impl Precinct {
    /// A precinct of an image `width` wide that holds the indices `index` gives, for
    /// a packet, a band and a place in the band's line, coded as `coding` says.
    ///
    /// `index` is asked for whole code groups, so for up to three places past the
    /// end of a band. `above` holds the last line of each band in the slice, and is
    /// `None` at its start.
    pub fn of_indices(
        width: u16,
        coding: &Coding,
        above: &mut [LineAbove; BANDS],
        index: impl Fn(usize, usize, usize) -> i32,
    ) -> Self {
        let packets = std::array::from_fn(|number| {
            let raw_mode = coding.raw_modes[number];
            let (mut flags, mut counts) = (Bits::default(), Bits::default());
            let (mut data, mut signs) = (Bits::default(), Bits::default());
            let (first, last) = BANDS_OF_PACKETS[number];
            for band in first..=last {
                let truncation = coding.truncation(band);
                let groups: Vec<[i32; 4]> = (0..band_width(band, width).div_ceil(4))
                    .map(|group| {
                        std::array::from_fn(|place| index(number, band, group * 4 + place))
                    })
                    .collect();
                // The fewest bits that hold the largest magnitude of the group. In raw
                // mode a group of zeros has 0, which can be under the truncation
                // position. In the coded form no count can.
                let line: Vec<i32> = groups
                    .iter()
                    .map(|group| {
                        let largest = group.map(i32::unsigned_abs).into_iter().max().unwrap();
                        if raw_mode && largest == 0 {
                            return 0;
                        }
                        truncation + (32 - largest.leading_zeros()) as i32
                    })
                    .collect();
                let (has_flags, is_predicted) =
                    (coding.modes[band] >= 2, coding.modes[band] % 2 == 1);
                let predictions: Vec<i32> = (0..line.len())
                    .map(|group| match &above[band] {
                        Some((counts, above)) if is_predicted => {
                            counts[group].max(*above).max(truncation)
                        }
                        _ => truncation,
                    })
                    .collect();
                if raw_mode {
                    for &count in &line {
                        counts.push_number(count, 4);
                    }
                } else {
                    for (line, predictions) in line.chunks(8).zip(predictions.chunks(8)) {
                        let is_as_predicted = has_flags && line == predictions;
                        if has_flags {
                            flags.push(is_as_predicted);
                        }
                        if is_as_predicted {
                            continue;
                        }
                        for (count, prediction) in line.iter().zip(predictions) {
                            for _ in 0..ones(count - prediction, prediction - truncation) {
                                counts.push(true);
                            }
                            counts.push(false);
                        }
                    }
                }
                for (group, count) in groups.iter().zip(&line) {
                    for plane in (0..count - truncation).rev() {
                        for index in group {
                            data.push(index.abs() >> plane & 1 == 1);
                        }
                    }
                    for index in group {
                        if *index != 0 {
                            signs.push(*index < 0);
                        }
                    }
                }
                above[band] = Some((line, truncation));
            }
            Packet {
                raw_mode,
                flags: flags.bytes,
                counts: counts.bytes,
                data: data.bytes,
                signs: signs.bytes,
                lengths_off_by: [0; 3],
            }
        });
        Self {
            length_off_by: 0,
            quantization: coding.quantization,
            refinement: coding.refinement,
            modes: coding.modes,
            packets,
            filler: 0,
        }
    }
}

/// How many 1 bits the code of a difference has, where the prediction is `room`
/// over the truncation position: the table of section 7, from right to left.
fn ones(difference: i32, room: i32) -> i32 {
    if difference > room {
        difference + room
    } else if difference >= 0 {
        2 * difference
    } else {
        -2 * difference - 1
    }
}

impl HighEfficiency {
    /// A stream for an image of `size`, whose height is a multiple of 4, that holds
    /// the indices `index` gives: for a precinct, a packet, a band and a place, as
    /// [`Precinct::of_indices`] asks for them. `coding` says how each precinct is
    /// coded.
    pub fn of_indices(
        size: (u16, u16),
        coding: impl Fn(usize) -> Coding,
        index: impl Fn(usize, usize, usize, usize) -> i32,
    ) -> Self {
        let mut above = [const { None }; BANDS];
        let precincts = (0..usize::from(size.1 / 4))
            .map(|precinct| {
                if precinct % 16 == 0 {
                    above = [const { None }; BANDS];
                }
                Precinct::of_indices(
                    size.0,
                    &coding(precinct),
                    &mut above,
                    |packet, band, place| index(precinct, packet, band, place),
                )
            })
            .collect();
        Self { size, precincts }
    }

    /// A stream for an image of `size`, whose height is a multiple of 4, with
    /// `precinct` as each of its precincts.
    pub fn new(size: (u16, u16), precinct: &Precinct) -> Self {
        Self {
            size,
            precincts: vec![precinct.clone(); usize::from(size.1 / 4)],
        }
    }

    /// The bytes of the stream, whose header states their number.
    pub fn write(&self) -> Written {
        let mut bytes = header(self.size);
        let (mut slices, mut precincts, mut packets) = (Vec::new(), Vec::new(), Vec::new());
        for (number, precinct) in self.precincts.iter().enumerate() {
            if number % 16 == 0 {
                slices.push(bytes.len());
                bytes.extend([0xFF, 0x20, 0, 4]);
                bytes.extend(u16::try_from(number / 16).unwrap().to_be_bytes());
            }
            precincts.push(bytes.len());
            packets.push(precinct.write(&mut bytes));
        }
        bytes.extend([0xFF, 0x11]);
        state_length(&mut bytes);
        Written {
            bytes,
            slices,
            precincts,
            packets,
        }
    }
}

/// Puts the length of `stream` in its header.
pub fn state_length(stream: &mut [u8]) {
    let length = u32::try_from(stream.len()).unwrap();
    stream[42..46].copy_from_slice(&length.to_be_bytes());
}

impl Precinct {
    /// Adds the precinct to `bytes`, and gives where each packet starts.
    fn write(&self, bytes: &mut Vec<u8>) -> [usize; PACKETS] {
        let header_at = bytes.len();
        bytes.extend([0, 0, 0, self.quantization, self.refinement]);
        let modes = self
            .modes
            .iter()
            .fold(0_u64, |bits, mode| bits * 4 + u64::from(*mode));
        // 50 bits, and six more to fill the last byte.
        bytes.extend(&(modes * 64).to_be_bytes()[1..]);
        let content_at = bytes.len();
        let starts = std::array::from_fn(|number| {
            let start = bytes.len();
            self.packets[number].write(bytes);
            start
        });
        bytes.resize(bytes.len() + self.filler, 0);
        let length = off_by(bytes.len() - content_at, self.length_off_by);
        bytes[header_at..header_at + 3].copy_from_slice(&length.to_be_bytes()[5..]);
        starts
    }
}

impl Packet {
    /// Adds the packet to `bytes`.
    fn write(&self, bytes: &mut Vec<u8>) {
        let [data, counts, signs] = self.lengths_off_by;
        // A bit, then the lengths in 20, 20 and 15 bits.
        let mut header = u64::from(self.raw_mode);
        header = header * (1 << 20) + off_by(self.data.len(), data);
        header = header * (1 << 20) + off_by(self.counts.len(), counts);
        header = header * (1 << 15) + off_by(self.signs.len(), signs);
        bytes.extend(&header.to_be_bytes()[1..]);
        for part in [&self.flags, &self.counts, &self.data, &self.signs] {
            bytes.extend(part);
        }
    }
}

/// `length` with `change` added.
fn off_by(length: usize, change: i32) -> u64 {
    u64::try_from(i64::try_from(length).unwrap() + i64::from(change)).unwrap()
}

/// The header of every measured file, for an image of `size` and with a length of
/// zero (section 3 of the notes).
fn header(size: (u16, u16)) -> Vec<u8> {
    let mut capabilities = b"CONTACT_INTOPIX_\xEF\xC0".to_vec();
    capabilities.resize(32, 0);

    // The length, the profile and the level, then the size.
    let mut picture = vec![0; 8];
    picture.extend(size.0.to_be_bytes());
    picture.extend(size.1.to_be_bytes());
    // The width of a precinct, the precincts a slice, the components, the
    // coefficients a code group, the code groups a significance group, the nominal
    // bits, and four bytes of smaller fields.
    picture.extend([0, 0, 0, 16, 4, 4, 8, 18, 0x44, 0x10, 0x51, 0x14]);
    picture.extend([
        0x50, 0x88, 0x70, 0x83, 0xF0, 0x15, 0x23, 0xD1, 0x49, 0xCD, 0x3F, 0x7F, 0x07,
    ]);

    let components = [0x51, 0x51, 0x00, 0x51].map(|own| [14, 0x11, own]).concat();

    let weights: Vec<u8> = WEIGHTS
        .iter()
        .flat_map(|&(gain, priority)| [gain, priority])
        .collect();

    let mut bytes = vec![0xFF, 0x10];
    for (marker, payload) in [
        (0x50, capabilities),
        (0x12, picture),
        (0x13, components),
        (0x14, weights),
    ] {
        bytes.extend([0xFF, marker]);
        // A length counts itself.
        bytes.extend(u16::try_from(payload.len() + 2).unwrap().to_be_bytes());
        bytes.extend(payload);
    }
    bytes
}
