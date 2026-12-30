// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::Cursor;

use super::*;
use crate::ErrorKind;
use crate::containers::boxes;
use crate::cr3_builder::{
    BoxBuilder, FULL_SIZE, PREVIEW, PREVIEW_SIZE, THUMBNAIL_SIZE, at_mut, cr3, file, first_mut,
    hevc_cr3, place as place_sample, preview_mut, tables_mut,
};
use crate::formats::BRANDS;
use crate::jpeg_stub::stub;
use crate::limits::Limits;
use crate::testing::{FAR, FailsFar};

/// The bytes of each candidate of the file of `boxes`.
fn found(boxes: &[BoxBuilder]) -> Vec<Vec<u8>> {
    let bytes = file(boxes);
    let mut src = Source::new(Cursor::new(bytes.clone())).unwrap();
    let read = boxes::walk(&mut src, BRANDS, &Limits::default());
    let list = read.unwrap().unwrap().list;
    candidates(&mut src, &list)
        .unwrap()
        .into_iter()
        .map(|candidate| {
            let start = usize::try_from(candidate.offset).unwrap();
            let len = usize::try_from(candidate.length).unwrap();
            bytes[start..start + len].to_vec()
        })
        .collect()
}

/// The three pictures of the small CR3: the thumbnail, the preview and the
/// full-size one.
fn pictures() -> [Vec<u8>; 3] {
    [THUMBNAIL_SIZE, PREVIEW_SIZE, FULL_SIZE].map(stub)
}

/// The small CR3 as `change` leaves it, its full-size picture found again.
fn changed(change: impl FnOnce(&mut [BoxBuilder])) -> Vec<BoxBuilder> {
    let mut boxes = cr3();
    change(&mut boxes);
    place_sample(&mut boxes);
    boxes
}

fn thumbnail_mut(boxes: &mut [BoxBuilder]) -> &mut BoxBuilder {
    at_mut(boxes, &[b"moov", b"uuid", b"THMB"])
}

#[test]
fn the_three_pictures_are_each_where_its_box_says() {
    assert_eq!(found(&cr3()), pictures());
}

/// The box can be longer than its picture, by a few bytes.
#[test]
fn a_picture_ends_at_its_length_and_not_with_its_box() {
    let boxes = changed(|boxes| {
        thumbnail_mut(boxes).before.extend([1; 7]);
        preview_mut(boxes).child_mut(b"PRVW").before.extend([0; 7]);
    });
    assert_eq!(found(&boxes), pictures());
}

/// Each loses the thumbnail, or the preview, and the other two stay.
#[test]
fn damage_to_the_box_of_a_picture_costs_that_picture_alone() {
    type Damage = fn(&mut BoxBuilder);
    let damage: [Damage; 5] = [
        // Cut one byte before the end of the picture.
        |picture| {
            picture.before.pop();
        },
        // Cut in the length, and in nothing at all.
        |picture| picture.before.truncate(10),
        |picture| picture.before.clear(),
        // The version of a picture stored as HEVC, and one no file has.
        |picture| picture.before[0] = 1,
        |picture| picture.before[0] = 2,
    ];
    let [thumbnail, preview, full] = pictures();
    for (index, damage) in damage.into_iter().enumerate() {
        let boxes = changed(|boxes| damage(thumbnail_mut(boxes)));
        assert_eq!(found(&boxes), [&*preview, &*full], "{index}");
        let boxes = changed(|boxes| damage(preview_mut(boxes).child_mut(b"PRVW")));
        assert_eq!(found(&boxes), [&*thumbnail, &*full], "{index}");
    }
}

#[test]
fn a_file_without_one_of_the_boxes_has_the_other_pictures() {
    let [thumbnail, preview, full] = pictures();
    let boxes = changed(|boxes| thumbnail_mut(boxes).kind = *b"free");
    assert_eq!(found(&boxes), [&*preview, &*full]);
    let boxes = changed(|boxes| preview_mut(boxes).extended = Some([0; 16]));
    assert_eq!(found(&boxes), [&*thumbnail, &*full]);
    let mut no_movie = cr3();
    first_mut(&mut no_movie, b"moov").kind = *b"free";
    assert_eq!(found(&no_movie), [&*preview]);
}

/// The first of two boxes with a preview is the one read, whether or not it
/// holds a picture.
#[test]
fn a_second_preview_does_not_stand_for_the_first() {
    let mut boxes = cr3();
    let second = preview_mut(&mut boxes).clone();
    preview_mut(&mut boxes).child_mut(b"PRVW").before[0] = 2;
    boxes.push(second);
    let [thumbnail, _, full] = pictures();
    assert_eq!(found(&boxes), [&*thumbnail, &*full]);
    assert_eq!(boxes.last().unwrap().extended, Some(PREVIEW));
}

/// The first track alone is asked, and only where its description says that the
/// picture is a JPEG.
#[test]
fn the_full_size_picture_is_the_first_tracks_and_a_jpeg() {
    let [thumbnail, preview, _] = pictures();
    let without = [&*thumbnail, &*preview];
    let boxes = changed(|boxes| {
        let coded = tables_mut(boxes).child_mut(b"stsd").child_mut(b"CRAW");
        coded.child_mut(b"JPEG").kind = *b"HEVC";
    });
    assert_eq!(found(&boxes), without);
    // A description that holds a `JPEG` box and is no picture's.
    let boxes = changed(|boxes| {
        let coded = tables_mut(boxes).child_mut(b"stsd").child_mut(b"CRAW");
        *coded = BoxBuilder::new(b"CCTP")
            .with(&[0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0])
            .holding([BoxBuilder::new(b"JPEG")]);
    });
    assert_eq!(found(&boxes), without);
    // The same track as the second.
    let mut boxes = cr3();
    let movie = first_mut(&mut boxes, b"moov");
    let first = movie
        .children
        .iter()
        .position(|inner| inner.kind == *b"trak");
    let first = first.unwrap();
    movie.children.swap(first, first + 1);
    assert_eq!(found(&boxes), without);
}

#[test]
fn a_file_whose_pictures_are_hevc_has_no_candidate() {
    assert!(found(&hevc_cr3()).is_empty());
}

#[test]
fn a_reader_that_fails_at_a_picture_is_an_error() {
    let far = usize::try_from(FAR).unwrap();
    let mut boxes = cr3();
    boxes.insert(2, BoxBuilder::new(b"free").with(&vec![0; far]));
    let bytes = file(&boxes);
    let mut whole = Source::new(Cursor::new(bytes.clone())).unwrap();
    let read = boxes::walk(&mut whole, BRANDS, &Limits::default());
    let list = read.unwrap().unwrap().list;
    assert!(candidates(&mut whole, &list).is_ok());

    let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
    let err = candidates(&mut src, &list).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Io);
}
