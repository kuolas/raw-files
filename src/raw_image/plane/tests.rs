// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::size;

const fn assert_traits<T: Send + Sync + Clone + 'static>() {}
const _: () = assert_traits::<Plane>();

#[test]
fn a_plane_gives_back_its_size_and_its_samples() {
    let samples = Samples::U16(vec![1, 2, 3, 4, 5, 6]);
    let plane = Plane::new(size(3, 2), samples.clone()).unwrap();
    assert_eq!(plane.size(), size(3, 2));
    assert_eq!(plane.samples(), &samples);
    assert_eq!(plane.into_samples(), samples);
}

#[test]
fn taking_the_samples_out_copies_nothing() {
    let numbers = vec![1, 2, 3, 4];
    let address = numbers.as_ptr();
    let plane = Plane::new(size(2, 2), Samples::U16(numbers)).unwrap();
    let Samples::U16(numbers) = plane.into_samples();
    assert_eq!(numbers.as_ptr(), address);
}

#[test]
fn a_side_of_zero_is_refused_before_the_count() {
    // With no sample at all, the count of 0 would be right.
    for sides in [size(0, 2), size(2, 0), size(0, 0)] {
        for samples in [vec![], vec![1]] {
            assert_eq!(
                Plane::new(sides, Samples::U16(samples)),
                Err(ValueError::ZeroGridSide),
                "{sides:?}"
            );
        }
    }
}

#[test]
fn a_count_other_than_the_sizes_is_refused() {
    for count in [0, 5, 7] {
        assert_eq!(
            Plane::new(size(3, 2), Samples::U16(vec![0; count])),
            Err(ValueError::SampleCountMismatch),
            "{count}"
        );
    }
}
