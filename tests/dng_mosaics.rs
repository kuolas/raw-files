// SPDX-License-Identifier: GPL-3.0-or-later

//! The mosaics of DNG files as lossless JPEG, read by
//! `CameraFile::read_raw_image` from tiny files built in code
//! ([`support::raw_dng`]), whose streams the tests' own writer makes
//! ([`support::lossless_jpeg`]).
//!
//! Images cut into strips and tiles, in streams of every shape, give back the
//! samples that went in. The table is applied, and the pattern starts where the
//! active area does. Damage costs only the samples it touches. What contradicts
//! itself is malformed, and another layout is refused by its name.

mod support;

use raw_files::{CameraFile, ErrorKind, Limits, Mosaic, Options, RawDamage, RawImage};
use support::lossless_jpeg::LosslessJpeg;
use support::raw_dng::{Cut, RawDng, samples_of_pieces, stream_of};
use support::tiff_builder::{IfdId, ORDERS, Order, RawValue, TiffBuilder};

/// The width of most images here. It is not one of whole tiles.
const WIDTH: u32 = 20;

/// Tiles that leave a part past the image at the right and at the bottom.
const TILES: Cut = Cut::Tiles(8, 6);

/// A stream of `components` components, `width` places wide.
fn stream(components: usize, width: u16) -> LosslessJpeg {
    LosslessJpeg {
        width,
        sampling: vec![0x11; components],
        ..LosslessJpeg::sony_tile()
    }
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

/// An image of [`WIDTH`] by 10 in [`TILES`], and its file: each tile is two
/// components of half its width.
fn tiled() -> (Vec<u16>, RawDng) {
    let samples = noise(200);
    let dng = RawDng::new(Order::Little, &samples, WIDTH, TILES, &stream(2, 4), 0);
    (samples, dng)
}

fn read(bytes: &[u8]) -> Mosaic {
    match CameraFile::from_bytes(bytes).unwrap().read_raw_image() {
        Ok(Some(RawImage::Mosaic(mosaic))) => mosaic,
        other => panic!("no mosaic: {other:?}"),
    }
}

/// The samples of the file `bytes`, which has no damage.
fn sound(bytes: &[u8]) -> Vec<u16> {
    let mosaic = read(bytes);
    assert_eq!(mosaic.damage(), None);
    mosaic.samples().as_u16().unwrap().to_vec()
}

/// The kind and the text of the error of reading `bytes`, without the offset.
fn refused(bytes: &[u8]) -> (ErrorKind, String) {
    let file = CameraFile::from_bytes(bytes).unwrap();
    let error = file.read_raw_image().expect_err("no image");
    let text = error.to_string();
    let text = text.split(" at byte ").next().unwrap();
    (error.kind(), text.to_owned())
}

#[test]
fn a_dng_takes_no_level_measured_on_files_of_another_format() {
    // A D600's, whose NEF files have a measured level at these settings.
    let (_, dng) = tiled();
    let bytes = dng.build_with(|builder, ifd| {
        builder
            .ascii(ifd, 0x010F, "NIKON CORPORATION")
            .ascii(ifd, 0x0110, "NIKON D600")
            .short(ifd, 0x8827, &[100]);
    });
    let file = CameraFile::from_bytes(&bytes).unwrap();
    let metadata = file.metadata();
    assert_eq!(metadata.camera().recorded_model(), Some("NIKON D600"));
    assert_eq!(metadata.exposure().iso(), Some(100));
    assert_eq!(metadata.camera_settings().raw_bit_depth(), Some(14));
    let mosaic = read(&bytes);
    // The specification's, and not 15406.
    assert_eq!(mosaic.white_level(), Some(16_383.0));
    assert_eq!(mosaic.recorded_white_level(), None);
}

/// Damage to samples out of range and to missing ones, first at `offset`.
fn damage(out_of_range: u64, missing: u64, offset: u64) -> Option<RawDamage> {
    let damage = RawDamage::new(out_of_range, missing).unwrap();
    Some(damage.with_offset(offset))
}

/// Takes `tag` out, and lets `add` write it.
fn replace(
    tag: u16,
    add: impl FnOnce(&mut TiffBuilder, IfdId),
) -> impl FnOnce(&mut TiffBuilder, IfdId) {
    move |builder, ifd| {
        builder.remove(ifd, tag);
        add(builder, ifd);
    }
}

#[test]
fn a_stream_of_any_shape_fills_its_strip_or_tile_in_order() {
    // The width of a piece is the last of each: 8 in tiles, and 20 in strips.
    let samples = noise(200);
    let shapes = |width: u16| {
        [
            stream(1, width),
            stream(2, width / 2),
            stream(4, width / 4),
            // Rows of one and a half, two and four of the piece's.
            stream(1, width * 2),
            stream(2, width),
            stream(4, width),
        ]
    };
    let cuts = [
        (Cut::Tiles(8, 4), 8),
        (TILES, 8),
        (Cut::Tiles(24, 12), 24),
        (Cut::Strips(10), 20),
        (Cut::Strips(4000), 20),
        (Cut::Strips(8), 20),
    ];
    for order in ORDERS {
        for (cut, width) in cuts {
            for jpeg in shapes(width) {
                let columns = u32::from(jpeg.width) * jpeg.sampling.len() as u32;
                // A stream of whole rows only.
                let last = samples_of_pieces(&samples, WIDTH, cut, 0).pop().unwrap();
                if !(last.len() as u32).is_multiple_of(columns) {
                    continue;
                }
                for predictor in [1, 6, 7] {
                    let jpeg = LosslessJpeg {
                        predictor,
                        ..jpeg.clone()
                    };
                    let dng = RawDng::new(order, &samples, WIDTH, cut, &jpeg, 16_383);
                    let what = format!("{cut:?}, {} of {}", jpeg.sampling.len(), jpeg.width);
                    assert_eq!(sound(&dng.build()), samples, "{what}, {predictor}");
                }
            }
        }
    }
}

#[test]
fn the_last_strip_holds_the_rows_that_are_left() {
    let samples = noise(200);
    let dng = RawDng::new(
        Order::Big,
        &samples,
        WIDTH,
        Cut::Strips(3),
        &stream(2, 10),
        0,
    );
    assert_eq!(dng.pieces.len(), 4);
    assert_eq!(sound(&dng.build()), samples);
    // Without RowsPerStrip, one strip holds every row.
    let whole = RawDng::new(
        Order::Big,
        &samples,
        WIDTH,
        Cut::Strips(10),
        &stream(2, 10),
        0,
    );
    assert_eq!(
        sound(&whole.build_with(replace(0x0116, |_, _| {}))),
        samples
    );
    let (kind, _) = refused(&dng.build_with(replace(0x0116, |_, _| {})));
    assert_eq!(kind, ErrorKind::Malformed, "four strips in place of one");
}

#[test]
fn restarts_and_left_out_bits_are_read() {
    let samples: Vec<u16> = noise(200).iter().map(|sample| sample & !3).collect();
    let jpeg = LosslessJpeg {
        restart_interval: Some(20),
        point_transform: 2,
        predictor: 4,
        ..stream(2, 10)
    };
    let dng = RawDng::new(Order::Little, &samples, WIDTH, Cut::Strips(10), &jpeg, 0);
    assert_eq!(sound(&dng.build()), samples);
}

#[test]
fn the_depth_is_the_streams_and_not_bits_per_sample() {
    let (samples, mut dng) = tiled();
    dng.bits = 16;
    let bytes = dng.build();
    let mosaic = read(&bytes);
    assert_eq!(mosaic.bit_depth(), 14);
    let file = CameraFile::from_bytes(&bytes).unwrap();
    let settings = file.metadata().camera_settings();
    assert_eq!(settings.raw_bit_depth(), Some(16));
    // The largest of tiles that differ.
    let jpeg = LosslessJpeg {
        precision: 15,
        ..stream(2, 4)
    };
    let piece = &samples_of_pieces(&samples, WIDTH, TILES, 0)[2];
    dng.pieces[2] = stream_of(&jpeg, piece).encode(piece);
    let mosaic = read(&dng.build());
    assert_eq!(mosaic.bit_depth(), 15);
    assert_eq!(mosaic.samples().as_u16(), Some(&samples[..]));
}

#[test]
fn files_before_version_1_1_have_the_difference_after_every_code() {
    // Differences of 16 bits, which T.81 has no room for.
    let samples: Vec<u16> = (0..200)
        .map(|at| [0, u16::MAX, 5, 40_000, 7_000][at % 5])
        .collect();
    let jpeg = LosslessJpeg {
        precision: 16,
        sixteen_bits: true,
        ..stream(2, 4)
    };
    let mut dng = RawDng::new(Order::Little, &samples, WIDTH, TILES, &jpeg, 0);
    for (version, old) in [
        ([1, 0, 0, 0], true),
        ([1, 0, 9, 9], true),
        ([1, 1, 0, 0], false),
    ] {
        dng.version = version;
        let mosaic = read(&dng.build());
        let given = mosaic.samples().as_u16().unwrap();
        assert_eq!(given == samples, old, "{version:?}");
    }
}

#[test]
fn the_table_turns_each_stored_number_into_its_sample() {
    // Stored numbers of 8 bits, and a table of 200 entries: a number past it is
    // the last.
    let stored: Vec<u16> = (0..200).map(|at| at * 7 % 256).collect();
    let table: Vec<u16> = (0..200).map(|entry| entry * 20 + 3).collect();
    let jpeg = LosslessJpeg {
        precision: 8,
        ..stream(2, 4)
    };
    let mut dng = RawDng::new(Order::Big, &stored, WIDTH, TILES, &jpeg, 255);
    dng.table = Some(table.clone());
    let expected: Vec<u16> = stored
        .iter()
        .map(|&stored| table[usize::from(stored).min(199)])
        .collect();
    let bytes = dng.build();
    assert_eq!(sound(&bytes), expected);
    // 3,983 takes 12 bits.
    assert_eq!(read(&bytes).bit_depth(), 12);
    // A sample that is not there stays zero, where the table has 3 for zero.
    dng.pieces[0].clear();
    let mosaic = read(&dng.build());
    assert_eq!(mosaic.samples().as_u16().unwrap()[0], 0);
    assert_eq!(mosaic.damage().unwrap().missing_samples(), 48);
}

/// LinearizationTable.
const TABLE: u16 = 0xC618;

#[test]
fn a_table_that_cannot_be_read_gives_no_samples() {
    let (_, dng) = tiled();
    let error = (
        ErrorKind::Malformed,
        "the raw data's linearization table is no list of 16-bit numbers".to_owned(),
    );
    let given = |add: fn(&mut TiffBuilder, IfdId)| refused(&dng.build_with(add));
    let of_bytes = given(|builder, ifd| {
        builder.byte(ifd, TABLE, &[1, 2, 3]);
    });
    assert_eq!(of_bytes, error);
    let too_large = given(|builder, ifd| {
        builder.long(ifd, TABLE, &[1, 65_536]);
    });
    assert_eq!(too_large, error);
    // One that would lie past the end of the file.
    let outside = given(|builder, ifd| {
        builder.raw(ifd, TABLE, 3, 100, RawValue::Offset(0xFFFF_0000));
    });
    assert_eq!(outside, error);
    // One over the cap on a value.
    let mut long = dng.clone();
    long.table = Some(vec![5; 100]);
    let limits = Limits::default().with_max_value_bytes(199);
    let bytes = long.build();
    let file = Options::new().with_limits(limits).from_bytes(&bytes);
    let error = file.unwrap().read_raw_image().unwrap_err();
    assert_eq!(error.kind(), ErrorKind::LimitExceeded);
}

#[test]
fn the_pattern_starts_at_the_corner_of_the_active_area() {
    let (_, mut dng) = tiled();
    // Each area's top, left, bottom and right, and the pattern of the grid.
    for (area, pattern) in [
        ([0, 0, 10, 20], "RGGB"),
        ([2, 4, 10, 20], "RGGB"),
        ([0, 1, 10, 20], "GRBG"),
        ([1, 0, 10, 20], "GBRG"),
        ([3, 5, 9, 18], "BGGR"),
    ] {
        dng.active_area = Some(area);
        assert_eq!(
            read(&dng.build()).pattern().to_string(),
            pattern,
            "{area:?}"
        );
    }
    // Three rows of two colors, and an area one row and one column in: its
    // first place is the grid's last but one row down and one to the right.
    dng.pattern = ([3, 2], vec![0, 1, 2, 3, 4, 5]);
    dng.active_area = Some([1, 1, 10, 20]);
    let mosaic = read(&dng.build());
    dng.active_area = None;
    let from_corner = read(&dng.build());
    for (x, y) in [(0, 0), (1, 0), (0, 1), (1, 1), (0, 2), (5, 7)] {
        let expected = from_corner.pattern().color_at(x, y);
        assert_eq!(mosaic.pattern().color_at(x + 1, y + 1), expected);
    }
}

#[test]
fn an_active_area_that_cannot_be_used_leaves_no_pattern() {
    let (_, mut dng) = tiled();
    let error = (
        ErrorKind::Malformed,
        "the raw data's active area, where its color filter pattern starts, \
         does not lie inside it"
            .to_owned(),
    );
    for area in [[0, 0, 11, 20], [4, 4, 4, 20], [5, 0, 4, 20]] {
        dng.active_area = Some(area);
        assert_eq!(refused(&dng.build()), error, "{area:?}");
    }
    dng.active_area = None;
    let outside = dng.build_with(|builder, ifd| {
        builder.raw(ifd, 0xC68D, 4, 4, RawValue::Offset(0xFFFF_0000));
    });
    assert_eq!(refused(&outside), error, "past the end of the file");
}

#[test]
fn a_piece_that_ends_early_keeps_the_samples_before() {
    // The last of the first row of tiles, of which the image has 4 columns.
    let (samples, whole) = tiled();
    let piece = &samples_of_pieces(&samples, WIDTH, TILES, 0)[2];
    let jpeg = stream_of(&stream(2, 4), piece);
    let headers = jpeg.headers().len();
    for (cut, held) in jpeg.samples_in(piece).into_iter().enumerate() {
        let mut dng = whole.clone();
        dng.pieces[2].truncate(headers + cut);
        let mosaic = read(&dng.build());
        let mut expected = samples.clone();
        let mut missing = 0;
        for at in held..piece.len() {
            let (x, y) = (16 + at % 8, at / 8);
            if x < 20 {
                expected[y * 20 + x] = 0;
                missing += 1;
            }
        }
        assert_eq!(
            mosaic.samples().as_u16(),
            Some(&expected[..]),
            "{cut} bytes"
        );
        let found = mosaic.damage();
        assert_eq!(
            found.map(RawDamage::missing_samples),
            (missing > 0).then_some(missing),
            "{cut} bytes"
        );
        if let Some(found) = found {
            let start = dng.offset_of(2) + headers as u64;
            let (offset, end) = (found.offset().unwrap(), start + cut as u64);
            // At the code that is cut: less than 5 bytes, each of which can have
            // a zero after it.
            assert!((start..=end).contains(&offset) && end - offset <= 8);
        }
    }
}

#[test]
fn a_piece_whose_headers_do_not_hold_together_costs_its_own_samples() {
    let (samples, whole) = tiled();
    let mut expected = samples.clone();
    for row in expected.chunks_mut(20).take(6) {
        row[8..16].fill(0);
    }
    let first = 2 + 10 + 2 * 3;
    for (what, len, at) in [("no bytes", 0, 0), ("no codes", first, first)] {
        let mut dng = whole.clone();
        dng.pieces[1].truncate(len);
        let mosaic = read(&dng.build());
        assert_eq!(mosaic.samples().as_u16(), Some(&expected[..]), "{what}");
        let offset = dng.offset_of(1) + at as u64;
        assert_eq!(mosaic.damage(), damage(0, 48, offset).as_ref(), "{what}");
        assert_eq!(mosaic.bit_depth(), 14, "{what}");
    }
    // An image of nothing but such pieces has the directory's depth.
    let mut dng = whole.clone();
    dng.bits = 12;
    for piece in &mut dng.pieces {
        piece[0] = 0;
    }
    let mosaic = read(&dng.build());
    assert_eq!(mosaic.bit_depth(), 12);
    assert_eq!(mosaic.damage().unwrap().missing_samples(), 200);
}

#[test]
fn a_sample_above_the_streams_precision_is_limited() {
    let (mut samples, _) = tiled();
    let sound = samples.clone();
    samples[45] = 16_384;
    samples[47] = u16::MAX;
    let jpeg = stream(2, 4);
    // What is past the image is above it too, and no damage.
    let mut dng = RawDng::new(Order::Little, &samples, WIDTH, TILES, &jpeg, 60_000);
    let mut expected = sound;
    expected[45] = 16_383;
    expected[47] = 16_383;
    let mosaic = read(&dng.build());
    assert_eq!(mosaic.samples().as_u16(), Some(&expected[..]));
    let found = mosaic.damage().unwrap();
    assert_eq!(
        (found.out_of_range_samples(), found.missing_samples()),
        (2, 0)
    );
    // The code of the first: that of place 21 of the first tile starts in the
    // byte in which the 21 before it end.
    let piece = &samples_of_pieces(&samples, WIDTH, TILES, 0)[0];
    let jpeg = stream_of(&jpeg, piece);
    let ends = jpeg.samples_in(piece).iter().position(|&held| held >= 21);
    let at = found.offset().unwrap() - dng.offset_of(0) - jpeg.headers().len() as u64;
    let ends = ends.unwrap() as u64;
    assert!(at <= ends && at + 2 >= ends, "byte {at}, not {ends}");
    // Limited before the table is asked.
    dng.table = Some((0..100).collect());
    let mosaic = read(&dng.build());
    assert_eq!(mosaic.samples().as_u16().unwrap()[45], 99);
    assert_eq!(mosaic.damage().unwrap().out_of_range_samples(), 2);
}

#[test]
fn pieces_that_contradict_the_image_are_malformed() {
    let (samples, dng) = tiled();
    let malformed = |bytes: &[u8], text: &str| {
        assert_eq!(refused(bytes), (ErrorKind::Malformed, text.to_owned()));
    };
    // One row less than the tile's, and one more.
    for rows in [5, 7] {
        let mut other = dng.clone();
        let piece = &samples_of_pieces(&samples, WIDTH, Cut::Tiles(8, rows), 0)[0];
        other.pieces[3] = stream_of(&stream(2, 4), piece).encode(piece);
        malformed(
            &other.build(),
            "a JPEG of the raw data holds another number of samples than its strip or tile",
        );
    }
    let count = "the raw data has not as many strips or tiles as its width and height take";
    let longer = dng.build_with(replace(0x0101, |builder, ifd| {
        builder.long(ifd, 0x0101, &[13]);
    }));
    malformed(&longer, count);
    let mut fewer = dng.clone();
    fewer.pieces.pop();
    malformed(&fewer.build(), count);
    let no_size = "the raw data has strips or tiles of no size";
    malformed(
        &dng.build_with(replace(0x0142, |builder, ifd| {
            builder.long(ifd, 0x0142, &[0]);
        })),
        no_size,
    );
    malformed(&dng.build_with(replace(0x0143, |_, _| {})), no_size);
    let strips = RawDng::new(
        Order::Little,
        &samples,
        WIDTH,
        Cut::Strips(10),
        &stream(2, 10),
        0,
    );
    malformed(
        &strips.build_with(replace(0x0116, |builder, ifd| {
            builder.long(ifd, 0x0116, &[0]);
        })),
        no_size,
    );
}

#[test]
fn tiles_that_overlap_and_add_up_to_more_than_the_file_are_malformed() {
    let (_, dng) = tiled();
    let len = dng.build().len() as u32;
    let bytes = dng.build_with(|builder, ifd| {
        builder.remove(ifd, 0x0144).remove(ifd, 0x0145);
        builder
            .long(ifd, 0x0144, &[0; 6])
            .long(ifd, 0x0145, &[len / 5; 6]);
    });
    let error = "the parts of the raw data overlap: they take more bytes than the file has";
    assert_eq!(refused(&bytes), (ErrorKind::Malformed, error.to_owned()));
}

#[test]
fn an_image_larger_than_its_data_or_the_cap_takes_no_memory() {
    let (_, dng) = tiled();
    // Tiles as large as the image keep their number.
    let huge = dng.build_with(|builder, ifd| {
        for tag in [0x0100, 0x0101, 0x0142, 0x0143] {
            builder.remove(ifd, tag);
        }
        builder
            .long(ifd, 0x0100, &[300_000])
            .long(ifd, 0x0101, &[200_000])
            .long(ifd, 0x0142, &[100_000])
            .long(ifd, 0x0143, &[100_000]);
    });
    let error = (
        ErrorKind::Malformed,
        "the raw data is too short for its width and height".to_owned(),
    );
    assert_eq!(refused(&huge), error);
    let bytes = dng.build();
    let read = |cap| {
        let limits = Limits::default().with_max_raw_image_bytes(cap);
        let file = Options::new().with_limits(limits).from_bytes(&bytes);
        file.unwrap().read_raw_image().map_err(|error| error.kind())
    };
    assert!(read(400).is_ok());
    assert_eq!(read(399).unwrap_err(), ErrorKind::LimitExceeded);
}

#[test]
fn another_layout_is_refused_by_its_name() {
    let (samples, dng) = tiled();
    let refusal = |bytes: &[u8]| {
        let (kind, text) = refused(bytes);
        assert_eq!(kind, ErrorKind::Unsupported, "{text}");
        let name = text.strip_prefix("the raw data is ").unwrap();
        let end = ", which this version does not decode";
        name.strip_suffix(end).unwrap().to_owned()
    };
    let short = |tag: u16, values: &'static [u16]| {
        refusal(&dng.build_with(replace(tag, |builder, ifd| {
            builder.short(ifd, tag, values);
        })))
    };
    assert_eq!(short(0x0103, &[1]), "a DNG's uncompressed mosaic");
    assert_eq!(
        short(0x0103, &[34892]),
        "a DNG's, compressed as JPEG with loss"
    );
    assert_eq!(short(0x0103, &[52546]), "a DNG's, compressed as JPEG XL");
    assert_eq!(short(0x0106, &[34892]), "a DNG's linear raw");
    assert_eq!(short(0x0153, &[3]), "a DNG's, in floating-point numbers");
    for bits in [&[7], &[17], &[32]] {
        assert_eq!(
            short(0x0102, bits),
            "a DNG's, of a depth other than 8 to 16 bits"
        );
    }
    let reordered = "a DNG's mosaic in interleaved rows, columns or blocks";
    assert_eq!(short(0xC71F, &[2]), reordered);
    assert_eq!(short(0xCD43, &[2]), reordered);
    assert_eq!(short(0xC71E, &[2, 1]), reordered);
    let unreadable = |tag: u16, typ: u16, count| {
        refusal(&dng.build_with(replace(tag, |builder, ifd| {
            builder.raw(ifd, tag, typ, count, RawValue::Offset(0xFFFF_0000));
        })))
    };
    assert_eq!(unreadable(0xC71E, 4, 2), reordered);
    assert_eq!(unreadable(0xC71F, 4, 2), reordered);
    for layout in [&[2], &[9]] {
        assert_eq!(short(0xC617, layout), "a DNG's mosaic in a staggered grid");
    }
    let unknown = "in a layout raw-files does not know";
    assert_eq!(short(0x0103, &[8]), unknown);
    assert_eq!(short(0x0115, &[2]), unknown);
    assert_eq!(short(0x0153, &[2]), unknown, "numbers with a sign");
    assert_eq!(unreadable(0x0153, 3, 3), unknown);
    assert_eq!(unreadable(0x0115, 4, 2), unknown);
    // Another process than the lossless one, in a tile that is not the first.
    let mut lossy = dng.clone();
    let piece = &samples_of_pieces(&samples, WIDTH, TILES, 0)[4];
    for marker in [0xC0, 0xC1, 0xC7, 0xCB] {
        let jpeg = LosslessJpeg {
            marker,
            ..stream(2, 4)
        };
        lossy.pieces[4] = stream_of(&jpeg, piece).encode(piece);
        assert_eq!(
            refusal(&lossy.build()),
            "a DNG's, in JPEG of another kind than the lossless one with Huffman codes"
        );
    }
    // One that is shorter than a lossless one can be is not malformed for it.
    let mut sparse = lossy.clone();
    let header = LosslessJpeg {
        marker: 0xC1,
        ..stream(1, 8)
    }
    .headers();
    sparse.size = (8 * 4000, 6 * 4000);
    sparse.cut = Cut::Tiles(8 * 4000, 6 * 4000);
    sparse.pieces = vec![header];
    assert!(refusal(&sparse.build()).starts_with("a DNG's, in JPEG of another kind"));
    // The numbers that say the samples are in rows, written out.
    let plain = dng.build_with(|builder, ifd| {
        builder
            .short(ifd, 0x0153, &[1])
            .short(ifd, 0xC617, &[1])
            .long(ifd, 0xC71F, &[1])
            .long(ifd, 0xCD43, &[1])
            .long(ifd, 0xC71E, &[1, 1]);
    });
    assert_eq!(sound(&plain), samples);
    // One sample a pixel, when no tag says how many.
    assert_eq!(sound(&dng.build_with(replace(0x0115, |_, _| {}))), samples);
}
