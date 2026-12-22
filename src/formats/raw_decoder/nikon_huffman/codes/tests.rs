// SPDX-License-Identifier: GPL-3.0-or-later

//! The six tables against the notes: how many codes of each length each
//! has, which bits start none, and the differences a few codes give.

use super::*;

#[test]
fn the_tables_have_the_confirmed_codes_and_no_other() {
    // The bits that start no code are the codes no file confirms, each with
    // every bit that can follow it.
    for (name, table, codes, unconfirmed) in [
        (
            "0",
            &LOSSY_12,
            11,
            &["11111110", "1111111110", "1111111111"][..],
        ),
        (
            "1",
            &AFTER_SPLIT_12,
            11,
            &["111111110", "1111111110", "1111111111"],
        ),
        ("2", &LOSSLESS_12, 13, &[]),
        ("3", &LOSSY_14, 13, &["1111111110", "1111111111"]),
        ("4", &AFTER_SPLIT_14, 13, &["11111111110", "11111111111"]),
        ("5", &LOSSLESS_14, 15, &[]),
    ] {
        let mut found = std::collections::BTreeSet::new();
        for bits in 0..1 << LONGEST {
            let text = format!("{bits:011b}");
            let code = table.find(bits);
            let missing = unconfirmed.iter().any(|code| text.starts_with(code));
            assert_eq!(code.is_none(), missing, "table {name}, {text}");
            if let Some(code) = code {
                found.insert(text[..usize::from(code.length)].to_owned());
            }
        }
        assert_eq!(found.len(), codes, "table {name}");
    }
}

#[test]
fn no_sample_takes_more_bits_than_one_fill_gives() {
    for table in [
        &LOSSY_12,
        &AFTER_SPLIT_12,
        &LOSSLESS_12,
        &LOSSY_14,
        &AFTER_SPLIT_14,
        &LOSSLESS_14,
    ] {
        for code in table.0 {
            assert!(u32::from(code.length + code.rest) <= MOST_BITS);
            assert!(u32::from(code.shift) <= LARGEST_SHIFT);
            assert!(code.length == 0 || u32::from(code.length) >= SHORTEST);
        }
    }
}

#[test]
fn a_difference_is_negative_below_half_of_its_category() {
    // The notes' rule, worked by hand. Category 0 has no bits.
    let of = |table: &CodeTable, bits: u32| table.find(bits).unwrap();
    let zero = of(&LOSSLESS_14, 0b111_1100_0000);
    assert_eq!((zero.rest, zero.difference(0)), (0, 0));
    // Category 3: 0 to 3 are -7 to -4, and 4 to 7 are themselves.
    let three = of(&LOSSLESS_12, 0b100_0000_0000);
    assert_eq!(three.rest, 3);
    let all: Vec<i32> = (0..8).map(|rest| three.difference(rest)).collect();
    assert_eq!(all, [-7, -6, -5, -4, 4, 5, 6, 7]);
    // Category 6 with a shift of 1: 5 bits, each a step of two, plus one.
    let shifted = of(&AFTER_SPLIT_12, 0b101_0000_0000);
    assert_eq!(shifted.rest, 5);
    let some = [0, 1, 15, 16, 31].map(|rest| shifted.difference(rest));
    assert_eq!(some, [-63, -61, -33, 33, 63]);
    // Category 12 with a shift of 5: steps of 32, plus 16.
    let coarse = of(&AFTER_SPLIT_14, 0b010_0000_0000);
    assert_eq!(coarse.rest, 7);
    let some = [0, 63, 64, 127].map(|rest| coarse.difference(rest));
    assert_eq!(some, [-4080, -2064, 2064, 4080]);
}
