// SPDX-License-Identifier: MIT OR Apache-2.0

//! Nikon's plain record of menu settings, 0x004E, on arbitrary bytes: its
//! head and records read, each setting named for the body the first byte
//! picks.

#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| raw_files::fuzzing::menu_settings(data));
