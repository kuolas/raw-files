// SPDX-License-Identifier: GPL-3.0-or-later

//! The boxes of a file built from boxes, on arbitrary bytes: the walk over
//! them, with the boxes it lists checked against their docs.

#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| raw_files::fuzzing::file_boxes(data));
