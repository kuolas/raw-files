// SPDX-License-Identifier: GPL-3.0-or-later

//! What reading the raw data of each downloaded NEF sample must give.
//! `every_nikon_samples_raw_data_reads_or_is_refused` checks them.

use crate::support::samples::{Measured, Raw, SampleMosaic, SampleRaw, SampleYCbCr};

/// The raw data of every Nikon sample, in the order of `tests/samples.tsv`:
/// the image it decodes to, or the layout it is refused as. The hash of
/// each image was taken once every sample had been compared, by hand, with
/// what LibRaw 0.22.3's `unprocessed_raw` writes for the file. LibRaw reads High
/// Efficiency files since its 202611 snapshot, so those were compared with its
/// development version of 2026-12-31 (commit 237a617d). LibRaw does not write
/// YCbCr as stored, so the two small raws were compared with a script of my own,
/// written from the format notes apart from raw-files. The levels and the gains
/// were worked out by a script, apart from raw-files, from the numbers in each
/// file's MakerNote. The measured levels are those of
/// `docs/formats/measured-levels.md`.
pub(crate) const RAW: &[SampleRaw] = &[
    // raw.pixls.us 5146
    SampleRaw {
        file: "nikon-z9-lossless.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (8280, 5520),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([12, 8, 8256, 5504]),
            black_levels: Some((
                [1008.0, 1008.0, 1008.0, 1008.0],
                [1008.0, 1008.0, 1008.0, 1008.0],
            )),
            white_level: None,
            measured: Some(Measured {
                black_level: None,
                white_level: 16277.0,
            }),
            gains: Some([1.7109375, 1.0, 1.5429688]),
            hash: 0x7be1_80fd_f125_bc18,
            damage: None,
        }),
    },
    // raw.pixls.us 5147
    SampleRaw {
        file: "nikon-z9-he-star.nef",
        raw: Raw::HighEfficiency(SampleMosaic {
            size: (8280, 5520),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([12, 8, 8256, 5504]),
            black_levels: Some((
                [1008.0, 1008.0, 1008.0, 1008.0],
                [1008.0, 1008.0, 1008.0, 1008.0],
            )),
            white_level: None,
            measured: None,
            gains: Some([1.7050781, 1.0, 1.546875]),
            hash: 0xfa90_c9e0_30b1_7cbf,
            damage: None,
        }),
    },
    // raw.pixls.us 5148
    SampleRaw {
        file: "nikon-z9-he.nef",
        raw: Raw::HighEfficiency(SampleMosaic {
            size: (8280, 5520),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([12, 8, 8256, 5504]),
            black_levels: Some((
                [1008.0, 1008.0, 1008.0, 1008.0],
                [1008.0, 1008.0, 1008.0, 1008.0],
            )),
            white_level: None,
            measured: None,
            gains: Some([1.7050781, 1.0, 1.5449219]),
            hash: 0x8bf2_22f5_3a5c_024c,
            damage: None,
        }),
    },
    // raw.pixls.us 5364
    SampleRaw {
        file: "nikon-d1h-12bit-uncompressed.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (2012, 1324),
            bit_depth: 12,
            pattern: "BGGR",
            default_crop: None,
            black_levels: None,
            white_level: None,
            measured: None,
            gains: Some([2.1484375, 1.0, 1.2460938]),
            hash: 0x27ce_4372_4d64_8bc5,
            damage: None,
        }),
    },
    // raw.pixls.us 1785
    SampleRaw {
        file: "nikon-d1x-12bit-lossy.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4028, 1324),
            bit_depth: 12,
            pattern: "BGGR",
            default_crop: None,
            black_levels: None,
            white_level: None,
            measured: None,
            gains: Some([2.1601562, 1.0, 1.2226562]),
            hash: 0xb448_b2d2_84d3_f7ac,
            damage: None,
        }),
    },
    // raw.pixls.us 1786
    SampleRaw {
        file: "nikon-d1x-12bit-uncompressed.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4028, 1324),
            bit_depth: 12,
            pattern: "BGGR",
            default_crop: None,
            black_levels: None,
            white_level: None,
            measured: None,
            gains: Some([2.3476562, 1.0, 1.140625]),
            hash: 0xb6dc_e933_d2f2_59f1,
            damage: None,
        }),
    },
    // raw.pixls.us 2996
    SampleRaw {
        file: "nikon-d100-12bit-uncompressed.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (3034, 2024),
            bit_depth: 12,
            pattern: "GRBG",
            default_crop: None,
            black_levels: None,
            white_level: None,
            measured: None,
            gains: Some([2.90625, 1.0, 1.4375]),
            hash: 0xde21_bb64_c23a_9a3f,
            damage: None,
        }),
    },
    // raw.pixls.us 2060
    SampleRaw {
        file: "nikon-d70-12bit-lossy.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (3040, 2014),
            bit_depth: 12,
            pattern: "BGGR",
            default_crop: None,
            black_levels: None,
            white_level: None,
            measured: None,
            gains: Some([2.1679688, 1.0, 1.515625]),
            hash: 0xb148_5e4c_0948_bcf7,
            damage: None,
        }),
    },
    // raw.pixls.us 8079
    SampleRaw {
        file: "nikon-d200-12bit-lossy.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (3904, 2616),
            bit_depth: 12,
            pattern: "GRBG",
            default_crop: None,
            black_levels: None,
            white_level: None,
            measured: None,
            gains: Some([1.9179688, 1.0, 1.2617188]),
            hash: 0x83e3_cae6_efec_3d96,
            damage: None,
        }),
    },
    // raw.pixls.us 928
    SampleRaw {
        file: "nikon-d300-12bit-lossy.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4352, 2868),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: None,
            black_levels: None,
            white_level: None,
            measured: None,
            gains: Some([1.6601562, 1.0, 1.3476562]),
            hash: 0x5a12_4850_7d5c_c3a1,
            damage: None,
        }),
    },
    // raw.pixls.us 2255
    SampleRaw {
        file: "nikon-d700-12bit-lossy.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4288, 2844),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: None,
            black_levels: None,
            white_level: None,
            measured: None,
            gains: Some([1.8007812, 1.0, 1.3203125]),
            hash: 0x4014_1916_5879_da9f,
            damage: None,
        }),
    },
    // raw.pixls.us 961
    SampleRaw {
        file: "nikon-d7000-12bit-lossy.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4992, 3280),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: None,
            black_levels: None,
            white_level: None,
            measured: None,
            gains: Some([1.9609375, 1.0, 1.5117188]),
            hash: 0x5500_af73_e846_486e,
            damage: None,
        }),
    },
    // raw.pixls.us 895
    SampleRaw {
        file: "nikon-d750-12bit-lossy.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (6032, 4032),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: None,
            black_levels: Some(([150.0, 150.0, 150.0, 150.0], [600.0, 600.0, 600.0, 600.0])),
            white_level: None,
            measured: None,
            gains: Some([2.0703125, 1.0, 1.2148438]),
            hash: 0xc229_3104_e9c0_8a7f,
            damage: None,
        }),
    },
    // raw.pixls.us 2036
    SampleRaw {
        file: "nikon-d810-12bit-small.nef",
        raw: Raw::YCbCr(SampleYCbCr {
            size: (3680, 2456),
            bit_depth: 12,
            subsampling: "4:2:2",
            default_crop: None,
            chroma_zero: None,
            hash: 0x1a06_ea9c_f86d_57b1,
        }),
    },
    // raw.pixls.us 1835
    SampleRaw {
        file: "nikon-d850-12bit-lossless-small.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (6216, 4136),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: Some([12, 4, 6192, 4128]),
            black_levels: Some(([100.0, 100.0, 100.0, 100.0], [400.0, 400.0, 400.0, 400.0])),
            white_level: None,
            measured: None,
            gains: Some([1.9003906, 1.0, 1.3754883]),
            hash: 0x7735_4e78_daec_87f0,
            damage: None,
        }),
    },
    // raw.pixls.us 3827
    SampleRaw {
        file: "nikon-d780-12bit-lossy.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (6064, 4040),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: Some([8, 8, 6048, 4024]),
            black_levels: Some((
                [252.0, 252.0, 252.0, 252.0],
                [1008.0, 1008.0, 1008.0, 1008.0],
            )),
            white_level: None,
            measured: None,
            gains: Some([1.6210938, 1.0, 1.5644531]),
            hash: 0x6935_6abc_a140_10ec,
            damage: None,
        }),
    },
    // raw.pixls.us 3587
    SampleRaw {
        file: "nikon-z6-12bit-small.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4548, 3030),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: Some([10, 6, 4528, 3018]),
            black_levels: Some((
                [252.0, 252.0, 252.0, 252.0],
                [1008.0, 1008.0, 1008.0, 1008.0],
            )),
            white_level: None,
            measured: None,
            gains: Some([1.1914062, 1.0, 2.1191406]),
            hash: 0x55c2_4787_f8f8_5bc1,
            damage: None,
        }),
    },
    // raw.pixls.us 6887
    SampleRaw {
        file: "nikon-zf-14bit.nef",
        raw: Raw::HighEfficiency(SampleMosaic {
            size: (6064, 4040),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([8, 4, 6048, 4032]),
            black_levels: Some((
                [1008.0, 1008.0, 1008.0, 1008.0],
                [1008.0, 1008.0, 1008.0, 1008.0],
            )),
            white_level: None,
            measured: None,
            gains: Some([1.8320312, 1.0, 1.2617188]),
            hash: 0x2dca_d6ff_cdea_95c6,
            damage: None,
        }),
    },
    // raw.pixls.us 7810
    SampleRaw {
        file: "nikon-z6iii-14bit-3x2.nef",
        raw: Raw::HighEfficiency(SampleMosaic {
            size: (4000, 2672),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([8, 8, 3984, 2656]),
            black_levels: Some((
                [1008.0, 1008.0, 1008.0, 1008.0],
                [1008.0, 1008.0, 1008.0, 1008.0],
            )),
            white_level: None,
            measured: None,
            gains: Some([1.8964844, 1.0, 1.5898438]),
            hash: 0x8fc5_ff80_c46d_7eb4,
            damage: None,
        }),
    },
    // raw.pixls.us 7809
    SampleRaw {
        file: "nikon-z6iii-14bit-16x9.nef",
        raw: Raw::HighEfficiency(SampleMosaic {
            size: (6064, 3416),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([8, 8, 6048, 3400]),
            black_levels: Some((
                [1008.0, 1008.0, 1008.0, 1008.0],
                [1008.0, 1008.0, 1008.0, 1008.0],
            )),
            white_level: None,
            measured: None,
            gains: Some([1.8710938, 1.0, 1.6054688]),
            hash: 0x5f0e_2164_f184_2302,
            damage: None,
        }),
    },
    // raw.pixls.us 7808
    SampleRaw {
        file: "nikon-z6iii-14bit-1x1.nef",
        raw: Raw::HighEfficiency(SampleMosaic {
            size: (4048, 4040),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([8, 4, 4032, 4032]),
            black_levels: Some((
                [1008.0, 1008.0, 1008.0, 1008.0],
                [1008.0, 1008.0, 1008.0, 1008.0],
            )),
            white_level: None,
            measured: None,
            gains: Some([1.8808594, 1.0, 1.5976562]),
            hash: 0x3fd8_a916_7014_5653,
            damage: None,
        }),
    },
    // raw.pixls.us 2238
    SampleRaw {
        file: "nikon-coolpix-a-14bit-lossy.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4992, 3280),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: None,
            black_levels: None,
            white_level: None,
            measured: None,
            gains: Some([1.96875, 1.0, 1.4375]),
            hash: 0x875a_ed86_a3ad_09c6,
            damage: None,
        }),
    },
    // raw.pixls.us 1425
    SampleRaw {
        file: "nikon-coolpix-p7800-12bit.nrw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4032, 3024),
            bit_depth: 16,
            pattern: "RGGB",
            default_crop: None,
            black_levels: None,
            white_level: None,
            measured: None,
            gains: Some([2.28125, 1.0, 1.3398438]),
            hash: 0x781d_b8df_9df4_2a3b,
            damage: None,
        }),
    },
    // raw.pixls.us 4456
    SampleRaw {
        file: "nikon-e5700-12bit-uncompressed.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (2576, 1924),
            bit_depth: 12,
            pattern: "GMYC",
            default_crop: None,
            black_levels: None,
            white_level: None,
            measured: None,
            gains: None,
            hash: 0xb487_4804_5e91_fbb6,
            damage: None,
        }),
    },
    // raw.pixls.us 3806
    SampleRaw {
        file: "nikon-coolpix-p950-12bit.nrw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4624, 3470),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: None,
            black_levels: Some(([200.0; 4], [200.0; 4])),
            white_level: None,
            measured: None,
            gains: Some([1.5585938, 1.0, 1.8203125]),
            hash: 0xdc59_8f4d_a414_edfb,
            damage: None,
        }),
    },
    // raw.pixls.us 4337
    SampleRaw {
        file: "nikon-coolpix-a1000-12bit.nrw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4608, 3456),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: None,
            black_levels: Some(([0.0; 4], [0.0; 4])),
            white_level: None,
            measured: None,
            gains: Some([1.7773438, 1.0, 1.8828125]),
            hash: 0x2ab8_7617_000c_0a7d,
            damage: None,
        }),
    },
    // raw.pixls.us 2082
    SampleRaw {
        file: "nikon-e8400-12bit-uncompressed.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (3280, 2454),
            bit_depth: 12,
            pattern: "BGGR",
            default_crop: None,
            black_levels: None,
            white_level: None,
            measured: None,
            gains: Some([2.2109375, 1.0, 1.578125]),
            hash: 0x5caa_4771_c4ef_43c5,
            damage: None,
        }),
    },
    // raw.pixls.us 2956
    SampleRaw {
        file: "nikon-1-j1-12bit-lossy.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (3904, 2606),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: None,
            black_levels: None,
            white_level: None,
            measured: None,
            gains: Some([1.65625, 1.0, 1.7070312]),
            hash: 0x7e73_4aad_c3f6_9e5b,
            damage: Some((0, 3, 8_733_678)),
        }),
    },
    // raw.pixls.us 1415
    SampleRaw {
        file: "nikon-d5600-12bit-lossy.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (6016, 4016),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: None,
            black_levels: Some(([150.0, 150.0, 150.0, 150.0], [600.0, 600.0, 600.0, 600.0])),
            white_level: None,
            measured: None,
            gains: Some([2.1328125, 1.0, 1.3867188]),
            hash: 0x2a20_0cfc_45f1_5db0,
            damage: None,
        }),
    },
    // raw.pixls.us 7735
    SampleRaw {
        file: "nikon-z5ii-14bit-1x1.nef",
        raw: Raw::HighEfficiency(SampleMosaic {
            size: (4048, 4040),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([8, 4, 4032, 4032]),
            black_levels: Some((
                [1008.0, 1008.0, 1008.0, 1008.0],
                [1008.0, 1008.0, 1008.0, 1008.0],
            )),
            white_level: None,
            measured: None,
            gains: Some([1.6601562, 1.0, 1.4199219]),
            hash: 0x1f6c_b0af_5859_98c0,
            damage: None,
        }),
    },
    // raw.pixls.us 7736
    SampleRaw {
        file: "nikon-z5ii-14bit-16x9.nef",
        raw: Raw::HighEfficiency(SampleMosaic {
            size: (6064, 3416),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([8, 8, 6048, 3400]),
            black_levels: Some((
                [1008.0, 1008.0, 1008.0, 1008.0],
                [1008.0, 1008.0, 1008.0, 1008.0],
            )),
            white_level: None,
            measured: None,
            gains: Some([1.6191406, 1.0, 1.4277344]),
            hash: 0xae3c_1c11_e8c2_19f5,
            damage: None,
        }),
    },
    // raw.pixls.us 7767
    SampleRaw {
        file: "nikon-z50ii-14bit-1x1.nef",
        raw: Raw::HighEfficiency(SampleMosaic {
            size: (3728, 3728),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([8, 8, 3712, 3712]),
            black_levels: Some((
                [1008.0, 1008.0, 1008.0, 1008.0],
                [1008.0, 1008.0, 1008.0, 1008.0],
            )),
            white_level: None,
            measured: None,
            gains: Some([2.1367188, 1.0, 1.2597656]),
            hash: 0x17b4_4669_79e5_7a79,
            damage: None,
        }),
    },
    // raw.pixls.us 7770
    SampleRaw {
        file: "nikon-z50ii-14bit-16x9.nef",
        raw: Raw::HighEfficiency(SampleMosaic {
            size: (5600, 3144),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([16, 8, 5568, 3128]),
            black_levels: Some((
                [1008.0, 1008.0, 1008.0, 1008.0],
                [1008.0, 1008.0, 1008.0, 1008.0],
            )),
            white_level: None,
            measured: None,
            gains: Some([2.1972656, 1.0, 1.2324219]),
            hash: 0xd341_652e_3c8b_ba4d,
            damage: None,
        }),
    },
    // raw.pixls.us 7812
    SampleRaw {
        file: "nikon-z6iii-14bit-1x1-he-star.nef",
        raw: Raw::HighEfficiency(SampleMosaic {
            size: (4048, 4040),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([8, 4, 4032, 4032]),
            black_levels: Some((
                [1008.0, 1008.0, 1008.0, 1008.0],
                [1008.0, 1008.0, 1008.0, 1008.0],
            )),
            white_level: None,
            measured: None,
            gains: Some([1.9003906, 1.0, 1.6367188]),
            hash: 0xa4ee_bcac_44af_3d1e,
            damage: None,
        }),
    },
    // raw.pixls.us 7813
    SampleRaw {
        file: "nikon-z6iii-14bit-16x9-he-star.nef",
        raw: Raw::HighEfficiency(SampleMosaic {
            size: (6064, 3416),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([8, 8, 6048, 3400]),
            black_levels: Some((
                [1008.0, 1008.0, 1008.0, 1008.0],
                [1008.0, 1008.0, 1008.0, 1008.0],
            )),
            white_level: None,
            measured: None,
            gains: Some([1.8828125, 1.0, 1.6582031]),
            hash: 0x0ffa_2544_dafa_9237,
            damage: None,
        }),
    },
    // raw.pixls.us 2218
    SampleRaw {
        file: "nikon-d5-14bit-lossy.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (5584, 3728),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([8, 8, 5568, 3712]),
            black_levels: Some(([400.0, 400.0, 400.0, 400.0], [400.0, 400.0, 400.0, 400.0])),
            white_level: None,
            measured: None,
            gains: Some([2.4594727, 1.0, 1.4169922]),
            hash: 0xdebd_007c_023c_7b63,
            damage: None,
        }),
    },
    // raw.pixls.us 5812
    SampleRaw {
        file: "nikon-z30-12bit-lossless.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (5600, 3728),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: Some([16, 8, 5568, 3712]),
            black_levels: Some((
                [252.0, 252.0, 252.0, 252.0],
                [1008.0, 1008.0, 1008.0, 1008.0],
            )),
            white_level: None,
            measured: None,
            gains: Some([1.9296875, 1.0, 1.4589844]),
            hash: 0x949f_f3eb_d96e_2444,
            damage: None,
        }),
    },
    // raw.pixls.us 8559
    SampleRaw {
        file: "nikon-zfc-12bit-lossless.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (5600, 3728),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: Some([16, 8, 5568, 3712]),
            black_levels: Some((
                [252.0, 252.0, 252.0, 252.0],
                [1008.0, 1008.0, 1008.0, 1008.0],
            )),
            white_level: None,
            measured: None,
            gains: Some([1.8828125, 1.0, 1.4355469]),
            hash: 0x1720_b0d8_1805_4ed2,
            damage: None,
        }),
    },
    // raw.pixls.us 1598
    SampleRaw {
        file: "nikon-d5100-14bit-uncompressed.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4992, 3280),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: None,
            black_levels: None,
            white_level: None,
            measured: None,
            gains: Some([1.5976562, 1.0, 1.8359375]),
            hash: 0x3b70_e9bd_6ad3_232e,
            damage: Some((1248, 0, 34_243_360)),
        }),
    },
    // raw.pixls.us 2224
    SampleRaw {
        file: "nikon-d4s-14bit-uncompressed.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4936, 3288),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: None,
            black_levels: Some(([768.0, 768.0, 768.0, 768.0], [768.0, 768.0, 768.0, 768.0])),
            white_level: None,
            measured: None,
            gains: Some([2.2578125, 1.0, 1.2578125]),
            hash: 0x44bc_8fac_2cde_93e1,
            damage: None,
        }),
    },
    // raw.pixls.us 1342
    SampleRaw {
        file: "nikon-1-j5-12bit-lossy.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (5584, 3726),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: None,
            black_levels: Some(([200.0, 200.0, 200.0, 200.0], [800.0, 800.0, 800.0, 800.0])),
            white_level: None,
            measured: None,
            gains: Some([2.0820312, 1.0, 1.6484375]),
            hash: 0x525e_c8ca_df29_13f1,
            damage: None,
        }),
    },
    // raw.pixls.us 4721
    SampleRaw {
        file: "nikon-d6-14bit-lossy.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (5584, 3728),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([8, 8, 5568, 3712]),
            black_levels: Some((
                [1008.0, 1008.0, 1008.0, 1008.0],
                [1008.0, 1008.0, 1008.0, 1008.0],
            )),
            white_level: None,
            measured: None,
            gains: Some([2.1679688, 1.0, 1.5761719]),
            hash: 0x2d6c_8af3_8e4a_0ed4,
            damage: None,
        }),
    },
    // raw.pixls.us 916
    SampleRaw {
        file: "nikon-d600-14bit-lossless.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (6080, 4028),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: None,
            black_levels: None,
            white_level: None,
            measured: Some(Measured {
                black_level: Some(0.0),
                white_level: 15406.0,
            }),
            gains: Some([1.3046875, 1.0, 2.46875]),
            hash: 0x9936_16eb_56f3_7729,
            damage: None,
        }),
    },
    // raw.pixls.us 1855
    SampleRaw {
        file: "nikon-d7100-14bit-lossless.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (6036, 4020),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: None,
            black_levels: None,
            white_level: None,
            measured: Some(Measured {
                black_level: Some(0.0),
                white_level: 16383.0,
            }),
            gains: Some([2.2929688, 1.0, 1.6914063]),
            hash: 0x0cbd_07b1_c8d0_5524,
            damage: None,
        }),
    },
    // raw.pixls.us 743
    SampleRaw {
        file: "nikon-d3200-12bit-lossy.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (6080, 4012),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: None,
            black_levels: None,
            white_level: None,
            measured: Some(Measured {
                black_level: Some(0.0),
                white_level: 3785.0,
            }),
            gains: Some([2.171875, 1.0, 1.1640625]),
            hash: 0xd267_603b_2d71_6fe0,
            damage: None,
        }),
    },
    // raw.pixls.us 2222
    SampleRaw {
        file: "nikon-d4s-12bit-uncompressed.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4936, 3288),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: None,
            black_levels: Some(([192.0, 192.0, 192.0, 192.0], [768.0, 768.0, 768.0, 768.0])),
            white_level: None,
            measured: None,
            gains: Some([2.2578125, 1.0, 1.2539063]),
            hash: 0x840c_3a76_7907_d0c3,
            damage: None,
        }),
    },
    // raw.pixls.us 2227
    SampleRaw {
        file: "nikon-d4s-12bit-small.nef",
        raw: Raw::YCbCr(SampleYCbCr {
            size: (2464, 1640),
            bit_depth: 12,
            subsampling: "4:2:2",
            default_crop: None,
            chroma_zero: None,
            hash: 0x20fc_24be_4de8_970b,
        }),
    },
    // raw.pixls.us 4724
    SampleRaw {
        file: "nikon-d6-12bit-uncompressed.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (5584, 3728),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: Some([8, 8, 5568, 3712]),
            black_levels: Some((
                [252.0, 252.0, 252.0, 252.0],
                [1008.0, 1008.0, 1008.0, 1008.0],
            )),
            white_level: None,
            measured: None,
            gains: Some([2.1679688, 1.0, 1.5761719]),
            hash: 0xdd9f_097b_558d_345d,
            damage: None,
        }),
    },
    // raw.pixls.us 4717
    SampleRaw {
        file: "nikon-d6-14bit-uncompressed.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (5584, 3728),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([8, 8, 5568, 3712]),
            black_levels: Some((
                [1008.0, 1008.0, 1008.0, 1008.0],
                [1008.0, 1008.0, 1008.0, 1008.0],
            )),
            white_level: None,
            measured: None,
            gains: Some([2.1679688, 1.0, 1.5761719]),
            hash: 0xc392_0630_3679_fdd4,
            damage: None,
        }),
    },
    // raw.pixls.us 5632
    SampleRaw {
        file: "nikon-d2h-12bit-uncompressed.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (2496, 1648),
            bit_depth: 12,
            pattern: "GBRG",
            default_crop: None,
            black_levels: None,
            white_level: None,
            measured: None,
            gains: Some([1.8203125, 1.0, 1.8085938]),
            hash: 0xdf57_9062_e630_ebee,
            damage: None,
        }),
    },
];
