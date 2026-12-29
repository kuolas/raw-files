// SPDX-License-Identifier: GPL-3.0-or-later

//! The parameters of an opcode, read from its bytes: how to do the step of
//! processing that a file asks for.
//!
//! The layouts are those of the DNG specification 1.7.1.0, chapter 7. Each kind is
//! read whole or not at all. What is refused is what a getter could not give: a
//! length that is not the layout's, or a number that has no meaning there.

use std::fmt;

use super::gain_map::GainMap;
use super::opcode_list::OpcodeKind;
use crate::{Point, Rectangle, Size};

/// The parameters of an [`Opcode`](crate::Opcode), read from its bytes. They say
/// how to do the step. raw-files does not do it.
///
/// [`Opcode::parameters`](crate::Opcode::parameters) gives them, for the kinds
/// that have a variant here. For each other kind a program reads
/// [`Opcode::parameter_bytes`](crate::Opcode::parameter_bytes).
///
/// The values are the file's own. A program that builds one for its tests builds
/// the bytes, as the examples of each type do.
///
/// `OpcodeParameters` is `#[non_exhaustive]`, so match on it with a wildcard arm.
/// There is no `Eq` and no `Hash`, since most parameters are floating-point
/// numbers. An [`Opcode`](crate::Opcode) has both. There is no `Default`: no step
/// is the usual one.
///
/// # Examples
///
/// ```
/// use raw_files::{Opcode, OpcodeKind, OpcodeParameters};
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// // A constant of 0 and a Bayer phase of 1, big-endian.
/// let bytes = vec![0, 0, 0, 0, 0, 0, 0, 1];
/// let opcode = Opcode::new(OpcodeKind::FixBadPixelsConstant.to_id(), [1, 3, 0, 0], bytes);
///
/// let Some(OpcodeParameters::FixBadPixelsConstant(fix)) = opcode.parameters() else {
///     return Err("not a constant".into());
/// };
/// assert_eq!(fix.constant(), 0);
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum OpcodeParameters {
    /// Those of [`OpcodeKind::WarpRectilinear`].
    WarpRectilinear(WarpRectilinear),
    /// Those of [`OpcodeKind::FixVignetteRadial`].
    FixVignetteRadial(FixVignetteRadial),
    /// Those of [`OpcodeKind::FixBadPixelsConstant`].
    FixBadPixelsConstant(FixBadPixelsConstant),
    /// Those of [`OpcodeKind::FixBadPixelsList`].
    FixBadPixelsList(FixBadPixelsList),
    /// Those of [`OpcodeKind::MapTable`].
    MapTable(MapTable),
    /// Those of [`OpcodeKind::GainMap`].
    GainMap(GainMap),
}

impl OpcodeParameters {
    /// The parameters that `bytes` holds for an opcode of `kind`. `None` for a
    /// kind that has no variant, and for bytes that do not have its layout.
    pub(super) fn read(kind: OpcodeKind, bytes: &[u8]) -> Option<Self> {
        let mut fields = Fields(bytes);
        let parameters = match kind {
            OpcodeKind::WarpRectilinear => {
                Self::WarpRectilinear(WarpRectilinear::read(&mut fields)?)
            }
            OpcodeKind::FixVignetteRadial => {
                Self::FixVignetteRadial(FixVignetteRadial::read(&mut fields)?)
            }
            OpcodeKind::FixBadPixelsConstant => {
                Self::FixBadPixelsConstant(FixBadPixelsConstant::read(&mut fields)?)
            }
            OpcodeKind::FixBadPixelsList => {
                Self::FixBadPixelsList(FixBadPixelsList::read(&mut fields)?)
            }
            OpcodeKind::MapTable => Self::MapTable(MapTable::read(&mut fields)?),
            OpcodeKind::GainMap => Self::GainMap(GainMap::read(&mut fields)?),
            _ => return None,
        };
        // Bytes past the layout would be parameters that nobody hears of.
        fields.0.is_empty().then_some(parameters)
    }
}

/// The numbers of an opcode's parameters, one after another and big-endian. Each
/// method takes the next.
pub(super) struct Fields<'a>(&'a [u8]);

impl Fields<'_> {
    fn next<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (&number, rest) = self.0.split_first_chunk()?;
        self.0 = rest;
        Some(number)
    }

    /// A LONG.
    pub(super) fn long(&mut self) -> Option<u32> {
        self.next().map(u32::from_be_bytes)
    }

    /// A DOUBLE. `None` when it is infinite or not a number.
    pub(super) fn double(&mut self) -> Option<f64> {
        self.next()
            .map(f64::from_be_bytes)
            .filter(|number| number.is_finite())
    }

    /// As many DOUBLEs as the array has.
    fn doubles<const N: usize>(&mut self) -> Option<[f64; N]> {
        let mut numbers = [0.0; N];
        for number in &mut numbers {
            *number = self.double()?;
        }
        Some(numbers)
    }

    /// Whether the numbers left take `count` times `size` bytes. It is asked
    /// before a list is read, so no count of a file asks for memory that its bytes
    /// do not fill.
    pub(super) fn holds(&self, count: u64, size: u64) -> bool {
        count.checked_mul(size) == u64::try_from(self.0.len()).ok()
    }

    /// The numbers left, each of `N` bytes.
    pub(super) fn rest<const N: usize, T>(&mut self, number: fn([u8; N]) -> T) -> Vec<T> {
        let (numbers, rest) = self.0.as_chunks();
        self.0 = rest;
        numbers.iter().copied().map(number).collect()
    }

    /// Four LONGs that are the top, left, bottom and right of a rectangle. The
    /// last row is the one before the bottom, and the last column the one before
    /// the right, as in the specification's ActiveArea. `None` when the bottom is
    /// above the top, or the right is left of the left.
    fn rectangle(&mut self) -> Option<Rectangle> {
        let [y, x, bottom, right] = [self.long()?, self.long()?, self.long()?, self.long()?];
        Some(Rectangle {
            top_left: Point { x, y },
            size: Size {
                width: right.checked_sub(x)?,
                height: bottom.checked_sub(y)?,
            },
        })
    }
}

/// The samples that an opcode works on: a rectangle of the image, or only some of
/// its rows and columns, in some of its planes.
///
/// A file that gives each color of a mosaic a [`GainMap`] of its own uses a pitch
/// of 2, for every second row and every second column.
///
/// The numbers are the file's own. In the lists of
/// [`OpcodeStage::Linearized`](crate::OpcodeStage::Linearized) and
/// [`OpcodeStage::Demosaiced`](crate::OpcodeStage::Demosaiced), the rectangle
/// counts from the corner of the active area, such as
/// [`Mosaic::active_area`](crate::Mosaic::active_area). The specification does
/// not say so, and the files measured show it. None shows where it counts from in
/// the list of [`OpcodeStage::Stored`](crate::OpcodeStage::Stored).
///
/// It is `Copy`. There is no `Default`, no `Display` and no order: no area is the
/// usual one, and it is a record of several values.
///
/// # Examples
///
/// The rows and columns that an area takes:
///
/// ```
/// use raw_files::{Opcode, OpcodeKind, OpcodeParameters};
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// // Top 1, left 0, bottom 6, right 4; from plane 0, 1 plane; every second row and
/// // column. Then a table of 2 numbers.
/// let mut bytes: Vec<u8> = [1_u32, 0, 6, 4, 0, 1, 2, 2, 2]
///     .into_iter()
///     .flat_map(u32::to_be_bytes)
///     .collect();
/// bytes.extend([0, 0, 0, 9]);
/// let opcode = Opcode::new(OpcodeKind::MapTable.to_id(), [1, 3, 0, 0], bytes);
/// let Some(OpcodeParameters::MapTable(map)) = opcode.parameters() else {
///     return Err("not a table".into());
/// };
///
/// let area = map.area();
/// let (top, height) = (area.rectangle().top_left.y, area.rectangle().size.height);
/// let rows: Vec<u32> = (top..top + height).step_by(area.row_pitch() as usize).collect();
/// assert_eq!(rows, [1, 3, 5]);
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OpcodeArea {
    rectangle: Rectangle,
    first_plane: u32,
    plane_count: u32,
    row_pitch: u32,
    column_pitch: u32,
}

impl OpcodeArea {
    /// The area at the start of `fields`. `None` when a pitch is zero, which is
    /// no step from one row to the next.
    pub(super) fn read(fields: &mut Fields<'_>) -> Option<Self> {
        let area = Self {
            rectangle: fields.rectangle()?,
            first_plane: fields.long()?,
            plane_count: fields.long()?,
            row_pitch: fields.long()?,
            column_pitch: fields.long()?,
        };
        (area.row_pitch != 0 && area.column_pitch != 0).then_some(area)
    }

    /// The rectangle that holds the samples. It can reach past the image, as it
    /// does in the files of some phones.
    ///
    /// The file records its bottom and its right, which are taken as the first row
    /// and the first column past it. Some phones record one less than the size of
    /// the image. The last row and the last column are then outside.
    #[must_use]
    pub fn rectangle(&self) -> Rectangle {
        self.rectangle
    }

    /// The first plane worked on, counted from 0. A mosaic has one plane, and a
    /// picture with every color at each pixel has one for each color. Of a
    /// [`LinearRaw`](crate::LinearRaw), they are in the order of its
    /// [`colors`](crate::LinearRaw::colors). Of a demosaiced mosaic, they are red,
    /// green and blue on every file measured, and the entry CFAPlaneColor can say
    /// otherwise.
    #[must_use]
    pub fn first_plane(&self) -> u32 {
        self.first_plane
    }

    /// How many planes are worked on.
    #[must_use]
    pub fn plane_count(&self) -> u32 {
        self.plane_count
    }

    /// How far each row worked on is from the next, counted from the top of the
    /// rectangle: 1 for every row. It is never 0.
    #[must_use]
    pub fn row_pitch(&self) -> u32 {
        self.row_pitch
    }

    /// How far each column worked on is from the next, counted from the left of the
    /// rectangle: 1 for every column. It is never 0.
    #[must_use]
    pub fn column_pitch(&self) -> u32 {
        self.column_pitch
    }

    /// Which of the planes worked on `plane` is, for a sample at column `x` and
    /// row `y`, counted as the rectangle is. `None` for a sample that is not
    /// worked on.
    pub(super) fn plane_at(&self, x: u32, y: u32, plane: u32) -> Option<u32> {
        let Rectangle { top_left, size } = self.rectangle;
        let on = |place: u32, start: u32, count: u32, pitch: u32| {
            place
                .checked_sub(start)
                .is_some_and(|from| from < count && from % pitch == 0)
        };
        let plane = plane.checked_sub(self.first_plane)?;
        (on(x, top_left.x, size.width, self.column_pitch)
            && on(y, top_left.y, size.height, self.row_pitch)
            && plane < self.plane_count)
            .then_some(plane)
    }
}

/// The parameters of [`OpcodeKind::WarpRectilinear`]: how to straighten what a
/// lens bends, and to bring together the colors it spreads.
///
/// The step takes each pixel from another place of the image, which its place and
/// the optical center give. The specification has the formula, and these are its
/// numbers.
///
/// The image here is not the default crop. In the lists of
/// [`OpcodeStage::Linearized`](crate::OpcodeStage::Linearized) and
/// [`OpcodeStage::Demosaiced`](crate::OpcodeStage::Demosaiced), it is the active
/// area, as an [`OpcodeArea`] counts. No file measured shows whether it is in the
/// list of [`OpcodeStage::Stored`](crate::OpcodeStage::Stored).
///
/// There is no `Eq` and no `Hash`, since the numbers are floating-point. There is
/// no `Default`: a warp always has coefficients.
///
/// # Examples
///
/// ```
/// use raw_files::{Opcode, OpcodeKind, OpcodeParameters};
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// // One set, which moves nothing, around the middle of the image.
/// let mut bytes = 1_u32.to_be_bytes().to_vec();
/// for number in [1.0_f64, 0.0, 0.0, 0.0, 0.0, 0.0, 0.5, 0.5] {
///     bytes.extend(number.to_be_bytes());
/// }
/// let opcode = Opcode::new(OpcodeKind::WarpRectilinear.to_id(), [1, 3, 0, 0], bytes);
/// let Some(OpcodeParameters::WarpRectilinear(warp)) = opcode.parameters() else {
///     return Err("not a warp".into());
/// };
/// assert_eq!(warp.coefficients()[0].radial(), [1.0, 0.0, 0.0, 0.0]);
/// assert_eq!((warp.center_x(), warp.center_y()), (0.5, 0.5));
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct WarpRectilinear {
    coefficients: Vec<WarpRectilinearCoefficients>,
    center_x: f64,
    center_y: f64,
}

impl WarpRectilinear {
    /// The bytes of one set: six DOUBLEs.
    const SET: u64 = 48;
    /// The bytes of the center: two DOUBLEs.
    const CENTER: u64 = 16;

    fn read(fields: &mut Fields<'_>) -> Option<Self> {
        let sets = u64::from(fields.long()?);
        // It cannot overflow: a `u32` times 48.
        if sets == 0 || !fields.holds(sets * Self::SET + Self::CENTER, 1) {
            return None;
        }
        let coefficients = (0..sets)
            .map(|_| {
                Some(WarpRectilinearCoefficients {
                    radial: fields.doubles()?,
                    tangential: fields.doubles()?,
                })
            })
            .collect::<Option<_>>()?;
        Some(Self {
            coefficients,
            center_x: fields.double()?,
            center_y: fields.double()?,
        })
    }

    /// The coefficients: one set for every plane of the image, or a set for each,
    /// in the order that [`OpcodeArea::first_plane`] tells. There is always one.
    #[must_use]
    pub fn coefficients(&self) -> &[WarpRectilinearCoefficients] {
        &self.coefficients
    }

    /// How far across the image the optical center is: 0.0 is the first column
    /// of pixels and 1.0 the last.
    #[must_use]
    pub fn center_x(&self) -> f64 {
        self.center_x
    }

    /// How far down the image the optical center is: 0.0 is the first row of
    /// pixels and 1.0 the last.
    #[must_use]
    pub fn center_y(&self) -> f64 {
        self.center_y
    }
}

/// The coefficients of a [`WarpRectilinear`] for one plane, or for all of them.
///
/// It is `Copy`. There is no `Eq` and no `Hash`, since the numbers are
/// floating-point. There is no `Default`: coefficients of zero would bring every
/// pixel to the center.
///
/// # Examples
///
/// The distance from the center that a pixel is taken from, where there is no
/// tangential part. Distances are fractions of that of the furthest pixel:
///
/// ```
/// use raw_files::WarpRectilinearCoefficients;
///
/// fn source_distance(coefficients: WarpRectilinearCoefficients, distance: f64) -> f64 {
///     let [k0, k1, k2, k3] = coefficients.radial();
///     let square = distance * distance;
///     distance * (k0 + square * (k1 + square * (k2 + square * k3)))
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WarpRectilinearCoefficients {
    radial: [f64; 4],
    tangential: [f64; 2],
}

impl WarpRectilinearCoefficients {
    /// Those that move a pixel towards the center or away from it, which the
    /// specification calls kr0 to kr3. They multiply the distance from the center
    /// to the powers 0, 2, 4 and 6.
    #[must_use]
    pub fn radial(&self) -> [f64; 4] {
        self.radial
    }

    /// Those that move a pixel sideways, for a lens that is not quite centered.
    /// The specification calls them kt0 and kt1.
    #[must_use]
    pub fn tangential(&self) -> [f64; 2] {
        self.tangential
    }
}

/// The parameters of [`OpcodeKind::FixVignetteRadial`]: how to brighten an image
/// towards its corners.
///
/// The gain of a pixel is a polynomial of its distance from the optical center.
/// The distance is a fraction of that of the furthest pixel.
///
/// The image here is not the default crop. In the lists of
/// [`OpcodeStage::Linearized`](crate::OpcodeStage::Linearized) and
/// [`OpcodeStage::Demosaiced`](crate::OpcodeStage::Demosaiced), it is the active
/// area, as an [`OpcodeArea`] counts. No file measured shows whether it is in the
/// list of [`OpcodeStage::Stored`](crate::OpcodeStage::Stored).
///
/// It is `Copy`. There is no `Eq` and no `Hash`, since the numbers are
/// floating-point. There is no `Default`: no lens is the usual one.
///
/// # Examples
///
/// The gain at a distance from the center:
///
/// ```
/// use raw_files::{Opcode, OpcodeKind, OpcodeParameters};
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// // The gain rises by half towards the furthest corner.
/// let bytes = [0.5_f64, 0.0, 0.0, 0.0, 0.0, 0.5, 0.5]
///     .into_iter()
///     .flat_map(f64::to_be_bytes)
///     .collect();
/// let opcode = Opcode::new(OpcodeKind::FixVignetteRadial.to_id(), [1, 3, 0, 0], bytes);
/// let Some(OpcodeParameters::FixVignetteRadial(vignette)) = opcode.parameters() else {
///     return Err("not a vignette".into());
/// };
///
/// let gain = |distance: f64| {
///     let powers = (1..).map(|n| distance.powi(2 * n));
///     let terms = vignette.coefficients().into_iter().zip(powers);
///     1.0 + terms.map(|(k, power)| k * power).sum::<f64>()
/// };
/// assert_eq!(gain(0.0), 1.0);
/// assert_eq!(gain(1.0), 1.5);
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FixVignetteRadial {
    coefficients: [f64; 5],
    center_x: f64,
    center_y: f64,
}

impl FixVignetteRadial {
    fn read(fields: &mut Fields<'_>) -> Option<Self> {
        Some(Self {
            coefficients: fields.doubles()?,
            center_x: fields.double()?,
            center_y: fields.double()?,
        })
    }

    /// The coefficients, which the specification calls k0 to k4. They multiply the
    /// distance to the powers 2, 4, 6, 8 and 10. The gain is 1 plus their sum, so
    /// it is 1 at the center.
    #[must_use]
    pub fn coefficients(&self) -> [f64; 5] {
        self.coefficients
    }

    /// How far across the image the optical center is: 0.0 is the first column
    /// of pixels and 1.0 the last.
    #[must_use]
    pub fn center_x(&self) -> f64 {
        self.center_x
    }

    /// How far down the image the optical center is: 0.0 is the first row of
    /// pixels and 1.0 the last.
    #[must_use]
    pub fn center_y(&self) -> f64 {
        self.center_y
    }
}

/// The parameters of [`OpcodeKind::FixBadPixelsConstant`]: which number marks a
/// bad pixel of a mosaic.
///
/// A program fills in each such sample from its neighbors of the same color. It is
/// `Copy`. There is no `Default`: no number is the usual mark.
///
/// # Examples
///
/// How many samples of a small mosaic are marked as bad:
///
/// ```
/// use raw_files::{Opcode, OpcodeKind, OpcodeParameters};
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let samples = [812_u16, 0, 790, 805];
/// let opcode = Opcode::new(OpcodeKind::FixBadPixelsConstant.to_id(), [1, 3, 0, 0], vec![0; 8]);
/// let Some(OpcodeParameters::FixBadPixelsConstant(fix)) = opcode.parameters() else {
///     return Err("not a constant".into());
/// };
/// let bad = samples.iter().filter(|&&sample| u32::from(sample) == fix.constant());
/// assert_eq!(bad.count(), 1);
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FixBadPixelsConstant {
    constant: u32,
    bayer_phase: u32,
}

impl FixBadPixelsConstant {
    fn read(fields: &mut Fields<'_>) -> Option<Self> {
        Some(Self {
            constant: fields.long()?,
            bayer_phase: fields.long()?,
        })
    }

    /// The number that a bad pixel holds, as the file stores it. In a file with a
    /// linearization table it is a number before the table, and the samples of an
    /// image are after it. [`OpcodeStage::Stored`](crate::OpcodeStage::Stored) shows
    /// how to tell.
    ///
    /// It is often 0, which is also what a sample that could not be decoded holds
    /// ([`RawDamage::missing_samples`](crate::RawDamage::missing_samples)).
    #[must_use]
    pub fn constant(&self) -> u32 {
        self.constant
    }

    /// The color of the image's top-left sample, as the file records it: 0 for
    /// red, 1 for green in a row with red, 2 for green in a row with blue and 3
    /// for blue.
    ///
    /// Some files record another than their own pattern has.
    /// [`Mosaic::pattern`](crate::Mosaic::pattern) is the one that the samples
    /// have.
    #[must_use]
    pub fn bayer_phase(&self) -> u32 {
        self.bayer_phase
    }
}

/// The parameters of [`OpcodeKind::FixBadPixelsList`]: where the bad pixels of a
/// mosaic are.
///
/// A program fills in each of them from its neighbors of the same color.
///
/// The specification does not say where the places count from, and no file measured
/// shows it: each has an active area that starts at the grid's corner, or none.
///
/// [`Debug`](fmt::Debug) prints how many places there are, which can be thousands,
/// and not the places. There is no `Default`: a file lists the bad pixels of one
/// sensor.
///
/// # Examples
///
/// ```
/// use raw_files::{Opcode, OpcodeKind, OpcodeParameters, Point};
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// // Phase 0, one point and no rectangle; the point's row, then its column.
/// let bytes = [0_u32, 1, 0, 20, 31].into_iter().flat_map(u32::to_be_bytes).collect();
/// let opcode = Opcode::new(OpcodeKind::FixBadPixelsList.to_id(), [1, 3, 0, 0], bytes);
/// let Some(OpcodeParameters::FixBadPixelsList(fix)) = opcode.parameters() else {
///     return Err("not a list".into());
/// };
/// assert_eq!(fix.points(), [Point { x: 31, y: 20 }]);
/// assert!(fix.rectangles().is_empty());
/// # Ok(())
/// # }
/// ```
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct FixBadPixelsList {
    bayer_phase: u32,
    points: Vec<Point>,
    rectangles: Vec<Rectangle>,
}

impl FixBadPixelsList {
    /// The bytes of a point, two LONGs, and of a rectangle, four.
    const POINT: u64 = 8;
    const RECTANGLE: u64 = 16;

    fn read(fields: &mut Fields<'_>) -> Option<Self> {
        let bayer_phase = fields.long()?;
        let [points, rectangles] = [fields.long()?, fields.long()?];
        // It cannot overflow: two `u32`s times 8 and 16.
        let len = u64::from(points) * Self::POINT + u64::from(rectangles) * Self::RECTANGLE;
        if !fields.holds(len, 1) {
            return None;
        }
        let points = (0..points).map(|_| {
            let (y, x) = (fields.long()?, fields.long()?);
            Some(Point { x, y })
        });
        let points = points.collect::<Option<_>>()?;
        let rectangles = (0..rectangles).map(|_| fields.rectangle());
        Some(Self {
            bayer_phase,
            points,
            rectangles: rectangles.collect::<Option<_>>()?,
        })
    }

    /// The color of the image's top-left sample, by the numbers of
    /// [`FixBadPixelsConstant::bayer_phase`].
    #[must_use]
    pub fn bayer_phase(&self) -> u32 {
        self.bayer_phase
    }

    /// The bad pixels, in the order of the file.
    #[must_use]
    pub fn points(&self) -> &[Point] {
        &self.points
    }

    /// The rectangles whose pixels are all bad, in the order of the file.
    #[must_use]
    pub fn rectangles(&self) -> &[Rectangle] {
        &self.rectangles
    }
}

impl fmt::Debug for FixBadPixelsList {
    /// Writes the phase, and how many points and rectangles there are.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FixBadPixelsList")
            .field("bayer_phase", &self.bayer_phase)
            .field("points", &self.points.len())
            .field("rectangles", &self.rectangles.len())
            .finish()
    }
}

/// The parameters of [`OpcodeKind::MapTable`]: a table to put the samples of an
/// area through.
///
/// [`Debug`](fmt::Debug) prints how many entries the table has, which can be tens
/// of thousands, and not the entries. There is no `Default`: no table is the usual
/// one.
///
/// # Examples
///
/// ```
/// use raw_files::{Opcode, OpcodeKind, OpcodeParameters};
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// // An area of 4 × 2 samples of plane 0, and a table of 3 entries.
/// let mut bytes: Vec<u8> = [0_u32, 0, 2, 4, 0, 1, 1, 1, 3]
///     .into_iter()
///     .flat_map(u32::to_be_bytes)
///     .collect();
/// bytes.extend([0_u16, 10, 40].into_iter().flat_map(u16::to_be_bytes));
/// let opcode = Opcode::new(OpcodeKind::MapTable.to_id(), [1, 3, 0, 0], bytes);
/// let Some(OpcodeParameters::MapTable(map)) = opcode.parameters() else {
///     return Err("not a table".into());
/// };
/// assert_eq!(map.table().get(2), Some(&40));
/// # Ok(())
/// # }
/// ```
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct MapTable {
    area: OpcodeArea,
    table: Vec<u16>,
}

impl MapTable {
    /// The bytes of an entry, a SHORT.
    const ENTRY: u64 = 2;

    fn read(fields: &mut Fields<'_>) -> Option<Self> {
        let area = OpcodeArea::read(fields)?;
        let entries = fields.long()?;
        (entries != 0 && fields.holds(u64::from(entries), Self::ENTRY)).then(|| Self {
            area,
            table: fields.rest(u16::from_be_bytes),
        })
    }

    /// The samples that go through the table.
    #[must_use]
    pub fn area(&self) -> OpcodeArea {
        self.area
    }

    /// The entries. There is always one.
    ///
    /// In the list of [`OpcodeStage::Stored`](crate::OpcodeStage::Stored), a sample
    /// of value `n` becomes entry `n`. The specification does not say what becomes
    /// of one past the end. Nor does it say how a table works in the other lists,
    /// whose samples go from 0.0 to 1.0. No file measured has one there.
    #[must_use]
    pub fn table(&self) -> &[u16] {
        &self.table
    }
}

impl fmt::Debug for MapTable {
    /// Writes the area, and how many entries the table has.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MapTable")
            .field("area", &self.area)
            .field("table", &self.table.len())
            .finish()
    }
}

#[cfg(test)]
mod tests;
