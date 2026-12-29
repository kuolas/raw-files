// SPDX-License-Identifier: GPL-3.0-or-later

//! A gain map: a small grid of gains that evens out shading, and the gain it gives
//! each sample.

use std::fmt;

use super::opcode_parameters::{Fields, OpcodeArea};
use crate::{Rectangle, Size};

/// The parameters of [`OpcodeKind::GainMap`](crate::OpcodeKind::GainMap): a grid of
/// gains to multiply the samples of an area by, as against shading.
///
/// The grid is far smaller than the image. [`gain_at`](Self::gain_at) gives the gain
/// of any sample, worked out from the points around it.
///
/// The other values are the file's own, and count as [`OpcodeArea`] says.
///
/// [`Debug`](fmt::Debug) prints how many gains there are, which can be thousands,
/// and not the gains. There is no `Eq` and no `Hash`, since they are floating-point
/// numbers. There is no `Default`: a grid of no gains is none.
///
/// # Examples
///
/// The gains of a row of four samples. The image has a border of 8 columns and 10
/// rows, which its active area leaves out:
///
/// ```
/// use raw_files::{Opcode, OpcodeKind, OpcodeParameters, Point, Rectangle, Size};
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// // An area of 4 × 1 samples of plane 0, then a grid of 1 row and 2 columns.
/// let mut bytes: Vec<u8> = [0_u32, 0, 1, 4, 0, 1, 1, 1, 1, 2]
///     .into_iter()
///     .flat_map(u32::to_be_bytes)
///     .collect();
/// // The spacing of the points and the place of the first, each down and across.
/// bytes.extend([1.0_f64, 0.5, 0.0, 0.125].into_iter().flat_map(f64::to_be_bytes));
/// // One plane, and the two gains.
/// bytes.extend(1_u32.to_be_bytes());
/// bytes.extend([1.0_f32, 2.0].into_iter().flat_map(f32::to_be_bytes));
///
/// let opcode = Opcode::new(OpcodeKind::GainMap.to_id(), [1, 3, 0, 0], bytes);
/// let Some(OpcodeParameters::GainMap(map)) = opcode.parameters() else {
///     return Err("not a gain map".into());
/// };
///
/// let active_area = Rectangle {
///     top_left: Point { x: 8, y: 10 },
///     size: Size { width: 4, height: 1 },
/// };
/// let gains: Vec<_> = (8..12).map(|x| map.gain_at(x, 10, 0, active_area)).collect();
/// assert_eq!(gains, [Some(1.0), Some(1.5), Some(2.0), Some(2.0)]);
/// // A sample of the border.
/// assert_eq!(map.gain_at(7, 10, 0, active_area), None);
/// # Ok(())
/// # }
/// ```
#[derive(Clone, PartialEq)]
pub struct GainMap {
    area: OpcodeArea,
    size: Size,
    spacing_x: f64,
    spacing_y: f64,
    origin_x: f64,
    origin_y: f64,
    gains_per_point: u32,
    /// As many as the points times the planes, and never none.
    gains: Vec<f32>,
}

impl GainMap {
    /// The bytes of a gain, a FLOAT.
    const GAIN: u64 = 4;

    /// The map that `fields` holds. `None` when it has no gain, when a spacing is
    /// not above zero, or when a number is infinite or none.
    pub(super) fn read(fields: &mut Fields<'_>) -> Option<Self> {
        let area = OpcodeArea::read(fields)?;
        let (height, width) = (fields.long()?, fields.long()?);
        let size = Size { width, height };
        let (spacing_y, spacing_x) = (fields.double()?, fields.double()?);
        let (origin_y, origin_x) = (fields.double()?, fields.double()?);
        let gains_per_point = fields.long()?;
        let count = size.area().checked_mul(u64::from(gains_per_point))?;
        if count == 0 || !fields.holds(count, Self::GAIN) || spacing_x <= 0.0 || spacing_y <= 0.0 {
            return None;
        }
        let gains = fields.rest(f32::from_be_bytes);
        gains.iter().all(|gain| gain.is_finite()).then_some(Self {
            area,
            size,
            spacing_x,
            spacing_y,
            origin_x,
            origin_y,
            gains_per_point,
            gains,
        })
    }

    /// The samples that the map works on.
    #[must_use]
    pub fn area(&self) -> OpcodeArea {
        self.area
    }

    /// How many columns and rows of points the map has: the size of the grid that
    /// [`gains`](Self::gains) fills, not of the [`area`](Self::area) it works on.
    /// Neither is 0.
    #[must_use]
    pub fn size(&self) -> Size {
        self.size
    }

    /// How far each column of points is from the next, as a fraction of the width
    /// of the image. It is above 0.
    #[must_use]
    pub fn spacing_x(&self) -> f64 {
        self.spacing_x
    }

    /// How far each row of points is from the next, as a fraction of the height of
    /// the image. It is above 0.
    #[must_use]
    pub fn spacing_y(&self) -> f64 {
        self.spacing_y
    }

    /// How far across the image the first column of points is, as a fraction of its
    /// width.
    #[must_use]
    pub fn origin_x(&self) -> f64 {
        self.origin_x
    }

    /// How far down the image the first row of points is, as a fraction of its
    /// height.
    #[must_use]
    pub fn origin_y(&self) -> f64 {
        self.origin_y
    }

    /// How many gains each point has, one for each plane. It is never 0. Where the
    /// [`area`](Self::area) has more planes, the last gain is that of the others
    /// too. A damaged file can also record more gains than planes.
    #[doc(alias = "MapPlanes")]
    #[must_use]
    pub fn gains_per_point(&self) -> u32 {
        self.gains_per_point
    }

    /// The gains, in rows of points from the top, each row from the left. The gains
    /// of a point come one after another, a gain for each plane.
    #[must_use]
    pub fn gains(&self) -> &[f32] {
        &self.gains
    }

    /// The gain of the sample at column `x` and row `y` of `plane`. `None` for a
    /// sample that the map does not work on, whose value stays as it is.
    ///
    /// `x` and `y` count from the top-left sample of the image, as those of
    /// [`BlackLevels::level_at`](crate::BlackLevels::level_at) do. `active_area` is
    /// the image's, such as [`Mosaic::active_area`](crate::Mosaic::active_area). For
    /// an image that has none, it is the whole image. A sample outside it has no
    /// gain. `plane` is 0 for a mosaic, and the number of the color for a
    /// picture with every color at each pixel, as [`OpcodeArea::first_plane`] counts.
    ///
    /// Between four points the gain is interpolated in both directions. Past the
    /// edge of the grid it is that of the edge. A sample's place is its center, half
    /// a pixel from its corner. The specification says so of a like map,
    /// ProfileGainTableMap.
    #[must_use]
    pub fn gain_at(&self, x: u32, y: u32, plane: u32, active_area: Rectangle) -> Option<f32> {
        let Rectangle { top_left, size } = active_area;
        let x = x.checked_sub(top_left.x).filter(|&x| x < size.width)?;
        let y = y.checked_sub(top_left.y).filter(|&y| y < size.height)?;
        let plane = self
            .area
            .plane_at(x, y, plane)?
            .min(self.gains_per_point - 1);

        let across = (center(x, size.width) - self.origin_x) / self.spacing_x;
        let down = (center(y, size.height) - self.origin_y) / self.spacing_y;
        let (left, right, across) = around(across, self.size.width);
        let (top, bottom, down) = around(down, self.size.height);
        let gain = |column: u32, row: u32| {
            // Below the count of the gains, which a `usize` holds.
            let point = row as usize * self.size.width as usize + column as usize;
            f64::from(self.gains[point * self.gains_per_point as usize + plane as usize])
        };
        let in_row = |row| between(gain(left, row), gain(right, row), across);
        Some(between(in_row(top), in_row(bottom), down) as f32)
    }
}

/// Where the middle of pixel `place` is, as a fraction of the `count` pixels.
fn center(place: u32, count: u32) -> f64 {
    (f64::from(place) + 0.5) / f64::from(count)
}

/// The points before and after `place`, which counts in points from the first of
/// `count`, and how far it is from the one to the other. A place past an end is at
/// the point there.
fn around(place: f64, count: u32) -> (u32, u32, f64) {
    let last = count - 1;
    let place = place.clamp(0.0, f64::from(last));
    let before = place.floor();
    // Not above `last`, so the cast loses nothing.
    let point = before as u32;
    (point, last.min(point + 1), place - before)
}

/// The number `part` of the way from `from` to `to`.
fn between(from: f64, to: f64, part: f64) -> f64 {
    from * (1.0 - part) + to * part
}

impl fmt::Debug for GainMap {
    /// Writes the values but the gains, of which it writes how many there are.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GainMap")
            .field("area", &self.area)
            .field("size", &self.size)
            .field("spacing_x", &self.spacing_x)
            .field("spacing_y", &self.spacing_y)
            .field("origin_x", &self.origin_x)
            .field("origin_y", &self.origin_y)
            .field("gains_per_point", &self.gains_per_point)
            .field("gains", &self.gains.len())
            .finish()
    }
}

#[cfg(test)]
mod tests;
