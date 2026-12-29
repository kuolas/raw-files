// SPDX-License-Identifier: GPL-3.0-or-later

//! TIFF directories (IFDs): their entries, and typed access to their
//! values.
//!
//! An IFD is a table of tags that describes one image of the file. In the
//! file it is a 2-byte count of entries, that many entries of 12 bytes
//! each, and the 4-byte offset of the next IFD in the chain, 0 when there
//! is none. An entry holds a tag's number, the field type of its values,
//! how many values there are, and a 4-byte field. The field holds the
//! values themselves, left-justified, when they fit in four bytes, and
//! otherwise the offset where they are stored.
//!
//! In the 64-bit form of TIFF ([`Form`]), the count of entries, the count of an
//! entry, its field and the offset of the next IFD take 8 bytes each. An entry
//! then takes 20, and holds a value of up to 8 bytes. Three field types more hold
//! numbers of 64 bits.
//!
//! The parts, in the order a file is read:
//!
//! - [`parse_ifd`] reads an IFD inside a [`Block`], and checks each entry
//!   against the block and the file once. A damaged entry is counted and
//!   skipped: real files carry such entries and still hold good previews.
//!   So the value of every entry that is kept lies inside the block and
//!   the file. It returns the next-IFD pointer as written; every other
//!   offset this module returns is a position in the file.
//! - [`ifd_in`] reads an IFD that a reader finds by an offset of its own,
//!   such as a MakerNote's, and gives none when it is damaged.
//! - An [`Ifd`] reads a value only when asked for, through the same
//!   [`Source`].
//! - [`Entry::byte_range`] says where a value made of bytes, such as a
//!   MakerNote, lies in the file.
//!
//! There are two ways to read a value:
//!
//! - **By rule**, as the metadata and MakerNote readers do, and the walk
//!   and the preview finder for the tags of one number: [`Ifd::get`] and
//!   [`Ifd::held`]. The tag's type and count are checked against the
//!   rule before anything is read. A tag of another type or count, such as
//!   one SHORT given two, records nothing a reader can trust: it gives
//!   nothing, and even its first value is not taken (ADR011). Damage gives
//!   `None`, and a failure of the reader is the only error.
//! - **By tag number**, as the walk and the preview finder read an array,
//!   such as the SubIFDs, and format detection reads the Make: the
//!   accessors such as [`Ifd::u64s`]. These pass damage
//!   up as an error, `LimitExceeded` for a value over the cap, since their
//!   callers skip a whole IFD on it, or decide a file's format by it.
//!
//! An IFD keeps the cap on one value of the limits it was read with,
//! [`Limits::max_value_bytes`]. No accessor reads a longer value stored
//! out of line, but [`Ifd::get`] with a [`First`](super::rule::First)
//! rule, which reads a tag's first value alone, never more than eight
//! bytes. So one number bounds every other
//! value, those raw-files reads for the metadata and the previews as much
//! as those a caller reads.

use std::io::{Read, Seek};
use std::ops::Range;

use super::rule::{Element, Held, Rule, Shape};
use super::{Block, FieldType, Form};
use crate::error::{Error, ErrorKind, Result, damage_kind, skip_damage};
use crate::io::{ByteOrder, Source, within};
use crate::limits::Limits;

/// An IFD read by [`parse_ifd`]: the entries that can be read, and the tags
/// of those that cannot.
///
/// Entries keep the order of the file, which need not be sorted by tag. A
/// tag that appears more than once is kept each time in
/// [`entries`](Self::entries), and the lookups by tag find its first
/// occurrence.
///
/// The accessors that read a value take the [`Source`] the IFD was read
/// from.
#[derive(Clone, Debug)]
pub(crate) struct Ifd {
    offset: u64,
    /// The block it was read in, as given to [`parse_ifd`].
    block: Block,
    order: ByteOrder,
    entries: Vec<Entry>,
    /// The tag of each entry that could not be read, in the order of the file.
    invalid_tags: Vec<u16>,
    /// The most bytes one accessor reads for one value: the
    /// [`Limits::max_value_bytes`] of the limits given to [`parse_ifd`].
    value_cap: u64,
}

/// An entry of an [`Ifd`]: a field type that is known, and a value that lies
/// inside the IFD's block and the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Entry {
    tag: u16,
    field_type: FieldType,
    count: u64,
    /// The length of the value in bytes: `count` values of the size of
    /// `field_type`.
    len: u64,
    value: Value,
}

/// Where the value of an [`Entry`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Value {
    /// In the entry's value field, as written: the first `len` bytes are the
    /// value. `len` is at most the field's own length, 4 bytes in the 32-bit form
    /// of TIFF, whose other 4 bytes here are zero, and 8 in the 64-bit form.
    Inline([u8; 8]),
    /// At this absolute offset, with its `len` bytes inside the block and
    /// the file.
    At(u64),
}

/// Reads the IFD at byte `offset` of `src`, inside `block`, in byte order
/// `order`, laid out as `form` has it. `offset` is a position in the file.
///
/// Returns the IFD and its next-IFD pointer **as written**: relative to
/// the base, and not checked against anything. 0 means there is no next
/// IFD; whoever follows the pointer adds the base and decides whether it
/// can be read.
///
/// The IFD itself must be whole: its count and entries must lie inside the
/// block and the file. A next-IFD pointer cut off by the end of either
/// counts as 0, as other readers treat one cut off by the end of the file.
/// An entry that cannot be read is skipped and counted in
/// [`Ifd::invalid_entries`]:
///
/// - one whose field type is unknown. In the 32-bit form, the types of the 64-bit
///   form are too, since only that form defines them;
/// - one whose length, count times type size, overflows the numbers of the form,
///   32 or 64 bits;
/// - one whose value is stored out of line and overflows, or does not lie
///   inside the block and the file.
///
/// An entry whose value is longer than `limits`'
/// [`max_value_bytes`](Limits::max_value_bytes) is kept: only reading that
/// value fails.
///
/// # Errors
///
/// At `offset`: `Malformed` if the IFD has no entries, or its count or
/// entries do not lie inside the block and the file; `LimitExceeded` if it
/// has more entries than [`Limits::max_ifd_entries`] allows. `Io` if the
/// reader fails. Nothing is read before its bounds are checked, so a count
/// or entries outside the block or the file are `Malformed`, never `Io`,
/// whatever the reader would do there.
pub(crate) fn parse_ifd<R: Read + Seek>(
    src: &mut Source<R>,
    block: &Block,
    offset: u64,
    order: ByteOrder,
    form: Form,
    limits: &Limits,
) -> Result<(Ifd, u64)> {
    // Nothing is read before its bounds are checked, once, against the
    // block cut at the end of the file. What passes can be read, whatever
    // bounds the caller gave, and what does not is never read. A range that
    // runs past the end of the file is refused as one past the file, not
    // the block. So a TIFF file's own IFDs, whose block is the file, fail as
    // they would without one. The count's message is the one a read past
    // the end of the file gives.
    let file_len = src.len();
    let inside = block.within_file(file_len);
    check_inside(
        &inside,
        file_len,
        offset,
        form.entry_count_len(),
        offset,
        "data runs past the end of the file",
        "an IFD lies outside its block",
    )?;
    let count = match form {
        Form::Bits32 => u64::from(src.u16_at(offset, order)?),
        Form::Bits64 => src.u64_at(offset, order)?,
    };
    if count == 0 {
        return Err(Error::malformed("an IFD with no entries", offset));
    }
    if count > u64::from(limits.max_ifd_entries()) {
        return Err(Error::limit(
            "an IFD has more entries than the limit allows",
            offset,
        ));
    }

    // The entries, in one read: one bounds check for all of them, so a
    // truncated IFD fails before any entry is read, and the entries are then
    // cut from memory with no offset arithmetic. The count is a `u32` at most,
    // as the cap on it is, so the product cannot overflow. The 16-bit count of
    // the 32-bit form bounds the read to 12 * 65,535 = 786,420 bytes. In the
    // 64-bit form, the cap bounds it, and so does the length of the file.
    let past_the_file = "an IFD runs past the end of the file";
    let table_len = form.entry_len() * count;
    let table_at = offset
        .checked_add(form.entry_count_len())
        .ok_or_else(|| Error::malformed(past_the_file, offset))?;
    check_inside(
        &inside,
        file_len,
        table_at,
        table_len,
        offset,
        past_the_file,
        "an IFD runs past the end of its block",
    )?;
    let table = src.bytes(table_at, table_len)?;
    // The table is a whole number of entries, so there is no remainder in the
    // chunks of its form.
    let raw_entries: Vec<RawEntry> = match form {
        Form::Bits32 => {
            let (entries, _) = table.as_chunks::<12>();
            entries
                .iter()
                .map(|raw| RawEntry::of_12(raw, order))
                .collect()
        }
        Form::Bits64 => {
            let (entries, _) = table.as_chunks::<20>();
            entries
                .iter()
                .map(|raw| RawEntry::of_20(raw, order))
                .collect()
        }
    };

    // The next-IFD pointer follows the entries. One cut off by the end of the
    // block or the file is read as 0, no next IFD, as other readers do at
    // the end of the file.
    let next = match table_at
        .checked_add(table_len)
        .filter(|&pointer_at| inside.fits(pointer_at, form.offset_len()))
    {
        Some(pointer_at) => match form {
            Form::Bits32 => src.u32_at(pointer_at, order)?.into(),
            Form::Bits64 => src.u64_at(pointer_at, order)?,
        },
        None => 0,
    };

    let mut entries = Vec::new();
    let mut invalid_tags = Vec::new();
    for raw in raw_entries {
        match parse_entry(&raw, &inside, form) {
            Some(entry) => entries.push(entry),
            None => invalid_tags.push(raw.tag),
        }
    }

    let ifd = Ifd {
        offset,
        block: block.clone(),
        order,
        entries,
        invalid_tags,
        value_cap: limits.max_value_bytes(),
    };
    Ok((ifd, next))
}

/// Checks, before anything there is read, that the `len` bytes at `at` lie
/// inside `inside`, the block of the IFD at `offset` cut at the end of a
/// file of `file_len` bytes.
///
/// # Errors
///
/// `Malformed` at `offset` if they do not. The message is `past_the_file`
/// when they run past the end of the file, or their end would pass the
/// largest offset. It is `outside_the_block` when they lie inside the file
/// but not inside the block.
fn check_inside(
    inside: &Block,
    file_len: u64,
    at: u64,
    len: u64,
    offset: u64,
    past_the_file: &'static str,
    outside_the_block: &'static str,
) -> Result<()> {
    if inside.fits(at, len) {
        return Ok(());
    }
    let message = if within(at, len, file_len).is_none() {
        past_the_file
    } else {
        outside_the_block
    };
    Err(Error::malformed(message, offset))
}

/// The IFD at `offset`, an offset written inside `block` and so counted
/// from its base ([`Block::at`]), read in byte order `order`. In its place,
/// the kind of what refused it ([`damage_kind`]): `Malformed` when that
/// position would pass the largest offset or the IFD is damaged,
/// `LimitExceeded` when a cap of `limits` refuses it.
///
/// For the IFDs a reader finds by offsets of its own rather than by the walk,
/// such as a MakerNote's. Where its offsets count from and the byte order of
/// its numbers differ from maker to maker, so the caller gives both. Such an
/// IFD always has the 32-bit form. [`parse_ifd`] reads the IFD inside the
/// block, so every value read from it lies inside the block.
///
/// The IFD's next-IFD pointer is not used, and not required: the D200
/// writes none in its MakerNote
/// (`docs/formats/nef/makernote-and-metadata.md`, section 1).
///
/// # Errors
///
/// `Io` when the reader fails.
pub(crate) fn ifd_in<R: Read + Seek>(
    src: &mut Source<R>,
    block: &Block,
    offset: u64,
    order: ByteOrder,
    limits: &Limits,
) -> Result<std::result::Result<Ifd, ErrorKind>> {
    let Some(at) = block.at(offset) else {
        return Ok(Err(ErrorKind::Malformed));
    };
    let parsed = damage_kind(parse_ifd(src, block, at, order, Form::Bits32, limits))?;
    Ok(parsed.map(|(ifd, _)| ifd))
}

/// The numbers of an entry as the file writes them, whichever its form.
struct RawEntry {
    tag: u16,
    /// The code of its field type.
    code: u16,
    count: u64,
    /// The value field, which starts with the value when it fits. The 32-bit form
    /// has the first four bytes alone.
    field: [u8; 8],
    /// The same field as an offset.
    offset: u64,
}

impl RawEntry {
    /// The 12 bytes of an entry of the 32-bit form.
    fn of_12(raw: &[u8; 12], order: ByteOrder) -> Self {
        let [t0, t1, y0, y1, c0, c1, c2, c3, f0, f1, f2, f3] = *raw;
        Self {
            tag: order.u16([t0, t1]),
            code: order.u16([y0, y1]),
            count: order.u32([c0, c1, c2, c3]).into(),
            field: [f0, f1, f2, f3, 0, 0, 0, 0],
            offset: order.u32([f0, f1, f2, f3]).into(),
        }
    }

    /// The 20 bytes of an entry of the 64-bit form.
    fn of_20(raw: &[u8; 20], order: ByteOrder) -> Self {
        let [t0, t1, y0, y1, c0, c1, c2, c3, c4, c5, c6, c7, field @ ..] = *raw;
        Self {
            tag: order.u16([t0, t1]),
            code: order.u16([y0, y1]),
            count: order.u64([c0, c1, c2, c3, c4, c5, c6, c7]),
            field,
            offset: order.u64(field),
        }
    }
}

/// The entry that `raw` writes in an IFD of the form `form`. `None` if that
/// form does not have its field type, if its length overflows its numbers, or if its
/// value is out of line and does not fit `inside` once the base is added to its
/// offset. `inside` is the block cut at the end of the file.
fn parse_entry(raw: &RawEntry, inside: &Block, form: Form) -> Option<Entry> {
    let field_type = FieldType::from_code(raw.code)
        .filter(|field_type| form == Form::Bits64 || !field_type.is_64_bit())?;
    let len = raw.count.checked_mul(field_type.size().into())?;
    if form == Form::Bits32 && len > u32::MAX.into() {
        return None;
    }
    let value = if len <= form.offset_len() {
        Value::Inline(raw.field)
    } else {
        let at = inside.at(raw.offset)?;
        if !inside.fits(at, len) {
            return None;
        }
        Value::At(at)
    };
    Some(Entry {
        tag: raw.tag,
        field_type,
        count: raw.count,
        len,
        value,
    })
}

impl Ifd {
    /// The field types whose values [`u32s`](Self::u32s) reads: SHORT, LONG
    /// and IFD. A caller that refuses a value by its count before reading
    /// it asks the same types.
    pub(crate) const U32S_TYPES: &[FieldType] =
        &[FieldType::Short, FieldType::Long, FieldType::Ifd];

    /// The field types whose values [`u64s`](Self::u64s) reads: those of
    /// [`U32S_TYPES`](Self::U32S_TYPES), LONG8 and IFD8.
    pub(crate) const U64S_TYPES: &[FieldType] = u64::TYPES;

    /// The absolute offset of the IFD: where its entry count is.
    pub(crate) fn offset(&self) -> u64 {
        self.offset
    }

    /// The block the IFD was read in, as given to [`parse_ifd`]: the base
    /// that the offsets written inside it count from, and the bounds that
    /// it and its values lie inside.
    pub(crate) fn block(&self) -> &Block {
        &self.block
    }

    /// The byte order of the IFD's numbers, the one it was read in.
    pub(crate) fn order(&self) -> ByteOrder {
        self.order
    }

    /// The number of entries that can be read; skipped entries are not
    /// counted.
    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether no entry can be read: every entry of the IFD was skipped.
    #[cfg(test)]
    pub(crate) fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The number of entries that [`parse_ifd`] skipped: 0 when it kept
    /// them all.
    pub(crate) fn invalid_entries(&self) -> u32 {
        // The cap on an IFD's entries is a `u32`.
        self.invalid_tags.len() as u32
    }

    /// Whether [`parse_ifd`] skipped an entry of tag `tag`, and kept none. The
    /// file then records something there that cannot be read, where a missing
    /// tag records nothing.
    pub(crate) fn has_only_invalid(&self, tag: u16) -> bool {
        self.entry(tag).is_none() && self.invalid_tags.contains(&tag)
    }

    /// Whether the file has an entry of tag `tag`, one that can be read or not:
    /// the opposite of a missing tag, which alone has the default that a
    /// specification gives.
    pub(crate) fn records(&self, tag: u16) -> bool {
        self.entry(tag).is_some() || self.has_only_invalid(tag)
    }

    /// The entries that can be read, in the order of the file.
    pub(crate) fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// The tags of the entries that can be read, in the order of the file,
    /// a repeated tag each time it appears.
    #[cfg(any(test, fuzzing))]
    pub(crate) fn tags(&self) -> impl Iterator<Item = u16> {
        self.entries.iter().map(|entry| entry.tag)
    }

    /// This IFD's entries, with those of `other` after them. A lookup by tag
    /// finds the first occurrence, so it finds this IFD's entry, and that of
    /// `other` for a tag this IFD does not hold.
    ///
    /// Both must be IFDs of one tree, so that both are read in one byte order
    /// and under one cap. Everything else the result says of itself, such as
    /// its offset, is this IFD's.
    pub(crate) fn followed_by(&self, other: &Ifd) -> Ifd {
        let mut both = self.clone();
        both.entries.extend_from_slice(&other.entries);
        both
    }

    /// The first entry with tag `tag`, if there is one that can be read.
    pub(crate) fn entry(&self, tag: u16) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.tag == tag)
    }

    /// The entry of tag `tag` when it has one of `types`; `None` when the
    /// tag is missing or has another type. Every reader of a value finds
    /// its entry with it: [`get`](Self::get) and [`held`](Self::held) by a
    /// rule's types, the accessors by their own.
    ///
    /// The entry is the tag's first occurrence, the one
    /// [`entry`](Self::entry) finds. When that one has another type, a
    /// later occurrence of an allowed type does not count: the lookups by
    /// tag always mean the first occurrence, and a value reader would read
    /// that one.
    fn entry_of_type(&self, tag: u16, types: &[FieldType]) -> Option<&Entry> {
        self.entry(tag)
            .filter(|entry| types.contains(&entry.field_type()))
    }

    /// The values of tag `tag`, widened to 32 bits, when its type is SHORT,
    /// LONG or IFD; `None` when the tag is missing or has another type.
    ///
    /// # Errors
    ///
    /// `LimitExceeded` if the value is stored out of line and is longer than
    /// the cap the IFD was read under ([`parse_ifd`]), at the value's
    /// offset; `Io` if the reader fails.
    pub(crate) fn u32s<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
        tag: u16,
    ) -> Result<Option<Vec<u32>>> {
        let Some((entry, bytes)) = self.value(src, tag, Self::U32S_TYPES)? else {
            return Ok(None);
        };
        let order = self.order;
        let values = if entry.field_type() == FieldType::Short {
            let (shorts, _) = bytes.as_chunks::<2>();
            shorts.iter().map(|&v| u32::from(order.u16(v))).collect()
        } else {
            let (longs, _) = bytes.as_chunks::<4>();
            longs.iter().map(|&v| order.u32(v)).collect()
        };
        Ok(Some(values))
    }

    /// The values of tag `tag`, widened to 64 bits, when its type is SHORT,
    /// LONG, IFD, LONG8 or IFD8: a list of offsets, or of lengths, which the
    /// 64-bit form of TIFF may write in 64 bits. `None` when the tag is missing
    /// or has another type.
    ///
    /// # Errors
    ///
    /// As for [`u32s`](Self::u32s).
    pub(crate) fn u64s<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
        tag: u16,
    ) -> Result<Option<Vec<u64>>> {
        let Some((entry, bytes)) = self.value(src, tag, Self::U64S_TYPES)? else {
            return Ok(None);
        };
        let order = self.order;
        // Each iterator knows its length, so the vector takes no more than its
        // numbers do.
        let values = match entry.field_type() {
            FieldType::Short => {
                let (shorts, _) = bytes.as_chunks::<2>();
                shorts.iter().map(|&v| order.u16(v).into()).collect()
            }
            FieldType::Long | FieldType::Ifd => {
                let (longs, _) = bytes.as_chunks::<4>();
                longs.iter().map(|&v| order.u32(v).into()).collect()
            }
            _ => {
                let (long8s, _) = bytes.as_chunks::<8>();
                long8s.iter().map(|&v| order.u64(v)).collect()
            }
        };
        Ok(Some(values))
    }

    /// The bytes of the tag `rule` names, when its entry has one of the
    /// rule's types; `None` when the tag is missing or has another type.
    ///
    /// For a value the caller cannot go on without, whose cap is then the
    /// caller's error. [`get`](Self::get) reads by the same rule, and takes
    /// a value over the cap for a missing one.
    ///
    /// # Errors
    ///
    /// As for [`u32s`](Self::u32s).
    pub(crate) fn bytes<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
        rule: Rule<Vec<u8>>,
    ) -> Result<Option<Vec<u8>>> {
        let value = self.value(src, rule.tag(), rule.types())?;
        Ok(value.map(|(_, bytes)| bytes))
    }

    /// The first value of tag `tag`, widened to 32 bits, when its type is
    /// SHORT, LONG or IFD; `None` when the tag is missing, has another type
    /// or has no values.
    ///
    /// The first value is read alone, as a [`First`](super::rule::First)
    /// rule reads it: the other values are neither read nor checked, and
    /// the value is never refused for its length as [`u32s`](Self::u32s)
    /// refuses it.
    ///
    /// Only the tests and the fuzz entry read a number this way: the
    /// readers read each number by a rule, of its type and count.
    ///
    /// # Errors
    ///
    /// `Io` if the reader fails: the value lies inside the file, as every
    /// kept entry's does, so nothing else can go wrong.
    #[cfg(any(test, fuzzing))]
    pub(crate) fn u32<R: Read + Seek>(&self, src: &mut Source<R>, tag: u16) -> Result<Option<u32>> {
        let Some(entry) = self.entry_of_type(tag, u32::TYPES) else {
            return Ok(None);
        };
        if entry.count == 0 {
            return Ok(None);
        }
        let bytes = entry.read_first(src)?;
        Ok(u32::decode(entry.field_type, &bytes, self.order))
    }

    /// The text of tag `tag`, when its type is ASCII; `None` when the tag is
    /// missing or has another type.
    ///
    /// The text ends at the first NUL, or with the value when there is none.
    /// Bytes that are not UTF-8 become U+FFFD; spaces are kept, for the
    /// caller to trim.
    ///
    /// Only the tests read text this way, as a `String`: the readers read
    /// text by a [`Text`](super::rule::Text) rule, and clean the bytes
    /// themselves.
    ///
    /// # Errors
    ///
    /// As for [`u32s`](Self::u32s).
    #[cfg(test)]
    pub(crate) fn ascii<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
        tag: u16,
    ) -> Result<Option<String>> {
        Ok(self
            .text_of_type(src, tag, &[FieldType::Ascii])?
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned()))
    }

    /// The text of tag `tag` as the file stores it, when its type is ASCII
    /// or UTF-8, the two types Exif 3.1 allows for many of its texts, such
    /// as the Make. `None` when the tag is missing or has another type.
    /// Format detection reads the Make this way; the readers read text by a
    /// [`Text`](super::rule::Text) rule.
    ///
    /// The bytes end at the first NUL, or with the value when there is
    /// none. Bytes that are not UTF-8 are kept as they are, whatever the
    /// type says.
    ///
    /// # Errors
    ///
    /// As for [`u32s`](Self::u32s).
    pub(crate) fn text_bytes<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
        tag: u16,
    ) -> Result<Option<Vec<u8>>> {
        self.text_of_type(src, tag, &[FieldType::Ascii, FieldType::Utf8])
    }

    /// The bytes of tag `tag` up to the first NUL, when its type is one of
    /// `types`: what [`text_bytes`](Self::text_bytes) reads, and `ascii` in
    /// the tests. `None` when the tag is missing or has another type.
    fn text_of_type<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
        tag: u16,
        types: &[FieldType],
    ) -> Result<Option<Vec<u8>>> {
        let Some((_, mut bytes)) = self.value(src, tag, types)? else {
            return Ok(None);
        };
        if let Some(nul) = bytes.iter().position(|&b| b == 0) {
            bytes.truncate(nul);
        }
        Ok(Some(bytes))
    }

    /// The first `len` bytes of tag `tag`'s value, or the whole value when
    /// it is shorter, when its type is UNDEFINED or BYTE: the head of a
    /// record, such as a version and the few bytes after it. `None` when
    /// the tag is missing or has another type.
    ///
    /// At most `len` bytes are read and allocated, and never more than the
    /// cap the IFD was read under: the head of a value longer than the cap
    /// is read, cut at the cap.
    ///
    /// # Errors
    ///
    /// `Io` if the reader fails: the value lies inside the file, as every
    /// kept entry's does, so nothing else can go wrong.
    pub(crate) fn head<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
        tag: u16,
        len: u64,
    ) -> Result<Option<Vec<u8>>> {
        let Some(entry) = self.entry_of_type(tag, &[FieldType::Undefined, FieldType::Byte]) else {
            return Ok(None);
        };
        skip_damage(entry.read_head(src, len.min(self.value_cap)))
    }

    /// The `len` bytes of tag `tag`'s value from its byte `at` on, when
    /// its type is UNDEFINED or BYTE: a part of a record, such as a field
    /// that an offset in the record's head points at. `None` when the tag
    /// is missing or has another type, and when the value ends before the
    /// part does.
    ///
    /// Only those `len` bytes are read and allocated, wherever in the
    /// value they lie, and never more than the cap the IFD was read
    /// under: a part longer than the cap is `None`, since a part cut
    /// short is not the part asked for.
    ///
    /// # Errors
    ///
    /// `Io` if the reader fails: the part lies inside the value, which
    /// lies inside the file, as every kept entry's does, so nothing else
    /// can go wrong.
    pub(crate) fn part<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
        tag: u16,
        at: u64,
        len: u64,
    ) -> Result<Option<Vec<u8>>> {
        let Some(entry) = self.entry_of_type(tag, &[FieldType::Undefined, FieldType::Byte]) else {
            return Ok(None);
        };
        let within_value = at.checked_add(len).is_some_and(|end| end <= entry.len);
        if !within_value || len > self.value_cap {
            return Ok(None);
        }
        skip_damage(entry.read_part(src, at, len))
    }

    /// The value of the tag `rule` names, in the rule's shape, when its
    /// entry has one of the rule's types and a count the shape takes.
    /// `None` when the tag is missing, has another type or another count,
    /// or its value cannot be read. The type and the count are checked
    /// before anything is read, so a tag that breaks its rule costs no
    /// read, however long its value.
    ///
    /// The value is read under the cap the IFD was read under, and a longer
    /// one is damage, `None`. A [`First`](super::rule::First) rule reads
    /// only the first value, whatever the count and the cap. A rule whose
    /// value always fits in the entry is a [`Held`], read by
    /// [`held`](Self::held) with no source.
    ///
    /// # Errors
    ///
    /// `Io` if the reader fails: anything else wrong with the value is
    /// damage in the file, and costs only that value.
    pub(crate) fn get<R: Read + Seek, S: Shape>(
        &self,
        src: &mut Source<R>,
        rule: Rule<S>,
    ) -> Result<Option<S::Output>> {
        let Some(entry) = self.entry_of_type(rule.tag(), rule.types()) else {
            return Ok(None);
        };
        if !S::takes(entry.count) {
            return Ok(None);
        }
        let bytes = if S::FIRST_ONLY {
            entry.read_first(src)
        } else {
            entry.read(src, self.value_cap)
        };
        let Some(bytes) = skip_damage(bytes)? else {
            return Ok(None);
        };
        Ok(S::decode(entry.field_type, bytes, self.order))
    }

    /// The value of the tag `rule` names, in the rule's shape, when its
    /// entry has one of the rule's types and a count the shape takes.
    /// `None` when the tag is missing or has another type or count.
    ///
    /// A [`Held`] rule's value is never longer than the field of an entry,
    /// which [`Held::new`] checks when the rule is declared. The entry holds
    /// such a value itself. So this reads nothing from the file, takes
    /// no source and cannot fail.
    pub(crate) fn held<S: Shape>(&self, rule: Held<S>) -> Option<S::Output> {
        let entry = self.entry_of_type(rule.tag(), rule.types())?;
        if !S::takes(entry.count) {
            return None;
        }
        let Value::Inline(field) = entry.value else {
            return None;
        };
        let len = usize::try_from(entry.len).ok()?;
        S::decode(entry.field_type, field.get(..len)?.to_vec(), self.order)
    }

    /// The first entry with tag `tag` and its value's bytes, when its type is
    /// one of `types`, read under the cap the IFD was read under.
    fn value<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
        tag: u16,
        types: &[FieldType],
    ) -> Result<Option<(&Entry, Vec<u8>)>> {
        let Some(entry) = self.entry_of_type(tag, types) else {
            return Ok(None);
        };
        let bytes = entry.read(src, self.value_cap)?;
        Ok(Some((entry, bytes)))
    }
}

impl Entry {
    /// The entry's tag.
    pub(crate) fn tag(&self) -> u16 {
        self.tag
    }

    /// The entry's field type.
    pub(crate) fn field_type(&self) -> FieldType {
        self.field_type
    }

    /// The number of values, as written.
    pub(crate) fn count(&self) -> u64 {
        self.count
    }

    /// The absolute offset of the value, when it is longer than the entry's
    /// value field and so stored out of line; `None` when it is in the entry.
    /// The field takes four bytes, or eight in the 64-bit form of TIFF.
    ///
    /// The value's bytes, from this offset, lie inside the IFD's block and
    /// the file.
    pub(crate) fn value_offset(&self) -> Option<u64> {
        match self.value {
            Value::Inline(_) => None,
            Value::At(at) => Some(at),
        }
    }

    /// The length of the value in bytes: its count times the size of its
    /// type, which the entry was checked not to overflow when it was read.
    pub(crate) fn value_len(&self) -> u64 {
        self.len
    }

    /// Where the bytes of the entry's value lie in the file, from the
    /// value's offset to its end, when the value is made of bytes, such as
    /// a MakerNote. `None` unless the entry's type is UNDEFINED or BYTE and
    /// its value is stored out of line, as one longer than eight bytes
    /// always is, and one longer than four in the 32-bit form of TIFF.
    ///
    /// The value of a kept entry lies inside its IFD's block and the file,
    /// so the range does too.
    pub(crate) fn byte_range(&self) -> Option<Range<u64>> {
        if !matches!(self.field_type, FieldType::Undefined | FieldType::Byte) {
            return None;
        }
        let start = self.value_offset()?;
        let end = start.checked_add(self.value_len())?;
        Some(start..end)
    }

    /// The bytes of the entry's value, as the file stores them, from `src`,
    /// the source its IFD was read from: what every value reader of an
    /// [`Ifd`] reads, and the raw view's values too.
    ///
    /// A value held in the entry itself, at most eight bytes, is served from
    /// the entry without touching `src`, and never refused. A value stored
    /// out of line is read only when its length is at most `cap` bytes, so
    /// the most this allocates is `cap` bytes, or eight.
    ///
    /// # Errors
    ///
    /// - `LimitExceeded` at the value's offset, before anything is read, if
    ///   the value is stored out of line and is longer than `cap`;
    /// - `Malformed` if the value does not lie inside the file `src` reads,
    ///   which cannot happen for the source the entry was read from;
    /// - `Io` if the reader fails, as it does when the file has shrunk
    ///   since its length was taken.
    pub(crate) fn read<R: Read + Seek>(&self, src: &mut Source<R>, cap: u64) -> Result<Vec<u8>> {
        match self.value {
            Value::Inline(field) => Ok(held(field, self.len)),
            Value::At(at) => {
                if self.len > cap {
                    return Err(Error::limit(
                        "a tag value is longer than the limit allows",
                        at,
                    ));
                }
                src.bytes(at, self.len)
            }
        }
    }

    /// The bytes of the entry's first value alone, from `src`, the source
    /// its IFD was read from: one value's size, at most eight bytes, never
    /// refused for a cap. None when the entry has no values.
    ///
    /// # Errors
    ///
    /// As for [`read`](Self::read), but never `LimitExceeded`.
    fn read_first<R: Read + Seek>(&self, src: &mut Source<R>) -> Result<Vec<u8>> {
        let len = u64::from(self.field_type.size()).min(self.len);
        match self.value {
            Value::Inline(field) => Ok(held(field, len)),
            Value::At(at) => src.bytes(at, len),
        }
    }

    /// The first `len` bytes of the entry's value, or all of them when it
    /// is shorter, from `src`, the source its IFD was read from: at most
    /// `len` bytes, never refused for a cap.
    ///
    /// # Errors
    ///
    /// As for [`read`](Self::read), but never `LimitExceeded`.
    fn read_head<R: Read + Seek>(&self, src: &mut Source<R>, len: u64) -> Result<Vec<u8>> {
        let len = len.min(self.len);
        match self.value {
            Value::Inline(field) => Ok(held(field, len)),
            Value::At(at) => src.bytes(at, len),
        }
    }

    /// The `len` bytes of the entry's value from its byte `at` on, from
    /// `src`, the source its IFD was read from. The caller has checked
    /// that the value holds them: `at + len` is at most its length.
    ///
    /// # Errors
    ///
    /// As for [`read`](Self::read), but never `LimitExceeded`.
    fn read_part<R: Read + Seek>(&self, src: &mut Source<R>, at: u64, len: u64) -> Result<Vec<u8>> {
        match self.value {
            Value::Inline(field) => {
                let mut bytes = held(field, at.saturating_add(len));
                // At most 8 for an inline value, so this only shortens.
                bytes.drain(..usize::try_from(at).unwrap_or(usize::MAX).min(bytes.len()));
                Ok(bytes)
            }
            Value::At(start) => src.bytes(start + at, len),
        }
    }

    /// The bytes of the value the entry holds itself, at most eight, with
    /// no source to read from; `None` when the value is stored out of
    /// line.
    ///
    /// This is what [`read`](Self::read) gives for such a value, for a
    /// caller that has no source at hand, or would rather not wait for one.
    pub(crate) fn held_bytes(&self) -> Option<Vec<u8>> {
        match self.value {
            Value::Inline(field) => Some(held(field, self.len)),
            Value::At(_) => None,
        }
    }
}

/// The first `len` bytes of `field`, the value field of an entry that
/// holds its value itself.
fn held(field: [u8; 8], len: u64) -> Vec<u8> {
    let mut bytes = field.to_vec();
    // At most 8 for an inline value, so this only shortens.
    bytes.truncate(usize::try_from(len).unwrap_or(usize::MAX));
    bytes
}

#[cfg(test)]
mod tests;
