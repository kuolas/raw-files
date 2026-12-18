// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn new_options_have_the_default_limits() {
    assert_eq!(Options::new().limits(), Limits::default());
    assert_eq!(Options::default().limits(), Limits::default());
}

#[test]
fn limits_reads_back_what_with_limits_set() {
    let limits = Limits::default().with_max_ifds(3).with_max_value_bytes(64);
    let options = Options::new().with_limits(limits);
    assert_eq!(options.limits(), limits);
    // A second call replaces the limits, as every `with_…` does.
    let options = options.with_limits(Limits::unlimited());
    assert_eq!(options.limits(), Limits::unlimited());
}
