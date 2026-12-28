// SPDX-License-Identifier: GPL-3.0-or-later

//! The rows of streams that the tests' own writer makes
//! ([`crate::lossless_jpeg`]), which must be those that went in.

use std::io::Cursor;

use super::*;
use crate::lossless_jpeg::{LosslessJpeg as Written, even_codes, uneven_codes};

/// An image of `components` of `precision` bits, 7 places wide and 5 high.
fn written(components: usize, precision: u8) -> Written {
    Written {
        precision,
        width: 7,
        height: 5,
        sampling: vec![0x11; components],
        ..Written::sony_tile()
    }
}

/// `count` samples of `precision` bits that look like noise, with the smallest
/// and the largest among them.
fn noise(count: usize, precision: u8) -> Vec<u16> {
    let largest = u16::MAX >> (16 - precision);
    let mut state = 0x2545_F491_u32;
    (0..count)
        .map(|at| {
            // Marsaglia's xorshift.
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            match at % 11 {
                3 => 0,
                4 => largest,
                _ => (state >> 16) as u16 & largest,
            }
        })
        .collect()
}

/// How many bytes of the file are before the stream.
const BEFORE: usize = 5;

/// What of a stream the tests look at, once `look` has seen its rows. It lies
/// inside a file, after [`BEFORE`] bytes and with more after it.
fn with_rows<T>(
    stream: &[u8],
    highest: HighestCategory,
    look: impl FnOnce(&mut Rows<'_, Cursor<Vec<u8>>>) -> T,
) -> std::result::Result<T, Refusal> {
    let file = [&[0xFF; BEFORE], stream, &[0x55; 40]].concat();
    let mut src = Source::new(Cursor::new(file)).unwrap();
    let strip = Strip {
        offset: BEFORE as u64,
        len: stream.len() as u64,
    };
    // Longer than the rows, and full of what another stream left.
    let mut buffers = Buffers {
        window: vec![0xAA; 9],
        row: vec![0xBBBB; 30],
        above: vec![0xCCCC; 1],
    };
    Rows::read(&mut src, strip, highest, &mut buffers)
        .unwrap()
        .map(|mut rows| look(&mut rows))
}

/// The samples of `stream`, row after row, until they end.
fn read(stream: &[u8]) -> Vec<u16> {
    with_rows(stream, HighestCategory::NoBits, |rows| {
        let mut samples = Vec::new();
        while let Some(row) = rows.next().unwrap() {
            samples.extend_from_slice(row);
        }
        assert_eq!(rows.next().unwrap(), None, "after the last row");
        samples
    })
    .unwrap()
}

#[test]
fn every_predictor_reads_back() {
    for predictor in 1..=7 {
        for components in 1..=4 {
            for precision in [2, 8, 14, 16] {
                let jpeg = Written {
                    predictor,
                    ..written(components, precision)
                };
                let samples = noise(35 * components, precision);
                assert_eq!(
                    read(&jpeg.encode(&samples)),
                    samples,
                    "predictor {predictor}, {components} components of {precision} bits"
                );
            }
        }
    }
}

#[test]
fn an_image_of_one_column_or_one_row_reads_back() {
    for predictor in 1..=7 {
        for (width, height) in [(1, 9), (9, 1), (1, 1)] {
            let jpeg = Written {
                predictor,
                width,
                height,
                ..written(2, 14)
            };
            let samples = noise(2 * usize::from(width * height), 14);
            assert_eq!(read(&jpeg.encode(&samples)), samples, "{width}x{height}");
        }
    }
}

#[test]
fn the_prediction_starts_again_after_each_restart() {
    // Twenty rows, so that the markers' numbers start again too.
    for predictor in 1..=7 {
        for rows in [1, 2, 3, 20] {
            let jpeg = Written {
                predictor,
                height: 20,
                restart_interval: Some(7 * rows),
                ..written(3, 12)
            };
            let samples = noise(20 * 21, 12);
            let stream = jpeg.encode(&samples);
            let markers = stream
                .windows(2)
                .filter(|two| two[0] == 0xFF && (0xD0..=0xD7).contains(&two[1]))
                .count();
            assert_eq!(markers, usize::from(19 / rows), "every {rows} rows");
            assert_eq!(read(&stream), samples, "{predictor}, every {rows} rows");
        }
    }
}

#[test]
fn the_low_bits_that_were_left_out_are_not_given() {
    for point_transform in [1, 5, 13] {
        let jpeg = Written {
            predictor: 6,
            point_transform,
            ..written(2, 14)
        };
        let samples = noise(70, 14);
        let coded: Vec<u16> = samples.iter().map(|s| s >> point_transform).collect();
        assert_eq!(
            read(&jpeg.encode(&samples)),
            coded,
            "{point_transform} bits"
        );
    }
}

#[test]
fn sixteen_bits_after_the_highest_category_give_its_difference() {
    // Differences of category 16 of both signs: the smallest, -32768, which is
    // the only one T.81 has, and the largest.
    let samples = [
        32768, 0, 65535, 0, 32768, 65535, 0, 1, 40000, 5, 65535, 10, 0, 65535,
    ];
    let jpeg = Written {
        height: 2,
        sixteen_bits: true,
        ..written(1, 16)
    };
    let stream = jpeg.encode(&samples);
    let highest = HighestCategory::SixteenBits;
    let given = with_rows(&stream, highest, |rows| {
        assert_eq!(rows.next().unwrap(), Some(&samples[..7]));
        assert_eq!(rows.next().unwrap(), Some(&samples[7..]));
    });
    assert_eq!(given, Ok(()));
    // Without them, the samples after the first such code are lost.
    assert_ne!(read(&stream), samples);
}

#[test]
fn a_stream_that_ends_early_gives_the_samples_before() {
    let jpeg = Written {
        predictor: 5,
        ..written(2, 14)
    };
    let samples = noise(70, 14);
    let whole = jpeg.encode(&samples);
    let headers = jpeg.headers().len();
    for (cut, held) in jpeg.samples_in(&samples).into_iter().enumerate() {
        let stream = &whole[..headers + cut];
        assert_eq!(read(stream), samples[..held], "{cut} bytes");
    }
}

#[test]
fn a_place_in_a_row_is_found_again() {
    let jpeg = Written {
        codes: vec![uneven_codes(), even_codes()],
        ..written(2, 14)
    };
    let samples = noise(70, 14);
    let stream = jpeg.encode(&samples);
    let mut expected = LosslessJpeg::parse(&stream).unwrap().differences().unwrap();
    let place = |at: usize| (BEFORE + at) as u64;
    let given = with_rows(&stream, HighestCategory::NoBits, |rows| {
        for row in 0..5 {
            assert_eq!(rows.next().unwrap(), Some(&samples[row * 14..][..14]));
            for index in 0..14 {
                assert_eq!(rows.position_in_row(index), place(expected.position()));
                expected.next(index % 2).unwrap();
            }
            assert_eq!(rows.position(), place(expected.position()), "row {row}");
        }
    });
    assert_eq!(given, Ok(()));
}

#[test]
fn a_restart_that_is_not_in_its_place_ends_the_samples() {
    let jpeg = Written {
        restart_interval: Some(14),
        ..written(2, 14)
    };
    let samples = noise(70, 14);
    let stream = jpeg.encode(&samples);
    let at = stream.windows(2).position(|two| two == [0xFF, 0xD0]);
    let at = at.unwrap();
    let with = |marker: &[u8]| [&stream[..at], marker, &stream[at + 2..]].concat();
    for (what, marker) in [
        ("none", &[][..]),
        ("another number", &[0xFF, 0xD1]),
        ("the end of the image", &[0xFF, 0xD9]),
        ("a byte before it", &[0x00, 0xFF, 0xD0]),
    ] {
        let given = read(&with(marker));
        assert_eq!(given, samples[..28], "{what}");
    }
    // Fill bytes before a marker mean nothing.
    for (fill, held) in [(1, 70), (256, 70), (257, 28)] {
        let marker = [vec![0xFF; fill], vec![0xFF, 0xD0]].concat();
        assert_eq!(read(&with(&marker)), samples[..held], "{fill} fill bytes");
    }
}

#[test]
fn a_stream_of_several_pieces_reads_back() {
    // Codes of 16 bits and more of a difference make each row take over 5 KiB,
    // so that it ends in the third piece.
    let codes: Vec<(u8, u8)> = (0..=16).map(|category| (16, category)).collect();
    for restart_interval in [None, Some(800)] {
        let jpeg = Written {
            width: 800,
            height: 350,
            predictor: 7,
            restart_interval,
            codes: vec![codes.clone()],
            ..written(2, 16)
        };
        let samples = noise(2 * 800 * 350, 16);
        let stream = jpeg.encode(&samples);
        assert!(stream.len() as u64 > 2 * PIECE, "{} bytes", stream.len());
        assert!(read(&stream) == samples, "{restart_interval:?}");
        // The places in the file are right in every piece. Without restarts, the
        // differences are read from the stream as a whole.
        if restart_interval.is_none() {
            let mut whole = LosslessJpeg::parse(&stream).unwrap().differences().unwrap();
            let given = with_rows(&stream, HighestCategory::NoBits, |rows| {
                while rows.next().unwrap().is_some() {
                    let place = |at: usize| (BEFORE + at) as u64;
                    assert_eq!(rows.position_in_row(0), place(whole.position()));
                    for at in 0..1600 {
                        whole.next(at % 2).unwrap();
                    }
                    assert_eq!(rows.position(), place(whole.position()));
                }
            });
            assert_eq!(given, Ok(()));
        }
    }
}

#[test]
fn a_row_after_a_restart_starts_after_the_marker() {
    let jpeg = Written {
        restart_interval: Some(7),
        ..written(2, 14)
    };
    let samples = noise(70, 14);
    let stream = jpeg.encode(&samples);
    let marker = stream.windows(2).position(|two| two == [0xFF, 0xD0]);
    let given = with_rows(&stream, HighestCategory::NoBits, |rows| {
        rows.next().unwrap();
        rows.next().unwrap();
        rows.position_in_row(0)
    });
    assert_eq!(given, Ok((BEFORE + marker.unwrap() + 2) as u64));
}

#[test]
fn nothing_is_read_after_bits_that_are_no_code() {
    // The first component has a code for every bit, and the second only one, for
    // a zero. The third sample of the stream is a one that is no code of its
    // component, and would be one of the first's.
    let jpeg = Written {
        width: 2,
        height: 4,
        codes: vec![vec![(1, 0), (1, 1)], vec![(1, 0)]],
        ..written(2, 14)
    };
    let stream = [jpeg.headers(), vec![0b0100_0000, 0, 0]].concat();
    assert_eq!(read(&stream), [1 << 13]);
}

#[test]
fn a_header_that_gives_no_rows_is_refused() {
    let refusal = |jpeg: Written| {
        let stream = [jpeg.headers(), vec![0; 40]].concat();
        with_rows(&stream, HighestCategory::NoBits, |_| ()).err()
    };
    let sound = || written(2, 14);
    assert_eq!(refusal(sound()), None);
    let broken = Some(Refusal::Broken(0));
    for predictor in [0, 8, 255] {
        let jpeg = Written {
            predictor,
            ..sound()
        };
        assert_eq!(refusal(jpeg), broken, "predictor {predictor}");
    }
    for (point_transform, expected) in [(13, None), (14, broken), (15, broken)] {
        let jpeg = Written {
            point_transform,
            ..sound()
        };
        assert_eq!(refusal(jpeg), expected, "{point_transform} bits left out");
    }
    for (interval, expected) in [(0, None), (6, broken), (7, None), (8, broken), (70, None)] {
        let jpeg = Written {
            restart_interval: Some(interval),
            ..sound()
        };
        assert_eq!(refusal(jpeg), expected, "a restart after {interval} places");
    }
    let no_codes = Written {
        codes: vec![vec![]],
        ..sound()
    };
    assert_eq!(refusal(no_codes), broken);
    // Several samples of a component a place, among several components.
    let several = Written {
        sampling: vec![0x21, 0x11],
        ..sound()
    };
    assert_eq!(refusal(several), Some(Refusal::AnotherKind));
    let one = Written {
        sampling: vec![0x22],
        ..sound()
    };
    assert_eq!(refusal(one), None);
}
