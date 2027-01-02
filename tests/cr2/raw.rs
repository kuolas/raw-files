// SPDX-License-Identifier: GPL-3.0-or-later

//! What reading the raw data of each downloaded CR2 sample must give.
//! `every_cr2_samples_raw_data_decodes_or_is_refused_by_name` checks it.
//!
//! The samples of each mosaic are those that LibRaw's `unprocessed_raw` gives, run as a
//! program, bit for bit. The hashes are in the CR2 notes too
//! (`docs/formats/cr2/test-data.md`).

use crate::support::samples::refusals::CANON_SMALL_RAW;
use crate::support::samples::{Raw, SampleMosaic, SampleRaw};

/// The raw data of every CR2 sample. The small raws are not decoded yet. The
/// levels and the gains are those that ExifTool gives, run as a reader.
pub(crate) const RAW: &[SampleRaw] = &[
    // raw.pixls.us 2102
    SampleRaw {
        file: "canon-eos-40d-small-raw.cr2",
        raw: Raw::Unsupported(CANON_SMALL_RAW),
    },
    // raw.pixls.us 1230
    SampleRaw {
        file: "canon-eos-digital-rebel-xt.cr2",
        raw: Raw::Mosaic(SampleMosaic {
            size: (3516, 2328),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: Some([52, 19, 3456, 2304]),
            black_levels: None,
            white_level: None,
            measured: None,
            gains: Some([1.6564885, 1.0, 2.1030533]),
            hash: 0x5f55_c21f_1b94_69ad,
            damage: None,
        }),
    },
    // raw.pixls.us 1018
    SampleRaw {
        file: "canon-eos-20d.cr2",
        raw: Raw::Mosaic(SampleMosaic {
            size: (3596, 2360),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: Some([84, 19, 3504, 2336]),
            black_levels: None,
            white_level: None,
            measured: None,
            gains: Some([1.5506994, 1.0, 2.1739511]),
            hash: 0x20bf_cfd0_3ec3_7915,
            damage: None,
        }),
    },
    // raw.pixls.us 6457
    SampleRaw {
        file: "canon-eos-kiss-f.cr2",
        raw: Raw::Mosaic(SampleMosaic {
            size: (3948, 2622),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: Some([52, 23, 3888, 2592]),
            black_levels: Some(([255.5; 4], [1022.0, 1022.0, 1021.0, 1021.0])),
            white_level: Some((None, 16383.0)),
            measured: None,
            gains: Some([1.7070125, 1.0, 1.8136407]),
            hash: 0x7b75_cc38_8ef0_9535,
            damage: None,
        }),
    },
    // raw.pixls.us 1794
    SampleRaw {
        file: "canon-eos-50d-small-raw.cr2",
        raw: Raw::Unsupported(CANON_SMALL_RAW),
    },
    // raw.pixls.us 1767
    SampleRaw {
        file: "canon-powershot-g12.cr2",
        raw: Raw::Mosaic(SampleMosaic {
            size: (3744, 2784),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: Some([72, 24, 3648, 2736]),
            black_levels: Some(([128.0; 4], [128.0; 4])),
            white_level: Some((None, 11202.0)),
            measured: None,
            gains: Some([1.6681665, 1.0, 2.1619797]),
            hash: 0xd5e2_266b_d066_5db0,
            damage: None,
        }),
    },
    // raw.pixls.us 2101
    SampleRaw {
        file: "canon-eos-40d.cr2",
        raw: Raw::Mosaic(SampleMosaic {
            size: (3944, 2622),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([40, 23, 3888, 2592]),
            black_levels: Some(([1023.0; 4], [1023.0; 4])),
            white_level: None,
            measured: None,
            gains: Some([1.6404783, 1.0, 1.913749]),
            hash: 0xd546_7de0_da70_ff47,
            damage: None,
        }),
    },
    // raw.pixls.us 760
    SampleRaw {
        file: "canon-powershot-g9.cr2",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4104, 3048),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: Some([64, 24, 4000, 3000]),
            black_levels: None,
            white_level: None,
            measured: None,
            gains: Some([2.0601416, 1.0, 1.976415]),
            hash: 0xee20_d244_64ec_8952,
            damage: None,
        }),
    },
    // raw.pixls.us 1793
    SampleRaw {
        file: "canon-eos-50d-medium-raw.cr2",
        raw: Raw::Unsupported(CANON_SMALL_RAW),
    },
    // raw.pixls.us 1357
    SampleRaw {
        file: "canon-powershot-s100.cr2",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4160, 3124),
            bit_depth: 12,
            pattern: "GBRG",
            default_crop: Some([128, 35, 4000, 3000]),
            black_levels: Some(([128.0; 4], [128.0; 4])),
            white_level: Some((None, 11905.0)),
            measured: None,
            gains: Some([2.1641026, 1.0, 2.3987179]),
            hash: 0x0f16_9e95_92e6_4275,
            damage: None,
        }),
    },
    // raw.pixls.us 1065
    SampleRaw {
        file: "canon-eos-7d-mark-ii-medium-raw.cr2",
        raw: Raw::Unsupported(CANON_SMALL_RAW),
    },
    // raw.pixls.us 1744
    SampleRaw {
        file: "canon-eos-1100d.cr2",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4352, 2874),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([72, 23, 4272, 2848]),
            black_levels: Some(([2047.0; 4], [2047.0; 4])),
            white_level: Some((None, 11222.0)),
            measured: None,
            gains: Some([2.8291016, 1.0, 1.2529297]),
            hash: 0xfcd2_debb_d036_fdd6,
            damage: None,
        }),
    },
    // raw.pixls.us 1277
    SampleRaw {
        file: "canon-powershot-g7-x.cr2",
        raw: Raw::Mosaic(SampleMosaic {
            size: (5632, 3710),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: Some([132, 40, 5472, 3648]),
            black_levels: Some(([512.0; 4], [512.0; 4])),
            white_level: Some((None, 10249.0)),
            measured: None,
            gains: Some([2.1104784, 1.0, 1.7152619]),
            hash: 0xe47b_2d8a_2566_9a60,
            damage: None,
        }),
    },
    // raw.pixls.us 1758
    SampleRaw {
        file: "canon-eos-m10.cr2",
        raw: Raw::Mosaic(SampleMosaic {
            size: (5280, 3528),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([84, 62, 5184, 3456]),
            black_levels: Some(([2048.0; 4], [2048.0; 4])),
            white_level: Some((None, 10598.0)),
            measured: None,
            gains: Some([2.0936456, 1.0, 1.613155]),
            hash: 0x312a_4709_2c94_f887,
            damage: None,
        }),
    },
    // raw.pixls.us 983
    SampleRaw {
        file: "canon-eos-5d-mark-iv.cr2",
        raw: Raw::Mosaic(SampleMosaic {
            size: (6880, 4544),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([148, 54, 6720, 4480]),
            black_levels: Some(([512.0; 4], [511.0, 512.0, 511.0, 512.0])),
            white_level: Some((None, 14008.0)),
            measured: None,
            gains: Some([1.984375, 1.0, 1.4755859]),
            hash: 0xa2e7_761f_ff0d_4b9a,
            damage: None,
        }),
    },
    // raw.pixls.us 980
    SampleRaw {
        file: "canon-eos-5d-mark-iv-dual-pixel-raw.cr2",
        raw: Raw::Mosaic(SampleMosaic {
            size: (6880, 4544),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([148, 54, 6720, 4480]),
            black_levels: Some(([512.0; 4], [511.0, 512.0, 511.0, 512.0])),
            white_level: Some((None, 14008.0)),
            measured: None,
            gains: Some([1.9658203, 1.0, 1.4882813]),
            hash: 0xf62e_e9b9_6976_b2cf,
            damage: None,
        }),
    },
];

/// The second raw frame of the one sample that has one. Every other sample has one frame.
pub(crate) const SECOND_FRAMES: &[SampleRaw] = &[
    // raw.pixls.us 980
    SampleRaw {
        file: "canon-eos-5d-mark-iv-dual-pixel-raw.cr2",
        raw: Raw::Mosaic(SampleMosaic {
            size: (6880, 4544),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([148, 54, 6720, 4480]),
            black_levels: Some(([512.0; 4], [511.0, 512.0, 511.0, 512.0])),
            white_level: Some((None, 14008.0)),
            measured: None,
            gains: Some([1.9658203, 1.0, 1.4882813]),
            hash: 0x01cd_172c_138c_0a11,
            damage: None,
        }),
    },
];
