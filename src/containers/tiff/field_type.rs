// SPDX-License-Identifier: GPL-3.0-or-later

//! The TIFF field types: what kind of value an entry of an IFD holds, and
//! how many bytes one value takes.
//!
//! A reader names the types it takes as [`FieldType`]s, not as codes, so
//! that a type cannot stand where a tag is wanted. The types are those of
//! TIFF 6.0 (codes 1 to 12), TIFF Technical Note 1 (13), the 64-bit form of
//! TIFF (16 to 18) and Exif 3.0 (129, text in UTF-8).
//!
//! `FieldType` is public: the raw view gives every entry's type as one,
//! and `entries` and the crate's root re-export it from here.

use std::fmt;

/// How an entry's values are stored: what one value is and how many bytes
/// it takes.
///
/// TIFF 6.0 defines the first twelve; [`Ifd`](Self::Ifd) is the type
/// Adobe's PageMaker 6.0 TIFF Technical Notes define for the offsets of
/// other directories, and [`Utf8`](Self::Utf8) is Exif's type for text in
/// UTF-8. [`Long8`](Self::Long8), [`SLong8`](Self::SLong8) and
/// [`Ifd8`](Self::Ifd8) are those that the 64-bit form of TIFF, BigTIFF, adds. Only
/// a DNG file in that form has them: an entry of one in another file is left out,
/// as one of an unknown type is.
///
/// New variants may be added if a standard defines more types.
///
/// `Display` writes the type's [`name`](Self::name) as the specification
/// that defines it writes it, such as "SHORT", "IFD" or "UTF-8". The DNG
/// specification, which allows the 64-bit form, describes its three types and
/// does not name them. Their names are those of BigTIFF's own design.
///
/// # Examples
///
/// An entry's type and count give the length of its value, and whether it
/// fits in the entry itself, which holds four bytes, or eight in the 64-bit form
/// of TIFF, or lies elsewhere in the file:
///
/// ```
/// use raw_files::FieldType;
///
/// assert_eq!(FieldType::from_code(5), Some(FieldType::Rational));
/// assert_eq!(FieldType::Rational.to_string(), "RATIONAL");
/// // Three RATIONALs, such as GPS latitude's degrees, minutes and
/// // seconds, take 24 bytes: too many to fit in the entry.
/// assert_eq!(3 * FieldType::Rational.size(), 24);
/// assert_eq!(2 * FieldType::Short.size(), 4);
/// ```
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FieldType {
    /// BYTE, code 1: 8-bit unsigned integers.
    Byte,
    /// ASCII, code 2: text, a byte per character, ending in a NUL.
    Ascii,
    /// SHORT, code 3: 16-bit unsigned integers.
    Short,
    /// LONG, code 4: 32-bit unsigned integers.
    Long,
    /// RATIONAL, code 5: fractions of two LONGs, numerator first.
    Rational,
    /// SBYTE, code 6: 8-bit signed integers.
    SByte,
    /// UNDEFINED, code 7: bytes that only the tag gives a meaning to.
    Undefined,
    /// SSHORT, code 8: 16-bit signed integers.
    SShort,
    /// SLONG, code 9: 32-bit signed integers.
    SLong,
    /// SRATIONAL, code 10: fractions of two SLONGs, numerator first.
    SRational,
    /// FLOAT, code 11: 32-bit IEEE floating-point numbers.
    Float,
    /// DOUBLE, code 12: 64-bit IEEE floating-point numbers.
    Double,
    /// IFD, code 13: the offsets of directories, as 32-bit unsigned
    /// integers. Adobe's PageMaker 6.0 TIFF Technical Notes define it for
    /// the SubIFDs tag: "otherwise identical to LONG, but is only used to
    /// point to other valid IFDs".
    Ifd,
    /// LONG8, code 16: 64-bit unsigned integers.
    Long8,
    /// SLONG8, code 17: 64-bit signed integers.
    SLong8,
    /// IFD8, code 18: the offsets of directories, as 64-bit unsigned integers.
    Ifd8,
    /// UTF-8, code 129: text in UTF-8, ending in a NUL, with no byte order
    /// mark; its count is in bytes, not characters.
    Utf8,
}

impl FieldType {
    /// The type that an entry's type code `code` names: 1 to 13, 16 to 18,
    /// or 129.
    /// `None` for any other code, which raw-files cannot read.
    /// [`to_code`](Self::to_code) gives a type's code back.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::FieldType;
    ///
    /// assert_eq!(FieldType::from_code(3), Some(FieldType::Short));
    /// assert_eq!(FieldType::from_code(129), Some(FieldType::Utf8));
    /// assert_eq!(FieldType::from_code(14), None);
    /// ```
    #[must_use]
    pub fn from_code(code: u16) -> Option<Self> {
        Some(match code {
            1 => Self::Byte,
            2 => Self::Ascii,
            3 => Self::Short,
            4 => Self::Long,
            5 => Self::Rational,
            6 => Self::SByte,
            7 => Self::Undefined,
            8 => Self::SShort,
            9 => Self::SLong,
            10 => Self::SRational,
            11 => Self::Float,
            12 => Self::Double,
            13 => Self::Ifd,
            16 => Self::Long8,
            17 => Self::SLong8,
            18 => Self::Ifd8,
            129 => Self::Utf8,
            _ => return None,
        })
    }

    /// The type's code, as an entry records it: the code that
    /// [`from_code`](Self::from_code) takes.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::FieldType;
    ///
    /// assert_eq!(FieldType::Short.to_code(), 3);
    /// assert_eq!(FieldType::from_code(129).map(FieldType::to_code), Some(129));
    /// ```
    #[must_use]
    pub const fn to_code(self) -> u16 {
        match self {
            Self::Byte => 1,
            Self::Ascii => 2,
            Self::Short => 3,
            Self::Long => 4,
            Self::Rational => 5,
            Self::SByte => 6,
            Self::Undefined => 7,
            Self::SShort => 8,
            Self::SLong => 9,
            Self::SRational => 10,
            Self::Float => 11,
            Self::Double => 12,
            Self::Ifd => 13,
            Self::Long8 => 16,
            Self::SLong8 => 17,
            Self::Ifd8 => 18,
            Self::Utf8 => 129,
        }
    }

    /// The number of bytes one value of the type takes: 1, 2, 4 or 8.
    #[must_use]
    pub const fn size(self) -> u32 {
        match self {
            Self::Byte | Self::Ascii | Self::SByte | Self::Undefined | Self::Utf8 => 1,
            Self::Short | Self::SShort => 2,
            Self::Long | Self::SLong | Self::Float | Self::Ifd => 4,
            Self::Rational
            | Self::SRational
            | Self::Double
            | Self::Long8
            | Self::SLong8
            | Self::Ifd8 => 8,
        }
    }

    /// Whether only the 64-bit form of TIFF has the type.
    pub(crate) const fn is_64_bit(self) -> bool {
        matches!(self, Self::Long8 | Self::SLong8 | Self::Ifd8)
    }

    /// The type's name as the specification that defines it writes it, for
    /// a viewer that lists entries: "SHORT", "RATIONAL", "IFD" or "UTF-8".
    /// [`Display`](fmt::Display) writes the same.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::FieldType;
    ///
    /// assert_eq!(FieldType::SRational.name(), "SRATIONAL");
    /// assert_eq!(FieldType::Utf8.to_string(), FieldType::Utf8.name());
    /// ```
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Byte => "BYTE",
            Self::Ascii => "ASCII",
            Self::Short => "SHORT",
            Self::Long => "LONG",
            Self::Rational => "RATIONAL",
            Self::SByte => "SBYTE",
            Self::Undefined => "UNDEFINED",
            Self::SShort => "SSHORT",
            Self::SLong => "SLONG",
            Self::SRational => "SRATIONAL",
            Self::Float => "FLOAT",
            Self::Double => "DOUBLE",
            Self::Ifd => "IFD",
            Self::Long8 => "LONG8",
            Self::SLong8 => "SLONG8",
            Self::Ifd8 => "IFD8",
            Self::Utf8 => "UTF-8",
        }
    }
}

impl fmt::Display for FieldType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests;
