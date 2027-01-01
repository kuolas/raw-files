// SPDX-License-Identifier: GPL-3.0-or-later

//! The slices of a High Efficiency stream, decoded from arbitrary bytes, and the
//! image checked against what the decoder's docs promise.

#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| raw_files::fuzzing::high_efficiency(data));
