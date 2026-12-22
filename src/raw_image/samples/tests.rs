// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::size;

const fn assert_traits<T: Send + Sync + Clone + 'static>() {}
const _: () = assert_traits::<Samples>();

#[test]
fn samples_give_their_count_and_their_numbers() {
    let samples = Samples::U16(vec![1, 2, u16::MAX]);
    assert_eq!(samples.len(), 3);
    assert!(!samples.is_empty());
    assert_eq!(samples.as_u16(), Some(&[1, 2, u16::MAX][..]));

    let none = Samples::U16(Vec::new());
    assert_eq!(none.len(), 0);
    assert!(none.is_empty());
    assert_eq!(none.as_u16(), Some(&[][..]));
}

#[test]
fn samples_are_equal_when_every_number_is() {
    assert_eq!(Samples::U16(vec![1, 2]), Samples::U16(vec![1, 2]));
    assert_ne!(Samples::U16(vec![1, 2]), Samples::U16(vec![2, 1]));
}

#[test]
fn debug_prints_no_sample() {
    let million = Samples::U16(vec![7; 1_000_000]);
    assert_eq!(format!("{million:?}"), "U16 { len: 1000000, .. }");
}

#[test]
fn a_grid_of_the_largest_sides_does_not_overflow() {
    let samples = Samples::U16(vec![0; 4]);
    assert_eq!(
        samples.check_grid(size(u32::MAX, u32::MAX)),
        Err(ValueError::SampleCountMismatch)
    );
}
