// SPDX-License-Identifier: GPL-3.0-or-later

//! Sony's lossless raw data, read by `CameraFile::read_raw_image` from tiny
//! files built in code ([`support::built_raw`]), whose tiles the tests' own
//! writer of lossless JPEG makes ([`support::lossless_jpeg`]).
//!
//! Images of one tile and of several give back the samples that went in, and
//! nothing of what the tiles hold past them. Damage costs only the samples it
//! touches, at every place a tile can end. A tile that is sound and coded in a
//! way no measured file shows is refused. Lists of tiles that contradict the
//! picture are malformed.

mod support;

use std::cell::Cell;
use std::io::{Cursor, Read, Seek, SeekFrom};

use raw_files::{CameraFile, ErrorKind, Limits, Mosaic, Options, RawDamage, RawImage};
use support::built_raw::{
    CFA_PATTERN, RawFile, STRIPS_AT, TILE_BYTE_COUNTS, TILE_LENGTH, TILE_OFFSETS, TILE_WIDTH,
};
use support::lossless_jpeg::{LosslessJpeg, TILE, places_of_tiles, segment, table};
use support::tiff_builder::{IfdId, TiffBuilder};

/// What the samples past the image are in the tiles built here, as Sony's are
/// below it.
fn zeros(_: usize, _: usize) -> u16 {
    0
}

/// The file of the image `samples`, in rows of `width`, whose tiles `jpeg`
/// codes.
fn file_of(jpeg: &LosslessJpeg, samples: &[u16], width: usize) -> RawFile {
    let tiles = places_of_tiles(samples, width, zeros);
    let tiles = tiles.iter().map(|places| jpeg.encode(places)).collect();
    let size = [width, samples.len() / width].map(|side| u32::try_from(side).unwrap());
    RawFile::sony_lossless((size[0], size[1]), tiles)
}

/// The mosaic of the file `bytes`.
fn mosaic(bytes: &[u8]) -> Mosaic {
    let image = CameraFile::from_bytes(bytes).unwrap().read_raw_image();
    match image {
        Ok(Some(RawImage::Mosaic(mosaic))) => mosaic,
        other => panic!("no mosaic: {other:?}"),
    }
}

/// The kind, the text and the offset of the error of reading `bytes`.
fn refused(bytes: &[u8]) -> (ErrorKind, String, Option<u64>) {
    let file = CameraFile::from_bytes(bytes).unwrap();
    let error = file.read_raw_image().expect_err("no image");
    (error.kind(), error.to_string(), error.offset())
}

/// `count` samples of 14 bits that look like noise, none of them zero, so that
/// one that was not decoded shows.
fn noise(count: usize) -> Vec<u16> {
    let mut state = 0x2545_F491_u32;
    (0..count)
        .map(|_| {
            // Marsaglia's xorshift.
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            ((state >> 16) as u16 & 0x3FFF).max(1)
        })
        .collect()
}

/// Checks that `mosaic` holds `samples`, without printing them all.
fn assert_samples(mosaic: &Mosaic, samples: &[u16], what: &str) {
    let given = mosaic.samples().as_u16().unwrap();
    assert_eq!(given.len(), samples.len(), "{what}");
    let differ = given.iter().zip(samples).position(|(a, b)| a != b);
    assert_eq!(differ, None, "{what}: the first sample that differs");
}

/// Where the tile at `at` of the four of `file` is: the last is the first in
/// the file, and six bytes are between two.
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

#[test]
fn images_of_one_tile_and_of_several_give_back_their_samples() {
    // Sides of one tile, of more, and odd ones, whose last place holds samples
    // past the image.
    for (width, height) in [
        (4, 2),
        (512, 4),
        (513, 5),
        (1030, 3),
        (1, 1),
        (1023, 6),
        (6, 520),
    ] {
        let samples = noise(width * height);
        let file = file_of(&LosslessJpeg::sony_tile(), &samples, width);
        let mosaic = mosaic(&file.build());
        let what = format!("{width} by {height}");
        assert_eq!(mosaic.damage(), None, "{what}");
        assert_samples(&mosaic, &samples, &what);
        assert_eq!(mosaic.bit_depth(), 14, "{what}");
        assert_eq!(mosaic.pattern().to_string(), "RGGB", "{what}");
    }
}

#[test]
fn what_the_tiles_hold_past_the_image_is_not_looked_at() {
    // Samples of 16 bits, which would be damage inside the image. They tell
    // the ones after them all the same.
    let (width, height) = (515, 3);
    let samples = noise(width * height);
    let jpeg = LosslessJpeg::sony_tile();
    let past = |x: usize, y: usize| 40_000 + (x * 31 + y * 7) as u16 % 20_000;
    let places = places_of_tiles(&samples, width, past);
    let tiles = places.iter().map(|places| jpeg.encode(places)).collect();
    let mosaic = mosaic(&RawFile::sony_lossless((515, 3), tiles).build());
    assert_eq!(mosaic.damage(), None);
    assert_samples(&mosaic, &samples, "past the image");
}

#[test]
fn a_sample_above_14_bits_is_limited_and_tells_the_next_one_as_it_is() {
    let mut samples = noise(8 * 4);
    let sound = samples.clone();
    samples[2] = 16_384;
    samples[13] = u16::MAX;
    let jpeg = LosslessJpeg::sony_tile();
    let file = file_of(&jpeg, &samples, 8);
    let mosaic = mosaic(&file.build());
    let mut expected = sound;
    expected[2] = 16_383;
    expected[13] = 16_383;
    assert_samples(&mosaic, &expected, "limited");
    let found = mosaic.damage().unwrap();
    assert_eq!(
        (found.out_of_range_samples(), found.missing_samples()),
        (2, 0)
    );
    // The fifth sample of the first place's row: the byte where it ends.
    let headers = jpeg.headers().len() as u64;
    let places = &places_of_tiles(&samples, 8, zeros)[0];
    let whole = jpeg.samples_in(places);
    let ends = whole.iter().position(|&whole| whole >= 5).unwrap() as u64;
    let at = found.offset().unwrap() - STRIPS_AT - headers;
    assert!(
        at == ends || at + 1 == ends,
        "byte {at}, which ends at {ends}"
    );
}

/// The place in the image of the sample at `at` among those a tile codes, when
/// the tile starts at the column `left` of its first row and the image has
/// `width` columns and `height` rows.
fn place(at: usize, left: usize, width: usize, height: usize) -> Option<usize> {
    let (place, component) = (at / 4, at % 4);
    let x = left + place % (TILE / 2) * 2 + component % 2;
    let y = place / (TILE / 2) * 2 + component / 2;
    (x < width && y < height).then_some(y * width + x)
}

#[test]
fn a_tile_that_ends_early_keeps_the_samples_before() {
    // Two tiles, the second of three columns: most places it codes are past
    // the image, and a cut there costs only the rows below.
    let (width, height) = (515, 3);
    let samples = noise(width * height);
    let jpeg = LosslessJpeg::sony_tile();
    let whole = file_of(&jpeg, &samples, width);
    let places = places_of_tiles(&samples, width, zeros);
    let headers = jpeg.headers().len();
    for (tile, left) in [(0, 0), (1, 512)] {
        let held = jpeg.samples_in(&places[tile]);
        // Every cut near the start, and one in thirteen of the others.
        for cut in (0..held.len()).filter(|cut| *cut < 40 || cut % 13 == 0) {
            let mut file = whole.clone();
            file.strips[tile].truncate(headers + cut);
            let mosaic = mosaic(&file.build());
            let mut expected = samples.clone();
            let mut missing = 0;
            for at in held[cut]..places[tile].len() {
                if let Some(place) = place(at, left, width, height) {
                    expected[place] = 0;
                    missing += 1;
                }
            }
            let what = format!("tile {tile} cut at {cut}");
            assert_samples(&mosaic, &expected, &what);
            let found = mosaic.damage().map(RawDamage::missing_samples);
            assert_eq!(found, (missing > 0).then_some(missing), "{what}");
            if let Some(found) = mosaic.damage() {
                let start = offset_of(&file, tile) + headers as u64;
                let offset = found.offset().unwrap();
                let end = start + cut as u64;
                // At the code that is cut: less than 5 bytes, each of which
                // can have a zero after it.
                assert!(offset >= start && offset <= end, "{what}: {offset}");
                assert!(end - offset <= 8, "{what}: {offset} of {end}");
            }
        }
    }
}

#[test]
fn a_tile_that_ends_past_the_image_is_no_damage() {
    // The second of four tiles ends in its last place, which is past the image,
    // and the last tile has no bytes a JPEG starts with.
    let samples = noise(514 * 514);
    let mut file = file_of(&LosslessJpeg::sony_tile(), &samples, 514);
    let len = file.strips[1].len();
    file.strips[1].truncate(len - 4);
    assert_eq!(mosaic(&file.build()).damage(), None);
    file.strips[3].fill(0);
    let offset = offset_of(&file, 3);
    assert_eq!(
        mosaic(&file.build()).damage(),
        damage(0, 4, offset).as_ref()
    );
}

#[test]
fn a_tile_whose_headers_do_not_hold_together_costs_its_own_samples() {
    let (width, height) = (1030, 3);
    let samples = noise(width * height);
    let jpeg = LosslessJpeg::sony_tile();
    let whole = file_of(&jpeg, &samples, width);
    let places = &places_of_tiles(&samples, width, zeros)[1];
    let scan = [jpeg.scan(places), vec![0xFF, 0xD9]].concat();
    let headers = jpeg.headers();
    // SOI, then a frame header of four components.
    let frame = 2 + 10 + 3 * 4;
    let with_codes = |codes: &[(u8, u8)]| {
        let mut jpeg = jpeg.clone();
        jpeg.codes = vec![codes.to_vec()];
        [jpeg.headers(), scan.clone()].concat()
    };
    for (what, tile, at) in [
        ("no bytes", Vec::new(), 0),
        ("no SOI", vec![0; 5000], 0),
        ("cut in the frame header", headers[..12].to_vec(), 2),
        (
            "cut after the frame header",
            headers[..frame].to_vec(),
            frame,
        ),
        (
            "no scan",
            [&headers[..frame], &[0xFF, 0xD9]].concat(),
            frame,
        ),
        ("too many codes", with_codes(&[(1, 0), (1, 1), (1, 2)]), 0),
        ("no codes", with_codes(&[]), 0),
        ("a category of 17", with_codes(&[(1, 17)]), 0),
        (
            "no table of the scan's",
            [
                &headers[..frame],
                &segment(0xC4, &table(1, &[(1, 0)])),
                &headers[headers.len() - 16..],
                &scan,
            ]
            .concat(),
            0,
        ),
    ] {
        let mut file = whole.clone();
        file.strips[1] = tile;
        let mosaic = mosaic(&file.build());
        let mut expected = samples.clone();
        for row in expected.chunks_mut(width) {
            row[TILE..2 * TILE].fill(0);
        }
        assert_samples(&mosaic, &expected, what);
        let offset = offset_of(&file, 1) + at as u64;
        let missing = (TILE * height) as u64;
        assert_eq!(
            mosaic.damage(),
            damage(0, missing, offset).as_ref(),
            "{what}"
        );
    }
}

#[test]
fn a_tile_coded_in_another_way_is_unsupported() {
    let samples = noise(520 * 2);
    let sony = LosslessJpeg::sony_tile();
    let places = places_of_tiles(&samples, 520, zeros);
    let mut others = vec![
        LosslessJpeg {
            precision: 13,
            ..sony.clone()
        },
        LosslessJpeg {
            precision: 16,
            ..sony.clone()
        },
        LosslessJpeg {
            width: 255,
            ..sony.clone()
        },
        LosslessJpeg {
            height: 257,
            ..sony.clone()
        },
        LosslessJpeg {
            sampling: vec![0x11; 3],
            ..sony.clone()
        },
        LosslessJpeg {
            sampling: vec![0x21, 0x11, 0x11, 0x11],
            ..sony.clone()
        },
        LosslessJpeg {
            sampling: vec![0x11, 0x11, 0x11, 0x12],
            ..sony.clone()
        },
        LosslessJpeg {
            point_transform: 1,
            ..sony.clone()
        },
        LosslessJpeg {
            restart_interval: Some(256),
            ..sony.clone()
        },
        LosslessJpeg {
            marker: 0xC0,
            ..sony.clone()
        },
        LosslessJpeg {
            marker: 0xCB,
            ..sony.clone()
        },
    ];
    others.extend(
        (0..8)
            .filter(|&predictor| predictor != 1)
            .map(|predictor| LosslessJpeg {
                predictor,
                ..sony.clone()
            }),
    );
    for other in others {
        // The first tile and then the second, beside one of Sony's.
        for at in 0..2 {
            let mut file = file_of(&sony, &samples, 520);
            file.strips[at] = [other.headers(), sony.scan(&places[at])].concat();
            let (kind, text, offset) = refused(&file.build());
            assert_eq!((kind, offset), (ErrorKind::Unsupported, None), "{text}");
            assert_eq!(
                text,
                "the raw data is compressed as lossless JPEG tiles of another form than the \
                 known one, which this version does not decode",
                "{other:?}"
            );
        }
    }
    // A restart interval of zero is none.
    let none = LosslessJpeg {
        restart_interval: Some(0),
        ..sony
    };
    assert_samples(
        &mosaic(&file_of(&none, &samples, 520).build()),
        &samples,
        "no restarts",
    );
}

/// The file of an image of two tiles by two, of which the first is the whole
/// tile, once `change` has changed its raw directory.
fn two_by_two(change: impl FnOnce(&mut TiffBuilder, IfdId)) -> Vec<u8> {
    let samples = noise(514 * 514);
    file_of(&LosslessJpeg::sony_tile(), &samples, 514).build_with(change)
}

#[test]
fn tiles_of_another_size_are_unsupported() {
    type Change = fn(&mut TiffBuilder, IfdId);
    let changes: [Change; 4] = [
        |builder, raw| {
            builder
                .remove(raw, TILE_WIDTH)
                .short(raw, TILE_WIDTH, &[256]);
        },
        |builder, raw| {
            builder
                .remove(raw, TILE_LENGTH)
                .short(raw, TILE_LENGTH, &[1024]);
        },
        |builder, raw| {
            builder.remove(raw, TILE_WIDTH);
        },
        |builder, raw| {
            builder.remove(raw, TILE_LENGTH);
        },
    ];
    let samples = noise(8 * 2);
    for change in changes {
        let file = file_of(&LosslessJpeg::sony_tile(), &samples, 8);
        let (kind, text, _) = refused(&file.build_with(change));
        assert_eq!(kind, ErrorKind::Unsupported, "{text}");
        assert!(
            text.contains("tiles that are not 512 by 512 samples"),
            "{text}"
        );
    }
}

#[test]
fn lists_of_tiles_that_contradict_the_picture_are_malformed() {
    let mut lists = (Vec::new(), Vec::new());
    let file = file_of(&LosslessJpeg::sony_tile(), &noise(514 * 514), 514);
    for (at, tile) in file.strips.iter().enumerate() {
        lists.0.push(u32::try_from(offset_of(&file, at)).unwrap());
        lists.1.push(u32::try_from(tile.len()).unwrap());
    }
    let with = |offsets: &[u32], lengths: &[u32]| {
        two_by_two(|builder, raw| {
            builder
                .remove(raw, TILE_OFFSETS)
                .remove(raw, TILE_BYTE_COUNTS)
                .long(raw, TILE_OFFSETS, offsets)
                .long(raw, TILE_BYTE_COUNTS, lengths);
        })
    };
    let (offsets, lengths) = (&lists.0[..], &lists.1[..]);
    assert_eq!(mosaic(&with(offsets, lengths)).damage(), None);

    let five = |list: &[u32]| [list, &[list[0]]].concat();
    let past_the_end = [offsets[0], offsets[1], u32::MAX - 9, offsets[3]];
    // The longest tile four times.
    let longest = *lengths.iter().max().unwrap();
    let same = offsets[lengths.iter().position(|&len| len == longest).unwrap()];
    for (what, bytes, text) in [
        (
            "one fewer",
            with(&offsets[..3], &lengths[..3]),
            "the raw data has not as many tiles as its width and height take",
        ),
        (
            "one more",
            with(&five(offsets), &five(lengths)),
            "the raw data has not as many tiles as its width and height take",
        ),
        (
            "fewer lengths",
            with(offsets, &lengths[..3]),
            "the raw data's lists of tile offsets and byte counts differ in length",
        ),
        (
            "past the end",
            with(&past_the_end, lengths),
            "a tile of the raw data runs past the end of the file",
        ),
        (
            "overlapping",
            with(&[same; 4], &[longest; 4]),
            "the parts of the raw data overlap: they take more bytes than the file has",
        ),
        (
            "under a bit a sample",
            with(offsets, &[8256; 4]),
            "the raw data is too short for its width and height",
        ),
        (
            "no lengths and no offsets",
            two_by_two(|builder, raw| {
                builder
                    .remove(raw, TILE_BYTE_COUNTS)
                    .remove(raw, TILE_OFFSETS)
                    .undefined(raw, TILE_OFFSETS, &[0; 4]);
            }),
            "the raw data's lists of tile offsets and byte counts differ in length",
        ),
    ] {
        let (kind, given, offset) = refused(&bytes);
        assert_eq!(kind, ErrorKind::Malformed, "{what}: {given}");
        assert!(given.contains(text), "{what}: {given}");
        assert!(offset.is_some(), "{what}");
    }
    // 514 by 514 samples take at least 33,025 bytes.
    let (kind, ..) = refused(&with(offsets, &[8256, 8256, 8256, 8256]));
    assert_eq!(kind, ErrorKind::Malformed);
    let enough = with(offsets, &[8257, 8256, 8256, 8256]);
    assert!(mosaic(&enough).damage().is_some(), "read as far as it goes");
}

#[test]
fn a_pattern_that_contradicts_itself_is_malformed() {
    let file = file_of(&LosslessJpeg::sony_tile(), &noise(8 * 2), 8);
    let bytes = file.build_with(|builder, raw| {
        builder
            .remove(raw, CFA_PATTERN)
            .byte(raw, CFA_PATTERN, &[0, 1, 1]);
    });
    assert_eq!(refused(&bytes).0, ErrorKind::Malformed);
}

#[test]
fn the_cap_on_a_raw_image_counts_the_image_and_not_the_tiles() {
    let bytes = file_of(&LosslessJpeg::sony_tile(), &noise(514 * 2), 514).build();
    for (cap, reads) in [(2056, true), (2055, false)] {
        let limits = Limits::default().with_max_raw_image_bytes(cap);
        let file = Options::new().with_limits(limits).from_bytes(&bytes);
        match file.unwrap().read_raw_image() {
            Ok(image) => assert!(reads && image.is_some(), "{cap}"),
            Err(error) => {
                assert!(!reads, "{cap}: {error}");
                assert_eq!(error.kind(), ErrorKind::LimitExceeded);
            }
        }
    }
}

/// A reader that counts the bytes read of it.
struct Counted<'a>(Cursor<Vec<u8>>, &'a Cell<usize>);

impl Read for Counted<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let read = self.0.read(buf)?;
        self.1.set(self.1.get() + read);
        Ok(read)
    }
}

impl Seek for Counted<'_> {
    fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> {
        self.0.seek(to)
    }
}

#[test]
fn a_tile_longer_than_its_samples_can_be_is_not_read_whole() {
    // 40 MB after the tile's end marker. No tile needs more than about 2.2.
    let samples = noise(8 * 2);
    let mut file = file_of(&LosslessJpeg::sony_tile(), &samples, 8);
    file.strips[0].resize(40_000_000, 0xFF);
    let read = Cell::new(0);
    let bytes = Cursor::new(file.build());
    let file = CameraFile::from_reader(Counted(bytes, &read)).unwrap();
    let Ok(Some(RawImage::Mosaic(mosaic))) = file.read_raw_image() else {
        panic!("no mosaic");
    };
    assert_samples(&mosaic, &samples, "a long tile");
    assert!(read.get() < 2_500_000, "{} bytes read", read.get());
}

#[test]
fn a_tile_of_the_longest_codes_is_read_to_its_end() {
    // Codes of ones that end in a zero, the longest for steps of the whole
    // range, which nearly every sample is. So a sample takes 30 bits, and many
    // bytes are all ones and have a zero after them.
    let codes = (1..=14).zip(0..14).chain([(16, 14)]).collect();
    let jpeg = LosslessJpeg {
        codes: vec![codes],
        ..LosslessJpeg::sony_tile()
    };
    let samples: Vec<u16> = (0..TILE * TILE)
        .map(|at| if at / 2 % 2 == 0 { 0 } else { 0x3FFF })
        .collect();
    let file = file_of(&jpeg, &samples, TILE);
    let len = file.strips[0].len();
    assert!(len > 4 * TILE * TILE, "{len} bytes");
    let mosaic = mosaic(&file.build());
    assert_eq!(mosaic.damage(), None);
    assert_samples(&mosaic, &samples, "the longest codes");
}

#[test]
fn a_failed_read_is_an_error_of_the_reader() {
    /// Fails every read from this byte on.
    struct Fails(Cursor<Vec<u8>>, u64);
    impl Read for Fails {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            if self.0.position() >= self.1 {
                return Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied));
            }
            self.0.read(buf)
        }
    }
    impl Seek for Fails {
        fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> {
            self.0.seek(to)
        }
    }
    let mut file = file_of(&LosslessJpeg::sony_tile(), &noise(520 * 2), 520);
    // The first tile is the last in the file, far from its directories.
    file.strips[1].resize(100_000, 0xFF);
    let at = offset_of(&file, 0);
    let file = CameraFile::from_reader(Fails(Cursor::new(file.build()), at)).unwrap();
    assert_eq!(file.read_raw_image().unwrap_err().kind(), ErrorKind::Io);
}
