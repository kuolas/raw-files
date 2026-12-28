// SPDX-License-Identifier: GPL-3.0-or-later

//! Tiny DNG files built in code, whose raw data is as small as a test needs and
//! whose every tag a test can change, for the tests of
//! [`CameraFile::read_raw_image`](raw_files::CameraFile::read_raw_image) and for
//! the seeds of its fuzz target.
//!
//! The raw data is a mosaic, as lossless JPEG or uncompressed.
//! [`RawDng::linear`] makes linear raw of it.
//!
//! IFD0 describes the raw data itself, as in the files of many cameras. Its
//! strips or tiles lie in the file last one first, with a gap between them, so
//! that a reader that ignores a piece's own offset gives wrong samples.

use raw_files::Opcode;

use super::lossless_jpeg::LosslessJpeg;
use super::tiff_builder::{IfdId, Order, TiffBuilder};

/// Where the first of the pieces in the file is, past the IFD and its values.
pub const PIECES_AT: u64 = 1024;

/// The bytes between two pieces.
const GAP: u64 = 6;

/// How the image is cut into pieces.
#[derive(Clone, Copy, Debug)]
pub enum Cut {
    /// Strips of so many rows, the last of which holds what is left.
    Strips(u32),
    /// Tiles of so many columns and rows, all whole.
    Tiles(u32, u32),
}

/// A DNG to build: a mosaic, or linear raw.
#[derive(Clone)]
pub struct RawDng {
    pub order: Order,
    /// DNGVersion.
    pub version: [u8; 4],
    /// Compression: 1 is uncompressed, and 7 is JPEG.
    pub compression: u16,
    /// The columns and rows of pixels, and how they are cut.
    pub size: (u32, u32),
    pub cut: Cut,
    /// The bytes of each piece, in rows from the top.
    pub pieces: Vec<Vec<u8>>,
    /// BitsPerSample.
    pub bits: u16,
    /// How many samples a pixel of linear raw has. `None` for a mosaic.
    pub per_pixel: Option<u16>,
    /// The rows and columns of the pattern's tile, and its colors. Only a mosaic
    /// has them.
    pub pattern: ([u16; 2], Vec<u8>),
    /// The top, left, bottom and right of ActiveArea.
    pub active_area: Option<[u32; 4]>,
    /// LinearizationTable.
    pub table: Option<Vec<u16>>,
}

impl RawDng {
    /// The DNG of the image `samples`, in rows of `width`, whose pieces `jpeg`
    /// codes. The width and the components of `jpeg` are those of each stream.
    /// Its height is what the piece's samples take. What a tile holds past the
    /// image is `padding`.
    pub fn new(
        order: Order,
        samples: &[u16],
        width: u32,
        cut: Cut,
        jpeg: &LosslessJpeg,
        padding: u16,
    ) -> Self {
        let height = u32::try_from(samples.len()).unwrap() / width;
        let pieces = samples_of_pieces(samples, width, cut, padding)
            .iter()
            .map(|piece| stream_of(jpeg, piece).encode(piece))
            .collect();
        Self {
            order,
            version: [1, 4, 0, 0],
            compression: 7,
            size: (width, height),
            cut,
            pieces,
            bits: jpeg.precision.into(),
            per_pixel: None,
            pattern: ([2, 2], vec![0, 1, 1, 2]),
            active_area: None,
            table: None,
        }
    }

    /// The DNG of the image `samples`, in rows of `width`, uncompressed, each
    /// sample in `bits` bits. What a tile holds past the image is `padding`.
    pub fn uncompressed(
        order: Order,
        samples: &[u16],
        width: u32,
        cut: Cut,
        bits: u16,
        padding: u16,
    ) -> Self {
        let columns = match cut {
            Cut::Strips(_) => width,
            Cut::Tiles(columns, _) => columns,
        };
        let pieces = samples_of_pieces(samples, width, cut, padding)
            .iter()
            .map(|piece| {
                let rows = piece.chunks(columns.try_into().unwrap());
                rows.flat_map(|row| stored_row(row, bits, order)).collect()
            })
            .collect();
        Self {
            order,
            version: [1, 4, 0, 0],
            compression: 1,
            size: (width, u32::try_from(samples.len()).unwrap() / width),
            cut,
            pieces,
            bits,
            per_pixel: None,
            pattern: ([2, 2], vec![0, 1, 1, 2]),
            active_area: None,
            table: None,
        }
    }

    /// The same samples as linear raw of `per_pixel` samples a pixel. The rows of
    /// the image and of its tiles are then of so many times fewer pixels.
    pub fn linear(mut self, per_pixel: u16) -> Self {
        let pixels = |samples: u32| {
            assert_eq!(samples % u32::from(per_pixel), 0, "rows of whole pixels");
            samples / u32::from(per_pixel)
        };
        self.size.0 = pixels(self.size.0);
        if let Cut::Tiles(columns, _) = &mut self.cut {
            *columns = pixels(*columns);
        }
        self.per_pixel = Some(per_pixel);
        self
    }

    /// Where the piece at `at` is in the file.
    pub fn offset_of(&self, at: usize) -> u64 {
        let after = self.pieces[at + 1..].iter();
        PIECES_AT + after.map(|piece| piece.len() as u64 + GAP).sum::<u64>()
    }

    /// The bytes of the file.
    pub fn build(&self) -> Vec<u8> {
        self.build_with(|_, _| {})
    }

    /// The bytes of the file, once `change` has changed the tags of its IFD.
    pub fn build_with(&self, change: impl FnOnce(&mut TiffBuilder, IfdId)) -> Vec<u8> {
        let mut builder = TiffBuilder::new(self.order);
        let ifd = builder.ifd();
        let mut offsets = vec![0; self.pieces.len()];
        for (at, (offset, piece)) in offsets.iter_mut().zip(&self.pieces).enumerate() {
            builder.blob_at(self.offset_of(at), piece);
            *offset = u32::try_from(self.offset_of(at)).unwrap();
        }
        let lengths: Vec<u32> = self
            .pieces
            .iter()
            .map(|piece| u32::try_from(piece.len()).unwrap())
            .collect();
        builder
            .long(ifd, 0x00FE, &[0])
            .long(ifd, 0x0100, &[self.size.0])
            .long(ifd, 0x0101, &[self.size.1])
            .short(ifd, 0x0103, &[self.compression])
            .byte(ifd, 0xC612, &self.version);
        match self.per_pixel {
            None => builder
                .short(ifd, 0x0102, &[self.bits])
                .short(ifd, 0x0106, &[32803])
                .short(ifd, 0x0115, &[1])
                .short(ifd, 0x828D, &self.pattern.0)
                .byte(ifd, 0x828E, &self.pattern.1),
            Some(count) => builder
                .short(ifd, 0x0102, &vec![self.bits; count.into()])
                .short(ifd, 0x0106, &[34892])
                .short(ifd, 0x0115, &[count]),
        };
        match self.cut {
            Cut::Strips(rows) => builder
                .long(ifd, 0x0116, &[rows])
                .long(ifd, 0x0111, &offsets)
                .long(ifd, 0x0117, &lengths),
            Cut::Tiles(width, height) => builder
                .long(ifd, 0x0142, &[width])
                .long(ifd, 0x0143, &[height])
                .long(ifd, 0x0144, &offsets)
                .long(ifd, 0x0145, &lengths),
        };
        if let Some(area) = &self.active_area {
            builder.long(ifd, 0xC68D, area);
        }
        if let Some(table) = &self.table {
            builder.short(ifd, 0xC618, table);
        }
        change(&mut builder, ifd);
        builder.build().bytes
    }
}

/// The bytes of `row`, samples of `bits` bits: words in byte order `order` when
/// they are 16. Else the bits one after the other, from the highest of each
/// sample and of each byte down, with ones in the bits of the last byte that no
/// sample takes.
///
/// It is written from the specification (DNG 1.7.1.0, p. 20), a bit at a time. The
/// decoder works on whole groups of bytes, so the two share no formula.
fn stored_row(row: &[u16], bits: u16, order: Order) -> Vec<u8> {
    if bits == 16 {
        let words = row.iter().map(|&sample| match order {
            Order::Little => sample.to_le_bytes(),
            Order::Big => sample.to_be_bytes(),
        });
        return words.flatten().collect();
    }
    let stored: Vec<bool> = row
        .iter()
        .flat_map(|sample| (0..bits).rev().map(move |bit| sample >> bit & 1 == 1))
        .collect();
    let byte = |bits: &[bool]| {
        (0..8).fold(0, |byte, at| {
            byte << 1 | u8::from(bits.get(at).copied().unwrap_or(true))
        })
    };
    stored.chunks(8).map(byte).collect()
}

/// `jpeg` with the height that the samples of `piece` take in it.
pub fn stream_of(jpeg: &LosslessJpeg, piece: &[u16]) -> LosslessJpeg {
    let row = usize::from(jpeg.width) * jpeg.sampling.len();
    assert_eq!(piece.len() % row, 0, "a stream of whole rows");
    LosslessJpeg {
        height: u16::try_from(piece.len() / row).unwrap(),
        ..jpeg.clone()
    }
}

/// The samples of each piece of the image `samples`, in rows of `width`: the
/// piece's own rows, one after the other, with `padding` past the image.
pub fn samples_of_pieces(samples: &[u16], width: u32, cut: Cut, padding: u16) -> Vec<Vec<u16>> {
    let height = u32::try_from(samples.len()).unwrap() / width;
    let (columns, rows) = match cut {
        Cut::Strips(rows) => (width, rows),
        Cut::Tiles(columns, rows) => (columns, rows),
    };
    let mut pieces = Vec::new();
    for top in (0..height).step_by(rows.try_into().unwrap()) {
        let bottom = match cut {
            Cut::Strips(_) => height.min(top + rows),
            Cut::Tiles(..) => top + rows,
        };
        for left in (0..width).step_by(columns.try_into().unwrap()) {
            let places = (top..bottom).flat_map(|y| (left..left + columns).map(move |x| (x, y)));
            let sample = |(x, y)| {
                if x < width && y < height {
                    samples[usize::try_from(y * width + x).unwrap()]
                } else {
                    padding
                }
            };
            pieces.push(places.map(sample).collect());
        }
    }
    pieces
}

/// The bytes of an opcode list that holds `opcodes`, big-endian in a file of
/// either byte order (DNG 1.7.1.0, p. 105).
pub fn opcode_list(opcodes: &[Opcode]) -> Vec<u8> {
    let number = |number: usize| u32::try_from(number).unwrap().to_be_bytes();
    let mut bytes = number(opcodes.len()).to_vec();
    for opcode in opcodes {
        bytes.extend(opcode.id().to_be_bytes());
        bytes.extend(opcode.version());
        bytes.extend(opcode.flags().to_be_bytes());
        bytes.extend(number(opcode.parameter_bytes().len()));
        bytes.extend(opcode.parameter_bytes());
    }
    bytes
}
