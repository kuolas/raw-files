// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

const fn assert_traits<T: Send + Sync + Clone + 'static>() {}
const _: () = assert_traits::<RawDamage>();

#[test]
fn damage_gives_back_its_counts_and_its_place() {
    let damage = RawDamage::new(3, 700).unwrap();
    assert_eq!(damage.out_of_range_samples(), 3);
    assert_eq!(damage.missing_samples(), 700);
    assert_eq!(damage.offset(), None);

    let placed = damage.clone().with_offset(0);
    assert_eq!(placed.offset(), Some(0));
    assert_ne!(placed, damage);
}

#[test]
fn one_kind_of_damage_is_enough() {
    assert!(RawDamage::new(1, 0).is_ok());
    assert!(RawDamage::new(0, 1).is_ok());
}

#[test]
fn damage_to_no_sample_is_refused() {
    assert_eq!(RawDamage::new(0, 0), Err(ValueError::NoDamagedSamples));
}
