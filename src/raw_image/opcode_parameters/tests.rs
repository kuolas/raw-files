// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::Opcode;

const fn assert_traits<T: Send + Sync + Clone + PartialEq + 'static>() {}
const fn assert_copy<T: Copy>() {}
const fn assert_hash<T: Eq + std::hash::Hash>() {}
const _: () = {
    assert_traits::<OpcodeParameters>();
    assert_traits::<WarpRectilinear>();
    assert_copy::<OpcodeArea>();
    assert_copy::<WarpRectilinearCoefficients>();
    assert_copy::<FixVignetteRadial>();
    assert_copy::<FixBadPixelsConstant>();
    assert_hash::<OpcodeArea>();
    assert_hash::<FixBadPixelsConstant>();
    assert_hash::<FixBadPixelsList>();
    assert_hash::<MapTable>();
};

fn longs(numbers: &[u32]) -> Vec<u8> {
    numbers.iter().copied().flat_map(u32::to_be_bytes).collect()
}

fn doubles(numbers: &[f64]) -> Vec<u8> {
    numbers.iter().copied().flat_map(f64::to_be_bytes).collect()
}

fn read(kind: OpcodeKind, bytes: &[u8]) -> Option<OpcodeParameters> {
    Opcode::new(kind.to_id(), [1, 3, 0, 0], bytes.to_vec()).parameters()
}

/// A whole value of each kind that is read, with no number twice where the layout
/// allows it.
fn whole() -> Vec<(OpcodeKind, Vec<u8>)> {
    let area = [1, 2, 11, 22, 3, 4, 5, 6];
    let mut warp = longs(&[2]);
    warp.extend(doubles(&(1..=14).map(f64::from).collect::<Vec<_>>()));
    let mut table = longs(&area);
    table.extend(longs(&[3]));
    table.extend([0, 7, 1, 0, 255, 254]);
    let mut gains = longs(&area);
    gains.extend(longs(&[1, 2]));
    gains.extend(doubles(&[0.5, 0.25, 0.0, 0.125]));
    gains.extend(longs(&[1]));
    gains.extend([1.5_f32, 2.5].into_iter().flat_map(f32::to_be_bytes));
    vec![
        (OpcodeKind::WarpRectilinear, warp),
        (
            OpcodeKind::FixVignetteRadial,
            doubles(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]),
        ),
        (OpcodeKind::FixBadPixelsConstant, longs(&[9, 2])),
        (
            OpcodeKind::FixBadPixelsList,
            longs(&[3, 2, 1, 20, 31, 21, 32, 40, 50, 44, 57]),
        ),
        (OpcodeKind::MapTable, table),
        (OpcodeKind::GainMap, gains),
    ]
}

/// The bytes of `kind` in [`whole`], changed by `change`, read.
fn changed(kind: OpcodeKind, change: impl FnOnce(&mut Vec<u8>)) -> Option<OpcodeParameters> {
    let mut bytes = whole().into_iter().find(|row| row.0 == kind).unwrap().1;
    change(&mut bytes);
    read(kind, &bytes)
}

/// Writes `number` in place of the LONG that starts at byte `at`.
fn put(at: usize, number: u32) -> impl FnOnce(&mut Vec<u8>) {
    move |bytes| bytes[at..at + 4].copy_from_slice(&number.to_be_bytes())
}

/// Writes `number` in place of the DOUBLE that starts at byte `at`.
fn put_double(at: usize, number: f64) -> impl FnOnce(&mut Vec<u8>) {
    move |bytes| bytes[at..at + 8].copy_from_slice(&number.to_be_bytes())
}

fn rectangle(x: u32, y: u32, width: u32, height: u32) -> Rectangle {
    Rectangle {
        top_left: Point { x, y },
        size: Size { width, height },
    }
}

#[test]
fn a_warp_gives_each_set_and_the_center() {
    let Some(OpcodeParameters::WarpRectilinear(warp)) =
        changed(OpcodeKind::WarpRectilinear, |_| {})
    else {
        panic!("no warp");
    };
    let sets: Vec<_> = warp
        .coefficients()
        .iter()
        .map(|set| (set.radial(), set.tangential()))
        .collect();
    assert_eq!(
        sets,
        [
            ([1.0, 2.0, 3.0, 4.0], [5.0, 6.0]),
            ([7.0, 8.0, 9.0, 10.0], [11.0, 12.0]),
        ]
    );
    assert_eq!((warp.center_x(), warp.center_y()), (13.0, 14.0));
}

#[test]
fn a_vignette_gives_its_coefficients_and_the_center() {
    let Some(OpcodeParameters::FixVignetteRadial(vignette)) =
        changed(OpcodeKind::FixVignetteRadial, |_| {})
    else {
        panic!("no vignette");
    };
    assert_eq!(vignette.coefficients(), [1.0, 2.0, 3.0, 4.0, 5.0]);
    assert_eq!((vignette.center_x(), vignette.center_y()), (6.0, 7.0));
}

#[test]
fn bad_pixels_are_a_constant_or_places() {
    let Some(OpcodeParameters::FixBadPixelsConstant(fix)) =
        changed(OpcodeKind::FixBadPixelsConstant, |_| {})
    else {
        panic!("no constant");
    };
    assert_eq!((fix.constant(), fix.bayer_phase()), (9, 2));

    let Some(OpcodeParameters::FixBadPixelsList(fix)) =
        changed(OpcodeKind::FixBadPixelsList, |_| {})
    else {
        panic!("no list");
    };
    assert_eq!(fix.bayer_phase(), 3);
    assert_eq!(
        fix.points(),
        [Point { x: 31, y: 20 }, Point { x: 32, y: 21 }]
    );
    assert_eq!(fix.rectangles(), [rectangle(50, 40, 7, 4)]);
}

#[test]
fn a_table_gives_its_area_and_its_entries() {
    let Some(OpcodeParameters::MapTable(map)) = changed(OpcodeKind::MapTable, |_| {}) else {
        panic!("no table");
    };
    let area = map.area();
    assert_eq!(area.rectangle(), rectangle(2, 1, 20, 10));
    assert_eq!((area.first_plane(), area.plane_count()), (3, 4));
    assert_eq!((area.row_pitch(), area.column_pitch()), (5, 6));
    assert_eq!(map.table(), [7, 256, 0xFFFE]);
}

#[test]
fn an_area_takes_every_row_and_column_of_its_pitch_and_its_planes() {
    let Some(OpcodeParameters::MapTable(map)) = changed(OpcodeKind::MapTable, |_| {}) else {
        panic!("no table");
    };
    let taken = |at: &dyn Fn(u32) -> Option<u32>| -> Vec<u32> {
        (0..40).filter(|&place| at(place).is_some()).collect()
    };
    let area = map.area();
    assert_eq!(taken(&|x| area.plane_at(x, 1, 3)), [2, 8, 14, 20]);
    assert_eq!(taken(&|y| area.plane_at(2, y, 3)), [1, 6]);
    let planes: Vec<_> = (0..9)
        .filter_map(|plane| area.plane_at(2, 1, plane))
        .collect();
    assert_eq!(planes, [0, 1, 2, 3]);
    assert_eq!(area.plane_at(2, 1, 6), Some(3));
}

#[test]
fn a_kind_with_no_variant_has_no_parameters() {
    let read_ones: Vec<_> = whole().into_iter().map(|(kind, _)| kind.to_id()).collect();
    for id in (0..=15).filter(|id| !read_ones.contains(id)) {
        for len in [0, 8, 16, 32, 56] {
            assert_eq!(
                Opcode::new(id, [1, 3, 0, 0], vec![0; len]).parameters(),
                None
            );
        }
    }
}

#[test]
fn the_version_and_the_flags_change_no_parameters() {
    for (kind, bytes) in whole() {
        let expected = read(kind, &bytes);
        assert!(expected.is_some(), "{kind}");
        let opcode = Opcode::new(kind.to_id(), [0; 4], bytes).with_flags(3);
        assert_eq!(opcode.parameters(), expected, "{kind}");
    }
}

#[test]
fn parameters_of_another_length_are_not_read() {
    for (kind, bytes) in whole() {
        for len in 0..bytes.len() {
            assert_eq!(read(kind, &bytes[..len]), None, "{kind}, {len}");
        }
        for more in [1, 2, 4, 8, 48] {
            let mut bytes = bytes.clone();
            bytes.resize(bytes.len() + more, 0);
            assert_eq!(read(kind, &bytes), None, "{kind}, {more} more");
        }
    }
}

#[test]
fn a_count_of_billions_is_refused_and_takes_no_memory() {
    let most = u32::MAX;
    for (kind, at) in [
        (OpcodeKind::WarpRectilinear, 0),
        (OpcodeKind::FixBadPixelsList, 4),
        (OpcodeKind::FixBadPixelsList, 8),
        (OpcodeKind::MapTable, 32),
        (OpcodeKind::GainMap, 32),
        (OpcodeKind::GainMap, 36),
        (OpcodeKind::GainMap, 72),
    ] {
        assert_eq!(changed(kind, put(at, most)), None, "{kind}, {at}");
    }
    // The three counts of a gain map multiplied pass the largest `u64`.
    let all = changed(OpcodeKind::GainMap, |bytes| {
        for at in [32, 36, 72] {
            put(at, most)(bytes);
        }
    });
    assert_eq!(all, None);
}

#[test]
fn numbers_with_no_meaning_are_refused() {
    use OpcodeKind::{FixBadPixelsList, FixVignetteRadial, GainMap, MapTable, WarpRectilinear};
    // A bottom above the top, and a right left of the left.
    for kind in [MapTable, GainMap] {
        assert_eq!(changed(kind, put(8, 0)), None, "{kind}");
        assert_eq!(changed(kind, put(12, 1)), None, "{kind}");
        // An area of no row is one.
        assert!(changed(kind, put(8, 1)).is_some(), "{kind}");
        // A row pitch of zero, and a column pitch.
        assert_eq!(changed(kind, put(24, 0)), None, "{kind}");
        assert_eq!(changed(kind, put(28, 0)), None, "{kind}");
    }
    assert_eq!(changed(FixBadPixelsList, put(36, 39)), None);
    // A warp of no set, which its center alone would fill.
    let mut none = longs(&[0]);
    none.extend(doubles(&[0.5, 0.5]));
    assert_eq!(read(WarpRectilinear, &none), None);
    // A table of no entry.
    let table = changed(MapTable, |bytes| {
        put(32, 0)(bytes);
        bytes.truncate(36);
    });
    assert_eq!(table, None);
    // A gain map of no row of points, of no column and of no plane.
    for at in [32, 36, 72] {
        let map = changed(GainMap, |bytes| {
            put(at, 0)(bytes);
            bytes.truncate(76);
        });
        assert_eq!(map, None, "{at}");
    }
    for at in [40, 48] {
        for spacing in [0.0, -0.0, -0.5] {
            assert_eq!(changed(GainMap, put_double(at, spacing)), None, "{at}");
        }
    }
    for number in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for (kind, places) in [
            (WarpRectilinear, (4..116).step_by(8)),
            (FixVignetteRadial, (0..56).step_by(8)),
            (GainMap, (40..72).step_by(8)),
        ] {
            for at in places {
                assert_eq!(changed(kind, put_double(at, number)), None, "{kind}, {at}");
            }
        }
        for at in [76, 80] {
            let gain = (number as f32).to_bits();
            assert_eq!(changed(GainMap, put(at, gain)), None, "{at}");
        }
    }
}

#[test]
fn the_debug_text_counts_the_long_lists() {
    let text = |kind| match changed(kind, |_| {}).unwrap() {
        OpcodeParameters::FixBadPixelsList(fix) => format!("{fix:?}"),
        OpcodeParameters::MapTable(map) => format!("{map:?}"),
        OpcodeParameters::GainMap(map) => format!("{map:?}"),
        other => panic!("{other:?}"),
    };
    assert_eq!(
        text(OpcodeKind::FixBadPixelsList),
        "FixBadPixelsList { bayer_phase: 3, points: 2, rectangles: 1 }"
    );
    assert!(text(OpcodeKind::MapTable).ends_with(", table: 3 }"));
    assert!(text(OpcodeKind::GainMap).ends_with(
        ", size: Size { width: 2, height: 1 }, spacing_x: 0.25, spacing_y: 0.5, \
         origin_x: 0.125, origin_y: 0.0, gains_per_point: 1, gains: 2 }"
    ));
}
