// SPDX-License-Identifier: GPL-3.0-or-later

//! An XMP packet on arbitrary bytes: the XML reader, the RDF walk, and
//! every value of the packet read, through each getter.

#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| raw_files::fuzzing::xmp(data));
