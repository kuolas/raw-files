// SPDX-License-Identifier: GPL-3.0-or-later

//! The color filter array's pattern, and the color of each of a DNG's planes, as
//! the raw directory records them: by Exif's numbers of the colors, or in a CR2 by
//! Canon's number of the pattern.

use std::io::{Read, Seek};

use super::{RawDirectory, contradiction};
use crate::error::{Error, Result};
use crate::formats::standard_tags;
use crate::geometry::{Point, Size};
use crate::io::Source;
use crate::raw_image::cfa_pattern::{CfaColor, CfaPattern};

/// The rules of the tags of the pattern and of its colors. CFAPattern is BYTEs on
/// every file measured but the NRW files of seven Coolpix bodies, which write it
/// as UNDEFINED, such as sample 1425.
mod rules {
    use crate::containers::tiff::tags;
    use crate::containers::tiff::{FieldType, Held, Rule};

    pub(super) const CFA_REPEAT_PATTERN_DIM: Held<[u32; 2]> =
        Held::new(tags::CFA_REPEAT_PATTERN_DIM, &[FieldType::Short]);
    pub(super) const CFA_PATTERN: Rule<Vec<u8>> =
        Rule::new(tags::CFA_PATTERN, &[FieldType::Byte, FieldType::Undefined]);
    /// Canon's number of the pattern in a CR2. No specification names the tag.
    pub(super) const CR2_PATTERN: Held<[u32; 1]> = Held::new(0xC5E0, &[FieldType::Long]);
    /// The color of each plane, by the numbers of CFAPattern.
    pub(super) const CFA_PLANE_COLOR: Rule<Vec<u8>> =
        Rule::new(tags::CFA_PLANE_COLOR, &[FieldType::Byte]);
}

/// The error of a mosaic whose directory gives no pattern in a form that is read.
fn no_pattern() -> Error {
    Error::unsupported("the raw data records no color filter pattern that raw-files reads")
}

/// The pattern of a CR2's mosaic, which `raw` describes: two by two samples, from the
/// grid's top-left one on.
///
/// Canon names it by a number. The public files have two, each of which names the colors
/// that the JPEG picture beside the mosaic shows
/// (`docs/formats/cr2/raw-data.md`, section 3).
///
/// # Errors
///
/// `Unsupported` for another number, with a message that gives it, and when the tag is
/// not one LONG.
pub(in crate::formats) fn read_cr2(raw: &RawDirectory) -> Result<CfaPattern> {
    use CfaColor::{Blue, Green, Red};
    let colors = match raw.number(rules::CR2_PATTERN).ok_or_else(no_pattern)? {
        1 => [Red, Green, Green, Blue],
        3 => [Green, Blue, Red, Green],
        other => {
            return Err(Error::unsupported(format!(
                "the raw data's color filter pattern is Canon's number {other}, \
                 which this version does not read"
            )));
        }
    };
    let size = Size {
        width: 2,
        height: 2,
    };
    CfaPattern::new(size, &colors).map_err(contradiction(raw))
}

/// The pattern of a DNG's mosaic, which `raw` describes, as [`read`] gives it.
/// The file's tile starts at the corner of the active area (DNG 1.7.1.0,
/// p. 22). It is given here as one that starts at the grid's.
///
/// # Errors
///
/// As for [`read`], and `Malformed`, at the directory's offset, when the
/// directory has an active area that cannot be used: nothing then says where
/// the tile starts.
pub(in crate::formats) fn read_dng<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
) -> Result<CfaPattern> {
    let pattern = read(src, raw)?;
    let area = standard_tags::active_area(src, &raw.ifd, raw.size)?.ok_or_else(|| {
        Error::malformed(
            "the raw data's active area, where its color filter pattern starts, \
             does not lie inside it",
            raw.ifd.offset(),
        )
    })?;
    let colors: Vec<CfaColor> = places_in_tile(pattern.size(), area.top_left)
        .map(|Point { x, y }| pattern.color_at(x, y))
        .collect();
    CfaPattern::new(pattern.size(), &colors)
        .map_err(|refused| Error::malformed(refused.to_string(), raw.ifd.offset()))
}

/// The color of each sample of a pixel of a DNG's linear raw, which `raw`
/// describes, in the order in which the pixel stores them.
///
/// It is the color of each plane, by CFAPlaneColor: red, green and blue where the
/// tag is missing (DNG 1.7.1.0, p. 26), as in every measured file of linear raw.
///
/// # Errors
///
/// - `Malformed`, at the directory's offset, when the tag does not give three
///   colors, and when one has a number above 6;
/// - `Unsupported` when the tag cannot be read, and when a color is white;
/// - `Io` when the reader fails.
pub(in crate::formats) fn colors_of_planes<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
) -> Result<[CfaColor; 3]> {
    let codes = plane_codes(src, raw)?.ok_or_else(|| {
        Error::unsupported("the raw data records no colors of its planes that raw-files reads")
    })?;
    let codes: [u8; 3] = codes.try_into().map_err(|_| {
        Error::malformed(
            "the raw data has not one color for each sample of a pixel",
            raw.ifd.offset(),
        )
    })?;
    let mut colors = [CfaColor::Red; 3];
    for (place, code) in colors.iter_mut().zip(codes) {
        *place = known_color(code, raw)?;
    }
    Ok(colors)
}

/// The color of each plane of a DNG's raw data, which `raw` describes, as
/// [`colors_of_planes`] reads them, however many there are. `None` when the tag
/// cannot be read, or has a number of no color that the crate knows.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(in crate::formats) fn plane_colors<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
) -> Result<Option<Vec<CfaColor>>> {
    let codes = plane_codes(src, raw)?;
    Ok(codes.and_then(|codes| codes.into_iter().map(color).collect()))
}

/// The number of each plane's color: CFAPlaneColor, or 0, 1 and 2 where `raw`
/// lacks it. `None` when it cannot be read.
fn plane_codes<R: Read + Seek>(src: &mut Source<R>, raw: &RawDirectory) -> Result<Option<Vec<u8>>> {
    if raw.ifd.records(rules::CFA_PLANE_COLOR.tag()) {
        raw.ifd.get(src, rules::CFA_PLANE_COLOR)
    } else {
        Ok(Some(vec![0, 1, 2]))
    }
}

/// The color that `code` numbers in a tag of `raw` ([`color`]).
///
/// # Errors
///
/// `Unsupported` for white, and `Malformed`, at the directory's offset, for a
/// number of no color.
fn known_color(code: u8, raw: &RawDirectory) -> Result<CfaColor> {
    match (color(code), code) {
        (Some(color), _) => Ok(color),
        (None, 6) => Err(Error::unsupported(
            "the raw data's color filter pattern has a white filter, \
             which this version does not read",
        )),
        _ => Err(Error::malformed(
            "the raw data's color filter pattern has a color of no known number",
            raw.ifd.offset(),
        )),
    }
}

/// The tile of `size` that starts at the grid's corner, in rows from the top,
/// when the file's own starts at `corner`: for each place, the one of the file's
/// tile that falls there. Neither side of `size` is zero.
pub(in crate::formats) fn places_in_tile(size: Size, corner: Point) -> impl Iterator<Item = Point> {
    let Size { width, height } = size;
    // As many columns and rows on from the tile's start as the grid's corner is,
    // counted modulo its sides.
    let left = (width - corner.x % width) % width;
    let top = (height - corner.y % height) % height;
    let on = |place: u32, start: u32, side: u32| {
        // A side can be near the largest `u32`.
        ((u64::from(place) + u64::from(start)) % u64::from(side)) as u32
    };
    (0..height).flat_map(move |y| {
        (0..width).map(move |x| Point {
            x: on(x, left, width),
            y: on(y, top, height),
        })
    })
}

/// The color that `code` numbers, as Exif numbers those of its own CFAPattern
/// (CIPA DC-008-2026, Table 13): 0 red, 1 green, 2 blue, 3 cyan, 4 magenta and
/// 5 yellow. `None` for 6, white, and for a number of no color.
fn color(code: u8) -> Option<CfaColor> {
    match code {
        0 => Some(CfaColor::Red),
        1 => Some(CfaColor::Green),
        2 => Some(CfaColor::Blue),
        3 => Some(CfaColor::Cyan),
        4 => Some(CfaColor::Magenta),
        5 => Some(CfaColor::Yellow),
        _ => None,
    }
}

/// The pattern that CFARepeatPatternDim and CFAPattern of `raw` give: a tile
/// of so many rows and columns, and the color of each of its places, in
/// rows from the top. The tile starts at the grid's top-left sample.
///
/// [`color`] says which color each number is. 6 is white.
///
/// # Errors
///
/// - `Malformed`, at the directory's offset, when the tile has no rows or no
///   columns, when there are not as many colors as places, and when a color
///   has a number above 6;
/// - `Unsupported` when the directory lacks either tag, or holds it in
///   another type or count, when a color is white, and when the tile is
///   larger than [`CfaPattern`] holds. No measured file does any of these
///   in a layout the crate decodes;
/// - `Io` when the reader fails.
pub(in crate::formats) fn read<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
) -> Result<CfaPattern> {
    let malformed = |message| Error::malformed(message, raw.ifd.offset());
    let tile = raw.ifd.held(rules::CFA_REPEAT_PATTERN_DIM);
    let codes = raw.ifd.get(src, rules::CFA_PATTERN)?;
    let (Some([height, width]), Some(codes)) = (tile, codes) else {
        return Err(no_pattern());
    };
    let size = Size { width, height };
    if size.area() == 0 || u64::try_from(codes.len()) != Ok(size.area()) {
        return Err(malformed(
            "the raw data's color filter pattern has not one color for each place",
        ));
    }
    let colors: Vec<CfaColor> = codes
        .into_iter()
        .map(|code| known_color(code, raw))
        .collect::<Result<_>>()?;
    CfaPattern::new(size, &colors).map_err(|_| {
        Error::unsupported("the raw data's color filter pattern is larger than this version reads")
    })
}
