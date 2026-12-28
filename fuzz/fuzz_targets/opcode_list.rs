// SPDX-License-Identifier: GPL-3.0-or-later

//! An opcode list of a DNG on arbitrary bytes, checked against the bytes it was
//! read from.

#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| raw_files::fuzzing::opcode_list(data));
