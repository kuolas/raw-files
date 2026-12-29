// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

/// The bytes of a list that says it has `count` opcodes: one of number 9 with
/// five bytes of parameters, and one of number 1 with none.
fn list(count: u32) -> Vec<u8> {
    let mut bytes = count.to_be_bytes().to_vec();
    bytes.extend([0, 0, 0, 9, 1, 3, 0, 0, 0, 0, 0, 1, 0, 0, 0, 5]);
    bytes.extend([10, 11, 12, 13, 14]);
    bytes.extend([0, 0, 0, 1, 1, 4, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0]);
    bytes
}

/// The two opcodes of [`list`].
fn opcodes() -> [Opcode; 2] {
    [
        Opcode::new(9, [1, 3, 0, 0], vec![10, 11, 12, 13, 14]).with_flags(1),
        Opcode::new(1, [1, 4, 0, 0], Vec::new()).with_flags(2),
    ]
}

#[test]
fn a_whole_list_gives_its_opcodes_in_order() {
    let parsed = parse(&list(2)).unwrap();
    assert_eq!(parsed.opcodes(), opcodes());
    assert_eq!(parsed.missing_opcodes(), 0);
}

#[test]
fn a_list_cut_anywhere_gives_the_whole_opcodes_and_the_number_missing() {
    let bytes = list(2);
    for len in 0..=bytes.len() {
        let parsed = parse(&bytes[..len]);
        // The count takes 4 bytes, the first opcode 21 and the second 16.
        let whole = match len {
            0..4 => {
                assert_eq!(parsed, None, "{len} bytes");
                continue;
            }
            4..25 => 0,
            25..41 => 1,
            _ => 2,
        };
        let parsed = parsed.unwrap();
        assert_eq!(parsed.opcodes(), &opcodes()[..whole], "{len} bytes");
        assert_eq!(parsed.missing_opcodes() as usize, 2 - whole, "{len} bytes");
    }
}

#[test]
fn a_count_of_none_is_an_empty_list_whatever_comes_after() {
    assert_eq!(parse(&[0; 4]), Some(OpcodeList::default()));
    assert_eq!(parse(&list(0)), Some(OpcodeList::default()));
    assert_eq!(parse(&list(1)).unwrap().opcodes(), &opcodes()[..1]);
}

#[test]
fn a_count_of_billions_ends_with_the_bytes() {
    let parsed = parse(&list(u32::MAX)).unwrap();
    assert_eq!(parsed.opcodes(), opcodes());
    assert_eq!(parsed.missing_opcodes(), u32::MAX - 2);
}

#[test]
fn parameters_longer_than_the_list_are_not_given_in_part() {
    let mut bytes = list(2);
    bytes[16..20].fill(0xFF);
    let parsed = parse(&bytes).unwrap();
    assert_eq!(parsed.opcodes(), []);
    assert_eq!(parsed.missing_opcodes(), 2);
}
