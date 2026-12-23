// SPDX-License-Identifier: GPL-3.0-or-later

//! Packed samples of 12 and 14 bits, read by `CameraFile::read_raw_image`
//! from tiny files built in code ([`support::built_raw`]), whose strips the
//! tests' own packer writes a bit at a time ([`support::packed`]).
//!
//! Every form gives back the samples that went in, at widths that fill its
//! groups and at widths that do not, from one strip or several. What fills
//! the padding is not looked at. A file whose tags or Model are not those of
//! the measured ones is refused, and so are rows that end inside a group.
//! Strips that contradict the picture are malformed.

mod support;

use std::cell::Cell;
use std::io::{Cursor, Read, Seek, SeekFrom};

use raw_files::{CameraFile, ErrorKind, Limits, Mosaic, Options, RawImage};
use support::built_raw::{RawFile, STRIP_BYTE_COUNTS, STRIP_OFFSETS, STRIPS_AT};
use support::packed::{Packed, in_two_fields};
use support::samples::refusals::{
    NIKON_PACKED_12_PADDED, NIKON_PACKED_12_ROWS, NIKON_PACKED_14, PACKED_12,
};
use support::tiff_builder::Order;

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

/// Checks that the raw data of `bytes` is refused as `name`.
fn assert_unsupported(bytes: &[u8], name: &str) {
    let (kind, text, _) = refused(bytes);
    assert_eq!(kind, ErrorKind::Unsupported, "{text}");
    assert_eq!(
        text,
        format!("the raw data is {name}, which this version does not decode")
    );
}

/// `count` samples of `bits` bits that look like noise, with both ends of
/// the scale among them, so that a bit out of its place shows.
fn noise(count: usize, bits: u16) -> Vec<u16> {
    let largest = u16::MAX >> (16 - bits);
    let mut state = 0x2545_F491_u32;
    (0..count)
        .map(|at| match at % 97 {
            5 => 0,
            6 => largest,
            _ => {
                // Marsaglia's xorshift.
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                (state >> 16) as u16 & largest
            }
        })
        .collect()
}

/// Checks that `mosaic` holds `samples`, without printing them all.
fn assert_samples(mosaic: &Mosaic, samples: &[u16], what: &str) {
    let given = mosaic.samples().as_u16().unwrap();
    assert_eq!(given.len(), samples.len(), "{what}");
    let differ = given.iter().zip(samples).position(|(a, b)| a != b);
    assert_eq!(differ, None, "{what}: the first sample that differs");
    assert_eq!(mosaic.damage(), None, "{what}");
}

#[test]
fn every_form_gives_back_its_samples_from_one_strip_or_several() {
    for packed in Packed::ALL {
        // No group of 4 or of 10 samples is filled at the end of a row of 102
        // or 103, and of 2 samples at the end of one of 103.
        for width in [104, 102, 103] {
            if !packed.takes_a_row_of(width) {
                continue;
            }
            let samples = noise(width * 7, packed.bits());
            for rows in [7, 3, 1] {
                let what = format!("{packed:?}, {width} wide, {rows} rows a strip");
                let mosaic = mosaic(&packed.file(&samples, width, rows).build());
                assert_samples(&mosaic, &samples, &what);
                assert_eq!(mosaic.bit_depth(), u32::from(packed.bits()), "{what}");
                assert_eq!(mosaic.pattern().to_string(), "RGGB", "{what}");
            }
        }
    }
}

#[test]
fn a_row_longer_than_one_read_is_whole() {
    // Over 1 MiB a row in every form, and in those whose groups have 4 or 10
    // samples, a last group that is not filled.
    for packed in Packed::ALL {
        let width = if packed == Packed::Words32 {
            700_000
        } else {
            700_002
        };
        let samples = noise(width * 2, packed.bits());
        let mosaic = mosaic(&packed.file(&samples, width, 2).build());
        assert_samples(&mosaic, &samples, &format!("{packed:?}"));
    }
}

/// A reader that counts the reads made of it.
struct Counted<'a>(Cursor<Vec<u8>>, &'a Cell<u32>);

impl Read for Counted<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.1.set(self.1.get() + 1);
        self.0.read(buf)
    }
}

impl Seek for Counted<'_> {
    fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> {
        self.0.seek(to)
    }
}

#[test]
fn many_short_rows_are_read_together() {
    // 1.2 MB of rows of 3 bytes. A read for each would be 400,000.
    let samples = noise(2 * 400_000, 12);
    for packed in [Packed::BigEndianDslr, Packed::Sony12] {
        let reads = Cell::new(0);
        let bytes = Cursor::new(packed.file(&samples, 2, 400_000).build());
        let file = CameraFile::from_reader(Counted(bytes, &reads)).unwrap();
        let Ok(Some(RawImage::Mosaic(mosaic))) = file.read_raw_image() else {
            panic!("{packed:?}: no mosaic");
        };
        assert_samples(&mosaic, &samples, &format!("{packed:?}"));
        assert!(reads.get() < 100, "{packed:?}: {} reads", reads.get());
    }
}

#[test]
fn what_fills_the_padding_is_not_looked_at() {
    let width = 102;
    for (packed, row, padding) in [
        // One byte in each 16, and past the 153 and 179 bytes of samples.
        (Packed::D100, 176, (15..176).step_by(16).collect::<Vec<_>>()),
        (Packed::Uncompressed12Padded, 160, (153..160).collect()),
        (Packed::Uncompressed14, 192, (179..192).collect()),
    ] {
        let samples = noise(width * 3, packed.bits());
        let mut file = packed.file(&samples, width, 3);
        for bytes in file.strips[0].chunks_mut(row) {
            for &at in &padding {
                assert_eq!(bytes[at], 0, "{packed:?}, byte {at}");
                bytes[at] = 0xFF;
            }
        }
        assert_samples(&mosaic(&file.build()), &samples, &format!("{packed:?}"));
    }
}

#[test]
fn a_nikon_file_unlike_the_measured_ones_is_refused_by_its_size() {
    use Order::{Big, Little};
    use Packed::{BigEndianDslr, D100, Uncompressed12, Uncompressed12Padded, Uncompressed14};
    for (packed, order, compression, name) in [
        (BigEndianDslr, Little, 1, PACKED_12),
        (Uncompressed12, Big, 34713, PACKED_12),
        (Uncompressed12Padded, Big, 34713, NIKON_PACKED_12_ROWS),
        (Uncompressed12Padded, Little, 1, NIKON_PACKED_12_ROWS),
        (Uncompressed14, Big, 34713, NIKON_PACKED_14),
        (Uncompressed14, Little, 1, NIKON_PACKED_14),
        (D100, Little, 34713, NIKON_PACKED_12_PADDED),
        (D100, Big, 1, NIKON_PACKED_12_PADDED),
    ] {
        let file = RawFile {
            order,
            compression: Some(compression),
            ..packed.file(&noise(104 * 2, packed.bits()), 104, 2)
        };
        assert_unsupported(&file.build(), name);
    }
}

#[test]
fn a_file_of_no_known_body_is_refused_whatever_its_tags_say() {
    // The scanners' Make and Model start alike in lower case.
    for model in ["COOLPIX", "E5000", "Nikon COOLSCAN", "NIKON", ""] {
        for (packed, name) in [
            (Packed::BigEndianDslr, PACKED_12),
            (Packed::Uncompressed12, PACKED_12),
            (Packed::Uncompressed12Padded, NIKON_PACKED_12_ROWS),
            (Packed::Uncompressed14, NIKON_PACKED_14),
            (Packed::D100, NIKON_PACKED_12_PADDED),
        ] {
            let file = RawFile {
                model,
                ..packed.file(&noise(104 * 2, packed.bits()), 104, 2)
            };
            assert_unsupported(&file.build(), name);
        }
    }
}

#[test]
fn a_compact_camera_and_a_dslr_with_the_same_tags_pack_in_two_orders() {
    // As the P340's file and the D850's do.
    let bytes = [0x12, 0x34, 0x56, 0x12, 0x34, 0x56];
    let file = |model| RawFile {
        model,
        bits: 12,
        compression: Some(34713),
        ..RawFile::nikon(Order::Little, (4, 1), vec![bytes.to_vec()])
    };
    let samples = |model| mosaic(&file(model).build()).into_samples();
    let compact = samples("COOLPIX P340");
    assert_eq!(compact.as_u16(), Some(&[0x123, 0x456, 0x123, 0x456][..]));
    let dslr = samples("NIKON D850");
    assert_eq!(dslr.as_u16(), Some(&[0x412, 0x563, 0x412, 0x563][..]));
}

#[test]
fn a_compact_cameras_file_unlike_the_measured_ones_is_refused_by_its_size() {
    use Order::{Big, Little};
    use Packed::{D100, P340, Uncompressed12Padded, Uncompressed14, Words32};
    for (packed, order, compression, bits, name) in [
        (Words32, Big, 1, 12, PACKED_12),
        (P340, Big, 34713, 12, PACKED_12),
        // Their files say 12 bits.
        (Words32, Little, 1, 14, PACKED_12),
        (P340, Little, 34713, 14, PACKED_12),
        // The other sizes of a DSLR's.
        (
            Uncompressed12Padded,
            Little,
            34713,
            12,
            NIKON_PACKED_12_ROWS,
        ),
        (Uncompressed14, Little, 34713, 12, NIKON_PACKED_14),
        (D100, Big, 34713, 12, NIKON_PACKED_12_PADDED),
    ] {
        let file = RawFile {
            model: "COOLPIX P340",
            order,
            compression: Some(compression),
            bits,
            ..packed.file(&noise(104 * 2, packed.bits()), 104, 2)
        };
        assert_unsupported(&file.build(), name);
    }
}

#[test]
fn what_follows_the_last_row_of_a_compact_cameras_strip_is_not_looked_at() {
    // 1.5 bytes a sample, and then up to a multiple of 4096 bytes: 5 rows of 480
    // leave less than a row of 720 bytes, and 3 leave more than two.
    for (height, tail) in [(5, 496), (3, 1936)] {
        let samples = noise(480 * height, 12);
        let mut file = Packed::Words32.file(&samples, 480, height);
        let rows = file.strips[0].len();
        file.strips[0].resize(rows + tail, 0xA5);
        assert_eq!(file.strips[0].len(), 4096);
        assert_samples(&mosaic(&file.build()), &samples, &format!("{tail} bytes"));

        // One byte more or less, another multiple, and another body.
        for len in [4095, 4097, 8192] {
            let mut other = file.clone();
            other.strips[0].resize(len, 0xA5);
            assert_unsupported(&other.build(), "in a layout raw-files does not know");
        }
        let dslr = RawFile {
            model: "NIKON D700",
            ..file.clone()
        };
        assert_unsupported(&dslr.build(), "in a layout raw-files does not know");
        // No measured file has several strips and a tail.
        let mut two = file.clone();
        let second = two.strips[0].split_off(720);
        two.strips.push(second);
        assert_unsupported(&two.build(), "in a layout raw-files does not know");
    }
}

#[test]
fn two_fields_are_woven_back_into_rows() {
    // Each row differs from every other, so one out of its place shows.
    for (width, height) in [(104, 6), (102, 2)] {
        let samples = noise(width * height, 12);
        for rows in [height, 4, 1] {
            let bytes = in_two_fields(&samples, width, rows).build();
            let what = format!("{width} by {height}, {rows} rows a strip");
            let mosaic = mosaic(&bytes);
            assert_samples(&mosaic, &samples, &what);
            assert_eq!(mosaic.bit_depth(), 12, "{what}");
        }
    }
    // Rows of over 1 MiB, each read in pieces.
    let samples = noise(700_002 * 4, 12);
    let bytes = in_two_fields(&samples, 700_002, 4).build();
    assert_samples(&mosaic(&bytes), &samples, "long rows");
}

#[test]
fn only_the_measured_compact_cameras_have_two_fields() {
    let samples = noise(104 * 4, 12);
    let file = in_two_fields(&samples, 104, 4);
    for model in ["E5400", "E5700", "E8400", "E8800"] {
        let file = RawFile {
            model,
            small_copy_first: Some((2, 2)),
            ..file.clone()
        };
        assert_samples(&mosaic(&file.build()), &samples, model);
    }
    // A body the sources name and no file shows, and tags no file has.
    let unlike = [
        RawFile {
            model: "E5000",
            ..file.clone()
        },
        RawFile {
            order: Order::Big,
            ..file.clone()
        },
        RawFile {
            compression: Some(34713),
            ..file.clone()
        },
        RawFile { bits: 14, ..file },
    ];
    for file in unlike {
        assert_unsupported(&file.build(), PACKED_12);
    }
    let odd = in_two_fields(&noise(104 * 5, 12), 104, 5);
    assert_unsupported(&odd.build(), "two fields of rows for an odd height");
}

#[test]
fn rows_that_end_inside_a_group_are_unsupported() {
    // Two rows of 101 samples take 303 bytes at 1.5 each. 137 samples of 14
    // bits take 239.75 bytes, padded to 240, and 35 groups of 7 take 245.
    for (packed, width, row_pair) in [
        (Packed::BigEndianDslr, 101, 303),
        (Packed::Uncompressed12, 101, 303),
        (Packed::Sony12, 101, 303),
        (Packed::Uncompressed14, 137, 480),
        (Packed::P340, 101, 303),
        // Eight samples take 12 bytes. 12 columns end inside the second group,
        // and one column has no whole byte for its row.
        (Packed::Words32, 12, 36),
        (Packed::Words32, 1, 3),
    ] {
        let file = RawFile {
            size: (width, 2),
            strips: vec![vec![0; row_pair]],
            ..packed.file(&[0; 16], 8, 2)
        };
        let name = "packed samples in rows that end inside a group of them";
        assert_unsupported(&file.build(), name);
    }
}

#[test]
fn a_strip_that_does_not_hold_whole_rows_is_malformed() {
    for packed in Packed::ALL {
        let mut file = packed.file(&noise(104 * 4, packed.bits()), 104, 2);
        // As many bytes as before, one of them in the wrong strip.
        let byte = file.strips[0].pop().unwrap();
        file.strips[1].insert(0, byte);
        // The first strip lies after the second one and the gap of 6 bytes.
        let first = STRIPS_AT + u64::try_from(file.strips[1].len()).unwrap() + 6;
        let (kind, text, offset) = refused(&file.build());
        assert_eq!(kind, ErrorKind::Malformed, "{packed:?}: {text}");
        assert_eq!(offset, Some(first), "{packed:?}");
    }
}

#[test]
fn an_empty_strip_holds_no_row() {
    let samples = noise(104 * 4, 12);
    let mut file = Packed::BigEndianDslr.file(&samples, 104, 2);
    file.strips.insert(1, Vec::new());
    assert_samples(&mosaic(&file.build()), &samples, "an empty strip between");
}

#[test]
fn strips_that_overlap_ask_for_no_more_than_the_file_holds() {
    // 64 strips on the same 40 rows of 156 bytes, 390 KiB of a small file.
    for packed in [Packed::BigEndianDslr, Packed::Uncompressed12] {
        let file = RawFile {
            size: (104, 40 * 64),
            ..packed.file(&noise(104 * 40, 12), 104, 40)
        };
        let bytes = file.build_with(|builder, raw| {
            builder
                .remove(raw, STRIP_OFFSETS)
                .remove(raw, STRIP_BYTE_COUNTS)
                .long(raw, STRIP_OFFSETS, &[2048; 64])
                .long(raw, STRIP_BYTE_COUNTS, &[156 * 40; 64]);
        });
        let (kind, text, _) = refused(&bytes);
        assert_eq!(kind, ErrorKind::Malformed, "{packed:?}: {text}");
    }
}

#[test]
fn the_cap_on_a_raw_image_counts_two_bytes_a_sample() {
    for packed in Packed::ALL {
        let bytes = packed.file(&noise(104 * 2, 12), 104, 2).build();
        for (cap, reads) in [(416, true), (415, false)] {
            let limits = Limits::default().with_max_raw_image_bytes(cap);
            let file = Options::new().with_limits(limits).from_bytes(&bytes);
            match file.unwrap().read_raw_image() {
                Ok(image) => assert!(reads && image.is_some(), "{packed:?}, {cap}"),
                Err(error) => {
                    assert!(!reads, "{packed:?}, {cap}: {error}");
                    assert_eq!(error.kind(), ErrorKind::LimitExceeded, "{packed:?}");
                    assert_eq!(error.offset(), Some(STRIPS_AT), "{packed:?}");
                }
            }
        }
    }
}

#[test]
fn data_of_another_length_is_not_read_as_packed() {
    for packed in Packed::ALL {
        let mut file = packed.file(&noise(104 * 2, packed.bits()), 104, 2);
        let whole = file.strips[0].clone();
        for len in [whole.len() - 1, whole.len() + 1] {
            file.strips[0].resize(len, 0);
            let image = CameraFile::from_bytes(&file.build())
                .unwrap()
                .read_raw_image();
            assert!(image.is_err(), "{packed:?}, {len} bytes");
        }
    }
}
