// SPDX-License-Identifier: GPL-3.0-or-later

//! A short text form of a [`Value`], for people to read: [`ValueDisplay`],
//! which [`Value::display`] gives.
//!
//! A value may hold a version of four bytes or a table of a megabyte, so
//! the form is cut after a few values and gives the length of the rest.
//! It is written straight to the formatter, a value at a time, and never
//! built as a string: printing a value of a megabyte costs what printing
//! its first values does, plus a pass over text to count its characters.

use std::fmt::{self, Write as _};

use super::Value;
use crate::text::trim;

/// How many numbers, fractions or bytes are written when no precision is
/// given.
const VALUES: usize = 16;

/// How many characters of text are written when no precision is given.
const CHARACTERS: usize = 80;

/// A short form of a [`Value`] for people to read, which `{}` prints;
/// [`Value::display`] gives one.
///
/// | Type | Form |
/// |---|---|
/// | ASCII, UTF-8 | the text as [`Value::to_text`] cleans it, each control character as [`char::escape_debug`] writes it, such as `\n`; nothing when it cleans to nothing |
/// | BYTE, SBYTE, SHORT, SSHORT, LONG, SLONG, IFD, LONG8, SLONG8, IFD8 | each number in decimal |
/// | FLOAT, DOUBLE | each number as Rust's `{}` writes it |
/// | RATIONAL, SRATIONAL | each fraction as its own `Display` writes it, such as `28/10` |
/// | UNDEFINED | each byte as two lowercase hexadecimal digits |
///
/// One space separates values. At most 16 numbers, fractions or bytes
/// are written, and 80 characters of text. When more remain, an ellipsis
/// and the length of the whole follow: `… (65432 bytes)` for UNDEFINED,
/// `… (3000 characters)` of cleaned text and `… (512 values)` for the
/// rest. A value with no values writes nothing.
///
/// A precision sets the number written: `{:.4}` writes 4 values, or 4
/// characters of text, and `{:.0}` only the length. Width, fill and
/// alignment are not applied.
///
/// The form is for people to read, as `Debug`'s is, and may change in any
/// release. A program that needs the values matches on the variant of
/// [`Value`].
///
/// # Examples
///
/// ```
/// use raw_files::Value;
///
/// let version = Value::Byte(vec![2, 3, 0, 0]);
/// assert_eq!(version.display().to_string(), "2 3 0 0");
///
/// let curve = Value::Short((0..1000).collect());
/// assert_eq!(format!("{:.3}", curve.display()), "0 1 2 … (1000 values)");
///
/// let comment = Value::Ascii(b"Shot at dawn from the north ridge\0".to_vec());
/// assert_eq!(format!("{:.7}", comment.display()), "Shot at … (33 characters)");
/// ```
#[derive(Clone, Copy, Debug)]
pub struct ValueDisplay<'a> {
    value: &'a Value,
}

impl<'a> ValueDisplay<'a> {
    /// The short form of `value`.
    pub(super) fn new(value: &'a Value) -> Self {
        Self { value }
    }
}

impl fmt::Display for ValueDisplay<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let values = f.precision().unwrap_or(VALUES);
        match self.value {
            Value::Ascii(bytes) | Value::Utf8(bytes) => {
                text(f, bytes, f.precision().unwrap_or(CHARACTERS))
            }
            Value::Byte(v) => numbers(f, v, values),
            Value::SByte(v) => numbers(f, v, values),
            Value::Short(v) => numbers(f, v, values),
            Value::SShort(v) => numbers(f, v, values),
            Value::Long(v) | Value::Ifd(v) => numbers(f, v, values),
            Value::Long8(v) | Value::Ifd8(v) => numbers(f, v, values),
            Value::SLong8(v) => numbers(f, v, values),
            Value::SLong(v) => numbers(f, v, values),
            Value::Float(v) => numbers(f, v, values),
            Value::Double(v) => numbers(f, v, values),
            Value::Rational(v) => numbers(f, v, values),
            Value::SRational(v) => numbers(f, v, values),
            Value::Undefined(v) => list(f, v, values, "byte", |f, b| write!(f, "{b:02x}")),
        }
    }
}

/// Writes the first `max` of `items`, each as its own `Display` writes
/// it, as [`list`] does.
///
/// Each is written with `write!`, which formats it afresh: the precision
/// that chose `max` is never passed on to a number or a fraction.
fn numbers<T: fmt::Display>(f: &mut fmt::Formatter<'_>, items: &[T], max: usize) -> fmt::Result {
    list(f, items, max, "value", |f, n| write!(f, "{n}"))
}

/// Writes the first `max` of `items`, one space between, each by `write`;
/// then, when more remain, an ellipsis and how many there are in all,
/// counted in `unit`.
fn list<T>(
    f: &mut fmt::Formatter<'_>,
    items: &[T],
    max: usize,
    unit: &str,
    mut write: impl FnMut(&mut fmt::Formatter<'_>, &T) -> fmt::Result,
) -> fmt::Result {
    for (i, item) in items.iter().take(max).enumerate() {
        if i > 0 {
            f.write_char(' ')?;
        }
        write(f, item)?;
    }
    let written = max.min(items.len());
    rest(f, written, items.len(), unit, written > 0)
}

/// Writes the first `max` characters of the text `bytes` holds, cleaned
/// as [`Value::to_text`] cleans it; then, when more remain, an ellipsis and
/// how many characters there are in all.
///
/// A control character is written as [`char::escape_debug`] writes it,
/// such as `\n`, so a newline or an escape sequence in a file's text
/// neither breaks the line it is printed on nor reaches a terminal.
/// Bytes that are not UTF-8 become U+FFFD where
/// [`String::from_utf8_lossy`] puts one. Either counts as one character.
fn text(f: &mut fmt::Formatter<'_>, bytes: &[u8], max: usize) -> fmt::Result {
    let mut written = 0;
    let mut total = 0;
    let mut last = None;
    for chunk in trim(bytes).utf8_chunks() {
        let invalid = (!chunk.invalid().is_empty()).then_some(char::REPLACEMENT_CHARACTER);
        if written >= max {
            total += chunk.valid().chars().count() + usize::from(invalid.is_some());
            continue;
        }
        for c in chunk.valid().chars().chain(invalid) {
            if written < max {
                if c.is_control() {
                    write!(f, "{}", c.escape_debug())?;
                } else {
                    f.write_char(c)?;
                }
                written += 1;
                last = Some(c);
            }
            total += 1;
        }
    }
    // A text cut after a space has its space before the ellipsis already.
    let space = last.is_some_and(|c| c != ' ');
    rest(f, written, total, "character", space)
}

/// Writes, when `written` of `total` leaves some out, an ellipsis and
/// `total` counted in `unit`, after a space when `space` asks for one.
fn rest(
    f: &mut fmt::Formatter<'_>,
    written: usize,
    total: usize,
    unit: &str,
    space: bool,
) -> fmt::Result {
    if written >= total {
        return Ok(());
    }
    if space {
        f.write_char(' ')?;
    }
    let plural = if total == 1 { "" } else { "s" };
    write!(f, "… ({total} {unit}{plural})")
}

#[cfg(test)]
mod tests;
