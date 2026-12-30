// SPDX-License-Identifier: GPL-3.0-or-later

//! The directories of each downloaded JPEG sample, with how many of
//! each one's entries are listed and left out.
//! `every_samples_entries_are_its_directories_with_their_counts` checks
//! them.

use crate::support::samples::SampleEntries;

/// The entries of every camera JPEG sample, each directory in the order the
/// reader finds it with its entries listed and left out, a Nikon, Sony
/// or Canon MakerNote's directories after the Exif segment's and before the MP
/// Index. The Canon files' counts are by the walk of `metadata.rs`. The others
/// were checked on 9 November 2026 against a walker of my
/// own, written from the TIFF 6.0 and Exif standards and the format notes,
/// which found the same directories with the same number of entries in
/// each, though it lists some in another order.
pub(crate) const ENTRIES: &[SampleEntries] = &[
    SampleEntries {
        file: "sony-ilce-7m3.jpg",
        directories: &[
            ("IFD0", 13, 0),
            ("Exif", 41, 0),
            ("IFD1", 13, 0),
            ("Interop", 2, 0),
            ("GPS", 4, 0),
            ("MakerNote", 102, 0),
            ("MP Index", 3, 0),
        ],
        deciphered: (12, 0),
    },
    SampleEntries {
        file: "sony-ilce-7rm2.jpg",
        directories: &[
            ("IFD0", 12, 0),
            ("Exif", 38, 0),
            ("IFD1", 13, 0),
            ("Interop", 2, 0),
            ("MakerNote", 97, 0),
            ("MP Index", 3, 0),
        ],
        deciphered: (12, 0),
    },
    SampleEntries {
        file: "sony-dsc-rx100m4.jpg",
        directories: &[
            ("IFD0", 14, 0),
            ("Exif", 37, 0),
            ("IFD1", 15, 0),
            ("Interop", 2, 0),
            ("MakerNote", 93, 0),
            ("MP Index", 3, 0),
        ],
        deciphered: (10, 0),
    },
    SampleEntries {
        file: "sony-ilce-6000.jpg",
        directories: &[
            ("IFD0", 12, 0),
            ("Exif", 38, 0),
            ("IFD1", 13, 0),
            ("Interop", 2, 0),
            ("MakerNote", 93, 1),
            ("MP Index", 3, 0),
        ],
        deciphered: (12, 0),
    },
    SampleEntries {
        file: "sony-dslr-a100.jpg",
        directories: &[
            ("IFD0", 12, 0),
            ("Exif", 36, 0),
            ("IFD1", 8, 0),
            ("Interop", 2, 0),
            ("MakerNote", 28, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "nikon-d5300.jpg",
        directories: &[
            ("IFD0", 11, 0),
            ("Exif", 41, 0),
            ("IFD1", 7, 0),
            ("Interop", 2, 0),
            ("GPS", 1, 0),
            ("MakerNote", 58, 0),
            ("MP Index", 3, 0),
        ],
        deciphered: (3, 0),
    },
    SampleEntries {
        file: "nikon-d70.jpg",
        directories: &[
            ("IFD0", 10, 0),
            ("Exif", 39, 0),
            ("IFD1", 7, 0),
            ("MakerNote", 42, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "nikon-e800.jpg",
        directories: &[
            ("IFD0", 11, 0),
            ("Exif", 24, 0),
            ("IFD1", 6, 0),
            ("Interop", 2, 0),
            ("MakerNote", 11, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "nikon-e900.jpg",
        directories: &[
            ("IFD0", 11, 0),
            ("Exif", 18, 0),
            ("IFD1", 6, 0),
            ("MakerNote", 5, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "nikon-e950.jpg",
        directories: &[
            ("IFD0", 11, 0),
            ("Exif", 24, 0),
            ("IFD1", 6, 0),
            ("Interop", 2, 0),
            ("MakerNote", 11, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "canon-powershot-g7x.jpg",
        directories: &[
            ("IFD0", 13, 0),
            ("Exif", 35, 0),
            ("IFD1", 6, 0),
            ("Interop", 4, 0),
            ("GPS", 1, 0),
            ("MakerNote", 31, 0),
            ("MP Index", 3, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "canon-eos-350d.jpg",
        directories: &[
            ("IFD0", 9, 0),
            ("Exif", 28, 0),
            ("IFD1", 6, 0),
            ("Interop", 2, 0),
            ("MakerNote", 24, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "canon-powershot-a620.jpg",
        directories: &[
            ("IFD0", 9, 0),
            ("Exif", 31, 0),
            ("IFD1", 6, 0),
            ("Interop", 4, 0),
            ("MakerNote", 19, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "canon-powershot-sx260-hs-one-area.jpg",
        directories: &[
            ("IFD0", 11, 0),
            ("Exif", 33, 0),
            ("IFD1", 6, 0),
            ("Interop", 4, 0),
            ("GPS", 6, 0),
            ("MakerNote", 29, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "canon-powershot-sx260-hs-nine-areas.jpg",
        directories: &[
            ("IFD0", 11, 0),
            ("Exif", 33, 0),
            ("IFD1", 6, 0),
            ("Interop", 4, 0),
            ("GPS", 6, 0),
            ("MakerNote", 29, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "canon-eos-m10.jpg",
        directories: &[
            ("IFD0", 13, 0),
            ("Exif", 42, 0),
            ("IFD1", 6, 0),
            ("Interop", 4, 0),
            ("GPS", 1, 0),
            ("MakerNote", 46, 0),
            ("MP Index", 3, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "canon-eos-250d.jpg",
        directories: &[
            ("IFD0", 12, 0),
            ("Exif", 41, 0),
            ("IFD1", 6, 0),
            ("Interop", 2, 0),
            ("GPS", 1, 0),
            ("MakerNote", 52, 0),
            ("MP Index", 3, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "canon-eos-r6.jpg",
        directories: &[
            ("IFD0", 12, 0),
            ("Exif", 41, 0),
            ("IFD1", 6, 0),
            ("Interop", 2, 0),
            ("GPS", 1, 0),
            ("MakerNote", 55, 0),
            ("MP Index", 3, 0),
        ],
        deciphered: (0, 0),
    },
];
