// SPDX-License-Identifier: GPL-3.0-or-later

//! What reading the raw data of each downloaded NEF sample must give.
//! `every_nikon_samples_raw_data_reads_or_is_refused` checks them.

use crate::support::samples::refusals::{
    HIGH_EFFICIENCY, NIKON_HUFFMAN, NIKON_PACKED_12_PADDED, NIKON_SMALL, NIKON_WORDS, PACKED_12,
};
use crate::support::samples::{Raw, SampleMosaic, SampleRaw};

/// The raw data of every Nikon sample, in the order of `tests/samples.tsv`:
/// the image it decodes to, or the layout it is refused as. The hash of
/// each image was taken once every sample had been compared, by hand, with
/// what LibRaw 0.22.3's `unprocessed_raw` writes for the file.
pub(crate) const RAW: &[SampleRaw] = &[
    // raw.pixls.us 5146
    SampleRaw {
        file: "nikon-z9-lossless.nef",
        raw: Raw::Unsupported(NIKON_HUFFMAN),
    },
    // raw.pixls.us 5147
    SampleRaw {
        file: "nikon-z9-he-star.nef",
        raw: Raw::Unsupported(HIGH_EFFICIENCY),
    },
    // raw.pixls.us 5148
    SampleRaw {
        file: "nikon-z9-he.nef",
        raw: Raw::Unsupported(HIGH_EFFICIENCY),
    },
    // raw.pixls.us 5364
    SampleRaw {
        file: "nikon-d1h-12bit-uncompressed.nef",
        raw: Raw::Unsupported(PACKED_12),
    },
    // raw.pixls.us 1785
    SampleRaw {
        file: "nikon-d1x-12bit-lossy.nef",
        raw: Raw::Unsupported(NIKON_HUFFMAN),
    },
    // raw.pixls.us 1786
    SampleRaw {
        file: "nikon-d1x-12bit-uncompressed.nef",
        raw: Raw::Unsupported(PACKED_12),
    },
    // raw.pixls.us 2996
    SampleRaw {
        file: "nikon-d100-12bit-uncompressed.nef",
        raw: Raw::Unsupported(NIKON_PACKED_12_PADDED),
    },
    // raw.pixls.us 2060
    SampleRaw {
        file: "nikon-d70-12bit-lossy.nef",
        raw: Raw::Unsupported(NIKON_HUFFMAN),
    },
    // raw.pixls.us 8079
    SampleRaw {
        file: "nikon-d200-12bit-lossy.nef",
        raw: Raw::Unsupported(NIKON_HUFFMAN),
    },
    // raw.pixls.us 928
    SampleRaw {
        file: "nikon-d300-12bit-lossy.nef",
        raw: Raw::Unsupported(NIKON_HUFFMAN),
    },
    // raw.pixls.us 2255
    SampleRaw {
        file: "nikon-d700-12bit-lossy.nef",
        raw: Raw::Unsupported(NIKON_HUFFMAN),
    },
    // raw.pixls.us 961
    SampleRaw {
        file: "nikon-d7000-12bit-lossy.nef",
        raw: Raw::Unsupported(NIKON_HUFFMAN),
    },
    // raw.pixls.us 895
    SampleRaw {
        file: "nikon-d750-12bit-lossy.nef",
        raw: Raw::Unsupported(NIKON_HUFFMAN),
    },
    // raw.pixls.us 2036
    SampleRaw {
        file: "nikon-d810-12bit-small.nef",
        raw: Raw::Unsupported(NIKON_SMALL),
    },
    // raw.pixls.us 1835
    SampleRaw {
        file: "nikon-d850-12bit-lossless-small.nef",
        raw: Raw::Unsupported(NIKON_HUFFMAN),
    },
    // raw.pixls.us 3827
    SampleRaw {
        file: "nikon-d780-12bit-lossy.nef",
        raw: Raw::Unsupported(NIKON_HUFFMAN),
    },
    // raw.pixls.us 3587
    SampleRaw {
        file: "nikon-z6-12bit-small.nef",
        raw: Raw::Unsupported(NIKON_HUFFMAN),
    },
    // raw.pixls.us 6887
    SampleRaw {
        file: "nikon-zf-14bit.nef",
        raw: Raw::Unsupported(HIGH_EFFICIENCY),
    },
    // raw.pixls.us 7810
    SampleRaw {
        file: "nikon-z6iii-14bit-3x2.nef",
        raw: Raw::Unsupported(HIGH_EFFICIENCY),
    },
    // raw.pixls.us 7809
    SampleRaw {
        file: "nikon-z6iii-14bit-16x9.nef",
        raw: Raw::Unsupported(HIGH_EFFICIENCY),
    },
    // raw.pixls.us 7808
    SampleRaw {
        file: "nikon-z6iii-14bit-1x1.nef",
        raw: Raw::Unsupported(HIGH_EFFICIENCY),
    },
    // raw.pixls.us 2238
    SampleRaw {
        file: "nikon-coolpix-a-14bit-lossy.nef",
        raw: Raw::Unsupported(NIKON_HUFFMAN),
    },
    // raw.pixls.us 1425
    SampleRaw {
        file: "nikon-coolpix-p7800-12bit.nrw",
        raw: Raw::Unsupported(NIKON_WORDS),
    },
    // raw.pixls.us 4456
    SampleRaw {
        file: "nikon-e5700-12bit-uncompressed.nef",
        raw: Raw::Unsupported(PACKED_12),
    },
    // raw.pixls.us 2956
    SampleRaw {
        file: "nikon-1-j1-12bit-lossy.nef",
        raw: Raw::Unsupported(NIKON_HUFFMAN),
    },
    // raw.pixls.us 1415
    SampleRaw {
        file: "nikon-d5600-12bit-lossy.nef",
        raw: Raw::Unsupported(NIKON_HUFFMAN),
    },
    // raw.pixls.us 7735
    SampleRaw {
        file: "nikon-z5ii-14bit-1x1.nef",
        raw: Raw::Unsupported(HIGH_EFFICIENCY),
    },
    // raw.pixls.us 7736
    SampleRaw {
        file: "nikon-z5ii-14bit-16x9.nef",
        raw: Raw::Unsupported(HIGH_EFFICIENCY),
    },
    // raw.pixls.us 7767
    SampleRaw {
        file: "nikon-z50ii-14bit-1x1.nef",
        raw: Raw::Unsupported(HIGH_EFFICIENCY),
    },
    // raw.pixls.us 7770
    SampleRaw {
        file: "nikon-z50ii-14bit-16x9.nef",
        raw: Raw::Unsupported(HIGH_EFFICIENCY),
    },
    // raw.pixls.us 7812
    SampleRaw {
        file: "nikon-z6iii-14bit-1x1-he-star.nef",
        raw: Raw::Unsupported(HIGH_EFFICIENCY),
    },
    // raw.pixls.us 7813
    SampleRaw {
        file: "nikon-z6iii-14bit-16x9-he-star.nef",
        raw: Raw::Unsupported(HIGH_EFFICIENCY),
    },
    // raw.pixls.us 2218
    SampleRaw {
        file: "nikon-d5-14bit-lossy.nef",
        raw: Raw::Unsupported(NIKON_HUFFMAN),
    },
    // raw.pixls.us 5812
    SampleRaw {
        file: "nikon-z30-12bit-lossless.nef",
        raw: Raw::Unsupported(NIKON_HUFFMAN),
    },
    // raw.pixls.us 8559
    SampleRaw {
        file: "nikon-zfc-12bit-lossless.nef",
        raw: Raw::Unsupported(NIKON_HUFFMAN),
    },
    // raw.pixls.us 1598
    SampleRaw {
        file: "nikon-d5100-14bit-uncompressed.nef",
        raw: Raw::Mosaic(SampleMosaic {
            size: (4992, 3280),
            bit_depth: 14,
            pattern: "RGGB",
            default_crop: None,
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
            hash: 0x44bc_8fac_2cde_93e1,
            damage: None,
        }),
    },
    // raw.pixls.us 1342
    SampleRaw {
        file: "nikon-1-j5-12bit-lossy.nef",
        raw: Raw::Unsupported(NIKON_HUFFMAN),
    },
    // raw.pixls.us 4721
    SampleRaw {
        file: "nikon-d6-14bit-lossy.nef",
        raw: Raw::Unsupported(NIKON_HUFFMAN),
    },
];
