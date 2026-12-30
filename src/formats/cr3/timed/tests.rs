// SPDX-License-Identifier: GPL-3.0-or-later

use std::io::Cursor;

use super::*;
use crate::ErrorKind;
use crate::containers::boxes;
use crate::cr3_builder::{
    BoxBuilder, EXIF, MAKER_NOTE, bare_tiff, cr3, file, first_mut, payload_at, place, record,
    sample_at, tiff_block, timed, timed_tables_mut,
};
use crate::formats::BRANDS;
use crate::testing::{FAR, FailsFar};

/// The names that every measured file has, in its order.
const ALL: [Directory; 4] = [
    Directory::TimedExif(7),
    Directory::TimedMakerNote(7),
    Directory::TimedMakerNote(8),
    Directory::TimedMakerNote(9),
];

/// What is found in the file of `boxes` under `limits`: each name, with its bytes.
fn found_under(boxes: &[BoxBuilder], limits: &Limits) -> Vec<(Directory, Vec<u8>)> {
    let bytes = file(boxes);
    let mut src = Source::new(Cursor::new(bytes.clone())).unwrap();
    let list = boxes::walk(&mut src, BRANDS, &Limits::default());
    let list = list.unwrap().unwrap().list;
    let found = structures(&mut src, &list, limits).unwrap();
    found
        .into_iter()
        .map(|(name, range)| {
            let [start, end] = [range.start, range.end].map(|at| usize::try_from(at).unwrap());
            (name, bytes[start..end].to_vec())
        })
        .collect()
}

/// The small CR3 with `sample` as its timed metadata.
fn with_sample(sample: &[u8]) -> Vec<BoxBuilder> {
    let mut boxes = cr3();
    first_mut(&mut boxes, b"mdat").after = sample.to_vec();
    place(&mut boxes);
    boxes
}

/// The names found in the timed metadata `sample`, followed in the file by bytes
/// that are not its own.
fn names_in(sample: &[u8]) -> Vec<Directory> {
    let mut boxes = with_sample(sample);
    boxes.push(BoxBuilder::new(b"free").with(&timed()));
    let found = found_under(&boxes, &Limits::default());
    found.into_iter().map(|(name, _)| name).collect()
}

/// A block with a directory of one entry, whose value is `value`.
fn block(tag: u32, value: u16) -> Vec<u8> {
    tiff_block(tag, &bare_tiff(&[(0x0001, &[value])]))
}

/// `bytes` with `size` in its first four, as the size of a record or a block.
fn sized_as(mut bytes: Vec<u8>, size: usize) -> Vec<u8> {
    bytes[..4].copy_from_slice(&u32::try_from(size).unwrap().to_le_bytes());
    bytes
}

#[test]
fn each_structure_is_found_with_its_name_and_its_own_bytes() {
    let exif = bare_tiff(&[(0xA406, &[1])]);
    let makers = [2, 3, 4].map(|value| bare_tiff(&[(0x0001, &[value])]));
    let [seven, eight, nine] = &makers;
    let both = [tiff_block(EXIF, &exif), tiff_block(MAKER_NOTE, seven)].concat();
    let sample = [
        record(1, &[0; 12]),
        record(7, &both),
        record(8, &tiff_block(MAKER_NOTE, eight)),
        record(9, &tiff_block(MAKER_NOTE, nine)),
    ];
    let found = found_under(&with_sample(&sample.concat()), &Limits::default());
    let bytes = [&exif, seven, eight, nine];
    let expected: Vec<_> = ALL.into_iter().zip(bytes.map(Clone::clone)).collect();
    assert_eq!(found, expected);
    assert_eq!(names_in(&timed()), ALL);
}

/// Where the records of the small CR3's timed metadata end, each with how many
/// names are found up to there.
fn ends() -> Vec<(usize, usize)> {
    let sample = timed();
    let (mut at, mut names) = (0, 0);
    let mut ends = Vec::new();
    while at < sample.len() {
        let size = u32::from_le_bytes(sample[at..at + 4].try_into().unwrap());
        names += match sample[at + 4] {
            7 => 2,
            8 | 9 => 1,
            _ => 0,
        };
        at += usize::try_from(size).unwrap();
        ends.push((at, names));
    }
    ends
}

/// The sample ends at each of its bytes in turn, by its track's tables, and the file
/// goes on. A record is read when it is whole.
#[test]
fn a_record_cut_at_any_byte_ends_the_run() {
    let ends = ends();
    let sample = timed();
    assert_eq!(ends.last(), Some(&(sample.len(), ALL.len())));
    for len in 0..=sample.len() {
        let whole = ends.iter().rev().find(|(end, _)| *end <= len);
        let expected = whole.map_or(0, |&(_, names)| names);
        let mut boxes = cr3();
        let picture = first_mut(&mut boxes, b"mdat").before.len();
        let start = payload_at(&boxes, b"mdat") + u64::try_from(picture).unwrap();
        sample_at(timed_tables_mut(&mut boxes), start, len);
        let found = found_under(&boxes, &Limits::default());
        let names: Vec<_> = found.into_iter().map(|(name, _)| name).collect();
        assert_eq!(names, ALL[..expected], "{len}");
    }
}

/// The cap ends the run as the end of the sample does.
#[test]
fn the_sample_is_read_up_to_the_cap_on_a_value() {
    for (end, names) in ends() {
        let before = ends()
            .iter()
            .rev()
            .find(|(at, _)| *at < end)
            .map(|&(_, n)| n);
        for (cap, expected) in [(end, names), (end - 1, before.unwrap_or(0))] {
            let cap = u64::try_from(cap).unwrap();
            let limits = Limits::default().with_max_value_bytes(cap);
            assert_eq!(found_under(&cr3(), &limits).len(), expected, "{cap}");
        }
    }
}

#[test]
fn a_record_of_a_wrong_size_ends_the_run_and_keeps_what_was_found() {
    let first = record(7, &block(EXIF, 1));
    let last = record(9, &block(MAKER_NOTE, 1));
    let middle = record(8, &block(MAKER_NOTE, 1));
    let rest = middle.len() + last.len();
    for size in [0, 1, 11, rest + 1, usize::try_from(u32::MAX).unwrap()] {
        let sample = [first.clone(), sized_as(middle.clone(), size), last.clone()];
        assert_eq!(names_in(&sample.concat()), ALL[..1], "{size}");
    }
    // One byte short of a header, with a sound record right after it.
    let short = sized_as(record(8, &[]), 11)[..11].to_vec();
    let sample = [first.clone(), short, last.clone()];
    assert_eq!(names_in(&sample.concat()), ALL[..1]);
    // A record that is its header alone is whole.
    let sample = [first, record(8, &[]), last].concat();
    assert_eq!(names_in(&sample), [ALL[0], ALL[3]]);
}

/// The run goes on with the next record, and with nothing else of this one.
#[test]
fn a_block_of_a_wrong_size_ends_its_record_alone() {
    let damaged = block(MAKER_NOTE, 1);
    let next = record(8, &block(MAKER_NOTE, 1));
    // The last ends in the next record.
    for size in [0, 7, damaged.len() + 1, damaged.len() + next.len()] {
        let content = [block(EXIF, 1), sized_as(damaged.clone(), size)].concat();
        let sample = [record(7, &content), next.clone()].concat();
        assert_eq!(names_in(&sample), [ALL[0], ALL[2]], "{size}");
    }
    // One byte short of a header, with a sound block right after it.
    let short = sized_as(damaged.clone(), 7)[..7].to_vec();
    let content = [block(EXIF, 1), short, damaged.clone()].concat();
    let sample = [record(7, &content), next.clone()].concat();
    assert_eq!(names_in(&sample), [ALL[0], ALL[2]]);
    // The header of a block cut off by the end of its record.
    let content = [block(EXIF, 1), damaged[..7].to_vec()].concat();
    let sample = [record(7, &content), next].concat();
    assert_eq!(names_in(&sample), [ALL[0], ALL[2]]);
}

#[test]
fn a_block_of_another_tag_is_passed_over() {
    // The number is one of 32 bits, whatever its low half says.
    for tag in [0, 0x8825, EXIF | 0x1_0000, MAKER_NOTE << 16] {
        let content = [block(tag, 1), block(MAKER_NOTE, 2)].concat();
        assert_eq!(names_in(&record(7, &content)), [ALL[1]], "{tag:#x}");
    }
}

#[test]
fn a_record_of_another_type_holds_no_directory() {
    for kind in [0, 1, 6, 10, 14, 0x0107, u16::MAX] {
        let sample = [record(kind, &block(EXIF, 1)), record(7, &block(EXIF, 1))];
        assert_eq!(names_in(&sample.concat()), [ALL[0]], "{kind}");
    }
}

/// The list has each directory once. The first keeps the name, damaged or not.
#[test]
fn a_name_that_repeats_is_given_to_the_first() {
    let damaged = tiff_block(MAKER_NOTE, b"no structure");
    let sound = bare_tiff(&[(0x0001, &[2])]);
    let second = tiff_block(MAKER_NOTE, &sound);
    let inside = record(8, &[damaged.clone(), second.clone()].concat());
    let apart = [record(8, &damaged), record(8, &second)].concat();
    for sample in [inside, apart] {
        let found = found_under(&with_sample(&sample), &Limits::default());
        assert_eq!(found, [(ALL[2], b"no structure".to_vec())]);
    }
}

#[test]
fn the_track_is_told_by_its_description() {
    // Another place among the tracks.
    let mut moved = cr3();
    let tracks = &mut first_mut(&mut moved, b"moov").children;
    let track = tracks.pop().unwrap();
    tracks.insert(0, track);
    let names = |boxes: &[BoxBuilder]| found_under(boxes, &Limits::default()).len();
    assert_eq!(names(&moved), ALL.len());
    // Another description, in its place.
    let mut other = cr3();
    let tables = timed_tables_mut(&mut other);
    tables.child_mut(b"stsd").children[0].kind = *b"CTMX";
    assert_eq!(names(&other), 0);
    // A second one does not stand in for a first that holds no sample.
    let mut two = cr3();
    let tracks = &mut first_mut(&mut two, b"moov").children;
    let track = tracks.last().unwrap().clone();
    tracks.push(track);
    place(&mut two);
    let mut whole = two.clone();
    sample_at(timed_tables_mut(&mut two), 0, 0);
    assert_eq!(names(&two), 0);
    assert_eq!(names(&whole), ALL.len());
    // Nor is there anything without the track.
    first_mut(&mut whole, b"moov").children.truncate(5);
    assert_eq!(names(&whole), 0);
}

/// The reader fails at each number that is read: the size and the type of a record,
/// and the size and the tag of a block.
#[test]
fn a_reader_that_fails_at_a_record_is_an_error() {
    for readable in [0, 4, 12, 16] {
        // The sample starts `readable` bytes before the second cached block.
        let mut boxes = cr3();
        first_mut(&mut boxes, b"mdat").after = record(8, &block(MAKER_NOTE, 1));
        let filler = usize::try_from(FAR).unwrap() - readable - 8;
        boxes.insert(4, BoxBuilder::new(b"free"));
        let picture = first_mut(&mut boxes, b"mdat").before.len();
        let before = usize::try_from(payload_at(&boxes, b"mdat")).unwrap() + picture;
        boxes[4].before = vec![0; filler + 8 - before];
        place(&mut boxes);
        let bytes = file(&boxes);
        let limits = Limits::default();
        let mut whole = Source::new(Cursor::new(bytes.clone())).unwrap();
        let list = boxes::walk(&mut whole, BRANDS, &limits);
        let list = list.unwrap().unwrap().list;
        assert_eq!(structures(&mut whole, &list, &limits).unwrap().len(), 1);
        let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
        let err = structures(&mut src, &list, &limits).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::Io, "{readable}");
    }
}
