// SPDX-License-Identifier: GPL-3.0-or-later

//! The scan for a JPEG's end: whether the bytes of a largest preview are a
//! whole JPEG, found by a walk of the test's own over them.

use raw_files::Format;

use crate::SCAN;
use crate::support::jpeg_stub::segment;

/// What the bytes of a largest preview hold, as `wholeness` finds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Wholeness {
    /// A whole JPEG: the end marker, then nothing but padding.
    Whole,
    /// A whole JPEG in a NEF file's preview that ends before its declared
    /// length in the shape [`ends_early`] accepts: its own end marker is
    /// followed by other data, at most [`LEFTOVERS_AFTER_END`] bytes of it.
    EndsEarly,
    /// A whole JPEG file whose last end marker is followed by data other
    /// than padding.
    OtherDataAfterEnd,
    /// Not a whole JPEG.
    NotWhole,
}

/// How many bytes of other data may follow the end marker of a NEF file's
/// preview before the preview is not whole. The D600 and the D3200 write,
/// about once in 500 files, a preview whose declared length is 2 more
/// than a multiple of 512 while the image ends 513 bytes earlier, with
/// the write buffer's leftovers after it, as
/// `docs/formats/nef/container-and-previews.md` records in its section
/// on generational quirks; the image is whole and a decoder stops at the
/// marker. One byte more is not a case any file has shown.
pub(crate) const LEFTOVERS_AFTER_END: usize = 513;

/// Whether `bytes`, a RAW file's preview of `format` that holds other
/// data after its last end marker, has the shape of the D600's and the
/// D3200's habit, and so ends early rather than failing. Three things
/// must hold, each one a part of what those files show: the file is a
/// NEF; the declared length is 2 more than a multiple of 512, as a count
/// of 512-byte blocks plus 2 would be; and at most
/// [`LEFTOVERS_AFTER_END`] bytes follow the image's own end marker, the
/// one [`main_image_end`] finds by walking the segments from the start,
/// so that, within this check, an end marker lying among the leftovers,
/// which the write buffer may well hold, neither shortens the measure
/// nor passes a longer overrun. (Leftovers that end in an end marker, or
/// in one and then `FF` bytes, never reach this check: [`wholeness`]
/// judges a RAW preview whole by its last end marker, as before.) A scan
/// cut short and followed by leftovers that hold an end marker cannot be
/// told from a whole one without decoding the image; the three
/// conditions together make that a rare coincidence. Any other raw
/// preview, and any other shape, stays as strict as before.
fn ends_early(bytes: &[u8], format: Format) -> bool {
    format == Format::Nef
        && bytes.len() % 512 == 2
        && main_image_end(bytes)
            .is_some_and(|own_end| bytes.len() - (own_end + 2) <= LEFTOVERS_AFTER_END)
}

/// Whether `bytes`, the largest preview of a file that opened as `format`,
/// are a whole JPEG: `expected_len` bytes long, as the preview says,
/// starting with the start marker `FF D8 FF`, and holding the end marker
/// `FF D9` with nothing after its last one but padding, or, in a file that
/// opened as JPEG or as DNG, with other data after it, or, in a NEF file's preview
/// of the shape [`ends_early`] accepts, with leftovers after it.
///
/// A file that opened as JPEG must also hold its own image's end marker,
/// which [`main_image_end`] looks for after the image's first scan. Its
/// Exif segment may hold a thumbnail, and its MakerNote a preview, each
/// with an end marker of its own; a file cut inside its image, or whose
/// bytes after the Exif segment were lost to zeros, still holds those, and
/// a thumbnail's end marker must not stand for the image's. A RAW file's
/// preview is judged whole by its last end marker alone: it is one JPEG
/// that the reader found by its offset and length, and its last bytes are
/// the ones that show whether that range holds all of it. Only when other
/// data follows that marker does [`ends_early`] look for the image's own
/// end marker, to measure the leftovers from it.
///
/// Two kinds of padding are known. Some Sony cameras write `FF` fill
/// bytes after the end marker, inside the length the file declares: the
/// main preview of the NEX-5's and SLT-A55V's ARW files is followed by 51
/// of them, as `docs/formats/arw/container-and-previews.md` records under
/// "Bytes after the end-of-image marker". So `FF` is padding in any
/// format. And a JPEG file's largest preview is, on camera files, the file
/// itself, every byte of it, which some Sony cameras pad with zeros after
/// the last end marker, up to a multiple of 64 KiB. So zeros are padding
/// too, for a file that opened as JPEG and only for one: no preview a RAW
/// file embeds is known to end in zeros, so zeros there are other data,
/// like any other byte.
///
/// Since that preview is the whole file, other data after its last end
/// marker, such as a record a website appends to the files it serves,
/// belongs to the file, not to a range the reader chose: it is counted
/// apart, not as a failure. So is other data in a DNG's preview that holds
/// its own image's end marker. Some writers declare a length rounded up to a
/// multiple of 512 bytes, and leave other data at its end: six public files
/// do, with up to 1,110 bytes after the largest preview's image. In another
/// RAW file's preview, other data is a failure, unless the preview has the shape the D600 and the D3200
/// write, which [`ends_early`] judges: then the preview ends early, which
/// is counted apart too.
pub(crate) fn wholeness(bytes: &[u8], expected_len: u64, format: Format) -> Wholeness {
    let starts_whole = u64::try_from(bytes.len()).is_ok_and(|len| len == expected_len)
        && bytes.starts_with(&[0xFF, 0xD8, 0xFF]);
    if !starts_whole {
        return Wholeness::NotWhole;
    }
    let jpeg_file = format == Format::Jpeg;
    if jpeg_file && main_image_end(bytes).is_none() {
        return Wholeness::NotWhole;
    }
    // In a JPEG file this is at or after its image's end marker.
    let Some(end_marker) = bytes.windows(2).rposition(|pair| pair == [0xFF, 0xD9]) else {
        return Wholeness::NotWhole;
    };
    let is_padding = |byte: u8| byte == 0xFF || (byte == 0x00 && jpeg_file);
    let after_end = &bytes[end_marker + 2..];
    if after_end.iter().all(|&byte| is_padding(byte)) {
        Wholeness::Whole
    } else if jpeg_file || (format == Format::Dng && main_image_end(bytes).is_some()) {
        Wholeness::OtherDataAfterEnd
    } else if ends_early(bytes, format) {
        Wholeness::EndsEarly
    } else {
        Wholeness::NotWhole
    }
}

/// Where the end marker of the image of `bytes`, a JPEG file or a RAW
/// file's preview, lies, or `None` when it has none. Walked here rather
/// than asked of the library, so that the test does not take the
/// library's word for it.
///
/// The walk goes from the start marker over the marker segments to the
/// first scan header (SOS, `FF DA`): each segment is `FF`, its code and a
/// two-byte big-endian length that counts itself and the payload, and
/// skipping a segment by its length steps over everything inside it, a
/// thumbnail's end marker included. `FF` fill bytes may come before a
/// marker, and a restart marker (`FF D0` to `FF D7`) or TEM (`FF 01`) has
/// no length. Anything else ends the walk with `None`: a byte other than
/// `FF` where a marker should be, a second start marker, an end marker
/// before any scan, a length below 2 or running past the end, or no scan
/// at all. Every step moves forward, so the walk ends.
///
/// After the scan header comes the entropy-coded data, in which an `FF`
/// byte is followed by a stuffed `00` or a restart marker, neither of them
/// `FF D9`; so the first `FF D9` after the scan header ends the image. A
/// progressive JPEG's later scans and their tables lie before it.
fn main_image_end(bytes: &[u8]) -> Option<usize> {
    let mut pos = 2;
    let scan_start = loop {
        if *bytes.get(pos)? != 0xFF {
            return None;
        }
        match *bytes.get(pos + 1)? {
            0xFF => pos += 1,
            0x01 | 0xD0..=0xD7 => pos += 2,
            0x00 | 0xD8 | 0xD9 => return None,
            code => {
                let len = usize::from(u16::from_be_bytes([
                    *bytes.get(pos + 2)?,
                    *bytes.get(pos + 3)?,
                ]));
                let next = pos + 2 + len;
                if len < 2 || next > bytes.len() {
                    return None;
                }
                if code == 0xDA {
                    break next;
                }
                pos = next;
            }
        }
    };
    let offset = bytes[scan_start..]
        .windows(2)
        .position(|pair| pair == [0xFF, 0xD9])?;
    Some(scan_start + offset)
}

// The tests of `wholeness` and `main_image_end`, on JPEG files in
// miniature built here: run with every `cargo test`, since they need no
// folder of files.

/// An Exif segment's payload in miniature: its header, then a thumbnail
/// with a scan header and an end marker of its own, as a camera's holds.
const EXIF_WITH_THUMBNAIL: &[u8] = &[
    b'E', b'x', b'i', b'f', 0, 0, // the Exif header
    0xFF, 0xD8, 0xFF, 0xDA, 0x00, 0x02, 0x12, 0x34, 0xFF, 0xD9, // the thumbnail
];

/// A JPEG file in miniature: the start marker, an Exif segment holding a
/// thumbnail, a scan header, `scan` as the entropy-coded data, and the end
/// marker.
fn jpeg_file(scan: &[u8]) -> Vec<u8> {
    let mut bytes = vec![0xFF, 0xD8];
    bytes.extend(segment(0xE1, EXIF_WITH_THUMBNAIL));
    bytes.extend(segment(0xDA, &[1, 1, 0x00, 0, 63, 0]));
    bytes.extend_from_slice(scan);
    bytes.extend_from_slice(&[0xFF, 0xD9]);
    bytes
}

/// Where the scan header starts in the bytes of `jpeg_file`: after the
/// start marker and the Exif segment, its marker and length included.
const SCAN_HEADER_AT: usize = 2 + 4 + EXIF_WITH_THUMBNAIL.len();

/// `wholeness` of all of `bytes`, which are as long as expected.
fn wholeness_of(bytes: &[u8], format: Format) -> Wholeness {
    wholeness(bytes, bytes.len() as u64, format)
}

#[test]
fn a_whole_jpeg_file_is_whole() {
    assert_eq!(
        wholeness_of(&jpeg_file(SCAN), Format::Jpeg),
        Wholeness::Whole
    );
}

#[test]
fn zeros_after_a_jpeg_files_end_are_padding() {
    let mut bytes = jpeg_file(SCAN);
    bytes.extend_from_slice(&[0x00; 64]);
    assert_eq!(wholeness_of(&bytes, Format::Jpeg), Wholeness::Whole);
}

#[test]
fn ff_fill_after_a_jpeg_files_end_is_padding() {
    let mut bytes = jpeg_file(SCAN);
    bytes.extend_from_slice(&[0xFF; 51]);
    assert_eq!(wholeness_of(&bytes, Format::Jpeg), Wholeness::Whole);
}

#[test]
fn ff_fill_before_a_marker_is_stepped_over() {
    let whole = jpeg_file(SCAN);
    // Two fill bytes before the scan header.
    let (before, after) = whole.split_at(SCAN_HEADER_AT);
    let bytes = [before, &[0xFF, 0xFF], after].concat();
    assert_eq!(main_image_end(&bytes), Some(bytes.len() - 2));
    assert_eq!(wholeness_of(&bytes, Format::Jpeg), Wholeness::Whole);
}

#[test]
fn other_data_after_a_jpeg_files_end_is_counted_apart() {
    let mut bytes = jpeg_file(SCAN);
    bytes.extend_from_slice(b"a record appended to the file");
    assert_eq!(
        wholeness_of(&bytes, Format::Jpeg),
        Wholeness::OtherDataAfterEnd
    );
}

#[test]
fn a_jpeg_file_cut_inside_its_scan_is_not_whole_despite_its_thumbnails_end_marker() {
    let whole = jpeg_file(SCAN);
    // Cut two bytes into the entropy-coded data, which follows the scan
    // header's 10 bytes; the thumbnail's end marker lies before.
    let cut = &whole[..SCAN_HEADER_AT + 10 + 2];
    assert!(cut.windows(2).any(|pair| pair == [0xFF, 0xD9]));
    assert_eq!(wholeness_of(cut, Format::Jpeg), Wholeness::NotWhole);
}

#[test]
fn a_jpeg_file_zero_filled_after_its_exif_segment_is_not_whole() {
    let mut bytes = jpeg_file(SCAN);
    bytes[SCAN_HEADER_AT..].fill(0x00);
    assert_eq!(wholeness_of(&bytes, Format::Jpeg), Wholeness::NotWhole);
}

#[test]
fn stuffed_bytes_and_restart_markers_do_not_end_the_scan() {
    // A stuffed `FF 00`, then a restart marker, inside the scan.
    let scan = [0x12, 0xFF, 0x00, 0x34, 0xFF, 0xD0, 0x56];
    let bytes = jpeg_file(&scan);
    assert_eq!(main_image_end(&bytes), Some(bytes.len() - 2));
    assert_eq!(wholeness_of(&bytes, Format::Jpeg), Wholeness::Whole);
}

#[test]
fn the_image_ends_at_its_own_end_marker_not_a_later_images() {
    // An image after the main one, as an MPF list holds, ends later.
    let main = jpeg_file(SCAN);
    let bytes = [&main[..], &jpeg_file(SCAN)].concat();
    assert_eq!(main_image_end(&bytes), Some(main.len() - 2));
    assert_eq!(wholeness_of(&bytes, Format::Jpeg), Wholeness::Whole);
}

#[test]
fn bytes_without_an_end_marker_are_not_whole() {
    let mut bytes = vec![0xFF, 0xD8];
    bytes.extend(segment(0xDA, &[1, 1, 0x00, 0, 63, 0]));
    bytes.extend_from_slice(SCAN);
    assert!(!bytes.windows(2).any(|pair| pair == [0xFF, 0xD9]));
    assert_eq!(wholeness_of(&bytes, Format::Jpeg), Wholeness::NotWhole);
    assert_eq!(wholeness_of(&bytes, Format::Nef), Wholeness::NotWhole);
}

#[test]
fn bytes_of_another_length_than_expected_are_not_whole() {
    let bytes = jpeg_file(SCAN);
    for len in [bytes.len() - 1, bytes.len() + 1] {
        for format in [Format::Jpeg, Format::Nef] {
            assert_eq!(wholeness(&bytes, len as u64, format), Wholeness::NotWhole);
        }
    }
}

#[test]
fn bytes_without_a_start_marker_are_not_whole() {
    let bytes = jpeg_file(SCAN);
    for format in [Format::Jpeg, Format::Nef] {
        assert_eq!(wholeness_of(&bytes[2..], format), Wholeness::NotWhole);
    }
}

#[test]
fn ff_fill_after_a_raw_previews_end_is_padding() {
    let mut bytes = jpeg_file(SCAN);
    bytes.extend_from_slice(&[0xFF; 51]);
    assert_eq!(wholeness_of(&bytes, Format::Nef), Wholeness::Whole);
}

/// `count` bytes of other data, neither `FF` nor zero, as a write
/// buffer's leftovers might read.
fn leftovers(count: usize) -> Vec<u8> {
    (0..count).map(|i| 1 + (i % 254) as u8).collect()
}

/// A raw preview in the shape the D600 and the D3200 write: a whole JPEG,
/// its scan padded so that the image's bytes plus `after` make a length
/// `residue` more than a multiple of 512, then `after` as the leftovers.
/// The nine files have `residue` 2, as a count of blocks plus 2 gives.
fn preview_ending_early(after: &[u8], residue: usize) -> Vec<u8> {
    let image = jpeg_file(SCAN);
    let padding = (512 + residue - (image.len() + after.len()) % 512) % 512;
    let mut bytes = jpeg_file(&[SCAN, &vec![0x12; padding]].concat());
    bytes.extend_from_slice(after);
    assert_eq!(bytes.len() % 512, residue);
    bytes
}

#[test]
fn a_nef_preview_with_leftovers_after_its_end_ends_early_up_to_the_bound() {
    // Zeros are other data in a raw preview, not padding, so they are
    // leftovers too.
    for count in [10, LEFTOVERS_AFTER_END] {
        for after in [leftovers(count), vec![0x00; count]] {
            let bytes = preview_ending_early(&after, 2);
            assert_eq!(
                wholeness_of(&bytes, Format::Nef),
                Wholeness::EndsEarly,
                "{count} bytes after the end"
            );
            // Another raw format's preview stays strict.
            assert_eq!(wholeness_of(&bytes, Format::Arw), Wholeness::NotWhole);
        }
        // A JPEG file's own bytes after the end are other data, as before.
        assert_eq!(
            wholeness_of(&preview_ending_early(&leftovers(count), 2), Format::Jpeg),
            Wholeness::OtherDataAfterEnd
        );
    }
}

#[test]
fn a_nef_preview_with_more_leftovers_than_the_bound_is_not_whole() {
    let bytes = preview_ending_early(&leftovers(LEFTOVERS_AFTER_END + 1), 2);
    assert_eq!(wholeness_of(&bytes, Format::Nef), Wholeness::NotWhole);
}

#[test]
fn a_nef_preview_whose_declared_length_is_not_2_past_a_block_is_not_whole() {
    for residue in [1, 3] {
        let bytes = preview_ending_early(&leftovers(LEFTOVERS_AFTER_END), residue);
        assert_eq!(
            wholeness_of(&bytes, Format::Nef),
            Wholeness::NotWhole,
            "a length {residue} more than a multiple of 512"
        );
    }
}

#[test]
fn the_leftovers_are_measured_from_the_images_own_end_marker() {
    // Leftovers that hold an end marker of their own, near their end:
    // within the bound from the image's own marker they end early, and
    // one byte beyond it they fail, though the last marker lies nearer.
    for (count, expected) in [
        (LEFTOVERS_AFTER_END, Wholeness::EndsEarly),
        (LEFTOVERS_AFTER_END + 1, Wholeness::NotWhole),
    ] {
        let mut after = leftovers(count);
        after.splice(count - 4..count - 2, [0xFF, 0xD9]);
        let bytes = preview_ending_early(&after, 2);
        assert_eq!(
            wholeness_of(&bytes, Format::Nef),
            expected,
            "{count} bytes after the end"
        );
    }
}

#[test]
fn a_dng_preview_with_data_after_its_end_is_counted_apart_and_a_cut_one_fails() {
    let mut bytes = jpeg_file(SCAN);
    bytes.extend(leftovers(406));
    assert_eq!(
        wholeness_of(&bytes, Format::Dng),
        Wholeness::OtherDataAfterEnd
    );
    // Cut inside its scan, the image has no end marker of its own.
    let mut cut = jpeg_file(SCAN);
    cut.truncate(cut.len() - 2);
    cut.extend(leftovers(406));
    assert_eq!(wholeness_of(&cut, Format::Dng), Wholeness::NotWhole);
}
