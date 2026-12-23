// SPDX-License-Identifier: GPL-3.0-or-later

//! An encoder of the raw data of the first ARW files, for tiny strips whose
//! every sample a test knows, and the block in Minolta's form that says how
//! large the data is.
//!
//! It is written from the ARW notes (`docs/formats/arw/raw-data.md`, "ARW1"),
//! as the decoder is, and shares nothing with it. It writes each code out of a
//! list, a bit at a time, where the decoder works the code out from the zeros
//! it starts with.

use super::built_raw::{IMAGE_LENGTH, IMAGE_WIDTH};
use super::sony_private::point_at;
use super::tiff_builder::{IfdId, Order, TiffBuilder};

/// Where the raw data of [`a100_raw_file`] starts.
pub const A100_DATA_AT: u64 = 4096;

/// The code of each category, from 0 on. The files use the first 13. A
/// difference between two samples of 12 bits needs no other.
pub const CODES: [&str; 18] = [
    "011",
    "11",
    "10",
    "010",
    "001",
    "0001",
    "00001",
    "000001",
    "0000001",
    "00000001",
    "000000001",
    "0000000001",
    "00000000001",
    "000000000001",
    "0000000000001",
    "00000000000001",
    "000000000000001",
    "000000000000000",
];

/// A strip as it is written: its bits, the first the most significant one of
/// its byte.
#[derive(Clone, Default)]
pub struct Bits(Vec<bool>);

impl Bits {
    /// The strip that holds `samples`, rows of `width`, in the order of the
    /// format: columns from the right, and in each the even rows first.
    pub fn of(samples: &[u16], width: usize) -> Self {
        let mut bits = Self::default();
        let mut last = 0;
        for at in order(width, samples.len() / width) {
            let sample = i32::from(samples[at]);
            bits.difference(sample - last);
            last = sample;
        }
        bits
    }

    /// Writes one `difference`: its category's code, and then as many bits.
    /// One below zero is written as that much less than the largest number of
    /// so many bits.
    pub fn difference(&mut self, difference: i32) {
        let category = (u32::BITS - difference.unsigned_abs().leading_zeros()) as usize;
        self.code(category);
        let largest = (1 << category) - 1;
        let rest = if difference < 0 {
            largest + difference
        } else {
            difference
        };
        for bit in (0..category).rev() {
            self.0.push(rest >> bit & 1 == 1);
        }
    }

    /// Writes the code of `category` alone.
    pub fn code(&mut self, category: usize) {
        self.0
            .extend(CODES[category].bytes().map(|bit| bit == b'1'));
    }

    /// How many bits there are.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// The bytes, with zeros after the last bit.
    pub fn bytes(&self) -> Vec<u8> {
        self.0
            .chunks(8)
            .map(|byte| {
                (0..8).fold(0, |sum, at| {
                    sum << 1 | u8::from(byte.get(at) == Some(&true))
                })
            })
            .collect()
    }

    /// The bytes as the cameras end them: 23 zeros after the last sample, a
    /// one, and zeros up to a whole number of 4 bytes.
    pub fn bytes_with_end(&self) -> Vec<u8> {
        let mut bits = self.clone();
        bits.0.extend([false; 23]);
        bits.0.push(true);
        bits.0.resize(bits.len().next_multiple_of(32), false);
        bits.bytes()
    }
}

/// A block in Minolta's form, as Sony's first bodies write it.
#[derive(Clone, Copy)]
pub struct MinoltaBlock {
    /// The size of the sensor's grid.
    pub sensor: (u16, u16),
    pub bit_depth: u8,
    pub pattern: u8,
    /// Red, two greens and blue.
    pub white_balance: [u16; 4],
    /// The length of the raw data, which only the DSLR-A100 writes.
    pub data_len: Option<u32>,
}

impl MinoltaBlock {
    /// That of a file with a raw directory, whose data is of `size`.
    pub fn of_directory(size: (u32, u32)) -> Self {
        // A side no block can hold is one the test wants refused.
        let side = |side| u16::try_from(side).unwrap_or(0);
        Self {
            sensor: (side(size.0), side(size.1)),
            bit_depth: 12,
            pattern: 0,
            white_balance: [345, 256, 256, 800],
            data_len: None,
        }
    }

    /// That of a DSLR-A100's file with raw data of `data_len` bytes.
    pub fn a100(data_len: usize) -> Self {
        Self {
            white_balance: [401, 256, 256, 574],
            data_len: Some(u32::try_from(data_len).unwrap()),
            ..Self::of_directory((3880, 2608))
        }
    }

    /// The bytes of the block.
    pub fn bytes(&self) -> Vec<u8> {
        let (width, height) = self.sensor;
        let sides = [
            height,
            width,
            height.saturating_sub(16),
            width.saturating_sub(8),
        ];
        let mut size = b"21870002".to_vec();
        size.extend(sides.iter().flat_map(|side| side.to_le_bytes()));
        size.extend([16, self.bit_depth, 82, 1, 1, 0, 0, self.pattern]);
        let mut gains = vec![2; 4];
        gains.extend(
            self.white_balance
                .iter()
                .flat_map(|gain| gain.to_le_bytes()),
        );
        let mut settings = vec![1; if self.data_len.is_some() { 80 } else { 116 }];
        settings.extend(self.data_len.iter().flat_map(|len| len.to_le_bytes()));
        let mut records = Vec::new();
        for (name, record) in [(b"PRD", size), (b"WBG", gains), (b"RIF", settings)] {
            records.push(0);
            records.extend(name);
            records.extend(u32::try_from(record.len()).unwrap().to_le_bytes());
            records.extend(record);
        }
        let mut block = b"\0MRI".to_vec();
        block.extend(u32::try_from(records.len()).unwrap().to_le_bytes());
        block.extend(records);
        block
    }
}

/// A DSLR-A100's file, with nothing but what leads to its raw data: `data`, and
/// `block`. `change` changes the tags of IFD0, before its pointer to the block.
pub fn a100_raw_file(
    data: &[u8],
    block: &[u8],
    change: impl FnOnce(&mut TiffBuilder, IfdId),
) -> Vec<u8> {
    let mut builder = TiffBuilder::new(Order::Little);
    let ifd0 = builder.ifd();
    builder
        .long(ifd0, 0x00FE, &[1])
        .long(ifd0, IMAGE_WIDTH, &[3872])
        .long(ifd0, IMAGE_LENGTH, &[2592])
        .ascii(ifd0, 0x010F, "SONY           ")
        .ascii(ifd0, 0x0110, "DSLR-A100")
        .subifds_raw(ifd0, &[u32::try_from(A100_DATA_AT).unwrap()]);
    let block = builder.blob(block);
    builder.blob_at(A100_DATA_AT, data);
    change(&mut builder, ifd0);
    point_at(&mut builder, ifd0, |built| built.blob_offset(block));
    builder.build().bytes
}

/// The places of the samples in rows of `width`, in the order the format
/// stores them.
pub fn order(width: usize, height: usize) -> impl Iterator<Item = usize> {
    (0..width).rev().flat_map(move |column| {
        let even = (0..height).step_by(2);
        even.chain((1..height).step_by(2))
            .map(move |row| row * width + column)
    })
}
