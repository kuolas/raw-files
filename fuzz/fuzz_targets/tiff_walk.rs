// SPDX-License-Identifier: GPL-3.0-or-later

//! The TIFF reader on arbitrary bytes: the header, the walk, and every
//! value of every IFD found.

#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| raw_files::fuzzing::tiff_walk(data));
