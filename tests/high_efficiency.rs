// SPDX-License-Identifier: GPL-3.0-or-later

//! Nikon's High Efficiency raw data, read by `CameraFile::read_raw_image` from
//! small streams built in code ([`support::high_efficiency`]).
//!
//! A sound stream gives its samples, in whatever way its values are coded. One of
//! a kind that no file has is refused as `Unsupported`. One whose header does not
//! agree with its file is `Malformed`. Anything wrong after the header is damage on
//! the image.
//!
//! What the samples have to be comes from the formulas of the format notes, or from
//! a script of my own that follows them and is no part of raw-files. The script
//! gives every sample of the public files. The real files are in `tests/nef/raw.rs`.
//!
//! The decoder is compiled with the Cargo feature `jpeg-xs` alone, and so are these
//! tests. What a build without it says is tested in `tests/raw_image.rs`.

#![cfg(feature = "jpeg-xs")]

mod support;

use std::ops::Range;

use raw_files::{CameraFile, ErrorKind, Limits, Mosaic, Options, RawDamage, RawImage};
use support::built_raw::{RawFile, STRIPS_AT};
use support::fixtures::{self, read_fixture};
use support::high_efficiency::{
    BANDS, BANDS_OF_PACKETS, Coding, HighEfficiency, PACKETS, Packet, Precinct, Written,
    state_length,
};
use support::samples::{hash, refusals};
use support::tiff_builder::ORDERS;

/// The smallest size a stream is read for: two precincts.
const SMALL: (u16, u16) = (40, 8);

/// How many bytes the flags of each packet take at that width: no band has more
/// than 32 coefficients, so each has one flag.
const SMALL_FLAGS: [usize; PACKETS] = [1; PACKETS];

/// A wider size, of two slices: 16 precincts and 2.
const WIDE: (u16, u16) = (640, 72);

/// The flags of each band of a component at that width, worked out by hand. The
/// bands of line 0 have 10, 10, 20, 40, 80 and 160 coefficients, those of line 1
/// have 160, and component 2 has lines of 320.
const WIDE_FLAGS: [usize; BANDS] = [
    1, 1, 1, 2, 3, 5, 1, 1, 1, 2, 3, 5, 10, 1, 1, 1, 2, 3, 5, 5, 5, 5, 5, 5, 5,
];

/// The sample of a place whose value before the last step is zero.
const ZERO: u16 = 2734;

/// The files of raw data of `size` stored as `strips`, one in each byte order. The
/// strips start at [`STRIPS_AT`].
fn files(size: (u16, u16), strips: &[Vec<u8>]) -> impl Iterator<Item = Vec<u8>> {
    let size = (u32::from(size.0), u32::from(size.1));
    ORDERS.into_iter().map(move |order| {
        let file = RawFile {
            compression: Some(34713),
            ..RawFile::nikon(order, size, strips.to_vec())
        };
        file.build()
    })
}

/// The mosaic of an image of `size` stored as `strip`, sound or not, which is the
/// same whatever the byte order of the file.
fn read(size: (u16, u16), strip: Vec<u8>) -> Mosaic {
    let [first, second] = files(size, &[strip])
        .map(|bytes| {
            let image = CameraFile::from_bytes(&bytes).unwrap().read_raw_image();
            match image {
                Ok(Some(RawImage::Mosaic(mosaic))) => mosaic,
                other => panic!("no mosaic: {other:?}"),
            }
        })
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    assert_eq!(first, second);
    assert_eq!(
        (first.size().width, first.size().height),
        (u32::from(size.0), u32::from(size.1))
    );
    assert_eq!(first.bit_depth(), 14);
    first
}

/// [`read`] for a stream that is sound.
fn mosaic(size: (u16, u16), strip: Vec<u8>) -> Mosaic {
    let mosaic = read(size, strip);
    assert_eq!(mosaic.damage(), None);
    mosaic
}

/// The samples of `mosaic`.
fn samples(mosaic: &Mosaic) -> &[u16] {
    mosaic.samples().as_u16().unwrap()
}

/// The error of reading the raw data of an image of `size` stored as `strips`:
/// its kind and its text, which ends with the offset if it has one.
fn refused_strips(size: (u16, u16), strips: Vec<Vec<u8>>) -> (ErrorKind, String) {
    let mut seen = None;
    for bytes in files(size, &strips) {
        let error = CameraFile::from_bytes(&bytes)
            .unwrap()
            .read_raw_image()
            .expect_err("no image");
        let refusal = (error.kind(), error.to_string());
        // The stream is the same whatever the byte order of the file.
        assert_eq!(*seen.get_or_insert(refusal.clone()), refusal);
    }
    seen.unwrap()
}

/// [`refused_strips`] for one strip.
fn refused(size: (u16, u16), strip: Vec<u8>) -> (ErrorKind, String) {
    refused_strips(size, vec![strip])
}

/// Checks that `strip` is sound, and that every one of its indices is zero.
fn assert_sound(size: (u16, u16), strip: Vec<u8>, what: &str) {
    let mosaic = mosaic(size, strip);
    assert!(samples(&mosaic).iter().all(|&s| s == ZERO), "{what}");
}

const TOO_SHORT: &str = "the raw data is too short for its width and height";

/// Checks that `strip` is malformed, with `message` at its byte `at`.
fn assert_malformed(size: (u16, u16), strip: Vec<u8>, message: &str, at: usize, what: &str) {
    let text = format!("{message} at byte {}", STRIPS_AT as usize + at);
    assert_eq!(refused(size, strip), (ErrorKind::Malformed, text), "{what}");
}

/// Checks that `strip` gives the samples of `sound`, but for the rows of `lost`.
/// Those are zero and counted as missing, and the damage starts at byte `at` of the
/// strip.
fn assert_all_lost(sound: &Mosaic, strip: Vec<u8>, lost: &[Range<usize>], at: usize, what: &str) {
    let (width, height) = (sound.size().width as usize, sound.size().height as usize);
    let mosaic = read((width as u16, height as u16), strip);
    let mut expected = samples(sound).to_vec();
    for rows in lost {
        expected[rows.start * width..rows.end * width].fill(0);
    }
    let missing = lost.iter().map(|rows| rows.len() * width).sum::<usize>();
    let damage = RawDamage::new(0, missing as u64).unwrap();
    let damage = damage.with_offset(STRIPS_AT + at as u64);
    assert_eq!(mosaic.damage(), Some(&damage), "{what}");
    for (row, (is, was)) in samples(&mosaic)
        .chunks(width)
        .zip(expected.chunks(width))
        .enumerate()
    {
        assert_eq!(is, was, "{what}: row {row}");
    }
}

/// [`assert_all_lost`] for rows that follow one another.
fn assert_lost(sound: &Mosaic, strip: Vec<u8>, lost: Range<usize>, at: usize, what: &str) {
    assert_all_lost(sound, strip, std::slice::from_ref(&lost), at, what);
}

/// [`assert_lost`] for a stream of the smallest size. Either of its two precincts
/// reaches all of its rows, so a fault anywhere leaves nothing.
fn assert_broken(strip: Vec<u8>, at: usize, what: &str) {
    let sound = mosaic(SMALL, small().write().bytes);
    assert_lost(&sound, strip, 0..8, at, what);
}

/// Makes `packet` one in raw mode, whose `counts` bytes of bitplane counts are all
/// zero. So are its indices.
fn make_raw(packet: &mut Packet, counts: usize) {
    packet.raw_mode = true;
    packet.flags = Vec::new();
    packet.counts = vec![0; counts];
}

/// The bytes of bitplane counts that hold four bits for each code group of any
/// packet of the wider size. Packet 0 has the most groups, 81.
const WIDE_RAW_COUNTS: usize = 41;

/// The small stream, sound.
fn small() -> HighEfficiency {
    HighEfficiency::new(SMALL, &Precinct::new(SMALL_FLAGS))
}

/// The bytes that the flags of each packet take at the wider size, where the
/// bands of `flagged` have them.
fn wide_flags(flagged: impl Fn(usize) -> bool) -> [usize; PACKETS] {
    BANDS_OF_PACKETS.map(|(first, last)| {
        let bands = (first..=last).filter(|&band| flagged(band));
        bands
            .map(|band| WIDE_FLAGS[band])
            .sum::<usize>()
            .div_ceil(8)
    })
}

#[test]
fn a_sound_stream_is_followed_to_its_end() {
    let wide = Precinct::new(wide_flags(|_| true));
    let with = |change: fn(&mut Precinct)| {
        let mut precinct = wide.clone();
        change(&mut precinct);
        precinct
    };
    for (what, precinct) in [
        ("as in the files", wide.clone()),
        ("filler", with(|precinct| precinct.filler = 300)),
        (
            "the largest numbers",
            with(|precinct| (precinct.quantization, precinct.refinement) = (31, 24)),
        ),
        (
            "parts of no bytes",
            with(|precinct| {
                for packet in &mut precinct.packets {
                    (packet.counts, packet.data, packet.signs) = (vec![], vec![], vec![]);
                }
            }),
        ),
        (
            "raw mode",
            with(|precinct| {
                for packet in &mut precinct.packets {
                    make_raw(packet, WIDE_RAW_COUNTS);
                }
            }),
        ),
        (
            "raw mode in some packets",
            with(|precinct| {
                for number in [0, 2, 6] {
                    make_raw(&mut precinct.packets[number], WIDE_RAW_COUNTS);
                }
            }),
        ),
    ] {
        assert_sound(
            WIDE,
            HighEfficiency::new(WIDE, &precinct).write().bytes,
            what,
        );
    }
    assert_sound(SMALL, small().write().bytes, "the smallest size");
}

#[test]
fn a_band_has_flags_when_the_first_bit_of_its_mode_says_so() {
    // One band alone has them, or all but one.
    for alone in 0..BANDS {
        for (mode, others) in [(3, 1), (2, 0), (1, 3), (0, 2)] {
            let mut modes = [others; BANDS];
            modes[alone] = mode;
            let mut precinct = Precinct {
                modes,
                ..Precinct::new(wide_flags(|band| modes[band] >= 2))
            };
            // Each group of a band without flags has a code, and a 0 bit is that of a
            // count as predicted. There are 81 groups at the most.
            for packet in &mut precinct.packets {
                packet.counts = vec![0; 11];
            }
            let stream = HighEfficiency::new(WIDE, &precinct);
            assert_sound(
                WIDE,
                stream.write().bytes,
                &format!("band {alone}, mode {mode}"),
            );
        }
    }
}

#[test]
fn a_header_that_differs_in_any_byte_is_unsupported() {
    let sound = small().write().bytes;
    let unknown = refusals::text(refusals::HIGH_EFFICIENCY_HEADER);
    // The first four bytes tell the layout: with others, the data is none of this
    // kind.
    for at in 4..149 {
        for bit in [0x01, 0x80] {
            let mut strip = sound.clone();
            strip[at] ^= bit;
            let what = format!("byte {at}");
            match at {
                42..46 => assert_malformed(
                    SMALL,
                    strip,
                    "the raw data states another length than its strip has",
                    42,
                    &what,
                ),
                50..54 => assert_malformed(
                    SMALL,
                    strip,
                    "the raw data states another size than its directory does",
                    50,
                    &what,
                ),
                _ => assert_eq!(
                    refused(SMALL, strip),
                    (ErrorKind::Unsupported, unknown.clone()),
                    "{what}"
                ),
            }
        }
    }
}

#[test]
fn a_stripped_file_has_no_header_that_is_known() {
    // 64 bytes stand for the raw data: the first four, and zeros.
    for name in [fixtures::Z9_DX, fixtures::Z9_1X1, fixtures::Z9_PINPOINT] {
        let bytes = read_fixture(name);
        let error = CameraFile::from_bytes(&bytes).unwrap().read_raw_image();
        let error = error.expect_err("no image");
        assert_eq!(error.kind(), ErrorKind::Unsupported, "{name}");
        assert_eq!(
            error.to_string(),
            refusals::text(refusals::HIGH_EFFICIENCY_HEADER),
            "{name}"
        );
    }
}

#[test]
fn what_no_file_has_is_unsupported() {
    let precinct = Precinct::new(SMALL_FLAGS);
    for (size, name) in [
        ((44, 8), ", of a width or a height that is no multiple of 8"),
        (
            (40, 12),
            ", of a width or a height that is no multiple of 8",
        ),
        ((32, 8), ", of a width under 40"),
    ] {
        let strip = HighEfficiency::new(size, &precinct).write().bytes;
        let text = refusals::text(&format!("compressed as High Efficiency{name}"));
        assert_eq!(refused(size, strip), (ErrorKind::Unsupported, text));
    }
    let strip = small().write().bytes;
    let text = refusals::text("compressed as High Efficiency in more than one strip");
    assert_eq!(
        refused_strips(SMALL, vec![strip.clone(), strip]),
        (ErrorKind::Unsupported, text)
    );
}

#[test]
fn a_length_one_too_long_or_too_short_is_found() {
    let Written {
        packets, precincts, ..
    } = small().write();
    for change in [1, -1] {
        for number in 0..PACKETS {
            // The three stated lengths, then the flags, whose length the reader works
            // out: with a byte less than it does, the packet is read one too long.
            for part in 0..4 {
                let mut stream = small();
                let packet = &mut stream.precincts[0].packets[number];
                match part {
                    3 if change == 1 => drop(packet.flags.pop()),
                    3 => packet.flags.push(0xFF),
                    part => packet.lengths_off_by[part] = change,
                }
                // Another count of flags moves the packets after them, and not the place
                // where the reader looks for the next one.
                let moved = if part == 3 { -change } else { 0 };
                let what = format!("packet {number}, part {part}, {change}");
                let strip = stream.write().bytes;
                match (number, change) {
                    // What the last packet leaves is filler.
                    (7, -1) => assert_sound(SMALL, strip, &what),
                    (7, _) => assert_broken(strip, packets[0][7], &what),
                    _ => {
                        let next = packets[0][number + 1] as i32 + moved + change;
                        assert_broken(strip, next as usize, &what);
                    }
                }
            }
        }
    }

    // A precinct one byte too long takes the first byte of what follows it: of the
    // next precinct's header, which then states a length past the strip, or of the
    // end marker. One too short leaves out the last byte of its last packet.
    let precinct_off = |number: usize, change| {
        let mut stream = small();
        stream.precincts[number].length_off_by = change;
        stream.write().bytes
    };
    assert_broken(precinct_off(0, 1), precincts[1] + 1, "one too long");
    assert_sound(SMALL, precinct_off(1, 1), "the last one too long");
    for (number, packets) in packets.iter().enumerate() {
        let short = precinct_off(number, -1);
        assert_broken(short, packets[7], "one too short");
    }
}

#[test]
fn a_number_out_of_its_range_is_damage_where_it_stands() {
    let at = small().write().precincts[1];
    let with = |change: fn(&mut Precinct)| {
        let mut stream = small();
        change(&mut stream.precincts[1]);
        stream.write().bytes
    };
    let strip = with(|precinct| precinct.quantization = 32);
    assert_broken(strip, at + 3, "quantization");
    let strip = with(|precinct| precinct.refinement = 25);
    assert_broken(strip, at + 4, "refinement");

    // The strip holds the whole precinct, and it is too long all the same.
    let longest = (1 << 20) - 1;
    let length = small().write().packets[1][7] - at - 12 + 7 + 11;
    for (filler, is_sound) in [(longest - length, true), (longest - length + 1, false)] {
        let mut stream = small();
        stream.precincts[1].filler = filler;
        let strip = stream.write().bytes;
        if is_sound {
            assert_sound(SMALL, strip, "the longest");
        } else {
            assert_broken(strip, at, "one longer");
        }
    }
}

#[test]
fn the_two_packets_of_a_band_agree_on_raw_mode() {
    for number in [2, 6] {
        let mut stream = small();
        make_raw(&mut stream.precincts[1].packets[number], 5);
        let written = stream.write();
        let at = written.packets[1][6];
        assert_broken(written.bytes, at, &format!("packet {number}"));
    }
}

#[test]
fn a_slice_starts_with_its_header_and_its_number() {
    let wide = HighEfficiency::new(WIDE, &Precinct::new(wide_flags(|_| true)));
    let Written { bytes, slices, .. } = wide.write();
    assert_eq!(slices.len(), 2);
    let sound = mosaic(WIDE, bytes.clone());
    // The second slice has the rows from 64 on, and reaches four above them.
    for (at, lost) in slices.into_iter().zip([0..72, 60..72]) {
        for byte in at..at + 6 {
            let mut strip = bytes.clone();
            strip[byte] ^= 1;
            let what = format!("byte {byte}");
            assert_lost(&sound, strip, lost.clone(), at, &what);
        }
    }
}

#[test]
fn what_follows_the_last_precinct_is_not_read() {
    // No sample needs it, so nothing that stands there costs one.
    let sound = small().write().bytes;
    let end = sound.len() - 2;
    for (what, tail) in [
        ("another marker", &[0xFF, 0x10][..]),
        ("half a marker", &[0xFF]),
        ("no marker", &[]),
        ("bytes after it", &[0xFF, 0x11, 0, 1, 2]),
    ] {
        let mut strip = [&sound[..end], tail].concat();
        state_length(&mut strip);
        assert_sound(SMALL, strip, what);
    }
    // A precinct more than the height has.
    let mut stream = small();
    stream.precincts.push(Precinct::new(SMALL_FLAGS));
    assert_sound(SMALL, stream.write().bytes, "a precinct more");
}

#[test]
fn a_strip_cut_anywhere_loses_what_was_after() {
    let Written {
        bytes,
        slices,
        precincts,
        ..
    } = small().write();
    for cut in 4..bytes.len() {
        let mut strip = bytes[..cut].to_vec();
        let what = format!("cut at {cut}");
        if cut < slices[0] {
            let message = "the raw data ends inside its header";
            assert_malformed(SMALL, strip, message, cut, &what);
            continue;
        }
        // The length it states is that of the whole stream, until it is changed.
        let length = "the raw data states another length than its strip has";
        assert_malformed(SMALL, strip.clone(), length, 42, &what);
        state_length(&mut strip);
        // A slice header takes six bytes, and each of the two precincts 68 at the
        // least. So a shorter strip holds no image of this size.
        if cut < slices[0] + 6 + 2 * 68 {
            let (kind, text) = refused(SMALL, strip);
            assert_eq!(kind, ErrorKind::Malformed, "{what}");
            assert!(text.starts_with(TOO_SHORT), "{what}: {text}");
            continue;
        }
        if cut < bytes.len() - 2 {
            let at = *precincts.iter().rfind(|&&start| start <= cut).unwrap();
            assert_broken(strip, at, &what);
        } else {
            // Only the end marker is gone.
            assert_sound(SMALL, strip, &what);
        }
    }
}

/// A number for each place of a stream, drawn by a fixed rule. It has up to `bits`
/// bits beside its sign, and is zero over some stretches. So code groups of every
/// kind come up, and marked significance groups too.
fn drawn(precinct: usize, packet: usize, place: usize, bits: i32) -> i32 {
    let draw = |number: usize| {
        let mut drawn = (number as u32).wrapping_mul(0x9E37_79B1);
        drawn ^= drawn >> 15;
        drawn = drawn.wrapping_mul(0x85EB_CA77);
        drawn ^ drawn >> 13
    };
    let line = (precinct * PACKETS + packet) * 4096;
    if draw(line + 4095 - place / 48) % 3 == 0 {
        return 0;
    }
    let drawn = draw(line + place);
    let size = (drawn >> 8) as i32 & ((1 << (drawn % 31 % (bits + 1) as u32)) - 1);
    if drawn & 0x40 == 0 { size } else { -size }
}

#[test]
fn every_way_of_coding_gives_the_same_samples() {
    let as_in_the_files = Coding::new(4, 12);
    let image = |coding: &dyn Fn(usize) -> Coding| {
        let stream = HighEfficiency::of_indices(WIDE, coding, |precinct, packet, _, place| {
            drawn(precinct, packet, place, 9)
        });
        mosaic(WIDE, stream.write().bytes)
    };
    let expected = image(&|_| as_in_the_files);
    // As the script gives it.
    assert_eq!(hash(samples(&expected)), 0x1256_690a_8eb2_5dff);

    // Rust 1.95 fails on a closure that takes the other fields from
    // `..as_in_the_files`, so each changes a copy.
    let with_modes = |modes| {
        let mut coding = as_in_the_files;
        coding.modes = modes;
        coding
    };
    let with_raw = |raw_modes| {
        let mut coding = as_in_the_files;
        coding.raw_modes = raw_modes;
        coding
    };
    for mode in 0..=2 {
        assert_eq!(image(&|_| with_modes([mode; BANDS])), expected, "{mode}");
    }
    // The bands of a packet in every mode, and another one in the next precinct.
    let mixed =
        image(&|precinct| with_modes(std::array::from_fn(|band| ((band + precinct) % 4) as u8)));
    assert_eq!(mixed, expected, "mixed modes");
    assert_eq!(image(&|_| with_raw([true; PACKETS])), expected, "raw mode");
    // So a line is predicted from one in raw mode, and the other way around.
    let some_raw = image(&|precinct| {
        with_raw(std::array::from_fn(|packet| {
            // The two packets of component 2 agree.
            (packet % 4 + precinct) % 3 == 0
        }))
    });
    assert_eq!(some_raw, expected, "raw mode in some packets");
}

#[test]
fn every_quantization_gives_its_samples() {
    // 32 precincts, one for each, in two slices.
    let size = (WIDE.0, 128);
    let coding = |precinct: usize| Coding::new(precinct as u8, (precinct * 7 % 25) as u8);
    let image = |coding: &dyn Fn(usize) -> Coding| {
        let stream = HighEfficiency::of_indices(size, coding, |precinct, packet, band, place| {
            // A bitplane count is 15 at the most.
            let bits = 15 - coding(precinct).truncation(band);
            drawn(precinct, packet, place, bits.min(11))
        });
        mosaic(size, stream.write().bytes)
    };
    let expected = image(&coding);
    // As the script gives it.
    assert_eq!(hash(samples(&expected)), 0x8426_e166_ce12_6b5c);

    // A line in raw mode can have counts under its truncation position. The line
    // below it is then predicted from that position, where it is the larger.
    let after_raw = image(&|precinct| Coding {
        raw_modes: [precinct % 2 == 0; PACKETS],
        ..coding(precinct)
    });
    assert_eq!(after_raw, expected, "after raw mode");
    // The other way around in the slice: the quantization falls.
    let falling = |raw: bool| {
        image(&|precinct| Coding {
            raw_modes: [raw && precinct % 2 == 0; PACKETS],
            ..coding(31 - precinct)
        })
    };
    assert_eq!(falling(true), falling(false), "where it falls");
}

#[test]
fn filler_after_a_part_is_passed_over() {
    let stream = |filler: [usize; 3], with| {
        let coding = Coding::new(3, 9);
        let mut stream = HighEfficiency::of_indices(
            WIDE,
            |_| coding,
            |precinct, packet, _, place| drawn(precinct, packet, place, 7),
        );
        for packet in stream.precincts.iter_mut().flat_map(|p| &mut p.packets) {
            let [counts, data, signs] = filler;
            packet.counts.resize(packet.counts.len() + counts, with);
            packet.data.resize(packet.data.len() + data, with);
            packet.signs.resize(packet.signs.len() + signs, with);
        }
        mosaic(WIDE, stream.write().bytes)
    };
    let expected = stream([0; 3], 0);
    for filler in [[1, 0, 0], [0, 1, 0], [0, 0, 1], [9, 20, 30]] {
        for with in [0, 0xFF] {
            assert_eq!(stream(filler, with), expected, "{filler:?}, {with}");
        }
    }
}

#[test]
fn a_flat_component_gives_each_color_its_share() {
    // A value in the lowest band of one component alone, by its packet. Each color
    // is 16 times as much, times its share in the table of the notes: of red, the
    // green of the even rows, that of the odd rows, and blue. The samples are those
    // of the last step's formula, worked out by hand.
    for (packets, value, [red, second, first, blue]) in [
        // 10000 in each, and -20000.
        (&[0][..], 625, [5458; 4]),
        (&[0], -1250, [962; 4]),
        // 15000, and -5000 in the others.
        (&[1], 1250, [7295, 1847, 1847, 1847]),
        // -5000 and 5000.
        (&[2, 6], 625, [ZERO, 1847, 3938, ZERO]),
        (&[3], 1250, [1847, 1847, 1847, 7295]),
    ] {
        let stream = HighEfficiency::of_indices(
            WIDE,
            |_| Coding::new(0, 0),
            |_, packet, band, _| {
                let is_lowest = [0, 6, 12, 13].contains(&band);
                if is_lowest && packets.contains(&packet) {
                    value
                } else {
                    0
                }
            },
        );
        let mosaic = mosaic(WIDE, stream.write().bytes);
        for (at, &sample) in samples(&mosaic).iter().enumerate() {
            let (row, column) = (at / usize::from(WIDE.0), at % usize::from(WIDE.0));
            let expected = [[red, second], [first, blue]][row % 2][column % 2];
            assert_eq!(sample, expected, "{packets:?}, {value}: {row}, {column}");
        }
    }
}

/// The small size with indices that are not zero, in the way of coding of the files.
fn small_drawn() -> HighEfficiency {
    HighEfficiency::of_indices(
        SMALL,
        |_| Coding::new(2, 7),
        |precinct, packet, _, place| 1 + drawn(precinct, packet, place, 6).abs(),
    )
}

#[test]
fn a_part_too_short_for_its_bands_is_damage_where_it_ends() {
    for precinct in 0..2 {
        for number in 0..PACKETS {
            for part in 0..3 {
                let mut stream = small_drawn();
                let packet = &mut stream.precincts[precinct].packets[number];
                let parts = [&mut packet.counts, &mut packet.data, &mut packet.signs];
                let what = format!("precinct {precinct}, packet {number}, part {part}");
                parts[part].pop().expect(&what);
                let end = 7
                    + packet.flags.len()
                    + packet.counts.len()
                    + [0, packet.data.len(), packet.data.len() + packet.signs.len()][part];
                let written = stream.write();
                let end = written.packets[precinct][number] + end;
                // The value that the part ends in starts before its end, or at it.
                let mosaic = read(SMALL, written.bytes);
                let damage = mosaic.damage().expect(&what);
                assert_eq!(damage.missing_samples(), 40 * 8, "{what}");
                let at = (damage.offset().unwrap() - STRIPS_AT) as usize;
                assert!((end - 4..=end).contains(&at), "{what}: {at}, {end}");
            }
        }
    }
}

#[test]
fn a_bitplane_count_over_15_is_damage_at_its_code() {
    // The truncation position of band 12 is 5 here, and a slice's first line is
    // predicted from it alone. So its first code stands for 5 and its run of 1 bits.
    let stream = |run: usize| {
        let mut stream = small();
        for precinct in &mut stream.precincts {
            (precinct.quantization, precinct.refinement) = (5, 0);
            // The lines after the first are not predicted from it.
            precinct.modes[12] = 2;
        }
        let packet = &mut stream.precincts[0].packets[2];
        // The one flag says that the group has codes: five, for 20 coefficients.
        packet.flags = vec![0];
        // The run, and at least 57 zeros.
        packet.counts = (0..run / 8 + 8)
            .map(|byte| (0..8).fold(0, |bits, bit| bits * 2 + u8::from(byte * 8 + bit < run)))
            .collect();
        // Ten planes of four bits, all zero.
        packet.data = vec![0; 5];
        stream.write()
    };
    assert_sound(SMALL, stream(10).bytes, "15");
    for run in [11, 12, 20, 31, 32, 33, 56, 57, 64, 65, 200] {
        let Written { bytes, packets, .. } = stream(run);
        let at = packets[0][2] + 7 + 1;
        assert_broken(bytes, at, &format!("a run of {run}"));
    }
}

/// A size of four slices: 16 precincts in three, and 2 in the last.
const TALL: (u16, u16) = (40, 200);

/// A stream of that size with indices that are not zero.
fn tall() -> HighEfficiency {
    HighEfficiency::of_indices(
        TALL,
        |_| Coding::new(2, 7),
        |precinct, packet, _, place| drawn(precinct, packet, place, 9),
    )
}

/// Makes `precinct` one that cannot be decoded, and whose length is right. Gives
/// where the fault is, counted from its first byte.
fn spoil(precinct: &mut Precinct) -> usize {
    precinct.quantization = 32;
    3
}

#[test]
fn a_fault_costs_the_rows_that_the_rest_of_its_slice_reaches() {
    let sound = mosaic(TALL, tall().write().bytes);
    // A precinct, and the rows that are lost with it: from four above its own to six
    // below those of its slice, which end at 64, 128, 192 and 200.
    for (precinct, lost) in [
        (0, 0..70),
        (1, 0..70),
        (2, 4..70),
        (15, 56..70),
        (16, 60..134),
        (17, 64..134),
        (31, 120..134),
        (32, 124..198),
        (47, 184..198),
        (48, 188..200),
        (49, 192..200),
    ] {
        let mut stream = tall();
        let field = spoil(&mut stream.precincts[precinct]);
        let Written {
            bytes, precincts, ..
        } = stream.write();
        let at = precincts[precinct] + field;
        assert_lost(&sound, bytes, lost, at, &format!("precinct {precinct}"));
    }
}

#[test]
fn a_row_that_two_slices_reach_is_counted_once() {
    let sound = mosaic(TALL, tall().write().bytes);
    // The precincts, and the rows that are lost in one stretch or in two.
    for (spoiled, first, second) in [
        // The second slice reaches from four rows above its own, at 60, and the first
        // one's rows go to 69.
        (&[3, 16][..], 8..134, 134..134),
        (&[3, 18], 8..134, 134..134),
        (&[3, 19], 8..70, 72..134),
        (&[3, 33], 8..70, 128..198),
        // A second fault in a slice changes nothing.
        (&[3, 9], 8..70, 70..70),
        (&[0, 16, 32, 48], 0..200, 200..200),
    ] {
        let mut stream = tall();
        for &precinct in spoiled {
            spoil(&mut stream.precincts[precinct]);
        }
        let Written {
            bytes, precincts, ..
        } = stream.write();
        let at = precincts[spoiled[0]] + 3;
        assert_all_lost(&sound, bytes, &[first, second], at, &format!("{spoiled:?}"));
    }
}

#[test]
fn nothing_is_found_after_a_slice_that_is_not_where_the_lengths_say() {
    let sound = mosaic(TALL, tall().write().bytes);
    let written = tall().write();
    // The header of each slice but the first.
    for (slice, lost) in [(1, 60..200), (2, 124..200), (3, 188..200)] {
        let at = written.slices[slice];
        let mut strip = written.bytes.clone();
        strip[at] = 0;
        assert_lost(&sound, strip, lost, at, &format!("slice {slice}"));
    }

    // A precinct that cannot be decoded, and a later one of its slice with a wrong
    // length. So the next slice is not found, and the first fault is the one that is
    // reported.
    for (off_by, what) in [(1, "long"), (-1, "short"), (1 << 19, "past the strip")] {
        let mut stream = tall();
        let field = spoil(&mut stream.precincts[20]);
        stream.precincts[22].length_off_by = off_by;
        let Written {
            bytes, precincts, ..
        } = stream.write();
        assert_lost(&sound, bytes, 76..200, precincts[20] + field, what);
    }

    // A precinct whose packets are whole, and whose length runs past the strip.
    let mut stream = tall();
    stream.precincts[20].length_off_by = 1 << 19;
    let Written {
        bytes, precincts, ..
    } = stream.write();
    assert_lost(&sound, bytes, 76..200, precincts[20], "past the strip");
}

#[test]
fn a_later_slice_is_not_looked_for_once_the_place_is_lost() {
    // The third slice stands where the reader is when it gives the second one up.
    let sound = mosaic(TALL, tall().write().bytes);
    let Written {
        bytes,
        slices,
        precincts,
        ..
    } = tall().write();
    let third = &bytes[slices[2]..];

    // After six bytes that are no slice header.
    let mut strip = [&bytes[..slices[1]], &[0; 6], third].concat();
    state_length(&mut strip);
    assert_lost(&sound, strip, 60..200, slices[1], "no header");

    // After the header of a precinct that runs past the strip, in a slice with an
    // earlier fault.
    let mut strip = [&bytes[..precincts[22]], &[0xFF; 12], third].concat();
    strip[precincts[20] + 3] = 32;
    state_length(&mut strip);
    let at = precincts[20] + 3;
    assert_lost(&sound, strip, 76..200, at, "past the strip");
}

#[test]
fn slices_that_are_lost_one_after_another_leave_nothing_to_add_up() {
    // Large coefficients in the first slice, and nothing decoded in the 23 after it. A
    // build for tests stops at an overflow.
    let size = (40, 24 * 64);
    let mut stream = HighEfficiency::of_indices(
        size,
        |_| Coding::new(0, 0),
        |_, _, _, place| if place % 2 == 0 { 32767 } else { -32767 },
    );
    let sound = mosaic(size, stream.write().bytes);
    for precinct in stream.precincts.iter_mut().step_by(16).skip(1) {
        spoil(precinct);
    }
    let Written {
        bytes, precincts, ..
    } = stream.write();
    let at = precincts[16] + 3;
    assert_lost(&sound, bytes, 60..1536, at, "every slice but the first");
}

#[test]
fn a_strip_that_ends_inside_a_slice_keeps_the_rows_before() {
    let sound = mosaic(TALL, tall().write().bytes);
    let Written {
        bytes, precincts, ..
    } = tall().write();
    for precinct in [30, 33, 49] {
        // In its header, and in its packets.
        for more in [1, 11, 12, 40] {
            let mut strip = bytes[..precincts[precinct] + more].to_vec();
            state_length(&mut strip);
            let lost = 4 * precinct - 4..200;
            let what = format!("precinct {precinct}, {more} bytes");
            assert_lost(&sound, strip, lost, precincts[precinct], &what);
        }
    }
}

/// A size of two slices, 16 precincts and 2, that is small enough to read a stream
/// of it with each of its bytes wrong in turn.
const TWO_SLICES: (u16, u16) = (40, 72);

#[test]
fn a_wrong_byte_changes_no_row_that_its_slice_does_not_reach() {
    let Written { bytes, slices, .. } = HighEfficiency::of_indices(
        TWO_SLICES,
        |_| Coding::new(2, 7),
        |precinct, packet, _, place| drawn(precinct, packet, place, 5),
    )
    .write();
    let sound = mosaic(TWO_SLICES, bytes.clone());
    let sound = samples(&sound);
    let mut file = files(TWO_SLICES, std::slice::from_ref(&bytes))
        .next()
        .unwrap();
    let (mut untold, mut told) = (0, 0);
    for (at, &byte) in bytes.iter().enumerate().skip(slices[0]) {
        // The rows that the slice of the byte reaches.
        let reached = if at < slices[1] { 0..70 } else { 60..72 };
        for wrong in [0x00, 0xFF, !byte] {
            if wrong == byte {
                continue;
            }
            file[STRIPS_AT as usize + at] = wrong;
            let image = CameraFile::from_bytes(&file).unwrap().read_raw_image();
            let Ok(Some(RawImage::Mosaic(mosaic))) = image else {
                panic!("byte {at} as {wrong:#04X}: {image:?}");
            };
            let mut zero = 0;
            let rows = samples(&mosaic).chunks(40).zip(sound.chunks(40));
            for (row, (is, was)) in rows.enumerate() {
                let is_zero = is.iter().all(|&sample| sample == 0);
                zero += u64::from(is_zero);
                // A fault in the first slice can also lose the place of the second.
                let can_be_lost = reached.contains(&row) || (at < slices[1] && is_zero);
                assert!(
                    is == was || can_be_lost,
                    "byte {at} as {wrong:#04X}: row {row}"
                );
            }
            // Every row that is given up is counted, and no other is.
            let missing = mosaic.damage().map_or(0, RawDamage::missing_samples);
            assert_eq!(missing, zero * 40, "byte {at} as {wrong:#04X}");
            *(if missing == 0 { &mut untold } else { &mut told }) += 1;
        }
        file[STRIPS_AT as usize + at] = byte;
    }
    // Both come up, since most wrong bits cannot be told.
    assert!(untold > 0 && told > 0, "{untold}, {told}");
}

#[test]
fn the_samples_are_held_to_the_cap_on_a_raw_image() {
    let strip = HighEfficiency::new(WIDE, &Precinct::new(wide_flags(|_| true))).write();
    let bytes = files(WIDE, &[strip.bytes]).next().unwrap();
    let read = |cap| {
        let limits = Limits::default().with_max_raw_image_bytes(cap);
        let file = Options::new().with_limits(limits).from_bytes(&bytes);
        file.unwrap().read_raw_image()
    };
    let needed = u64::from(WIDE.0) * u64::from(WIDE.1) * 2;
    assert!(read(needed).is_ok());
    let error = read(needed - 1).expect_err("no image");
    assert_eq!(error.kind(), ErrorKind::LimitExceeded, "{error}");
}

#[test]
fn a_strip_too_short_for_any_image_of_its_size_is_malformed() {
    // A precinct has 68 bytes at the least. This size has 16,382 of them, and would
    // take more memory than the cap allows.
    let size = (65_528, 65_528);
    let strip = HighEfficiency {
        size,
        precincts: vec![Precinct::new(SMALL_FLAGS)],
    };
    let (kind, text) = refused(size, strip.write().bytes);
    assert_eq!(kind, ErrorKind::Malformed, "{text}");
    assert!(text.starts_with(TOO_SHORT), "{text}");
}
