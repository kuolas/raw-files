// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn defaults() {
    let limits = Limits::default();
    assert_eq!(limits.max_ifds(), 256);
    assert_eq!(limits.max_ifd_entries(), 1_000);
    assert_eq!(limits.max_ifd_depth(), 5);
    assert_eq!(limits.max_preview_bytes(), 256 * 1024 * 1024);
    assert_eq!(limits.max_raw_image_bytes(), 512 * 1024 * 1024);
    assert_eq!(limits.max_value_bytes(), 1024 * 1024);
    assert_eq!(limits.max_jpeg_markers(), 1_024);
    assert_eq!(limits.max_xml_depth(), 64);
    assert_eq!(limits.max_xmp_values(), 10_000);
    assert_eq!(limits.max_iim_datasets(), 1_000);
    assert_eq!(limits.max_boxes(), 1_024);
    assert_eq!(limits.max_box_depth(), 16);
    assert_eq!(limits.max_box_bytes(), 4 * 1024 * 1024);
}

#[test]
fn with_max_ifds_changes_only_its_cap() {
    let limits = Limits::default().with_max_ifds(7);
    assert_eq!(limits.max_ifds(), 7);
    assert_eq!(
        limits.max_ifd_entries(),
        Limits::default().max_ifd_entries()
    );
    assert_eq!(limits.max_ifd_depth(), Limits::default().max_ifd_depth());
    assert_eq!(
        limits.max_preview_bytes(),
        Limits::default().max_preview_bytes()
    );
    assert_eq!(
        limits.max_raw_image_bytes(),
        Limits::default().max_raw_image_bytes()
    );
    assert_eq!(
        limits.max_value_bytes(),
        Limits::default().max_value_bytes()
    );
    assert_eq!(
        limits.max_jpeg_markers(),
        Limits::default().max_jpeg_markers()
    );
    assert_eq!(limits.max_xml_depth(), Limits::default().max_xml_depth());
    assert_eq!(limits.max_xmp_values(), Limits::default().max_xmp_values());
    assert_eq!(
        limits.max_iim_datasets(),
        Limits::default().max_iim_datasets()
    );
    assert_ne!(limits, Limits::default());
}

#[test]
fn with_max_ifd_entries_changes_only_its_cap() {
    let limits = Limits::default().with_max_ifd_entries(7);
    assert_eq!(limits.max_ifd_entries(), 7);
    assert_eq!(limits.max_ifds(), Limits::default().max_ifds());
    assert_eq!(limits.max_ifd_depth(), Limits::default().max_ifd_depth());
    assert_eq!(
        limits.max_preview_bytes(),
        Limits::default().max_preview_bytes()
    );
    assert_eq!(
        limits.max_raw_image_bytes(),
        Limits::default().max_raw_image_bytes()
    );
    assert_eq!(
        limits.max_value_bytes(),
        Limits::default().max_value_bytes()
    );
    assert_eq!(
        limits.max_jpeg_markers(),
        Limits::default().max_jpeg_markers()
    );
    assert_eq!(limits.max_xml_depth(), Limits::default().max_xml_depth());
    assert_eq!(limits.max_xmp_values(), Limits::default().max_xmp_values());
    assert_eq!(
        limits.max_iim_datasets(),
        Limits::default().max_iim_datasets()
    );
    assert_ne!(limits, Limits::default());
}

#[test]
fn with_max_ifd_depth_changes_only_its_cap() {
    let limits = Limits::default().with_max_ifd_depth(7);
    assert_eq!(limits.max_ifd_depth(), 7);
    assert_eq!(limits.max_ifds(), Limits::default().max_ifds());
    assert_eq!(
        limits.max_ifd_entries(),
        Limits::default().max_ifd_entries()
    );
    assert_eq!(
        limits.max_preview_bytes(),
        Limits::default().max_preview_bytes()
    );
    assert_eq!(
        limits.max_raw_image_bytes(),
        Limits::default().max_raw_image_bytes()
    );
    assert_eq!(
        limits.max_value_bytes(),
        Limits::default().max_value_bytes()
    );
    assert_eq!(
        limits.max_jpeg_markers(),
        Limits::default().max_jpeg_markers()
    );
    assert_eq!(limits.max_xml_depth(), Limits::default().max_xml_depth());
    assert_eq!(limits.max_xmp_values(), Limits::default().max_xmp_values());
    assert_eq!(
        limits.max_iim_datasets(),
        Limits::default().max_iim_datasets()
    );
    assert_ne!(limits, Limits::default());
}

#[test]
fn with_max_preview_bytes_changes_only_its_cap() {
    let limits = Limits::default().with_max_preview_bytes(7);
    assert_eq!(limits.max_preview_bytes(), 7);
    assert_eq!(
        limits.max_raw_image_bytes(),
        Limits::default().max_raw_image_bytes()
    );
    assert_eq!(limits.max_ifds(), Limits::default().max_ifds());
    assert_eq!(
        limits.max_ifd_entries(),
        Limits::default().max_ifd_entries()
    );
    assert_eq!(limits.max_ifd_depth(), Limits::default().max_ifd_depth());
    assert_eq!(
        limits.max_value_bytes(),
        Limits::default().max_value_bytes()
    );
    assert_eq!(
        limits.max_jpeg_markers(),
        Limits::default().max_jpeg_markers()
    );
    assert_eq!(limits.max_xml_depth(), Limits::default().max_xml_depth());
    assert_eq!(limits.max_xmp_values(), Limits::default().max_xmp_values());
    assert_eq!(
        limits.max_iim_datasets(),
        Limits::default().max_iim_datasets()
    );
    assert_ne!(limits, Limits::default());
}

#[test]
fn with_max_raw_image_bytes_changes_only_its_cap() {
    let default = Limits::default();
    let limits = default.with_max_raw_image_bytes(7);
    assert_eq!(limits.max_raw_image_bytes(), 7);
    assert_ne!(limits, default);
    // Set back, nothing else differs.
    let back = limits.with_max_raw_image_bytes(default.max_raw_image_bytes());
    assert_eq!(back, default);
}

#[test]
fn with_max_value_bytes_changes_only_its_cap() {
    let limits = Limits::default().with_max_value_bytes(7);
    assert_eq!(limits.max_value_bytes(), 7);
    assert_eq!(limits.max_ifds(), Limits::default().max_ifds());
    assert_eq!(
        limits.max_ifd_entries(),
        Limits::default().max_ifd_entries()
    );
    assert_eq!(limits.max_ifd_depth(), Limits::default().max_ifd_depth());
    assert_eq!(
        limits.max_preview_bytes(),
        Limits::default().max_preview_bytes()
    );
    assert_eq!(
        limits.max_raw_image_bytes(),
        Limits::default().max_raw_image_bytes()
    );
    assert_eq!(
        limits.max_jpeg_markers(),
        Limits::default().max_jpeg_markers()
    );
    assert_eq!(limits.max_xml_depth(), Limits::default().max_xml_depth());
    assert_eq!(limits.max_xmp_values(), Limits::default().max_xmp_values());
    assert_eq!(
        limits.max_iim_datasets(),
        Limits::default().max_iim_datasets()
    );
    assert_ne!(limits, Limits::default());
}

#[test]
fn with_max_jpeg_markers_changes_only_its_cap() {
    let limits = Limits::default().with_max_jpeg_markers(7);
    assert_eq!(limits.max_jpeg_markers(), 7);
    assert_eq!(limits.max_ifds(), Limits::default().max_ifds());
    assert_eq!(
        limits.max_ifd_entries(),
        Limits::default().max_ifd_entries()
    );
    assert_eq!(limits.max_ifd_depth(), Limits::default().max_ifd_depth());
    assert_eq!(
        limits.max_preview_bytes(),
        Limits::default().max_preview_bytes()
    );
    assert_eq!(
        limits.max_raw_image_bytes(),
        Limits::default().max_raw_image_bytes()
    );
    assert_eq!(
        limits.max_value_bytes(),
        Limits::default().max_value_bytes()
    );
    assert_eq!(limits.max_xml_depth(), Limits::default().max_xml_depth());
    assert_eq!(limits.max_xmp_values(), Limits::default().max_xmp_values());
    assert_eq!(
        limits.max_iim_datasets(),
        Limits::default().max_iim_datasets()
    );
    assert_ne!(limits, Limits::default());
}

/// Whether `limits` holds the default of every cap but the two XMP
/// caps and the IIM cap, which the caller checks.
fn other_caps_are_the_defaults(limits: Limits) -> bool {
    let default = Limits::default();
    (
        limits.max_ifds(),
        limits.max_ifd_entries(),
        limits.max_ifd_depth(),
        limits.max_preview_bytes(),
        limits.max_raw_image_bytes(),
        limits.max_value_bytes(),
        limits.max_jpeg_markers(),
    ) == (
        default.max_ifds(),
        default.max_ifd_entries(),
        default.max_ifd_depth(),
        default.max_preview_bytes(),
        default.max_raw_image_bytes(),
        default.max_value_bytes(),
        default.max_jpeg_markers(),
    )
}

#[test]
fn with_max_xml_depth_changes_only_its_cap() {
    let limits = Limits::default().with_max_xml_depth(7);
    assert_eq!(limits.max_xml_depth(), 7);
    assert_eq!(limits.max_xmp_values(), Limits::default().max_xmp_values());
    assert_eq!(
        limits.max_iim_datasets(),
        Limits::default().max_iim_datasets()
    );
    assert!(other_caps_are_the_defaults(limits));
    assert_ne!(limits, Limits::default());
}

#[test]
fn with_max_xmp_values_changes_only_its_cap() {
    let limits = Limits::default().with_max_xmp_values(7);
    assert_eq!(limits.max_xmp_values(), 7);
    assert_eq!(limits.max_xml_depth(), Limits::default().max_xml_depth());
    assert_eq!(
        limits.max_iim_datasets(),
        Limits::default().max_iim_datasets()
    );
    assert!(other_caps_are_the_defaults(limits));
    assert_ne!(limits, Limits::default());
}

#[test]
fn with_max_iim_datasets_changes_only_its_cap() {
    let limits = Limits::default().with_max_iim_datasets(7);
    assert_eq!(limits.max_iim_datasets(), 7);
    assert_eq!(limits.max_xml_depth(), Limits::default().max_xml_depth());
    assert_eq!(limits.max_xmp_values(), Limits::default().max_xmp_values());
    assert!(other_caps_are_the_defaults(limits));
    assert_ne!(limits, Limits::default());
}

#[test]
fn each_cap_on_boxes_changes_alone() {
    let default = Limits::default();
    let boxes = default.with_max_boxes(7);
    assert_eq!(boxes.max_boxes(), 7);
    assert_eq!(boxes.with_max_boxes(default.max_boxes()), default);
    let depth = default.with_max_box_depth(7);
    assert_eq!(depth.max_box_depth(), 7);
    assert_eq!(depth.with_max_box_depth(default.max_box_depth()), default);
    let bytes = default.with_max_box_bytes(7);
    assert_eq!(bytes.max_box_bytes(), 7);
    assert_eq!(bytes.with_max_box_bytes(default.max_box_bytes()), default);
}

#[test]
fn setters_chain_and_a_setter_restores_the_default() {
    let limits = Limits::default().with_max_ifds(1).with_max_ifds(256);
    assert_eq!(limits, Limits::default());
    let limits = Limits::default()
        .with_max_ifds(1)
        .with_max_ifd_entries(2)
        .with_max_ifd_depth(3)
        .with_max_preview_bytes(4)
        .with_max_value_bytes(5)
        .with_max_jpeg_markers(6)
        .with_max_xml_depth(7)
        .with_max_xmp_values(8)
        .with_max_iim_datasets(9)
        .with_max_raw_image_bytes(10)
        .with_max_boxes(11)
        .with_max_box_depth(12);
    assert_eq!(
        (
            limits.max_ifds(),
            limits.max_ifd_entries(),
            limits.max_ifd_depth(),
            limits.max_preview_bytes(),
            limits.max_value_bytes(),
            limits.max_jpeg_markers(),
            limits.max_xml_depth(),
            limits.max_xmp_values(),
            limits.max_iim_datasets(),
            limits.max_raw_image_bytes(),
            limits.max_boxes(),
            limits.max_box_depth()
        ),
        (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12)
    );
}

#[test]
fn limits_is_copy() {
    fn copied<T: Copy>(value: &T) -> T {
        *value
    }
    let limits = Limits::default().with_max_ifds(7);
    assert_eq!(copied(&limits), limits);
}

#[test]
fn unlimited_is_the_maximum_of_each_type() {
    let limits = Limits::unlimited();
    assert_eq!(limits.max_ifds(), u32::MAX);
    assert_eq!(limits.max_ifd_entries(), u32::MAX);
    assert_eq!(limits.max_ifd_depth(), u32::MAX);
    assert_eq!(limits.max_preview_bytes(), u64::MAX);
    assert_eq!(limits.max_raw_image_bytes(), u64::MAX);
    assert_eq!(limits.max_value_bytes(), u64::MAX);
    assert_eq!(limits.max_jpeg_markers(), u32::MAX);
    assert_eq!(limits.max_xml_depth(), u32::MAX);
    assert_eq!(limits.max_xmp_values(), u32::MAX);
    assert_eq!(limits.max_iim_datasets(), u32::MAX);
    assert_eq!(limits.max_boxes(), u32::MAX);
    assert_eq!(limits.max_box_depth(), u32::MAX);
    assert_eq!(limits.max_box_bytes(), u64::MAX);
}

#[test]
fn a_getter_passed_by_path_takes_a_reference() {
    let all_limits = [Limits::default(), Limits::default().with_max_ifds(7)];
    let caps: Vec<u32> = all_limits.iter().map(Limits::max_ifds).collect();
    assert_eq!(caps, [256, 7]);
    let caps: [fn(&Limits) -> u32; 6] = [
        Limits::max_ifd_entries,
        Limits::max_ifd_depth,
        Limits::max_jpeg_markers,
        Limits::max_xml_depth,
        Limits::max_xmp_values,
        Limits::max_iim_datasets,
    ];
    assert_eq!(
        caps.map(|cap| cap(&all_limits[0])),
        [1_000, 5, 1_024, 64, 10_000, 1_000]
    );
    let caps: [fn(&Limits) -> u64; 2] = [Limits::max_preview_bytes, Limits::max_value_bytes];
    assert_eq!(
        caps.map(|cap| cap(&all_limits[0])),
        [256 * 1024 * 1024, 1024 * 1024]
    );
}
