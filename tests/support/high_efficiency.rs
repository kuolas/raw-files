// SPDX-License-Identifier: GPL-3.0-or-later

//! Writes small streams of Nikon's High Efficiency raw data, for the tests of
//! the reader that the Cargo feature `jpeg-xs` adds.
//!
//! It is written from the format notes
//! (`docs/formats/nef/high-efficiency.md`), and shares no formula with the reader.
//! A stream has the right structure until a test changes a length, a number or the
//! bytes themselves. What the packets hold is no picture: every byte of it is
//! `FF`, which makes a length that is wrong lead to a header that cannot be right.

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

/// A packet to write: how many bytes each of its parts takes.
#[derive(Clone, Copy)]
pub struct Packet {
    pub raw_mode: bool,
    /// The significance flags, whose length no header states.
    pub flags: usize,
    pub counts: usize,
    pub data: usize,
    pub signs: usize,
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
    /// `flags` bytes.
    pub fn new(flags: [usize; PACKETS]) -> Self {
        let mut packets = [Packet {
            raw_mode: false,
            flags: 0,
            counts: 3,
            data: 5,
            signs: 2,
            lengths_off_by: [0; 3],
        }; PACKETS];
        for (packet, flags) in packets.iter_mut().zip(flags) {
            packet.flags = flags;
        }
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

impl HighEfficiency {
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
        let starts = self.packets.map(|packet| {
            let start = bytes.len();
            packet.write(bytes);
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
        header = header * (1 << 20) + off_by(self.data, data);
        header = header * (1 << 20) + off_by(self.counts, counts);
        header = header * (1 << 15) + off_by(self.signs, signs);
        bytes.extend(&header.to_be_bytes()[1..]);
        let parts = self.flags + self.counts + self.data + self.signs;
        bytes.resize(bytes.len() + parts, 0xFF);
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

    // The gain and the priority of each band.
    let weights = [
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
    let weights: Vec<u8> = weights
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
