// SPDX-License-Identifier: GPL-3.0-or-later

//! The raw data of CR2 files, read by `CameraFile::read_raw_image` from tiny files
//! built in code ([`support::cr2`]), whose streams the tests' own writer makes
//! ([`support::lossless_jpeg`]).
//!
//! Images in slices of every kind, in streams of every shape, give back the samples that
//! went in. A second raw frame is read by its own tags. Damage costs only the samples it
//! touches. The header of the stream tells a mosaic from a small raw. Data of another
//! shape is refused by its name, and what contradicts itself is malformed.

mod support;

use std::io::{Read, Seek};

use raw_files::{CameraFile, ErrorKind, Limits, Mosaic, Options, RawDamage, RawImage, Result};
use support::canon::sensor_info;
use support::cr2::{BITS, BORDERS, Cr2File, PATTERN, RAW_SIZE, SLICES, cr2, in_slices, stream};
use support::lossless_jpeg::{LosslessJpeg, even_codes, uneven_codes};
use support::samples::sides;

/// A stream of `components` components of 14 bits, `width` places wide and `height` high,
/// with the two tables of codes that Canon's have.
fn jpeg(components: usize, width: u16, height: u16) -> LosslessJpeg {
    LosslessJpeg {
        precision: BITS,
        width,
        height,
        sampling: vec![0x11; components],
        codes: vec![uneven_codes(), even_codes()],
        ..LosslessJpeg::sony_tile()
    }
}

/// The samples of an image of [`RAW_SIZE`], of 14 bits. They look like noise, and none is
/// zero, so that one that was not decoded shows.
fn noise() -> Vec<u16> {
    let mut state = 0x2545_F491_u32;
    (0..384)
        .map(|_| {
            // Marsaglia's xorshift.
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            ((state >> 16) as u16 & 0x3FFF).max(1)
        })
        .collect()
}

/// A CR2 of `samples`, whose `stream` codes them in two slices of 12 columns.
fn two_slices(samples: &[u16], stream: &LosslessJpeg) -> Cr2File {
    let mut file = cr2();
    file.raw_strips(&[&stream.encode(&in_slices(samples, &[12, 12]))]);
    file
}

fn image(file: &Cr2File) -> Result<Option<RawImage>> {
    CameraFile::from_bytes(&file.bytes())
        .unwrap()
        .read_raw_image()
}

fn read(file: &Cr2File) -> Mosaic {
    match image(file) {
        Ok(Some(RawImage::Mosaic(mosaic))) => mosaic,
        other => panic!("no mosaic: {other:?}"),
    }
}

/// Checks that `file` gives `samples`, with no damage.
fn gives(file: &Cr2File, samples: &[u16], what: &str) {
    let mosaic = read(file);
    assert_eq!(mosaic.damage(), None, "{what}");
    assert!(mosaic.samples().as_u16() == Some(samples), "{what}");
}

/// Checks that the raw data of `file` is malformed, as `text` says.
fn malformed(file: &Cr2File, text: &str) {
    let (kind, given, _) = refused(file);
    assert_eq!((kind, &given[..]), (ErrorKind::Malformed, text));
}

/// The kind and the text of the error of reading the raw data of `file`, without the
/// offset, and the offset.
fn refused(file: &Cr2File) -> (ErrorKind, String, Option<u64>) {
    let bytes = file.bytes();
    let opened = CameraFile::from_bytes(&bytes).unwrap();
    assert_eq!(opened.raw_frames().len(), 1);
    let error = opened.read_raw_image().expect_err("no image");
    let text = error.to_string();
    let text = text.split(" at byte ").next().unwrap();
    (error.kind(), text.to_owned(), error.offset())
}

/// Checks that the raw data of `file` is refused as `name`.
fn refused_as(file: &Cr2File, name: &str) {
    let text = format!("the raw data is {name}, which this version does not decode");
    assert_eq!(refused(file), (ErrorKind::Unsupported, text, None));
}

/// A stream of 24 by 16 places of `sampling`, of `bits` bits, with samples of zero.
fn of_shape(sampling: &[u8], bits: u8) -> Vec<u8> {
    let (width, height) = RAW_SIZE;
    let jpeg = LosslessJpeg {
        precision: bits,
        width,
        height,
        sampling: sampling.to_vec(),
        ..LosslessJpeg::sony_tile()
    };
    jpeg.headers()
}

#[test]
fn a_stream_of_another_shape_is_refused_by_its_name() {
    let shapes: [(&[u8], u8, &str); 9] = [
        (&[0x11], 14, "14 bits with components sampled 1x1"),
        (&[0x11; 2], 10, "10 bits with components sampled 1x1, 1x1"),
        (&[0x11; 2], 15, "15 bits with components sampled 1x1, 1x1"),
        (
            &[0x11; 4],
            12,
            "12 bits with components sampled 1x1, 1x1, 1x1, 1x1",
        ),
        (
            &[0x11; 3],
            15,
            "15 bits with components sampled 1x1, 1x1, 1x1",
        ),
        (
            &[0x21, 0x11, 0x11],
            14,
            "14 bits with components sampled 2x1, 1x1, 1x1",
        ),
        (
            &[0x12, 0x11, 0x11],
            15,
            "15 bits with components sampled 1x2, 1x1, 1x1",
        ),
        (
            &[0x21, 0x21, 0x11],
            15,
            "15 bits with components sampled 2x1, 2x1, 1x1",
        ),
        (
            &[0x21, 0x11],
            14,
            "14 bits with components sampled 2x1, 1x1",
        ),
    ];
    for (sampling, bits, name) in shapes {
        let mut file = cr2();
        file.raw_strips(&[&of_shape(sampling, bits)]);
        refused_as(&file, &format!("a CR2's, in lossless JPEG of {name}"));
    }
}

#[test]
fn a_small_raw_is_refused_as_one() {
    for first in [0x21, 0x22] {
        let mut file = cr2();
        file.raw_strips(&[&of_shape(&[first, 0x11, 0x11], 15)]);
        refused_as(&file, "a CR2's small raw, in lossless JPEG");
    }
}

#[test]
fn a_jpeg_of_another_kind_is_refused_by_its_name() {
    // A baseline frame, and a lossless one with arithmetic codes.
    for marker in [0xC0, 0xCB] {
        let mut bytes = stream(RAW_SIZE, BITS);
        let header = bytes.windows(2).position(|at| at == [0xFF, 0xC3]).unwrap();
        bytes[header + 1] = marker;
        refused_as(
            cr2().raw_strips(&[&bytes]),
            "a CR2's, in JPEG of another kind than the lossless one with Huffman codes",
        );
    }
}

#[test]
fn headers_that_do_not_hold_together_are_malformed() {
    let sound = stream(RAW_SIZE, BITS);
    let scan = sound.windows(2).position(|at| at == [0xFF, 0xDA]).unwrap();
    // No JPEG, one that ends before its scan, and no data.
    for (bytes, at) in [
        (vec![0; 64], 0),
        (sound[..scan].to_vec(), scan),
        (vec![], 0),
    ] {
        let mut file = cr2();
        file.raw_strips(&[&bytes]);
        let (kind, text, offset) = refused(&file);
        assert_eq!(kind, ErrorKind::Malformed);
        assert_eq!(
            text,
            "the headers of the raw data's JPEG do not hold together"
        );
        let strip = file.build().blob_offset(file.pictures[3]);
        assert_eq!(offset, Some(strip + at as u64));
    }
}

#[test]
fn raw_data_in_several_strips_is_refused() {
    let sound = stream(RAW_SIZE, BITS);
    let (first, second) = sound.split_at(sound.len() / 2);
    refused_as(
        cr2().raw_strips(&[first, second]),
        "in a layout raw-files does not know",
    );
}

#[test]
fn a_mosaic_is_given_with_what_the_file_says_of_it() {
    let samples = noise();
    let mosaic = read(&two_slices(&samples, &jpeg(2, 12, 16)));
    assert_eq!(mosaic.samples().as_u16(), Some(&samples[..]));
    assert_eq!(mosaic.size(), support::size_of(RAW_SIZE));
    assert_eq!(mosaic.bit_depth(), 14);
    assert_eq!(mosaic.pattern().to_string(), "RGGB");
    let [left, top, right, bottom] = BORDERS.map(u32::from);
    let crop = [left, top, right + 1 - left, bottom + 1 - top];
    assert_eq!(mosaic.default_crop().map(sides), Some(crop));
    assert_eq!(mosaic.active_area(), None);
    assert_eq!(mosaic.damage(), None);
}

#[test]
fn a_mosaic_of_12_bits_has_that_depth() {
    let samples: Vec<u16> = noise().iter().map(|sample| sample >> 2).collect();
    let stream = LosslessJpeg {
        precision: 12,
        ..jpeg(2, 12, 16)
    };
    let mosaic = read(&two_slices(&samples, &stream));
    assert_eq!(mosaic.bit_depth(), 12);
    assert_eq!(mosaic.samples().as_u16(), Some(&samples[..]));
}

#[test]
fn a_stream_of_any_shape_fills_the_slices_in_order() {
    let samples = noise();
    // The list in the file, and the slices that it means.
    let lists: [(Option<[u16; 3]>, &[usize]); 9] = [
        (None, &[24]),
        (Some([0, 0, 24]), &[24]),
        // The width of the one slice is not used. Two public files have it wrong.
        (Some([0, 0, 20]), &[24]),
        (Some([0, 7, 0]), &[24]),
        (Some([1, 12, 12]), &[12, 12]),
        (Some([1, 10, 14]), &[10, 14]),
        (Some([2, 8, 8]), &[8, 8, 8]),
        (Some([2, 11, 2]), &[11, 11, 2]),
        (Some([23, 1, 1]), &[1; 24]),
    ];
    let shapes = [
        jpeg(2, 12, 16),
        jpeg(4, 6, 16),
        // Lines that hold two rows of the image, as on six public files.
        jpeg(2, 24, 8),
        jpeg(4, 12, 8),
        // Lines that end anywhere.
        jpeg(2, 64, 3),
        jpeg(4, 1, 96),
    ];
    for (list, widths) in lists {
        for shape in &shapes {
            let mut file = cr2();
            file.slices(list.as_ref().map(<[u16; 3]>::as_slice))
                .raw_strips(&[&shape.encode(&in_slices(&samples, widths))]);
            let (width, height) = (shape.width, shape.height);
            gives(&file, &samples, &format!("{list:?}, {width} by {height}"));
        }
    }
}

#[test]
fn an_odd_height_is_filled() {
    let samples = &noise()[..24 * 15];
    let mut file = two_slices(samples, &jpeg(4, 6, 15));
    file.sensor_info(Some(&sensor_info((24, 15), BORDERS)));
    gives(&file, samples, "15 rows");
}

#[test]
fn slices_that_do_not_add_up_are_malformed() {
    let samples = noise();
    for list in [
        [1, 12, 11],
        [1, 12, 13],
        [2, 12, 12],
        // Slices of no width, which add up.
        [2, 12, 0],
        [5, 0, 24],
        [65_535, 65_535, 65_535],
    ] {
        let mut file = two_slices(&samples, &jpeg(2, 12, 16));
        file.slices(Some(&list));
        malformed(
            &file,
            "the slices of the raw data do not add up to its width",
        );
        let at = file.build().ifd_offset(file.chain[3]);
        assert_eq!(refused(&file).2, Some(at), "{list:?}");
    }
}

#[test]
fn slices_listed_in_another_form_are_refused() {
    let name = "a CR2's, in slices that it lists in an unknown form";
    let mut file = two_slices(&noise(), &jpeg(2, 12, 16));
    file.slices(Some(&[1, 12]));
    refused_as(&file, name);
    file.slices(Some(&[1, 12, 12, 0]));
    refused_as(&file, name);
    let raw = file.chain[3];
    file.slices(None).tiff.long(raw, SLICES, &[1, 12, 12]);
    refused_as(&file, name);
}

#[test]
fn the_pattern_is_the_one_that_canons_number_names() {
    let mut file = two_slices(&noise(), &jpeg(2, 12, 16));
    let raw = file.chain[3];
    for (number, pattern) in [(1, "RGGB"), (3, "GBRG")] {
        file.tiff.remove(raw, PATTERN).long(raw, PATTERN, &[number]);
        assert_eq!(read(&file).pattern().to_string(), pattern);
    }
    for number in [0, 2, 4, u32::MAX] {
        file.tiff.remove(raw, PATTERN).long(raw, PATTERN, &[number]);
        let text = format!(
            "the raw data's color filter pattern is Canon's number {number}, which this \
             version does not read"
        );
        assert_eq!(refused(&file), (ErrorKind::Unsupported, text, None));
    }
    // Not one LONG.
    for numbers in [&[1][..], &[1, 0]] {
        file.tiff.remove(raw, PATTERN).short(raw, PATTERN, numbers);
        let text = "the raw data records no color filter pattern that raw-files reads";
        let expected = (ErrorKind::Unsupported, text.to_owned(), None);
        assert_eq!(refused(&file), expected);
    }
}

#[test]
fn a_stream_of_another_form_is_refused() {
    let samples: Vec<u16> = noise().iter().map(|sample| sample & !1).collect();
    let sound = jpeg(2, 12, 16);
    let others = [
        LosslessJpeg {
            predictor: 2,
            ..sound.clone()
        },
        LosslessJpeg {
            point_transform: 1,
            ..sound.clone()
        },
        LosslessJpeg {
            restart_interval: Some(12),
            ..sound
        },
    ];
    for stream in others {
        refused_as(
            &two_slices(&samples, &stream),
            "a CR2's, in lossless JPEG of another form than the known one",
        );
    }
}

#[test]
fn a_stream_without_one_of_its_tables_is_malformed() {
    let mut bytes = stream(RAW_SIZE, BITS);
    let mut tables = (0..bytes.len() - 1).filter(|&at| bytes[at..at + 2] == [0xFF, 0xC4]);
    let second = tables.nth(1).unwrap();
    // The second table takes the place of the first, and the scan names both.
    assert_eq!(bytes[second + 4], 1);
    bytes[second + 4] = 0;
    malformed(
        cr2().raw_strips(&[&bytes]),
        "the headers of the raw data's JPEG do not hold together",
    );
}

#[test]
fn another_count_of_samples_than_the_image_is_malformed() {
    let noise = [noise(), noise()].concat();
    for (width, height) in [(12, 15), (12, 17), (11, 16), (24, 16)] {
        let stream = jpeg(2, width, height);
        let count = usize::from(width) * 2 * usize::from(height);
        malformed(
            cr2().raw_strips(&[&stream.encode(&noise[..count])]),
            "the JPEG of the raw data holds another number of samples than the image",
        );
    }
}

#[test]
fn data_too_short_for_a_bit_a_sample_is_malformed() {
    let mut file = cr2();
    file.sensor_info(Some(&sensor_info((4000, 3000), BORDERS)))
        .slices(None)
        .raw_strips(&[&jpeg(2, 2000, 3000).headers()]);
    malformed(&file, "the raw data is too short for its width and height");
}

#[test]
fn the_cap_on_raw_images_holds() {
    let bytes = two_slices(&noise(), &jpeg(2, 12, 16)).bytes();
    let under = |cap| {
        let limits = Limits::default().with_max_raw_image_bytes(cap);
        let file = Options::new().with_limits(limits).from_bytes(&bytes);
        file.unwrap().read_raw_image()
    };
    assert!(under(768).is_ok());
    assert_eq!(under(767).unwrap_err().kind(), ErrorKind::LimitExceeded);
}

#[test]
fn a_stream_cut_anywhere_costs_the_samples_after_the_cut() {
    let samples = noise();
    let stream = jpeg(4, 12, 8);
    let coded = in_slices(&samples, &[12, 12]);
    let whole = stream.encode(&coded);
    let headers = stream.headers().len();
    for (cut, held) in stream.samples_in(&coded).into_iter().enumerate() {
        let mut file = cr2();
        file.raw_strips(&[&whole[..headers + cut]]);
        let mosaic = read(&file);
        let mut expected = samples.clone();
        for at in held..coded.len() {
            // Each slice has 12 columns and 16 rows.
            let (slice, row, column) = (at / 192, at % 192 / 12, at % 12);
            expected[row * 24 + slice * 12 + column] = 0;
        }
        assert!(mosaic.samples().as_u16() == Some(&expected), "{cut} bytes");
        let missing = (coded.len() - held) as u64;
        let found = mosaic.damage();
        assert_eq!(
            found.map(RawDamage::missing_samples),
            (missing > 0).then_some(missing),
            "{cut} bytes"
        );
        if let Some(found) = found {
            assert_eq!(found.out_of_range_samples(), 0);
            let strip = file.build().blob_offset(file.pictures[3]);
            let start = strip + headers as u64;
            let (offset, end) = (found.offset().unwrap(), start + cut as u64);
            // At the code that is cut: less than 5 bytes, each of which can have a zero
            // after it.
            assert!((start..=end).contains(&offset) && end - offset <= 8);
        }
    }
}

#[test]
fn a_sample_above_the_precision_is_limited_to_it_and_counted() {
    let mut samples = noise();
    // Two places of the second slice, in its first row and in the next. Neither starts a
    // row of the stream.
    samples[17] = 0x4000;
    samples[24 + 13] = u16::MAX;
    let stream = jpeg(2, 12, 16);
    let file = two_slices(&samples, &stream);
    let ends = stream.samples_in(&in_slices(&samples, &[12, 12]));
    let mosaic = read(&file);
    samples[17] = 0x3FFF;
    samples[24 + 13] = 0x3FFF;
    assert_eq!(mosaic.samples().as_u16(), Some(&samples[..]));
    let damage = mosaic.damage().unwrap();
    assert_eq!(damage.out_of_range_samples(), 2);
    assert_eq!(damage.missing_samples(), 0);
    // At the code of the first of them, which 197 samples come before.
    let before = ends.iter().position(|&held| held >= 197).unwrap() as u64;
    let strip = file.build().blob_offset(file.pictures[3]);
    let at = damage.offset().unwrap() - strip - stream.headers().len() as u64;
    assert!(at <= before && at + 2 >= before, "byte {at}, not {before}");
}

#[test]
fn a_second_raw_frame_is_decoded_by_its_own_tags() {
    let first = noise();
    // Another image of the same size, in slices of its own.
    let second: Vec<u16> = first.iter().map(|sample| sample / 2).collect();
    let mut file = two_slices(&first, &jpeg(2, 12, 16));
    let raw = file.second_raw(Some(RAW_SIZE));
    file.strip_of(raw, &jpeg(4, 6, 16).encode(&in_slices(&second, &[10, 14])));
    file.tiff
        .remove(raw, SLICES)
        .short(raw, SLICES, &[1, 10, 14])
        .remove(raw, PATTERN)
        .long(raw, PATTERN, &[3]);
    let bytes = file.bytes();
    let opened = CameraFile::from_bytes(&bytes).unwrap();
    let mosaics = [0, 1].map(|at| mosaic_of(&opened, at));
    assert_eq!(mosaics[0].samples().as_u16(), Some(&first[..]));
    assert_eq!(mosaics[0].pattern().to_string(), "RGGB");
    assert_eq!(mosaics[1].samples().as_u16(), Some(&second[..]));
    assert_eq!(mosaics[1].pattern().to_string(), "GBRG");
    assert_eq!(mosaics[1].size(), support::size_of(RAW_SIZE));
    // The picture's place is that of the sensor, for an image of the sensor's size.
    assert!(mosaics[0].default_crop().is_some());
    assert_eq!(mosaics[1].default_crop(), mosaics[0].default_crop());
    // The raw image is the first.
    let image = opened.read_raw_image().unwrap();
    assert_eq!(image, Some(RawImage::Mosaic(mosaics[0].clone())));
}

#[test]
fn a_second_raw_frame_of_another_size_has_no_crop() {
    // Large enough for the crop of the first, and with a DNG's tags of one.
    let size = (32, 20);
    let samples: Vec<u16> = (0..640).collect();
    let mut file = two_slices(&noise(), &jpeg(2, 12, 16));
    let raw = file.second_raw(Some(size));
    file.strip_of(
        raw,
        &jpeg(2, 16, 20).encode(&in_slices(&samples, &[16, 16])),
    );
    file.tiff
        .remove(raw, SLICES)
        .short(raw, SLICES, &[1, 16, 16])
        .long(raw, 0xC61F, &[2, 2])
        .long(raw, 0xC620, &[8, 8]);
    let bytes = file.bytes();
    let opened = CameraFile::from_bytes(&bytes).unwrap();
    let mosaic = mosaic_of(&opened, 1);
    assert_eq!(mosaic.size(), support::size_of(size));
    assert_eq!(mosaic.samples().as_u16(), Some(&samples[..]));
    assert_eq!(mosaic.default_crop(), None);
}

#[test]
fn damage_to_the_second_raw_frame_costs_the_first_nothing() {
    let samples = noise();
    let mut file = two_slices(&samples, &jpeg(2, 12, 16));
    let raw = file.second_raw(Some(RAW_SIZE));
    file.strip_of(raw, &[0; 64]);
    let bytes = file.bytes();
    let opened = CameraFile::from_bytes(&bytes).unwrap();
    let error = opened.read_raw_frame(&opened.raw_frames()[1]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Malformed);
    gives(&file, &samples, "the first frame");
}

/// The mosaic of the raw frame at `at` in the list of `file`.
fn mosaic_of(file: &CameraFile<impl Read + Seek>, at: usize) -> Mosaic {
    match file.read_raw_frame(&file.raw_frames()[at]) {
        Ok(RawImage::Mosaic(mosaic)) => mosaic,
        other => panic!("no mosaic: {other:?}"),
    }
}
