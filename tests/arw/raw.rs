// SPDX-License-Identifier: GPL-3.0-or-later

//! What reading the raw data of each downloaded Sony sample must give.
//! `every_sony_samples_raw_data_reads_or_is_refused` checks them.

use crate::support::samples::refusals::{
    ARW_1, ARW_6, DSLR_A100, ENCRYPTED, FOUR_SAMPLES, PACKED_12, SONY_BLOCKS, SONY_LOSSLESS,
    SONY_LOSSLESS_YCBCR,
};
use crate::support::samples::{Raw, SampleMosaic, SampleRaw};

/// The raw data of every Sony sample, in the order of `tests/samples.tsv`, the ARQ of the large tier among them:
/// the image it decodes to, or the layout it is refused as. The hash of
/// each image was taken once every sample had been compared, by hand, with
/// what LibRaw 0.22.3's `unprocessed_raw` writes for the file.
pub(crate) const RAW: &[SampleRaw] = &[
    // raw.pixls.us 964
    SampleRaw {
        file: "sony-slt-a55.arw",
        raw: Raw::Unsupported(SONY_BLOCKS),
    },
    // raw.pixls.us 968
    SampleRaw {
        file: "sony-ilce-7m2.arw",
        raw: Raw::Unsupported(SONY_BLOCKS),
    },
    // raw.pixls.us 1310
    SampleRaw {
        file: "sony-ilce-7rm2-compressed.arw",
        raw: Raw::Unsupported(SONY_BLOCKS),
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
        raw: Raw::Unsupported(SONY_BLOCKS),
    },
    // raw.pixls.us 1541
    SampleRaw {
        file: "sony-ilce-9-compressed.arw",
        raw: Raw::Unsupported(SONY_BLOCKS),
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
            white_level: Some(16383.0),
            measured: None,
            gains: Some([2.4570312, 1.0, 1.5625]),
            hash: 0x9490_0535_e2d0_d6f9,
            damage: None,
        }),
    },
    // raw.pixls.us 1582
    SampleRaw {
        file: "sony-ilce-7s.arw",
        raw: Raw::Unsupported(SONY_BLOCKS),
    },
    // raw.pixls.us 2271
    SampleRaw {
        file: "sony-dslr-a200.arw",
        raw: Raw::Unsupported(ARW_1),
    },
    // raw.pixls.us 2346
    SampleRaw {
        file: "sony-dslr-a100.arw",
        raw: Raw::Unsupported(DSLR_A100),
    },
    // raw.pixls.us 2521
    SampleRaw {
        file: "sony-dslr-a700.arw",
        raw: Raw::Unsupported(SONY_BLOCKS),
    },
    // raw.pixls.us 3012
    SampleRaw {
        file: "sony-dsc-rx100m6-1x1.arw",
        raw: Raw::Unsupported(SONY_BLOCKS),
    },
    // raw.pixls.us 3015
    SampleRaw {
        file: "sony-dsc-rx100m6-16x9.arw",
        raw: Raw::Unsupported(SONY_BLOCKS),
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
            white_level: Some(16383.0),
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
        raw: Raw::Unsupported(SONY_BLOCKS),
    },
    // raw.pixls.us 4051
    SampleRaw {
        file: "hasselblad-lunar.arw",
        raw: Raw::Unsupported(SONY_BLOCKS),
    },
    // raw.pixls.us 4466
    SampleRaw {
        file: "sony-ilce-1-lossless.arw",
        raw: Raw::Unsupported(SONY_LOSSLESS),
    },
    // raw.pixls.us 5418
    SampleRaw {
        file: "sony-ilce-7sm3.arw",
        raw: Raw::Unsupported(SONY_BLOCKS),
    },
    // raw.pixls.us 5811
    SampleRaw {
        file: "sony-dsc-rx100.arw",
        raw: Raw::Unsupported(SONY_BLOCKS),
    },
    // raw.pixls.us 5858
    SampleRaw {
        file: "sony-dslr-a900.arw",
        raw: Raw::Unsupported(PACKED_12),
    },
    // raw.pixls.us 6736
    SampleRaw {
        file: "sony-ilce-6700-lossless.arw",
        raw: Raw::Unsupported(SONY_LOSSLESS),
    },
    // raw.pixls.us 6929
    SampleRaw {
        file: "sony-ilce-7m4-lossless-l.arw",
        raw: Raw::Unsupported(SONY_LOSSLESS),
    },
    // raw.pixls.us 6930
    SampleRaw {
        file: "sony-ilce-7m4-lossless-m.arw",
        raw: Raw::Unsupported(SONY_LOSSLESS_YCBCR),
    },
    // raw.pixls.us 6931
    SampleRaw {
        file: "sony-ilce-7m4-lossless-s.arw",
        raw: Raw::Unsupported(SONY_LOSSLESS_YCBCR),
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
            white_level: Some(16383.0),
            measured: None,
            gains: Some([2.3105469, 1.0, 1.8496094]),
            hash: 0x4525_00fb_d500_a68d,
            damage: None,
        }),
    },
    // raw.pixls.us 6936
    SampleRaw {
        file: "sony-ilce-7m4-compressed-apsc.arw",
        raw: Raw::Unsupported(SONY_BLOCKS),
    },
    // raw.pixls.us 7361
    SampleRaw {
        file: "sony-ilce-9m3-compressed.arw",
        raw: Raw::Unsupported(SONY_BLOCKS),
    },
    // raw.pixls.us 7364
    SampleRaw {
        file: "sony-ilce-9m3-lossless-s.arw",
        raw: Raw::Unsupported(SONY_LOSSLESS_YCBCR),
    },
    // raw.pixls.us 7835
    SampleRaw {
        file: "sony-ilce-1m2-lossy-apsc.arw",
        raw: Raw::Unsupported(SONY_BLOCKS),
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
        raw: Raw::Unsupported(SONY_LOSSLESS),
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
];
