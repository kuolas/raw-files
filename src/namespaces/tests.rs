// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn each_namespace_ends_in_a_character_no_local_name_holds() {
    // XMP Part 1, §6.2, advises a slash or a number sign at the end, so
    // that a URI and a local name joined do not run together.
    for uri in [XMP, DC, XMP_RIGHTS, PHOTOSHOP, IPTC_CORE, RDF] {
        assert!(uri.ends_with('/') || uri.ends_with('#'), "{uri}");
    }
}

#[test]
fn the_namespaces_are_distinct() {
    let all = [XMP, DC, XMP_RIGHTS, PHOTOSHOP, IPTC_CORE, XML, RDF];
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            assert_ne!(a, b);
        }
    }
}
