// SPDX-License-Identifier: GPL-3.0-or-later

//! Tag rules: what type and count a tag's value must have to be read.
//!
//! A [`Rule`] names a tag and the field types its value may have. It is
//! declared once, beside the tag's number, and
//! [`Ifd::get`](super::Ifd::get) reads every rule the same way (ADR011). A
//! [`Held`] is a rule whose value always fits in the entry's own field,
//! which [`Ifd::held`](super::Ifd::held) reads with no source and no error.
//!
//! A rule's type parameter is its shape: how many values it takes, and what
//! a reader gets.
//!
//! | Shape | Count | A reader gets |
//! |---|---|---|
//! | `[T; N]` | exactly `N` | the `N` values |
//! | `Vec<T>` | any, zero included | every value |
//! | [`First<T>`] | one or more | the first value, read alone |
//! | [`Text`] | any | the bytes before the first NUL |
//!
//! `T` is an [`Element`], read from these field types:
//!
//! | Element | Field types |
//! |---|---|
//! | `u8` | BYTE, UNDEFINED |
//! | `u32` | SHORT, LONG, IFD, a SHORT widened |
//! | `u64` | SHORT, LONG, IFD, LONG8, IFD8, each widened: an offset or a length |
//! | `i16` | SSHORT |
//! | `i32` | SLONG |
//! | [`Rational`] | RATIONAL |
//! | [`SignedRational`] | SRATIONAL |
//!
//! [`Text`] is read from ASCII and UTF-8. These are the forms the raw
//! view's values take too ([`crate::entries::Value`]), and [`fraction`]
//! splits the bytes of a fraction for both.
//!
//! A rule may name only types its shape is read from: a rule of `u32`s
//! cannot name RATIONAL. [`Rule::new`] checks this, and [`Held::new`] also
//! checks that the value fits in its entry. Both are `const fn`, and every
//! reader declares its rules as `const` items, so a reader's rule that
//! fails a check stops the build. The checks, [`decodes_to`] and
//! [`fits_in_entry`], are functions of their own so that the tests can
//! evaluate them at compile time.

use std::marker::PhantomData;

use super::FieldType;
use crate::io::ByteOrder;
use crate::rational::{Rational, SignedRational};

/// The rule of a tag: its number, and the field types its value may have,
/// in the shape `S`.
///
/// Declared as a `const` item beside the tag's number, so that
/// [`new`](Self::new)'s check runs at compile time. Read by
/// [`Ifd::get`](super::Ifd::get).
pub(crate) struct Rule<S: Shape> {
    tag: u16,
    types: &'static [FieldType],
    shape: PhantomData<fn() -> S>,
}

/// The rule of a tag whose value always fits in the entry's own field, such
/// as one SHORT or four BYTEs. The field takes four bytes, and eight in the
/// 64-bit form of TIFF, so one LONG8, which only that form has, fits too.
///
/// Such a value is never stored elsewhere in the file, so reading it needs
/// no source and cannot fail. Read by [`Ifd::held`](super::Ifd::held).
pub(crate) struct Held<S: Shape>(Rule<S>);

// A derive would ask `S: Copy`, and a `Vec<T>` shape is not.
impl<S: Shape> Clone for Rule<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S: Shape> Copy for Rule<S> {}

impl<S: Shape> Clone for Held<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S: Shape> Copy for Held<S> {}

impl<S: Shape> Rule<S> {
    /// The rule of tag `tag`, whose value may have any of `types`.
    ///
    /// # Panics
    ///
    /// When `types` is empty, or names a type `S` is not read from
    /// ([`decodes_to`]). In a `const` item, as every reader's rule is, that
    /// panic stops the build.
    pub(crate) const fn new(tag: u16, types: &'static [FieldType]) -> Self {
        assert!(
            decodes_to(types, S::TYPES),
            "a rule names a type its shape is not read from"
        );
        Self {
            tag,
            types,
            shape: PhantomData,
        }
    }

    /// The tag's number.
    pub(crate) const fn tag(&self) -> u16 {
        self.tag
    }

    /// The field types the tag's value may have.
    pub(crate) const fn types(&self) -> &'static [FieldType] {
        self.types
    }
}

impl<S: Shape> Held<S> {
    /// The rule of tag `tag`, whose value may have any of `types` and always
    /// fits in the entry.
    ///
    /// # Panics
    ///
    /// As [`Rule::new`], and when a value of the shape and of one of `types`
    /// could be longer than the entry's field ([`fits_in_entry`]). In a `const`
    /// item, as every reader's rule is, that panic stops the build.
    pub(crate) const fn new(tag: u16, types: &'static [FieldType]) -> Self {
        let rule = Rule::new(tag, types);
        assert!(
            fits_in_entry(types, S::MAX_COUNT),
            "a held rule's value may not fit in its entry"
        );
        Self(rule)
    }

    /// The tag's number.
    pub(crate) const fn tag(&self) -> u16 {
        self.0.tag()
    }

    /// The field types the tag's value may have.
    pub(crate) const fn types(&self) -> &'static [FieldType] {
        self.0.types()
    }
}

/// Whether `types` names at least one type, and only types of `family`:
/// the check [`Rule::new`] makes, with `family` the shape's types.
const fn decodes_to(types: &[FieldType], family: &[FieldType]) -> bool {
    if types.is_empty() {
        return false;
    }
    let mut i = 0;
    while i < types.len() {
        let mut found = false;
        let mut j = 0;
        while j < family.len() {
            if types[i].to_code() == family[j].to_code() {
                found = true;
            }
            j += 1;
        }
        if !found {
            return false;
        }
        i += 1;
    }
    true
}

/// Whether a value of at most `max_count` values, each of one of `types`,
/// always fits in an entry's field: the check [`Held::new`] adds. The field
/// takes four bytes, or eight for a type that only the 64-bit form has.
/// `None` for `max_count` is a shape of any count, which never fits.
const fn fits_in_entry(types: &[FieldType], max_count: Option<u64>) -> bool {
    let Some(count) = max_count else {
        return false;
    };
    let mut i = 0;
    while i < types.len() {
        let field = if types[i].is_64_bit() { 8 } else { 4 };
        match count.checked_mul(types[i].size() as u64) {
            Some(len) if len <= field => {}
            _ => return false,
        }
        i += 1;
    }
    true
}

mod sealed {
    /// Keeps the shapes and elements to those this module defines.
    pub(crate) trait Sealed {}
}

/// The shape of a rule's value: which counts it takes, and how a reader
/// gets the value from its bytes. Implemented for `[T; N]`, `Vec<T>`,
/// [`First<T>`] and [`Text`] only.
pub(crate) trait Shape: sealed::Sealed {
    /// What a reader gets.
    type Output;

    /// The field types a value of this shape may be read from.
    const TYPES: &'static [FieldType];

    /// The most values the shape takes; `None` when it takes any count.
    const MAX_COUNT: Option<u64>;

    /// Whether only the first value is read, whatever the count.
    const FIRST_ONLY: bool;

    /// Whether an entry of `count` values has this shape.
    fn takes(count: u64) -> bool;

    /// The value that `bytes`, values of `field_type` in byte order `order`,
    /// hold: all of them, or the first alone when
    /// [`FIRST_ONLY`](Self::FIRST_ONLY). `None` when the bytes do not hold
    /// a whole value, which cannot happen for the bytes of an entry whose
    /// count [`takes`](Self::takes) took. The bytes are given owned, so
    /// that a shape of bytes keeps them rather than copy them.
    fn decode(field_type: FieldType, bytes: Vec<u8>, order: ByteOrder) -> Option<Self::Output>;
}

/// The value of a rule's element, one of the numbers or fractions a field
/// type holds. Implemented for `u8`, `u32`, `u64`, `i16`, `i32`, [`Rational`]
/// and [`SignedRational`] only.
pub(crate) trait Element: sealed::Sealed + Sized {
    /// The field types the element is read from.
    const TYPES: &'static [FieldType];

    /// The element that `bytes`, one value of `field_type` in byte order
    /// `order`, hold; `None` when they are not one value of that type.
    fn decode(field_type: FieldType, bytes: &[u8], order: ByteOrder) -> Option<Self>;

    /// Every element that `bytes`, values of `field_type` in byte order
    /// `order`, hold; `None` when they are not a whole number of values.
    fn decode_all(field_type: FieldType, bytes: Vec<u8>, order: ByteOrder) -> Option<Vec<Self>> {
        let size = usize::try_from(field_type.size()).ok()?;
        let chunks = bytes.chunks_exact(size);
        if !chunks.remainder().is_empty() {
            return None;
        }
        chunks
            .map(|value| Self::decode(field_type, value, order))
            .collect()
    }
}

/// The shape of a rule whose tag holds one value or more, of which only the
/// first is read: the 2 bytes of a SHORT, say, wherever the others lie.
///
/// A tag of one number that the file gives many values thus costs no more
/// than one, and is never refused for its length.
pub(crate) struct First<T>(PhantomData<fn() -> T>);

/// The shape of a text rule: the bytes of an ASCII or UTF-8 value before
/// its first NUL, or all of them when there is none.
///
/// The bytes are kept as stored, valid UTF-8 or not, for the reader to
/// clean.
pub(crate) enum Text {}

impl<T: Element, const N: usize> sealed::Sealed for [T; N] {}

impl<T: Element, const N: usize> Shape for [T; N] {
    type Output = Self;
    const TYPES: &'static [FieldType] = T::TYPES;
    const MAX_COUNT: Option<u64> = Some(N as u64);
    const FIRST_ONLY: bool = false;

    fn takes(count: u64) -> bool {
        usize::try_from(count).is_ok_and(|count| count == N)
    }

    fn decode(field_type: FieldType, bytes: Vec<u8>, order: ByteOrder) -> Option<Self> {
        T::decode_all(field_type, bytes, order)?.try_into().ok()
    }
}

impl<T: Element> sealed::Sealed for Vec<T> {}

impl<T: Element> Shape for Vec<T> {
    type Output = Self;
    const TYPES: &'static [FieldType] = T::TYPES;
    const MAX_COUNT: Option<u64> = None;
    const FIRST_ONLY: bool = false;

    fn takes(_count: u64) -> bool {
        true
    }

    fn decode(field_type: FieldType, bytes: Vec<u8>, order: ByteOrder) -> Option<Self> {
        T::decode_all(field_type, bytes, order)
    }
}

impl<T: Element> sealed::Sealed for First<T> {}

impl<T: Element> Shape for First<T> {
    type Output = T;
    const TYPES: &'static [FieldType] = T::TYPES;
    const MAX_COUNT: Option<u64> = None;
    const FIRST_ONLY: bool = true;

    fn takes(count: u64) -> bool {
        count > 0
    }

    fn decode(field_type: FieldType, bytes: Vec<u8>, order: ByteOrder) -> Option<T> {
        let size = usize::try_from(field_type.size()).ok()?;
        T::decode(field_type, bytes.get(..size)?, order)
    }
}

impl sealed::Sealed for Text {}

impl Shape for Text {
    type Output = Vec<u8>;
    const TYPES: &'static [FieldType] = &[FieldType::Ascii, FieldType::Utf8];
    const MAX_COUNT: Option<u64> = None;
    const FIRST_ONLY: bool = false;

    fn takes(_count: u64) -> bool {
        true
    }

    fn decode(_field_type: FieldType, mut bytes: Vec<u8>, _order: ByteOrder) -> Option<Vec<u8>> {
        if let Some(nul) = bytes.iter().position(|&b| b == 0) {
            bytes.truncate(nul);
        }
        Some(bytes)
    }
}

impl sealed::Sealed for u8 {}

impl Element for u8 {
    const TYPES: &'static [FieldType] = &[FieldType::Byte, FieldType::Undefined];

    fn decode(_field_type: FieldType, bytes: &[u8], _order: ByteOrder) -> Option<Self> {
        let &[byte] = bytes else {
            return None;
        };
        Some(byte)
    }

    /// The bytes themselves, one element each: nothing to decode.
    fn decode_all(_field_type: FieldType, bytes: Vec<u8>, _order: ByteOrder) -> Option<Vec<u8>> {
        Some(bytes)
    }
}

impl sealed::Sealed for u32 {}

impl Element for u32 {
    const TYPES: &'static [FieldType] = &[FieldType::Short, FieldType::Long, FieldType::Ifd];

    fn decode(field_type: FieldType, bytes: &[u8], order: ByteOrder) -> Option<Self> {
        if field_type == FieldType::Short {
            Some(u32::from(order.u16(bytes.try_into().ok()?)))
        } else {
            Some(order.u32(bytes.try_into().ok()?))
        }
    }
}

impl sealed::Sealed for u64 {}

/// An offset or a length, which the 64-bit form of TIFF writes in 64 bits, or
/// in fewer.
impl Element for u64 {
    const TYPES: &'static [FieldType] = &[
        FieldType::Short,
        FieldType::Long,
        FieldType::Ifd,
        FieldType::Long8,
        FieldType::Ifd8,
    ];

    fn decode(field_type: FieldType, bytes: &[u8], order: ByteOrder) -> Option<Self> {
        if field_type.is_64_bit() {
            Some(order.u64(bytes.try_into().ok()?))
        } else {
            u32::decode(field_type, bytes, order).map(u64::from)
        }
    }
}

impl sealed::Sealed for i16 {}

impl Element for i16 {
    const TYPES: &'static [FieldType] = &[FieldType::SShort];

    fn decode(_field_type: FieldType, bytes: &[u8], order: ByteOrder) -> Option<Self> {
        Some(order.u16(bytes.try_into().ok()?).cast_signed())
    }
}

impl sealed::Sealed for i32 {}

impl Element for i32 {
    const TYPES: &'static [FieldType] = &[FieldType::SLong];

    fn decode(_field_type: FieldType, bytes: &[u8], order: ByteOrder) -> Option<Self> {
        Some(order.u32(bytes.try_into().ok()?).cast_signed())
    }
}

/// The two numbers of a RATIONAL or SRATIONAL value that `bytes` hold in
/// byte order `order`, numerator first, as stored: two LONGs, or two
/// SLONGs for an SRATIONAL (TIFF 6.0, Section 2, pp. 15 to 16).
///
/// Both come back unsigned. A caller reading an SRATIONAL takes each sign
/// from its number's own bits, with `cast_signed`. Neither number is
/// judged: a zero denominator is kept.
pub(crate) fn fraction(bytes: [u8; 8], order: ByteOrder) -> (u32, u32) {
    let [n0, n1, n2, n3, d0, d1, d2, d3] = bytes;
    (order.u32([n0, n1, n2, n3]), order.u32([d0, d1, d2, d3]))
}

impl sealed::Sealed for Rational {}

impl Element for Rational {
    const TYPES: &'static [FieldType] = &[FieldType::Rational];

    /// The fraction as stored ([`fraction`]): a zero denominator is kept,
    /// for the reader to judge.
    fn decode(_field_type: FieldType, bytes: &[u8], order: ByteOrder) -> Option<Self> {
        let (numerator, denominator) = fraction(bytes.try_into().ok()?, order);
        Some(Rational {
            numerator,
            denominator,
        })
    }
}

impl sealed::Sealed for SignedRational {}

impl Element for SignedRational {
    const TYPES: &'static [FieldType] = &[FieldType::SRational];

    /// The fraction as stored ([`fraction`]), each sign on the number that
    /// carries it: a zero denominator is kept, for the reader to judge.
    fn decode(_field_type: FieldType, bytes: &[u8], order: ByteOrder) -> Option<Self> {
        let (numerator, denominator) = fraction(bytes.try_into().ok()?, order);
        Some(SignedRational {
            numerator: numerator.cast_signed(),
            denominator: denominator.cast_signed(),
        })
    }
}

#[cfg(test)]
mod tests;
