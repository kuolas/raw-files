// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use std::collections::BTreeSet;
use std::path::Path;

/// Where the table files are, under the crate's root.
const FOLDER: &str = "src/formats/makernote/points";

/// The name of the file that holds the table of the body whose Model is
/// `model`: the Model in lower case with its spaces as underscores, and
/// `.rs`, such as `nikon_d600.rs` for `NIKON D600`.
fn file_name(model: &str) -> String {
    format!("{}.rs", model.to_lowercase().replace(' ', "_"))
}

/// The names of the `.rs` files in [`FOLDER`] but `tests.rs`, which holds
/// these tests: the table files.
fn table_files() -> BTreeSet<String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(FOLDER);
    let entries =
        std::fs::read_dir(&folder).unwrap_or_else(|error| panic!("{}: {error}", folder.display()));
    entries
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.ends_with(".rs") && name != "tests.rs")
        .collect()
}

/// Every table file in the folder is registered, and every registered
/// table is in the file named after its Model: so a contributor's new
/// table cannot sit in the folder unused, and a table cannot be filed
/// under another body's name.
#[test]
fn every_table_file_is_registered_under_its_models_name() {
    let files = table_files();
    let registered: BTreeSet<String> = TABLES
        .iter()
        .map(|table| file_name(table.recorded_model))
        .collect();
    assert_eq!(
        registered.len(),
        TABLES.len(),
        "two registered tables have the same Model: one body has one table"
    );
    let unregistered: Vec<&String> = files.difference(&registered).collect();
    assert!(
        unregistered.is_empty(),
        "{unregistered:?} in {FOLDER} register no table: add a `mod` for each and its \
             `TABLE` to `TABLES` in {FOLDER}.rs, and name each file after its table's \
             Model, in lower case with its spaces as underscores"
    );
    let missing: Vec<&String> = registered.difference(&files).collect();
    assert!(
        missing.is_empty(),
        "the registered tables' Models ask for {missing:?} in {FOLDER}, which do not \
             exist: name each table's file after its Model, in lower case with its spaces \
             as underscores"
    );
}

/// Every registered table can be a layout, by the checks of
/// [`FocusLayout::new`]: a frame with no zero side, at least one point,
/// every number above 0 and above the one before it, every center on
/// the frame and every box inside it. So the reader, which gives `None`
/// for a table that fails them, gives every registered body its layout.
#[test]
fn every_table_is_a_layout() {
    for table in TABLES {
        let model = table.recorded_model;
        assert!(
            table.frame.width > 0 && table.frame.height > 0,
            "{model}: a side of the frame is zero"
        );
        let layout = table
            .layout()
            .unwrap_or_else(|| panic!("{model}: the points are not a layout on the frame"));
        assert_eq!(layout.recorded_model(), model);
        assert_eq!(layout.frame(), table.frame);
        assert_eq!(layout.points(), table.points);
    }
}

/// Every table's points are numbered 1 to their count, in that order:
/// the camera numbers a layout's points from 1 with no gap, and a point
/// left out or out of order is a mistake in copying the record.
#[test]
fn every_table_numbers_its_points_from_1_in_order() {
    for table in TABLES {
        let numbers: Vec<usize> = table
            .points
            .iter()
            .map(|point| usize::from(point.number()))
            .collect();
        let expected: Vec<usize> = (1..=table.points.len()).collect();
        assert_eq!(
            numbers, expected,
            "{}: the points are not numbered 1 to their count, in order",
            table.recorded_model
        );
    }
}

/// Every table's point 1 lies within 3 pixels of its frame's center on
/// each axis: Nikon numbers the center point 1 on every layout the NEF
/// notes record, and a frame of the wrong size, or a table read in
/// another frame, moves the center away from it.
#[test]
fn every_tables_point_1_lies_at_the_frames_center() {
    for table in TABLES {
        let model = table.recorded_model;
        let first = table
            .points
            .first()
            .unwrap_or_else(|| panic!("{model}: no points"));
        assert_eq!(first.number(), 1, "{model}: the first point is not 1");
        let center = first.center();
        // Twice the distance, so that an odd side's half pixel counts.
        let off_x = (2 * i64::from(center.x) - i64::from(table.frame.width)).abs();
        let off_y = (2 * i64::from(center.y) - i64::from(table.frame.height)).abs();
        assert!(
            off_x <= 6 && off_y <= 6,
            "{model}: point 1 at {center} is more than 3 pixels from the center of the \
                 {} frame",
            table.frame
        );
    }
}

/// How many points the layout of each layout code a table carries has,
/// as ExifTool's published tag documentation names the layouts, read as
/// documentation, and as the frames of each table's record confirm: 3,
/// the 39-point layout, the D600's, whose 39 single-point frames name
/// 39 points. A new table's code is added here from the same sources.
const POINTS_BY_LAYOUT_CODE: [(u8, usize); 1] = [(3, 39)];

/// Every table has as many points as its layout code's layout: a table
/// that lost a point, or that is filed under another layout's code,
/// would place the numbers a file names on the wrong layout.
#[test]
fn every_tables_point_count_is_its_layout_codes() {
    for table in TABLES {
        let model = table.recorded_model;
        let count = POINTS_BY_LAYOUT_CODE
            .iter()
            .find(|(code, _)| *code == table.layout_code)
            .map(|&(_, count)| count)
            .unwrap_or_else(|| {
                panic!(
                    "{model}: no point count for layout code {}: add it to \
                         POINTS_BY_LAYOUT_CODE from the documentation and the frames",
                    table.layout_code
                )
            });
        assert_eq!(
            table.points.len(),
            count,
            "{model}: layout code {} has {count} points",
            table.layout_code
        );
    }
}

/// Every point of every table has a bit of the mask of the points used
/// of its own, inside the mask's [`MASK_LEN`] bytes: a point without
/// one could never be read from a file's mask, and two points on one
/// bit could not be told apart.
#[test]
fn every_tables_points_have_a_bit_each_inside_the_mask() {
    for table in TABLES {
        let model = table.recorded_model;
        let mut bits = BTreeSet::new();
        for point in table.points {
            let number = point.number();
            let bit = table
                .bit(number)
                .unwrap_or_else(|| panic!("{model}: no bit for point {number}"));
            assert!(
                bit < MASK_LEN * 8,
                "{model}: point {number}'s bit {bit} lies past the {MASK_LEN} bytes of the mask"
            );
            assert!(
                bits.insert(bit),
                "{model}: point {number}'s bit {bit} stands for another point too"
            );
        }
    }
}

/// Every table's confirmed crops are each confirmed once, and each
/// window has no zero side, fits the frame, and leaves an even margin,
/// the frame less the window, on each axis: a window that does not fit
/// could hold no point, and one with an odd margin cannot be centered
/// to the pixel, so no file's CropHiSpeed could ever match it.
#[test]
fn every_tables_crop_windows_fit_its_frame_centered() {
    for table in TABLES {
        let model = table.recorded_model;
        let mut codes = BTreeSet::new();
        for crop in table.crops {
            let ConfirmedCrop { code, window } = *crop;
            assert!(codes.insert(code), "{model}: crop setting {code} twice");
            let what = format!("{model}: crop setting {code}'s window");
            assert_fits_centered(&what, table.frame, window);
        }
    }
}

/// Checks that `window`, which `what` names, has no zero side, fits
/// `frame` and leaves an even margin, the frame less the window, on
/// each axis, so that it can be centered to the pixel.
fn assert_fits_centered(what: &str, frame: Size, window: Size) {
    assert!(
        window.width > 0 && window.height > 0,
        "{what} {window} has a zero side"
    );
    for (side, frame, window) in [
        ("width", frame.width, window.width),
        ("height", frame.height, window.height),
    ] {
        let margin = frame
            .checked_sub(window)
            .unwrap_or_else(|| panic!("{what} is longer than the frame in {side}"));
        assert!(
            margin % 2 == 0,
            "{what} leaves an odd margin in {side}, {margin} pixels, so it cannot be \
                 centered"
        );
    }
}

/// Every table's confirmed JPEG sizes are each confirmed once, and each
/// window fits the frame centered, as a crop's window must; and has the
/// shape of its JPEG size, by the rule the JPEG reader holds a JPEG's
/// points to ([`Size::same_shape`]): a window of another shape would give
/// points that the reader then refuses, so the size would gain
/// nothing.
#[test]
fn every_tables_jpeg_windows_fit_its_frame_centered_in_their_jpegs_shape() {
    for table in TABLES {
        let model = table.recorded_model;
        let mut sizes = BTreeSet::new();
        for jpeg in table.jpeg_sizes {
            let ConfirmedJpegSize { size, window } = *jpeg;
            assert!(
                sizes.insert((size.width, size.height)),
                "{model}: JPEG size {size} twice"
            );
            let what = format!("{model}: JPEG size {size}'s window");
            assert_fits_centered(&what, table.frame, window);
            assert!(
                window.same_shape(size),
                "{what} {window} has not the JPEG's shape"
            );
        }
    }
}

/// The D600's table carries what its record confirms of the way a file
/// names its points, by values written here from the record rather than
/// read from the table: layout code 3; point 1 on bit 0, point 13 on
/// bit 12 and point 38 on bit 37, the bits frames 20, 1 and 4 set; and
/// the DX crop alone, setting 2, of the crops CropHiSpeed records, in
/// the 3936 by 2624 window of frames 49 to 51's previews and JPEGs; and
/// the Medium JPEG alone, 4512 by 3008, of the JPEG sizes, in the 6010
/// by 4006 window that the RAW+JPEG pairs of section 2.9 measure: the
/// Large and Small JPEGs show the whole frame, and a size a pixel off
/// the Medium one, or the Medium size turned, is no size of the D600.
#[test]
fn the_d600_table_names_its_points_as_its_record_confirms() {
    let d600 = find("NIKON D600").expect("the D600's table");
    assert_eq!(d600.layout_code(), 3);
    for (number, bit) in [(1, 0), (13, 12), (38, 37)] {
        assert_eq!(d600.bit(number), Some(bit), "point {number}");
    }
    assert_eq!(d600.bit(0), None);
    assert_eq!(
        d600.crop_window(2),
        Some(Size {
            width: 3936,
            height: 2624
        })
    );
    for code in [0, 1, 6, 9, 10, 11, 12, 17, 18] {
        assert_eq!(d600.crop_window(code), None, "crop setting {code}");
    }
    let size = |width, height| Size { width, height };
    assert_eq!(d600.jpeg_window(size(4512, 3008)), Some(size(6010, 4006)));
    for (width, height) in [
        (6016, 4016),
        (3008, 2008),
        (4512, 3012),
        (4511, 3008),
        (3008, 4512),
    ] {
        assert_eq!(
            d600.jpeg_window(size(width, height)),
            None,
            "{width} by {height}"
        );
    }
}

/// Every table's provenance is filled in, and names a folder of
/// `tests/fixtures/` that holds the session's frames as NEF files: a
/// table whose origin cannot be read, or whose frames are missing, has
/// nothing a reader could check it against.
///
/// The frames are checked only in the repository: the packaged crate
/// leaves `tests/fixtures/` out. The skip is keyed on `fuzz/Cargo.toml`,
/// which the repository has and the packaged crate leaves out too:
/// without it the frames are not checked, with a note. With it, every
/// table's folder must exist and hold frames, so a renamed or deleted
/// folder fails instead of silently skipping.
#[test]
fn every_tables_provenance_is_filled_in_and_its_frames_committed() {
    let fuzz_manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/Cargo.toml");
    let in_repository = fuzz_manifest.is_file();
    if !in_repository {
        eprintln!(
            "frames skipped: {} does not exist, as in the packaged crate",
            fuzz_manifest.display()
        );
    }
    for table in TABLES {
        let model = table.recorded_model;
        let Provenance {
            shot_by,
            measured_by,
            measured_on,
            software,
            frames,
            fixtures,
        } = table.provenance;
        for (field, value) in [
            ("shot_by", shot_by),
            ("measured_by", measured_by),
            ("measured_on", measured_on),
            ("software", software),
            ("frames", frames),
            ("fixtures", fixtures),
        ] {
            assert!(
                !value.trim().is_empty(),
                "{model}: the provenance's {field} is empty"
            );
        }
        if !in_repository {
            continue;
        }
        let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(fixtures);
        let entries = std::fs::read_dir(&folder).unwrap_or_else(|error| {
            panic!(
                "{model}: the provenance names the folder {fixtures}, which is not in \
                     tests/fixtures/: {error}"
            )
        });
        let nefs = entries
            .map(|entry| entry.unwrap().file_name())
            .filter(|name| name.to_string_lossy().ends_with(".nef"))
            .count();
        assert!(
            nefs > 0,
            "{model}: the folder {fixtures} in tests/fixtures/ holds no frames"
        );
    }
}

/// [`find`] gives a registered table for its Model, exactly as written,
/// and none for another Model, for the same Model with other case or
/// padding, which
/// [`Camera::recorded_model`](crate::Camera::recorded_model) never
/// gives, or for none at all.
#[test]
fn find_matches_the_model_exactly() {
    for table in TABLES {
        let found = find(table.recorded_model).map(|found| found.recorded_model);
        assert_eq!(found, Some(table.recorded_model));
    }
    let d600 = find("NIKON D600").expect("the D600's table");
    assert_eq!(
        d600.frame,
        Size {
            width: 6016,
            height: 4016
        }
    );
    for other in [
        "NIKON D610",
        "nikon d600",
        "NIKON D600 ",
        " NIKON D600",
        "NIKON",
        "",
    ] {
        assert!(find(other).is_none(), "{other:?}");
    }
}
