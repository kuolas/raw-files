// SPDX-License-Identifier: GPL-3.0-or-later

//! The file handle on arbitrary bytes: opening, detection, the metadata,
//! the focus points and the layout placed on a preview, the previews and
//! reading each one, and the entries and reading each one's value.

#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| raw_files::fuzzing::open(data));
