// SPDX-License-Identifier: GPL-3.0-or-later

//! Packs samples of 12 and 14 bits as the cameras do, for the tests of
//! packed raw data and for the seeds of its fuzz target.
//!
//! It is written from the notes (`docs/formats/nef/raw-data.md`,
//! "Uncompressed and packed layouts"), one bit at a time. The decoder works
//! on groups of whole bytes instead, so the two share no formula.

use super::built_raw::RawFile;
use super::tiff_builder::Order;

/// The file of a Coolpix E8400 with `samples` in rows of `width`: packed, the most
/// significant bit first, all the even rows and then all the odd ones, in strips
/// of `rows` rows each, the last one those that are left.
pub fn in_two_fields(samples: &[u16], width: usize, rows: usize) -> RawFile {
    let every_other = |from| samples.chunks(width).skip(from).step_by(2);
    let stored: Vec<u16> = every_other(0)
        .chain(every_other(1))
        .flatten()
        .copied()
        .collect();
    RawFile {
        order: Order::Little,
        model: "E8400",
        ..Packed::BigEndianDslr.file(&stored, width, rows)
    }
}

/// A layout of packed samples, by the first kind of file that has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Packed {
    /// 12 bits, the most significant bit first: big-endian DSLRs.
    BigEndianDslr,
    /// The same, with a zero byte after every ten samples: the D100.
    D100,
    /// 12 bits, the least significant bit first: later DSLRs and the Z 7.
    Uncompressed12,
    /// The same in rows padded to 16 bytes: the D6 and the Z 6.
    Uncompressed12Padded,
    /// 14 bits, the least significant bit first, in rows padded to 16 bytes.
    Uncompressed14,
    /// 12 bits, the least significant bit first: the DSLR-A900.
    Sony12,
    /// 12 bits, the most significant bit first, in a little-endian file: the
    /// Coolpix P340.
    P340,
    /// 12 bits in little-endian words of 32 bits, the most significant bit of
    /// each word first: the Coolpix B700.
    Words32,
}

impl Packed {
    pub const ALL: [Self; 8] = [
        Self::BigEndianDslr,
        Self::D100,
        Self::Uncompressed12,
        Self::Uncompressed12Padded,
        Self::Uncompressed14,
        Self::Sony12,
        Self::P340,
        Self::Words32,
    ];

    /// Whether a row of `width` samples ends where a group of them does, or the
    /// row is padded past the group.
    pub fn takes_a_row_of(self, width: usize) -> bool {
        match self {
            Self::BigEndianDslr | Self::Uncompressed12 | Self::Sony12 | Self::P340 => {
                width.is_multiple_of(2)
            }
            Self::Words32 => width.is_multiple_of(8),
            Self::D100 | Self::Uncompressed12Padded | Self::Uncompressed14 => true,
        }
    }

    /// How many bits a sample has.
    pub fn bits(self) -> u16 {
        match self {
            Self::Uncompressed14 => 14,
            _ => 12,
        }
    }

    /// The bytes of `samples`, in rows of `width`.
    pub fn pack(self, samples: &[u16], width: usize) -> Vec<u8> {
        samples
            .chunks(width)
            .flat_map(|row| self.pack_row(row))
            .collect()
    }

    /// The bytes of one row.
    fn pack_row(self, row: &[u16]) -> Vec<u8> {
        let most_significant_first = matches!(
            self,
            Self::BigEndianDslr | Self::D100 | Self::P340 | Self::Words32
        );
        let bits = row.iter().flat_map(|&sample| {
            let bits = self.bits();
            (0..bits).map(move |at| {
                let place = if most_significant_first {
                    bits - 1 - at
                } else {
                    at
                };
                sample >> place & 1 == 1
            })
        });
        let bits: Vec<bool> = bits.collect();
        let mut bytes: Vec<u8> = bits
            .chunks(8)
            .map(|byte| {
                byte.iter()
                    .enumerate()
                    .filter(|(_, set)| **set)
                    .map(|(at, _)| {
                        if most_significant_first {
                            0x80 >> at
                        } else {
                            1 << at
                        }
                    })
                    .sum()
            })
            .collect();
        match self {
            Self::BigEndianDslr | Self::Uncompressed12 | Self::Sony12 | Self::P340 => bytes,
            Self::Words32 => bytes
                .chunks(4)
                .flat_map(|word| word.iter().rev().copied())
                .collect(),
            Self::D100 => bytes
                .chunks(15)
                .flat_map(|group| {
                    let mut group = group.to_vec();
                    group.resize(16, 0);
                    group
                })
                .collect(),
            Self::Uncompressed12Padded | Self::Uncompressed14 => {
                bytes.resize(bytes.len().next_multiple_of(16), 0);
                bytes
            }
        }
    }

    /// The file of `samples`, in rows of `width`, whose strips hold `rows`
    /// rows each, the last one those that are left.
    pub fn file(self, samples: &[u16], width: usize, rows: usize) -> RawFile {
        let size = [width, samples.len() / width].map(|side| u32::try_from(side).unwrap());
        let strips = samples
            .chunks(width * rows)
            .map(|strip| self.pack(strip, width))
            .collect();
        let nikon = |order, model, compression| RawFile {
            model,
            bits: self.bits(),
            compression: Some(compression),
            ..RawFile::nikon(order, (size[0], size[1]), Vec::new())
        };
        let file = match self {
            Self::BigEndianDslr => nikon(Order::Big, "NIKON D700", 1),
            Self::D100 => nikon(Order::Big, "NIKON D100", 34713),
            Self::Uncompressed12 => nikon(Order::Little, "NIKON D850", 34713),
            Self::Uncompressed12Padded | Self::Uncompressed14 => {
                nikon(Order::Little, "NIKON Z 6", 34713)
            }
            Self::P340 => nikon(Order::Little, "COOLPIX P340", 34713),
            Self::Words32 => nikon(Order::Little, "COOLPIX B700", 1),
            Self::Sony12 => RawFile {
                model: "DSLR-A900",
                bits: 12,
                compression: Some(32767),
                ..RawFile::sony((size[0], size[1]), Vec::new())
            },
        };
        RawFile { strips, ..file }
    }
}
