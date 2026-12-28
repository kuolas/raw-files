// SPDX-License-Identifier: GPL-3.0-or-later

//! What reading the raw data of each downloaded DNG sample must give.
//! `every_dng_samples_raw_data_decodes_or_is_refused_by_name` checks them, and
//! `every_dng_mosaic_gives_the_active_area_its_file_records` the active areas.

use crate::support::samples::refusals::{DNG_LINEAR_RAW, DNG_OTHER_JPEG, DNG_UNCOMPRESSED_MOSAIC};
use crate::support::samples::{Raw, SampleMosaic, SampleRaw};

/// The raw data of every DNG sample. The hashes are those of the samples that
/// LibRaw 0.22.3 gives, run on each file by hand. The levels and the gains are
/// those of the files' tags, from a walk of each file written apart from
/// raw-files.
pub(crate) const RAW: &[SampleRaw] = &[
    SampleRaw {
        file: "canon-eos-60d-mosaic-jpeg.dng",
        raw: Raw::Mosaic(SampleMosaic {
            size: (960, 540),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([0, 0, 960, 540]),
            black_levels: Some(([2048.0; 4], [2048.0; 4])),
            white_level: Some((15_000.0, 15_000.0)),
            measured: None,
            gains: Some([2.338_046, 1.0, 1.416_357]),
            hash: 0x1f0d_5722_54f8_1c21,
            damage: None,
        }),
    },
    SampleRaw {
        file: "canon-eos-5d-mark-iii-mosaic-jpeg.dng",
        raw: Raw::Mosaic(SampleMosaic {
            size: (1920, 1080),
            bit_depth: 16,
            pattern: "RGGB",
            default_crop: Some([8, 8, 1904, 1064]),
            black_levels: Some(([2047.0; 4], [2047.0; 4])),
            white_level: Some((5586.0, 5586.0)),
            measured: None,
            gains: Some([2.251_344_7, 1.0, 1.419_291_3]),
            hash: 0xec88_ca51_1154_e121,
            damage: None,
        }),
    },
    SampleRaw {
        file: "sigma-fp-8bit.dng",
        raw: Raw::Unsupported(DNG_UNCOMPRESSED_MOSAIC),
    },
    SampleRaw {
        file: "plustek-opticfilm-8100.dng",
        raw: Raw::Unsupported(DNG_LINEAR_RAW),
    },
    SampleRaw {
        file: "canon-eos-1d-x-linear.dng",
        raw: Raw::Unsupported(DNG_LINEAR_RAW),
    },
    SampleRaw {
        file: "lg-h870.dng",
        raw: Raw::Unsupported(DNG_UNCOMPRESSED_MOSAIC),
    },
    SampleRaw {
        file: "xiaomi-hm-note-1lte.dng",
        raw: Raw::Unsupported(DNG_UNCOMPRESSED_MOSAIC),
    },
    SampleRaw {
        file: "leica-m8.dng",
        raw: Raw::Unsupported(DNG_UNCOMPRESSED_MOSAIC),
    },
    SampleRaw {
        file: "raspberry-pi-imx477.dng",
        raw: Raw::Unsupported(DNG_UNCOMPRESSED_MOSAIC),
    },
    SampleRaw {
        file: "blackmagic-micro-cinema-camera-lossless.dng",
        raw: Raw::Mosaic(SampleMosaic {
            size: (1952, 1104),
            bit_depth: 16,
            pattern: "GBRG",
            default_crop: Some([16, 12, 1920, 1080]),
            black_levels: Some(([256.0; 4], [256.0; 4])),
            // The table's step at or below the recorded one.
            white_level: Some((51_006.0, 51_080.0)),
            measured: None,
            gains: Some([1.585_791_3, 1.0, 1.293_995_9]),
            hash: 0x4b0d_d72b_768e_6684,
            damage: None,
        }),
    },
    SampleRaw {
        file: "blackmagic-micro-cinema-camera-lossy.dng",
        raw: Raw::Unsupported(DNG_OTHER_JPEG),
    },
    SampleRaw {
        file: "yi-yiac-3-dng-1.0.dng",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4000, 3000),
            bit_depth: 16,
            pattern: "RGGB",
            default_crop: None,
            black_levels: Some(([0.0; 4], [0.0; 4])),
            white_level: Some((65_535.0, 65_535.0)),
            measured: None,
            gains: Some([2.300_781, 1.0, 1.300_780_9]),
            hash: 0x6720_51c9_9f84_2294,
            damage: None,
        }),
    },
];

/// The active area of every DNG sample with a mosaic: its left, top, width and
/// height. The two that record none give none.
pub(crate) const ACTIVE_AREAS: &[(&str, Option<[u32; 4]>)] = &[
    ("canon-eos-60d-mosaic-jpeg.dng", Some([0, 0, 960, 540])),
    (
        "canon-eos-5d-mark-iii-mosaic-jpeg.dng",
        Some([0, 0, 1920, 1080]),
    ),
    ("blackmagic-micro-cinema-camera-lossless.dng", None),
    ("yi-yiac-3-dng-1.0.dng", None),
];
