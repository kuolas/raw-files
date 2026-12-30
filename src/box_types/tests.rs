// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeSet;

use super::{canon, extended, iso};
use crate::cr3_builder;

#[test]
fn every_constant_is_the_four_characters_it_is_named_after() {
    // Pinned, so that a type added or lost is seen.
    assert_eq!((iso::ALL.len(), canon::ALL.len()), (14, 13));
    let mut seen = BTreeSet::new();
    for (name, box_type) in iso::ALL {
        // The standard's types raw-files reads are in small letters.
        assert_eq!(box_type.to_string(), name.to_ascii_lowercase());
        assert!(seen.insert(box_type), "{name} twice");
    }
    for (name, box_type) in canon::ALL {
        assert_eq!(box_type.to_string(), *name);
        assert!(seen.insert(box_type), "{name} twice");
    }
}

/// The builder's bytes are written apart from the constants.
#[test]
fn every_extended_type_is_the_one_the_notes_give() {
    assert_eq!(extended::CANON, cr3_builder::CANON);
    assert_eq!(extended::CANON_PREVIEW, cr3_builder::PREVIEW);
    assert_eq!(extended::XMP, cr3_builder::XMP);
    for (page, bytes) in [
        ("cr3/container-and-previews.md", extended::CANON),
        ("cr3/container-and-previews.md", extended::CANON_PREVIEW),
        ("cr3/makernote-and-metadata.md", extended::XMP),
    ] {
        let Some(notes) = crate::testing::format_notes(page) else {
            return;
        };
        let digits: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
        assert!(notes.replace('-', "").contains(&digits), "{digits}");
    }
}
