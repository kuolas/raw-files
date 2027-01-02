// SPDX-License-Identifier: GPL-3.0-or-later

//! What reading the raw data of each downloaded DNG sample must give.
//! `every_dng_samples_raw_data_decodes_or_is_refused_by_name` checks them, and
//! `every_dng_mosaic_gives_the_active_area_its_file_records` the active areas, and
//! `every_dng_sample_gives_the_opcode_lists_its_file_holds` the opcode lists.

use raw_files::OpcodeStage;

use crate::support::samples::refusals::{DNG_OTHER_JPEG, DNG_VC5};
use crate::support::samples::{Raw, SampleLinear, SampleMosaic, SampleRaw};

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
            white_level: Some((Some(15_000.0), 15_000.0)),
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
            white_level: Some((Some(5586.0), 5586.0)),
            measured: None,
            gains: Some([2.251_344_7, 1.0, 1.419_291_3]),
            hash: 0xec88_ca51_1154_e121,
            damage: None,
        }),
    },
    SampleRaw {
        file: "sigma-fp-8bit.dng",
        raw: Raw::Mosaic(SampleMosaic {
            size: (1936, 1090),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: Some([8, 5, 1920, 1080]),
            black_levels: Some(([256.039_06; 4], [256.039_06; 4])),
            white_level: Some((Some(4095.0), 4095.0)),
            measured: None,
            gains: Some([1.972_656_3, 1.0, 1.671_875]),
            hash: 0x2741_c8b9_d7e5_fdcd,
            damage: None,
        }),
    },
    SampleRaw {
        file: "plustek-opticfilm-8100.dng",
        raw: Raw::Monochrome(SampleLinear {
            size: (2592, 1800),
            bit_depth: 16,
            active_area: None,
            default_crop: None,
            // It records no level, so these are the specification's.
            black_level: (0.0, None),
            white_level: (65_535.0, None),
            gains: None,
            hash: 0xa59d_6300_fc6c_a589,
            damage: None,
        }),
    },
    SampleRaw {
        file: "canon-eos-1d-x-linear.dng",
        raw: Raw::Linear(SampleLinear {
            size: (644, 644),
            bit_depth: 16,
            active_area: None,
            default_crop: None,
            black_level: (0.0, Some(0.0)),
            white_level: (65_535.0, Some(65_535.0)),
            gains: Some([2.077_148_4, 1.0, 1.526_367_2]),
            hash: 0x1dfb_fac5_1c49_4a06,
            damage: None,
        }),
    },
    SampleRaw {
        file: "lg-h870.dng",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4160, 3120),
            bit_depth: 10,
            pattern: "RGGB",
            default_crop: Some([0, 0, 4160, 3120]),
            black_levels: Some(([0.0; 4], [0.0; 4])),
            white_level: Some((Some(1023.0), 1023.0)),
            measured: None,
            gains: Some([2.133_333_4, 1.0, 1.706_666_7]),
            hash: 0x05af_8af6_3342_ff42,
            damage: None,
        }),
    },
    SampleRaw {
        file: "xiaomi-hm-note-1lte.dng",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4208, 3120),
            bit_depth: 10,
            pattern: "RGGB",
            default_crop: None,
            black_levels: Some(([64.0; 4], [64.0; 4])),
            white_level: Some((Some(1023.0), 1023.0)),
            measured: None,
            gains: Some([1.854_943_4, 1.0, 1.505_797_4]),
            hash: 0x1a7d_d280_90ef_5389,
            damage: None,
        }),
    },
    SampleRaw {
        file: "leica-m8.dng",
        raw: Raw::Mosaic(SampleMosaic {
            size: (3920, 2638),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([2, 2, 3916, 2634]),
            // Not recorded, so the level to develop with is the specification's.
            black_levels: None,
            // The table's last entry.
            white_level: Some((Some(16_256.0), 16_383.0)),
            measured: None,
            gains: Some([2.045_898_4, 1.0, 1.290_527_3]),
            hash: 0x8354_ac17_b3ca_f4b8,
            damage: None,
        }),
    },
    SampleRaw {
        file: "raspberry-pi-imx477.dng",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4056, 3040),
            bit_depth: 12,
            pattern: "BGGR",
            default_crop: None,
            black_levels: Some(([256.0; 4], [256.0; 4])),
            white_level: Some((Some(4095.0), 4095.0)),
            measured: None,
            gains: Some([2.5, 1.0, 2.5]),
            hash: 0xa512_e3e3_4d46_7cb8,
            damage: None,
        }),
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
            white_level: Some((Some(51_006.0), 51_080.0)),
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
            white_level: Some((Some(65_535.0), 65_535.0)),
            measured: None,
            gains: Some([2.300_781, 1.0, 1.300_780_9]),
            hash: 0x6720_51c9_9f84_2294,
            damage: None,
        }),
    },
    SampleRaw {
        file: "samsung-galaxy-s23.dng",
        raw: Raw::Linear(SampleLinear {
            size: (4000, 2252),
            bit_depth: 12,
            active_area: Some([0, 0, 4000, 2252]),
            default_crop: Some([0, 0, 4000, 2252]),
            black_level: (0.0, Some(0.0)),
            white_level: (4095.0, Some(4095.0)),
            gains: Some([1.928_436_9, 1.0, 1.777_777_8]),
            // LibRaw's, with those above 12 bits limited to 4095.
            hash: 0x7499_c9a0_3e6a_3350,
            damage: Some((7489, 0, 4_384_326)),
        }),
    },
    SampleRaw {
        file: "apple-iphone-12-pro.dng",
        raw: Raw::Linear(SampleLinear {
            size: (4032, 3024),
            // The table's: 12 bits are stored.
            bit_depth: 16,
            active_area: None,
            default_crop: None,
            black_level: (0.0, Some(0.0)),
            white_level: (65_535.0, Some(65_535.0)),
            gains: Some([2.227_295, 1.0, 1.848_877]),
            hash: 0xde4a_2522_1841_ddd9,
            damage: None,
        }),
    },
    SampleRaw {
        file: "gopro-hero7-black.gpr",
        raw: Raw::Unsupported(DNG_VC5),
    },
    SampleRaw {
        file: "nikon-d80-converted.dng",
        raw: Raw::Mosaic(SampleMosaic {
            size: (3900, 2611),
            bit_depth: 12,
            pattern: "GBRG",
            default_crop: Some([14, 9, 3872, 2592]),
            black_levels: Some(([0.0; 4], [0.0; 4])),
            // The largest number of the table up to the level recorded is 3879.
            white_level: Some((Some(3879.0), 3880.0)),
            measured: None,
            gains: Some([1.656_248_8, 1.0, 1.570_312_3]),
            hash: 0x0f79_2821_2660_abae,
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
    ("sigma-fp-8bit.dng", Some([0, 0, 1936, 1090])),
    ("lg-h870.dng", None),
    ("xiaomi-hm-note-1lte.dng", None),
    ("leica-m8.dng", None),
    ("raspberry-pi-imx477.dng", None),
    ("blackmagic-micro-cinema-camera-lossless.dng", None),
    ("yi-yiac-3-dng-1.0.dng", None),
    ("nikon-d80-converted.dng", Some([0, 0, 3900, 2611])),
];

/// The opcodes of a list as a row states them: the number, the version, the flags
/// and how many bytes the parameters take.
type Opcodes = &'static [(u32, [u8; 4], u32, usize)];

/// The opcode lists of every DNG sample that has one, each with its stage: every
/// other list of the samples that decode is `None`. They are from a walk of each
/// file written apart from raw-files.
pub(crate) const OPCODE_LISTS: &[(&str, OpcodeStage, Opcodes)] = &[
    (
        "lg-h870.dng",
        OpcodeStage::Stored,
        &[(4, [1, 4, 0, 0], 1, 8)],
    ),
    (
        "samsung-galaxy-s23.dng",
        OpcodeStage::Linearized,
        &[(9, [1, 3, 0, 0], 1, 80); 4],
    ),
    (
        "sigma-fp-8bit.dng",
        OpcodeStage::Demosaiced,
        &[(1, [1, 4, 0, 0], 0, 164), (9, [1, 4, 0, 0], 0, 12_364)],
    ),
];
