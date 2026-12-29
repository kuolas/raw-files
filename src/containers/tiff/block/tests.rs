// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn a_file_block_counts_from_byte_0_and_spans_the_file() {
    let block = Block::file(100);
    assert_eq!(block.base(), 0);
    assert_eq!(block.bounds(), &(0..100));
    assert_eq!(block, Block::new(0, 0..100));
}

#[test]
fn a_range_inside_the_bounds_fits() {
    let block = Block::new(0, 100..200);
    assert!(block.fits(100, 10), "at the start");
    assert!(block.fits(190, 10), "ending exactly at the end");
    assert!(block.fits(100, 100), "the whole bounds");
    assert!(block.fits(200, 0), "nothing, at the end");
}

#[test]
fn a_range_one_byte_past_the_end_does_not_fit() {
    let block = Block::new(0, 100..200);
    assert!(!block.fits(191, 10));
    assert!(!block.fits(200, 1));
}

#[test]
fn a_range_starting_before_the_bounds_does_not_fit() {
    // It ends inside the bounds, so only its start is wrong.
    assert!(!Block::new(0, 100..200).fits(99, 10));
}

#[test]
fn a_range_whose_end_overflows_does_not_fit() {
    // It starts inside bounds that reach the top of the u64 range, and
    // its end, wrapped around, would be small enough to fit.
    let block = Block::new(0, 100..u64::MAX);
    assert!(block.fits(u64::MAX - 10, 10));
    assert!(!block.fits(u64::MAX - 5, 10));
}

#[test]
fn no_byte_fits_an_empty_or_inverted_range() {
    let empty = Block::new(0, 100..100);
    assert!(!empty.fits(100, 1));
    assert!(!empty.fits(99, 1));
    #[expect(
        clippy::reversed_empty_ranges,
        reason = "an inverted range is what this test is about"
    )]
    let inverted = Block::new(0, 200..100);
    for at in [99, 100, 150, 199, 200] {
        assert!(!inverted.fits(at, 1), "{at}");
        assert!(!inverted.fits(at, 0), "{at}");
    }
}

#[test]
fn within_file_cuts_the_bounds_at_the_end_of_the_file() {
    let block = Block::new(10, 100..200);
    assert_eq!(block.within_file(150), Block::new(10, 100..150));
    assert_eq!(block.within_file(300), block, "the file goes on past");
    assert!(block.fits(160, 10));
    assert!(!block.within_file(150).fits(160, 10));
    // A file that ends before the bounds start leaves nothing.
    assert!(!block.within_file(50).fits(100, 1));
}

#[test]
fn an_offset_counts_from_the_base() {
    let block = Block::new(1000, 0..2000);
    assert_eq!(block.at(0), Some(1000));
    assert_eq!(block.at(24), Some(1024));
    assert_eq!(block.at(u32::MAX.into()), Some(1000 + u64::from(u32::MAX)));
    // The position need not lie inside the bounds.
    assert_eq!(Block::new(1000, 0..10).at(5000), Some(6000));
}

#[test]
fn an_offset_whose_position_would_pass_the_largest_offset_has_none() {
    let block = Block::new(u64::MAX - 10, 0..u64::MAX);
    assert_eq!(block.at(10), Some(u64::MAX));
    assert_eq!(block.at(11), None);
    assert_eq!(block.at(u64::MAX), None);
}

#[test]
fn the_base_may_lie_outside_the_bounds() {
    // As a Sony MakerNote's in an ARW file: its offsets count from the
    // start of the file, and it lies further in.
    let block = Block::new(0, 512..1024);
    assert_eq!(block.base(), 0);
    assert!(!block.fits(0, 1));
    assert_eq!(block.at(600), Some(600));
    assert!(block.fits(block.at(600).unwrap(), 8));
}

#[test]
fn a_moved_structure_keeps_the_offsets_it_was_written_with() {
    // Written at 700, and now at 50 to 150.
    let block = Block::moved(700, 50..150);
    assert_eq!(block.base(), 50);
    assert_eq!(block.at(700), Some(50));
    assert_eq!(block.at(749), Some(99));
    // What was before it did not move with it.
    assert_eq!(block.at(699), None);
    assert_eq!(block.at(0), None);
    // Cut at the end of the file, it still counts the same way.
    let cut = block.within_file(120);
    assert_eq!(cut.bounds(), &(50..120));
    assert_eq!(cut.at(700), Some(50));
}

#[test]
fn a_position_has_the_offset_that_leads_to_it() {
    for block in [Block::new(1000, 0..5000), Block::moved(700, 1000..5000)] {
        for at in [1000, 1001, 4999, 9000] {
            let offset = block.offset_of(at).unwrap();
            assert_eq!(block.at(offset), Some(at), "{block:?}");
        }
        assert_eq!(block.offset_of(999), None, "{block:?}");
    }
    assert_eq!(Block::moved(1, 0..10).offset_of(u64::MAX), None);
}
