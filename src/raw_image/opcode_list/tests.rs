// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::{assert_names, assert_ordered};

const fn assert_copy<T: Send + Sync + Copy + 'static>() {}
const fn assert_traits<T: Send + Sync + Clone + Eq + std::hash::Hash + 'static>() {}
const _: () = {
    assert_copy::<OpcodeStage>();
    assert_copy::<OpcodeKind>();
    assert_traits::<OpcodeList>();
    assert_traits::<Opcode>();
};

/// An opcode of number `id` and `flags`, with parameters of three bytes.
fn opcode(id: u32, flags: u32) -> Opcode {
    Opcode::new(id, [1, 3, 0, 0], vec![7, 8, 9]).with_flags(flags)
}

#[test]
fn every_kind_has_the_specifications_name_and_number() {
    assert_names(
        &OpcodeKind::ALL,
        OpcodeKind::name,
        &[
            "WarpRectilinear",
            "WarpFisheye",
            "FixVignetteRadial",
            "FixBadPixelsConstant",
            "FixBadPixelsList",
            "TrimBounds",
            "MapTable",
            "MapPolynomial",
            "GainMap",
            "DeltaPerRow",
            "DeltaPerColumn",
            "ScalePerRow",
            "ScalePerColumn",
            "WarpRectilinear2",
        ],
    );
    assert_ordered(&OpcodeKind::ALL);
    // The specification numbers them from 1, in this order.
    for (id, kind) in (1..).zip(OpcodeKind::ALL) {
        assert_eq!(kind.to_id(), id, "{kind}");
        assert_eq!(opcode(id, 0).kind(), Some(kind));
    }
    for id in [0, 15, u32::MAX] {
        assert_eq!(opcode(id, 0).kind(), None, "{id}");
    }
}

#[test]
fn the_stages_have_names_and_order_as_a_reader_comes_to_them() {
    let stages = [
        OpcodeStage::Stored,
        OpcodeStage::Linearized,
        OpcodeStage::Demosaiced,
    ];
    assert_eq!(OpcodeStage::all(), stages);
    assert_names(
        &stages,
        OpcodeStage::name,
        &["Stored", "Linearized", "Demosaiced"],
    );
    assert_ordered(&stages);
}

#[test]
fn an_opcode_gives_back_its_values() {
    let opcode = Opcode::new(0x0102_0304, [1, 6, 2, 9], vec![7, 8, 9]);
    assert_eq!(opcode.flags(), 0);
    let opcode = opcode.with_flags(3).with_flags(0x8000_0000);
    assert_eq!(opcode.id(), 0x0102_0304);
    assert_eq!(opcode.version(), [1, 6, 2, 9]);
    assert_eq!(opcode.flags(), 0x8000_0000);
    assert_eq!(opcode.parameter_bytes(), [7, 8, 9]);
}

#[test]
fn each_of_the_two_lowest_flags_says_one_thing() {
    for (flags, optional, skippable) in [
        (0, false, false),
        (1, true, false),
        (2, false, true),
        (3, true, true),
        (!3, false, false),
    ] {
        let opcode = opcode(1, flags);
        assert_eq!(opcode.is_optional(), optional, "{flags}");
        assert_eq!(opcode.is_skippable_for_preview(), skippable, "{flags}");
    }
}

#[test]
fn the_debug_text_of_an_opcode_has_no_parameters() {
    assert_eq!(
        format!("{:?}", opcode(9, 1)),
        "Opcode { id: 9, kind: Some(GainMap), version: [1, 3, 0, 0], flags: 1, \
         parameters_len: 3, .. }"
    );
}

#[test]
fn a_list_keeps_its_order_and_how_many_are_missing() {
    let list = OpcodeList::new(vec![opcode(9, 0), opcode(1, 0)]);
    assert_eq!(list.opcodes(), [opcode(9, 0), opcode(1, 0)]);
    assert_eq!(list.missing_opcodes(), 0);
    let cut = list.clone().with_missing_opcodes(5);
    assert_eq!(cut.opcodes(), list.opcodes());
    assert_eq!(cut.missing_opcodes(), 5);
    assert_ne!(cut, list);
    assert_eq!(OpcodeList::default(), OpcodeList::new(Vec::new()));
}
