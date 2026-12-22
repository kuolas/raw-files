// SPDX-License-Identifier: GPL-3.0-or-later

//! A camera file's raw data, decoded from arbitrary bytes, and the image
//! checked against what its docs promise.

#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| raw_files::fuzzing::raw_image(data));
