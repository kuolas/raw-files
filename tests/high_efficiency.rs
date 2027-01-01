// SPDX-License-Identifier: GPL-3.0-or-later

//! Nikon's High Efficiency raw data, read by `CameraFile::read_raw_image` from
//! small streams built in code ([`support::high_efficiency`]).
//!
//! A sound stream gives its samples, in whatever way its values are coded. One of
//! a kind that no file has is refused as `Unsupported`. A stream that is broken is
//! `Malformed`, at the place where it is.
//!
//! What the samples have to be comes from the formulas of the format notes, or from
//! a script of my own that follows them and is no part of raw-files. The script
//! gives every sample of the public files. The real files are in `tests/nef/raw.rs`.
//!
//! The decoder is compiled with the Cargo feature `jpeg-xs` alone, and so are these
//! tests. What a build without it says is tested in `tests/raw_image.rs`.

#![cfg(feature = "jpeg-xs")]

mod support;

use raw_files::{CameraFile, ErrorKind, Limits, Mosaic, Options, RawImage};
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

/// The mosaic of an image of `size` stored as `strip`, which is the same whatever
/// the byte order of the file.
fn mosaic(size: (u16, u16), strip: Vec<u8>) -> Mosaic {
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
    assert_eq!(first.damage(), None);
    first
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

/// Checks that `strip` is malformed, with `message` at its byte `at`.
fn assert_broken(size: (u16, u16), strip: Vec<u8>, message: &str, at: usize, what: &str) {
    let text = format!("{message} at byte {}", STRIPS_AT as usize + at);
    assert_eq!(refused(size, strip), (ErrorKind::Malformed, text), "{what}");
}

const PAST_ITS_PRECINCT: &str = "a packet of the raw data runs past the end of its precinct";
const PAST_ITS_STRIP: &str = "a precinct of the raw data runs past the end of its strip";
const NO_SLICE: &str = "a slice of the raw data does not start where the lengths before it say";
const NO_END: &str = "the raw data does not end where its lengths say";
const ENDS_EARLY: &str = "the raw data is too short for its width and height";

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
                42..46 => assert_broken(
                    SMALL,
                    strip,
                    "the raw data states another length than its strip has",
                    42,
                    &what,
                ),
                50..54 => assert_broken(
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
        packets,
        bytes,
        precincts,
        ..
    } = small().write();
    let end = bytes.len();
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
                    (7, _) => assert_broken(SMALL, strip, PAST_ITS_PRECINCT, packets[0][7], &what),
                    _ => {
                        let next = packets[0][number + 1] as i32 + moved + change;
                        let text = refused(SMALL, strip);
                        assert_eq!(text.0, ErrorKind::Malformed, "{what}");
                        let at = format!(" at byte {}", STRIPS_AT as i32 + next);
                        assert!(text.1.ends_with(&at), "{what}: {}", text.1);
                    }
                }
            }
        }
    }

    // A precinct one byte too long takes the first byte of what follows it: of the
    // next precinct's header, whose mode then stands where the refinement does, or
    // of the end marker. One too short leaves out the last byte of its last packet.
    let precinct_off = |number: usize, change| {
        let mut stream = small();
        stream.precincts[number].length_off_by = change;
        stream.write().bytes
    };
    let long = "one too long";
    let refinement = "the refinement of a precinct is out of range";
    assert_broken(
        SMALL,
        precinct_off(0, 1),
        refinement,
        precincts[1] + 1 + 4,
        long,
    );
    assert_broken(SMALL, precinct_off(1, 1), ENDS_EARLY, end - 1, long);
    for (number, packets) in packets.iter().enumerate() {
        let short = precinct_off(number, -1);
        assert_broken(SMALL, short, PAST_ITS_PRECINCT, packets[7], "one too short");
    }
}

#[test]
fn a_number_out_of_its_range_is_malformed_where_it_stands() {
    let at = small().write().precincts[1];
    let with = |change: fn(&mut Precinct)| {
        let mut stream = small();
        change(&mut stream.precincts[1]);
        stream.write().bytes
    };
    for (strip, message, field) in [
        (
            with(|precinct| precinct.quantization = 32),
            "the quantization of a precinct is out of range",
            3,
        ),
        (
            with(|precinct| precinct.refinement = 25),
            "the refinement of a precinct is out of range",
            4,
        ),
    ] {
        assert_broken(SMALL, strip, message, at + field, message);
    }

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
            let message = "a precinct of the raw data is longer than any can be";
            assert_broken(SMALL, strip, message, at, "one longer");
        }
    }
}

#[test]
fn the_two_packets_of_a_band_agree_on_raw_mode() {
    let message = "one of a band's two packets in a precinct is in raw mode, and one is not";
    for number in [2, 6] {
        let mut stream = small();
        make_raw(&mut stream.precincts[1].packets[number], 5);
        let written = stream.write();
        let at = written.packets[1][6];
        assert_broken(
            SMALL,
            written.bytes,
            message,
            at,
            &format!("packet {number}"),
        );
    }
}

#[test]
fn a_slice_starts_with_its_header_and_its_number() {
    let wide = HighEfficiency::new(WIDE, &Precinct::new(wide_flags(|_| true)));
    let Written { bytes, slices, .. } = wide.write();
    assert_eq!(slices.len(), 2);
    for at in slices {
        for byte in at..at + 6 {
            let mut strip = bytes.clone();
            strip[byte] ^= 1;
            assert_broken(WIDE, strip, NO_SLICE, at, &format!("byte {byte}"));
        }
    }
    // A precinct more than the height has is no slice, nor the end.
    let mut stream = small();
    stream.precincts.push(Precinct::new(SMALL_FLAGS));
    let Written {
        bytes, precincts, ..
    } = stream.write();
    assert_broken(SMALL, bytes, NO_END, precincts[2], "a precinct more");
}

#[test]
fn the_end_marker_is_the_strips_last_two_bytes() {
    let sound = small().write().bytes;
    let end = sound.len() - 2;
    for at in [end, end + 1] {
        let mut strip = sound.clone();
        strip[at] ^= 1;
        assert_broken(SMALL, strip, NO_END, end, "another marker");
    }
    let mut strip = sound;
    strip.push(0);
    state_length(&mut strip);
    assert_broken(SMALL, strip, NO_END, end, "a byte after it");
}

#[test]
fn a_strip_cut_anywhere_is_malformed() {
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
            assert_broken(
                SMALL,
                strip,
                "the raw data ends inside its header",
                cut,
                &what,
            );
            continue;
        }
        // The length it states is that of the whole stream, until it is changed.
        let length = "the raw data states another length than its strip has";
        assert_broken(SMALL, strip.clone(), length, 42, &what);
        state_length(&mut strip);
        let starts = [slices[0], precincts[0], precincts[1], bytes.len() - 2];
        let at = *starts.iter().rfind(|&&start| start <= cut).unwrap();
        let in_packets = precincts.contains(&at) && cut >= at + 12;
        let message = if in_packets {
            PAST_ITS_STRIP
        } else {
            ENDS_EARLY
        };
        assert_broken(SMALL, strip, message, at, &what);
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
fn a_part_too_short_for_its_bands_is_malformed_where_it_ends() {
    let message = "a part of a packet of the raw data is too short for its bands";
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
                let (kind, text) = refused(SMALL, written.bytes);
                assert_eq!(kind, ErrorKind::Malformed, "{what}");
                let at = text.strip_prefix(&format!("{message} at byte "));
                let at: usize = at.expect(&text).parse().unwrap();
                let end = STRIPS_AT as usize + end;
                assert!((end - 4..=end).contains(&at), "{what}: {at}, {end}");
            }
        }
    }
}

#[test]
fn a_bitplane_count_over_15_is_malformed_at_its_code() {
    let message = "a bitplane count of the raw data is over 15";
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
        assert_broken(SMALL, bytes, message, at, &format!("a run of {run}"));
    }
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
    assert!(text.starts_with(ENDS_EARLY), "{text}");
}
