// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn each_constant_is_the_dataset_iim_gives_its_name() {
    // IIM 4.2, 1:90 on p. 20 and the rest on pp. 26 to 40: each dataset
    // as the standard writes it, beside the constant of its name.
    let cases: [(IimKey, &str); 22] = [
        (CODED_CHARACTER_SET, "1:90"),
        (OBJECT_ATTRIBUTE_REFERENCE, "2:04"),
        (OBJECT_NAME, "2:05"),
        (SUBJECT_REFERENCE, "2:12"),
        (KEYWORDS, "2:25"),
        (SPECIAL_INSTRUCTIONS, "2:40"),
        (DATE_CREATED, "2:55"),
        (TIME_CREATED, "2:60"),
        (BY_LINE, "2:80"),
        (BY_LINE_TITLE, "2:85"),
        (CITY, "2:90"),
        (SUB_LOCATION, "2:92"),
        (PROVINCE_STATE, "2:95"),
        (COUNTRY_PRIMARY_LOCATION_CODE, "2:100"),
        (COUNTRY_PRIMARY_LOCATION_NAME, "2:101"),
        (ORIGINAL_TRANSMISSION_REFERENCE, "2:103"),
        (HEADLINE, "2:105"),
        (CREDIT, "2:110"),
        (SOURCE, "2:115"),
        (COPYRIGHT_NOTICE, "2:116"),
        (CAPTION_ABSTRACT, "2:120"),
        (WRITER_EDITOR, "2:122"),
    ];
    for (key, written) in cases {
        assert_eq!(key.to_string(), written);
    }
}
