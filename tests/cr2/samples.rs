// SPDX-License-Identifier: GPL-3.0-or-later

//! The previews that each downloaded CR2 sample must give.
//! `every_cr2_sample_opens_with_its_previews` checks them.

use raw_files::Orientation;

use crate::support::samples::{Jpeg, Sample, SensorRgb8, SensorRgb16};

/// The CR2 samples of `tests/samples.tsv`, CC0 files of raw.pixls.us. The places and the
/// sizes come from a walk of each file written apart from raw-files. What a JPEG picture
/// has after its end is counted from the end of the large thumbnail behind it, where there
/// is one.
pub(crate) const SAMPLES: &[Sample] = &[
    // raw.pixls.us 2102: a small raw with its color at half the width
    Sample {
        file: "canon-eos-40d-small-raw.cr2",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 34_072,
                len: 8074,
                after_eoi: 0,
            },
            SensorRgb16 {
                width: 486,
                height: 324,
                offset: 408_866,
            },
            Jpeg {
                width: 1936,
                height: 1288,
                offset: 42_426,
                len: 366_439,
                after_eoi: 0,
            },
        ],
    },
    // raw.pixls.us 1230: orientation 8, a small picture of 8 bits
    Sample {
        file: "canon-eos-digital-rebel-xt.cr2",
        orientation: Orientation::Rotate270,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 410_876,
                len: 7947,
                after_eoi: 0,
            },
            SensorRgb8 {
                width: 384,
                height: 256,
                offset: 419_335,
            },
            Jpeg {
                width: 1536,
                height: 1024,
                offset: 9728,
                len: 400_636,
                after_eoi: 0,
            },
        ],
    },
    // raw.pixls.us 1018: no 0xC640, and bytes after the raw data
    Sample {
        file: "canon-eos-20d.cr2",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 261_630,
                len: 6162,
                after_eoi: 0,
            },
            SensorRgb8 {
                width: 384,
                height: 256,
                offset: 268_304,
            },
            Jpeg {
                width: 1536,
                height: 1024,
                offset: 9728,
                len: 251_390,
                after_eoi: 0,
            },
        ],
    },
    // raw.pixls.us 6457: 12 bits, and a small picture of 16
    Sample {
        file: "canon-eos-kiss-f.cr2",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 38_124,
                len: 6715,
                after_eoi: 0,
            },
            SensorRgb16 {
                width: 486,
                height: 324,
                offset: 433_828,
            },
            Jpeg {
                width: 1936,
                height: 1288,
                offset: 44_840,
                len: 388_985,
                after_eoi: 0,
            },
        ],
    },
    // raw.pixls.us 1794: the other pattern, a JPEG larger than the photo
    Sample {
        file: "canon-eos-50d-small-raw.cr2",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 44_436,
                len: 17_898,
                after_eoi: 0,
            },
            SensorRgb16 {
                width: 594,
                height: 396,
                offset: 2_413_792,
            },
            Jpeg {
                width: 4752,
                height: 3168,
                offset: 62_336,
                len: 2_351_454,
                after_eoi: 0,
            },
        ],
    },
    // raw.pixls.us 1767: a compact with a masked border
    Sample {
        file: "canon-powershot-g12.cr2",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 19_456,
                len: 3873,
                after_eoi: 0,
            },
            SensorRgb16 {
                width: 456,
                height: 342,
                offset: 482_816,
            },
            Jpeg {
                width: 1600,
                height: 1200,
                offset: 27_648,
                len: 454_955,
                after_eoi: 0,
            },
        ],
    },
    // raw.pixls.us 2101: a mosaic of 14 bits
    Sample {
        file: "canon-eos-40d.cr2",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 34_072,
                len: 8071,
                after_eoi: 0,
            },
            SensorRgb16 {
                width: 486,
                height: 324,
                offset: 408_086,
            },
            Jpeg {
                width: 1936,
                height: 1288,
                offset: 42_424,
                len: 365_662,
                after_eoi: 0,
            },
        ],
    },
    // raw.pixls.us 760: a compact without 0xC6C5
    Sample {
        file: "canon-powershot-g9.cr2",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 33_792,
                len: 3569,
                after_eoi: 0,
            },
            SensorRgb16 {
                width: 500,
                height: 375,
                offset: 439_296,
            },
            Jpeg {
                width: 1600,
                height: 1200,
                offset: 37_376,
                len: 401_511,
                after_eoi: 0,
            },
        ],
    },
    // raw.pixls.us 1793: a small raw with its color at half the width and height
    Sample {
        file: "canon-eos-50d-medium-raw.cr2",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 44_436,
                len: 17_779,
                after_eoi: 0,
            },
            SensorRgb16 {
                width: 596,
                height: 396,
                offset: 2_396_476,
            },
            Jpeg {
                width: 4752,
                height: 3168,
                offset: 62_216,
                len: 2_334_259,
                after_eoi: 0,
            },
        ],
    },
    // raw.pixls.us 1357: a GPS position
    Sample {
        file: "canon-powershot-s100.cr2",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 19_456,
                len: 5070,
                after_eoi: 0,
            },
            SensorRgb16 {
                width: 500,
                height: 375,
                offset: 562_688,
            },
            Jpeg {
                width: 1600,
                height: 1200,
                offset: 27_648,
                len: 534_862,
                after_eoi: 0,
            },
        ],
    },
    // raw.pixls.us 1065: a raw directory with a size of its own
    Sample {
        file: "canon-eos-7d-mark-ii-medium-raw.cr2",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 37_532,
                len: 7397,
                after_eoi: 0,
            },
            SensorRgb16 {
                width: 456,
                height: 304,
                offset: 852_384,
            },
            Jpeg {
                width: 5472,
                height: 3648,
                offset: 44_932,
                len: 807_451,
                after_eoi: 0,
            },
        ],
    },
    // raw.pixls.us 1744: a thumbnail with bytes after it
    Sample {
        file: "canon-eos-1100d.cr2",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 55_040,
                len: 9824,
                after_eoi: 14,
            },
            SensorRgb16 {
                width: 544,
                height: 356,
                offset: 1_239_740,
            },
            Jpeg {
                width: 4272,
                height: 2848,
                offset: 64_864,
                len: 1_174_874,
                after_eoi: 0,
            },
        ],
    },
    // raw.pixls.us 1277: a large thumbnail behind the JPEG picture
    Sample {
        file: "canon-powershot-g7-x.cr2",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 22_528,
                len: 12_572,
                after_eoi: 0,
            },
            SensorRgb16 {
                width: 456,
                height: 304,
                offset: 825_344,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 557_568,
                len: 267_314,
                after_eoi: 0,
            },
            Jpeg {
                width: 2304,
                height: 1536,
                offset: 39_936,
                len: 784_946,
                after_eoi: 0,
            },
        ],
    },
    // raw.pixls.us 1758: a large thumbnail behind a JPEG of full size
    Sample {
        file: "canon-eos-m10.cr2",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 53_248,
                len: 12_455,
                after_eoi: 0,
            },
            SensorRgb16 {
                width: 440,
                height: 294,
                offset: 4_191_232,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 3_737_600,
                len: 453_346,
                after_eoi: 0,
            },
            Jpeg {
                width: 5184,
                height: 3456,
                offset: 70_656,
                len: 4_120_290,
                after_eoi: 0,
            },
        ],
    },
    // raw.pixls.us 983: a mosaic whose JPEG has lines of two rows
    Sample {
        file: "canon-eos-5d-mark-iv.cr2",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 54_792,
                len: 15_191,
                after_eoi: 0,
            },
            SensorRgb16 {
                width: 430,
                height: 284,
                offset: 2_215_016,
            },
            Jpeg {
                width: 6720,
                height: 4480,
                offset: 69_984,
                len: 2_145_029,
                after_eoi: 0,
            },
        ],
    },
    // raw.pixls.us 980: Dual Pixel RAW, five directories
    Sample {
        file: "canon-eos-5d-mark-iv-dual-pixel-raw.cr2",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 54_792,
                len: 15_249,
                after_eoi: 0,
            },
            SensorRgb16 {
                width: 430,
                height: 284,
                offset: 2_166_336,
            },
            Jpeg {
                width: 6720,
                height: 4480,
                offset: 70_048,
                len: 2_096_284,
                after_eoi: 0,
            },
        ],
    },
];
