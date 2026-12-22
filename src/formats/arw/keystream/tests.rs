// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// Words of the keystream of the key of every ARW file and of the DSC-R1's,
/// by their place, worked out by a script written from the notes. The later
/// ones depend on words that the ring has replaced.
#[test]
fn the_keystream_gives_the_words_of_a_script_written_from_the_notes() {
    for (key, words) in [
        (
            0x4433_2211,
            [
                (0, 0x54c2_c4d6_u32),
                (1, 0x49c4_78bc),
                (63, 0x0420_7ed2),
                (126, 0x5f08_04ec),
                (127, 0x86be_2e12),
                (299, 0xc553_10dd),
            ],
        ),
        (
            0x3e01_be63,
            [
                (0, 0x842a_5d6c),
                (1, 0x89d3_3fd2),
                (63, 0x0561_5c12),
                (126, 0xb0ab_fd0a),
                (127, 0x27d6_faaa),
                (299, 0xca90_bdda),
            ],
        ),
    ] {
        // Zeros, encrypted, are the keystream itself.
        let mut data = [0; 1200];
        apply(key, &mut data);
        let (found, _) = data.as_chunks::<4>();
        for (place, word) in words {
            assert_eq!(found[place], word.to_be_bytes(), "{key:#x}, word {place}");
        }
    }
}

#[test]
fn bytes_after_the_last_whole_word_are_plain() {
    for len in 0..12 {
        let plain: Vec<u8> = (1..).take(len).collect();
        let mut data = plain.clone();
        apply(1, &mut data);
        let whole = len / 4 * 4;
        assert_eq!(data[whole..], plain[whole..], "{len}");
        assert!(whole == 0 || data[..whole] != plain[..whole], "{len}");
        apply(1, &mut data);
        assert_eq!(data, plain, "{len}");
    }
}
