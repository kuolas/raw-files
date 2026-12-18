// SPDX-License-Identifier: GPL-3.0-or-later

//! The previews that each downloaded JPEG sample must give.
//! `every_jpeg_sample_opens_with_its_previews` checks them.

use raw_files::Orientation;

use crate::support::samples::{Jpeg, Sample};

// Real files, downloaded: eleven camera-original JPEGs of Wikimedia
// Commons, of five Sony bodies, five Nikon bodies, three of them early
// Coolpix, and a Canon, under CC0, a public-domain dedication, the public
// domain of a US government work or CC BY. They are listed with their licenses,
// their authors and their hashes in `tests/samples.tsv`;
// `scripts/fetch-samples.sh` downloads them. They are too large to commit,
// so a test whose file is absent says so and passes: the suite runs
// offline.
//
// This table and the one in `metadata.rs` were generated from each file's
// bytes, by a walk of its segments, its Exif segment's TIFF structure, its
// MakerNote and its MPF list that shares no code with the reader, with the
// rules of ADR011, ADR014 and ADR015 applied to what it read; the software
// and the focal length in 35 mm terms too, from IFD0 and the Exif IFD, and
// the camera settings, from the Exif IFD and the Interoperability IFD.

/// The JPEG samples, each with the previews the reader finds in it,
/// smallest first: IFD1's thumbnail, of 160 by 120 on every file but the
/// D70's, of 128 by 85 in an IFD1 that is also the file's Interoperability
/// IFD; the images of the MPF list after the first, one on the ILCE-7M3,
/// ILCE-7RM2, DSC-RX100M4, ILCE-6000 and G7 X and two on the D5300; the
/// D70's MakerNote preview, of 564 by 372, inside the length the MakerNote
/// declares; and the file itself, of its frame header's size, whose bytes
/// run on past the main image, through the MPF images and, on the
/// ILCE-7M3, the ILCE-7RM2 and the ILCE-6000, through the zeros after the
/// last image. Every file has orientation 1.
pub(crate) const SAMPLES: &[Sample] = &[
    // ILCE-7M3 (Wikimedia Commons Acanthodactylus_erythrurus_2025.jpg)
    Sample {
        file: "sony-ilce-7m3.jpg",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 39_172,
                len: 7_574,
                after_eoi: 0,
            },
            Jpeg {
                width: 1616,
                height: 1080,
                offset: 7_469_056,
                len: 825_078,
                after_eoi: 0,
            },
            Jpeg {
                width: 3936,
                height: 2624,
                offset: 0,
                len: 8_323_072,
                after_eoi: 28_938,
            },
        ],
    },
    // ILCE-7RM2 (Wikimedia Commons Ulpu_Pajari_puhumassa_vastaanotettuaan_tiedonjulkistamisen_valtionpalkinnon_2.jpg)
    Sample {
        file: "sony-ilce-7rm2.jpg",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 38_778,
                len: 9_806,
                after_eoi: 0,
            },
            Jpeg {
                width: 1616,
                height: 1080,
                offset: 13_115_392,
                len: 615_548,
                after_eoi: 0,
            },
            Jpeg {
                width: 7952,
                height: 5304,
                offset: 0,
                len: 13_762_560,
                after_eoi: 31_620,
            },
        ],
    },
    // DSC-RX100M4 (Wikimedia Commons 여의도한강공원샛강생태공원문화다리_09.jpg)
    Sample {
        file: "sony-dsc-rx100m4.jpg",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 34_646,
                len: 10_107,
                after_eoi: 0,
            },
            Jpeg {
                width: 1616,
                height: 1080,
                offset: 7_483_392,
                len: 1_005_576,
                after_eoi: 0,
            },
            Jpeg {
                width: 5472,
                height: 3648,
                offset: 0,
                len: 8_488_968,
                after_eoi: 0,
            },
        ],
    },
    // ILCE-6000 (Wikimedia Commons 140319_MS_Queen_Elizabeth_Kobe_Japan01o.JPG)
    Sample {
        file: "sony-ilce-6000.jpg",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 38_466,
                len: 5_872,
                after_eoi: 0,
            },
            Jpeg {
                width: 1616,
                height: 1080,
                offset: 7_220_736,
                len: 549_648,
                after_eoi: 0,
            },
            Jpeg {
                width: 6000,
                height: 4000,
                offset: 0,
                len: 7_798_784,
                after_eoi: 28_400,
            },
        ],
    },
    // DSLR-A100 (Wikimedia Commons "Krone"_flag_on_line_5_tram_(2564030031).jpg)
    Sample {
        file: "sony-dslr-a100.jpg",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 40_306,
                len: 4_129,
                after_eoi: 0,
            },
            Jpeg {
                width: 3872,
                height: 2592,
                offset: 0,
                len: 4_002_446,
                after_eoi: 0,
            },
        ],
    },
    // NIKON D5300 (Wikimedia Commons "Tours"_French_restaurant_in_Omotesando.JPG)
    Sample {
        file: "nikon-d5300.jpg",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 15_872,
                len: 7_745,
                after_eoi: 0,
            },
            Jpeg {
                width: 640,
                height: 424,
                offset: 7_301_632,
                len: 35_624,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 7_337_472,
                len: 485_513,
                after_eoi: 0,
            },
            Jpeg {
                width: 6000,
                height: 4000,
                offset: 0,
                len: 7_822_985,
                after_eoi: 0,
            },
        ],
    },
    // NIKON D70 (Wikimedia Commons "Stadswandeling".JPG)
    Sample {
        file: "nikon-d70.jpg",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 128,
                height: 85,
                offset: 29_228,
                len: 4_554,
                after_eoi: 0,
            },
            Jpeg {
                width: 564,
                height: 372,
                offset: 2_330,
                len: 26_731,
                after_eoi: 0,
            },
            Jpeg {
                width: 3008,
                height: 2000,
                offset: 0,
                len: 4_178_961,
                after_eoi: 0,
            },
        ],
    },
    // NIKON E800 (Wikimedia Commons MIKI-eki.jpg)
    Sample {
        file: "nikon-e800.jpg",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 2_048,
                len: 5_086,
                after_eoi: 0,
            },
            Jpeg {
                width: 1600,
                height: 1200,
                offset: 0,
                len: 415_571,
                after_eoi: 0,
            },
        ],
    },
    // NIKON E900 (Wikimedia Commons Petro_Star_refinery.jpg)
    Sample {
        file: "nikon-e900.jpg",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 1_012,
                len: 3_715,
                after_eoi: 0,
            },
            Jpeg {
                width: 1280,
                height: 960,
                offset: 0,
                len: 153_026,
                after_eoi: 0,
            },
        ],
    },
    // NIKON E950 (Wikimedia Commons Starr_020628-0045_Prosopis_pallida.jpg)
    Sample {
        file: "nikon-e950.jpg",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 2_048,
                len: 4_813,
                after_eoi: 0,
            },
            Jpeg {
                width: 1600,
                height: 1200,
                offset: 0,
                len: 429_450,
                after_eoi: 0,
            },
        ],
    },
    // Canon PowerShot G7 X (Wikimedia Commons DC-3_OH-LCH_at_EFJM_20160717.jpg)
    Sample {
        file: "canon-powershot-g7x.jpg",
        orientation: Orientation::NoTransforms,
        previews: &[
            Jpeg {
                width: 160,
                height: 120,
                offset: 19_456,
                len: 5_325,
                after_eoi: 0,
            },
            Jpeg {
                width: 1620,
                height: 1080,
                offset: 8_156_672,
                len: 510_383,
                after_eoi: 0,
            },
            Jpeg {
                width: 5472,
                height: 3648,
                offset: 0,
                len: 8_667_055,
                after_eoi: 0,
            },
        ],
    },
];
