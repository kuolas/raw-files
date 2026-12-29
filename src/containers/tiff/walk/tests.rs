// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::tags::{EXIF_IFD, GPS_IFD, INTEROP_IFD};
use super::*;
use crate::error::ErrorKind;
use crate::testing::FailsFar;
use crate::tiff_builder::{
    ASCII, BYTE, Built, IFD, IfdId, LONG, ORDERS, Order, RATIONAL, RawValue, SHORT, SLONG,
    TiffBuilder,
};
use std::io::{self, Cursor, SeekFrom};

/// The tag each test IFD carries, as a SHORT, to tell it apart: its id.
const ID: u16 = 0x0100;

/// Creates an IFD holding `id` in tag [`ID`].
fn ifd(builder: &mut TiffBuilder, id: u16) -> IfdId {
    let ifd = builder.ifd();
    builder.short(ifd, ID, &[id]);
    ifd
}

fn open(bytes: &[u8]) -> Source<Cursor<Vec<u8>>> {
    Source::new(Cursor::new(bytes.to_vec())).unwrap()
}

/// Walks the TIFF file `bytes`, its own structure, with `limits`.
fn try_walk(bytes: &[u8], limits: &Limits) -> Result<(Source<Cursor<Vec<u8>>>, Tree)> {
    let len = u64::try_from(bytes.len()).unwrap();
    try_walk_in(bytes, &Block::file(len), limits)
}

/// Walks the TIFF structure that `block` holds in `bytes`, with
/// `limits`.
fn try_walk_in(
    bytes: &[u8],
    block: &Block,
    limits: &Limits,
) -> Result<(Source<Cursor<Vec<u8>>>, Tree)> {
    let mut src = open(bytes);
    let tree = walk(&mut src, block, limits)?;
    assert_bounded(&tree, limits);
    Ok((src, tree))
}

/// Checks that the IFDs of `tree` and the links it lists together keep
/// to the total cap of `limits`.
fn assert_bounded(tree: &Tree, limits: &Limits) {
    let cap = usize::try_from(limits.max_ifds()).unwrap_or(usize::MAX);
    assert!(tree.len() + tree.skipped().len() <= cap, "{tree:?}");
}

/// Walks `built` with the default limits, which must succeed.
fn walked(built: &Built) -> (Source<Cursor<Vec<u8>>>, Tree) {
    try_walk(&built.bytes, &Limits::default()).unwrap()
}

/// The id of each IFD of the tree, read through the tree, in its order.
fn ids<R: Read + Seek>(src: &mut Source<R>, tree: &Tree) -> Vec<u32> {
    tree.iter()
        .map(|(_, ifd)| ifd.u32(src, ID).unwrap().expect("every IFD has an id"))
        .collect()
}

fn links(tree: &Tree) -> Vec<Link> {
    tree.iter().map(|(link, _)| link).collect()
}

/// A link the walk did not follow: from the IFD at `parent` in the tree,
/// through `tag`, to `offset`, for a `kind` of cause.
fn skip(parent: usize, tag: Option<u16>, offset: Option<u64>, kind: ErrorKind) -> Skipped {
    Skipped {
        parent,
        tag,
        offset,
        kind,
    }
}

/// The tag of each kind of link, `None` for a next-IFD pointer.
fn tag_of(link: Pointer) -> Option<u16> {
    match link {
        Pointer::SubIfds => Some(SUB_IFDS),
        Pointer::Exif => Some(EXIF_IFD),
        Pointer::Next => None,
    }
}

fn assert_error<T>(result: Result<T>, kind: ErrorKind, offset: u64) {
    let Err(err) = result else {
        panic!("the walk should fail");
    };
    assert_eq!(err.kind(), kind, "{err:?}");
    assert_eq!(err.offset(), Some(offset), "{err:?}");
}

/// Walks the file `built` as a file's own structure, of either form.
fn walked_file(built: &Built) -> Result<(Source<Cursor<Vec<u8>>>, Tree)> {
    let mut src = open(&built.bytes);
    let tree = walk_file(&mut src, &Limits::default())?;
    assert_bounded(&tree, &Limits::default());
    Ok((src, tree))
}

/// A file with an IFD of each kind of link, whose ids count from 0 in the order
/// of the tree, built on `builder`.
fn every_link(mut builder: TiffBuilder) -> TiffBuilder {
    let ifds: Vec<IfdId> = (0..8).map(|id| ifd(&mut builder, id)).collect();
    let &[ifd0, a, below_a, b, exif, ifd1, interop, gps] = &ifds[..] else {
        unreachable!("eight IFDs");
    };
    builder
        .subifds(ifd0, &[a, b])
        .subifds(a, &[below_a])
        .exif(ifd0, exif)
        .next(ifd0, Some(ifd1))
        .interop(exif, interop)
        .gps(ifd0, gps);
    builder
}

#[test]
fn a_file_of_the_64_bit_form_gives_the_tree_that_one_of_the_32_bit_form_does() {
    for order in ORDERS {
        let (mut src, small) = walked_file(&every_link(TiffBuilder::new(order)).build()).unwrap();
        assert_eq!(small.form(), Form::Bits32);
        assert_eq!(ids(&mut src, &small), (0..8).collect::<Vec<_>>());

        let built = every_link(TiffBuilder::big(order)).build();
        let (mut src, tree) = walked_file(&built).unwrap();
        assert_eq!(tree.form(), Form::Bits64);
        assert_eq!(links(&tree), links(&small), "{order:?}");
        assert_eq!(ids(&mut src, &tree), ids(&mut open(&built.bytes), &tree));
        assert_eq!(ids(&mut src, &tree), (0..8).collect::<Vec<_>>());
        assert_eq!(tree.skipped(), [], "{order:?}");
        assert!(tree.interop().is_some() && tree.gps().is_some());

        // Only a file's own structure has the form.
        let len = built.bytes.len() as u64;
        let err = walk(
            &mut open(&built.bytes),
            &Block::file(len),
            &Limits::default(),
        );
        assert_eq!(err.unwrap_err().kind(), ErrorKind::UnknownFormat);
    }
}

#[test]
fn the_64_bit_form_takes_links_of_32_bits_too() {
    for order in ORDERS {
        let mut builder = TiffBuilder::big(order);
        let ifd0 = ifd(&mut builder, 0);
        let (sub, exif) = (ifd(&mut builder, 1), ifd(&mut builder, 2));
        let built = builder.build();
        // The IFDs stay where they are: a pointer takes an entry either way.
        let places = |builder: &TiffBuilder| {
            let built = builder.build();
            [sub, exif].map(|ifd| u32::try_from(built.ifd_offset(ifd)).unwrap())
        };
        builder.subifds(ifd0, &[sub]).exif(ifd0, exif);
        let [sub_at, exif_at] = places(&builder);
        builder.remove(ifd0, SUB_IFDS).remove(ifd0, EXIF_IFD);
        builder.long(ifd0, SUB_IFDS, &[sub_at]).raw(
            ifd0,
            EXIF_IFD,
            IFD,
            1,
            RawValue::Inline(order.u32(exif_at)),
        );
        drop(built);
        let (mut src, tree) = walked_file(&builder.build()).unwrap();
        assert_eq!(ids(&mut src, &tree), [0, 1, 2], "{order:?}");
    }
}

#[test]
fn no_ifd_starts_in_the_16_bytes_of_a_64_bit_header() {
    for order in ORDERS {
        for offset in [0, 8, 15] {
            let mut builder = TiffBuilder::big(order);
            ifd(&mut builder, 0);
            builder.ifd0_offset8(offset);
            assert_error(walked_file(&builder.build()), ErrorKind::Malformed, offset);
        }
        // A link there is listed, as is one past the largest offset of the file.
        let mut builder = TiffBuilder::big(order);
        let ifd0 = ifd(&mut builder, 0);
        builder
            .long8(ifd0, SUB_IFDS, &[8, u64::MAX, 1 << 32])
            .next_raw8(ifd0, 15);
        let (_, tree) = walked_file(&builder.build()).unwrap();
        assert_eq!(
            tree.skipped(),
            [
                skip(0, Some(SUB_IFDS), Some(8), ErrorKind::Malformed),
                skip(0, Some(SUB_IFDS), Some(u64::MAX), ErrorKind::Malformed),
                skip(0, Some(SUB_IFDS), Some(1 << 32), ErrorKind::Malformed),
                skip(0, None, Some(15), ErrorKind::Malformed),
            ],
            "{order:?}"
        );
    }
}

#[test]
fn ifd0_its_subifds_and_its_exif_ifd() {
    for order in ORDERS {
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let (a, b, exif) = (
            ifd(&mut builder, 1),
            ifd(&mut builder, 2),
            ifd(&mut builder, 3),
        );
        builder.subifds(ifd0, &[a, b]).exif(ifd0, exif);
        let built = builder.build();
        let (mut src, tree) = walked(&built);

        assert_eq!(tree.len(), 4);
        let len = u64::try_from(built.bytes.len()).unwrap();
        assert_eq!(tree.ifd0().block(), &Block::file(len));
        assert_eq!(ids(&mut src, &tree), [0, 1, 2, 3]);
        assert_eq!(
            links(&tree),
            [
                Link::Ifd0,
                Link::Sub {
                    parent: 0,
                    index: 0
                },
                Link::Sub {
                    parent: 0,
                    index: 1
                },
                Link::Exif,
            ]
        );
        assert_eq!(tree.ifd0().offset(), built.ifd_offset(ifd0));
        assert_eq!(tree.exif().unwrap().offset(), built.ifd_offset(exif));
        let (link, second) = tree.get(2).unwrap();
        assert_eq!(
            link,
            Link::Sub {
                parent: 0,
                index: 1
            }
        );
        assert_eq!(second.offset(), built.ifd_offset(b));
        // A SubIFD's entries are read through the tree like any IFD's.
        assert_eq!(second.u32(&mut src, ID).unwrap(), Some(2));
        assert!(tree.get(4).is_none());
    }
}

#[test]
fn a_file_without_exif_ifd_has_none() {
    let mut builder = TiffBuilder::new(Order::Little);
    let ifd0 = ifd(&mut builder, 0);
    let a = ifd(&mut builder, 1);
    builder.subifds(ifd0, &[a]);
    let (_, tree) = walked(&builder.build());
    assert_eq!(tree.len(), 2);
    assert!(tree.exif().is_none());
    assert!(tree.gps().is_none());
    assert!(tree.interop().is_none());
}

#[test]
fn an_exif_ifd_without_an_interoperability_ifd_has_none() {
    let mut builder = TiffBuilder::new(Order::Little);
    let ifd0 = ifd(&mut builder, 0);
    let exif = ifd(&mut builder, 1);
    builder.exif(ifd0, exif);
    let (_, tree) = walked(&builder.build());
    assert_eq!(links(&tree), [Link::Ifd0, Link::Exif]);
    assert!(tree.exif().is_some());
    assert!(tree.interop().is_none());
}

#[test]
fn subifds_of_type_ifd_are_followed() {
    for order in ORDERS {
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let a = ifd(&mut builder, 1);
        // Type 13, IFD (TIFF Technical Note 1), inline. The child's
        // offset is known before the build: IFD0 at 8 holds two entries.
        builder.raw(ifd0, SUB_IFDS, 13, 1, RawValue::Inline(order.u32(8 + 30)));
        let built = builder.build();
        assert_eq!(built.ifd_offset(a), 8 + 30);
        let (mut src, tree) = walked(&built);
        assert_eq!(ids(&mut src, &tree), [0, 1]);
    }
}

#[test]
fn the_chain_is_followed() {
    for order in ORDERS {
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let (ifd1, ifd2, sub) = (
            ifd(&mut builder, 1),
            ifd(&mut builder, 2),
            ifd(&mut builder, 3),
        );
        builder.next(ifd0, Some(ifd1)).next(ifd1, Some(ifd2));
        builder.subifds(ifd1, &[sub]);
        let built = builder.build();
        let (mut src, tree) = walked(&built);

        assert_eq!(ids(&mut src, &tree), [0, 1, 3, 2]);
        assert_eq!(
            links(&tree),
            [
                Link::Ifd0,
                Link::Chain(1),
                Link::Sub {
                    parent: 1,
                    index: 0
                },
                Link::Chain(2),
            ]
        );
    }
}

#[test]
fn the_order_is_depth_first_then_exif_then_the_chain() {
    let mut builder = TiffBuilder::new(Order::Little);
    let ifd0 = ifd(&mut builder, 0);
    let [a, b, c, exif, ifd1, d] = [1, 2, 3, 4, 5, 6].map(|id| ifd(&mut builder, id));
    builder
        .subifds(ifd0, &[a, b])
        .subifds(a, &[c])
        .exif(ifd0, exif);
    builder.next(ifd0, Some(ifd1)).subifds(ifd1, &[d]);
    let (mut src, tree) = walked(&builder.build());

    // IFD0, a, a's c, b, the Exif IFD, IFD1, IFD1's d.
    assert_eq!(ids(&mut src, &tree), [0, 1, 3, 2, 4, 5, 6]);
    let sub = |parent, index| Link::Sub { parent, index };
    assert_eq!(
        links(&tree),
        [
            Link::Ifd0,
            sub(0, 0),
            sub(1, 0),
            sub(0, 1),
            Link::Exif,
            Link::Chain(1),
            sub(5, 0),
        ]
    );
}

#[test]
fn an_ifd_that_points_to_itself_is_walked_once() {
    for order in ORDERS {
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        builder.next(ifd0, Some(ifd0));
        let (_, tree) = walked(&builder.build());
        assert_eq!(links(&tree), [Link::Ifd0]);

        // IFD0 → IFD1 → IFD0.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let ifd1 = ifd(&mut builder, 1);
        builder.next(ifd0, Some(ifd1)).next(ifd1, Some(ifd0));
        let (mut src, tree) = walked(&builder.build());
        assert_eq!(ids(&mut src, &tree), [0, 1]);
    }
}

#[test]
fn a_subifd_cycle_is_walked_once() {
    for order in ORDERS {
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let (a, b) = (ifd(&mut builder, 1), ifd(&mut builder, 2));
        builder
            .subifds(ifd0, &[a])
            .subifds(a, &[b])
            .subifds(b, &[a, ifd0]);
        let (mut src, tree) = walked(&builder.build());
        assert_eq!(ids(&mut src, &tree), [0, 1, 2]);
        assert_eq!(tree.skipped(), []);
    }
}

#[test]
fn an_ifd_found_twice_keeps_its_first_link() {
    for order in ORDERS {
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let a = ifd(&mut builder, 1);
        builder
            .subifds(ifd0, &[a, a])
            .exif(ifd0, a)
            .next(ifd0, Some(a));
        let (mut src, tree) = walked(&builder.build());
        assert_eq!(ids(&mut src, &tree), [0, 1]);
        assert_eq!(
            tree.get(1).unwrap().0,
            Link::Sub {
                parent: 0,
                index: 0
            }
        );
        assert!(tree.exif().is_none(), "found first as a SubIFD");
        // The other three links lead to an IFD of the tree: none is
        // listed.
        assert_eq!(tree.skipped(), []);
    }
}

#[test]
fn the_chain_goes_on_through_an_ifd_found_through_another_link() {
    for order in ORDERS {
        for link in [Pointer::Exif, Pointer::SubIfds] {
            // IFD0 → X → Y along the chain, where IFD0 also links to X
            // as its Exif IFD or as a SubIFD, which the walk follows
            // first.
            let mut builder = TiffBuilder::new(order);
            let ifd0 = ifd(&mut builder, 0);
            let (x, y) = (ifd(&mut builder, 1), ifd(&mut builder, 2));
            match link {
                Pointer::Exif => builder.exif(ifd0, x),
                _ => builder.subifds(ifd0, &[x]),
            };
            builder.next(ifd0, Some(x)).next(x, Some(y));
            let (mut src, tree) = walked(&builder.build());

            // X keeps its first link, and still takes step 1 of the
            // chain: Y is IFD2.
            let first = match link {
                Pointer::Exif => Link::Exif,
                _ => Link::Sub {
                    parent: 0,
                    index: 0,
                },
            };
            assert_eq!(ids(&mut src, &tree), [0, 1, 2], "{link:?}");
            assert_eq!(
                links(&tree),
                [Link::Ifd0, first, Link::Chain(2)],
                "{link:?}"
            );
        }
    }
}

#[test]
fn a_chain_through_ifds_found_before_still_ends_on_a_loop() {
    for order in ORDERS {
        // X, IFD0's Exif IFD, points to itself, and SubIFDs A and B
        // point to each other; the chain runs from IFD0 into X, then
        // into A.
        for start in [1, 2] {
            let mut builder = TiffBuilder::new(order);
            let ifd0 = ifd(&mut builder, 0);
            let [x, a, b] = [1, 2, 3].map(|id| ifd(&mut builder, id));
            builder.exif(ifd0, x).subifds(ifd0, &[a, b]);
            builder.next(x, Some(x)).next(a, Some(b)).next(b, Some(a));
            builder.next(ifd0, Some(if start == 1 { x } else { a }));
            let (mut src, tree) = walked(&builder.build());
            assert_eq!(ids(&mut src, &tree), [0, 2, 3, 1], "from {start}");
        }

        // IFD0 → X → IFD0, X being IFD0's Exif IFD.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let x = ifd(&mut builder, 1);
        builder
            .exif(ifd0, x)
            .next(ifd0, Some(x))
            .next(x, Some(ifd0));
        let (mut src, tree) = walked(&builder.build());
        assert_eq!(ids(&mut src, &tree), [0, 1]);
    }
}

#[test]
fn links_inside_the_header_are_listed_not_tried() {
    for order in ORDERS {
        // A SubIFD at 0 and an Exif IFD at 4 in one file.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        builder.subifds_raw(ifd0, &[0]).long(ifd0, EXIF_IFD, &[4]);
        let built = builder.build();
        let (_, tree) = try_walk(&built.bytes, &Limits::default().with_max_ifds(3)).unwrap();
        assert_eq!(links(&tree), [Link::Ifd0], "{order:?}");
        let malformed = ErrorKind::Malformed;
        assert_eq!(
            tree.skipped(),
            [
                skip(0, Some(SUB_IFDS), Some(0), malformed),
                skip(0, Some(EXIF_IFD), Some(4), malformed),
            ],
            "{order:?}"
        );

        // Then each kind of link alone at offsets inside the header.
        for link in [Pointer::SubIfds, Pointer::Exif, Pointer::Next] {
            for at in [0, 1, 4, 7] {
                if matches!(link, Pointer::Next) && at == 0 {
                    // 0 is no next IFD, not a link.
                    continue;
                }
                let mut builder = TiffBuilder::new(order);
                let ifd0 = ifd(&mut builder, 0);
                match link {
                    Pointer::SubIfds => builder.subifds_raw(ifd0, &[at]),
                    Pointer::Exif => builder.long(ifd0, EXIF_IFD, &[at]),
                    Pointer::Next => builder.next_raw(ifd0, at),
                };
                let built = builder.build();
                let what = format!("{link:?} at {at} ({order:?})");
                // The link is not tried, but it is listed and counted:
                // a cap of IFD0 alone fails at the position it leads
                // to.
                let (_, tree) = try_walk(&built.bytes, &Limits::default().with_max_ifds(2))
                    .unwrap_or_else(|err| panic!("{what}: {err:?}"));
                assert_eq!(links(&tree), [Link::Ifd0], "{what}");
                let expected = skip(0, tag_of(link), Some(u64::from(at)), malformed);
                assert_eq!(tree.skipped(), [expected], "{what}");
                assert_error(
                    try_walk(&built.bytes, &Limits::default().with_max_ifds(1)),
                    ErrorKind::LimitExceeded,
                    u64::from(at),
                );
            }
        }
    }
}

#[test]
fn links_to_one_header_position_are_listed_once() {
    for order in ORDERS {
        // 300 SubIFD offsets to byte 4 of the header, then one to byte
        // 6: two positions, two links listed, and the file opens.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let mut offsets = vec![4; 300];
        offsets.push(6);
        builder.subifds_raw(ifd0, &offsets);
        let built = builder.build();
        let (_, tree) = try_walk(&built.bytes, &Limits::default().with_max_ifds(3)).unwrap();
        let malformed = ErrorKind::Malformed;
        assert_eq!(
            tree.skipped(),
            [
                skip(0, Some(SUB_IFDS), Some(4), malformed),
                skip(0, Some(SUB_IFDS), Some(6), malformed),
            ],
            "{order:?}"
        );
        // Each position counts once: IFD0 and the two fit 3, not 2.
        assert_error(
            try_walk(&built.bytes, &Limits::default().with_max_ifds(2)),
            ErrorKind::LimitExceeded,
            6,
        );
    }
}

#[test]
fn many_links_at_the_depth_cap_cross_the_total_cap() {
    for order in ORDERS {
        // IFD0, at the cap of 0, links to 300 positions past its table,
        // none tried: more links than the default cap of 256 allows.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let offsets: Vec<u32> = (0..300).map(|i| 4096 + 16 * i).collect();
        builder.subifds_raw(ifd0, &offsets);
        let built = builder.build();
        let depth = Limits::default().with_max_ifd_depth(0);
        assert_error(
            try_walk(&built.bytes, &depth),
            ErrorKind::LimitExceeded,
            4096 + 16 * 255,
        );
        // IFD0 and 300 links fit a cap of 301, which lists them all.
        let (_, tree) = try_walk(&built.bytes, &depth.with_max_ifds(301)).unwrap();
        assert_eq!(tree.skipped().len(), 300, "{order:?}");
    }
}

#[test]
fn a_position_the_depth_cap_stopped_and_another_link_reached_is_not_listed() {
    for order in ORDERS {
        // IFD0, at the cap of 0, has SubIFDs X, X and the header's byte
        // 4; its Exif IFD is X too, tried after the SubIFDs.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let x = ifd(&mut builder, 1);
        builder.exif(ifd0, x);
        let mut probe = builder.clone();
        probe.subifds_raw(ifd0, &[0, 0, 4]);
        let x_at = probe.build().ifd_offset(x);
        let x_link = u32::try_from(x_at).unwrap();
        builder.subifds_raw(ifd0, &[x_link, x_link, 4]);
        let built = builder.build();
        assert_eq!(built.ifd_offset(x), x_at);
        let depth = Limits::default().with_max_ifd_depth(0);
        let (mut src, tree) = try_walk(&built.bytes, &depth).unwrap();
        assert_eq!(ids(&mut src, &tree), [0, 1], "{order:?}");
        assert_eq!(links(&tree), [Link::Ifd0, Link::Exif], "{order:?}");
        // X is in the tree, as the Exif IFD: only the header's byte is
        // listed, and as damage, which a larger depth would not lift.
        assert_eq!(
            tree.skipped(),
            [skip(0, Some(SUB_IFDS), Some(4), ErrorKind::Malformed)],
            "{order:?}"
        );

        // The Exif IFD tag leads to bytes the cap listed, which are no
        // IFD: tried, refused, and still listed once, at its first link.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        builder.blob_at(1024, &[0xFF; 32]);
        builder
            .subifds_raw(ifd0, &[1024])
            .long(ifd0, EXIF_IFD, &[1024]);
        let (_, tree) = try_walk(&builder.build().bytes, &depth).unwrap();
        assert_eq!(
            tree.skipped(),
            [skip(
                0,
                Some(SUB_IFDS),
                Some(1024),
                ErrorKind::LimitExceeded
            )],
            "{order:?}"
        );

        // X counts once, listed or in the tree: IFD0 and the Exif IFD
        // fit a cap of 2.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let x = ifd(&mut builder, 1);
        builder.subifds(ifd0, &[x]).exif(ifd0, x);
        let (_, tree) = try_walk(&builder.build().bytes, &depth.with_max_ifds(2)).unwrap();
        assert_eq!(links(&tree), [Link::Ifd0, Link::Exif], "{order:?}");
        assert_eq!(tree.skipped(), [], "{order:?}");

        // With no Exif IFD to reach it, X is listed once, for the cap.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let x = ifd(&mut builder, 1);
        builder.subifds(ifd0, &[x, x]);
        let built = builder.build();
        let (_, tree) = try_walk(&built.bytes, &depth).unwrap();
        let x_at = Some(built.ifd_offset(x));
        assert_eq!(
            tree.skipped(),
            [skip(0, Some(SUB_IFDS), x_at, ErrorKind::LimitExceeded)],
            "{order:?}"
        );
    }
}

/// A file whose IFD0 has one SubIFD, which has one, and so on: IFD `n`
/// lies at depth `n` and has id `n`, down to depth `depth`; IFD0 also
/// chains to an IFD1 (id 100) with SubIFDs as deep. With it, the IFDs
/// under IFD0 and under IFD1, by depth.
fn nested(depth: u16) -> (Built, [Vec<IfdId>; 2]) {
    let mut builder = TiffBuilder::new(Order::Big);
    let ifd0 = ifd(&mut builder, 0);
    let ifd1 = ifd(&mut builder, 100);
    builder.next(ifd0, Some(ifd1));
    let mut ids = [vec![ifd0], vec![ifd1]];
    for (list, first) in ids.iter_mut().zip([0, 100]) {
        for n in 1..=depth {
            let child = ifd(&mut builder, first + n);
            builder.subifds(*list.last().unwrap(), &[child]);
            list.push(child);
        }
    }
    (builder.build(), ids)
}

#[test]
fn the_subifds_at_the_depth_cap_are_listed() {
    let (built, [under0, under1]) = nested(7);
    let at = |id: IfdId| Some(built.ifd_offset(id));
    let sub = Some(SUB_IFDS);
    for (cap, expected) in [
        // IFD0 and IFD1, at depth 0, lie at the cap.
        (
            0,
            vec![
                skip(0, sub, at(under0[1]), ErrorKind::LimitExceeded),
                skip(1, sub, at(under1[1]), ErrorKind::LimitExceeded),
            ],
        ),
        // IFD0 to its depth-5 SubIFD at positions 0 to 5 of the tree,
        // then IFD1 and its five.
        (
            5,
            vec![
                skip(5, sub, at(under0[6]), ErrorKind::LimitExceeded),
                skip(11, sub, at(under1[6]), ErrorKind::LimitExceeded),
            ],
        ),
        (7, vec![]),
    ] {
        let limits = Limits::default().with_max_ifd_depth(cap);
        let (_, tree) = try_walk(&built.bytes, &limits).unwrap();
        assert_eq!(tree.skipped(), expected, "cap {cap}");
    }
}

#[test]
fn a_subifd_at_the_depth_cap_tried_before_is_not_listed() {
    for order in ORDERS {
        // IFD0's SubIFD a lies at the cap of 1, and has SubIFDs IFD0,
        // tried before, and b, which is listed.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let (a, b) = (ifd(&mut builder, 1), ifd(&mut builder, 2));
        builder.subifds(ifd0, &[a]).subifds(a, &[ifd0, b]);
        let built = builder.build();
        let limits = Limits::default().with_max_ifd_depth(1);
        let (mut src, tree) = try_walk(&built.bytes, &limits).unwrap();
        assert_eq!(ids(&mut src, &tree), [0, 1], "{order:?}");
        let b_at = Some(built.ifd_offset(b));
        assert_eq!(
            tree.skipped(),
            [skip(1, Some(SUB_IFDS), b_at, ErrorKind::LimitExceeded)],
            "{order:?}"
        );
        // Each one listed counts: a cap of IFD0, a and b's link fits,
        // one less fails at b.
        let limits = limits.with_max_ifds(3);
        try_walk(&built.bytes, &limits).unwrap();
        assert_error(
            try_walk(&built.bytes, &limits.with_max_ifds(2)),
            ErrorKind::LimitExceeded,
            built.ifd_offset(b),
        );
    }
}

#[test]
fn subifds_nest_down_to_the_depth_cap() {
    let (built, _) = nested(7);
    for (cap, expected) in [
        (5, vec![0, 1, 2, 3, 4, 5, 100, 101, 102, 103, 104, 105]),
        (1, vec![0, 1, 100, 101]),
        (0, vec![0, 100]),
        (
            7,
            vec![
                0, 1, 2, 3, 4, 5, 6, 7, 100, 101, 102, 103, 104, 105, 106, 107,
            ],
        ),
    ] {
        let limits = Limits::default().with_max_ifd_depth(cap);
        let (mut src, tree) = try_walk(&built.bytes, &limits).unwrap();
        assert_eq!(ids(&mut src, &tree), expected, "cap {cap}");
    }
    let (mut src, tree) = walked(&built);
    assert_eq!(tree.len(), 12, "the default cap is 5");
    assert_eq!(ids(&mut src, &tree)[5], 5);
}

#[test]
fn the_total_number_of_ifds_is_capped() {
    for order in ORDERS {
        // Ten IFDs: IFD0, four SubIFDs, the Exif IFD, IFD1, two SubIFDs
        // and IFD2.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let subs = [1, 2, 3, 4].map(|id| ifd(&mut builder, id));
        let exif = ifd(&mut builder, 5);
        let ifd1 = ifd(&mut builder, 6);
        let subs1 = [7, 8].map(|id| ifd(&mut builder, id));
        let ifd2 = ifd(&mut builder, 9);
        builder.subifds(ifd0, &subs).exif(ifd0, exif);
        builder.next(ifd0, Some(ifd1)).subifds(ifd1, &subs1);
        builder.next(ifd1, Some(ifd2));
        let built = builder.build();

        let (mut src, tree) = try_walk(&built.bytes, &Limits::default().with_max_ifds(10)).unwrap();
        assert_eq!(ids(&mut src, &tree), [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert_error(
            try_walk(&built.bytes, &Limits::default().with_max_ifds(9)),
            ErrorKind::LimitExceeded,
            built.ifd_offset(ifd2),
        );
        assert_error(
            try_walk(&built.bytes, &Limits::default().with_max_ifds(0)),
            ErrorKind::LimitExceeded,
            built.ifd_offset(ifd0),
        );
    }
}

#[test]
fn the_ifds_and_the_links_listed_never_pass_the_total_cap() {
    for order in ORDERS {
        // Each kind of link the walk lists: into the header, past the
        // file, at bytes that are not an IFD, at a SubIFD with an entry
        // of unknown type, from a chain IFD, and at the depth cap.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let [a, b, bad, ifd1] = [1, 2, 3, 4].map(|id| ifd(&mut builder, id));
        builder.raw(bad, 0x0101, 99, 1, RawValue::Inline([0; 4]));
        builder.blob_at(1024, &[0xFF; 32]);
        builder
            .subifds(ifd0, &[a, bad])
            .subifds(a, &[b])
            .long(ifd0, EXIF_IFD, &[4])
            .long(ifd0, GPS_IFD, &[1024])
            .next(ifd0, Some(ifd1))
            .next_raw(ifd1, 0xFFFF_0000);
        let built = builder.build();
        let depth = Limits::default().with_max_ifd_depth(1);
        let (_, tree) = try_walk(&built.bytes, &depth).unwrap();
        // IFD0, a, IFD1; the SubIFDs of a at the cap, bad, the Exif IFD
        // link, IFD1's next IFD, the GPS IFD link.
        assert_eq!(tree.len(), 3, "{order:?}");
        assert_eq!(tree.skipped().len(), 5, "{order:?}");
        for cap in 0..=8 {
            // Every walk of the tests checks the bound.
            match try_walk(&built.bytes, &depth.with_max_ifds(cap)) {
                Ok(_) => assert!(cap >= 8, "cap {cap} ({order:?})"),
                Err(err) => {
                    assert_eq!(err.kind(), ErrorKind::LimitExceeded, "cap {cap}");
                    assert!(cap < 8, "cap {cap} ({order:?})");
                }
            }
        }
    }
}

#[test]
fn attempts_count_towards_the_total_cap() {
    for order in ORDERS {
        // Three SubIFD pointers into bytes that are not IFDs: their
        // count, 0xFFFF, is over the entry cap.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        builder.blob_at(1024, &[0xFF; 64]);
        builder.subifds_raw(ifd0, &[1024, 1040, 1056]);
        let built = builder.build();

        let (_, tree) = try_walk(&built.bytes, &Limits::default().with_max_ifds(4)).unwrap();
        assert_eq!(links(&tree), [Link::Ifd0]);
        // Each counts 0xFFFF entries, over the cap on one IFD's.
        let listed = [1024, 1040, 1056]
            .map(|at| skip(0, Some(SUB_IFDS), Some(at), ErrorKind::LimitExceeded));
        assert_eq!(tree.skipped(), listed, "{order:?}");
        assert_error(
            try_walk(&built.bytes, &Limits::default().with_max_ifds(3)),
            ErrorKind::LimitExceeded,
            1056,
        );
    }
}

#[test]
fn a_subifd_pointer_into_pixel_data_is_not_followed() {
    for order in ORDERS {
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        // The start of a JPEG, as the DSLR-A100's raw-data pointer might
        // find; read as an IFD, its count is far over the entry cap.
        builder.blob_at(
            1024,
            &[
                0xFF, 0xD8, 0xFF, 0xE1, 0x12, 0x34, b'E', b'x', b'i', b'f', 0, 0,
            ],
        );
        // Bytes whose count, 2, is fine but whose entries are noise, with
        // field types no TIFF defines: the A100's own target reads so.
        #[rustfmt::skip]
            let noise = [
                0xE5, 0xC2, 0x52, 0xEC, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08,
                0x91, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9A, 0x9B, 0x9C,
                0, 0, 0, 0,
            ];
        builder.blob_at(2048, &[&order.u16(2)[..], &noise].concat());
        builder.subifds_raw(ifd0, &[1024, 2048]);
        let built = builder.build();
        let (_, tree) = walked(&built);
        assert_eq!(links(&tree), [Link::Ifd0]);
        // The JPEG's count is over the cap on one IFD's entries; the
        // noise holds entries of unknown types.
        assert_eq!(
            tree.skipped(),
            [
                skip(0, Some(SUB_IFDS), Some(1024), ErrorKind::LimitExceeded),
                skip(0, Some(SUB_IFDS), Some(2048), ErrorKind::Malformed),
            ],
            "{order:?}"
        );
    }
}

#[test]
fn a_subifd_must_have_no_invalid_entries() {
    for order in ORDERS {
        // A child with an entry of unknown type, one whose value lies
        // past the end of the file, and a sound one.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let (unknown, outside, sound) = (
            ifd(&mut builder, 1),
            ifd(&mut builder, 2),
            ifd(&mut builder, 3),
        );
        builder.raw(unknown, 0x0101, 99, 1, RawValue::Inline([0; 4]));
        builder.raw(outside, 0x0101, LONG, 2, RawValue::Offset(u32::MAX - 4));
        builder.short(sound, 0x0101, &[1]);
        builder.subifds(ifd0, &[unknown, outside, sound]);
        let built = builder.build();
        let (mut src, tree) = walked(&built);
        assert_eq!(ids(&mut src, &tree), [0, 3]);
        let left_out = |id| {
            skip(
                0,
                Some(SUB_IFDS),
                Some(built.ifd_offset(id)),
                ErrorKind::Malformed,
            )
        };
        assert_eq!(tree.skipped(), [left_out(unknown), left_out(outside)]);
        assert_eq!(
            tree.get(1).unwrap().0,
            Link::Sub {
                parent: 0,
                index: 2
            }
        );

        // The rule is for SubIFDs only: the same IFDs along the chain
        // and as the Exif IFD are kept.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let (ifd1, exif) = (ifd(&mut builder, 1), ifd(&mut builder, 2));
        builder.raw(ifd1, 0x0101, 99, 1, RawValue::Inline([0; 4]));
        builder.raw(exif, 0x0101, 99, 1, RawValue::Inline([0; 4]));
        builder.next(ifd0, Some(ifd1)).exif(ifd0, exif);
        let (mut src, tree) = walked(&builder.build());
        assert_eq!(ids(&mut src, &tree), [0, 2, 1]);
        assert_eq!(tree.skipped(), []);
    }
}

#[test]
fn a_rejected_subifd_does_not_feed_the_chain() {
    for order in ORDERS {
        // X has an entry of unknown type: as a SubIFD it is left out, and
        // a chain that reaches it ends there, not on a pointer read
        // inside something the walk judged not to be an IFD.
        let build = |as_subifd: bool| {
            let mut builder = TiffBuilder::new(order);
            let ifd0 = ifd(&mut builder, 0);
            let (x, y) = (ifd(&mut builder, 1), ifd(&mut builder, 2));
            builder.raw(x, 0x0101, 99, 1, RawValue::Inline([0; 4]));
            if as_subifd {
                builder.subifds(ifd0, &[x]);
            }
            builder.next(ifd0, Some(x)).next(x, Some(y));
            (builder.build(), x)
        };

        let (built, x) = build(true);
        let (mut src, tree) = walked(&built);
        assert_eq!(ids(&mut src, &tree), [0], "{order:?}");
        assert_eq!(links(&tree), [Link::Ifd0], "{order:?}");
        // Listed once, as a SubIFD: the chain reaches a position tried
        // before.
        let x_at = Some(built.ifd_offset(x));
        assert_eq!(
            tree.skipped(),
            [skip(0, Some(SUB_IFDS), x_at, ErrorKind::Malformed)],
            "{order:?}"
        );

        // The control: chain IFDs may carry invalid entries.
        let (mut src, tree) = walked(&build(false).0);
        assert_eq!(ids(&mut src, &tree), [0, 1, 2], "{order:?}");
        assert_eq!(
            links(&tree),
            [Link::Ifd0, Link::Chain(1), Link::Chain(2)],
            "{order:?}"
        );
    }
}

#[test]
fn a_broken_chain_ifd_ends_the_chain() {
    for order in ORDERS {
        for broken in [0xFFFF_0000, 1024] {
            // IFD0, with a SubIFD, → IFD1 → something that is not an IFD.
            let mut builder = TiffBuilder::new(order);
            let ifd0 = ifd(&mut builder, 0);
            let (sub, ifd1) = (ifd(&mut builder, 1), ifd(&mut builder, 2));
            builder.subifds(ifd0, &[sub]).next(ifd0, Some(ifd1));
            builder.next_raw(ifd1, broken);
            builder.blob_at(1024, &[0xFF; 32]);
            let (mut src, tree) = walked(&builder.build());
            assert_eq!(ids(&mut src, &tree), [0, 1, 2], "next {broken:#X}");
            // Past the end of the file, or 0xFFFF entries, over the cap
            // on one IFD's; held by IFD1, at position 2 of the tree.
            let kind = if broken == 1024 {
                ErrorKind::LimitExceeded
            } else {
                ErrorKind::Malformed
            };
            let expected = skip(2, None, Some(u64::from(broken)), kind);
            assert_eq!(tree.skipped(), [expected], "next {broken:#X} ({order:?})");
        }
    }
}

#[test]
fn an_ifd0_that_cannot_be_read_fails_the_walk() {
    for order in ORDERS {
        let mut builder = TiffBuilder::new(order);
        ifd(&mut builder, 0);
        let len = u32::try_from(builder.build().bytes.len()).unwrap();
        for at in [0, 4, 7, len, len - 1, u32::MAX] {
            builder.ifd0_offset(Some(at));
            assert_error(
                try_walk(&builder.build().bytes, &Limits::default()),
                ErrorKind::Malformed,
                u64::from(at),
            );
        }

        // An IFD0 with no entries, and one with more than the cap.
        let mut builder = TiffBuilder::new(order);
        builder.ifd();
        assert_error(
            try_walk(&builder.build().bytes, &Limits::default()),
            ErrorKind::Malformed,
            8,
        );
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        builder.short(ifd0, 0x0101, &[1]);
        assert_error(
            try_walk(
                &builder.build().bytes,
                &Limits::default().with_max_ifd_entries(1),
            ),
            ErrorKind::LimitExceeded,
            8,
        );
    }
}

#[test]
fn an_exif_ifd_that_cannot_be_read_is_left_out() {
    for order in ORDERS {
        for exif in [0xFFFF_0000, 1024] {
            let mut builder = TiffBuilder::new(order);
            let ifd0 = ifd(&mut builder, 0);
            let sub = ifd(&mut builder, 1);
            builder.subifds(ifd0, &[sub]).long(ifd0, EXIF_IFD, &[exif]);
            builder.blob_at(1024, &[0xFF; 32]);
            let (mut src, tree) = walked(&builder.build());
            assert_eq!(ids(&mut src, &tree), [0, 1], "exif {exif:#X}");
            assert!(tree.exif().is_none());
            let kind = if exif == 1024 {
                ErrorKind::LimitExceeded
            } else {
                ErrorKind::Malformed
            };
            let expected = skip(0, Some(EXIF_IFD), Some(u64::from(exif)), kind);
            assert_eq!(tree.skipped(), [expected], "exif {exif:#X} ({order:?})");
        }
    }
}

#[test]
fn links_the_walk_does_not_follow() {
    for order in ORDERS {
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let [sub, exif, ifd1, interop] = [1, 2, 3, 4].map(|id| ifd(&mut builder, id));
        let [after_sub, exif_sub, after_exif, exif_of_ifd1, exif_of_sub] =
            [10, 11, 12, 13, 14].map(|id| ifd(&mut builder, id));
        let [after_interop, interop_sub, interop_of_interop] =
            [15, 16, 17].map(|id| ifd(&mut builder, id));
        let [interop_of_ifd0, interop_of_sub, interop_of_ifd1] =
            [18, 19, 20].map(|id| ifd(&mut builder, id));
        let gps = ifd(&mut builder, 5);
        let [
            after_gps,
            gps_sub,
            gps_of_gps,
            gps_of_ifd1,
            gps_of_sub,
            gps_of_exif,
        ] = [21, 22, 23, 24, 25, 26].map(|id| ifd(&mut builder, id));
        builder
            .subifds(ifd0, &[sub])
            .exif(ifd0, exif)
            .next(ifd0, Some(ifd1))
            .interop(exif, interop)
            .gps(ifd0, gps);
        // The GPS IFD's next IFD, SubIFDs and own GPS IFD; the GPS IFDs
        // of IFD1, of a SubIFD and of the Exif IFD.
        builder
            .next(gps, Some(after_gps))
            .subifds(gps, &[gps_sub])
            .gps(gps, gps_of_gps);
        builder
            .gps(ifd1, gps_of_ifd1)
            .gps(sub, gps_of_sub)
            .gps(exif, gps_of_exif);
        // A SubIFD's next IFD; the Exif IFD's SubIFDs and next IFD; the
        // Exif IFDs of IFD1 and of a SubIFD.
        builder.next(sub, Some(after_sub));
        builder
            .subifds(exif, &[exif_sub])
            .next(exif, Some(after_exif));
        builder.exif(ifd1, exif_of_ifd1).exif(sub, exif_of_sub);
        // The Interoperability IFD's next IFD, SubIFDs and own
        // Interoperability IFD; the Interoperability IFDs of IFD0, of a
        // SubIFD and of IFD1.
        builder
            .next(interop, Some(after_interop))
            .subifds(interop, &[interop_sub])
            .interop(interop, interop_of_interop);
        builder
            .interop(ifd0, interop_of_ifd0)
            .interop(sub, interop_of_sub)
            .interop(ifd1, interop_of_ifd1);
        let (mut src, tree) = walked(&builder.build());
        assert_eq!(ids(&mut src, &tree), [0, 1, 2, 3, 4, 5]);
    }
}

#[test]
fn the_interoperability_ifd_comes_last() {
    for order in ORDERS {
        // IFD0 with a SubIFD a and its Exif IFD, whose Interoperability
        // IFD is I; IFD1 along the chain, with a SubIFD d.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let [interop, a, exif, ifd1, d] = [5, 1, 2, 3, 4].map(|id| ifd(&mut builder, id));
        builder.subifds(ifd0, &[a]).exif(ifd0, exif);
        builder.next(ifd0, Some(ifd1)).subifds(ifd1, &[d]);
        builder.interop(exif, interop);
        let built = builder.build();
        let (mut src, tree) = walked(&built);

        // I was written first after IFD0, and is still found last.
        assert!(built.ifd_offset(interop) < built.ifd_offset(a));
        assert_eq!(ids(&mut src, &tree), [0, 1, 2, 3, 4, 5], "{order:?}");
        let sub = |parent, index| Link::Sub { parent, index };
        assert_eq!(
            links(&tree),
            [
                Link::Ifd0,
                sub(0, 0),
                Link::Exif,
                Link::Chain(1),
                sub(3, 0),
                Link::Interop,
            ],
            "{order:?}"
        );
        assert_eq!(tree.exif().unwrap().offset(), built.ifd_offset(exif));
        let found = tree.interop().unwrap();
        assert_eq!(found.offset(), built.ifd_offset(interop));
        assert_eq!(found.u32(&mut src, ID).unwrap(), Some(5));
    }
}

#[test]
fn the_gps_ifd_comes_last_after_the_interoperability_ifd() {
    for order in ORDERS {
        // IFD0 with a SubIFD a, its Exif IFD and its GPS IFD G, written
        // first; IFD1 along the chain; the Exif IFD's Interoperability
        // IFD I.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let [gps, a, exif, ifd1, interop] = [5, 1, 2, 3, 4].map(|id| ifd(&mut builder, id));
        builder.subifds(ifd0, &[a]).exif(ifd0, exif).gps(ifd0, gps);
        builder.next(ifd0, Some(ifd1)).interop(exif, interop);
        let built = builder.build();
        let (mut src, tree) = walked(&built);

        assert!(built.ifd_offset(gps) < built.ifd_offset(a));
        assert_eq!(ids(&mut src, &tree), [0, 1, 2, 3, 4, 5], "{order:?}");
        assert_eq!(
            links(&tree),
            [
                Link::Ifd0,
                Link::Sub {
                    parent: 0,
                    index: 0
                },
                Link::Exif,
                Link::Chain(1),
                Link::Interop,
                Link::Gps,
            ],
            "{order:?}"
        );
        let found = tree.gps().expect("the GPS IFD");
        assert_eq!(found.offset(), built.ifd_offset(gps), "{order:?}");
        assert_eq!(tree.interop().unwrap().offset(), built.ifd_offset(interop));
    }
}

#[test]
fn an_ifd_both_the_gps_and_the_interoperability_ifd_is_the_interoperability_ifd() {
    for order in ORDERS {
        // IFD0's GPS IFD tag and the Exif IFD's Interoperability IFD tag
        // lead to one IFD: it is placed as the Interoperability IFD, and
        // the GPS tag finds it there.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let [exif, shared] = [1, 2].map(|id| ifd(&mut builder, id));
        builder
            .exif(ifd0, exif)
            .interop(exif, shared)
            .gps(ifd0, shared);
        let built = builder.build();
        let (_, tree) = walked(&built);
        assert_eq!(
            links(&tree),
            [Link::Ifd0, Link::Exif, Link::Interop],
            "{order:?}"
        );
        let at = built.ifd_offset(shared);
        assert_eq!(tree.interop().unwrap().offset(), at, "{order:?}");
        assert_eq!(tree.gps().unwrap().offset(), at, "{order:?}");
    }
}

#[test]
fn a_gps_ifd_shared_with_a_chain_ifd_stays_in_the_chain() {
    for order in ORDERS {
        // IFD0's next-IFD pointer and its GPS IFD tag both lead to IFD1,
        // which leads on to IFD2: IFD1 stays in the chain, once, and is
        // still the GPS IFD. Its preview, if it held one, is still
        // found there.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let [ifd1, ifd2] = [1, 2].map(|id| ifd(&mut builder, id));
        builder.gps(ifd0, ifd1);
        builder.next(ifd0, Some(ifd1)).next(ifd1, Some(ifd2));
        let built = builder.build();
        let (mut src, tree) = walked(&built);
        assert_eq!(ids(&mut src, &tree), [0, 1, 2], "{order:?}");
        assert_eq!(
            links(&tree),
            [Link::Ifd0, Link::Chain(1), Link::Chain(2)],
            "{order:?}"
        );
        let found = tree.gps().expect("IFD1");
        assert_eq!(found.offset(), built.ifd_offset(ifd1), "{order:?}");
    }
}

#[test]
fn a_gps_ifd_that_cannot_be_read_is_left_out() {
    for order in ORDERS {
        for link in [0xFFFF_0000, 1024, 4] {
            // IFD0 → IFD1; IFD0's GPS IFD tag points past the end of the
            // file, at bytes that are not an IFD, or into the header.
            let mut builder = TiffBuilder::new(order);
            let ifd0 = ifd(&mut builder, 0);
            let ifd1 = ifd(&mut builder, 1);
            builder.next(ifd0, Some(ifd1)).long(ifd0, GPS_IFD, &[link]);
            builder.blob_at(1024, &[0xFF; 32]);
            let (mut src, tree) = walked(&builder.build());
            assert_eq!(ids(&mut src, &tree), [0, 1], "{link:#X} ({order:?})");
            assert!(tree.gps().is_none(), "{link:#X} ({order:?})");
            let kind = if link == 1024 {
                ErrorKind::LimitExceeded
            } else {
                ErrorKind::Malformed
            };
            let expected = skip(0, Some(GPS_IFD), Some(u64::from(link)), kind);
            assert_eq!(tree.skipped(), [expected], "{link:#X} ({order:?})");
        }
    }
}

#[test]
fn an_interoperability_ifd_that_cannot_be_read_is_left_out() {
    for order in ORDERS {
        for link in [0xFFFF_0000, 1024] {
            // IFD0, with its Exif IFD, → IFD1; the Exif IFD's
            // Interoperability IFD tag points past the end of the file,
            // or at bytes that are not an IFD.
            let mut builder = TiffBuilder::new(order);
            let ifd0 = ifd(&mut builder, 0);
            let (exif, ifd1) = (ifd(&mut builder, 1), ifd(&mut builder, 2));
            builder.exif(ifd0, exif).next(ifd0, Some(ifd1));
            builder.long(exif, INTEROP_IFD, &[link]);
            builder.blob_at(1024, &[0xFF; 32]);
            let (mut src, tree) = walked(&builder.build());
            assert_eq!(ids(&mut src, &tree), [0, 1, 2], "{link:#X} ({order:?})");
            assert!(tree.interop().is_none());
            let kind = if link == 1024 {
                ErrorKind::LimitExceeded
            } else {
                ErrorKind::Malformed
            };
            // Held by the Exif IFD, at position 1 of the tree.
            let expected = skip(1, Some(INTEROP_IFD), Some(u64::from(link)), kind);
            assert_eq!(tree.skipped(), [expected], "{link:#X} ({order:?})");
        }
    }
}

#[test]
fn an_interoperability_link_into_the_header_is_listed_not_tried() {
    for order in ORDERS {
        for link in [0, 1, 4, 7] {
            let mut builder = TiffBuilder::new(order);
            let ifd0 = ifd(&mut builder, 0);
            let exif = ifd(&mut builder, 1);
            builder.exif(ifd0, exif).long(exif, INTEROP_IFD, &[link]);
            let bytes = builder.build().bytes;
            let (_, tree) = try_walk(&bytes, &Limits::default().with_max_ifds(3))
                .unwrap_or_else(|err| panic!("{link} ({order:?}): {err:?}"));
            assert_eq!(links(&tree), [Link::Ifd0, Link::Exif], "{link} ({order:?})");
            let at = Some(u64::from(link));
            assert_eq!(
                tree.skipped(),
                [skip(1, Some(INTEROP_IFD), at, ErrorKind::Malformed)],
                "{link} ({order:?})"
            );
            // Listed, so counted: a cap of IFD0 and the Exif IFD alone
            // fails at it.
            assert_error(
                try_walk(&bytes, &Limits::default().with_max_ifds(2)),
                ErrorKind::LimitExceeded,
                u64::from(link),
            );
        }
    }
}

#[test]
fn an_interoperability_ifd_outside_the_bounds_is_left_out() {
    for order in ORDERS {
        // I, the Exif IFD's Interoperability IFD, is the last IFD of the
        // structure and holds one entry; the file goes on past the
        // bounds, so that the bounds, not the file, are what leave I out.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let (exif, interop) = (ifd(&mut builder, 1), ifd(&mut builder, 2));
        builder.exif(ifd0, exif).interop(exif, interop);
        let built = builder.build();
        let interop_at = built.ifd_offset(interop);
        let table_end = interop_at + 2 + 12;
        let len = u64::try_from(built.bytes.len()).unwrap();
        assert_eq!(len, table_end + 4, "I ends the structure");

        for (end, expected, what) in [
            (
                table_end,
                &[0, 1, 2][..],
                "I's entries ending at the bounds",
            ),
            (table_end - 1, &[0, 1], "I's entries one byte past them"),
            (interop_at, &[0, 1], "I wholly past them"),
        ] {
            let (mut src, tree) = try_walk_to(&built, end)
                .unwrap_or_else(|err| panic!("{what} ({order:?}): {err:?}"));
            assert_eq!(ids(&mut src, &tree), expected, "{what} ({order:?})");
        }
    }
}

#[test]
fn an_interoperability_link_to_an_ifd_found_before_is_walked_once() {
    for order in ORDERS {
        // The Exif IFD's Interoperability IFD tag points to the Exif
        // IFD itself, then to IFD0: each stays where it was found, and
        // is the IFD the tag leads to.
        for to_exif in [true, false] {
            let mut builder = TiffBuilder::new(order);
            let ifd0 = ifd(&mut builder, 0);
            let exif = ifd(&mut builder, 1);
            let to = if to_exif { exif } else { ifd0 };
            builder.exif(ifd0, exif).interop(exif, to);
            let built = builder.build();
            let (mut src, tree) = walked(&built);
            assert_eq!(ids(&mut src, &tree), [0, 1], "{to_exif} ({order:?})");
            assert_eq!(
                links(&tree),
                [Link::Ifd0, Link::Exif],
                "{to_exif} ({order:?})"
            );
            let found = tree.interop().expect("the IFD the tag leads to");
            assert_eq!(
                found.offset(),
                built.ifd_offset(to),
                "{to_exif} ({order:?})"
            );
        }
    }
}

#[test]
fn an_ifd_both_ifd1_and_the_interoperability_ifd_stays_ifd1() {
    for order in ORDERS {
        // The Nikon D70's layout: IFD0's next-IFD pointer and the Exif
        // IFD's Interoperability IFD tag both lead to IFD1, which holds
        // the thumbnail. Here IFD1 also leads on to IFD2. IFD1 stays in
        // the chain, once, and is still the Interoperability IFD.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let [exif, ifd1, ifd2] = [1, 2, 3].map(|id| ifd(&mut builder, id));
        builder.exif(ifd0, exif).interop(exif, ifd1);
        builder.next(ifd0, Some(ifd1)).next(ifd1, Some(ifd2));
        let built = builder.build();
        let (mut src, tree) = walked(&built);
        assert_eq!(ids(&mut src, &tree), [0, 1, 2, 3], "{order:?}");
        assert_eq!(
            links(&tree),
            [Link::Ifd0, Link::Exif, Link::Chain(1), Link::Chain(2)],
            "{order:?}"
        );
        assert_eq!(tree.get(2).unwrap().1.offset(), built.ifd_offset(ifd1));
        let found = tree.interop().expect("IFD1, as the D70's");
        assert_eq!(found.offset(), built.ifd_offset(ifd1), "{order:?}");
        assert_eq!(found.u32(&mut src, ID).unwrap(), Some(2), "{order:?}");
    }
}

#[test]
fn an_interoperability_link_to_a_subifd_or_a_chain_ifd_finds_it_there() {
    for order in ORDERS {
        // IFD0 with a SubIFD a and its Exif IFD; IFD1 with a SubIFD d;
        // IFD2. The Exif IFD's Interoperability IFD tag leads to a, IFD1,
        // d and IFD2 in turn, each found before the tag is followed.
        let sub = |parent, index| Link::Sub { parent, index };
        for (target, id) in [(0, 1), (1, 3), (2, 4), (3, 5)] {
            let mut builder = TiffBuilder::new(order);
            let ifd0 = ifd(&mut builder, 0);
            let [a, exif, ifd1, d, ifd2] = [1, 2, 3, 4, 5].map(|id| ifd(&mut builder, id));
            builder.subifds(ifd0, &[a]).exif(ifd0, exif);
            builder.next(ifd0, Some(ifd1)).subifds(ifd1, &[d]);
            builder.next(ifd1, Some(ifd2));
            let to = [a, ifd1, d, ifd2][target];
            builder.interop(exif, to);
            let built = builder.build();
            let (mut src, tree) = walked(&built);

            // Each IFD once, under the link it was found through first.
            let what = format!("to {id} ({order:?})");
            assert_eq!(ids(&mut src, &tree), [0, 1, 2, 3, 4, 5], "{what}");
            assert_eq!(
                links(&tree),
                [
                    Link::Ifd0,
                    sub(0, 0),
                    Link::Exif,
                    Link::Chain(1),
                    sub(3, 0),
                    Link::Chain(2),
                ],
                "{what}"
            );
            let found = tree.interop().expect("the IFD the tag leads to");
            assert_eq!(found.offset(), built.ifd_offset(to), "{what}");
            assert_eq!(found.u32(&mut src, ID).unwrap(), Some(id), "{what}");
        }
    }
}

#[test]
fn an_interoperability_link_to_a_position_left_out_of_the_tree_gives_none() {
    for order in ORDERS {
        // The Exif IFD's Interoperability IFD tag leads to a position
        // the walk tried before and left out of the tree: a SubIFD with
        // an entry of unknown type, and bytes that are not an IFD, tried
        // as a SubIFD and as IFD1.
        for case in [
            "a SubIFD left out",
            "not an IFD as a SubIFD",
            "not an IFD as IFD1",
        ] {
            let mut builder = TiffBuilder::new(order);
            let ifd0 = ifd(&mut builder, 0);
            let exif = ifd(&mut builder, 1);
            builder.exif(ifd0, exif);
            if case == "a SubIFD left out" {
                let x = ifd(&mut builder, 2);
                builder.raw(x, 0x0101, 99, 1, RawValue::Inline([0; 4]));
                builder.subifds(ifd0, &[x]).interop(exif, x);
            } else {
                builder.blob_at(1024, &[0xFF; 32]);
                builder.long(exif, INTEROP_IFD, &[1024]);
                if case == "not an IFD as a SubIFD" {
                    builder.subifds_raw(ifd0, &[1024]);
                } else {
                    builder.next_raw(ifd0, 1024);
                }
            }
            // The cap allows IFD0, the position and the Exif IFD: the
            // tag does not try the position again.
            let limits = Limits::default().with_max_ifds(3);
            let built = builder.build();
            let (_, tree) = try_walk(&built.bytes, &limits)
                .unwrap_or_else(|err| panic!("{case} ({order:?}): {err:?}"));
            assert_eq!(links(&tree), [Link::Ifd0, Link::Exif], "{case} ({order:?})");
            assert!(tree.interop().is_none(), "{case} ({order:?})");
            // Listed once, at the first link that tried it.
            let [first] = tree.skipped() else {
                panic!("{case} ({order:?}): {:?}", tree.skipped());
            };
            let expected = match case {
                "a SubIFD left out" => (Some(SUB_IFDS), ErrorKind::Malformed),
                "not an IFD as a SubIFD" => (Some(SUB_IFDS), ErrorKind::LimitExceeded),
                _ => (None, ErrorKind::LimitExceeded),
            };
            assert_eq!(
                (first.parent, first.tag, first.kind),
                (0, expected.0, expected.1)
            );
        }
    }
}

#[test]
fn only_the_exif_gps_and_interoperability_ifds_hold_no_image() {
    assert!(Link::Exif.holds_no_image());
    assert!(Link::Gps.holds_no_image());
    assert!(Link::Interop.holds_no_image());
    let sub = Link::Sub {
        parent: 0,
        index: 0,
    };
    for link in [Link::Ifd0, Link::Chain(1), sub] {
        assert!(!link.holds_no_image(), "{link:?}");
    }
}

#[test]
fn the_interoperability_ifd_counts_towards_the_total_cap() {
    for order in ORDERS {
        // IFD0, its Exif IFD, IFD1, and the Exif IFD's Interoperability
        // IFD, tried last: four IFDs.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let [exif, ifd1, interop] = [1, 2, 3].map(|id| ifd(&mut builder, id));
        builder.exif(ifd0, exif).next(ifd0, Some(ifd1));
        builder.interop(exif, interop);
        let built = builder.build();
        let bytes = placed(&built);

        let (mut src, tree) = try_walk(&built.bytes, &Limits::default().with_max_ifds(4)).unwrap();
        assert_eq!(ids(&mut src, &tree), [0, 1, 2, 3], "{order:?}");
        assert_error(
            try_walk(&built.bytes, &Limits::default().with_max_ifds(3)),
            ErrorKind::LimitExceeded,
            built.ifd_offset(interop),
        );

        // Inside a file, the error is at the IFD's position in it.
        let (mut src, tree) =
            try_walk_at(&bytes, POS, &Limits::default().with_max_ifds(4)).unwrap();
        assert_eq!(ids(&mut src, &tree), [0, 1, 2, 3], "{order:?}");
        assert_error(
            try_walk_at(&bytes, POS, &Limits::default().with_max_ifds(3)),
            ErrorKind::LimitExceeded,
            POS + built.ifd_offset(interop),
        );
    }
}

#[test]
fn an_interoperability_link_whose_value_is_too_long_to_read_is_not_followed() {
    // Over the 1 MiB that one value may take under the default
    // limits, and inside the file.
    let count = 256 * 1024 + 1;
    let mut builder = TiffBuilder::new(Order::Little);
    let ifd0 = ifd(&mut builder, 0);
    let (exif, ifd1) = (ifd(&mut builder, 1), ifd(&mut builder, 2));
    builder.exif(ifd0, exif).next(ifd0, Some(ifd1));
    builder.raw(exif, INTEROP_IFD, LONG, count, RawValue::Offset(1024));
    builder.pad_to(1024 + 4 * u64::from(count));
    let (mut src, tree) = walked(&builder.build());
    assert_eq!(ids(&mut src, &tree), [0, 1, 2]);
    assert_eq!(tree.exif().unwrap().invalid_entries(), 0);
    assert!(tree.interop().is_none());
    // Refused for its count, unread, so listed with no position.
    assert_eq!(
        tree.skipped(),
        [skip(1, Some(INTEROP_IFD), None, ErrorKind::Malformed)]
    );
}

#[test]
fn an_interoperability_link_inside_a_file_counts_from_its_header() {
    for order in ORDERS {
        // The Exif IFD's Interoperability IFD is I; counted from the
        // start of the file, the link lands on a decoy.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let (exif, interop) = (ifd(&mut builder, 1), ifd(&mut builder, 2));
        builder.exif(ifd0, exif).interop(exif, interop);
        let built = builder.build();
        let mut bytes = placed(&built);
        decoy(&mut bytes, built.ifd_offset(interop), order);
        let (mut src, tree) = try_walk_at(&bytes, POS, &Limits::default()).unwrap();
        assert_eq!(ids(&mut src, &tree), [0, 1, 2], "{order:?}");
        assert_eq!(
            tree.interop().unwrap().offset(),
            POS + built.ifd_offset(interop)
        );

        // The link is 500, where the file holds a decoy; counted from
        // the header, it lands past the end of the file.
        let far = 500;
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let exif = ifd(&mut builder, 1);
        builder.exif(ifd0, exif).long(exif, INTEROP_IFD, &[far]);
        let mut bytes = placed(&builder.build());
        assert!(POS + u64::from(far) > u64::try_from(bytes.len()).unwrap());
        decoy(&mut bytes, u64::from(far), order);
        let (mut src, tree) = try_walk_at(&bytes, POS, &Limits::default()).unwrap();
        assert_eq!(ids(&mut src, &tree), [0, 1], "{order:?}");
    }
}

/// The pointer in IFD0 that leads to another IFD: its SubIFDs tag, its
/// Exif IFD tag or its next-IFD pointer.
#[derive(Clone, Copy, Debug)]
enum Pointer {
    SubIfds,
    Exif,
    Next,
}

/// The bytes of a little-endian file whose IFD0 links to an IFD that
/// lies past the first 64 KiB, at [`FAR_IFD`], through `link`.
fn far_link(link: Pointer) -> Vec<u8> {
    let order = Order::Little;
    let mut inner = TiffBuilder::new(order);
    let far = ifd(&mut inner, 1);
    let inner = inner.build();
    assert_eq!(inner.ifd_offset(far), FAR_IFD - FAR_BLOB);

    let mut builder = TiffBuilder::new(order);
    let ifd0 = ifd(&mut builder, 0);
    let far = u32::try_from(FAR_IFD).unwrap();
    match link {
        Pointer::SubIfds => builder.subifds_raw(ifd0, &[far]),
        Pointer::Exif => builder.long(ifd0, EXIF_IFD, &[far]),
        Pointer::Next => builder.next_raw(ifd0, far),
    };
    builder.blob_at(FAR_BLOB, &inner.bytes);
    builder.build().bytes
}

const FAR_BLOB: u64 = 100_000;
/// Where the far IFD starts: past the first cached block, which holds
/// IFD0, and so past the position from which a [`FailsFar`] fails.
const FAR_IFD: u64 = FAR_BLOB + 8;
const _: () = assert!(FAR_IFD > crate::testing::FAR);

#[test]
fn a_reader_failure_past_ifd0_fails_the_walk() {
    for link in [Pointer::SubIfds, Pointer::Exif, Pointer::Next] {
        let bytes = far_link(link);
        // The far IFD is there, for a reader that does not fail.
        let (mut src, tree) = try_walk(&bytes, &Limits::default()).unwrap();
        assert_eq!(ids(&mut src, &tree), [0, 1], "{link:?}");

        let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
        let block = Block::file(src.len());
        let err = walk(&mut src, &block, &Limits::default()).expect_err("the read fails");
        assert_eq!(err.kind(), ErrorKind::Io, "{link:?}: {err:?}");
    }
}

#[test]
fn a_link_whose_value_is_too_long_to_read_is_not_followed() {
    // Over the 1 MiB that one value may take under the default
    // limits, and inside the file.
    let count = 256 * 1024 + 1;
    for tag in [SUB_IFDS, EXIF_IFD] {
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd0 = ifd(&mut builder, 0);
        let ifd1 = ifd(&mut builder, 1);
        builder.raw(ifd0, tag, LONG, count, RawValue::Offset(1024));
        builder.next(ifd0, Some(ifd1));
        builder.pad_to(1024 + 4 * u64::from(count));
        let built = builder.build();
        let (mut src, tree) = walked(&built);
        assert_eq!(ids(&mut src, &tree), [0, 1], "tag {tag:#06X}");
        assert_eq!(tree.ifd0().invalid_entries(), 0);
        // Each is listed with no position: the SubIFDs value is refused
        // for its length, the Exif IFD tag for its count, unread.
        let expected = if tag == SUB_IFDS {
            skip(0, Some(tag), None, ErrorKind::LimitExceeded)
        } else {
            skip(0, Some(tag), None, ErrorKind::Malformed)
        };
        assert_eq!(tree.skipped(), [expected], "tag {tag:#06X}");
    }
}

/// The three pointers the walk reads by their tags.
const POINTERS: [u16; 3] = [EXIF_IFD, GPS_IFD, INTEROP_IFD];

/// A file whose pointer `tag` leads to an IFD of id 9, written by
/// `write` from that IFD's offset into the IFD that holds the pointer:
/// IFD0, or for the Interoperability IFD tag, the Exif IFD, which IFD0
/// links to with one LONG. Returns the file, the position in the tree
/// of the IFD that holds the pointer, and the offset of the IFD of id 9.
fn pointer_file(
    order: Order,
    tag: u16,
    write: impl Fn(&mut TiffBuilder, IfdId, u32),
) -> (Built, usize, u32) {
    let file = |pointer: &dyn Fn(&mut TiffBuilder, IfdId, IfdId)| {
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let holder = if tag == INTEROP_IFD {
            let exif = ifd(&mut builder, 1);
            builder.exif(ifd0, exif);
            exif
        } else {
            ifd0
        };
        let target = ifd(&mut builder, 9);
        pointer(&mut builder, holder, target);
        let built = builder.build();
        let at = u32::try_from(built.ifd_offset(target)).unwrap();
        (built, at)
    };
    // Built once with a pointer of one LONG to learn the offset, then
    // with the entry `write` makes. An entry is 12 bytes whatever its
    // type, so the IFDs keep their places.
    let (_, at) = file(&|builder, holder, target| {
        builder.ifd_pointer(holder, tag, target);
    });
    let (built, moved) = file(&|builder, holder, _| write(builder, holder, at));
    assert_eq!(moved, at, "the IFDs moved");
    let holder = usize::from(tag == INTEROP_IFD);
    (built, holder, at)
}

/// The four bytes of an entry that holds one SHORT, `value`.
fn one_short(order: Order, value: u32) -> RawValue {
    let [a, b] = order.u16(u16::try_from(value).unwrap());
    RawValue::Inline([a, b, 0, 0])
}

/// The IFD the pointer `tag` led the walk to, by the tree's accessor.
fn pointed(tree: &Tree, tag: u16) -> Option<&Ifd> {
    match tag {
        EXIF_IFD => tree.exif(),
        GPS_IFD => tree.gps(),
        _ => tree.interop(),
    }
}

#[test]
fn a_pointer_of_one_short_long_or_ifd_is_followed() {
    for order in ORDERS {
        for tag in POINTERS {
            for typ in [SHORT, LONG, IFD] {
                let (built, _, at) = pointer_file(order, tag, |builder, holder, at| {
                    let value = if typ == SHORT {
                        one_short(order, at)
                    } else {
                        RawValue::Inline(order.u32(at))
                    };
                    builder.raw(holder, tag, typ, 1, value);
                });
                let what = format!("{order:?} {tag:#06X} type {typ}");
                let (mut src, tree) = walked(&built);
                assert!(ids(&mut src, &tree).contains(&9), "{what}");
                let found = pointed(&tree, tag).map(Ifd::offset);
                assert_eq!(found, Some(u64::from(at)), "{what}");
                assert_eq!(tree.skipped(), [], "{what}");
            }
        }
    }
}

#[test]
fn a_pointer_of_another_count_or_type_is_listed_with_no_position() {
    // Each entry holds the IFD's offset as its first value, or its
    // first four bytes, or points at the IFD's bytes when its value
    // does not fit in the entry: inside the file, so the entry is kept.
    let shapes = |order: Order, at: u32| {
        [
            (SHORT, 2, one_short(order, at)),
            (LONG, 2, RawValue::Offset(at)),
            (SHORT, 0, one_short(order, at)),
            (LONG, 0, RawValue::Inline(order.u32(at))),
            (IFD, 2, RawValue::Offset(at)),
            (SLONG, 1, RawValue::Inline(order.u32(at))),
            (BYTE, 4, RawValue::Inline(order.u32(at))),
            (ASCII, 4, RawValue::Inline(order.u32(at))),
            (RATIONAL, 1, RawValue::Offset(at)),
        ]
    };
    for order in ORDERS {
        for tag in POINTERS {
            for index in 0..shapes(order, 0).len() {
                let (built, holder, _) = pointer_file(order, tag, |builder, holder, at| {
                    let (typ, count, value) = shapes(order, at)[index];
                    builder.raw(holder, tag, typ, count, value);
                });
                let (typ, count, _) = shapes(order, 0)[index];
                let what = format!("{order:?} {tag:#06X} type {typ} count {count}");
                let (mut src, tree) = walked(&built);
                let expected: &[u32] = if tag == INTEROP_IFD { &[0, 1] } else { &[0] };
                assert_eq!(ids(&mut src, &tree), expected, "{what}");
                assert!(pointed(&tree, tag).is_none(), "{what}");
                let listed = skip(holder, Some(tag), None, ErrorKind::Malformed);
                assert_eq!(tree.skipped(), [listed], "{what}");
            }
        }
    }
}

/// Where the tests of a TIFF structure inside a larger file place its
/// header: far enough in that a link counted from the start of the file
/// lands somewhere else.
const POS: u64 = 1000;

/// The bytes of a file that holds `built` at [`POS`], after as many
/// bytes of filler, as a JPEG file holds the TIFF structure of its Exif
/// segment.
fn placed(built: &Built) -> Vec<u8> {
    let mut bytes = vec![0; usize::try_from(POS).unwrap()];
    bytes.extend_from_slice(&built.bytes);
    bytes
}

/// The block of the TIFF structure at `pos` in `bytes`, with the whole
/// file as bounds, so that only the base is at stake.
fn at_pos(bytes: &[u8], pos: u64) -> Block {
    Block::new(pos, 0..u64::try_from(bytes.len()).unwrap())
}

/// Walks the TIFF structure at `pos` in `bytes`, with the whole file as
/// bounds, with `limits`.
fn try_walk_at(bytes: &[u8], pos: u64, limits: &Limits) -> Result<(Source<Cursor<Vec<u8>>>, Tree)> {
    try_walk_in(bytes, &at_pos(bytes, pos), limits)
}

/// Walks `built`, placed at [`POS`], with the default limits, which must
/// succeed.
fn walked_at(built: &Built) -> (Source<Cursor<Vec<u8>>>, Tree) {
    try_walk_at(&placed(built), POS, &Limits::default()).unwrap()
}

/// Writes into `bytes`, at `at`, an IFD that holds id 99 and nothing
/// else: what a walk that counted a link from the wrong place would
/// find.
fn decoy(bytes: &mut [u8], at: u64, order: Order) {
    let mut builder = TiffBuilder::new(order);
    let decoy = ifd(&mut builder, 99);
    let built = builder.build();
    let block = built.ifd_block(decoy);
    let block = &built.bytes[usize::try_from(block.start).unwrap()..]
        [..usize::try_from(block.end - block.start).unwrap()];
    bytes[usize::try_from(at).unwrap()..][..block.len()].copy_from_slice(block);
}

#[test]
fn a_tree_inside_a_file_counts_every_link_from_its_header() {
    for order in ORDERS {
        // IFD0 with SubIFDs a, which has its own SubIFD c, and b; IFD0's
        // Exif IFD; IFD1 along the chain, with a SubIFD d. c holds a
        // value stored out of line, whose offset counts from the header
        // too.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let [a, b, c, exif, ifd1, d] = [1, 2, 3, 4, 5, 6].map(|id| ifd(&mut builder, id));
        builder
            .subifds(ifd0, &[a, b])
            .subifds(a, &[c])
            .exif(ifd0, exif);
        builder.next(ifd0, Some(ifd1)).subifds(ifd1, &[d]);
        builder.long(c, 0x0101, &[0x0A0B_0C0D, 0x0102_0304]);
        let built = builder.build();

        let (mut src, at_zero) = walked(&built);
        let at_zero = (ids(&mut src, &at_zero), links(&at_zero));
        let (mut src, tree) = walked_at(&built);
        assert_eq!(
            tree.ifd0().block(),
            &at_pos(&placed(&built), POS),
            "{order:?}"
        );
        assert_eq!(ids(&mut src, &tree), at_zero.0, "{order:?}");
        assert_eq!(ids(&mut src, &tree), [0, 1, 3, 2, 4, 5, 6], "{order:?}");
        assert_eq!(links(&tree), at_zero.1, "{order:?}");
        for (i, id) in [ifd0, a, c, b, exif, ifd1, d].into_iter().enumerate() {
            let (_, found) = tree.get(i).unwrap();
            assert_eq!(found.offset(), POS + built.ifd_offset(id), "{i}");
        }
        let (_, c) = tree.get(2).unwrap();
        assert_eq!(
            c.u32s(&mut src, 0x0101).unwrap(),
            Some(vec![0x0A0B_0C0D, 0x0102_0304]),
            "{order:?}"
        );
    }
}

#[test]
fn a_link_inside_a_file_counts_from_its_header_not_from_the_start() {
    for order in ORDERS {
        for link in [Pointer::SubIfds, Pointer::Exif, Pointer::Next] {
            // IFD0 links to X; counted from the start of the file, the
            // link lands on a decoy.
            let mut builder = TiffBuilder::new(order);
            let ifd0 = ifd(&mut builder, 0);
            let x = ifd(&mut builder, 1);
            match link {
                Pointer::SubIfds => builder.subifds(ifd0, &[x]),
                Pointer::Exif => builder.exif(ifd0, x),
                Pointer::Next => builder.next(ifd0, Some(x)),
            };
            let built = builder.build();
            let mut bytes = placed(&built);
            decoy(&mut bytes, built.ifd_offset(x), order);
            let (mut src, tree) = try_walk_at(&bytes, POS, &Limits::default()).unwrap();
            assert_eq!(ids(&mut src, &tree), [0, 1], "{link:?} ({order:?})");

            // IFD0 links to 500, where the file holds a decoy; counted
            // from the header, the link lands past the end of the file.
            let far = 500;
            let mut builder = TiffBuilder::new(order);
            let ifd0 = ifd(&mut builder, 0);
            match link {
                Pointer::SubIfds => builder.subifds_raw(ifd0, &[far]),
                Pointer::Exif => builder.long(ifd0, EXIF_IFD, &[far]),
                Pointer::Next => builder.next_raw(ifd0, far),
            };
            let mut bytes = placed(&builder.build());
            assert!(POS + u64::from(far) > u64::try_from(bytes.len()).unwrap());
            decoy(&mut bytes, u64::from(far), order);
            let (mut src, tree) = try_walk_at(&bytes, POS, &Limits::default()).unwrap();
            assert_eq!(ids(&mut src, &tree), [0], "{link:?} ({order:?})");
        }
    }
}

#[test]
fn loops_inside_a_file_are_walked_once() {
    for order in ORDERS {
        // An IFD that points to itself.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        builder.next(ifd0, Some(ifd0));
        let (_, tree) = walked_at(&builder.build());
        assert_eq!(links(&tree), [Link::Ifd0], "{order:?}");

        // IFD0 → IFD1 → IFD0.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let ifd1 = ifd(&mut builder, 1);
        builder.next(ifd0, Some(ifd1)).next(ifd1, Some(ifd0));
        let (mut src, tree) = walked_at(&builder.build());
        assert_eq!(ids(&mut src, &tree), [0, 1], "{order:?}");

        // A cycle of SubIFDs.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let (a, b) = (ifd(&mut builder, 1), ifd(&mut builder, 2));
        builder
            .subifds(ifd0, &[a])
            .subifds(a, &[b])
            .subifds(b, &[a, ifd0]);
        let (mut src, tree) = walked_at(&builder.build());
        assert_eq!(ids(&mut src, &tree), [0, 1, 2], "{order:?}");

        // IFD0 → X → Y, X being IFD0's Exif IFD: the chain goes on from
        // the pointer the walk kept for X.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let (x, y) = (ifd(&mut builder, 1), ifd(&mut builder, 2));
        builder.exif(ifd0, x).next(ifd0, Some(x)).next(x, Some(y));
        let (mut src, tree) = walked_at(&builder.build());
        assert_eq!(ids(&mut src, &tree), [0, 1, 2], "{order:?}");
        assert_eq!(
            links(&tree),
            [Link::Ifd0, Link::Exif, Link::Chain(2)],
            "{order:?}"
        );
    }
}

#[test]
fn links_into_a_header_inside_a_file_are_listed_not_tried() {
    for order in ORDERS {
        for link in [Pointer::SubIfds, Pointer::Exif, Pointer::Next] {
            for at in 0..8 {
                if matches!(link, Pointer::Next) && at == 0 {
                    // 0 is no next IFD, not a link.
                    continue;
                }
                let mut builder = TiffBuilder::new(order);
                let ifd0 = ifd(&mut builder, 0);
                match link {
                    Pointer::SubIfds => builder.subifds_raw(ifd0, &[at]),
                    Pointer::Exif => builder.long(ifd0, EXIF_IFD, &[at]),
                    Pointer::Next => builder.next_raw(ifd0, at),
                };
                // Listed at the position in the file it leads to.
                let bytes = placed(&builder.build());
                let what = format!("{link:?} at {at} ({order:?})");
                let (_, tree) = try_walk_at(&bytes, POS, &Limits::default().with_max_ifds(2))
                    .unwrap_or_else(|err| panic!("{what}: {err:?}"));
                assert_eq!(links(&tree), [Link::Ifd0], "{what}");
                let position = Some(POS + u64::from(at));
                let expected = skip(0, tag_of(link), position, ErrorKind::Malformed);
                assert_eq!(tree.skipped(), [expected], "{what}");
            }
        }
    }
}

#[test]
fn an_ifd0_inside_a_header_inside_a_file_fails_at_its_position() {
    for order in ORDERS {
        let mut builder = TiffBuilder::new(order);
        ifd(&mut builder, 0);
        for at in [0, 4, 7] {
            builder.ifd0_offset(Some(at));
            assert_error(
                try_walk_at(&placed(&builder.build()), POS, &Limits::default()),
                ErrorKind::Malformed,
                POS + u64::from(at),
            );
        }
    }
}

#[test]
fn the_total_cap_inside_a_file_fails_at_the_position_of_the_ifd_that_crosses_it() {
    for order in ORDERS {
        // IFD0, a SubIFD and IFD1.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        let (sub, ifd1) = (ifd(&mut builder, 1), ifd(&mut builder, 2));
        builder.subifds(ifd0, &[sub]).next(ifd0, Some(ifd1));
        let built = builder.build();
        let bytes = placed(&built);

        let (mut src, tree) =
            try_walk_at(&bytes, POS, &Limits::default().with_max_ifds(3)).unwrap();
        assert_eq!(ids(&mut src, &tree), [0, 1, 2]);
        for (cap, crosses) in [(2, ifd1), (1, sub), (0, ifd0)] {
            assert_error(
                try_walk_at(&bytes, POS, &Limits::default().with_max_ifds(cap)),
                ErrorKind::LimitExceeded,
                POS + built.ifd_offset(crosses),
            );
        }
    }
}

/// Where [`AtTheEnd`] holds its bytes: so near the largest offset that
/// an offset of 2^31 or more from there would pass it.
const NEAR_THE_END: u64 = u64::MAX - 1023;

/// A reader as long as the largest offset allows, which holds its bytes
/// at [`NEAR_THE_END`] and zeros everywhere else.
struct AtTheEnd {
    bytes: Vec<u8>,
    pos: u64,
}

impl Read for AtTheEnd {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        for (byte, pos) in buf.iter_mut().zip(self.pos..) {
            *byte = pos
                .checked_sub(NEAR_THE_END)
                .and_then(|i| self.bytes.get(usize::try_from(i).ok()?))
                .copied()
                .unwrap_or(0);
        }
        let n = u64::try_from(buf.len()).unwrap();
        self.pos = self.pos.saturating_add(n);
        Ok(buf.len())
    }
}

impl Seek for AtTheEnd {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.pos = match pos {
            SeekFrom::Start(pos) => pos,
            SeekFrom::End(0) => u64::MAX,
            _ => return Err(io::Error::from(io::ErrorKind::Unsupported)),
        };
        Ok(self.pos)
    }
}

/// Walks the TIFF structure at [`NEAR_THE_END`] in an [`AtTheEnd`]
/// reader that holds `bytes`, with `limits`; and the reader.
fn try_walk_at_the_end(bytes: Vec<u8>, limits: &Limits) -> Result<(Source<AtTheEnd>, Tree)> {
    let mut src = Source::new(AtTheEnd { bytes, pos: 0 }).unwrap();
    let block = Block::new(NEAR_THE_END, 0..src.len());
    let tree = walk(&mut src, &block, limits)?;
    Ok((src, tree))
}

#[test]
fn links_whose_position_would_pass_the_largest_offset_are_listed_not_tried() {
    for order in ORDERS {
        for link in [Pointer::SubIfds, Pointer::Exif, Pointer::Next] {
            for at in [1 << 31, u32::MAX] {
                let mut builder = TiffBuilder::new(order);
                let ifd0 = ifd(&mut builder, 0);
                match link {
                    Pointer::SubIfds => builder.subifds_raw(ifd0, &[at]),
                    Pointer::Exif => builder.long(ifd0, EXIF_IFD, &[at]),
                    Pointer::Next => builder.next_raw(ifd0, at),
                };
                // Listed with no position, which no offset can hold.
                let bytes = builder.build().bytes;
                let what = format!("{link:?} at {at} ({order:?})");
                let limits = Limits::default().with_max_ifds(2);
                let (mut src, tree) = try_walk_at_the_end(bytes.clone(), &limits)
                    .unwrap_or_else(|err| panic!("{what}: {err:?}"));
                assert_eq!(tree.ifd0().block().base(), NEAR_THE_END);
                assert_eq!(ids(&mut src, &tree), [0], "{what}");
                let expected = skip(0, tag_of(link), None, ErrorKind::Malformed);
                assert_eq!(tree.skipped(), [expected], "{what}");
                // Counted, at the position of IFD0, which holds it.
                let ifd0_at = tree.ifd0().offset();
                let limits = Limits::default().with_max_ifds(1);
                assert_error(
                    try_walk_at_the_end(bytes, &limits),
                    ErrorKind::LimitExceeded,
                    ifd0_at,
                );
            }
        }
    }
}

#[test]
fn links_past_the_largest_offset_are_listed_once_per_ifd_and_tag() {
    for order in ORDERS {
        // Two SubIFD offsets past the largest offset: no position, one
        // link listed, which IFD0 and it fit a cap of 2.
        let mut builder = TiffBuilder::new(order);
        let ifd0 = ifd(&mut builder, 0);
        builder.subifds_raw(ifd0, &[1 << 31, u32::MAX]);
        let limits = Limits::default().with_max_ifds(2);
        let (_, tree) = try_walk_at_the_end(builder.build().bytes, &limits).unwrap();
        let expected = skip(0, Some(SUB_IFDS), None, ErrorKind::Malformed);
        assert_eq!(tree.skipped(), [expected], "{order:?}");
    }
}

#[test]
fn an_ifd0_past_the_largest_offset_fails_at_the_base() {
    for order in ORDERS {
        let mut builder = TiffBuilder::new(order);
        ifd(&mut builder, 0);
        // The structure itself is sound where it is.
        try_walk_at_the_end(builder.build().bytes, &Limits::default()).unwrap();
        builder.ifd0_offset(Some(u32::MAX));
        assert_error(
            try_walk_at_the_end(builder.build().bytes, &Limits::default()),
            ErrorKind::Malformed,
            NEAR_THE_END,
        );
    }
}

/// Walks `built`, placed at [`POS`] in a file that goes on 100 bytes
/// past it, with bounds from its header to `end`, an offset from the
/// header, and the default limits.
fn try_walk_to(built: &Built, end: u64) -> Result<(Source<Cursor<Vec<u8>>>, Tree)> {
    let mut bytes = placed(built);
    bytes.resize(bytes.len() + 100, 0);
    try_walk_in(&bytes, &Block::new(POS, POS..POS + end), &Limits::default())
}

#[test]
fn an_ifd_outside_the_bounds_is_left_out() {
    for order in ORDERS {
        for link in [Pointer::SubIfds, Pointer::Exif, Pointer::Next] {
            // IFD0 links to X, the last IFD of the structure, which holds
            // one entry; the file goes on past the bounds, so that the
            // bounds, not the file, are what leave X out.
            let mut builder = TiffBuilder::new(order);
            let ifd0 = ifd(&mut builder, 0);
            let x = ifd(&mut builder, 1);
            match link {
                Pointer::SubIfds => builder.subifds(ifd0, &[x]),
                Pointer::Exif => builder.exif(ifd0, x),
                Pointer::Next => builder.next(ifd0, Some(x)),
            };
            let built = builder.build();
            let x_at = built.ifd_offset(x);
            let table_end = x_at + 2 + 12;
            let len = u64::try_from(built.bytes.len()).unwrap();
            assert_eq!(len, table_end + 4, "X ends the structure");

            for (end, expected, what) in [
                (len, &[0, 1][..], "the whole structure"),
                (table_end, &[0, 1], "X's entries ending at the bounds"),
                (table_end - 1, &[0], "X's entries one byte past them"),
                (x_at, &[0], "X wholly past them"),
            ] {
                let (mut src, tree) = try_walk_to(&built, end)
                    .unwrap_or_else(|err| panic!("{what}, {link:?} ({order:?}): {err:?}"));
                assert_eq!(
                    ids(&mut src, &tree),
                    expected,
                    "{what}, {link:?} ({order:?})"
                );
            }
        }
    }
}

#[test]
fn an_ifd0_outside_the_bounds_fails_the_walk() {
    for order in ORDERS {
        // IFD0 at 8 from the header, with one entry.
        let mut builder = TiffBuilder::new(order);
        ifd(&mut builder, 0);
        let built = builder.build();
        let table_end = 8 + 2 + 12;
        let (_, tree) = try_walk_to(&built, table_end).unwrap();
        assert_eq!(links(&tree), [Link::Ifd0], "{order:?}");
        // Its entries one byte past the bounds' end, its count past
        // them, and IFD0 wholly past them.
        for end in [table_end - 1, 9, 8] {
            assert_error(try_walk_to(&built, end), ErrorKind::Malformed, POS + 8);
        }
        // The header itself one byte past them: not a TIFF structure.
        let Err(err) = try_walk_to(&built, 7) else {
            panic!("no room for the header ({order:?})");
        };
        assert_eq!(err.kind(), ErrorKind::UnknownFormat, "{err:?}");
    }
}

#[test]
fn a_value_outside_the_bounds_leaves_out_a_subifd_but_not_a_chain_or_exif_ifd() {
    for order in ORDERS {
        for link in [Pointer::SubIfds, Pointer::Exif, Pointer::Next] {
            // IFD0 links to X, the last IFD of the structure, which holds
            // a value stored out of line, the last bytes of the
            // structure.
            let mut builder = TiffBuilder::new(order);
            let ifd0 = ifd(&mut builder, 0);
            let x = ifd(&mut builder, 1);
            builder.long(x, 0x0101, &[1, 2]);
            match link {
                Pointer::SubIfds => builder.subifds(ifd0, &[x]),
                Pointer::Exif => builder.exif(ifd0, x),
                Pointer::Next => builder.next(ifd0, Some(x)),
            };
            let built = builder.build();
            let len = u64::try_from(built.bytes.len()).unwrap();
            assert_eq!(built.ifd_block(x).end, len, "X's value ends the structure");

            // The value ending exactly at the bounds' end: kept.
            let (mut src, tree) = try_walk_to(&built, len).unwrap();
            assert_eq!(ids(&mut src, &tree), [0, 1], "{link:?} ({order:?})");
            assert_eq!(tree.get(1).unwrap().1.invalid_entries(), 0);

            // One byte past it: X's entry is invalid, which leaves out
            // a SubIFD only.
            let (mut src, tree) = try_walk_to(&built, len - 1).unwrap();
            if matches!(link, Pointer::SubIfds) {
                assert_eq!(ids(&mut src, &tree), [0], "{order:?}");
            } else {
                assert_eq!(ids(&mut src, &tree), [0, 1], "{link:?} ({order:?})");
                let (_, found) = tree.get(1).unwrap();
                assert_eq!(found.invalid_entries(), 1, "{link:?} ({order:?})");
                assert_eq!(found.entry(0x0101), None, "{link:?} ({order:?})");
            }
        }
    }
}
