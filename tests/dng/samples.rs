// SPDX-License-Identifier: GPL-3.0-or-later

//! The previews that each downloaded DNG sample must give.
//! `every_dng_sample_opens_with_the_previews_the_notes_predict` checks them.

use raw_files::Orientation;

use crate::support::samples::{Jpeg, Rgb8, Sample};

/// The DNG samples of `tests/samples.tsv`, CC0 files of raw.pixls.us, each
/// with the previews the DNG notes predict for it. Their places and sizes
/// come from a walk of each file written apart from raw-files.
pub(crate) const SAMPLES: &[Sample] = &[
    // raw.pixls.us 2671: one directory, a mosaic as lossless JPEG
    Sample {
        file: "canon-eos-60d-mosaic-jpeg.dng",
        orientation: Orientation::NoTransforms,
        previews: &[],
    },
    // raw.pixls.us 2649: a preview in pixels and one as JPEG
    Sample {
        file: "canon-eos-5d-mark-iii-mosaic-jpeg.dng",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 256,
                height: 143,
                offset: 8_312,
            },
            Jpeg {
                width: 1904,
                height: 1064,
                offset: 118_136,
                len: 344_240,
                after_eoi: 0,
            },
        ],
    },
    // raw.pixls.us 7280: no preview
    Sample {
        file: "sigma-fp-8bit.dng",
        orientation: Orientation::NoTransforms,
        previews: &[],
    },
    // raw.pixls.us 3215: linear raw of one sample, big-endian, beside a
    // 16-bit grayscale thumbnail, which is no preview
    Sample {
        file: "plustek-opticfilm-8100.dng",
        orientation: Orientation::NoTransforms,
        previews: &[],
    },
    // raw.pixls.us 6584: linear raw of three samples
    Sample {
        file: "canon-eos-1d-x-linear.dng",
        orientation: Orientation::NoTransforms,
        previews: &[Rgb8 {
            width: 255,
            height: 255,
            offset: 2_494_164,
        }],
    },
    // raw.pixls.us 2685: a preview in pixels whose BitsPerSample is 8, 0, 8
    Sample {
        file: "lg-h870.dng",
        orientation: Orientation::NoTransforms,
        previews: &[Rgb8 {
            width: 1040,
            height: 780,
            offset: 16_226_048,
        }],
    },
    // raw.pixls.us 3974: a pointer to bytes that are no directory
    Sample {
        file: "xiaomi-hm-note-1lte.dng",
        orientation: Orientation::NoTransforms,
        previews: &[],
    },
    // raw.pixls.us 2988: the date in the first directory, beside an Exif directory that holds the rest
    Sample {
        file: "leica-m8.dng",
        orientation: Orientation::NoTransforms,
        previews: &[Rgb8 {
            width: 320,
            height: 240,
            offset: 3_936,
        }],
    },
    // raw.pixls.us 4169: no Exif directory: the exposure is in the first one
    Sample {
        file: "raspberry-pi-imx477.dng",
        orientation: Orientation::NoTransforms,
        previews: &[],
    },
    // raw.pixls.us 7316: Compression 7 as lossless JPEG
    Sample {
        file: "blackmagic-micro-cinema-camera-lossless.dng",
        orientation: Orientation::NoTransforms,
        previews: &[],
    },
    // raw.pixls.us 7317: Compression 7 as JPEG with loss
    Sample {
        file: "blackmagic-micro-cinema-camera-lossy.dng",
        orientation: Orientation::NoTransforms,
        previews: &[],
    },
    // raw.pixls.us 3229: DNG 1.0, whose lossless JPEG departs from the standard
    Sample {
        file: "yi-yiac-3-dng-1.0.dng",
        orientation: Orientation::NoTransforms,
        previews: &[Rgb8 {
            width: 160,
            height: 120,
            offset: 2_792,
        }],
    },
    // raw.pixls.us 6734: linear raw as one lossless JPEG with restart markers,
    // some samples of which are above its precision
    Sample {
        file: "samsung-galaxy-s23.dng",
        orientation: Orientation::NoTransforms,
        previews: &[Jpeg {
            width: 4000,
            height: 2252,
            offset: 2_240,
            len: 2_729_015,
            after_eoi: 0,
        }],
    },
    // raw.pixls.us 4264: linear raw in tiles of lossless JPEG with predictor 7,
    // with a table, beside a mask
    Sample {
        file: "apple-iphone-12-pro.dng",
        orientation: Orientation::Rotate90,
        previews: &[Jpeg {
            width: 4032,
            height: 3024,
            offset: 64_104,
            len: 5_364_435,
            after_eoi: 0,
        }],
    },
    // raw.pixls.us 2908: a GPR file, whose raw data is VC-5
    Sample {
        file: "gopro-hero7-black.gpr",
        orientation: Orientation::FlipHorizontal,
        previews: &[],
    },
    // raw.pixls.us 1988: converted from a NEF, whose MakerNote keeps the
    // camera's own preview
    Sample {
        file: "nikon-d80-converted.dng",
        orientation: Orientation::NoTransforms,
        previews: &[
            Rgb8 {
                width: 256,
                height: 171,
                offset: 141_958,
            },
            Jpeg {
                width: 570,
                height: 375,
                offset: 29_304,
                len: 108_088,
                after_eoi: 0,
            },
            Jpeg {
                width: 1024,
                height: 683,
                offset: 273_286,
                len: 72_837,
                after_eoi: 0,
            },
        ],
    },
];
