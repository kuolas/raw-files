// SPDX-License-Identifier: GPL-3.0-or-later

//! What a DNG records that develops its raw data: the black and the white
//! level, the active area, how the places lie on the sensor, and the gains of
//! the white balance as shot. Read when the raw data is read and never at open.
//!
//! - **The levels** are on the scale of the samples, those that the file's
//!   LinearizationTable gives where it has one. A file that records none has the
//!   specification's default as the level to develop with, and no recorded one
//!   (ADR028).
//! - **What the file counts from the corner of the active area**, the black
//!   level, its differences and the layout, is given from the corner of the
//!   grid.
//! - **The gains** come from AsShotNeutral, which the first directory holds,
//!   for every raw frame of the file. AsShotWhiteXY, which three public files
//!   have in its place, gives none: that would take the color model.
//!
//! Nothing here is an error but a failure of the reader. A value that is damaged
//! costs only itself, and never becomes the default of a missing one.
//!
//! The DNG notes give each tag (`docs/formats/dng/raw-data.md`, sections 6 to 9).

use std::io::{Read, Seek};

use super::raw_layout;
use crate::containers::tiff::{FieldType, Held, Ifd, Rule, tags};
use crate::error::Result;
use crate::formats::raw_decoder::dng_pieces::curve::Curve;
use crate::formats::raw_decoder::{RawDirectory, gains, pattern, rules};
use crate::formats::standard_tags;
use crate::geometry::{Point, Rectangle, Size};
use crate::io::Source;
use crate::rational::{Rational, SignedRational};
use crate::raw_image::black_levels::BlackLevels;
use crate::raw_image::cfa_pattern::CfaColor;
use crate::raw_image::mosaic::Mosaic;

/// The types of a whole number: a SHORT or a LONG.
const NUMBER: &[FieldType] = &[FieldType::Short, FieldType::Long];

/// The rows and the columns of the black level's tile.
const BLACK_LEVEL_REPEAT_DIM: Held<[u32; 2]> =
    Held::new(tags::BLACK_LEVEL_REPEAT_DIM, &[FieldType::Short]);
/// The same tag cut short, as file 7081 has it: one number, which is 1.
const BLACK_LEVEL_REPEAT_ROWS: Held<[u32; 1]> =
    Held::new(tags::BLACK_LEVEL_REPEAT_DIM, &[FieldType::Short]);
/// The black level's tile, in rows from the top, as whole numbers.
const BLACK_LEVEL: Rule<Vec<u32>> = Rule::new(tags::BLACK_LEVEL, NUMBER);
/// The same as fractions.
const BLACK_LEVEL_FRACTIONS: Rule<Vec<Rational>> =
    Rule::new(tags::BLACK_LEVEL, &[FieldType::Rational]);
/// The black level's difference at each column of the active area.
const BLACK_LEVEL_DELTA_H: Rule<Vec<SignedRational>> =
    Rule::new(tags::BLACK_LEVEL_DELTA_H, &[FieldType::SRational]);
/// The same at each row.
const BLACK_LEVEL_DELTA_V: Rule<Vec<SignedRational>> =
    Rule::new(tags::BLACK_LEVEL_DELTA_V, &[FieldType::SRational]);
const WHITE_LEVEL: Held<[u32; 1]> = Held::new(tags::WHITE_LEVEL, NUMBER);
/// The color of each plane, by the numbers of CFAPattern.
const CFA_PLANE_COLOR: Rule<Vec<u8>> = Rule::new(tags::CFA_PLANE_COLOR, &[FieldType::Byte]);
/// The color of a neutral gray in the samples, a fraction for each plane.
const AS_SHOT_NEUTRAL: Rule<Vec<Rational>> =
    Rule::new(tags::AS_SHOT_NEUTRAL, &[FieldType::Rational]);
/// The same as whole numbers, which the specification allows too.
const AS_SHOT_NEUTRAL_WHOLE: Rule<Vec<u32>> = Rule::new(tags::AS_SHOT_NEUTRAL, &[FieldType::Short]);

/// Sets what the file of `mosaic`, the raw data that `raw` describes, records to
/// develop it with. `first` is the file's first directory, and `table` the one
/// that gave the samples, with the entries that a stored number reaches.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(in crate::formats) fn set_levels<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
    first: &Ifd,
    table: Option<&Curve>,
    mosaic: &mut Mosaic,
) -> Result<()> {
    // The decoder has refused raw data whose area cannot be used.
    let Some(area) = standard_tags::active_area(src, &raw.ifd, raw.size)? else {
        return Ok(());
    };
    // Each setter below refuses a value that it leaves out, and the mosaic then
    // goes without it.
    if raw.ifd.records(tags::ACTIVE_AREA) {
        let _ = mosaic.set_active_area(area);
    }
    if let Some(layout) = raw_layout::cfa_layout(&raw.ifd, area.top_left) {
        mosaic.set_layout(layout);
    }
    if let Some(levels) = black_levels(src, raw, area)? {
        if raw.ifd.records(tags::BLACK_LEVEL) {
            mosaic.set_recorded_black_levels(levels.clone());
        }
        mosaic.set_black_levels(levels);
    }
    let recorded = recorded_white_level(&raw.ifd);
    if let Some(level) = recorded {
        let _ = mosaic.set_recorded_white_level(level);
    }
    if let Some(level) = white_level(raw, recorded, table) {
        let _ = mosaic.set_white_level(level);
    }
    if let Some(levels) = white_balance(src, raw, first)? {
        gains::set_gains(mosaic, &levels);
    }
    Ok(())
}

/// The black level that the directory of `raw`, whose active area is `area`,
/// records, counted from the corner of the grid: the tile, which is 0 where
/// BlackLevel is missing, and the differences. `None` when any of the tags holds
/// what cannot be used, since the level is then not known. That takes in a tile
/// larger than [`BlackLevels`] holds, which no measured file has.
fn black_levels<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
    area: Rectangle,
) -> Result<Option<BlackLevels>> {
    let Some((tile, levels)) = black_tile(src, &raw.ifd)? else {
        return Ok(None);
    };
    let (Point { x: left, y: top }, Size { width, height }) = (area.top_left, area.size);
    let across = [left, width, raw.size.width];
    let down = [top, height, raw.size.height];
    let columns = deltas(src, &raw.ifd, BLACK_LEVEL_DELTA_H, across)?;
    let rows = deltas(src, &raw.ifd, BLACK_LEVEL_DELTA_V, down)?;
    let (Some(columns), Some(rows)) = (columns, rows) else {
        return Ok(None);
    };
    let of_grid = pattern::places_in_tile(tile, area.top_left)
        .filter_map(|Point { x, y }| levels.get((y * tile.width + x) as usize).copied());
    let levels = BlackLevels::new(tile, &of_grid.collect::<Vec<f32>>())
        .and_then(|levels| levels.with_column_deltas(&columns))
        .and_then(|levels| levels.with_row_deltas(&rows));
    Ok(levels.ok())
}

/// The size of the black level's tile and its levels, in rows from the top, as
/// `ifd` records them. One level of 0 where it has no BlackLevel. `None` when it
/// cannot be used.
fn black_tile<R: Read + Seek>(src: &mut Source<R>, ifd: &Ifd) -> Result<Option<(Size, Vec<f32>)>> {
    const ONE: Size = Size {
        width: 1,
        height: 1,
    };
    if !ifd.records(tags::BLACK_LEVEL) {
        return Ok(Some((ONE, vec![0.0])));
    }
    let levels: Vec<f32> = if let Some(levels) = ifd.get(src, BLACK_LEVEL)? {
        levels.into_iter().map(|level| level as f32).collect()
    } else if let Some(levels) = ifd.get(src, BLACK_LEVEL_FRACTIONS)? {
        levels.iter().map(|level| level.to_f64() as f32).collect()
    } else {
        return Ok(None);
    };
    let tile = if let Some([height, width]) = ifd.held(BLACK_LEVEL_REPEAT_DIM) {
        Size { width, height }
    } else if !ifd.records(tags::BLACK_LEVEL_REPEAT_DIM)
        || ifd.held(BLACK_LEVEL_REPEAT_ROWS) == Some([1])
    {
        // One row and one level leave the missing number no other value.
        ONE
    } else {
        return Ok(None);
    };
    let sound = tile.area() > 0 && tile.area() == levels.len() as u64;
    Ok(sound.then_some((tile, levels)))
}

/// The differences of the black level that the tag of `rule` records, one for
/// each column or row of the active area. It has `count` of them, from `start`
/// of the grid's `side`. They are given for the whole grid. Empty when the tag is
/// missing, and `None` when it cannot be used.
///
/// The file says nothing of the border, whose places get the smallest
/// difference. So no level of the border is above every one of the active area,
/// if that is as large as the tile. The largest level of the grid is then that of
/// the active area, from which the specification scales the samples (1.7.1.0,
/// p. 99) and [`Mosaic::balanced`] does.
fn deltas<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    rule: Rule<Vec<SignedRational>>,
    [start, count, side]: [u32; 3],
) -> Result<Option<Vec<f32>>> {
    if !ifd.records(rule.tag()) {
        return Ok(Some(Vec::new()));
    }
    let recorded = ifd.get(src, rule)?;
    let Some(recorded) = recorded.filter(|deltas| deltas.len() as u64 == u64::from(count)) else {
        return Ok(None);
    };
    let recorded = recorded.iter().map(|delta| delta.to_f64() as f32);
    let smallest = recorded.clone().fold(f32::INFINITY, f32::min);
    // The area lies inside the grid.
    let border = |places: u32| std::iter::repeat_n(smallest, places as usize);
    let after = side - start - count;
    Ok(Some(
        border(start).chain(recorded).chain(border(after)).collect(),
    ))
}

/// The white level that `ifd` records.
fn recorded_white_level(ifd: &Ifd) -> Option<f32> {
    ifd.held(WHITE_LEVEL).map(|[level]| level as f32)
}

/// The white level to develop the samples of `raw` with, when the file records
/// `recorded` and `table` gave the samples.
///
/// - A recorded level is on the scale of the samples. Under a table it is the
///   largest sample not above it, at which samples clip (ADR026).
/// - Without the tag, it is the largest number of BitsPerSample bits. That
///   counts the numbers as stored, so there is none under a table (ADR028).
/// - It is `None` when the tag cannot be read.
fn white_level(raw: &RawDirectory, recorded: Option<f32>, table: Option<&Curve>) -> Option<f32> {
    match (recorded, table) {
        (Some(level), Some(table)) => table.at_or_below(level).map(f32::from),
        (Some(level), None) => Some(level),
        (None, None) if !raw.ifd.records(tags::WHITE_LEVEL) => {
            // At most 16 bits, or the layout is another.
            let bits = raw.number(rules::BITS_PER_SAMPLE)?;
            Some(((1_u64.checked_shl(bits)?) - 1) as f32)
        }
        (None, _) => None,
    }
}

/// A level of each color, whose ratios are those of the gains that turn the
/// white as shot gray: one over what a neutral gray has in that color.
///
/// AsShotNeutral of `first` has a number for each plane of color, whose colors
/// CFAPlaneColor of `raw` gives: red, green and blue where the tag is missing.
/// `None` when either cannot be used, when a color comes twice, and when there is
/// no AsShotNeutral.
fn white_balance<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
    first: &Ifd,
) -> Result<Option<Vec<(CfaColor, f64)>>> {
    let neutral: Vec<f64> = if let Some(neutral) = first.get(src, AS_SHOT_NEUTRAL)? {
        neutral.into_iter().map(Rational::to_f64).collect()
    } else if let Some(neutral) = first.get(src, AS_SHOT_NEUTRAL_WHOLE)? {
        neutral.into_iter().map(f64::from).collect()
    } else {
        return Ok(None);
    };
    let planes = if raw.ifd.records(tags::CFA_PLANE_COLOR) {
        raw.ifd.get(src, CFA_PLANE_COLOR)?.unwrap_or_default()
    } else {
        vec![0, 1, 2]
    };
    let colors: Option<Vec<CfaColor>> = planes.into_iter().map(pattern::color).collect();
    // One number for each color. A color that came twice would have two.
    let colors = colors.filter(|colors| {
        let mut distinct = colors.clone();
        distinct.sort_unstable();
        distinct.dedup();
        distinct.len() == neutral.len() && colors.len() == neutral.len()
    });
    Ok(colors.map(|colors| {
        let levels = neutral.into_iter().map(|part| 1.0 / part);
        colors.into_iter().zip(levels).collect()
    }))
}
