// SPDX-License-Identifier: MIT OR Apache-2.0

//! An IIM block on arbitrary bytes: the dataset reader, and every dataset
//! and IPTC Core value of the block read.

#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| raw_files::fuzzing::iim(data));
