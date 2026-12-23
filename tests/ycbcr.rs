// SPDX-License-Identifier: GPL-3.0-or-later

//! Raw data that the camera already demosaiced, read by
//! `CameraFile::read_raw_image` as three planes, from tiny files built in code
//! ([`support::built_raw`]): Sony's medium and small raws, whose tiles the
//! tests' own writer of lossless JPEG makes ([`support::lossless_jpeg`]), and
//! Nikon's small raw, which is packed here a bit at a time.
//!
//! Every form gives back the planes that went in, and nothing of what Sony's
//! tiles hold past them. Damage costs only the samples it touches, at every
//! place a tile can end. A form that no measured file shows is refused.

mod support;

use raw_files::{
    CameraFile, ChromaSubsampling, ErrorKind, Limits, Options, RawDamage, RawImage, YCbCr,
};
use support::built_raw::{
    REFERENCE_BLACK_WHITE, RawFile, STRIPS_AT, TILE_BYTE_COUNTS, TILE_OFFSETS, Y_CB_CR_SUB_SAMPLING,
};
use support::lossless_jpeg::{LosslessJpeg, TILE, units_of_tiles};
use support::tiff_builder::{IfdId, Order, TiffBuilder};

/// Where the picture lies in the raw data, as the DNG standard records it.
const DEFAULT_CROP_ORIGIN: u16 = 0xC61F;
const DEFAULT_CROP_SIZE: u16 = 0xC620;

/// Both subsamplings, as the places of luma that go with one sample of chroma,
/// across and down.
const SUBSAMPLINGS: [(usize, usize); 2] = [(2, 1), (2, 2)];

/// An image to store: its luma, in rows of `width`, and its two chromas.
#[derive(Clone)]
struct Planes {
    width: usize,
    sampling: (usize, usize),
    luma: Vec<u16>,
    chroma: [Vec<u16>; 2],
}

impl Planes {
    /// An image of `width` by `height` whose samples of `bits` bits look like
    /// noise, none of them zero, so that one that was not decoded shows.
    fn noise((width, height): (usize, usize), sampling: (usize, usize), bits: u16) -> Self {
        let mut state = 0x2545_F491_u32;
        let mut plane = |count: usize| -> Vec<u16> {
            (0..count)
                .map(|_| {
                    // Marsaglia's xorshift.
                    state ^= state << 13;
                    state ^= state >> 17;
                    state ^= state << 5;
                    ((state >> 16) as u16 >> (16 - bits)).max(1)
                })
                .collect()
        };
        let luma = plane(width * height);
        let reduced = width * height / sampling.0 / sampling.1;
        Self {
            width,
            sampling,
            luma,
            chroma: [plane(reduced), plane(reduced)],
        }
    }

    fn size(&self) -> (u32, u32) {
        let sides = [self.width, self.luma.len() / self.width];
        let [width, height] = sides.map(|side| u32::try_from(side).unwrap());
        (width, height)
    }

    /// The three planes, the luma first.
    fn each_mut(&mut self) -> [&mut Vec<u16>; 3] {
        let [blue, red] = &mut self.chroma;
        [&mut self.luma, blue, red]
    }

    /// What the tiles of these planes code, with zeros past the image, as
    /// Sony's have.
    fn units(&self) -> Vec<Vec<u16>> {
        self.units_with(|_, _| 0)
    }

    fn units_with(&self, padding: impl Fn(usize, usize) -> u16) -> Vec<Vec<u16>> {
        let [blue, red] = &self.chroma;
        units_of_tiles(&self.luma, [blue, red], self.width, self.sampling, padding)
    }

    /// The JPEG of a tile of these planes.
    fn jpeg(&self) -> LosslessJpeg {
        let (across, down) = self.sampling;
        LosslessJpeg::sony_ycbcr_tile((across as u8, down as u8))
    }

    /// Sony's file of these planes, whose tiles hold `units`.
    fn sony_with(&self, jpeg: &LosslessJpeg, units: &[Vec<u16>]) -> RawFile {
        let tiles = units.iter().map(|units| jpeg.encode(units)).collect();
        let (across, down) = self.sampling;
        RawFile::sony_ycbcr(self.size(), [across as u16, down as u16], tiles)
    }

    fn sony(&self) -> RawFile {
        self.sony_with(&self.jpeg(), &self.units())
    }

    /// Nikon's file of these planes, in strips of `rows` rows: every two places
    /// of luma, then their blue and red chroma, as 12 bits each of a 48-bit
    /// little-endian number.
    fn nikon(&self, rows: usize) -> RawFile {
        let [blue, red] = &self.chroma;
        let groups = self.luma.chunks(2).zip(blue.iter().zip(red));
        let bytes: Vec<u8> = groups
            .flat_map(|(luma, (&blue, &red))| {
                let samples = [luma[0], luma[1], blue, red];
                let number = (0..).zip(samples).fold(0, |number, (at, sample)| {
                    number | u64::from(sample) << (12 * at)
                });
                number.to_le_bytes().into_iter().take(6)
            })
            .collect();
        let strips = bytes
            .chunks(self.width * 3 * rows)
            .map(<[u8]>::to_vec)
            .collect();
        RawFile {
            bits: 12,
            compression: Some(34713),
            ..RawFile::nikon(Order::Little, self.size(), strips)
        }
    }

    /// Checks that `image` holds these planes, without printing them all.
    fn assert_in(&self, image: &YCbCr, what: &str) {
        let subsampling = match self.sampling {
            (2, 1) => ChromaSubsampling::HalfWidth,
            _ => ChromaSubsampling::HalfWidthAndHeight,
        };
        assert_eq!(image.subsampling(), subsampling, "{what}");
        let given = [image.luma(), image.chroma_blue(), image.chroma_red()];
        let expected = [&self.luma, &self.chroma[0], &self.chroma[1]];
        for (plane, (given, expected)) in ["luma", "blue", "red"]
            .iter()
            .zip(given.iter().zip(expected))
        {
            let given = given.samples().as_u16().unwrap();
            assert_eq!(given.len(), expected.len(), "{what}: the {plane}");
            let differ = given.iter().zip(expected).position(|(a, b)| a != b);
            assert_eq!(
                differ, None,
                "{what}: the first of the {plane} that differs"
            );
        }
    }
}

/// The YCbCr image of the file `bytes`.
fn ycbcr(bytes: &[u8]) -> YCbCr {
    let image = CameraFile::from_bytes(bytes).unwrap().read_raw_image();
    match image {
        Ok(Some(RawImage::YCbCr(image))) => image,
        other => panic!("no YCbCr image: {other:?}"),
    }
}

/// The kind, the text and the offset of the error of reading `bytes`.
fn refused(bytes: &[u8]) -> (ErrorKind, String, Option<u64>) {
    let file = CameraFile::from_bytes(bytes).unwrap();
    let error = file.read_raw_image().expect_err("no image");
    (error.kind(), error.to_string(), error.offset())
}

/// Checks that the raw data of `bytes` is refused as `name`.
fn assert_unsupported(bytes: &[u8], name: &str) {
    let (kind, text, _) = refused(bytes);
    assert_eq!(kind, ErrorKind::Unsupported, "{text}");
    assert_eq!(
        text,
        format!("the raw data is {name}, which this version does not decode")
    );
}

/// Where the tile at `at` of `file` is: the last is the first in the file, and
/// six bytes are between two.
fn offset_of(file: &RawFile, at: usize) -> u64 {
    let after: usize = file.strips[at + 1..]
        .iter()
        .map(|tile| tile.len() + 6)
        .sum();
    STRIPS_AT + after as u64
}

/// Damage to samples out of range and to missing ones, first at `offset`.
fn damage(out_of_range: u64, missing: u64, offset: u64) -> Option<RawDamage> {
    let damage = RawDamage::new(out_of_range, missing).unwrap();
    Some(damage.with_offset(offset))
}

/// Checks that an image of `bytes` samples takes a cap of so many bytes, and
/// none lower.
fn assert_capped_at(cap: u64, bytes: &[u8]) {
    for (cap, reads) in [(cap, true), (cap - 1, false)] {
        let limits = Limits::default().with_max_raw_image_bytes(cap);
        let file = Options::new().with_limits(limits).from_bytes(bytes);
        match file.unwrap().read_raw_image() {
            Ok(image) => assert!(reads && image.is_some(), "{cap}"),
            Err(error) => {
                assert!(!reads, "{cap}: {error}");
                assert_eq!(error.kind(), ErrorKind::LimitExceeded);
            }
        }
    }
}

#[test]
fn sonys_images_of_one_tile_and_of_several_give_back_their_planes() {
    for sampling in SUBSAMPLINGS {
        // One unit, sides of one tile and of more, and a last tile of one unit.
        for size in [(2, 2), (8, 6), (512, 4), (514, 6), (1030, 2), (6, 516)] {
            let planes = Planes::noise(size, sampling, 15);
            let image = ycbcr(&planes.sony().build());
            let what = format!("{size:?}, {sampling:?}");
            planes.assert_in(&image, &what);
            assert_eq!(image.damage(), None, "{what}");
            assert_eq!(image.bit_depth(), 15, "{what}");
            assert_eq!(image.chroma_zero(), Some(16384.0), "{what}");
            assert_eq!(image.default_crop(), None, "{what}");
        }
    }
    // An odd number of rows, which 4:2:2 does not halve.
    let planes = Planes::noise((514, 5), (2, 1), 15);
    planes.assert_in(&ycbcr(&planes.sony().build()), "5 rows");
}

#[test]
fn the_picture_lies_where_the_file_says_in_the_luma() {
    let planes = Planes::noise((8, 6), (2, 2), 15);
    let bytes = planes.sony().build_with(|builder, raw| {
        builder
            .long(raw, DEFAULT_CROP_ORIGIN, &[2, 1])
            .long(raw, DEFAULT_CROP_SIZE, &[4, 5]);
    });
    let crop = ycbcr(&bytes).default_crop().unwrap();
    assert_eq!(crop.to_string(), "4x5 at (2, 1)");
}

#[test]
fn what_sonys_tiles_hold_past_the_image_is_not_looked_at() {
    // Samples of 16 bits, which would be damage inside the image. They tell
    // the ones after them all the same.
    for sampling in SUBSAMPLINGS {
        let planes = Planes::noise((516, 4), sampling, 15);
        let past = |x: usize, y: usize| 40_000 + (x * 31 + y * 7) as u16 % 20_000;
        let units = planes.units_with(past);
        let image = ycbcr(&planes.sony_with(&planes.jpeg(), &units).build());
        planes.assert_in(&image, "past the image");
        assert_eq!(image.damage(), None);
    }
}

#[test]
fn a_sample_above_15_bits_is_limited_and_tells_the_next_one_as_it_is() {
    for sampling in SUBSAMPLINGS {
        let mut planes = Planes::noise((8, 4), sampling, 15);
        let mut expected = planes.clone();
        // The first of each plane, which the next row is told from too, and one
        // more of the luma.
        for (plane, expected) in planes.each_mut().into_iter().zip(expected.each_mut()) {
            (plane[0], expected[0]) = (32_768, 32_767);
        }
        (planes.luma[13], expected.luma[13]) = (u16::MAX, 32_767);
        let image = ycbcr(&planes.sony().build());
        expected.assert_in(&image, "limited");
        let found = image.damage().unwrap();
        let counts = (found.out_of_range_samples(), found.missing_samples());
        assert_eq!(counts, (4, 0));
        // The first sample of all, right after the headers.
        let headers = planes.jpeg().headers().len() as u64;
        let at = found.offset().unwrap() - STRIPS_AT - headers;
        assert!(at <= 4, "byte {at}");
    }
}

/// Which plane of an image of `width` by `height` holds the sample at `at` among
/// those a tile codes, and where, when the tile starts at the column `left` of
/// its first row. `None` for one past the image.
fn place(
    at: usize,
    left: usize,
    (width, height): (usize, usize),
    (across, down): (usize, usize),
) -> Option<(usize, usize)> {
    let unit_len = across * down + 2;
    let (unit, within) = (at / unit_len, at % unit_len);
    let (x, y) = (
        left / across + unit % (TILE / across),
        unit / (TILE / across),
    );
    if x >= width / across || y >= height / down {
        return None;
    }
    Some(match within.checked_sub(across * down) {
        Some(chroma) => (1 + chroma, y * (width / across) + x),
        None => {
            let (column, line) = (within % across, within / across);
            (0, (y * down + line) * width + x * across + column)
        }
    })
}

#[test]
fn a_tile_of_sonys_that_ends_early_keeps_the_samples_before() {
    // Two tiles, the second of two units a row: most of what it codes is past
    // the image, and a cut there costs only the rows below.
    let size = (516, 4);
    for sampling in SUBSAMPLINGS {
        let planes = Planes::noise(size, sampling, 15);
        let (jpeg, whole, units) = (planes.jpeg(), planes.sony(), planes.units());
        let headers = jpeg.headers().len();
        for (tile, left) in [(0, 0), (1, 512)] {
            let held = jpeg.samples_in(&units[tile]);
            // Every cut near the start, and one in 37 of the others.
            for cut in (0..held.len()).filter(|cut| *cut < 40 || cut % 37 == 0) {
                let mut file = whole.clone();
                file.strips[tile].truncate(headers + cut);
                let image = ycbcr(&file.build());
                let mut expected = planes.clone();
                let mut missing = 0;
                for at in held[cut]..units[tile].len() {
                    if let Some((plane, place)) = place(at, left, size, sampling) {
                        expected.each_mut()[plane][place] = 0;
                        missing += 1;
                    }
                }
                let what = format!("{sampling:?}, tile {tile} cut at {cut}");
                expected.assert_in(&image, &what);
                let found = image.damage().map(RawDamage::missing_samples);
                assert_eq!(found, (missing > 0).then_some(missing), "{what}");
                if let Some(found) = image.damage() {
                    let start = offset_of(&file, tile) + headers as u64;
                    let (offset, end) = (found.offset().unwrap(), start + cut as u64);
                    // At the code that is cut: less than 5 bytes, each of which
                    // can have a zero after it.
                    assert!(offset >= start && offset <= end, "{what}: {offset}");
                    assert!(end - offset <= 8, "{what}: {offset} of {end}");
                }
            }
        }
    }
}

#[test]
fn a_tile_of_sonys_with_broken_headers_costs_its_own_samples() {
    let size = (1030, 4);
    for sampling in SUBSAMPLINGS {
        let planes = Planes::noise(size, sampling, 15);
        let no_codes = LosslessJpeg {
            codes: vec![vec![], vec![]],
            ..planes.jpeg()
        };
        for tile in [Vec::new(), vec![0; 5000], no_codes.headers()] {
            let mut file = planes.sony();
            file.strips[1] = tile;
            let mut expected = planes.clone();
            for row in expected.luma.chunks_mut(1030) {
                row[TILE..2 * TILE].fill(0);
            }
            for plane in &mut expected.chroma {
                for row in plane.chunks_mut(515) {
                    row[TILE / 2..TILE].fill(0);
                }
            }
            let image = ycbcr(&file.build());
            expected.assert_in(&image, "a broken tile");
            // 512 by 4 places of luma, and two chromas of a half or a quarter.
            let missing = if sampling == (2, 1) { 4096 } else { 3072 };
            let found = damage(0, missing, offset_of(&file, 1));
            assert_eq!(image.damage(), found.as_ref());
        }
    }
}

#[test]
fn a_tile_of_sonys_coded_in_another_way_is_unsupported() {
    let name = "compressed as lossless JPEG tiles of another form than the known one";
    for sampling in SUBSAMPLINGS {
        let planes = Planes::noise((520, 2), sampling, 15);
        let (sony, units) = (planes.jpeg(), planes.units());
        let changes: [fn(&mut LosslessJpeg); 14] = [
            |jpeg| jpeg.precision = 15,
            |jpeg| jpeg.precision = 14,
            |jpeg| jpeg.width = 256,
            |jpeg| jpeg.height = 256,
            |jpeg| jpeg.sampling[0] = 0x11,
            |jpeg| jpeg.sampling[0] = 0x12,
            |jpeg| jpeg.sampling[1] = 0x21,
            |jpeg| jpeg.sampling[2] = 0x12,
            |jpeg| jpeg.sampling.truncate(2),
            |jpeg| jpeg.sampling.push(0x11),
            |jpeg| jpeg.predictor = 2,
            |jpeg| jpeg.point_transform = 1,
            |jpeg| jpeg.restart_interval = Some(256),
            |jpeg| jpeg.marker = 0xC1,
        ];
        for change in changes {
            let mut other = sony.clone();
            change(&mut other);
            // The first tile and then the second, beside one of Sony's.
            for at in 0..2 {
                let mut file = planes.sony();
                file.strips[at] = [other.headers(), sony.scan(&units[at])].concat();
                assert_unsupported(&file.build(), name);
            }
        }
    }
}

#[test]
fn a_tile_of_another_subsampling_than_the_directorys_is_malformed() {
    let planes = SUBSAMPLINGS.map(|sampling| Planes::noise((520, 2), sampling, 15));
    for (these, others) in [(&planes[0], &planes[1]), (&planes[1], &planes[0])] {
        for at in 0..2 {
            let mut file = these.sony();
            file.strips[at] = others.sony().strips[at].clone();
            let (kind, text, offset) = refused(&file.build());
            assert_eq!(kind, ErrorKind::Malformed, "{text}");
            assert_eq!(offset, Some(offset_of(&file, at)));
            assert!(text.contains("another chroma subsampling"), "{text}");
        }
    }
}

#[test]
fn a_directory_without_one_of_the_two_subsamplings_is_unsupported() {
    let file = Planes::noise((8, 4), (2, 1), 15).sony();
    for subsampling in [None, Some([1, 1]), Some([1, 2]), Some([4, 1]), Some([2, 0])] {
        let bytes = file.build_with(|builder, raw| {
            builder.remove(raw, Y_CB_CR_SUB_SAMPLING);
            if let Some(subsampling) = subsampling {
                builder.short(raw, Y_CB_CR_SUB_SAMPLING, &subsampling);
            }
        });
        assert_unsupported(
            &bytes,
            "a YCbCr raw in lossless JPEG tiles, of a chroma subsampling other than 4:2:2 and \
             4:2:0",
        );
    }
}

#[test]
fn a_side_that_the_chroma_cannot_halve_is_unsupported() {
    for (size, subsampling) in [((7, 4), [2, 1]), ((7, 4), [2, 2]), ((8, 3), [2, 2])] {
        let mut file = Planes::noise((8, 4), (2, 1), 15).sony();
        file.in_tiles = Some(size);
        file.subsampling = Some(subsampling);
        assert_unsupported(
            &file.build(),
            "a YCbCr raw of an odd width or height, which its chroma halves",
        );
    }
}

#[test]
fn the_chromas_zero_is_what_both_chromas_record() {
    type Change = fn(&mut TiffBuilder, IfdId);
    let with = |change: Change| {
        let file = Planes::noise((8, 4), (2, 2), 15).sony();
        ycbcr(&file.build_with(|builder, raw| {
            builder.remove(raw, REFERENCE_BLACK_WHITE);
            change(builder, raw);
        }))
        .chroma_zero()
    };
    let pairs = |blue, red| [(0, 1), (16383, 1), blue, (1, 1), red, (1, 1)];
    let recorded = |blue, red| {
        let file = Planes::noise((8, 4), (2, 2), 15).sony();
        ycbcr(&file.build_with(|builder, raw| {
            builder.remove(raw, REFERENCE_BLACK_WHITE).rational(
                raw,
                REFERENCE_BLACK_WHITE,
                &pairs(blue, red),
            );
        }))
        .chroma_zero()
    };
    assert_eq!(recorded((8192, 1), (8192, 1)), Some(8192.0));
    assert_eq!(recorded((32767, 2), (32767, 2)), Some(16383.5));
    assert_eq!(recorded((32767, 1), (32767, 1)), Some(32767.0));
    // Two numbers, one that no sample has, and none.
    assert_eq!(recorded((16384, 1), (16383, 1)), None);
    assert_eq!(recorded((32768, 1), (32768, 1)), None);
    assert_eq!(recorded((1, 0), (1, 0)), None);
    assert_eq!(recorded((0, 0), (0, 0)), None);
    // No tag, one of another type, and one of another count.
    assert_eq!(with(|_, _| {}), None);
    assert_eq!(
        with(|builder, raw| {
            builder.short(raw, REFERENCE_BLACK_WHITE, &[16384; 6]);
        }),
        None
    );
    assert_eq!(
        with(|builder, raw| {
            builder.rational(raw, REFERENCE_BLACK_WHITE, &[(16384, 1); 5]);
        }),
        None
    );
}

#[test]
fn tiles_that_contradict_the_picture_are_malformed() {
    let planes = Planes::noise((514, 514), (2, 2), 15);
    let file = planes.sony();
    let offsets: Vec<u32> = (0..4)
        .map(|at| u32::try_from(offset_of(&file, at)).unwrap())
        .collect();
    let with = |offsets: &[u32], lengths: &[u32]| {
        file.build_with(|builder, raw| {
            builder
                .remove(raw, TILE_OFFSETS)
                .remove(raw, TILE_BYTE_COUNTS)
                .long(raw, TILE_OFFSETS, offsets)
                .long(raw, TILE_BYTE_COUNTS, lengths);
        })
    };
    let (kind, text, _) = refused(&with(&offsets[..3], &[9000; 3]));
    assert_eq!(kind, ErrorKind::Malformed, "{text}");
    assert!(text.contains("not as many tiles"), "{text}");
    // 514 by 514 places of luma, and half as many samples of chroma, take at
    // least 49,537 bytes.
    let (kind, text, _) = refused(&with(&offsets, &[12_384; 4]));
    assert_eq!(kind, ErrorKind::Malformed, "{text}");
    assert!(text.contains("too short"), "{text}");
    let enough = ycbcr(&with(&offsets, &[12_385, 12_384, 12_384, 12_384]));
    assert!(enough.damage().is_some(), "read as far as it goes");
}

#[test]
fn a_tile_of_sonys_of_the_longest_codes_is_read_to_its_end() {
    // Codes of ones that end in a zero, the longest for steps of nearly the
    // whole range, which nearly every sample is. So a sample takes 31 bits,
    // and many bytes are all ones and have a zero after them.
    let codes: Vec<(u8, u8)> = (1..=15).zip(0..15).chain([(16, 15)]).collect();
    let jpeg = LosslessJpeg {
        codes: vec![codes; 2],
        ..LosslessJpeg::sony_ycbcr_tile((2, 1))
    };
    // The first sample is no zero, which would be 2^15 from its prediction.
    let steps = |count: usize| {
        let sample = |at| match at {
            0 => 1,
            _ if at % 2 == 0 => 0,
            _ => 0x7FFF,
        };
        (0..count).map(sample).collect()
    };
    let planes = Planes {
        width: TILE,
        sampling: (2, 1),
        luma: steps(TILE * TILE),
        chroma: [steps(TILE * TILE / 2), steps(TILE * TILE / 2)],
    };
    let file = planes.sony_with(&jpeg, &planes.units());
    let len = file.strips[0].len();
    assert!(len > 4 * 2 * TILE * TILE, "{len} bytes");
    let image = ycbcr(&file.build());
    planes.assert_in(&image, "the longest codes");
    assert_eq!(image.damage(), None);
}

#[test]
fn the_cap_on_a_raw_image_counts_the_three_planes() {
    for (sampling, bytes) in [((2, 1), 514 * 2 * 4), ((2, 2), 514 * 2 * 3)] {
        let planes = Planes::noise((514, 2), sampling, 15);
        assert_capped_at(bytes, &planes.sony().build());
    }
    let planes = Planes::noise((104, 2), (2, 1), 12);
    assert_capped_at(104 * 2 * 4, &planes.nikon(2).build());
}

#[test]
fn nikons_small_raw_gives_back_its_planes_from_one_strip_or_several() {
    for size in [(2, 7), (104, 7), (102, 1)] {
        let planes = Planes::noise(size, (2, 1), 12);
        for rows in [7, 3, 1] {
            let image = ycbcr(&planes.nikon(rows).build());
            let what = format!("{size:?}, {rows} rows a strip");
            planes.assert_in(&image, &what);
            assert_eq!(image.bit_depth(), 12, "{what}");
            assert_eq!(image.chroma_zero(), None, "{what}");
            assert_eq!(image.damage(), None, "{what}");
        }
    }
    // Over 2 MiB a row, which is read in pieces.
    let planes = Planes::noise((700_002, 2), (2, 1), 12);
    planes.assert_in(&ycbcr(&planes.nikon(2).build()), "long rows");
}

#[test]
fn nikons_small_raw_in_a_file_unlike_the_measured_ones_is_refused_by_its_size() {
    let whole = Planes::noise((104, 2), (2, 1), 12).nikon(2);
    let changes: [fn(&mut RawFile); 5] = [
        |file| file.order = Order::Big,
        |file| file.compression = Some(1),
        |file| file.model = "COOLPIX P340",
        |file| file.model = "Nikon COOLSCAN",
        |file| file.model = "",
    ];
    for change in changes {
        let mut file = whole.clone();
        change(&mut file);
        let name = "3 bytes a pixel, the size of a small raw in YCbCr";
        assert_unsupported(&file.build(), name);
    }
}

#[test]
fn a_small_raw_of_an_odd_width_is_unsupported() {
    let file = RawFile {
        size: (103, 2),
        strips: vec![vec![0; 103 * 2 * 3]],
        ..Planes::noise((2, 2), (2, 1), 12).nikon(2)
    };
    assert_unsupported(&file.build(), "a small raw in YCbCr of an odd width");
}

#[test]
fn a_strip_of_a_small_raw_that_does_not_hold_whole_rows_is_malformed() {
    let mut file = Planes::noise((104, 4), (2, 1), 12).nikon(2);
    // As many bytes as before, one of them in the wrong strip.
    let byte = file.strips[0].pop().unwrap();
    file.strips[1].insert(0, byte);
    let (kind, text, offset) = refused(&file.build());
    assert_eq!(kind, ErrorKind::Malformed, "{text}");
    assert_eq!(offset, Some(offset_of(&file, 0)));
}
