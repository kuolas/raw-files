// SPDX-License-Identifier: GPL-3.0-or-later

//! A directory of Canon's MakerNote, on arbitrary bytes: its records and
//! its values read into the metadata.

#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| raw_files::fuzzing::canon_makernote(data));
