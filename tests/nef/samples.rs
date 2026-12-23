// SPDX-License-Identifier: GPL-3.0-or-later

//! The previews that each downloaded NEF sample must give.
//! `every_z9_sample_opens_with_its_four_previews` and
//! `every_sample_of_the_other_nikon_bodies_opens_with_its_previews` check
//! them.

use raw_files::Orientation;

use crate::support::samples::{Jpeg, Rgb8, Sample};

// Real files, downloaded: 50 NEF and NRW files of raw.pixls.us, all CC0, the
// three of the Z 9, one per compression mode, and 47 files of 36 other
// Nikon bodies. They are listed with their hashes in `tests/samples.tsv`;
// `scripts/fetch-samples.sh` downloads them. They are too large to commit,
// so a test whose file is absent says so and passes: the suite runs
// offline.

/// The Z 9 samples, each with its four previews, smallest first: the IFD0
/// thumbnail, the MakerNote's preview, the medium JPEG in SubIFD2 and the
/// full-size JPEG in SubIFD0. None is padded after its end-of-image marker.
pub(crate) const SAMPLES: &[Sample] = &[
    // Z 9, 14-bit lossless compression (raw.pixls.us 5146)
    Sample {
        file: "nikon-z9-lossless.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 222_540,
                len: 9_354,
                after_eoi: 0,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 99_432,
                len: 122_857,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 332_288,
                len: 1_075_885,
                after_eoi: 0,
            },
            Jpeg {
                width: 8256,
                height: 5504,
                offset: 1_408_512,
                len: 6_492_228,
                after_eoi: 0,
            },
        ],
    },
    // Z 9, High Efficiency* (raw.pixls.us 5147)
    Sample {
        file: "nikon-z9-he-star.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 229_076,
                len: 9_823,
                after_eoi: 0,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 99_372,
                len: 129_452,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 338_944,
                len: 927_453,
                after_eoi: 0,
            },
            Jpeg {
                width: 8256,
                height: 5504,
                offset: 1_266_688,
                len: 5_760_370,
                after_eoi: 0,
            },
        ],
    },
    // Z 9, High Efficiency (raw.pixls.us 5148)
    Sample {
        file: "nikon-z9-he.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 219_300,
                len: 10_165,
                after_eoi: 0,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 99_372,
                len: 119_678,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 329_728,
                len: 1_081_068,
                after_eoi: 0,
            },
            Jpeg {
                width: 8256,
                height: 5504,
                offset: 1_411_072,
                len: 6_288_717,
                after_eoi: 0,
            },
        ],
    },
];

/// The samples of 36 other bodies, from the D1H of 2001 to the Z5II of 2025,
/// each with the previews the reader finds in it, smallest first. They are the
/// MakerNote's JPEG; the largest JPEG, in SubIFD0, on every file but the D1H's,
/// the D1X's, the D2H's, the D100's and the E5700's; a JPEG 1080 pixels high in
/// SubIFD2 on the D750, D810, D850, D780, D5600, Z 6, Z f, Z6III, Z5II, Z50II,
/// D5, D6, D4S, Z 30, Z fc, D600, D7100, D3200, P950 and A1000; and a 160 by
/// 120 JPEG in IFD0 on the Z f, the Z6III, the Z5II, the Z50II, the P7800, the
/// P950 and the A1000. The tables were made from a walk of each file's IFDs and
/// MakerNote, by the reader's rules. The one JPEG of the D1H and of the D1X is
/// in a MakerNote of the headerless layout, whose offsets count from the start
/// of the file. One file gives fewer JPEGs than it holds: the P7800's MakerNote
/// JPEG starts where the MakerNote's declared length ends, outside it, so it
/// gives two. The P950's JPEG in SubIFD2 is padded after its end-of-image
/// marker by 42,527 bytes, and three of the A1000's by one. No other file's is.
/// Only the Z 30's IFD0 asks for a rotation, of 270 degrees clockwise
/// (Orientation 8), which each of its previews reports.
pub(crate) const OTHER_SAMPLES: &[Sample] = &[
    // D1H, 12-bit uncompressed (raw.pixls.us 5364)
    Sample {
        file: "nikon-d1h-12bit-uncompressed.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 28_256,
            },
            Jpeg {
                width: 570,
                height: 375,
                offset: 3_688,
                len: 24_567,
                after_eoi: 0,
            },
        ],
    },
    // D1X, 12-bit lossy (raw.pixls.us 1785)
    Sample {
        file: "nikon-d1x-12bit-lossy.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 32_418,
            },
            Jpeg {
                width: 570,
                height: 375,
                offset: 4_878,
                len: 27_540,
                after_eoi: 0,
            },
        ],
    },
    // D1X, 12-bit uncompressed (raw.pixls.us 1786)
    Sample {
        file: "nikon-d1x-12bit-uncompressed.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 30_672,
            },
            Jpeg {
                width: 570,
                height: 375,
                offset: 3_688,
                len: 26_984,
                after_eoi: 0,
            },
        ],
    },
    // D100, 12-bit uncompressed (raw.pixls.us 2996)
    Sample {
        file: "nikon-d100-12bit-uncompressed.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 113_950,
            },
            Jpeg {
                width: 570,
                height: 375,
                offset: 6_260,
                len: 107_689,
                after_eoi: 0,
            },
        ],
    },
    // D70, 12-bit lossy (raw.pixls.us 2060)
    Sample {
        file: "nikon-d70-12bit-lossy.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 34_730,
            },
            Jpeg {
                width: 564,
                height: 372,
                offset: 8_112,
                len: 26_618,
                after_eoi: 0,
            },
            Jpeg {
                width: 3008,
                height: 2000,
                offset: 131_072,
                len: 703_881,
                after_eoi: 0,
            },
        ],
    },
    // D200, 12-bit lossy (raw.pixls.us 8079)
    Sample {
        file: "nikon-d200-12bit-lossy.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 121_708,
            },
            Jpeg {
                width: 570,
                height: 375,
                offset: 9_096,
                len: 112_612,
                after_eoi: 0,
            },
            Jpeg {
                width: 3872,
                height: 2592,
                offset: 179_712,
                len: 1_107_857,
                after_eoi: 0,
            },
        ],
    },
    // D300, 12-bit lossy (raw.pixls.us 928)
    Sample {
        file: "nikon-d300-12bit-lossy.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 98_692,
            },
            Jpeg {
                width: 570,
                height: 375,
                offset: 10_496,
                len: 88_176,
                after_eoi: 0,
            },
            Jpeg {
                width: 4288,
                height: 2848,
                offset: 156_672,
                len: 543_086,
                after_eoi: 0,
            },
        ],
    },
    // D700, 12-bit lossy (raw.pixls.us 2255)
    Sample {
        file: "nikon-d700-12bit-lossy.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 117_638,
            },
            Jpeg {
                width: 570,
                height: 375,
                offset: 12_064,
                len: 105_573,
                after_eoi: 0,
            },
            Jpeg {
                width: 4256,
                height: 2832,
                offset: 175_616,
                len: 1_747_382,
                after_eoi: 0,
            },
        ],
    },
    // D7000, 12-bit lossy (raw.pixls.us 961)
    Sample {
        file: "nikon-d7000-12bit-lossy.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 123_516,
            },
            Jpeg {
                width: 570,
                height: 375,
                offset: 17_336,
                len: 106_160,
                after_eoi: 0,
            },
            Jpeg {
                width: 4928,
                height: 3264,
                offset: 181_504,
                len: 1_175_901,
                after_eoi: 0,
            },
        ],
    },
    // D750, 12-bit lossy (raw.pixls.us 895)
    Sample {
        file: "nikon-d750-12bit-lossy.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 161_104,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 45_636,
                len: 115_449,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 219_648,
                len: 751_668,
                after_eoi: 0,
            },
            Jpeg {
                width: 6016,
                height: 4016,
                offset: 971_776,
                len: 981_911,
                after_eoi: 0,
            },
        ],
    },
    // D810, 12-bit small raw (raw.pixls.us 2036)
    Sample {
        file: "nikon-d810-12bit-small.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 206_912,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 44_964,
                len: 161_928,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 265_216,
                len: 914_381,
                after_eoi: 0,
            },
            Jpeg {
                width: 3680,
                height: 2456,
                offset: 1_179_648,
                len: 717_240,
                after_eoi: 0,
            },
        ],
    },
    // D850, 12-bit lossless small raw (raw.pixls.us 1835)
    Sample {
        file: "nikon-d850-12bit-lossless-small.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 203_304,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 54_768,
                len: 148_517,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 261_632,
                len: 1_108_506,
                after_eoi: 0,
            },
            Jpeg {
                width: 4128,
                height: 2752,
                offset: 1_370_624,
                len: 1_325_032,
                after_eoi: 0,
            },
        ],
    },
    // D780, 12-bit lossy (raw.pixls.us 3827)
    Sample {
        file: "nikon-d780-12bit-lossy.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 215_936,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 74_200,
                len: 141_716,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 274_944,
                len: 904_449,
                after_eoi: 0,
            },
            Jpeg {
                width: 6048,
                height: 4024,
                offset: 1_179_648,
                len: 3_347_446,
                after_eoi: 0,
            },
        ],
    },
    // Z 6, 12-bit small raw (raw.pixls.us 3587)
    Sample {
        file: "nikon-z6-12bit-small.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 213_952,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 76_256,
                len: 137_675,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 1_428_992,
                len: 737_043,
                after_eoi: 0,
            },
            Jpeg {
                width: 3024,
                height: 2016,
                offset: 2_166_272,
                len: 432_488,
                after_eoi: 0,
            },
        ],
    },
    // Z f, 14-bit (raw.pixls.us 6887)
    Sample {
        file: "nikon-zf-14bit.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 257_992,
                len: 11_483,
                after_eoi: 0,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 104_444,
                len: 153_528,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 370_176,
                len: 1_078_641,
                after_eoi: 0,
            },
            Jpeg {
                width: 6048,
                height: 4032,
                offset: 1_448_960,
                len: 2_825_901,
                after_eoi: 0,
            },
        ],
    },
    // Z6III, 14-bit, 3:2 (raw.pixls.us 7810)
    Sample {
        file: "nikon-z6iii-14bit-3x2.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 230_632,
                len: 10_676,
                after_eoi: 0,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 104_680,
                len: 125_933,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 367_616,
                len: 803_433,
                after_eoi: 0,
            },
            Jpeg {
                width: 3984,
                height: 2656,
                offset: 1_171_456,
                len: 1_340_854,
                after_eoi: 0,
            },
        ],
    },
    // Z6III, 14-bit, 16:9 (raw.pixls.us 7809)
    Sample {
        file: "nikon-z6iii-14bit-16x9.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 213_984,
                len: 13_103,
                after_eoi: 0,
            },
            Jpeg {
                width: 640,
                height: 360,
                offset: 104_680,
                len: 109_283,
                after_eoi: 0,
            },
            Jpeg {
                width: 1920,
                height: 1080,
                offset: 312_320,
                len: 989_322,
                after_eoi: 0,
            },
            Jpeg {
                width: 6048,
                height: 3400,
                offset: 1_302_016,
                len: 2_546_957,
                after_eoi: 0,
            },
        ],
    },
    // Z6III, 14-bit, 1:1 (raw.pixls.us 7808)
    Sample {
        file: "nikon-z6iii-14bit-1x1.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 210_680,
                len: 12_538,
                after_eoi: 0,
            },
            Jpeg {
                width: 480,
                height: 480,
                offset: 104_680,
                len: 105_980,
                after_eoi: 0,
            },
            Jpeg {
                width: 1080,
                height: 1080,
                offset: 307_200,
                len: 553_902,
                after_eoi: 0,
            },
            Jpeg {
                width: 4032,
                height: 4032,
                offset: 861_184,
                len: 2_027_564,
                after_eoi: 0,
            },
        ],
    },
    // Coolpix A, 14-bit lossy (raw.pixls.us 2238)
    Sample {
        file: "nikon-coolpix-a-14bit-lossy.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 123_516,
            },
            Jpeg {
                width: 570,
                height: 375,
                offset: 18_092,
                len: 105_404,
                after_eoi: 0,
            },
            Jpeg {
                width: 4928,
                height: 3264,
                offset: 181_504,
                len: 1_772_400,
                after_eoi: 0,
            },
        ],
    },
    // Coolpix P7800, 12-bit, an NRW file (raw.pixls.us 1425)
    Sample {
        file: "nikon-coolpix-p7800-12bit.nrw",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 30_830,
                len: 4_178,
                after_eoi: 0,
            },
            Jpeg {
                width: 4000,
                height: 3000,
                offset: 24_420_544,
                len: 2_571_557,
                after_eoi: 0,
            },
        ],
    },
    // E5700, 12-bit uncompressed (raw.pixls.us 4456)
    Sample {
        file: "nikon-e5700-12bit-uncompressed.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 55_369,
            },
            Jpeg {
                width: 640,
                height: 480,
                offset: 14_409,
                len: 38_758,
                after_eoi: 0,
            },
        ],
    },
    // Coolpix P950, 12-bit, an NRW file (raw.pixls.us 3806)
    Sample {
        file: "nikon-coolpix-p950-12bit.nrw",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 403_808,
                len: 7_131,
                after_eoi: 0,
            },
            Jpeg {
                width: 1440,
                height: 1080,
                offset: 15_008,
                len: 388_800,
                after_eoi: 42_527,
            },
            Jpeg {
                width: 4608,
                height: 3456,
                offset: 24_482_048,
                len: 1_838_433,
                after_eoi: 0,
            },
        ],
    },
    // Coolpix A1000, 12-bit, an NRW file (raw.pixls.us 4337)
    Sample {
        file: "nikon-coolpix-a1000-12bit.nrw",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 54_834,
                len: 5_159,
                after_eoi: 0,
            },
            Jpeg {
                width: 640,
                height: 480,
                offset: 5_408,
                len: 49_366,
                after_eoi: 1,
            },
            Jpeg {
                width: 1440,
                height: 1080,
                offset: 59_993,
                len: 425_029,
                after_eoi: 1,
            },
            Jpeg {
                width: 4608,
                height: 3456,
                offset: 485_022,
                len: 2_906_337,
                after_eoi: 1,
            },
        ],
    },
    // E8400, 12-bit uncompressed (raw.pixls.us 2082)
    Sample {
        file: "nikon-e8400-12bit-uncompressed.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 56_560,
            },
            Jpeg {
                width: 640,
                height: 480,
                offset: 15_597,
                len: 35_357,
                after_eoi: 0,
            },
            Jpeg {
                width: 1600,
                height: 1200,
                offset: 114_160,
                len: 249_947,
                after_eoi: 0,
            },
        ],
    },
    // Nikon 1 J1, 12-bit lossy (raw.pixls.us 2956)
    Sample {
        file: "nikon-1-j1-12bit-lossy.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 812_136,
            },
            Jpeg {
                width: 1616,
                height: 1080,
                offset: 23_612,
                len: 788_523,
                after_eoi: 0,
            },
            Jpeg {
                width: 3872,
                height: 2592,
                offset: 870_144,
                len: 633_831,
                after_eoi: 0,
            },
        ],
    },
    // D5600, 12-bit lossy, live view (raw.pixls.us 1415)
    Sample {
        file: "nikon-d5600-12bit-lossy.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 167_788,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 39_528,
                len: 128_239,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 226_304,
                len: 841_313,
                after_eoi: 0,
            },
            Jpeg {
                width: 6000,
                height: 4000,
                offset: 1_068_032,
                len: 2_582_334,
                after_eoi: 0,
            },
        ],
    },
    // Z5II, 14-bit, 1:1 (raw.pixls.us 7735)
    Sample {
        file: "nikon-z5ii-14bit-1x1.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 231_396,
                len: 7_778,
                after_eoi: 0,
            },
            Jpeg {
                width: 480,
                height: 480,
                offset: 105_152,
                len: 126_225,
                after_eoi: 0,
            },
            Jpeg {
                width: 1080,
                height: 1080,
                offset: 323_072,
                len: 642_001,
                after_eoi: 0,
            },
            Jpeg {
                width: 4032,
                height: 4032,
                offset: 965_120,
                len: 1_777_421,
                after_eoi: 0,
            },
        ],
    },
    // Z5II, 14-bit, 16:9 (raw.pixls.us 7736)
    Sample {
        file: "nikon-z5ii-14bit-16x9.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 230_180,
                len: 7_805,
                after_eoi: 0,
            },
            Jpeg {
                width: 640,
                height: 360,
                offset: 105_152,
                len: 125_010,
                after_eoi: 0,
            },
            Jpeg {
                width: 1920,
                height: 1080,
                offset: 323_072,
                len: 1_095_945,
                after_eoi: 0,
            },
            Jpeg {
                width: 6048,
                height: 3400,
                offset: 1_419_264,
                len: 2_127_142,
                after_eoi: 0,
            },
        ],
    },
    // Z50II, 14-bit, 1:1 (raw.pixls.us 7767)
    Sample {
        file: "nikon-z50ii-14bit-1x1.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 204_092,
                len: 12_678,
                after_eoi: 0,
            },
            Jpeg {
                width: 480,
                height: 480,
                offset: 105_092,
                len: 98_979,
                after_eoi: 0,
            },
            Jpeg {
                width: 1080,
                height: 1080,
                offset: 301_056,
                len: 730_293,
                after_eoi: 0,
            },
            Jpeg {
                width: 3712,
                height: 3712,
                offset: 1_031_680,
                len: 2_199_584,
                after_eoi: 0,
            },
        ],
    },
    // Z50II, 14-bit, 16:9 (raw.pixls.us 7770)
    Sample {
        file: "nikon-z50ii-14bit-16x9.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 212_828,
                len: 10_731,
                after_eoi: 0,
            },
            Jpeg {
                width: 640,
                height: 360,
                offset: 105_092,
                len: 107_717,
                after_eoi: 0,
            },
            Jpeg {
                width: 1920,
                height: 1080,
                offset: 308_736,
                len: 1_192_916,
                after_eoi: 0,
            },
            Jpeg {
                width: 5568,
                height: 3128,
                offset: 1_501_696,
                len: 2_259_600,
                after_eoi: 0,
            },
        ],
    },
    // Z6III, 14-bit High Efficiency*, 1:1 (raw.pixls.us 7812)
    Sample {
        file: "nikon-z6iii-14bit-1x1-he-star.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 210_748,
                len: 12_595,
                after_eoi: 0,
            },
            Jpeg {
                width: 480,
                height: 480,
                offset: 104_680,
                len: 106_050,
                after_eoi: 0,
            },
            Jpeg {
                width: 1080,
                height: 1080,
                offset: 307_712,
                len: 551_924,
                after_eoi: 0,
            },
            Jpeg {
                width: 4032,
                height: 4032,
                offset: 859_648,
                len: 2_049_047,
                after_eoi: 0,
            },
        ],
    },
    // Z6III, 14-bit High Efficiency*, 16:9 (raw.pixls.us 7813)
    Sample {
        file: "nikon-z6iii-14bit-16x9-he-star.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 214_952,
                len: 13_115,
                after_eoi: 0,
            },
            Jpeg {
                width: 640,
                height: 360,
                offset: 104_680,
                len: 110_253,
                after_eoi: 0,
            },
            Jpeg {
                width: 1920,
                height: 1080,
                offset: 313_344,
                len: 992_802,
                after_eoi: 0,
            },
            Jpeg {
                width: 6048,
                height: 3400,
                offset: 1_306_624,
                len: 2_572_041,
                after_eoi: 0,
            },
        ],
    },
    // D5, 14-bit lossy, live view (raw.pixls.us 2218)
    Sample {
        file: "nikon-d5-14bit-lossy.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 216_932,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 51_968,
                len: 164_946,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 275_456,
                len: 979_610,
                after_eoi: 0,
            },
            Jpeg {
                width: 5568,
                height: 3712,
                offset: 1_255_424,
                len: 2_623_669,
                after_eoi: 0,
            },
        ],
    },
    // Z 30, 12-bit lossless, rotated (raw.pixls.us 5812)
    Sample {
        file: "nikon-z30-12bit-lossless.nef",
        orientation: Orientation::Rotate270,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 198_312,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 95_044,
                len: 103_247,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 257_024,
                len: 714_194,
                after_eoi: 0,
            },
            Jpeg {
                width: 5568,
                height: 3712,
                offset: 971_264,
                len: 1_350_653,
                after_eoi: 0,
            },
        ],
    },
    // Z fc, 12-bit lossless, manual focus (raw.pixls.us 8559)
    Sample {
        file: "nikon-zfc-12bit-lossless.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 210_864,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 96_684,
                len: 114_159,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 269_824,
                len: 1_078_447,
                after_eoi: 0,
            },
            Jpeg {
                width: 5568,
                height: 3712,
                offset: 1_348_608,
                len: 2_827_393,
                after_eoi: 0,
            },
        ],
    },
    // D5100, 14-bit uncompressed in many strips (raw.pixls.us 1598)
    Sample {
        file: "nikon-d5100-14bit-uncompressed.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 110_800,
            },
            Jpeg {
                width: 570,
                height: 375,
                offset: 16_620,
                len: 94_160,
                after_eoi: 0,
            },
            Jpeg {
                width: 4928,
                height: 3264,
                offset: 173_184,
                len: 1_325_152,
                after_eoi: 0,
            },
        ],
    },
    // D4S, 14-bit uncompressed in one strip (raw.pixls.us 2224)
    Sample {
        file: "nikon-d4s-14bit-uncompressed.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 171_820,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 44_124,
                len: 127_678,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 229_888,
                len: 819_269,
                after_eoi: 0,
            },
            Jpeg {
                width: 4928,
                height: 3280,
                offset: 1_049_600,
                len: 980_885,
                after_eoi: 0,
            },
        ],
    },
    // Nikon 1 J5, 12-bit lossy with a split row (raw.pixls.us 1342)
    Sample {
        file: "nikon-1-j5-12bit-lossy.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 492_032,
            },
            Jpeg {
                width: 1616,
                height: 1080,
                offset: 27_648,
                len: 463_747,
                after_eoi: 0,
            },
            Jpeg {
                width: 5568,
                height: 3712,
                offset: 550_400,
                len: 4_380_792,
                after_eoi: 0,
            },
        ],
    },
    // D6, 14-bit lossy (raw.pixls.us 4721)
    Sample {
        file: "nikon-d6-14bit-lossy.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 146_928,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 94_744,
                len: 52_163,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 205_824,
                len: 326_380,
                after_eoi: 0,
            },
            Jpeg {
                width: 5568,
                height: 3712,
                offset: 532_480,
                len: 502_097,
                after_eoi: 0,
            },
        ],
    },
    // D600, 14-bit lossless (raw.pixls.us 916)
    Sample {
        file: "nikon-d600-14bit-lossless.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 120_196,
            },
            Jpeg {
                width: 570,
                height: 375,
                offset: 25_432,
                len: 94_744,
                after_eoi: 0,
            },
            Jpeg {
                width: 1632,
                height: 1080,
                offset: 178_688,
                len: 814_417,
                after_eoi: 0,
            },
            Jpeg {
                width: 6016,
                height: 4016,
                offset: 993_280,
                len: 2_544_081,
                after_eoi: 0,
            },
        ],
    },
    // D7100, 14-bit lossless (raw.pixls.us 1855)
    Sample {
        file: "nikon-d7100-14bit-lossless.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 125_952,
            },
            Jpeg {
                width: 570,
                height: 375,
                offset: 27_136,
                len: 98_029,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 184_320,
                len: 993_611,
                after_eoi: 0,
            },
            Jpeg {
                width: 6000,
                height: 4000,
                offset: 1_178_112,
                len: 2_025_093,
                after_eoi: 0,
            },
        ],
    },
    // D3200, 12-bit lossy (raw.pixls.us 743)
    Sample {
        file: "nikon-d3200-12bit-lossy.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 114_332,
            },
            Jpeg {
                width: 570,
                height: 375,
                offset: 24_076,
                len: 90_238,
                after_eoi: 0,
            },
            Jpeg {
                width: 1632,
                height: 1080,
                offset: 172_544,
                len: 732_166,
                after_eoi: 0,
            },
            Jpeg {
                width: 6016,
                height: 4000,
                offset: 905_216,
                len: 2_338_541,
                after_eoi: 0,
            },
        ],
    },
    // D4S, 12-bit uncompressed (raw.pixls.us 2222)
    Sample {
        file: "nikon-d4s-12bit-uncompressed.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 172_280,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 44_136,
                len: 128_124,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 230_400,
                len: 828_267,
                after_eoi: 0,
            },
            Jpeg {
                width: 4928,
                height: 3280,
                offset: 1_058_816,
                len: 989_412,
                after_eoi: 0,
            },
        ],
    },
    // D4S, 12-bit small raw (raw.pixls.us 2227)
    Sample {
        file: "nikon-d4s-12bit-small.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 184_268,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 44_136,
                len: 140_112,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 242_688,
                len: 871_884,
                after_eoi: 0,
            },
            Jpeg {
                width: 2464,
                height: 1640,
                offset: 1_114_624,
                len: 336_866,
                after_eoi: 0,
            },
        ],
    },
    // D6, 12-bit uncompressed (raw.pixls.us 4724)
    Sample {
        file: "nikon-d6-12bit-uncompressed.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 146_100,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 94_108,
                len: 51_974,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 204_800,
                len: 323_815,
                after_eoi: 0,
            },
            Jpeg {
                width: 5568,
                height: 3712,
                offset: 528_896,
                len: 500_020,
                after_eoi: 0,
            },
        ],
    },
    // D6, 14-bit uncompressed (raw.pixls.us 4717)
    Sample {
        file: "nikon-d6-14bit-uncompressed.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 147_228,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 94_908,
                len: 52_299,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 205_824,
                len: 327_425,
                after_eoi: 0,
            },
            Jpeg {
                width: 5568,
                height: 3712,
                offset: 533_504,
                len: 502_488,
                after_eoi: 0,
            },
        ],
    },
    // D2H, 12-bit uncompressed (raw.pixls.us 5632)
    Sample {
        file: "nikon-d2h-12bit-uncompressed.nef",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 160,
                height: 120,
                offset: 122_574,
            },
            Jpeg {
                width: 570,
                height: 375,
                offset: 6_820,
                len: 115_753,
                after_eoi: 0,
            },
        ],
    },
];
