// SPDX-License-Identifier: GPL-3.0-or-later

//! What the header of a precinct says of each band. How the packets are found is
//! tested in `tests/high_efficiency.rs`.

use super::*;

/// A header of the quantization and the refinement given, with `modes`.
fn header(quantization: u8, refinement: u8, modes: [u8; 7]) -> PrecinctHeader {
    let [a, b, c, d, e, f, g] = modes;
    let bytes = [0, 0, 0, quantization, refinement, a, b, c, d, e, f, g];
    PrecinctHeader::parse(bytes).unwrap()
}

#[test]
fn the_truncation_position_follows_the_gain_and_the_priority() {
    // Of the 25 bands, worked out by hand from the table of the notes.
    let with = |quantization, refinement| {
        let header = header(quantization, refinement, [0; 7]);
        std::array::from_fn::<u8, BANDS, _>(|band| header.truncation(band))
    };
    assert_eq!(with(0, 24), [0; BANDS]);
    assert_eq!(
        with(5, 0),
        [
            2, 2, 3, 3, 4, 4, 3, 4, 4, 5, 5, 5, 5, 3, 4, 4, 5, 5, 5, 4, 5, 5, 5, 5, 5
        ]
    );
    // One less for the bands of priorities 0 to 9.
    assert_eq!(
        with(5, 10),
        [
            1, 2, 2, 3, 4, 4, 2, 3, 4, 4, 4, 5, 5, 2, 3, 4, 4, 4, 5, 4, 5, 5, 5, 5, 5
        ]
    );
    assert_eq!(with(31, 24), [15; BANDS]);
    // Every priority is under the largest refinement but that of band 24.
    assert_eq!(
        with(1, 24),
        std::array::from_fn(|band| u8::from(band == 24))
    );
}

#[test]
fn a_mode_has_two_bits_a_band() {
    // Bands 0 to 3 have the modes 0 to 3, and band 24 mode 2.
    let header = header(0, 0, [0b0001_1011, 0, 0, 0, 0, 0, 0b1000_0000]);
    let modes = |band: usize| {
        let Mode {
            has_flags,
            is_predicted,
        } = header.modes[band];
        (has_flags, is_predicted)
    };
    assert_eq!(modes(0), (false, false));
    assert_eq!(modes(1), (false, true));
    assert_eq!(modes(2), (true, false));
    assert_eq!(modes(3), (true, true));
    assert_eq!(modes(23), (false, false));
    assert_eq!(modes(24), (true, false));
}
