// SPDX-License-Identifier: GPL-3.0-or-later

//! Writes lossless JPEG streams, and Sony's tiles of them, for the tests of
//! Sony's lossless raw data and for the seeds of the fuzz target of raw data.
//!
//! It is written from ITU-T Recommendation T.81, Annexes A, B, C, F and H, one
//! bit at a time, and shares no formula with the decoder. A test changes one
//! field to get a stream the decoder does not read, or bytes of the result
//! to get a damaged one.

/// The width and the height of one of Sony's tiles.
pub const TILE: usize = 512;

/// A lossless JPEG to write: how its samples are coded, and in what frame.
#[derive(Clone, Debug)]
pub struct LosslessJpeg {
    /// The code of the frame header's marker: `C3`, lossless with Huffman
    /// codes.
    pub marker: u8,
    pub precision: u8,
    pub width: u16,
    /// The height the frame header gives. The samples can have fewer rows.
    pub height: u16,
    /// The sampling factors of each component, as the frame header holds
    /// them: the horizontal one in the high four bits.
    pub sampling: Vec<u8>,
    /// The predictor. The samples are written with 1 or 2; any other is only
    /// named in the scan header.
    pub predictor: u8,
    pub point_transform: u8,
    /// The restart interval, in a segment of its own. The samples are written
    /// without restarts.
    pub restart_interval: Option<u16>,
    /// The Huffman codes of each component, in a table of its own: how many
    /// bits a code takes and the category it stands for, the shortest first.
    /// One list is for all components, in one table.
    pub codes: Vec<Vec<(u8, u8)>>,
}

impl LosslessJpeg {
    /// The JPEG of one of Sony's tiles of YCbCr: 512 by 512 places of luma,
    /// `sampling` of them, across and down, to a unit with one sample of each
    /// chroma. The luma has a table of codes, and the two chromas another.
    pub fn sony_ycbcr_tile(sampling: (u8, u8)) -> Self {
        Self {
            precision: 16,
            width: 512,
            height: 512,
            sampling: vec![sampling.0 << 4 | sampling.1, 0x11, 0x11],
            codes: vec![uneven_codes(), even_codes()],
            ..Self::sony_tile()
        }
    }

    /// The JPEG of one of Sony's tiles: 256 by 256 places of four components
    /// of 14 bits, told from the place to the left.
    pub fn sony_tile() -> Self {
        Self {
            marker: 0xC3,
            precision: 14,
            width: 256,
            height: 256,
            sampling: vec![0x11; 4],
            predictor: 1,
            point_transform: 0,
            restart_interval: None,
            codes: vec![uneven_codes()],
        }
    }

    /// The stream whose samples are `samples`: whole rows of units from the
    /// top, and the samples of each unit together, one component after the
    /// other, each in rows (T.81 A.2.3). Where every component has one sample a
    /// unit, a unit is a place.
    pub fn encode(&self, samples: &[u16]) -> Vec<u8> {
        let mut stream = self.headers();
        stream.extend(self.scan(samples));
        stream.extend([0xFF, 0xD9]);
        stream
    }

    /// What comes before the coded samples: the markers SOI, SOF, DHT, DRI
    /// if there is a restart interval, and SOS (T.81 B.2).
    pub fn headers(&self) -> Vec<u8> {
        let count = u8::try_from(self.sampling.len()).unwrap();
        let mut stream = vec![0xFF, 0xD8];
        let mut frame = vec![self.precision];
        frame.extend(self.height.to_be_bytes());
        frame.extend(self.width.to_be_bytes());
        frame.push(count);
        for (id, sampling) in (1..).zip(&self.sampling) {
            frame.extend([id, *sampling, 0]);
        }
        stream.extend(segment(self.marker, &frame));
        for (destination, codes) in (0..).zip(&self.codes) {
            stream.extend(segment(0xC4, &table(destination, codes)));
        }
        if let Some(interval) = self.restart_interval {
            stream.extend(segment(0xDD, &interval.to_be_bytes()));
        }
        let mut scan = vec![count];
        for component in 0..count {
            let table = u8::try_from(self.table_of(component.into())).unwrap();
            scan.extend([component + 1, table << 4]);
        }
        scan.extend([self.predictor, 0, self.point_transform]);
        stream.extend(segment(0xDA, &scan));
        stream
    }

    /// Which table the codes of a component are in.
    fn table_of(&self, component: usize) -> usize {
        component.min(self.codes.len() - 1)
    }

    /// How many samples each prefix of the coded samples holds whole: at
    /// `n`, those whose last bit is in the first `n` bytes of
    /// [`scan`](Self::scan), of which a last `FF` without its zero is none.
    pub fn samples_in(&self, samples: &[u16]) -> Vec<usize> {
        let mut bits = Vec::new();
        let mut ends = Vec::new();
        for at in 0..samples.len() {
            self.push_sample(&mut bits, samples, at);
            ends.push(bits.len());
        }
        let scan = self.scan(samples);
        (0..=scan.len())
            .map(|cut| {
                let (mut held, mut at) = (0, 0);
                while at < cut {
                    let stuffed = scan[at] == 0xFF;
                    at += if stuffed { 2 } else { 1 };
                    held += if at <= cut { 8 } else { 0 };
                }
                ends.iter().take_while(|&&end| end <= held).count()
            })
            .collect()
    }

    /// How many samples of each component a unit has, across and down.
    fn factors(&self) -> impl Iterator<Item = (usize, usize)> {
        let factors = |&sampling: &u8| (usize::from(sampling >> 4), usize::from(sampling & 0xF));
        self.sampling.iter().map(factors)
    }

    /// How many samples a unit has, and how many a row of units.
    fn unit_and_row(&self) -> (usize, usize) {
        let unit = self.factors().map(|(across, down)| across * down).sum();
        let across = self.factors().map(|(across, _)| across).max().unwrap();
        (unit, usize::from(self.width) / across * unit)
    }

    /// The component of the sample at `at` in a unit, its column and its row
    /// there, and how many columns the component has.
    fn in_unit(&self, mut at: usize) -> (usize, usize, usize, usize) {
        for (component, (across, down)) in self.factors().enumerate() {
            if at < across * down {
                return (component, at % across, at / across, across);
            }
            at -= across * down;
        }
        panic!("no component of the unit holds the sample");
    }

    /// The coded samples, with a zero byte after each `FF` (T.81 B.1.1.5).
    pub fn scan(&self, samples: &[u16]) -> Vec<u8> {
        let (_, row) = self.unit_and_row();
        assert_eq!(samples.len() % row, 0, "whole rows");
        let mut bits = Vec::new();
        for at in 0..samples.len() {
            self.push_sample(&mut bits, samples, at);
        }
        // The last byte is filled with ones.
        while bits.len() % 8 != 0 {
            bits.push(true);
        }
        let mut bytes = Vec::new();
        for byte in bits.chunks(8) {
            let byte = byte.iter().fold(0, |byte, &bit| byte << 1 | u8::from(bit));
            bytes.push(byte);
            if byte == 0xFF {
                bytes.push(0);
            }
        }
        bytes
    }

    /// Adds the difference between the sample at `at` and its prediction, which
    /// counts modulo 2^16, to `bits`: the code of its category, then as many
    /// bits as the category says (T.81 Table H.2).
    fn push_sample(&self, bits: &mut Vec<bool>, samples: &[u16], at: usize) {
        let (unit, row) = self.unit_and_row();
        let (component, column, line, across) = self.in_unit(at % unit);
        let (first_row, first_unit) = (at < row, at % row < unit);
        // T.81 H.1.2.1: half the range at the very first place, and the place to
        // the left elsewhere in a line. A line starts from the one above it
        // inside a unit, and from the first line of the unit above, where T.81
        // has the last one. Sony's files are so. The two are the same where a
        // unit has one line.
        let prediction = if first_unit && column == 0 {
            match line {
                0 if first_row => 1 << (self.precision - 1),
                0 => samples[at - row],
                _ => samples[at - across],
            }
        } else if self.predictor == 2 && !first_row {
            assert_eq!(unit, self.sampling.len(), "units of one place");
            samples[at - row]
        } else if column == 0 {
            // The last column of the unit to the left.
            samples[at - unit + across - 1]
        } else {
            samples[at - 1]
        };
        let difference = i32::from(samples[at].wrapping_sub(prediction).cast_signed());
        // -32768 and 32768 are the same, and have no bits after their code.
        let category = 32 - difference.unsigned_abs().leading_zeros();
        let table = self.table_of(component);
        let (length, code) = code(&self.codes[table], u8::try_from(category).unwrap());
        push(bits, code, length);
        if category == 16 {
            return;
        }
        // A negative one is written one lower, in as many bits.
        let rest = difference - i32::from(difference < 0);
        push(bits, rest.cast_unsigned(), category);
    }
}

/// The length and the bits of the code for `category` in `codes`: codes of one
/// length follow one another, and a longer one goes on from the number after
/// the last, with zeros after it (T.81 Figure C.2).
fn code(codes: &[(u8, u8)], category: u8) -> (u32, u32) {
    let (mut code, mut last) = (0, 0);
    for &(length, stands_for) in codes {
        code <<= length - last;
        last = length;
        if stands_for == category {
            return (u32::from(length), code);
        }
        code += 1;
    }
    panic!("no code for category {category}");
}

/// Codes for each of the 17 categories, from 2 bits to 16. No code starts with
/// 111.
pub fn uneven_codes() -> Vec<(u8, u8)> {
    let mut codes = vec![(2, 3), (2, 0), (3, 7), (3, 1)];
    codes.extend((4..).zip([2, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 16]));
    codes
}

/// Codes for each of the 17 categories, all of five bits.
pub fn even_codes() -> Vec<(u8, u8)> {
    (0..=16).map(|category| (5, category)).collect()
}

/// The segment of `marker` that holds `payload`, whose length counts itself.
pub fn segment(marker: u8, payload: &[u8]) -> Vec<u8> {
    let mut segment = vec![0xFF, marker];
    segment.extend(u16::try_from(payload.len() + 2).unwrap().to_be_bytes());
    segment.extend(payload);
    segment
}

/// What a DHT segment holds for the table `destination` of `codes`: how many
/// codes have each length from 1 to 16, then what each stands for.
pub fn table(destination: u8, codes: &[(u8, u8)]) -> Vec<u8> {
    let mut table = vec![destination];
    for length in 1..=16 {
        let count = codes.iter().filter(|code| code.0 == length).count();
        table.push(u8::try_from(count).unwrap());
    }
    table.extend(codes.iter().map(|code| code.1));
    table
}

/// Adds the lowest `count` bits of `value`, the highest of them first.
fn push(bits: &mut Vec<bool>, value: u32, count: u32) {
    bits.extend((0..count).rev().map(|at| value >> at & 1 == 1));
}

/// What `jpeg` codes for each of the tiles of the image `samples`, in rows of
/// `width`: the places of the tile in rows from the top, and the four samples
/// of each together. Past the image, `padding` gives the sample at a column and
/// a row. A tile has only the rows of places that the image reaches.
pub fn places_of_tiles(
    samples: &[u16],
    width: usize,
    padding: impl Fn(usize, usize) -> u16,
) -> Vec<Vec<u16>> {
    let height = samples.len() / width;
    let sample = |x: usize, y: usize| {
        if x < width && y < height {
            samples[y * width + x]
        } else {
            padding(x, y)
        }
    };
    let mut tiles = Vec::new();
    for top in (0..height).step_by(TILE) {
        for left in (0..width).step_by(TILE) {
            let rows = (height - top).min(TILE).div_ceil(2);
            let mut places = Vec::new();
            for place in 0..rows * TILE / 2 {
                let (x, y) = (place % (TILE / 2) * 2, place / (TILE / 2) * 2);
                for (right, down) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    places.push(sample(left + x + right, top + y + down));
                }
            }
            tiles.push(places);
        }
    }
    tiles
}

/// What `jpeg` codes for each of the tiles of the image of the planes `luma`,
/// in rows of `width`, and `chroma`, blue and red, of which each sample goes
/// with `sampling` places of the luma, across and down. As
/// [`places_of_tiles`], in units: the luma in rows, then the blue and the red
/// chroma. Past the image, `padding` gives the sample at a column and a row of
/// a plane. A tile has only the rows of units that the image reaches.
pub fn units_of_tiles(
    luma: &[u16],
    chroma: [&[u16]; 2],
    width: usize,
    sampling: (usize, usize),
    padding: impl Fn(usize, usize) -> u16,
) -> Vec<Vec<u16>> {
    let height = luma.len() / width;
    let (across, down) = sampling;
    let sample = |plane: &[u16], width: usize, x: usize, y: usize| {
        if x < width && y < plane.len() / width {
            plane[y * width + x]
        } else {
            padding(x, y)
        }
    };
    let mut tiles = Vec::new();
    for top in (0..height).step_by(TILE) {
        for left in (0..width).step_by(TILE) {
            let mut units = Vec::new();
            for y in (top..height.min(top + TILE)).step_by(down) {
                for x in (left..left + TILE).step_by(across) {
                    for at in 0..across * down {
                        units.push(sample(luma, width, x + at % across, y + at / across));
                    }
                    for plane in chroma {
                        units.push(sample(plane, width / across, x / across, y / down));
                    }
                }
            }
            tiles.push(units);
        }
    }
    tiles
}
