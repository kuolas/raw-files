// SPDX-License-Identifier: GPL-3.0-or-later

//! The values of a raw image built from arbitrary bytes, as a program
//! builds them, and every getter of each one that is accepted.

#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| raw_files::fuzzing::raw_image_values(data));
