// SPDX-License-Identifier: GPL-3.0-or-later

//! The reader against streams that the tests' own writer makes
//! ([`crate::lossless_jpeg`]), whose samples it must give back, and against
//! headers that do not hold together.

use super::*;
use crate::lossless_jpeg::{LosslessJpeg as Written, even_codes, segment, table, uneven_codes};

/// A small image of `components` of `precision` bits.
fn written(components: usize, precision: u8) -> Written {
    Written {
        precision,
        width: 5,
        height: 3,
        sampling: vec![0x11; components],
        ..Written::sony_tile()
    }
}

/// `count` samples of `precision` bits, that differ by every category.
fn samples(count: usize, precision: u8) -> Vec<u16> {
    let largest = u16::MAX >> (16 - precision);
    let mut state = 0x2545_F491_u32;
    (0..count)
        .map(|at| {
            // Marsaglia's xorshift.
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            // Small and large steps in turn.
            let sample = (state >> 16) as u16 & largest;
            if at % 3 == 0 {
                sample
            } else {
                sample >> (at % 16)
            }
        })
        .collect()
}

/// The samples that the differences of `stream` give with predictor 1, as T.81
/// H.1.2.1 has it, until they end.
fn read(stream: &[u8]) -> Vec<u16> {
    let jpeg = LosslessJpeg::parse(stream).unwrap();
    let mut differences = jpeg.differences().unwrap();
    let Header {
        precision, width, ..
    } = jpeg.header;
    let components = jpeg.header.components.len();
    let row = usize::from(width) * components;
    let mut samples: Vec<u16> = Vec::new();
    while samples.len() < row * usize::from(jpeg.header.height) {
        let at = samples.len();
        let prediction = match (at / row, at % row / components) {
            (0, 0) => 1 << (precision - 1),
            (_, 0) => samples[at - row],
            _ => samples[at - components],
        };
        match differences.next(at % components) {
            Some(difference) => samples.push(prediction.wrapping_add(difference)),
            None => break,
        }
    }
    samples
}

#[test]
fn every_precision_and_count_of_components_reads_back() {
    for precision in 2..=16 {
        for components in 1..=4 {
            let samples = samples(15 * components, precision);
            for codes in [uneven_codes(), even_codes()] {
                let jpeg = Written {
                    codes: vec![codes],
                    ..written(components, precision)
                };
                let what = format!("{components} components of {precision} bits");
                assert_eq!(read(&jpeg.encode(&samples)), samples, "{what}");
            }
        }
    }
}

#[test]
fn every_category_reads_back() {
    // Each category's smallest and largest differences, of both signs, and
    // the one of 2^15, which has no bits after its code.
    let mut differences = vec![0, 1 << 15];
    for category in 1..16 {
        for magnitude in [1 << (category - 1), (1_u16 << category) - 1] {
            differences.extend([magnitude, magnitude.wrapping_neg()]);
        }
    }
    let mut last: u16 = 1 << 15;
    let samples: Vec<u16> = differences
        .iter()
        .map(|difference| {
            last = last.wrapping_add(*difference);
            last
        })
        .collect();
    let jpeg = Written {
        width: u16::try_from(samples.len()).unwrap(),
        height: 1,
        ..written(1, 16)
    };
    let stream = jpeg.encode(&samples);
    let parsed = LosslessJpeg::parse(&stream).unwrap();
    let mut read = parsed.differences().unwrap();
    for difference in differences {
        assert_eq!(read.next(0), Some(difference), "{difference:#x}");
    }
    assert_eq!(read.next(0), None);
}

#[test]
fn codes_of_every_length_read_back() {
    // Codes of 9 to 16 bits, some of several of one length, around the length
    // that the table of short codes ends at.
    let lengths = [
        9, 9, 10, 10, 10, 11, 11, 11, 12, 13, 13, 14, 15, 16, 16, 16, 16,
    ];
    let codes: Vec<(u8, u8)> = lengths.into_iter().zip((0..=16).rev()).collect();
    let jpeg = Written {
        codes: vec![codes, vec![(12, 0), (12, 16)], uneven_codes()],
        ..written(1, 16)
    };
    let samples = samples(15, 16);
    assert_eq!(read(&jpeg.encode(&samples)), samples);
    // The bits after the last code of each length are none.
    let one = Written {
        codes: vec![vec![(1, 0), (11, 1), (13, 2)]],
        ..written(1, 14)
    };
    // 1, ten zeros and a one: after the only code of 11 bits. Then two more.
    for (bits, held) in [
        ([0b1000_0000, 0b0001_0000, 0], true),
        ([0b1000_0000, 0b0010_0000, 0], true),
        ([0b1000_0000, 0b0010_1000, 0], false),
        ([0b1111_1111, 0, 0b1111_1110], false),
    ] {
        let stream = [one.headers(), bits.to_vec()].concat();
        let jpeg = LosslessJpeg::parse(&stream).unwrap();
        let given = jpeg.differences().unwrap().next(0);
        assert_eq!(given.is_some(), held, "{bits:x?}");
    }
}

#[test]
fn each_component_has_the_codes_the_scan_names() {
    let jpeg = Written {
        codes: vec![uneven_codes(), even_codes(), uneven_codes()],
        ..written(3, 14)
    };
    let samples = samples(45, 14);
    assert_eq!(read(&jpeg.encode(&samples)), samples);
}

#[test]
fn a_byte_of_ones_is_read_without_the_zero_after_it() {
    // One code of 8 bits before 8 of the difference: 255 is all ones, and
    // 0 all zeros, so that a stuffed zero left in shows at every place.
    for shift in 0..8 {
        let codes = (0..=16).map(|category| (8 + shift, category)).collect();
        let jpeg = Written {
            width: 40,
            height: 1,
            codes: vec![codes],
            ..written(1, 16)
        };
        let samples: Vec<u16> = (0..40)
            .map(|at| if at % 2 == 0 { 32767 } else { 0 })
            .collect();
        let stream = jpeg.encode(&samples);
        let stuffed = jpeg
            .scan(&samples)
            .windows(2)
            .filter(|two| two == &[0xFF, 0])
            .count();
        assert!(stuffed > 10, "{stuffed} stuffed bytes");
        assert_eq!(read(&stream), samples, "{shift}");
    }
}

#[test]
fn the_header_says_what_the_stream_does() {
    let jpeg = Written {
        precision: 16,
        width: 512,
        height: 300,
        sampling: vec![0x22, 0x21, 0x11],
        predictor: 7,
        point_transform: 2,
        restart_interval: Some(512),
        ..Written::sony_tile()
    };
    let stream = jpeg.headers();
    let header = LosslessJpeg::parse(&stream).unwrap().header;
    let components = [(1, (2, 2)), (2, (2, 1)), (3, (1, 1))];
    assert_eq!(
        header,
        Header {
            precision: 16,
            width: 512,
            height: 300,
            components: components
                .map(|(id, sampling)| Component { id, sampling })
                .to_vec(),
            predictor: 7,
            point_transform: 2,
            restart_interval: 512,
        }
    );
}

/// The segments of a small stream, SOI and each segment on its own.
fn segments() -> Vec<Vec<u8>> {
    let scan = [1, 1, 0, 1, 0, 0];
    vec![
        vec![0xFF, SOI],
        segment(SOF3, &[14, 0, 1, 0, 2, 1, 1, 0x11, 0]),
        segment(DHT, &table(0, &uneven_codes())),
        segment(SOS, &scan),
        vec![0, 0, 0xFF, EOI],
    ]
}

#[test]
fn segments_that_say_nothing_of_the_samples_are_passed_over() {
    let plain = read(&segments().concat());
    assert_eq!(plain.len(), 2);
    let comment = segment(0xFE, b"a comment");
    let application = segment(0xE1, &[]);
    // A table that only the other processes use.
    let other = segment(DHT, &table(0x10, &even_codes()));
    let no_restarts = segment(DRI, &[0, 0]);
    for extra in [comment, application, other, no_restarts, vec![0xFF; 3]] {
        for at in 1..=3 {
            let mut segments = segments();
            segments.insert(at, extra.clone());
            assert_eq!(read(&segments.concat()), plain, "{extra:x?} at {at}");
        }
    }
    // A later table takes the place of an earlier one.
    let replaced = segment(DHT, &table(0, &[(1, 5)]));
    for at in 1..3 {
        let mut segments = segments();
        segments.insert(at, replaced.clone());
        assert_eq!(read(&segments.concat()), plain, "at {at}");
    }
    // The tables can come before the frame.
    let mut segments = segments();
    segments.swap(1, 2);
    assert_eq!(read(&segments.concat()), plain);
}

#[test]
fn a_stream_of_another_kind_is_told_from_a_broken_one() {
    let with = |at: usize, bytes: Vec<u8>| {
        let mut segments = segments();
        segments[at] = bytes;
        LosslessJpeg::parse(&segments.concat()).map(|jpeg| jpeg.header)
    };
    let frame = [14, 0, 1, 0, 2, 1, 1, 0x11, 0];
    for marker in (0xC0..=0xCF).filter(|marker| ![SOF3, DHT].contains(marker)) {
        let given = with(1, segment(marker, &frame));
        assert_eq!(given, Err(Refusal::AnotherKind), "{marker:x}");
    }
    let two_frames = [segment(SOF3, &frame), segment(SOF3, &frame)].concat();
    assert_eq!(with(1, two_frames), Err(Refusal::AnotherKind));
    // Another component, and one the frame does not have.
    for scan in [&[1, 2, 0, 1, 0, 0][..], &[2, 1, 0, 2, 0, 1, 0, 0]] {
        assert_eq!(with(3, segment(SOS, scan)), Err(Refusal::AnotherKind));
    }

    // Each at the start of the segment that does not hold together.
    let sof_at = 2;
    for frame in [
        &[14, 0, 1, 0, 2][..],
        &[14, 0, 1, 0, 2, 0],
        &[14, 0, 1, 0, 2, 1, 1, 0x11],
        &[14, 0, 1, 0, 2, 2, 1, 0x11, 0],
        &[14, 0, 1, 0, 2, 1, 1, 0x11, 0, 0],
        &[14, 0, 0, 0, 2, 1, 1, 0x11, 0],
        &[14, 0, 1, 0, 0, 1, 1, 0x11, 0],
        &[1, 0, 1, 0, 2, 1, 1, 0x11, 0],
        &[17, 0, 1, 0, 2, 1, 1, 0x11, 0],
        &[14, 0, 1, 0, 2, 1, 1, 0x01, 0],
        &[14, 0, 1, 0, 2, 1, 1, 0x15, 0],
    ] {
        let given = with(1, segment(SOF3, frame));
        assert_eq!(given, Err(Refusal::Broken(sof_at)), "{frame:x?}");
    }
    let dht_at = sof_at + 13;
    let mut cut = table(0, &uneven_codes());
    cut.pop();
    for tables in [
        cut,
        table(4, &uneven_codes()),
        table(0x20, &uneven_codes()),
        vec![0; 16],
    ] {
        let given = with(2, segment(DHT, &tables));
        assert_eq!(given, Err(Refusal::Broken(dht_at)), "{tables:x?}");
    }
    let sos_at = dht_at + segment(DHT, &table(0, &uneven_codes())).len();
    for scan in [
        &[][..],
        &[1, 1, 0, 1, 0],
        &[2, 1, 0, 1, 0, 0],
        &[1, 1, 0, 1, 0, 0, 0],
        &[1, 1, 0x40, 1, 0, 0],
    ] {
        let given = with(3, segment(SOS, scan));
        assert_eq!(given, Err(Refusal::Broken(sos_at)), "{scan:x?}");
    }
    // No segment where one should be: another byte, a stuffed one, EOI, a
    // length that does not count itself and one past the end.
    for bytes in [
        vec![0x00, 0xFE, 0, 2],
        vec![0xFF, 0x00, 0, 2],
        vec![0xFF, EOI, 0, 2],
        vec![0xFF, 0xD0, 0, 2],
        vec![0xFF, 0xFE, 0, 1],
        vec![0xFF, 0xFE, 0xFF, 0xFF],
        vec![],
    ] {
        let mut segments = segments();
        segments.truncate(1);
        segments.push(bytes.clone());
        let given = LosslessJpeg::parse(&segments.concat()).map(|jpeg| jpeg.header);
        assert_eq!(given, Err(Refusal::Broken(2)), "{bytes:x?}");
    }
    let mut segments = segments();
    segments.remove(1);
    let given = LosslessJpeg::parse(&segments.concat()).map(|jpeg| jpeg.header);
    let sos_at = sos_at - 13;
    assert_eq!(given, Err(Refusal::Broken(sos_at)), "a scan of no frame");
    for start in [&[][..], &[0xFF], &[0xD8, 0xFF]] {
        let given = LosslessJpeg::parse(start).map(|jpeg| jpeg.header);
        assert_eq!(given, Err(Refusal::Broken(0)), "{start:x?}");
    }
}

#[test]
fn a_table_that_gives_no_codes_gives_no_differences() {
    let differences = |tables: Vec<u8>| {
        let mut segments = segments();
        segments[2] = segment(DHT, &tables);
        let stream = segments.concat();
        let jpeg = LosslessJpeg::parse(&stream).unwrap();
        jpeg.differences().is_some()
    };
    assert!(differences(table(0, &uneven_codes())));
    // As many codes as there is room for: T.81 leaves the one of all ones
    // out, and it does no harm.
    assert!(differences(table(0, &[(1, 0), (1, 1)])));
    assert!(!differences(table(0, &[(1, 0), (1, 1), (1, 2)])));
    assert!(!differences(table(0, &[(1, 0), (1, 1), (16, 2)])));
    assert!(!differences(table(0, &[(1, 17)])));
    assert!(!differences(table(0, &[])));
    assert!(!differences(table(1, &uneven_codes())), "another table");
}

#[test]
fn the_differences_end_where_the_coded_samples_do() {
    let jpeg = written(2, 14);
    let samples = samples(30, 14);
    let headers = jpeg.headers();
    let scan = jpeg.scan(&samples);
    let whole = jpeg.samples_in(&samples);
    assert_eq!(whole.last(), Some(&30));
    // Cut by the end of the bytes, by a marker and by a restart marker.
    for cut in 0..=scan.len() {
        for end in [&[][..], &[0xFF, EOI], &[0xFF, 0xD0, 0, 0, 0, 0]] {
            // An `FF` that lost its zero would be another marker's.
            if scan[..cut].last() == Some(&0xFF) && !end.is_empty() {
                continue;
            }
            let stream = [&headers, &scan[..cut], end].concat();
            assert_eq!(
                read(&stream),
                samples[..whole[cut]],
                "{cut} bytes, {end:x?}"
            );
        }
    }
}

#[test]
fn the_position_is_not_in_a_header_that_ends_in_ones() {
    // The last byte of the headers holds the bits left out, 15 of them here, and
    // four that T.81 has at zero. The first code is all zeros.
    let mut segments = segments();
    segments[2] = segment(DHT, &table(0, &even_codes()));
    segments[3] = segment(SOS, &[1, 1, 0, 1, 0, 0xFF]);
    let stream = segments.concat();
    let start = segments[..4].concat().len();
    let mut differences = LosslessJpeg::parse(&stream).unwrap().differences().unwrap();
    assert_eq!(differences.next(0), Some(0));
    assert_eq!(differences.position(), start);
}

#[test]
fn the_position_is_the_byte_of_the_next_bit() {
    // Each sample takes 13 bits: a code of five and eight of its category,
    // all ones for a step up of 255 and all zeros for one down.
    let jpeg = Written {
        width: 200,
        height: 1,
        codes: vec![even_codes()],
        ..written(1, 14)
    };
    let mut last = 1 << 13;
    let samples: Vec<u16> = (0..200)
        .map(|at| {
            last = if at % 4 == 0 || at % 4 == 3 {
                last + 255
            } else {
                last - 255
            };
            last
        })
        .collect();
    let stream = jpeg.encode(&samples);
    let parsed = LosslessJpeg::parse(&stream).unwrap();
    let mut differences = parsed.differences().unwrap();
    let start = jpeg.headers().len();
    let scan = jpeg.scan(&samples);
    assert!(scan.contains(&0xFF), "a stuffed zero to step over");
    for read in 0..200 {
        // The byte that holds bit 13 * read, counted over the stuffed zeros.
        let (mut at, mut data) = (0, 0);
        while data < read * 13 / 8 {
            at += if scan[at] == 0xFF { 2 } else { 1 };
            data += 1;
        }
        assert_eq!(differences.position(), start + at, "after {read}");
        assert!(differences.next(0).is_some());
    }
}
