// SPDX-License-Identifier: GPL-3.0-or-later

//! What reading the raw data of each downloaded Sony sample must give.
//! `every_sony_samples_raw_data_reads_or_is_refused` checks them.

use crate::support::samples::refusals::{ARW_6, ENCRYPTED, FOUR_SAMPLES};
use crate::support::samples::{Raw, SampleMosaic, SampleRaw, SampleYCbCr};

/// The raw data of every Sony sample, in the order of `tests/samples.tsv`, the ARQ of the large tier among them:
/// the image it decodes to, or the layout it is refused as. The hash of
/// each image was taken once every sample had been compared, by hand, with
/// what LibRaw 0.22.3's `unprocessed_raw` writes for the file. LibRaw does not
/// write YCbCr as stored, so those were compared with a decoder of my own, written
/// from T.81 and the format notes apart from raw-files. So was the last row of the
/// DSLR-A100's, which LibRaw leaves at zero.
pub(crate) const RAW: &[SampleRaw] = &[
    // raw.pixls.us 964
    SampleRaw {
        file: "sony-slt-a55.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4928, 3280),
            bit_depth: 15,
            pattern: "RGGB",
            default_crop: None,
            black_levels: Some(([512.0, 512.0, 512.0, 512.0], [512.0, 512.0, 512.0, 512.0])),
            white_level: None,
            measured: None,
            gains: Some([2.5195312, 1.0, 1.4648438]),
            hash: 0x0760_d9f7_2f83_31a3,
            damage: None,
        }),
    },
    // raw.pixls.us 968
    SampleRaw {
        file: "sony-ilce-7m2.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (6048, 4024),
            bit_depth: 15,
            pattern: "RGGB",
            default_crop: None,
            black_levels: Some(([512.0, 512.0, 512.0, 512.0], [512.0, 512.0, 512.0, 512.0])),
            white_level: None,
            measured: None,
            gains: Some([1.3828125, 1.0, 2.8828125]),
            hash: 0x349d_f579_e8db_d0e2,
            damage: None,
        }),
    },
    // raw.pixls.us 1310
    SampleRaw {
        file: "sony-ilce-7rm2-compressed.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (8000, 5320),
            bit_depth: 15,
            pattern: "RGGB",
            default_crop: None,
            black_levels: Some(([512.0, 512.0, 512.0, 512.0], [512.0, 512.0, 512.0, 512.0])),
            white_level: None,
            measured: None,
            gains: Some([2.578125, 1.0, 1.4492188]),
            hash: 0xb301_0621_1041_44f7,
            damage: None,
        }),
    },
    // raw.pixls.us 1311
    SampleRaw {
        file: "sony-ilce-7rm2-uncompressed.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (8000, 5320),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: None,
            black_levels: Some(([512.0, 512.0, 512.0, 512.0], [512.0, 512.0, 512.0, 512.0])),
            white_level: None,
            measured: None,
            gains: Some([2.5820312, 1.0, 1.4492188]),
            hash: 0x54de_3d1d_382f_eb2e,
            damage: None,
        }),
    },
    // raw.pixls.us 1351
    SampleRaw {
        file: "sony-dsc-f828.srf",
        raw: Raw::Unsupported(ENCRYPTED),
    },
    // raw.pixls.us 1457
    SampleRaw {
        file: "sony-nex-5.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4608, 3072),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: None,
            black_levels: Some(([512.0, 512.0, 512.0, 512.0], [512.0, 512.0, 512.0, 512.0])),
            white_level: None,
            measured: None,
            gains: Some([2.2695312, 1.0, 1.4609375]),
            hash: 0x2690_fd71_dd0e_eaa6,
            damage: None,
        }),
    },
    // raw.pixls.us 1541
    SampleRaw {
        file: "sony-ilce-9-compressed.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (6048, 4024),
            bit_depth: 15,
            pattern: "RGGB",
            default_crop: Some([12, 12, 6000, 4000]),
            black_levels: Some(([512.0, 512.0, 512.0, 512.0], [512.0, 512.0, 512.0, 512.0])),
            white_level: Some((Some(16372.0), 16383.0)),
            measured: None,
            gains: Some([2.4453125, 1.0, 1.5703125]),
            hash: 0x5902_fbb7_0f2c_0838,
            damage: None,
        }),
    },
    // raw.pixls.us 1542
    SampleRaw {
        file: "sony-ilce-9-uncompressed.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (6048, 4024),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([12, 12, 6000, 4000]),
            black_levels: Some(([512.0, 512.0, 512.0, 512.0], [512.0, 512.0, 512.0, 512.0])),
            white_level: Some((Some(16383.0), 16383.0)),
            measured: None,
            gains: Some([2.4570312, 1.0, 1.5625]),
            hash: 0x9490_0535_e2d0_d6f9,
            damage: None,
        }),
    },
    // raw.pixls.us 1582
    SampleRaw {
        file: "sony-ilce-7s.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (2816, 1872),
            bit_depth: 15,
            pattern: "RGGB",
            default_crop: None,
            black_levels: Some(([512.0, 512.0, 512.0, 512.0], [512.0, 512.0, 512.0, 512.0])),
            white_level: None,
            measured: None,
            gains: Some([2.8632812, 1.0, 1.3398438]),
            hash: 0x3481_6ca4_e21a_9e23,
            damage: None,
        }),
    },
    // raw.pixls.us 2271
    SampleRaw {
        file: "sony-dslr-a200.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (3880, 2608),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: None,
            black_levels: Some(([1.0, 1.0, 1.0, 1.0], [4.0, 4.0, 4.0, 4.0])),
            white_level: None,
            measured: None,
            gains: Some([1.3476562, 1.0, 3.125]),
            hash: 0xcb34_8a65_7387_8086,
            damage: None,
        }),
    },
    // raw.pixls.us 2497
    SampleRaw {
        file: "sony-dslr-a390.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4600, 3072),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: None,
            black_levels: Some(([0.0, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0])),
            white_level: None,
            measured: None,
            gains: Some([2.5742188, 1.0, 1.578125]),
            hash: 0x391a_0837_3bea_275e,
            damage: None,
        }),
    },
    // raw.pixls.us 2346
    SampleRaw {
        file: "sony-dslr-a100.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (3880, 2608),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: None,
            black_levels: None,
            white_level: None,
            measured: None,
            gains: Some([1.5664062, 1.0, 2.2421875]),
            hash: 0x2e78_857d_76fc_e504,
            damage: None,
        }),
    },
    // raw.pixls.us 2521
    SampleRaw {
        file: "sony-dslr-a700.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4288, 2856),
            bit_depth: 15,
            pattern: "RGGB",
            default_crop: None,
            black_levels: Some(([512.0, 512.0, 512.0, 512.0], [512.0, 512.0, 512.0, 512.0])),
            white_level: None,
            measured: None,
            gains: Some([2.078125, 1.0, 1.5273438]),
            hash: 0x5577_7484_40ee_c84d,
            damage: None,
        }),
    },
    // raw.pixls.us 3012
    SampleRaw {
        file: "sony-dsc-rx100m6-1x1.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (5504, 3672),
            bit_depth: 15,
            pattern: "RGGB",
            default_crop: Some([12, 12, 5472, 3648]),
            black_levels: Some(([800.0, 800.0, 800.0, 800.0], [800.0, 800.0, 800.0, 800.0])),
            white_level: Some((Some(16372.0), 16380.0)),
            measured: None,
            gains: Some([2.265625, 1.0, 1.8398438]),
            hash: 0xf09a_56b1_9e03_bc96,
            damage: None,
        }),
    },
    // raw.pixls.us 3015
    SampleRaw {
        file: "sony-dsc-rx100m6-16x9.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (5504, 3672),
            bit_depth: 15,
            pattern: "RGGB",
            default_crop: Some([12, 12, 5472, 3648]),
            black_levels: Some(([800.0, 800.0, 800.0, 800.0], [800.0, 800.0, 800.0, 800.0])),
            white_level: Some((Some(16372.0), 16380.0)),
            measured: None,
            gains: Some([2.265625, 1.0, 1.8398438]),
            hash: 0xe076_87dd_20df_6e8e,
            damage: None,
        }),
    },
    // raw.pixls.us 3221
    SampleRaw {
        file: "sony-dsc-r1.sr2",
        raw: Raw::Mosaic(SampleMosaic {
            size: (3984, 2608),
            bit_depth: 14,
            pattern: "GRBG",
            default_crop: None,
            black_levels: Some(([514.0, 511.0, 512.0, 513.0], [514.0, 511.0, 512.0, 513.0])),
            white_level: None,
            measured: None,
            gains: Some([1.953125, 1.0, 1.5039062]),
            hash: 0xaa1d_d4b0_80d4_41bb,
            damage: None,
        }),
    },
    // raw.pixls.us 3251
    SampleRaw {
        file: "sony-ilce-7rm3-pixel-shift.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (8000, 5320),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([8, 8, 7952, 5304]),
            black_levels: Some(([512.0, 512.0, 512.0, 512.0], [512.0, 512.0, 512.0, 512.0])),
            white_level: Some((Some(16383.0), 16383.0)),
            measured: None,
            gains: Some([2.2070312, 1.0, 1.9726562]),
            hash: 0x3968_099c_004f_17e8,
            damage: None,
        }),
    },
    // raw.pixls.us 3255
    SampleRaw {
        file: "sony-ilce-7rm3.arq",
        raw: Raw::Unsupported(FOUR_SAMPLES),
    },
    // raw.pixls.us 3751
    SampleRaw {
        file: "sony-slt-a99.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (6048, 4024),
            bit_depth: 15,
            pattern: "RGGB",
            default_crop: None,
            black_levels: Some(([512.0, 512.0, 512.0, 512.0], [512.0, 512.0, 512.0, 512.0])),
            white_level: None,
            measured: None,
            gains: Some([2.4179688, 1.0, 1.4101562]),
            hash: 0x8047_b3a3_2a3c_f5de,
            damage: None,
        }),
    },
    // raw.pixls.us 4051
    SampleRaw {
        file: "hasselblad-lunar.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (6048, 4024),
            bit_depth: 15,
            pattern: "RGGB",
            default_crop: None,
            black_levels: Some(([512.0, 512.0, 512.0, 512.0], [512.0, 512.0, 512.0, 512.0])),
            white_level: None,
            measured: None,
            gains: Some([2.484375, 1.0, 1.4492188]),
            hash: 0x82eb_880e_868b_36ea,
            damage: None,
        }),
    },
    // raw.pixls.us 4466
    SampleRaw {
        file: "sony-ilce-1-lossless.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (8664, 5784),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([12, 12, 8640, 5760]),
            black_levels: Some(([512.0, 512.0, 512.0, 512.0], [512.0, 512.0, 512.0, 512.0])),
            white_level: Some((Some(16383.0), 16383.0)),
            measured: None,
            gains: Some([2.3671875, 1.0, 1.6308594]),
            hash: 0x674b_634e_8cbd_0370,
            damage: None,
        }),
    },
    // raw.pixls.us 5418
    SampleRaw {
        file: "sony-ilce-7sm3.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4288, 2848),
            bit_depth: 15,
            pattern: "RGGB",
            default_crop: Some([12, 8, 4240, 2832]),
            black_levels: Some(([512.0, 512.0, 512.0, 512.0], [512.0, 512.0, 512.0, 512.0])),
            white_level: Some((Some(16372.0), 16383.0)),
            measured: None,
            gains: Some([2.506836, 1.0, 1.4277344]),
            hash: 0x09ca_eca8_e3f7_4cba,
            damage: None,
        }),
    },
    // raw.pixls.us 5811
    SampleRaw {
        file: "sony-dsc-rx100.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (5504, 3672),
            bit_depth: 15,
            pattern: "RGGB",
            default_crop: None,
            black_levels: Some(([800.0, 800.0, 800.0, 800.0], [800.0, 800.0, 800.0, 800.0])),
            white_level: None,
            measured: None,
            gains: Some([2.2109375, 1.0, 1.9882812]),
            hash: 0xc0d9_8bb5_1b63_8ca3,
            damage: None,
        }),
    },
    // raw.pixls.us 5858
    SampleRaw {
        file: "sony-dslr-a900.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (6080, 4048),
            bit_depth: 12,
            pattern: "RGGB",
            default_crop: None,
            black_levels: Some(([128.0, 128.0, 128.0, 128.0], [512.0, 512.0, 512.0, 512.0])),
            white_level: None,
            measured: None,
            gains: Some([2.625, 1.0, 1.4804688]),
            hash: 0x2dc2_490e_60c6_f3b6,
            damage: None,
        }),
    },
    // raw.pixls.us 6736
    SampleRaw {
        file: "sony-ilce-6700-lossless.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (6244, 4168),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([26, 20, 6192, 4128]),
            black_levels: Some(([512.0, 512.0, 512.0, 512.0], [512.0, 512.0, 512.0, 512.0])),
            white_level: Some((Some(16383.0), 16383.0)),
            measured: None,
            gains: Some([2.4482422, 1.0, 1.7089844]),
            hash: 0xc5ac_e816_5b75_fea5,
            damage: None,
        }),
    },
    // raw.pixls.us 6929
    SampleRaw {
        file: "sony-ilce-7m4-lossless-l.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (7032, 4688),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([12, 8, 7008, 4672]),
            black_levels: Some(([512.0, 512.0, 512.0, 512.0], [512.0, 512.0, 512.0, 512.0])),
            white_level: Some((Some(16383.0), 16383.0)),
            measured: None,
            gains: Some([2.368164, 1.0, 1.7578125]),
            hash: 0xf0af_1582_feef_d9f9,
            damage: None,
        }),
    },
    // raw.pixls.us 6930
    SampleRaw {
        file: "sony-ilce-7m4-lossless-m.arw",
        raw: Raw::YCbCr(SampleYCbCr {
            size: (4624, 3080),
            bit_depth: 15,
            subsampling: "4:2:0",
            default_crop: Some([8, 4, 4608, 3072]),
            chroma_zero: Some(16384.0),
            hash: 0x6563_844c_9755_da27,
        }),
    },
    // raw.pixls.us 6931
    SampleRaw {
        file: "sony-ilce-7m4-lossless-s.arw",
        raw: Raw::YCbCr(SampleYCbCr {
            size: (3516, 2344),
            bit_depth: 15,
            subsampling: "4:2:2",
            default_crop: Some([6, 4, 3504, 2336]),
            chroma_zero: Some(16384.0),
            hash: 0xcaa7_2968_7aaf_09bc,
        }),
    },
    // raw.pixls.us 6933
    SampleRaw {
        file: "sony-ilce-7m4-uncompressed-apsc.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4736, 3132),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([44, 30, 4608, 3072]),
            black_levels: Some(([512.0, 512.0, 512.0, 512.0], [512.0, 512.0, 512.0, 512.0])),
            white_level: Some((Some(16383.0), 16383.0)),
            measured: None,
            gains: Some([2.3105469, 1.0, 1.8496094]),
            hash: 0x4525_00fb_d500_a68d,
            damage: None,
        }),
    },
    // raw.pixls.us 6936
    SampleRaw {
        file: "sony-ilce-7m4-compressed-apsc.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4736, 3132),
            bit_depth: 15,
            pattern: "RGGB",
            default_crop: Some([44, 30, 4608, 3072]),
            black_levels: Some(([512.0, 512.0, 512.0, 512.0], [512.0, 512.0, 512.0, 512.0])),
            white_level: Some((Some(16372.0), 16383.0)),
            measured: None,
            gains: Some([2.3242188, 1.0, 1.875]),
            hash: 0x41cd_8196_c18e_427a,
            damage: None,
        }),
    },
    // raw.pixls.us 7361
    SampleRaw {
        file: "sony-ilce-9m3-compressed.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (6048, 4020),
            bit_depth: 15,
            pattern: "RGGB",
            default_crop: Some([8, 10, 6000, 4000]),
            black_levels: Some(([512.0, 512.0, 512.0, 512.0], [512.0, 512.0, 512.0, 512.0])),
            white_level: Some((Some(16372.0), 16383.0)),
            measured: None,
            gains: Some([2.1396484, 1.0, 1.6835938]),
            hash: 0xa885_ee45_2853_ed5f,
            damage: None,
        }),
    },
    // raw.pixls.us 7364
    SampleRaw {
        file: "sony-ilce-9m3-lossless-s.arw",
        raw: Raw::YCbCr(SampleYCbCr {
            size: (3016, 2008),
            bit_depth: 15,
            subsampling: "4:2:2",
            default_crop: Some([4, 4, 3008, 2000]),
            chroma_zero: Some(16384.0),
            hash: 0xf34b_a129_fd39_72fc,
        }),
    },
    // raw.pixls.us 7835
    SampleRaw {
        file: "sony-ilce-1m2-lossy-apsc.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (5664, 3768),
            bit_depth: 15,
            pattern: "RGGB",
            default_crop: Some([12, 12, 5616, 3744]),
            black_levels: Some(([512.0, 512.0, 512.0, 512.0], [512.0, 512.0, 512.0, 512.0])),
            white_level: Some((Some(16372.0), 16383.0)),
            measured: None,
            gains: Some([2.2753906, 1.0, 1.5742188]),
            hash: 0x666c_411b_1a15_a0f3,
            damage: None,
        }),
    },
    // raw.pixls.us 8846
    SampleRaw {
        file: "sony-ilce-7m5-compressed-hq.arw",
        raw: Raw::Unsupported(ARW_6),
    },
    // raw.pixls.us 8847
    SampleRaw {
        file: "sony-ilce-7m5-compressed.arw",
        raw: Raw::Unsupported(ARW_6),
    },
    // raw.pixls.us 8848
    SampleRaw {
        file: "sony-ilce-7m5-lossless-apsc.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4632, 3088),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([12, 8, 4608, 3072]),
            black_levels: Some(([512.0, 512.0, 512.0, 512.0], [512.0, 512.0, 512.0, 512.0])),
            white_level: Some((Some(16383.0), 16383.0)),
            measured: None,
            gains: Some([2.8271484, 1.0, 1.3203125]),
            hash: 0xd3ce_6bec_55ab_e9c0,
            damage: None,
        }),
    },
    // raw.pixls.us 8849
    SampleRaw {
        file: "sony-ilce-7m5-compressed-hq-apsc.arw",
        raw: Raw::Unsupported(ARW_6),
    },
    // raw.pixls.us 8850
    SampleRaw {
        file: "sony-ilce-7m5-compressed-apsc.arw",
        raw: Raw::Unsupported(ARW_6),
    },
    // raw.pixls.us 8021
    SampleRaw {
        file: "sony-zv-e10m2-lossless.arw",
        raw: Raw::Mosaic(SampleMosaic {
            size: (6244, 4168),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: Some([26, 20, 6192, 4128]),
            black_levels: Some(([512.0, 512.0, 512.0, 512.0], [512.0, 512.0, 512.0, 512.0])),
            white_level: Some((Some(16380.0), 16380.0)),
            measured: None,
            gains: Some([2.0097656, 1.0, 2.7246094]),
            hash: 0xa8ef_cc0d_392a_6f1c,
            damage: None,
        }),
    },
];
