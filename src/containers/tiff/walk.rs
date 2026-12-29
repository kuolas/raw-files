// SPDX-License-Identifier: GPL-3.0-or-later

//! The IFD walk: finding every directory of a TIFF file that the format
//! modules may need.
//!
//! A TIFF-based RAW file holds several images, such as a thumbnail, one or
//! more JPEG previews and the raw sensor data, and each is described by its
//! own IFD. [`walk`] follows the links between them from IFD0, and returns
//! every IFD it finds as a [`Tree`], each with the [`Link`] that led the
//! walk to it. It follows five kinds of link, and nothing else:
//!
//! - the next-IFD pointer of IFD0, then of each IFD that pointer leads to,
//!   in turn: IFD0's chain;
//! - the SubIFDs tag of IFD0, of an IFD the chain finds first, and of a
//!   SubIFD: the offsets of child IFDs. The Exif IFD's are never followed,
//!   even when the chain reaches it;
//! - IFD0's Exif IFD tag;
//! - IFD0's GPS IFD tag;
//! - the Exif IFD's Interoperability IFD tag.
//!
//! The Interoperability IFD and the GPS IFD are tried last, after IFD0's
//! whole chain. The Interoperability IFD comes first of the two, so that
//! its place does not depend on whether the file has a GPS IFD. An IFD
//! that both tags lead to is the Interoperability IFD.
//!
//! Tried last, a tag cannot take an IFD out of the chain. A Nikon D70's
//! JPEG holds one IFD that is both IFD1, with the thumbnail, and the
//! Interoperability IFD (`docs/formats/jpeg/container-and-metadata.md`,
//! section 6). The Interoperability IFD tag finds it already in the tree
//! as IFD1, and it stays there. So the preview finder, which never asks
//! for the Interoperability IFD, still finds the thumbnail.
//!
//! The tree also keeps where each tag led. [`Tree::interop`] gives that
//! IFD wherever it lies, so an InteropIndex in an IFD shared with the
//! chain is not lost. [`Tree::gps`] does the same for the GPS IFD. A GPS
//! IFD tried after the chain can neither take an IFD's place in it nor
//! move a preview.
//!
//! [`walk_file`] walks a file's own structure, whose header may be that of the
//! 64-bit form of TIFF ([`Form`]): every offset and count is then of 64 bits, and
//! the tree says so ([`Tree::form`]). [`walk`] walks a structure inside a file,
//! such as a JPEG file's Exif segment, which has the 32-bit form.
//!
//! The walk reads inside a [`Block`]: every link counts from its base, and
//! an IFD outside its bounds is treated as one outside the file.
//!
//! The links are offsets read from the file, so a damaged or hostile file
//! can make them loop, nest without end or multiply. Three things keep the
//! walk bounded on any input:
//!
//! - a **visited set** of the positions already tried, so no position is
//!   parsed twice. An IFD that points to itself, a cycle of SubIFDs or two
//!   links to one IFD cost one parse, and give one entry in the tree, under
//!   the first link. A chain passes each IFD once, so a chain that loops
//!   ends.
//! - a **depth cap**, [`Limits::max_ifd_depth`]: IFD0 and the chain IFDs
//!   are at depth 0, their SubIFDs at depth 1, and so on. The SubIFDs of an
//!   IFD at the cap are not followed, only listed (below). A real file
//!   never nests that deep, so this is not an error.
//! - a **total cap**, [`Limits::max_ifds`], on the IFDs the walk tries to
//!   parse, IFDs or not, together with the links it lists without trying
//!   them: a file full of bogus links costs as much as a file full of IFDs.
//!   The attempt that would cross it is a `LimitExceeded` error.
//!
//! The walk runs in a loop over an explicit stack, not by recursion, so a
//! file cannot make it use more call stack however it nests its IFDs.
//!
//! IFD0 must be readable: a file whose IFD0 cannot be parsed has nothing to
//! offer, and the walk fails. Past IFD0, damage costs only the part of the
//! tree it touches:
//!
//! - an IFD that cannot be parsed, one outside the bounds among them, ends
//!   the chain if it is a chain IFD, and is left out otherwise;
//! - a link whose value cannot be read is not followed. The Exif, GPS and
//!   Interoperability IFD tags are read only as one SHORT, LONG, IFD, LONG8
//!   or IFD8 ([`rules`]): a tag of another type or count is not read, and is such
//!   a link;
//! - a link into the header, where no IFD can start, or one whose
//!   position would pass the largest offset, is not tried, and a chain
//!   that reaches it ends;
//! - a SubIFD must also be wholly sound, with every entry of a known type
//!   and inside the bounds and the file, or it is left out. The Sony
//!   DSLR-A100 writes the offset of its raw data in the SubIFDs tag, and
//!   the bytes there are not an IFD
//!   (`docs/formats/arw/container-and-previews.md`, sections 1.3 and 1.4).
//!
//! The tree lists each of these links, and each link the depth cap stops,
//! with the IFD that holds it and the cause ([`Tree::skipped`]): so a
//! caller can tell that a directory was there. The cause is
//! `LimitExceeded` when a cap of [`Limits`] stopped the walk, the depth cap
//! or the cap on one IFD's entries or one value's length, and `Malformed`
//! for any other damage. Each link listed counts toward the total cap, as
//! an IFD tried does, so the list is bounded with the tree. A position is
//! listed once: a link to a position the walk tried or listed before is
//! not listed again, since the IFD there is in the tree under its first
//! link, or was listed at it. A link the depth cap stopped is dropped from
//! the list when another link leads the walk to its IFD. A link with no
//! position is listed once for the IFD and tag that hold it. A next-IFD
//! pointer of 0 is no link.
//!
//! Only a failure of the reader stops the walk, as does the total cap.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Seek};
use std::mem;
use std::vec;

use super::header::{Header, parse_file_header};
use super::tags::SUB_IFDS;
use super::{Block, Form, Held, Ifd, parse_header, parse_ifd};
use crate::error::{Error, ErrorKind, Result, damage_kind};
use crate::io::{ByteOrder, Source};
use crate::limits::Limits;

/// The link that led the walk to an IFD: where in a TIFF file it found it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Link {
    /// The first IFD, the one the header points to.
    Ifd0,
    /// The IFD this many steps along IFD0's chain of next-IFD pointers:
    /// `Chain(1)` is IFD1, the IFD that IFD0's next-IFD pointer leads to,
    /// and `Chain(2)` is IFD2. A step that reaches an IFD the walk found
    /// first through another link leaves that IFD under its first link,
    /// but still counts: the IFD after it is one step further.
    Chain(u32),
    /// A SubIFD: a child of another IFD of the tree, through its SubIFDs tag
    /// (0x014A).
    Sub {
        /// The parent's position in the [`Tree`].
        parent: usize,
        /// The position of this IFD's offset in the parent's SubIFDs array,
        /// from 0.
        index: usize,
    },
    /// IFD0's Exif IFD, through its Exif IFD tag (0x8769).
    Exif,
    /// IFD0's GPS IFD, through its GPS IFD tag (0x8825). An IFD the walk
    /// found first through another link keeps that link, where
    /// [`Tree::gps`] finds it.
    Gps,
    /// The Exif IFD's Interoperability IFD, through its Interoperability
    /// IFD tag (0xA005), when the Exif IFD is in the tree under
    /// [`Exif`](Self::Exif). An IFD the walk found first through another
    /// link keeps that link, where [`Tree::interop`] finds it.
    Interop,
}

impl Link {
    /// Whether the IFD this link leads to never holds an image: the Exif,
    /// GPS and Interoperability IFDs. The preview finder and the search for
    /// the raw size skip all three.
    ///
    /// An IFD found first through another link keeps that link, and is
    /// asked: an IFD1 that is also the Interoperability IFD lies under
    /// `Chain(1)` and holds the thumbnail.
    pub(crate) fn holds_no_image(self) -> bool {
        match self {
            Self::Exif | Self::Gps | Self::Interop => true,
            Self::Ifd0 | Self::Chain(_) | Self::Sub { .. } => false,
        }
    }
}

/// A link the walk met that led to no IFD of the [`Tree`], as the
/// [module documentation](self) lists them: what
/// [`Entries::skipped_directories`](crate::Entries::skipped_directories)
/// gives for the walk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Skipped {
    /// The position in the tree of the IFD that holds the link.
    pub(crate) parent: usize,
    /// The link's tag: the SubIFDs, Exif IFD, Interoperability IFD or GPS
    /// IFD tag; `None` for a next-IFD pointer.
    pub(crate) tag: Option<u16>,
    /// The position in the file the link leads to; `None` when its value
    /// could not be read, or the position would pass the largest offset.
    pub(crate) offset: Option<u64>,
    /// `LimitExceeded` when a cap of [`Limits`] stopped the walk, the depth
    /// cap among them; `Malformed` for damage.
    pub(crate) kind: ErrorKind,
}

/// The IFDs of a TIFF file that [`walk`] found, each with its
/// [`Link`], and the links it did not follow.
///
/// An IFD appears once, under the first link that led the walk to it. The
/// order is deterministic:
///
/// 1. IFD0, always first;
/// 2. IFD0's SubIFDs, depth first, each followed by its own SubIFDs, in the
///    order of the SubIFDs arrays;
/// 3. IFD0's Exif IFD;
/// 4. IFD1 and its SubIFDs in the same way, then IFD2 and its SubIFDs, and
///    so on along the chain;
/// 5. the Exif IFD's Interoperability IFD, then IFD0's GPS IFD.
#[derive(Clone, Debug)]
pub(crate) struct Tree {
    /// How wide the structure's offsets and counts are.
    form: Form,
    /// Never empty: IFD0 is always the first.
    ifds: Vec<(Link, Ifd)>,
    /// The position in `ifds` of the IFD that IFD0's GPS IFD tag leads to,
    /// wherever the walk placed it; `None` when the tag leads to no IFD of
    /// the tree.
    gps: Option<usize>,
    /// The position in `ifds` of the IFD that the Exif IFD's
    /// Interoperability IFD tag leads to, wherever the walk placed it;
    /// `None` when the tag leads to no IFD of the tree.
    interop: Option<usize>,
    /// Every link the walk did not follow, in the order it met them.
    skipped: Vec<Skipped>,
}

// The readers go through the tree, or ask for IFD0 or for the IFD a tag
// leads to; only the tests read the number of IFDs or an IFD by its
// position.
impl Tree {
    /// How wide the structure's offsets and counts are, as its header says.
    pub(crate) fn form(&self) -> Form {
        self.form
    }

    /// IFD0, the IFD the header points to.
    pub(crate) fn ifd0(&self) -> &Ifd {
        // `walk` returns a tree only once IFD0 is in it.
        &self.ifds[0].1
    }

    /// Every IFD with its link, in the order of the tree.
    pub(crate) fn iter(&self) -> impl Iterator<Item = (Link, &Ifd)> {
        self.ifds.iter().map(|(link, ifd)| (*link, ifd))
    }

    /// IFD0's Exif IFD, if the walk found it there.
    ///
    /// `None` also when the Exif IFD tag points to an IFD the walk had
    /// already found through another link: unlike [`interop`](Self::interop),
    /// this gives only the IFD under [`Link::Exif`].
    pub(crate) fn exif(&self) -> Option<&Ifd> {
        self.iter()
            .find(|&(link, _)| link == Link::Exif)
            .map(|(_, ifd)| ifd)
    }

    /// The IFD that the Exif IFD's Interoperability IFD tag leads to,
    /// wherever the walk placed it. That is under [`Link::Interop`] when the
    /// walk found it first through that tag, and otherwise under the link
    /// that found it first, such as `Chain(1)` for an IFD1 that is also the
    /// Interoperability IFD. A tag that leads back to the Exif IFD itself,
    /// or to IFD0, gives that IFD too, as the file says.
    ///
    /// `None` when there is no Exif IFD under [`Link::Exif`], or it has no
    /// Interoperability IFD tag that can be read and followed. `None` also
    /// when the IFD the tag leads to is not in the tree: one that cannot be
    /// parsed, or a SubIFD the walk left out.
    pub(crate) fn interop(&self) -> Option<&Ifd> {
        self.interop
            .and_then(|i| self.ifds.get(i))
            .map(|(_, ifd)| ifd)
    }

    /// The IFD that IFD0's GPS IFD tag leads to, wherever the walk placed
    /// it, as [`interop`](Self::interop) gives the Interoperability IFD:
    /// under [`Link::Gps`] when the walk found it first through that tag.
    ///
    /// `None` when IFD0 has no GPS IFD tag or one that cannot be read or
    /// followed, and when the IFD the tag leads to is not in the tree.
    pub(crate) fn gps(&self) -> Option<&Ifd> {
        self.gps.and_then(|i| self.ifds.get(i)).map(|(_, ifd)| ifd)
    }

    /// Every link the walk met and did not follow, in the order it met
    /// them, as the [module documentation](self) lists them. With the IFDs
    /// of the tree, at most [`Limits::max_ifds`].
    pub(crate) fn skipped(&self) -> &[Skipped] {
        &self.skipped
    }

    /// The number of IFDs in the tree, at least 1.
    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.ifds.len()
    }

    /// The IFD at position `i` of the tree, with its link; `None` past
    /// the end. Position 0 is IFD0.
    #[cfg(test)]
    pub(crate) fn get(&self, i: usize) -> Option<(Link, &Ifd)> {
        self.ifds.get(i).map(|(link, ifd)| (*link, ifd))
    }
}

/// Walks the IFDs of the TIFF structure inside the file in `src` that `block`
/// holds, from its header at the block's base, which is that of the 32-bit
/// form. The [module documentation](self) says which links it follows and
/// what it leaves out, and [`Tree`] gives the order of the IFDs.
///
/// # Errors
///
/// Every error offset is a position in the file.
///
/// - Whatever [`parse_header`] returns if the header cannot be read,
///   `UnknownFormat` when the block holds no TIFF header included.
/// - `Malformed` if IFD0 lies inside the header, at IFD0's position (the
///   base plus IFD0's offset), or if that position would pass the largest
///   offset, at the base.
/// - Whatever [`parse_ifd`] returns for IFD0 if it cannot be read, an IFD0
///   outside the bounds included.
/// - `LimitExceeded` if the IFDs the walk would try to parse and the links
///   it would list without trying them pass [`Limits::max_ifds`] in all,
///   at the position of the IFD that would cross it or that the link leads
///   to; for a link with no such position, at the position of the IFD that
///   holds it.
/// - `Io` if the reader fails.
pub(crate) fn walk<R: Read + Seek>(
    src: &mut Source<R>,
    block: &Block,
    limits: &Limits,
) -> Result<Tree> {
    let header = parse_header(src, block)?;
    walk_from(src, block, header, limits)
}

/// Walks the IFDs of the TIFF structure of the file in `src` itself, from its
/// header at byte 0, as [`walk`] does. The structure may have either form, which
/// [`Tree::form`] gives.
///
/// # Errors
///
/// As for [`walk`], but for the header, which is [`parse_file_header`]'s.
pub(crate) fn walk_file<R: Read + Seek>(src: &mut Source<R>, limits: &Limits) -> Result<Tree> {
    let block = Block::file(src.len());
    let header = parse_file_header(src, &block)?;
    walk_from(src, &block, header, limits)
}

/// [`walk`], once `header`, the structure's, has been read.
fn walk_from<R: Read + Seek>(
    src: &mut Source<R>,
    block: &Block,
    header: Header,
    limits: &Limits,
) -> Result<Tree> {
    let form = header.form;
    let Some(at) = block.at(header.ifd0) else {
        return Err(Error::malformed(
            "IFD0 lies past the largest offset",
            block.base(),
        ));
    };
    if header.ifd0 < form.header_len() {
        return Err(Error::malformed("IFD0 lies inside the TIFF header", at));
    }
    let mut walker = Walker {
        src,
        block,
        order: header.order,
        form,
        limits,
        visited: BTreeMap::new(),
        attempts: 0,
        ifds: Vec::new(),
        positions: BTreeMap::new(),
        skipped: Vec::new(),
        listed: BTreeSet::new(),
        unplaced: BTreeSet::new(),
    };

    // IFD0 is the one IFD whose failure is the walk's.
    walker.claim(at)?;
    let (ifd0, mut next) = parse_ifd(walker.src, block, at, header.order, form, limits)?;
    walker.place(Link::Ifd0, ifd0)?;

    if let Some(link) = walker.pointer(0, rules::EXIF_IFD)? {
        let origin = Origin {
            parent: 0,
            tag: Some(rules::EXIF_IFD.tag()),
        };
        if let Some(at) = walker.target(link, origin)?
            && let Some((ifd, next)) = walker.candidate(at, origin)?
        {
            walker.visited.insert(at, next);
            walker.push(Link::Exif, ifd);
        }
    }

    let mut step: u32 = 1;
    // The position in the tree of the IFD that holds `next`.
    let mut holder: usize = 0;
    while next != 0 {
        let origin = Origin {
            parent: holder,
            tag: None,
        };
        // A link into the header, or one whose position would pass the
        // largest offset, ends the chain.
        let Some(at) = walker.target(next, origin)? else {
            break;
        };
        if !walker.visited.contains_key(&at) {
            // A new IFD. One that cannot be parsed ends the chain.
            let Some((ifd, after)) = walker.candidate(at, origin)? else {
                break;
            };
            walker.visited.insert(at, after);
            walker.place(Link::Chain(step), ifd)?;
        }
        // New or found before, the IFD takes this step. One found before,
        // through another link or by this chain on a loop, keeps its first
        // link. The chain goes on from the pointer recorded for the IFD and
        // takes it, leaving 0, so it goes on from each IFD at most once and
        // a loop ends.
        next = walker.visited.get_mut(&at).map_or(0, mem::take);
        // A pointer is kept only for an IFD of the tree, so the next one,
        // if not 0, has its holder there.
        if let Some(position) = walker.position(at) {
            holder = position;
        }
        // Each step either claims a new position or takes a pointer recorded
        // when an earlier claim was parsed, so the total cap bounds the
        // steps to twice its value. Saturating keeps the largest caps from
        // overflowing.
        step = step.saturating_add(1);
    }

    // Last, the Interoperability IFD, then the GPS IFD, as the module doc
    // says.
    let exif = walker.ifds.iter().position(|(link, _)| *link == Link::Exif);
    let interop = match exif {
        Some(parent) => {
            let offset = walker.pointer(parent, rules::INTEROP_IFD)?;
            let origin = Origin {
                parent,
                tag: Some(rules::INTEROP_IFD.tag()),
            };
            walker.last(offset, Link::Interop, origin)?
        }
        None => None,
    };
    let offset = walker.pointer(0, rules::GPS_IFD)?;
    let origin = Origin {
        parent: 0,
        tag: Some(rules::GPS_IFD.tag()),
    };
    let gps = walker.last(offset, Link::Gps, origin)?;

    // A link the depth cap stopped, to a position another link then led
    // into the tree, is not one the walk left out.
    let positions = &walker.positions;
    (walker.skipped).retain(|skipped| skipped.offset.is_none_or(|at| !positions.contains_key(&at)));

    Ok(Tree {
        form,
        ifds: walker.ifds,
        gps,
        interop,
        skipped: walker.skipped,
    })
}

/// The rules of the three pointers the walk reads by their tags: IFD0's
/// Exif IFD and GPS IFD tags, and the Exif IFD's Interoperability IFD tag.
/// [`Ifd::held`] reads them. The SubIFDs tag, an array, is read whole.
///
/// Exif gives each pointer as one LONG (section 4.6.3). Each is read as one
/// value of type SHORT, LONG or IFD: TIFF 6.0 asks a reader to accept a SHORT
/// for any unsigned integer, and IFD is a LONG that points to an IFD (Adobe's
/// TIFF notes). LONG8 and IFD8 are the same in the 64-bit form. The notes
/// record the shapes measured (`docs/formats/tag-names.md`, section 2).
mod rules {
    use super::super::tags;
    use super::super::{FieldType, Held};

    /// One offset: a SHORT, a LONG, an IFD, a LONG8 or an IFD8.
    const POINTER: &[FieldType] = &[
        FieldType::Short,
        FieldType::Long,
        FieldType::Ifd,
        FieldType::Long8,
        FieldType::Ifd8,
    ];

    pub(super) const EXIF_IFD: Held<[u64; 1]> = Held::new(tags::EXIF_IFD, POINTER);
    pub(super) const GPS_IFD: Held<[u64; 1]> = Held::new(tags::GPS_IFD, POINTER);
    pub(super) const INTEROP_IFD: Held<[u64; 1]> = Held::new(tags::INTEROP_IFD, POINTER);
}

/// The state of one walk.
struct Walker<'a, R> {
    src: &'a mut Source<R>,
    /// The block the structure is read in: every link counts from its base.
    block: &'a Block,
    order: ByteOrder,
    form: Form,
    limits: &'a Limits,
    /// The position in the file of every IFD the walk has tried to parse,
    /// whether or not it could. With it, the next-IFD pointer read there
    /// that the chain has yet to follow, as written: an offset from the
    /// base.
    ///
    /// The pointer is kept only for an IFD in the tree. It is 0:
    ///
    /// - for an IFD that could not be parsed, or a SubIFD the walk left
    ///   out, so that a chain that reaches it ends there;
    /// - for IFD0, whose pointer the chain starts from;
    /// - for the GPS and Interoperability IFDs, tried once the chain has
    ///   ended;
    /// - once the chain has gone on from the IFD.
    visited: BTreeMap<u64, u64>,
    /// How many IFDs the walk has tried to parse, the size of `visited`,
    /// and how many links it has listed without trying them: at least the
    /// sizes of `ifds` and `skipped` together, and at most
    /// [`Limits::max_ifds`].
    attempts: u32,
    /// The tree so far.
    ifds: Vec<(Link, Ifd)>,
    /// The position in `ifds` of each IFD of the tree, by its position in
    /// the file.
    positions: BTreeMap<u64, usize>,
    /// The links not followed so far.
    skipped: Vec<Skipped>,
    /// The position in the file of each link listed without a try, so that
    /// another link there is not listed again.
    listed: BTreeSet<u64>,
    /// The IFD, by its position in the tree, and the tag of each link
    /// listed with no position, so that it is listed once.
    unplaced: BTreeSet<(usize, Option<u16>)>,
}

/// Where a link lies: the IFD that holds it, by its position in the tree,
/// and its tag, `None` for a next-IFD pointer.
#[derive(Clone, Copy)]
struct Origin {
    parent: usize,
    tag: Option<u16>,
}

/// The SubIFDs of one IFD of the tree that the walk has yet to try.
struct Children {
    /// The parent's position in the tree.
    parent: usize,
    /// The depth of the children: one more than the parent's.
    depth: u32,
    /// The children's offsets, as written, from the base, each with its
    /// position in the parent's SubIFDs array.
    offsets: std::iter::Enumerate<vec::IntoIter<u64>>,
}

impl<R: Read + Seek> Walker<'_, R> {
    /// The position in the file of the IFD a link past IFD0 leads to, given
    /// the link as written, an offset from the base, and where it lies.
    /// `None` if the link cannot be followed, because it lies inside the
    /// header or its position would pass the largest offset.
    ///
    /// No IFD can start inside the header, so a link there is not tried: it
    /// is not parsed, but it is listed and counted, once per position, as a
    /// link whose position would pass the largest offset is. (An IFD0 there
    /// is an error, which [`walk`] reports before it claims IFD0.)
    ///
    /// # Errors
    ///
    /// As for [`skip`](Self::skip).
    fn target(&mut self, link: u64, origin: Origin) -> Result<Option<u64>> {
        match self.position_of(link) {
            Ok(at) => Ok(Some(at)),
            Err(at) => {
                self.skip(origin, at, ErrorKind::Malformed)?;
                Ok(None)
            }
        }
    }

    /// The offset that the pointer `rule` names holds, as written, in the
    /// IFD at position `parent` of the tree: `None` when the IFD has no
    /// such tag. A pointer of another type or count is not followed: it is
    /// listed with no position, as `Malformed`, and `None` is returned.
    ///
    /// One value of the rule's types fits in the entry, so the read takes
    /// no source and cannot fail.
    ///
    /// # Errors
    ///
    /// As for [`skip`](Self::skip).
    fn pointer(&mut self, parent: usize, rule: Held<[u64; 1]>) -> Result<Option<u64>> {
        let Some((_, ifd)) = self.ifds.get(parent) else {
            return Ok(None);
        };
        if let Some([offset]) = ifd.held(rule) {
            return Ok(Some(offset));
        }
        if ifd.entry(rule.tag()).is_some() {
            let origin = Origin {
                parent,
                tag: Some(rule.tag()),
            };
            self.skip(origin, None, ErrorKind::Malformed)?;
        }
        Ok(None)
    }

    /// The position in the file a link as written leads to, if an IFD can
    /// start there; otherwise, in the error, the position inside the header
    /// it leads to, or `None` past the largest offset.
    fn position_of(&self, link: u64) -> std::result::Result<u64, Option<u64>> {
        match self.block.at(link) {
            Some(at) if link >= self.form.header_len() => Ok(at),
            at => Err(at),
        }
    }

    /// Counts one more IFD tried, or link listed without a try, toward the
    /// total cap.
    ///
    /// # Errors
    ///
    /// `LimitExceeded` at `at` if the walk has already counted as many as
    /// the total cap allows.
    fn count(&mut self, at: u64) -> Result<()> {
        if self.attempts >= self.limits.max_ifds() {
            return Err(Error::limit("more IFDs than the limit allows", at));
        }
        self.attempts += 1;
        Ok(())
    }

    /// Marks the IFD at position `at` in the file as tried, with no
    /// next-IFD pointer recorded yet, and counts the attempt; `false`, with
    /// nothing counted, if it was tried before. A position listed before,
    /// which the depth cap stopped, was counted then, and is not counted
    /// again.
    ///
    /// # Errors
    ///
    /// As for [`count`](Self::count).
    fn claim(&mut self, at: u64) -> Result<bool> {
        if self.visited.contains_key(&at) {
            return Ok(false);
        }
        if !self.listed.contains(&at) {
            self.count(at)?;
        }
        self.visited.insert(at, 0);
        Ok(true)
    }

    /// Lists a link from `origin` that the walk does not try, leading to
    /// `offset` in the file, and counts it toward the total cap: once per
    /// position, or, with no position, once per IFD and tag.
    ///
    /// # Errors
    ///
    /// As for [`count`](Self::count), at `offset`, or, when it is `None`, at
    /// the position of the IFD that holds the link.
    fn skip(&mut self, origin: Origin, offset: Option<u64>, kind: ErrorKind) -> Result<()> {
        let new = match offset {
            Some(at) => !self.listed.contains(&at),
            None => !self.unplaced.contains(&(origin.parent, origin.tag)),
        };
        if !new {
            return Ok(());
        }
        let at = offset
            .or_else(|| self.ifds.get(origin.parent).map(|(_, ifd)| ifd.offset()))
            .unwrap_or(self.block.base());
        self.count(at)?;
        self.record(origin, offset, kind);
        Ok(())
    }

    /// Lists a link from `origin` to `offset` that the walk leaves out, and
    /// has counted; nothing when a link to the same position was listed
    /// before.
    fn record(&mut self, origin: Origin, offset: Option<u64>, kind: ErrorKind) {
        let new = match offset {
            Some(at) => self.listed.insert(at),
            None => self.unplaced.insert((origin.parent, origin.tag)),
        };
        if !new {
            return;
        }
        self.skipped.push(Skipped {
            parent: origin.parent,
            tag: origin.tag,
            offset,
            kind,
        });
    }

    /// The position in the tree of the IFD at position `at` in the file;
    /// `None` when no IFD of the tree lies there.
    fn position(&self, at: u64) -> Option<usize> {
        self.positions.get(&at).copied()
    }

    /// Adds `ifd` to the tree under `link`; its position there.
    fn push(&mut self, link: Link, ifd: Ifd) -> usize {
        let position = self.ifds.len();
        self.positions.insert(ifd.offset(), position);
        self.ifds.push((link, ifd));
        position
    }

    /// Parses the IFD at position `at` in the file, reached by a link from
    /// `origin` past IFD0 and found by [`target`](Self::target): `None` if
    /// it was tried before or cannot be parsed. One that cannot be parsed is
    /// listed. Returns the IFD and its next-IFD pointer as written, an
    /// offset from the base. It does not record the pointer: the caller
    /// does, in `visited`, only once it keeps the IFD in the tree, so that
    /// an IFD it rejects cannot feed a chain.
    ///
    /// # Errors
    ///
    /// As for [`claim`](Self::claim); `Io` if the reader fails.
    fn candidate(&mut self, at: u64, origin: Origin) -> Result<Option<(Ifd, u64)>> {
        if !self.claim(at)? {
            return Ok(None);
        }
        match damage_kind(parse_ifd(
            self.src,
            self.block,
            at,
            self.order,
            self.form,
            self.limits,
        ))? {
            Ok(found) => Ok(Some(found)),
            Err(kind) => {
                self.record(origin, Some(at), kind);
                Ok(None)
            }
        }
    }

    /// Follows `offset`, as written, from `origin` to an IFD tried once the
    /// chain has ended, and adds it to the tree under `link`, alone: its
    /// next-IFD pointer and its SubIFDs are not followed. Returns the IFD's
    /// position in the tree: the new one, or where the walk placed it
    /// before through another link. `None` when there is no offset, when it
    /// cannot be followed, or when the IFD it leads to is not in the tree.
    ///
    /// # Errors
    ///
    /// As for [`candidate`](Self::candidate) and [`target`](Self::target).
    fn last(&mut self, offset: Option<u64>, link: Link, origin: Origin) -> Result<Option<usize>> {
        let Some(offset) = offset else {
            return Ok(None);
        };
        let Some(at) = self.target(offset, origin)? else {
            return Ok(None);
        };
        Ok(match self.candidate(at, origin)? {
            Some((ifd, _)) => {
                // Nothing is walked after it, so its next-IFD pointer is
                // not needed: `visited` keeps the 0 that `claim` recorded.
                Some(self.push(link, ifd))
            }
            // Tried before, or not an IFD. One tried before and kept in the
            // tree is found by its position, where it lies once. One left
            // out, or that cannot be parsed, is not in the tree.
            None => self.position(at),
        })
    }

    /// Adds `ifd`, at depth 0, to the tree under `link`, then its SubIFDs,
    /// depth first, each followed by its own SubIFDs.
    ///
    /// # Errors
    ///
    /// As for [`candidate`](Self::candidate).
    fn place(&mut self, link: Link, ifd: Ifd) -> Result<()> {
        let position = self.push(link, ifd);
        let mut stack: Vec<Children> = Vec::new();
        stack.extend(self.children(position, 0)?);
        // One element per IFD on the path from `ifd` down to the IFD being
        // tried, so the depth cap bounds the stack.
        while let Some(children) = stack.last_mut() {
            let Some((index, offset)) = children.offsets.next() else {
                stack.pop();
                continue;
            };
            let (parent, depth) = (children.parent, children.depth);
            let origin = Origin {
                parent,
                tag: Some(SUB_IFDS),
            };
            let Some(at) = self.target(offset, origin)? else {
                continue;
            };
            let Some((child, next)) = self.candidate(at, origin)? else {
                continue;
            };
            if child.invalid_entries() != 0 {
                // Tried, so counted already.
                self.record(origin, Some(at), ErrorKind::Malformed);
                continue;
            }
            // A SubIFD's own next-IFD pointer is not followed, but is kept for
            // a chain that reaches the SubIFD, if the SubIFD is kept.
            self.visited.insert(at, next);
            let position = self.push(Link::Sub { parent, index }, child);
            stack.extend(self.children(position, depth)?);
        }
        Ok(())
    }

    /// The SubIFDs of the IFD at position `parent` of the tree, which lies
    /// at `depth`: `None` if it has no SubIFDs tag that can be read, or lies
    /// at the depth cap.
    ///
    /// A SubIFDs value that cannot be read is listed as one link with no
    /// position. At the depth cap, each offset is listed instead, but for
    /// one that leads to a position the walk tried before: `LimitExceeded`,
    /// or `Malformed` for one no IFD could be found at, as
    /// [`target`](Self::target) lists it.
    ///
    /// # Errors
    ///
    /// As for [`skip`](Self::skip).
    fn children(&mut self, parent: usize, depth: u32) -> Result<Option<Children>> {
        let Some((_, ifd)) = self.ifds.get(parent) else {
            return Ok(None);
        };
        let origin = Origin {
            parent,
            tag: Some(SUB_IFDS),
        };
        let offsets = match damage_kind(ifd.u64s(self.src, SUB_IFDS))? {
            Ok(offsets) => offsets,
            Err(kind) => {
                self.skip(origin, None, kind)?;
                return Ok(None);
            }
        };
        if depth >= self.limits.max_ifd_depth() {
            for offset in offsets.into_iter().flatten() {
                match self.position_of(offset) {
                    Ok(at) if self.visited.contains_key(&at) => {}
                    Ok(at) => self.skip(origin, Some(at), ErrorKind::LimitExceeded)?,
                    Err(at) => self.skip(origin, at, ErrorKind::Malformed)?,
                }
            }
            return Ok(None);
        }
        Ok(offsets.map(|offsets| Children {
            parent,
            // Below the cap, which is a `u32`: this cannot overflow.
            depth: depth + 1,
            offsets: offsets.into_iter().enumerate(),
        }))
    }
}

#[cfg(test)]
mod tests;
