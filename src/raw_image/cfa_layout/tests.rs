// SPDX-License-Identifier: GPL-3.0-or-later

use super::CfaLayout::{
    Rectangular, StaggeredA, StaggeredB, StaggeredC, StaggeredD, StaggeredE, StaggeredF,
    StaggeredG, StaggeredH,
};
use super::*;
use crate::testing::{assert_names, assert_ordered};

const fn assert_copy<T: Send + Sync + Copy + 'static>() {}
const _: () = assert_copy::<CfaLayout>();

#[test]
fn every_layout_has_the_specifications_name_and_order() {
    let all = [
        Rectangular,
        StaggeredA,
        StaggeredB,
        StaggeredC,
        StaggeredD,
        StaggeredE,
        StaggeredF,
        StaggeredG,
        StaggeredH,
    ];
    assert_names(
        &all,
        CfaLayout::name,
        &[
            "Rectangular",
            "Staggered A",
            "Staggered B",
            "Staggered C",
            "Staggered D",
            "Staggered E",
            "Staggered F",
            "Staggered G",
            "Staggered H",
        ],
    );
    assert_ordered(&all);
}

#[test]
fn the_default_is_the_rectangular_grid() {
    assert_eq!(CfaLayout::default(), Rectangular);
}
