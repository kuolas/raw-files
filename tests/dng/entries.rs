// SPDX-License-Identifier: GPL-3.0-or-later

//! The directories of each downloaded DNG sample, with how many of each
//! one's entries are listed and left out.
//! `every_samples_entries_are_its_directories_with_their_counts` checks
//! them.

use crate::support::samples::SampleEntries;

/// The entries of every DNG sample, each directory in the order the reader
/// finds it. The counts come from a walk of each file written apart from
/// raw-files.
pub(crate) const ENTRIES: &[SampleEntries] = &[
    SampleEntries {
        file: "canon-eos-60d-mosaic-jpeg.dng",
        directories: &[("IFD0", 41, 0), ("Exif", 11, 0)],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "canon-eos-5d-mark-iii-mosaic-jpeg.dng",
        directories: &[
            ("IFD0", 39, 0),
            ("SubIFD0", 26, 0),
            ("SubIFD1", 15, 0),
            ("Exif", 11, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "sigma-fp-8bit.dng",
        directories: &[("IFD0", 59, 0), ("Exif", 47, 0)],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "plustek-opticfilm-8100.dng",
        directories: &[("IFD0", 27, 0), ("SubIFD0", 14, 0), ("Exif", 3, 0)],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "canon-eos-1d-x-linear.dng",
        directories: &[
            ("IFD0", 36, 0),
            ("SubIFD0", 14, 0),
            ("Exif", 34, 0),
            ("GPS", 1, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "lg-h870.dng",
        directories: &[("IFD0", 47, 0), ("SubIFD0", 11, 0), ("Exif", 9, 0)],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "xiaomi-hm-note-1lte.dng",
        directories: &[("IFD0", 32, 0), ("Exif", 6, 0)],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "leica-m8.dng",
        directories: &[("IFD0", 40, 0), ("SubIFD0", 22, 0), ("Exif", 20, 0)],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "raspberry-pi-imx477.dng",
        directories: &[("IFD0", 42, 0)],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "blackmagic-micro-cinema-camera-lossless.dng",
        directories: &[("IFD0", 36, 0)],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "blackmagic-micro-cinema-camera-lossy.dng",
        directories: &[("IFD0", 36, 0)],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "yi-yiac-3-dng-1.0.dng",
        directories: &[("IFD0", 33, 0), ("SubIFD0", 23, 0), ("Exif", 13, 0)],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "samsung-galaxy-s23.dng",
        directories: &[
            ("IFD0", 48, 0),
            ("SubIFD0", 11, 0),
            ("Exif", 12, 0),
            ("GPS", 7, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "apple-iphone-12-pro.dng",
        directories: &[
            ("IFD0", 31, 0),
            ("SubIFD0", 18, 0),
            ("SubIFD1", 12, 0),
            ("Exif", 31, 0),
            ("GPS", 14, 0),
        ],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "gopro-hero7-black.gpr",
        directories: &[("IFD0", 57, 0), ("Exif", 27, 0)],
        deciphered: (0, 0),
    },
    SampleEntries {
        file: "nikon-d80-converted.dng",
        directories: &[
            ("IFD0", 52, 0),
            ("SubIFD0", 27, 0),
            ("SubIFD1", 20, 0),
            ("Exif", 36, 0),
            ("MakerNote", 54, 0),
            ("MakerNote 0x0011", 7, 0),
        ],
        // ShotInfo, ColorBalance and LensData, by the key the MakerNote gives.
        deciphered: (3, 0),
    },
];
