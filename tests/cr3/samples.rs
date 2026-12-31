// SPDX-License-Identifier: GPL-3.0-or-later

//! What each downloaded CR3 sample must give: its boxes, its previews and its
//! directories. `every_cr3_sample_lists_the_boxes_it_holds` and
//! `every_cr3_sample_gives_its_previews_and_its_entries` check them.

use raw_files::BoxType;
use raw_files::box_types::{extended, iso};

const FREE: BoxType = BoxType::Compact(*b"free");
const MDAT: BoxType = BoxType::Compact(*b"mdat");

/// What one sample must give.
pub(crate) struct Sample {
    pub(crate) file: &'static str,
    /// How many it holds, at every depth.
    pub(crate) count: usize,
    /// How deep they nest, the file's own at depth 1.
    pub(crate) depth: usize,
    /// Those of the file itself: the type of each, and where it starts and ends.
    pub(crate) of_file: &'static [(BoxType, u64, u64)],
    /// Its previews, smallest first: where each starts and ends, its width and its
    /// height. A file whose pictures are HEVC has none.
    pub(crate) previews: &'static [(u64, u64, u32, u32)],
    /// The Orientation of IFD0, as Exif numbers it.
    pub(crate) orientation: u16,
    /// How many entries IFD0, the Exif IFD, the GPS IFD and the MakerNote have.
    pub(crate) entries: [usize; 4],
    /// How many the directories of its timed metadata have: the Exif one and the
    /// MakerNote one of the record of type 7, then that of type 8 and that of type 9.
    pub(crate) timed: [usize; 4],
}

/// The CR3 samples of `tests/samples.tsv`, CC0 files of raw.pixls.us. The
/// numbers come from a script that walks each file apart from raw-files.
pub(crate) const SAMPLES: &[Sample] = &[
    // raw.pixls.us 4659: C-RAW, the crop to APS-C, manual focus
    Sample {
        file: "canon-eos-r6-craw-crop.cr3",
        count: 106,
        depth: 9,
        of_file: &[
            (iso::FTYP, 0, 24),
            (iso::MOOV, 24, 36_560),
            (extended::XMP, 36_560, 102_120),
            (extended::CANON_PREVIEW, 102_120, 491_632),
            (FREE, 491_632, 492_016),
            (MDAT, 492_016, 5_273_174),
        ],
        previews: &[
            (18_288, 34_293, 160, 120),
            (102_176, 491_626, 1620, 1080),
            (492_032, 1_454_707, 3408, 2272),
        ],
        orientation: 1,
        entries: [13, 39, 1, 50],
        timed: [1, 6, 4, 3],
    },
    // raw.pixls.us 4696: C-RAW, the crop to APS-C, one area in focus
    Sample {
        file: "canon-eos-r5-craw-crop.cr3",
        count: 106,
        depth: 9,
        of_file: &[
            (iso::FTYP, 0, 24),
            (iso::MOOV, 24, 36_000),
            (extended::XMP, 36_000, 101_560),
            (extended::CANON_PREVIEW, 101_560, 355_816),
            (FREE, 355_816, 355_824),
            (MDAT, 355_824, 6_975_574),
        ],
        previews: &[
            (19_824, 33_736, 160, 120),
            (101_616, 355_810, 1620, 1080),
            (355_840, 1_465_876, 5088, 3392),
        ],
        orientation: 1,
        entries: [13, 39, 1, 56],
        timed: [1, 6, 4, 3],
    },
    // raw.pixls.us 8964: GPS tags, a timed record of type 14
    Sample {
        file: "canon-eos-r6-mark-iii-craw.cr3",
        count: 106,
        depth: 9,
        of_file: &[
            (iso::FTYP, 0, 24),
            (iso::MOOV, 24, 49_152),
            (extended::XMP, 49_152, 114_712),
            (extended::CANON_PREVIEW, 114_712, 539_680),
            (FREE, 539_680, 540_144),
            (MDAT, 540_144, 7_065_300),
        ],
        previews: &[
            (27_504, 46_878, 160, 120),
            (114_768, 539_676, 1620, 1080),
            (540_160, 1_798_009, 4320, 2880),
        ],
        orientation: 1,
        entries: [13, 39, 5, 64],
        timed: [1, 6, 4, 5],
    },
    // raw.pixls.us 6408: seven areas in focus
    Sample {
        file: "canon-eos-r6-mark-ii-craw.cr3",
        count: 106,
        depth: 9,
        of_file: &[
            (iso::FTYP, 0, 24),
            (iso::MOOV, 24, 60_000),
            (extended::XMP, 60_000, 125_560),
            (extended::CANON_PREVIEW, 125_560, 680_096),
            (FREE, 680_096, 680_432),
            (MDAT, 680_432, 7_919_762),
        ],
        previews: &[
            (40_816, 57_736, 160, 120),
            (125_616, 680_096, 1620, 1080),
            (680_448, 2_426_486, 3744, 2496),
        ],
        orientation: 1,
        entries: [13, 39, 1, 64],
        timed: [1, 6, 4, 5],
    },
    // raw.pixls.us 4664: GPS tags, an empty lens name
    Sample {
        file: "canon-eos-r-craw.cr3",
        count: 102,
        depth: 9,
        of_file: &[
            (iso::FTYP, 0, 24),
            (iso::MOOV, 24, 32_976),
            (extended::XMP, 32_976, 98_536),
            (extended::CANON_PREVIEW, 98_536, 412_583),
            (MDAT, 412_583, 7_997_663),
        ],
        previews: &[
            (13_720, 30_754, 160, 120),
            (98_592, 412_583, 1620, 1080),
            (412_599, 1_313_651, 4176, 2784),
        ],
        orientation: 1,
        entries: [13, 39, 5, 51],
        timed: [1, 6, 3, 3],
    },
    // raw.pixls.us 4654: a DSLR
    Sample {
        file: "canon-eos-1d-x-mark-iii-craw.cr3",
        count: 106,
        depth: 9,
        of_file: &[
            (iso::FTYP, 0, 24),
            (iso::MOOV, 24, 38_680),
            (extended::XMP, 38_680, 104_240),
            (extended::CANON_PREVIEW, 104_240, 562_912),
            (FREE, 562_912, 563_184),
            (MDAT, 563_184, 10_173_528),
        ],
        previews: &[
            (14_192, 36_415, 160, 120),
            (104_296, 562_909, 1620, 1080),
            (563_200, 2_581_968, 5472, 3648),
        ],
        orientation: 1,
        entries: [13, 39, 1, 51],
        timed: [1, 6, 3, 3],
    },
    // raw.pixls.us 8500: a PowerShot, and the one file of its version text
    Sample {
        file: "canon-powershot-v1-craw.cr3",
        count: 106,
        depth: 9,
        of_file: &[
            (iso::FTYP, 0, 24),
            (iso::MOOV, 24, 28_816),
            (extended::XMP, 28_816, 94_376),
            (extended::CANON_PREVIEW, 94_376, 301_728),
            (FREE, 301_728, 302_064),
            (MDAT, 302_064, 11_423_648),
        ],
        previews: &[
            (15_216, 26_540, 160, 120),
            (94_432, 301_722, 1620, 1080),
            (302_080, 1_376_701, 5760, 3840),
        ],
        orientation: 1,
        entries: [13, 40, 5, 57],
        timed: [1, 6, 4, 5],
    },
    // raw.pixls.us 4695: Dual Pixel RAW, with five tracks
    Sample {
        file: "canon-eos-r5-dual-pixel-raw.cr3",
        count: 130,
        depth: 9,
        of_file: &[
            (iso::FTYP, 0, 24),
            (iso::MOOV, 24, 36_760),
            (extended::XMP, 36_760, 102_320),
            (extended::CANON_PREVIEW, 102_320, 371_912),
            (FREE, 371_912, 372_208),
            (MDAT, 372_208, 11_416_376),
        ],
        previews: &[
            (19_848, 33_876, 160, 120),
            (102_376, 371_906, 1620, 1080),
            (372_224, 1_562_324, 5088, 3392),
        ],
        orientation: 1,
        entries: [13, 39, 1, 56],
        timed: [1, 6, 4, 3],
    },
    // raw.pixls.us 3382: the aspect ratio 1:1
    Sample {
        file: "canon-eos-250d-1x1.cr3",
        count: 105,
        depth: 9,
        of_file: &[
            (iso::FTYP, 0, 24),
            (iso::MOOV, 24, 27_072),
            (extended::XMP, 27_072, 92_632),
            (extended::CANON_PREVIEW, 92_632, 435_275),
            (MDAT, 435_275, 14_070_011),
        ],
        previews: &[
            (9_488, 24_808, 160, 120),
            (92_688, 435_275, 1620, 1080),
            (435_291, 2_975_958, 6000, 4000),
        ],
        orientation: 1,
        entries: [13, 39, 1, 49],
        timed: [1, 6, 3, 3],
    },
    // raw.pixls.us 3385: the aspect ratio 16:9
    Sample {
        file: "canon-eos-250d-16x9.cr3",
        count: 105,
        depth: 9,
        of_file: &[
            (iso::FTYP, 0, 24),
            (iso::MOOV, 24, 27_256),
            (extended::XMP, 27_256, 92_816),
            (extended::CANON_PREVIEW, 92_816, 441_067),
            (MDAT, 441_067, 14_449_571),
        ],
        previews: &[
            (9_488, 24_990, 160, 120),
            (92_872, 441_067, 1620, 1080),
            (441_083, 3_026_194, 6000, 4000),
        ],
        orientation: 1,
        entries: [13, 39, 1, 49],
        timed: [1, 6, 3, 3],
    },
    // raw.pixls.us 6587: HEVC pictures and no JPEG
    Sample {
        file: "canon-eos-r8-hevc.cr3",
        count: 122,
        depth: 9,
        of_file: &[
            (iso::FTYP, 0, 24),
            (iso::MOOV, 24, 90_112),
            (extended::XMP, 90_112, 155_672),
            (extended::CANON_PREVIEW, 155_672, 941_064),
            (FREE, 941_064, 941_552),
            (MDAT, 941_552, 14_606_994),
        ],
        previews: &[],
        orientation: 1,
        entries: [13, 39, 1, 64],
        timed: [1, 6, 4, 5],
    },
    // raw.pixls.us 3384: the aspect ratio 4:3
    Sample {
        file: "canon-eos-250d-4x3.cr3",
        count: 105,
        depth: 9,
        of_file: &[
            (iso::FTYP, 0, 24),
            (iso::MOOV, 24, 27_648),
            (extended::XMP, 27_648, 93_208),
            (extended::CANON_PREVIEW, 93_208, 447_043),
            (MDAT, 447_043, 14_926_795),
        ],
        previews: &[
            (9_488, 25_383, 160, 120),
            (93_264, 447_043, 1620, 1080),
            (447_059, 3_055_218, 6000, 4000),
        ],
        orientation: 1,
        entries: [13, 39, 1, 49],
        timed: [1, 6, 3, 3],
    },
    // raw.pixls.us 4661: RAW, in the crop to APS-C
    Sample {
        file: "canon-eos-r6-raw-crop.cr3",
        count: 106,
        depth: 9,
        of_file: &[
            (iso::FTYP, 0, 24),
            (iso::MOOV, 24, 36_392),
            (extended::XMP, 36_392, 101_952),
            (extended::CANON_PREVIEW, 101_952, 422_808),
            (FREE, 422_808, 422_896),
            (MDAT, 422_896, 9_815_638),
        ],
        previews: &[
            (18_288, 34_127, 160, 120),
            (102_008, 422_807, 1620, 1080),
            (422_912, 1_156_676, 3408, 2272),
        ],
        orientation: 1,
        entries: [13, 39, 1, 50],
        timed: [1, 6, 4, 3],
    },
    // raw.pixls.us 6645: the electronic shutter
    Sample {
        file: "canon-eos-r50-craw.cr3",
        count: 106,
        depth: 9,
        of_file: &[
            (iso::FTYP, 0, 24),
            (iso::MOOV, 24, 35_976),
            (extended::XMP, 35_976, 101_536),
            (extended::CANON_PREVIEW, 101_536, 653_512),
            (FREE, 653_512, 653_808),
            (MDAT, 653_808, 21_818_220),
        ],
        previews: &[
            (16_752, 33_712, 160, 120),
            (101_592, 653_505, 1620, 1080),
            (653_824, 4_583_311, 6000, 4000),
        ],
        orientation: 1,
        entries: [13, 39, 1, 59],
        timed: [1, 6, 4, 5],
    },
    // raw.pixls.us 3332: a picture style that the user defined
    Sample {
        file: "canon-eos-kiss-m.cr3",
        count: 102,
        depth: 9,
        of_file: &[
            (iso::FTYP, 0, 24),
            (iso::MOOV, 24, 30_184),
            (extended::XMP, 30_184, 95_744),
            (extended::CANON_PREVIEW, 95_744, 410_254),
            (MDAT, 410_254, 27_575_430),
        ],
        previews: &[
            (8_760, 27_966, 160, 120),
            (95_800, 410_254, 1620, 1080),
            (410_270, 2_100_418, 6000, 4000),
        ],
        orientation: 1,
        entries: [13, 39, 1, 47],
        timed: [1, 6, 3, 3],
    },
    // raw.pixls.us 5907: an orientation other than 1
    Sample {
        file: "canon-eos-r10-portrait.cr3",
        count: 106,
        depth: 9,
        of_file: &[
            (iso::FTYP, 0, 24),
            (iso::MOOV, 24, 33_832),
            (extended::XMP, 33_832, 99_392),
            (extended::CANON_PREVIEW, 99_392, 384_552),
            (FREE, 384_552, 385_008),
            (MDAT, 385_008, 30_161_242),
        ],
        previews: &[
            (17_264, 31_561, 160, 120),
            (99_448, 384_552, 1620, 1080),
            (385_024, 2_148_087, 6000, 4000),
        ],
        orientation: 8,
        entries: [13, 39, 1, 62],
        timed: [1, 6, 4, 5],
    },
];
