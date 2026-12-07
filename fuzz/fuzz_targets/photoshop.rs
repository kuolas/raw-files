// SPDX-License-Identifier: GPL-3.0-or-later

//! A list of Photoshop's image resources on arbitrary bytes: the walk that
//! finds the IIM block, and the block read as the `iim` target reads one.

#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| raw_files::fuzzing::photoshop(data));
