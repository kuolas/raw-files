// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::testing::{
    FIRST, FOURTH, SECOND, SHORTS, THIRD, far_file, makernote_at, opened, read_file, read_with,
    sony, sound_ifd,
};
use super::*;
use crate::containers::tiff::tags::{MAKE, MAKER_NOTE};
use crate::containers::tiff::{Block, ifd_in, walk};
use crate::error::ErrorKind;
use crate::formats::testing::{Src, byte_order};
use crate::testing::{FAR, FailsFar};
use crate::tiff_builder::{
    ASCII, Built, IfdId, ORDERS, Order, RawValue, SHORT, TiffBuilder, UNDEFINED,
};
use std::io::Cursor;

/// The Exif tag UserComment, UNDEFINED like the MakerNote: a tag that
/// may hold any bytes and is not the MakerNote.
const USER_COMMENT: u16 = 0x9286;

/// A Sony file in byte order `order` whose MakerNote is a sound IFD
/// after `prefix`; the file, and the MakerNote IFD.
fn sound_file(order: Order, prefix: &[u8]) -> (Built, IfdId) {
    let (mut builder, _, exif) = sony(order);
    let makernote = sound_ifd(&mut builder, prefix);
    builder.undefined_ifd(exif, MAKER_NOTE, makernote);
    (builder.build(), makernote)
}

/// Checks that `makernote` is the sound MakerNote of `built`, whose
/// IFD is `ifd`, in byte order `order`, with both its entries.
fn assert_sound(src: &mut Src, makernote: &MakerNote, built: &Built, ifd: IfdId, order: Order) {
    let found = &makernote.ifd;
    assert_eq!(found.block().bounds(), &built.ifd_block(ifd), "{order:?}");
    assert_eq!(found.order(), byte_order(order), "{order:?}");
    assert_eq!(found.offset(), built.ifd_offset(ifd), "{order:?}");
    assert_eq!(found.block().base(), 0, "{order:?}");
    assert_eq!(found.len(), 2, "{order:?}");
    assert_eq!(found.invalid_entries(), 0, "{order:?}");
    assert_eq!(found.u32(src, FIRST).unwrap(), Some(7), "{order:?}");
    assert_eq!(
        found.u32s(src, SECOND).unwrap(),
        Some(SHORTS.map(u32::from).to_vec()),
        "{order:?}"
    );
}

/// `start`, filled with NULs up to `len` bytes.
fn padded(start: &[u8], len: usize) -> Vec<u8> {
    let mut bytes = start.to_vec();
    bytes.resize(len, 0);
    bytes
}

#[test]
fn a_headerless_makernote_is_read_with_its_entries() {
    for order in ORDERS {
        let (built, ifd) = sound_file(order, b"");
        // The block starts with the IFD.
        assert_eq!(built.ifd_block(ifd).start, built.ifd_offset(ifd));
        let (mut src, found) = read_file(built.bytes.clone());
        let found = found.expect("a MakerNote");
        assert_sound(&mut src, &found, &built, ifd, order);
    }
}

#[test]
fn each_of_sonys_headers_puts_the_ifd_12_bytes_in() {
    // The headers shorter than 12 bytes are followed by bytes that are
    // not looked at, here not NULs.
    let headers: [&[u8; 12]; 5] = [
        b"SONY DSC \0\0\0",
        b"SONY CAM \0\0\0",
        b"SONY MOBILE?",
        b"\0\0SONY PIC\0?",
        b"VHAB     \0??",
    ];
    for header in headers {
        for order in ORDERS {
            let (built, ifd) = sound_file(order, header);
            assert_eq!(
                built.ifd_offset(ifd),
                built.ifd_block(ifd).start + 12,
                "{header:?}"
            );
            let (mut src, found) = read_file(built.bytes.clone());
            let found = found.expect("a MakerNote");
            assert_sound(&mut src, &found, &built, ifd, order);
        }
    }
}

/// The entries `makernote` adds to the raw view, alone.
fn view_of(makernote: &MakerNote) -> Entries {
    let mut entries = Entries::new();
    makernote.add_entries(&mut entries);
    entries
}

/// The tags `entries` lists in the MakerNote, in order.
fn makernote_tags(entries: &Entries) -> Vec<u16> {
    entries
        .in_directory(Directory::MakerNote)
        .iter()
        .map(crate::Entry::tag)
        .collect()
}

#[test]
fn the_view_lists_the_makernote_ifd_in_every_layout() {
    // At the block's start, and 12 bytes in after each header; the
    // value stored out of line counted from the file's header.
    let layouts: [&[u8]; 6] = [
        b"",
        b"SONY DSC \0\0\0",
        b"SONY CAM \0\0\0",
        b"SONY MOBILE?",
        b"\0\0SONY PIC\0?",
        b"VHAB     \0??",
    ];
    for prefix in layouts {
        for order in ORDERS {
            let (built, _) = sound_file(order, prefix);
            let (mut src, found) = read_file(built.bytes);
            let view = view_of(&found.expect("a MakerNote"));
            let what = format!("{prefix:?}, {order:?}");
            let directories: Vec<Directory> = view.directories().to_vec();
            assert_eq!(directories, [Directory::MakerNote], "{what}");
            assert_eq!(makernote_tags(&view), [FIRST, SECOND], "{what}");
            assert_eq!(view.skipped_entries(Directory::MakerNote), 0, "{what}");
            let second = view.entry(Directory::MakerNote, SECOND).unwrap();
            assert_eq!(
                second.read(&mut src, 64).unwrap(),
                crate::Value::Short(SHORTS.to_vec()),
                "{what}"
            );
        }
    }
}

#[test]
fn a_makernote_value_past_its_declared_length_is_skipped_and_counted() {
    // SHORTS, stored out of line, are the block's last 8 bytes: a
    // MakerNote declared one byte short leaves them out, as the
    // DSLR-A200 to A900 leave five of their values.
    for order in ORDERS {
        let (whole, makernote) = sound_file(order, b"");
        let len = u32::try_from(whole.ifd_block(makernote).end - whole.ifd_block(makernote).start)
            .unwrap();
        for (count, skipped) in [(len - 1, 1), (len, 0)] {
            let (mut builder, _, exif) = sony(order);
            let ifd = sound_ifd(&mut builder, b"");
            builder.undefined_ifd_declaring(exif, MAKER_NOTE, ifd, count);
            let (_, found) = read_file(builder.build().bytes);
            let view = view_of(&found.expect("a MakerNote"));
            let what = format!("{order:?}, declared {count} bytes");
            assert_eq!(
                view.skipped_entries(Directory::MakerNote),
                skipped,
                "{what}"
            );
            let listed = if skipped == 0 {
                vec![FIRST, SECOND]
            } else {
                vec![FIRST]
            };
            assert_eq!(makernote_tags(&view), listed, "{what}");
        }
    }
}

#[test]
fn the_makernotes_next_ifd_pointer_is_never_followed() {
    // A next-IFD pointer that leads to a sound IFD after the block.
    for order in ORDERS {
        let (mut builder, _, exif) = sony(order);
        let makernote = sound_ifd(&mut builder, b"");
        let next = builder.ifd();
        builder.short(next, THIRD, &[3]).short(next, FOURTH, &[4]);
        builder
            .next(makernote, Some(next))
            .undefined_ifd(exif, MAKER_NOTE, makernote);
        let (_, found) = read_file(builder.build().bytes);
        let view = view_of(&found.expect("a MakerNote"));
        assert_eq!(view.directories().len(), 1, "{order:?}");
        assert_eq!(makernote_tags(&view), [FIRST, SECOND], "{order:?}");
    }
}

#[test]
fn a_block_that_holds_no_sony_directory_gives_none() {
    // Each start with a sound IFD right after it, inside a block long
    // enough that the start's first two bytes, read as an IFD's entry
    // count, would announce a table that fits in it: so neither a
    // header's 12 bytes nor the headerless rule may read it, and the
    // limits do not stop it.
    const LEN: u64 = 256 * 1024;
    let starts: [(&[u8], usize); 3] = [(b"SONY PI\0", 12), (b"PREMI\0", 8), (b"SONY PIC\0", 9)];
    for (start, ifd_at) in starts {
        for order in ORDERS {
            let (mut builder, _, exif) = sony(order);
            let ifd = sound_ifd(&mut builder, &padded(start, ifd_at));
            // Offsets written into entries move nothing, so a copy with
            // a stand-in one gives where the block starts.
            let mut probe = builder.clone();
            makernote_at(&mut probe, exif, UNDEFINED, LEN, 0);
            let at = probe.build().ifd_block(ifd).start;
            makernote_at(&mut builder, exif, UNDEFINED, LEN, at);
            builder.pad_to(at + LEN);
            let built = builder.build();
            assert_eq!(built.ifd_offset(ifd), at + u64::try_from(ifd_at).unwrap());

            let offset = u32::try_from(built.ifd_offset(ifd)).unwrap();
            let (mut src, found) = read_with(built.bytes, &Limits::unlimited());
            assert!(found.is_none(), "{start:?}, {order:?}");

            // The IFD after the start is sound, and so ignored on
            // purpose.
            let block = Block::new(0, at..at + LEN);
            let limits = Limits::unlimited();
            let sound = ifd_in(&mut src, &block, offset.into(), byte_order(order), &limits);
            assert_eq!(
                sound.unwrap().ok().map(|ifd| ifd.len()),
                Some(2),
                "{start:?}"
            );
        }
    }
}

#[test]
fn a_file_without_an_exif_ifd_gives_none() {
    // A sound MakerNote, but in IFD0, where no MakerNote belongs.
    for order in ORDERS {
        let mut builder = TiffBuilder::new(order);
        let ifd0 = builder.ifd();
        builder.ascii(ifd0, MAKE, "SONY");
        let ifd = sound_ifd(&mut builder, b"");
        builder.undefined_ifd(ifd0, MAKER_NOTE, ifd);
        assert!(read_file(builder.build().bytes).1.is_none(), "{order:?}");
    }
}

#[test]
fn an_exif_ifd_without_a_makernote_gives_none() {
    // A sound block, but under another tag.
    for order in ORDERS {
        let (mut builder, _, exif) = sony(order);
        let ifd = sound_ifd(&mut builder, b"");
        builder.undefined_ifd(exif, USER_COMMENT, ifd);
        assert!(read_file(builder.build().bytes).1.is_none(), "{order:?}");
    }
}

#[test]
fn a_makernote_that_is_not_bytes_gives_none() {
    // The bytes of a sound block, declared as text and as SHORTs.
    for order in ORDERS {
        let (built, ifd) = sound_file(order, b"");
        let block = built.ifd_block(ifd);
        let len = block.end - block.start;
        for (typ, count) in [(ASCII, len), (SHORT, len / 2)] {
            let (mut builder, _, exif) = sony(order);
            sound_ifd(&mut builder, b"");
            makernote_at(&mut builder, exif, typ, count, block.start);
            let bytes = builder.build().bytes;
            assert!(read_file(bytes).1.is_none(), "{order:?}, {typ}");
        }
    }
}

#[test]
fn a_block_too_short_for_its_ifds_count_gives_none() {
    // Each block the last bytes of the file, so that a read past its end
    // would fail: a header alone, a header and one byte of a count, the
    // shortest block stored out of line, which holds an IFD's count of
    // 1 and no entry, and a header of 11 bytes alone.
    for order in ORDERS {
        let mut count_of_one = order.u16(1).to_vec();
        count_of_one.extend_from_slice(&[0; 3]);
        let blocks: [&[u8]; 4] = [
            b"SONY DSC \0\0\0",
            b"SONY DSC \0\0\0\x01",
            &count_of_one,
            b"SONY MOBILE",
        ];
        for block in blocks {
            let (mut builder, _, exif) = sony(order);
            let blob = builder.blob(block);
            builder.undefined_blob(exif, MAKER_NOTE, blob);
            let bytes = builder.build().bytes;
            assert!(read_file(bytes).1.is_none(), "{block:?}, {order:?}");
        }

        // One byte, which the entry holds: not a block at all.
        let (mut builder, _, exif) = sony(order);
        builder.undefined(exif, MAKER_NOTE, &[1]);
        assert!(read_file(builder.build().bytes).1.is_none(), "{order:?}");
    }
}

#[test]
fn an_entry_table_that_runs_past_the_block_gives_none() {
    for order in ORDERS {
        // Two entries whose values the entries hold: the table ends
        // 2 + 24 bytes into the IFD. The file goes on past it.
        let (mut builder, _, exif) = sony(order);
        let ifd = builder.ifd();
        builder.short(ifd, FIRST, &[7]).long(ifd, SECOND, &[8]);
        let mut probe = builder.clone();
        makernote_at(&mut probe, exif, UNDEFINED, 0, 0);
        let at = probe.build().ifd_offset(ifd);
        let table = 2 + 24;

        // The block ends one byte before the table does.
        let mut cut = builder.clone();
        makernote_at(&mut cut, exif, UNDEFINED, table - 1, at);
        assert!(read_file(cut.build().bytes).1.is_none(), "{order:?}");

        // The control: a block that ends with the table, before the
        // next-IFD pointer, gives the IFD.
        makernote_at(&mut builder, exif, UNDEFINED, table, at);
        let (mut src, found) = read_file(builder.build().bytes);
        let found = found.expect("a MakerNote");
        assert_eq!(found.ifd.block().bounds(), &(at..at + table), "{order:?}");
        assert_eq!(found.ifd.u32(&mut src, SECOND).unwrap(), Some(8));
    }
}

#[test]
fn an_entry_whose_value_runs_past_the_block_is_dropped() {
    for order in ORDERS {
        // The sound block's last value is its four SHORTs: a block one
        // byte shorter cuts it.
        let (mut builder, _, exif) = sony(order);
        let ifd = sound_ifd(&mut builder, b"");
        let mut probe = builder.clone();
        makernote_at(&mut probe, exif, UNDEFINED, 0, 0);
        let block = probe.build().ifd_block(ifd);
        let len = block.end - block.start;

        let mut cut = builder.clone();
        makernote_at(&mut cut, exif, UNDEFINED, len - 1, block.start);
        let (mut src, found) = read_file(cut.build().bytes);
        let found = found.expect("a MakerNote");
        assert_eq!(found.ifd.u32(&mut src, FIRST).unwrap(), Some(7));
        assert!(found.ifd.entry(SECOND).is_none(), "{order:?}");
        assert_eq!(found.ifd.invalid_entries(), 1, "{order:?}");

        // The control: the whole block keeps it.
        makernote_at(&mut builder, exif, UNDEFINED, len, block.start);
        let (mut src, found) = read_file(builder.build().bytes);
        let found = found.expect("a MakerNote");
        assert_eq!(found.ifd.len(), 2, "{order:?}");
        assert_eq!(found.ifd.invalid_entries(), 0, "{order:?}");
        assert_eq!(
            found.ifd.u32s(&mut src, SECOND).unwrap(),
            Some(SHORTS.map(u32::from).to_vec())
        );
    }
}

#[test]
fn the_four_bytes_after_the_entries_do_not_matter() {
    // A third entry's four SHORTs are the four bytes after the entries
    // and the first four of the second entry's values, which follow
    // them: so those four bytes are values, as on the newer bodies.
    // Written there: a zero pointer, one to nowhere, and two SHORTs.
    for order in ORDERS {
        let two_shorts = match order {
            Order::Little => 0x0002_0001,
            Order::Big => 0x0001_0002,
        };
        for (next, first) in [
            (0, [0, 0]),
            (0xFFFF_FFFF, [0xFFFF, 0xFFFF]),
            (two_shorts, [1, 2]),
        ] {
            let (mut builder, _, exif) = sony(order);
            let ifd = sound_ifd(&mut builder, b"");
            builder.undefined_ifd(exif, MAKER_NOTE, ifd);
            builder.next_raw(ifd, next);
            let mut probe = builder.clone();
            probe.raw(ifd, THIRD, SHORT, 4, RawValue::Offset(0));
            let after = probe.build().ifd_offset(ifd) + 2 + 3 * 12;
            let after = u32::try_from(after).unwrap();
            builder.raw(ifd, THIRD, SHORT, 4, RawValue::Offset(after));
            let built = builder.build();

            let (mut src, found) = read_file(built.bytes);
            let found = found.expect("a MakerNote");
            let ifd = &found.ifd;
            assert_eq!(ifd.len(), 3, "{order:?}, {next:#X}");
            assert_eq!(ifd.invalid_entries(), 0, "{order:?}, {next:#X}");
            assert_eq!(ifd.u32(&mut src, FIRST).unwrap(), Some(7));
            assert_eq!(
                ifd.u32s(&mut src, SECOND).unwrap(),
                Some(SHORTS.map(u32::from).to_vec())
            );
            let [a, b] = first;
            let [c, d, ..] = SHORTS;
            assert_eq!(
                ifd.u32s(&mut src, THIRD).unwrap(),
                Some([a, b, c, d].map(u32::from).to_vec()),
                "{order:?}, {next:#X}"
            );
        }
    }
}

#[test]
fn unsorted_tags_are_each_found() {
    for order in ORDERS {
        let (mut builder, _, exif) = sony(order);
        let ifd = builder.ifd();
        builder
            .unsorted(ifd)
            .short(ifd, FOURTH, &[4])
            .short(ifd, THIRD, &[3])
            .short(ifd, SECOND, &[2])
            .short(ifd, FIRST, &[1]);
        builder.undefined_ifd(exif, MAKER_NOTE, ifd);
        let (mut src, found) = read_file(builder.build().bytes);
        let found = found.expect("a MakerNote");
        let tags: Vec<u16> = found.ifd.tags().collect();
        assert_eq!(tags, [FOURTH, THIRD, SECOND, FIRST], "{order:?}");
        for (tag, value) in [(FIRST, 1), (SECOND, 2), (THIRD, 3), (FOURTH, 4)] {
            assert_eq!(
                found.ifd.u32(&mut src, tag).unwrap(),
                Some(value),
                "{order:?}, {tag:#06X}"
            );
        }
    }
}

#[test]
fn a_makernote_ifd_with_more_entries_than_the_limit_gives_none() {
    // The sound IFD holds two entries; the walk is not limited.
    for order in ORDERS {
        let (built, _) = sound_file(order, b"");
        let limits = Limits::default().with_max_ifd_entries(2);
        assert!(read_with(built.bytes.clone(), &limits).1.is_some());
        let limits = Limits::default().with_max_ifd_entries(1);
        assert!(read_with(built.bytes, &limits).1.is_none(), "{order:?}");
    }
}

#[test]
fn a_makernote_ifd_that_cannot_be_read_is_listed_as_skipped() {
    // The two entries of the sound IFD, over a cap of one, with no
    // header and after Sony's first.
    for order in ORDERS {
        for prefix in [&b""[..], HEADERS[0]] {
            let (built, ifd) = sound_file(order, prefix);
            let (mut src, tree) = opened(built.bytes.clone());
            let limits = Limits::default().with_max_ifd_entries(1);
            let Lookup::Skipped(skipped) =
                makernote::lookup::<MakerNote, _>(&mut src, &tree, &limits).unwrap()
            else {
                panic!("{order:?}, {prefix:?}: the IFD holds two entries");
            };
            let what = format!("{order:?}, {prefix:?}");
            assert_eq!(skipped.parent(), Directory::Exif, "{what}");
            assert_eq!(skipped.tag(), Some(MAKER_NOTE), "{what}");
            assert_eq!(skipped.offset(), Some(built.ifd_offset(ifd)), "{what}");
            assert_eq!(skipped.kind(), ErrorKind::LimitExceeded, "{what}");
        }
    }
}

#[test]
fn the_first_ifd_of_an_srf_chain_is_read_alone() {
    // An SRF's MakerNote: an IFD of one LONG under tag 0x0003, whose
    // next-IFD pointer leads to the next IFD of the chain, inside the
    // block.
    for order in ORDERS {
        let (mut builder, _, exif) = sony(order);
        let srf0 = builder.ifd();
        let srf1 = builder.ifd();
        builder.long(srf0, 0x0003, &[1234]).next(srf0, Some(srf1));
        builder.short(srf1, FIRST, &[1]).short(srf1, SECOND, &[2]);
        let mut probe = builder.clone();
        makernote_at(&mut probe, exif, UNDEFINED, 0, 0);
        let probe = probe.build();
        let block = probe.ifd_block(srf0).start..probe.ifd_block(srf1).end;
        makernote_at(
            &mut builder,
            exif,
            UNDEFINED,
            block.end - block.start,
            block.start,
        );

        let (mut src, found) = read_file(builder.build().bytes);
        let found = found.expect("a MakerNote");
        assert_eq!(found.ifd.block().bounds(), &block, "{order:?}");
        assert_eq!(found.ifd.len(), 1, "{order:?}");
        assert_eq!(found.ifd.u32(&mut src, 0x0003).unwrap(), Some(1234));
        assert!(found.ifd.entry(FIRST).is_none(), "{order:?}");
    }
}

#[test]
fn a_failure_of_the_reader_is_an_error() {
    // The block at FAR and past it, so that reading its header fails;
    // and its header just before FAR, its IFD at FAR, so that reading
    // the IFD fails.
    for start in [FAR, 2 * FAR, FAR - 12] {
        let order = Order::Little;
        let (built, ifd) = far_file(order, start);
        // The file is sound, for a reader that does not fail.
        let (mut src, found) = read_file(built.bytes.clone());
        assert_sound(&mut src, &found.expect("a MakerNote"), &built, ifd, order);

        let mut src = Source::new(FailsFar(Cursor::new(built.bytes))).unwrap();
        let file_block = Block::file(src.len());
        let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
        let err = read(&mut src, &tree, &Limits::default()).expect_err("the read fails");
        assert_eq!(err.kind(), ErrorKind::Io, "{start}: {err:?}");
    }
}
