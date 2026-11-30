// SPDX-License-Identifier: MIT OR Apache-2.0

//! The ciphers on arbitrary bytes: Sony's substitution, and Nikon's key
//! searched for in clues and its records decrypted.

#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| raw_files::fuzzing::decipher(data));
