// SPDX-License-Identifier: GPL-3.0-or-later

//! The rows of a lossless JPEG, decoded from arbitrary bytes, and checked against
//! what its headers and the decoder's docs promise.

#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| raw_files::fuzzing::lossless_jpeg(data));
