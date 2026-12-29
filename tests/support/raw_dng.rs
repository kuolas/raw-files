// SPDX-License-Identifier: GPL-3.0-or-later

//! Tiny DNG files built in code, whose raw data is as small as a test needs and
//! whose every tag a test can change, for the tests of
//! [`CameraFile::read_raw_image`](raw_files::CameraFile::read_raw_image) and for
//! the seeds of its fuzz target.
//!
//! The raw data is a mosaic, as lossless JPEG or uncompressed.
//! [`RawDng::linear`] makes linear raw of it, and [`RawDng::stored_as`] stores it in
//! another order than rows. [`RawDng::big`] gives it the 64-bit form of TIFF.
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

/// How each piece codes its samples.
#[derive(Clone, Copy, Debug)]
pub enum Coder<'a> {
    /// As a stream of this one's width and components, whose height is what the
    /// samples take.
    Jpeg(&'a LosslessJpeg),
    /// Uncompressed, each sample in so many bits.
    Packed(u16),
}

/// The order in which a file stores the samples of its image, by the tags that say
/// so. The default is that of every file measured, and writes no tag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stored {
    /// RowInterleaveFactor and ColumnInterleaveFactor.
    pub row_fields: u32,
    pub column_fields: u32,
    /// SubTileBlockSize: rows, then columns.
    pub block: (u32, u32),
    /// PlanarConfiguration 2.
    pub in_planes: bool,
}

impl Default for Stored {
    fn default() -> Self {
        Self {
            row_fields: 1,
            column_fields: 1,
            block: (1, 1),
            in_planes: false,
        }
    }
}

/// A DNG to build: a mosaic, or linear raw.
#[derive(Clone)]
pub struct RawDng {
    pub order: Order,
    /// `None` for the 32-bit form of TIFF. For the 64-bit form, how many bytes lie
    /// after the header, which [`build`](Self::build) leaves out
    /// ([`TiffBuilder::hole`]).
    pub big: Option<u64>,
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
    pub stored: Stored,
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
        let pieces = samples_of_pieces(samples, width, cut, padding);
        let height = u32::try_from(samples.len()).unwrap() / width;
        Self::of_pieces(order, (width, height), cut, &pieces, Coder::Jpeg(jpeg))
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
        let pieces = samples_of_pieces(samples, width, cut, padding);
        let height = u32::try_from(samples.len()).unwrap() / width;
        Self::of_pieces(order, (width, height), cut, &pieces, Coder::Packed(bits))
    }

    /// The DNG of an image of `size` pixels, a mosaic, whose pieces hold the samples
    /// `pieces`, in the order in which the file stores them.
    pub fn of_pieces(
        order: Order,
        size: (u32, u32),
        cut: Cut,
        pieces: &[Vec<u16>],
        coder: Coder<'_>,
    ) -> Self {
        let columns = match cut {
            Cut::Strips(_) => size.0,
            Cut::Tiles(columns, _) => columns,
        };
        let coded = |piece: &Vec<u16>| match coder {
            Coder::Jpeg(jpeg) => stream_of(jpeg, piece).encode(piece),
            Coder::Packed(bits) => {
                let rows = piece.chunks(columns.try_into().unwrap());
                rows.flat_map(|row| stored_row(row, bits, order)).collect()
            }
        };
        let (compression, bits) = match coder {
            Coder::Jpeg(jpeg) => (7, jpeg.precision.into()),
            Coder::Packed(bits) => (1, bits),
        };
        Self {
            order,
            big: None,
            version: [1, 4, 0, 0],
            compression,
            size,
            cut,
            pieces: pieces.iter().map(coded).collect(),
            bits,
            per_pixel: None,
            pattern: ([2, 2], vec![0, 1, 1, 2]),
            active_area: None,
            table: None,
            stored: Stored::default(),
        }
    }

    /// The DNG of the image `samples`, in rows of `columns` pixels, which the file
    /// stores as `stored` says. It is linear raw of `per_pixel` samples a pixel, or a
    /// mosaic for `None`. `cut` counts pixels too, and what a tile holds past the
    /// image is zero.
    pub fn stored_as(
        order: Order,
        samples: &[u16],
        columns: u32,
        per_pixel: Option<u16>,
        cut: Cut,
        stored: Stored,
        coder: Coder<'_>,
    ) -> Self {
        let each = per_pixel.unwrap_or(1).into();
        let rows = u32::try_from(samples.len()).unwrap() / (columns * each);
        let pieces = pieces_in_order(samples, columns, each, cut, stored);
        // A row of whole pixels takes as many samples as its piece stores.
        let together = if stored.in_planes { 1 } else { each };
        let mut dng = Self::of_pieces(
            order,
            (columns * together, rows),
            in_samples(cut, together),
            &pieces,
            coder,
        );
        dng.size = (columns, rows);
        dng.cut = cut;
        Self {
            per_pixel,
            stored,
            ..dng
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

    /// Where the piece at `at` is in the file, without the hole of
    /// [`big`](Self::big).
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
        let mut builder = match self.big {
            None => TiffBuilder::new(self.order),
            Some(hole) => {
                let mut builder = TiffBuilder::big(self.order);
                builder.hole(hole);
                builder
            }
        };
        let ifd = builder.ifd();
        let mut offsets = vec![0; self.pieces.len()];
        for (at, (offset, piece)) in offsets.iter_mut().zip(&self.pieces).enumerate() {
            builder.blob_at(self.offset_of(at), piece);
            *offset = self.offset_of(at) + self.big.unwrap_or(0);
        }
        let lengths: Vec<u64> = self.pieces.iter().map(|piece| piece.len() as u64).collect();
        let list = |builder: &mut TiffBuilder, tag, numbers: &[u64]| {
            if self.big.is_some() {
                builder.long8(ifd, tag, numbers);
            } else {
                let longs = numbers.iter().map(|&n| u32::try_from(n).unwrap());
                builder.long(ifd, tag, &longs.collect::<Vec<_>>());
            }
        };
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
            Cut::Strips(rows) => {
                builder.long(ifd, 0x0116, &[rows]);
                list(&mut builder, 0x0111, &offsets);
                list(&mut builder, 0x0117, &lengths);
            }
            Cut::Tiles(width, height) => {
                builder
                    .long(ifd, 0x0142, &[width])
                    .long(ifd, 0x0143, &[height]);
                list(&mut builder, 0x0144, &offsets);
                list(&mut builder, 0x0145, &lengths);
            }
        }
        if let Some(area) = &self.active_area {
            builder.long(ifd, 0xC68D, area);
        }
        if let Some(table) = &self.table {
            builder.short(ifd, 0xC618, table);
        }
        let plain = Stored::default();
        let Stored {
            row_fields,
            column_fields,
            block,
            in_planes,
        } = self.stored;
        if row_fields != plain.row_fields {
            builder.long(ifd, 0xC71F, &[row_fields]);
        }
        if column_fields != plain.column_fields {
            builder.long(ifd, 0xCD43, &[column_fields]);
        }
        if block != plain.block {
            builder.long(ifd, 0xC71E, &[block.0, block.1]);
        }
        if in_planes {
            builder.short(ifd, 0x011C, &[2]);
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

/// `cut`, which counts pixels, in samples, of which a pixel has `each`.
fn in_samples(cut: Cut, each: u32) -> Cut {
    match cut {
        Cut::Strips(rows) => Cut::Strips(rows),
        Cut::Tiles(columns, rows) => Cut::Tiles(columns * each, rows),
    }
}

/// The samples of each piece of the image `samples`, in rows of `columns` pixels of
/// `each` samples, in the order in which a file stores them that has the tags of
/// `stored`. `cut` counts pixels. What a tile holds past the image is zero.
///
/// It is written from the specification (DNG 1.7.1.0, pp. 56 and 97, and TIFF 6.0,
/// pp. 38 and 68), and lists what comes next in the file. The decoder asks where in
/// the image a stored sample goes, so the two share no formula.
pub fn pieces_in_order(
    samples: &[u16],
    columns: u32,
    each: u32,
    cut: Cut,
    stored: Stored,
) -> Vec<Vec<u16>> {
    let whole = |number: u32| usize::try_from(number).unwrap();
    // The rows, or the columns, of the first field, then those of the second.
    let in_fields = |side: usize, fields: u32| -> Vec<usize> {
        (0..whole(fields))
            .flat_map(|first| (first..side).step_by(whole(fields)))
            .collect()
    };
    let pixels: Vec<&[u16]> = samples.chunks(whole(each)).collect();
    let rows: Vec<&[&[u16]]> = pixels.chunks(whole(columns)).collect();
    let across = in_fields(whole(columns), stored.column_fields);
    let pixels: Vec<&[u16]> = in_fields(rows.len(), stored.row_fields)
        .into_iter()
        .flat_map(|row| across.iter().map(move |&column| (row, column)))
        .map(|(row, column)| rows[row][column])
        .collect();
    let (planes, together): (Vec<Vec<u16>>, u32) = if stored.in_planes {
        let plane = |at: usize| pixels.iter().map(|pixel| pixel[at]).collect();
        ((0..whole(each)).map(plane).collect(), 1)
    } else {
        (vec![pixels.concat()], each)
    };
    let cut = in_samples(cut, together);
    let pieces = planes
        .iter()
        .flat_map(|plane| samples_of_pieces(plane, columns * together, cut, 0));
    let Cut::Tiles(width, _) = cut else {
        assert_eq!(stored.block, (1, 1), "blocks are of tiles alone");
        return pieces.collect();
    };
    let block = (whole(stored.block.0), whole(stored.block.1 * together));
    pieces
        .map(|piece| {
            let rows: Vec<&[u16]> = piece.chunks(whole(width)).collect();
            let mut in_blocks = Vec::new();
            for rows in rows.chunks(block.0) {
                for left in (0..whole(width)).step_by(block.1) {
                    for row in rows {
                        in_blocks.extend(&row[left..left + block.1]);
                    }
                }
            }
            in_blocks
        })
        .collect()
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
