// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

const TABLES: [(&[(u16, &str)], usize); 5] = [
    (tiff::NAMES, 195),
    (exif::NAMES, 96),
    (gps::NAMES, 32),
    (interop::NAMES, 5),
    (mp_index::NAMES, 5),
];

#[test]
fn every_table_is_sorted_by_tag_each_tag_once_with_the_notes_counts() {
    for (table, count) in TABLES {
        assert_eq!(table.len(), count);
        assert!(table.windows(2).all(|pair| pair[0].0 < pair[1].0));
        for &(tag, name) in table {
            assert!(!name.is_empty() && name.is_ascii(), "{tag:#06X}");
            assert_eq!(name, name.trim(), "{tag:#06X}");
        }
    }
    assert_eq!(TABLES.iter().map(|(_, count)| count).sum::<usize>(), 333);
}

#[test]
fn a_constant_is_the_number_its_specification_prints() {
    // As TIFF 6.0, Adobe's TIFF notes, Exif 3.1, DCF 2.0 and CIPA
    // DC-007 print them, so that a shifted row fails.
    assert_eq!(tiff::MAKE, 0x010F);
    assert_eq!(tiff::SUB_IFDS, 0x014A);
    assert_eq!(tiff::JPEG_INTERCHANGE_FORMAT, 0x0201);
    assert_eq!(tiff::EXIF_IFD_POINTER, 0x8769);
    // The DNG specification, by its decimal numbers: the hexadecimal one it
    // prints for JXLEffort is ProfileGainTableMap2's.
    assert_eq!(tiff::DNG_BACKWARD_VERSION, 50707);
    assert_eq!(tiff::WHITE_LEVEL, 50717);
    assert_eq!(tiff::OPCODE_LIST3, 51022);
    assert_eq!(tiff::PROFILE_GAIN_TABLE_MAP2, 52544);
    assert_eq!(tiff::JXL_EFFORT, 52554);
    assert_eq!(tiff::JXL_DECODE_SPEED, 52555);
    assert_eq!(exif::DATE_TIME_ORIGINAL, 0x9003);
    assert_eq!(exif::MAKER_NOTE, 0x927C);
    assert_eq!(gps::GPS_LATITUDE, 0x0002);
    assert_eq!(gps::GPS_H_POSITIONING_ERROR, 0x001F);
    assert_eq!(interop::INTEROPERABILITY_INDEX, 0x0001);
    assert_eq!(mp_index::MP_ENTRY, 0xB002);
}
