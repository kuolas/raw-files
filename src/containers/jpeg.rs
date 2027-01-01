// SPDX-License-Identifier: GPL-3.0-or-later

//! The JPEG container: the marker segments of a JPEG stream, as far as
//! raw-files reads them. Nothing here decodes an image.
//!
//! raw-files meets JPEG streams in two places. RAW files carry their
//! previews as JPEG streams, often several, from a thumbnail to a full-size
//! image. And a JPEG file, the picture a camera writes beside its raw file
//! or instead of it, is one such stream with the camera's metadata inside.
//! raw-files opens it as a format of its own (ADR014). Both are read by
//! walking the stream's segments up to its compressed image:
//!
//! - [`probe`] sizes a preview. The tags that describe a preview are often
//!   missing, zero or wrong about its size. So the preview finder asks each
//!   candidate itself: `probe` reads the width and height from the frame
//!   header in the bytes the tags give.
//! - [`segments`] reads a JPEG file: it keeps the file's frame header, its
//!   Exif segment, its XMP segment, its MPF segment and its segments of
//!   Photoshop's image resources, the parts a reader of the file needs.
//! - [`mpf::index`] reads the MPF segment's index: where the large
//!   thumbnails the file holds after its first image lie, the first of
//!   each class.
//! - [`photoshop::iptc_block`](super::photoshop::iptc_block) finds the
//!   IIM block among Photoshop's image resources, once the segments that
//!   hold them are joined.
//!
//! [`probe`] and [`segments`] walk the segments in the same way, with
//! `Walk`. It reads only inside the bytes it is given, and every step
//! moves it forward, with checked arithmetic, so it ends on any input. It
//! ends at SOS, where the compressed image starts, and wherever the bytes
//! stop looking like segments. [`Limits::max_jpeg_markers`] bounds how many
//! steps it takes.
//!
//! The JPEG notes describe the marker segments, the frame header, and the
//! Exif and MPF segments, with the standards' clauses
//! (`docs/formats/jpeg/container-and-metadata.md`, sections 1, 2, 4
//! and 7). The XMP and IPTC notes describe the XMP segment and the files
//! that repeat it (`docs/formats/xmp-and-iptc.md`, sections 2 and 9).

pub(crate) mod mpf;

use std::io::{Read, Seek};
use std::ops::Range;

use crate::containers::tiff::Block;
use crate::error::Result;
use crate::io::{ByteOrder, Source, within};
use crate::limits::Limits;

/// The marker that opens every JPEG stream, SOI, with the `FF` of the
/// marker that follows it: no stream starts any other way.
const START: [u8; 3] = [0xFF, 0xD8, 0xFF];

/// The shortest frame header that holds the image's size: the length
/// itself, the sample precision, the height and the width, 2 + 1 + 2 + 2
/// bytes (T.81 B.2.2 and Figure B.3, p. 35).
const MIN_FRAME_HEADER_LEN: u16 = 7;

/// The marker of an APP1 segment, which holds Exif, XMP or other
/// application data.
const APP1: u8 = 0xE1;

/// The marker of an APP2 segment, which holds MPF or other application
/// data.
const APP2: u8 = 0xE2;

/// The marker of an APP13 segment, which holds Photoshop's image resources
/// or other application data.
const APP13: u8 = 0xED;

/// What the payload of an Exif segment starts with: `Exif`, then a zero
/// byte and a zero byte of padding (CIPA DC-008 4.7.2.3 and Figure 36,
/// p. 105).
const EXIF_ID: &[u8] = b"Exif\0\0";

/// What the payload of an XMP segment starts with: the XMP namespace URI
/// and a zero byte, 29 bytes, then the packet (XMP Part 3, Tables 5 and 6,
/// pp. 13 to 14). Extended XMP's segments start with another URI, so they
/// are not taken for it.
const XMP_ID: &[u8] = b"http://ns.adobe.com/xap/1.0/\0";

/// What the payload of a segment of Photoshop's image resources starts
/// with: `Photoshop 3.0` and a zero byte, 14 bytes, then the resources
/// (XMP Part 3, Table 5, p. 13, and §3.1.3, p. 66).
const PHOTOSHOP_ID: &[u8] = b"Photoshop 3.0\0";

/// What the payload of an MPF segment starts with: `MPF` and a zero byte
/// (CIPA DC-007 5.2.1 and Figure 4, pp. 10 to 11).
const MPF_ID: &[u8] = b"MPF\0";

/// The frame header of a JPEG stream: the size of the image, the bits of a sample
/// and how it is coded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Frame {
    /// The width of the image in pixels; never 0.
    pub width: u16,
    /// The height of the image in pixels; never 0.
    pub height: u16,
    /// The bits of a sample, as the header gives them: 8 in a picture, and more in most
    /// raw data. Nothing checks the number here.
    pub precision: u8,
    /// The code of the frame header's marker, from `C0` to `CF`, which says
    /// how the image is coded: `C0` for a baseline JPEG, `C2` for a
    /// progressive one, `C3` for a lossless one, and so on. See
    /// [`is_lossless`](Frame::is_lossless).
    pub marker: u8,
}

impl Frame {
    /// Whether the image is coded losslessly, which is to say it is raw data
    /// and not a preview.
    ///
    /// A lossless JPEG keeps every sample exactly as it was, which is how a
    /// camera stores sensor data without loss. Such a stream can look much
    /// like a preview to the tags that point at it: Sony stores the raw data
    /// of its lossless ARW files as tiles of lossless JPEG
    /// (`docs/formats/jpeg/container-and-metadata.md`, section 2). The
    /// preview finder drops these frames.
    ///
    /// The lossless frame markers are `C3`, the lossless process with
    /// Huffman coding, `C7`, its differential variant, and `CB` and `CF`,
    /// the same two with arithmetic coding (T.81 Table B.1, p. 32).
    pub(crate) fn is_lossless(self) -> bool {
        matches!(self.marker, 0xC3 | 0xC7 | 0xCB | 0xCF)
    }
}

/// What [`segments`] found in the segments of a JPEG file. Every field is
/// `None` when the walk found no such segment before it ended.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Segments {
    /// The first frame header, if it gives a size. `None` when there is no
    /// frame header before the walk ends, and when the first gives none,
    /// being too short to hold the size or giving a width or height of 0. A
    /// later frame header is not looked at.
    pub frame: Option<Frame>,
    /// The TIFF structure of the first Exif segment: its base is the TIFF
    /// header, 6 bytes into the segment's payload, and its bounds run from
    /// there to the end of the segment. The structure's offsets count from
    /// that header (CIPA DC-008 4.6.2, p. 28), and all of it lies inside
    /// the segment (ADR014).
    pub exif: Option<Block>,
    /// Where the XMP packet of the first XMP segment lies: from the byte
    /// after the segment's identifier, 29 bytes into its payload, to the
    /// end of the segment (XMP Part 3, Table 6, pp. 13 to 14).
    pub xmp: Option<Range<u64>>,
    /// The MPF index of the first MPF segment: its base is the MP header, 4
    /// bytes into the segment's payload, and its bounds run from there to
    /// the end of the segment. The index's offsets count from the MP header
    /// (CIPA DC-007 5.2, p. 10).
    pub mpf: Option<Block>,
    /// Where the image resources of each APP13 segment of Photoshop's lie,
    /// in file order: from the byte after the segment's identifier, 14
    /// bytes into its payload, to the end of the segment. A long list of
    /// resources is split over several segments (XMP Part 3, p. 14), and
    /// is read by joining them; empty when there is none.
    pub photoshop: Vec<Range<u64>>,
}

/// Whether `code` is the code of a frame header (SOF) marker.
///
/// They are `C0` to `CF` but for three that sit among them and are not:
/// `C4` defines Huffman tables, `C8` is reserved for JPEG extensions and
/// `CC` defines arithmetic-coding conditioning.
fn is_frame_marker(code: u8) -> bool {
    matches!(code, 0xC0..=0xCF) && !matches!(code, 0xC4 | 0xC8 | 0xCC)
}

/// Whether `code` is the code of a marker that stands alone, with no length
/// and no payload: TEM (`01`), the restart markers RST0 to RST7 (`D0` to
/// `D7`), and SOI (`D8`), which may repeat.
///
/// EOI (`D9`) stands alone too, but it ends the walk, and is not here.
fn is_standalone(code: u8) -> bool {
    matches!(code, 0x01 | 0xD0..=0xD8)
}

/// A segment of a JPEG stream that has a length: its marker's code and
/// where its payload lies.
///
/// The marker's `FF` is always 4 bytes before the payload: fill bytes
/// come before a marker, never between its `FF`, its code and its length.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Segment {
    /// The code of the segment's marker, such as `E1` for APP1.
    marker: u8,
    /// Where the payload lies in the file: from the byte after the length
    /// to the end of the segment. Empty for a segment of length 2.
    payload: Range<u64>,
}

/// The walk over the marker segments of a JPEG stream, which both
/// [`probe`] and [`segments`] use.
///
/// It yields each segment that has a length, in the order of the stream. A
/// marker is the byte `FF` and a code (T.81 B.1.1.2, p. 31). The walk skips
/// the fill bytes, any `FF`s before a marker's code, and the markers that
/// stand alone but EOI, which have nothing to yield. It ends, yielding
/// nothing more:
///
/// - at SOS: what follows is the compressed image, where an `FF` byte can
///   look like a marker without being one (T.81 B.1.1.5, note 2, p. 33);
/// - at EOI, the end of the stream;
/// - at a byte that is not a marker where a marker should be, a stuffed
///   `FF 00` included: a length read after it could send the walk anywhere;
/// - at a length below 2, which cannot count itself (T.81 B.1.1.4, p. 33)
///   and would send the walk back or keep it in place;
/// - at a segment that runs past the end of its range;
/// - after as many steps as [`Limits::max_jpeg_markers`] allows, counted
///   over the whole walk. A step reads one marker, or skips one fill byte
///   before a marker. The cap keeps a stream made of nothing but tiny
///   segments or fill bytes from making a walk read its whole range one
///   marker at a time. That range can be most of a large file.
///
/// When reading the source fails it yields that error and then ends too,
/// since it cannot know where the next marker is. It reads only inside its
/// range and holds the source while it walks; [`source`](Walk::source)
/// lends it out between steps, to read a payload.
struct Walk<'a, R> {
    src: &'a mut Source<R>,
    /// Where the next marker, or a fill byte before it, should be.
    pos: u64,
    /// The end of the range walked.
    end: u64,
    /// The steps taken so far.
    steps: u32,
    /// The most steps the walk takes.
    max_steps: u32,
    /// Whether the walk has ended.
    ended: bool,
}

impl<'a, R: Read + Seek> Walk<'a, R> {
    /// The walk over the stream in the `len` bytes at `offset`, from the
    /// marker after its SOI, taking at most `max_steps` steps.
    ///
    /// `None` when those bytes do not start with SOI and a marker
    /// (`FF D8 FF`), and when their end does not fit in a `u64`.
    ///
    /// # Errors
    ///
    /// Those of reading the first 3 bytes from `src`.
    fn from_soi(
        src: &'a mut Source<R>,
        offset: u64,
        len: u64,
        max_steps: u32,
    ) -> Result<Option<Self>> {
        let Some(end) = offset.checked_add(len) else {
            return Ok(None);
        };
        if len < 3 || src.bytes(offset, 3)? != START {
            return Ok(None);
        }
        // The first marker after SOI: its `FF` is the third byte, checked
        // above.
        let Some(pos) = within(offset, 2, end) else {
            return Ok(None);
        };
        Ok(Some(Self {
            src,
            pos,
            end,
            steps: 0,
            max_steps,
            ended: false,
        }))
    }

    /// The source, to read a segment's payload between steps.
    fn source(&mut self) -> &mut Source<R> {
        self.src
    }

    /// Takes steps up to the next segment that has a length, and returns
    /// it; `None` when the walk ends before one.
    fn step(&mut self) -> Result<Option<Segment>> {
        // Every step either ends the walk or moves `pos` forward inside the
        // range, by one byte at least. So even under a cap of `u32::MAX`
        // the walk ends, at the end of its range at the latest. `steps`
        // stays below the cap before it is raised, so it cannot overflow.
        while self.steps < self.max_steps {
            self.steps += 1;
            // A marker is `FF` and a code, both inside the range.
            let Some(code_at) = within(self.pos, 1, self.end) else {
                return Ok(None);
            };
            let Some(after) = within(code_at, 1, self.end) else {
                return Ok(None);
            };
            if self.src.u8_at(self.pos)? != 0xFF {
                return Ok(None);
            }
            let code = self.src.u8_at(code_at)?;
            if code == 0xFF {
                // `pos` was a fill byte; the marker starts at the next `FF`.
                self.pos = code_at;
                continue;
            }
            if code == 0x00 {
                // `FF 00` is a stuffed byte: the way entropy-coded data
                // writes a data byte of `FF`, so that it is not read as a
                // marker. It names no segment and appears only inside the
                // scan. So bytes that hold one where a marker should be are
                // not a sequence of segments, and reading a length after it
                // could jump the walk anywhere.
                return Ok(None);
            }
            if is_standalone(code) {
                self.pos = after;
                continue;
            }
            if matches!(code, 0xD9 | 0xDA) {
                // EOI ends the stream; SOS starts the entropy-coded data,
                // which is not made of segments.
                return Ok(None);
            }
            let Some(payload_at) = within(after, 2, self.end) else {
                return Ok(None);
            };
            let length = self.src.u16_at(after, ByteOrder::Big)?;
            if length < 2 {
                return Ok(None);
            }
            let Some(next) = within(after, u64::from(length), self.end) else {
                return Ok(None);
            };
            self.pos = next;
            return Ok(Some(Segment {
                marker: code,
                payload: payload_at..next,
            }));
        }
        Ok(None)
    }
}

impl<R: Read + Seek> Iterator for Walk<'_, R> {
    type Item = Result<Segment>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.ended {
            return None;
        }
        let step = self.step();
        if !matches!(step, Ok(Some(_))) {
            self.ended = true;
        }
        step.transpose()
    }
}

/// Reads the image's size from `segment`, a frame header: `None` when it
/// is too short to hold the size, or gives a width or height of 0.
///
/// # Errors
///
/// Those of reading `src`.
fn frame_size<R: Read + Seek>(src: &mut Source<R>, segment: &Segment) -> Result<Option<Frame>> {
    // The payload holds what the length counts, but for the length's own
    // 2 bytes.
    let size_len = u64::from(MIN_FRAME_HEADER_LEN - 2);
    let at = segment.payload.start;
    if within(at, size_len, segment.payload.end).is_none() {
        return Ok(None);
    }
    // The sample precision, 1 byte, then the height and the width.
    let (Some(height_at), Some(width_at)) = (at.checked_add(1), at.checked_add(3)) else {
        return Ok(None);
    };
    let precision = src.u8_at(at)?;
    let height = src.u16_at(height_at, ByteOrder::Big)?;
    let width = src.u16_at(width_at, ByteOrder::Big)?;
    // A height of 0 is legal JPEG, meaning that a DNL segment after the
    // first scan gives it (T.81 p. 36; B.2.5, p. 45), but it gives no size
    // here. A width of 0 is never legal.
    if width == 0 || height == 0 {
        return Ok(None);
    }
    Ok(Some(Frame {
        width,
        height,
        precision,
        marker: segment.marker,
    }))
}

/// Where the bytes that `segment` holds after `id`, its identifier, lie:
/// from the first byte after the identifier to the end of the segment.
/// `None` when the payload does not start with `id`, being too short to
/// hold it included. A payload that holds `id` and too little after it
/// still gives a range, which may be too short to read: the reader of
/// those bytes finds that out, as damage.
///
/// # Errors
///
/// Those of reading `src`.
fn after_id<R: Read + Seek>(
    src: &mut Source<R>,
    segment: &Segment,
    id: &[u8],
) -> Result<Option<Range<u64>>> {
    let Ok(id_len) = u64::try_from(id.len()) else {
        return Ok(None);
    };
    let at = segment.payload.start;
    let Some(start) = within(at, id_len, segment.payload.end) else {
        return Ok(None);
    };
    if src.bytes(at, id_len)? != id {
        return Ok(None);
    }
    Ok(Some(start..segment.payload.end))
}

/// The block that `segment` holds after `id`, its identifier: its base is
/// the first byte after the identifier, and its bounds run from there to
/// the end of the segment, as [`after_id`] finds them.
///
/// # Errors
///
/// Those of reading `src`.
fn block_after<R: Read + Seek>(
    src: &mut Source<R>,
    segment: &Segment,
    id: &[u8],
) -> Result<Option<Block>> {
    Ok(after_id(src, segment, id)?.map(|bounds| Block::new(bounds.start, bounds)))
}

/// Finds the frame header of the JPEG stream in the `len` bytes at
/// `offset` and returns the image's size from it.
///
/// `Ok(None)` when those bytes hold no frame header that can be found:
///
/// - when they do not start with SOI and a marker (`FF D8 FF`);
/// - when the walk ends before a frame header ([`Walk`]);
/// - when the frame header gives no size ([`frame_size`]);
/// - when the range's end does not fit in a `u64`.
///
/// The walk reads only inside the range, never past `offset + len`. So a
/// caller can pass the range that a preview's tags declare, and trust that
/// nothing after it is taken for part of the stream. Every frame header is
/// reported, lossless ones included: telling a preview from raw data is the
/// caller's decision, for which there is
/// [`is_lossless`](Frame::is_lossless).
///
/// The walk takes at most as many steps as `limits` allow
/// ([`Limits::max_jpeg_markers`]).
///
/// # Errors
///
/// Only the errors of reading `src`: `Malformed` if the walk reads past the
/// end of the file, which can happen only when the range does not lie
/// inside it; `Io` if the reader fails.
pub(crate) fn probe<R: Read + Seek>(
    src: &mut Source<R>,
    offset: u64,
    len: u64,
    limits: &Limits,
) -> Result<Option<Frame>> {
    let Some(mut walk) = Walk::from_soi(src, offset, len, limits.max_jpeg_markers())? else {
        return Ok(None);
    };
    while let Some(segment) = walk.next() {
        let segment = segment?;
        if is_frame_marker(segment.marker) {
            return frame_size(walk.source(), &segment);
        }
    }
    Ok(None)
}

/// Walks the segments of the JPEG file in `src`, from SOI, and keeps its
/// first frame header, its first Exif segment, its first XMP segment, its
/// first MPF segment and every segment of Photoshop's image resources,
/// which a long list is split over. A later Exif, XMP or MPF segment is
/// skipped, as every other application segment is, Extended XMP's
/// included: the first copy stands, as for Exif (ADR014, ADR024). What
/// the walk found before it ended is kept, whatever ended it ([`Walk`]),
/// the cap of `limits` included ([`Limits::max_jpeg_markers`]).
///
/// Returns `None` when the file does not start with SOI and a marker
/// (`FF D8 FF`), a file shorter than those 3 bytes included: it is not a
/// JPEG file. That answer is how [`Structure::read`](super::Structure::read)
/// tells a JPEG file from any other.
///
/// # Errors
///
/// Only `Io`, if the reader fails: the walk reads only inside the file.
pub(crate) fn segments<R: Read + Seek>(
    src: &mut Source<R>,
    limits: &Limits,
) -> Result<Option<Segments>> {
    let len = src.len();
    segments_in(src, 0, len, limits)
}

/// [`segments`] of the JPEG stream in the `len` bytes at `offset`: a picture that a
/// raw file holds, with segments of its own. Every position it gives is one in the
/// file. The walk reads only inside the range.
///
/// # Errors
///
/// As for [`probe`]: `Malformed` when the range does not lie inside the file, and `Io`
/// when the reader fails.
pub(crate) fn segments_in<R: Read + Seek>(
    src: &mut Source<R>,
    offset: u64,
    len: u64,
    limits: &Limits,
) -> Result<Option<Segments>> {
    let Some(mut walk) = Walk::from_soi(src, offset, len, limits.max_jpeg_markers())? else {
        return Ok(None);
    };
    let mut found = Segments::default();
    let mut frame_seen = false;
    while let Some(segment) = walk.next() {
        let segment = segment?;
        if is_frame_marker(segment.marker) {
            if !frame_seen {
                frame_seen = true;
                found.frame = frame_size(walk.source(), &segment)?;
            }
        } else if segment.marker == APP1 {
            // An APP1 segment holds Exif or XMP, told apart by its
            // identifier, so at most one of these finds it.
            if found.exif.is_none() {
                found.exif = block_after(walk.source(), &segment, EXIF_ID)?;
            }
            if found.xmp.is_none() {
                found.xmp = after_id(walk.source(), &segment, XMP_ID)?;
            }
        } else if segment.marker == APP2 && found.mpf.is_none() {
            found.mpf = block_after(walk.source(), &segment, MPF_ID)?;
        } else if segment.marker == APP13 {
            found
                .photoshop
                .extend(after_id(walk.source(), &segment, PHOTOSHOP_ID)?);
        }
    }
    Ok(Some(found))
}

#[cfg(test)]
mod tests;
