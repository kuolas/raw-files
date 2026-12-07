// SPDX-License-Identifier: GPL-3.0-or-later

//! A Z body's menu block, decrypted, on arbitrary bytes: checked against
//! the plain values the input gives, and each setting of the layout the
//! first byte picks read and named.

#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| raw_files::fuzzing::menu_block(data));
