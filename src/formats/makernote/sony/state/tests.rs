// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn each_body_is_listed_once_and_the_first_bytes_in_order() {
    assert!(AMBIENT.is_sorted_by(|a, b| a.0 < b.0));
    let mut bodies: Vec<&str> = AMBIENT
        .iter()
        .flat_map(|&(_, bodies)| bodies)
        .copied()
        .collect();
    assert_eq!(bodies.len(), 54);
    bodies.sort_unstable();
    bodies.dedup();
    assert_eq!(bodies.len(), 54);
}

#[test]
fn each_head_holds_the_bytes_read_from_it() {
    for at in [SHAPE_AT, AMBIENT_AT, FOCUS_MODE_AT] {
        assert!(at < HEAD_9402 as usize);
    }
    assert!(CAMERA_AT < HEAD_9403 as usize);
    assert!(BATTERY_AT < HEAD_9406 as usize);
    assert!(POWER_UP_AT + 4 <= HEAD_9400 as usize);
}

#[test]
fn no_listed_first_byte_is_one_the_cipher_leaves_as_it_is() {
    // A record enciphered twice shows another first byte only where
    // the cipher changes that byte.
    let firsts = AMBIENT
        .iter()
        .map(|&(first, _)| first)
        .chain([FIRST_9403, FIRST_9406, FIRST_9400]);
    for first in firsts {
        assert_ne!(
            super::super::cipher::encipher(&[first]),
            [first],
            "{first:#04x}"
        );
    }
}
