// SPDX-License-Identifier: GPL-3.0-or-later

//! The structure of Nikon's High Efficiency raw data, read by
//! `CameraFile::read_raw_image` from small streams built in code
//! ([`support::high_efficiency`]).
//!
//! No such data is decoded yet. A sound stream is refused as `Unsupported`, and
//! so is one of a kind that no file has. A stream whose structure is broken is
//! `Malformed`, at the place where it is.
//!
//! The reader is compiled with the Cargo feature `jpeg-xs` alone, and so are these
//! tests. What a build without it says is tested in `tests/raw_image.rs`.

#![cfg(feature = "jpeg-xs")]

mod support;

use raw_files::{CameraFile, ErrorKind};
use support::built_raw::{RawFile, STRIPS_AT};
use support::fixtures::{self, read_fixture};
use support::high_efficiency::{
    BANDS, BANDS_OF_PACKETS, HighEfficiency, PACKETS, Precinct, Written, state_length,
};
use support::samples::refusals;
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

/// The error of reading the raw data of an image of `size` stored as `strips`:
/// its kind and its text, which ends with the offset if it has one. The strips
/// start at [`STRIPS_AT`].
fn refused_strips(size: (u16, u16), strips: Vec<Vec<u8>>) -> (ErrorKind, String) {
    let size = (u32::from(size.0), u32::from(size.1));
    let mut seen = None;
    for order in ORDERS {
        let file = RawFile {
            compression: Some(34713),
            ..RawFile::nikon(order, size, strips.clone())
        };
        let bytes = file.build();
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

/// Checks that `strip` is refused as sound data that is not decoded.
fn assert_sound(size: (u16, u16), strip: Vec<u8>, what: &str) {
    let text = refusals::text(refusals::HIGH_EFFICIENCY);
    assert_eq!(
        refused(size, strip),
        (ErrorKind::Unsupported, text),
        "{what}"
    );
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
                    (packet.counts, packet.data, packet.signs) = (0, 0, 0);
                }
            }),
        ),
        (
            "raw mode",
            with(|precinct| {
                for packet in &mut precinct.packets {
                    (packet.raw_mode, packet.flags) = (true, 0);
                }
            }),
        ),
        (
            "raw mode in some packets",
            with(|precinct| {
                for number in [0, 2, 6] {
                    let packet = &mut precinct.packets[number];
                    (packet.raw_mode, packet.flags) = (true, 0);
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
            let precinct = Precinct {
                modes,
                ..Precinct::new(wide_flags(|band| modes[band] >= 2))
            };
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
                    3 if change == 1 => packet.flags -= 1,
                    3 => packet.flags += 1,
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
        let packet = &mut stream.precincts[1].packets[number];
        (packet.raw_mode, packet.flags) = (true, 0);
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
