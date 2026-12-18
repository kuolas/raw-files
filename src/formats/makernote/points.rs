// SPDX-License-Identifier: GPL-3.0-or-later

//! The tables of a body's autofocus points: where each autofocus point of
//! a body lies on its picture, which no file the body writes records.
//!
//! A Nikon DSLR shot through the viewfinder names the point the camera
//! used by its number, and records no position for it. A table gives, for
//! one body, each point's number, the center of its box and the box's
//! size, in the body's full-size output frame. The parts:
//!
//! - [`find`] finds a body's table by the file's Model alone;
//! - [`layout`] gives the table as the layout of the body's points
//!   ([`FocusLayout`]), which detection gives every file of that Model,
//!   whatever the shot and the file's format;
//! - [`PointTable`] holds one body's points, with what its record confirms
//!   of the way a file names them: the layout code, the mask's bit order
//!   ([`BitOrder`]), the crops ([`ConfirmedCrop`]) and the JPEG sizes
//!   ([`ConfirmedJpegSize`]). The Nikon reader places a named point with
//!   them.
//!
//! Every table is measured by the project, or by a contributor, on frames
//! shot with the body itself, as the
//! [decision to measure per-body tables in the project](https://github.com/kuolas/raw-files/blob/master/docs/architecture-decisions/adr017-per-body-tables-measured-by-the-project.md)
//! (ADR017) sets out. Its values are written from the body's record in the
//! NEF notes alone: the readings rounded to the pixel, not a grid fitted
//! to them, and nothing from another project's table. Each table carries
//! its [`Provenance`].
//!
//! Each body's table is a file of its own in this module's folder, named
//! after the body's Model in lower case with its spaces as underscores,
//! such as `nikon_d600.rs` for `NIKON D600`. It is registered by hand in
//! [`TABLES`], and a test fails on a table's file there that is not.
//!
//! One Model can carry two layouts, each under a layout code of its own:
//! ExifTool's published tag documentation, read as documentation, lists
//! two for the D780. So placing a named point takes the file's layout code
//! too, as the
//! [decision to place focus points from a table](https://github.com/kuolas/raw-files/blob/master/docs/architecture-decisions/adr018-focus-points-placed-from-a-table-and-the-points-used.md)
//! (ADR018) says.
//!
//! A body whose uncropped files record a CropHiSpeed cropped size other
//! than the original, as the D810's do, would have those files read as a
//! crop when a named point is placed. Check the body's uncropped
//! CropHiSpeed before adding its table.
//!
//! The NEF notes hold each body's record, with the procedure, the readings
//! and their tolerance (`docs/formats/nef/autofocus-points.md`, sections 1
//! and 2).

use crate::geometry::Size;
use crate::metadata::focus::{FocusLayout, FocusLayoutPoint};

mod nikon_d600;

/// Every table in raw-files, one per body, registered by hand: a table's
/// file in this module's folder that is not listed here fails the tests.
static TABLES: [&PointTable; 1] = [&nikon_d600::TABLE];

/// How long the mask of the points used is, in bytes: the seven bytes 8 to
/// 14 of AFInfo2 version 0100, which a shot through a DSLR's viewfinder
/// writes beside the number of the point it names. Every bit a table's
/// [`BitOrder`] gives one of its points lies in these bytes, which the
/// table tests check.
pub(in crate::formats) const MASK_LEN: usize = 7;

/// How a file's mask of the points used names a table's points: which bit
/// of the mask stands for which point. The bits are counted from the least
/// significant bit of the mask's first byte, so that bit k is bit k % 8 of
/// byte k / 8.
///
/// It is a fact of the body's layout, read off the single-point frames of
/// the body's record, as the procedure in the NEF notes says. No file
/// names its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::formats) enum BitOrder {
    /// Point n is bit n − 1: point 1 is the least significant bit of the
    /// first byte, point 9 the least significant of the second. The D600's
    /// order (`docs/formats/nef/autofocus-points.md`, section 2.3).
    NumberLessOne,
}

impl BitOrder {
    /// The bit that stands for point `number`, counted as the type's
    /// documentation says. `None` for a number no bit stands for, such as 0.
    /// Whether the bit lies in the mask is the reader's to check.
    fn bit(self, number: u16) -> Option<usize> {
        match self {
            BitOrder::NumberLessOne => usize::from(number).checked_sub(1),
        }
    }
}

/// One body's table of autofocus points: the body's Model, the frame the
/// points are measured in and every point, with what the body's record
/// confirms of the way a file names them, and where the values come from.
#[derive(Debug)]
pub(in crate::formats) struct PointTable {
    /// The body's Model, as the camera writes it in the Model tag, trimmed
    /// of padding as
    /// [`Camera::recorded_model`](crate::Camera::recorded_model) gives it,
    /// such as `NIKON D600`: what [`find`] matches a file's Model against.
    recorded_model: &'static str,
    /// The frame every point is measured in: the body's full-size output,
    /// the size of its full-size JPEG.
    frame: Size,
    /// Every point, in number order, from 1: its number as the camera
    /// writes it, the center of its box and the box's size, in `frame`.
    points: &'static [FocusLayoutPoint],
    /// The layout code the body writes beside a point number of this
    /// layout, AFInfo2's FocusPointSchema. A file names a point of this
    /// table only under this code, since one Model can carry two layouts.
    layout_code: u8,
    /// How the mask of the points used names each point by a bit.
    bit_order: BitOrder,
    /// The crops the record's crop frames confirm, each with its window. A
    /// file on any other crop gives no placed point.
    crops: &'static [ConfirmedCrop],
    /// The sizes of the body's JPEGs that show a window of the frame rather
    /// than the whole of it, each with its window. A JPEG of any other size
    /// shows the whole frame.
    jpeg_sizes: &'static [ConfirmedJpegSize],
    /// Where the table's values come from.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "the provenance is a record for readers of the table and for its tests, \
                      never read by the reader of a file"
        )
    )]
    provenance: Provenance,
}

/// A crop that a body's record confirms a named point can be placed on.
/// It holds the crop's setting, as CropHiSpeed's first value records it,
/// and the window a point placed on the crop is measured in: the size of
/// the crop's picture.
///
/// The window is measured on the record's crop frames, as the size of
/// their full-size previews and JPEGs, and lies centered in the table's
/// frame. No tag gives it: CropHiSpeed's cropped size counts the sensor's
/// pixels, the border of the stored raw data among them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::formats) struct ConfirmedCrop {
    /// The crop setting, CropHiSpeed's first value.
    code: u32,
    /// The size of the crop's picture, in the pixels of the table's frame.
    window: Size,
}

impl ConfirmedCrop {
    /// The crop of setting `code` whose picture is `window`, for tests
    /// that place points in a window no body has.
    #[cfg(test)]
    pub(in crate::formats) const fn new(code: u32, window: Size) -> ConfirmedCrop {
        ConfirmedCrop { code, window }
    }
}

/// A size of the body's uncropped JPEGs whose picture is not the whole
/// frame scaled: the JPEG's size, as its frame header gives it, and the
/// window of the table's frame that its picture shows.
///
/// The window is measured on the record's RAW+JPEG pairs at that size, by
/// fitting each JPEG onto the full-size preview of its own raw file, and
/// lies centered in the table's frame. No tag gives it, and the JPEG's
/// shape alone does not: the D600's Medium JPEG shows a window a few pixels
/// smaller than its frame (`docs/formats/nef/autofocus-points.md`, section
/// 2.9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::formats) struct ConfirmedJpegSize {
    /// The JPEG's size, as its frame header gives it.
    size: Size,
    /// The window of the frame its picture shows, in the pixels of the
    /// table's frame.
    window: Size,
}

impl ConfirmedJpegSize {
    /// The JPEG size `size` whose picture shows `window`, for tests that
    /// place points in a window no body has.
    #[cfg(test)]
    pub(in crate::formats) const fn new(size: Size, window: Size) -> ConfirmedJpegSize {
        ConfirmedJpegSize { size, window }
    }
}

/// Where a table's values come from, as the body's record in the NEF notes
/// gives it: a record for readers of the table. The table tests check that
/// it is filled in and that its frames are committed.
#[derive(Debug)]
#[cfg_attr(test, derive(Clone, Copy))]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the provenance is a record for readers of the table and for its tests, \
                  never read by the reader of a file"
    )
)]
struct Provenance {
    /// Who shot the frames the table is measured on.
    shot_by: &'static str,
    /// Who measured them.
    measured_by: &'static str,
    /// When they were measured, as a date, `YYYY-MM-DD`.
    measured_on: &'static str,
    /// The maker's software the frames were read in, and its version.
    software: &'static str,
    /// Which frames of the session the table is read from, and which
    /// calibrate the reading, by their numbers in the record.
    frames: &'static str,
    /// The folder in `tests/fixtures/` that holds the session's frames,
    /// such as `nikon-d600/`.
    fixtures: &'static str,
}

impl PointTable {
    /// The layout of the table's points, as
    /// [`Metadata::focus_layout`](crate::Metadata::focus_layout) gives it,
    /// through the checked [`FocusLayout::new`].
    ///
    /// It is `Some` for every registered table: the table tests check more
    /// than [`FocusLayout::new`] does. A table that failed them would give a
    /// file no layout ([`layout`]), never a panic.
    fn layout(&'static self) -> Option<FocusLayout> {
        FocusLayout::new(self.recorded_model, self.frame, self.points).ok()
    }

    /// The frame every point is measured in: the body's full-size output.
    pub(in crate::formats) fn frame(&self) -> Size {
        self.frame
    }

    /// Every point, in number order, from 1, as the table tests check.
    pub(in crate::formats) fn points(&self) -> &'static [FocusLayoutPoint] {
        self.points
    }

    /// The layout code a file writes beside a point number of this table.
    pub(in crate::formats) fn layout_code(&self) -> u8 {
        self.layout_code
    }

    /// The bit of the mask of the points used that stands for point
    /// `number`, by the table's [`BitOrder`]. `None` for a number no bit
    /// stands for. The table tests check that every point's bit lies inside
    /// the mask's [`MASK_LEN`] bytes.
    pub(in crate::formats) fn bit(&self, number: u16) -> Option<usize> {
        self.bit_order.bit(number)
    }

    /// The window of the crop whose setting, CropHiSpeed's first value, is
    /// `code`, in the pixels of the table's frame. `None` for a crop the
    /// record does not confirm. The table tests check that every window
    /// fits the frame and can be centered in it to the pixel.
    pub(in crate::formats) fn crop_window(&self, code: u32) -> Option<Size> {
        self.crops
            .iter()
            .find(|crop| crop.code == code)
            .map(|crop| crop.window)
    }

    /// The window of the frame that an uncropped JPEG of `size` shows, in
    /// the pixels of the table's frame. `None` for a size whose picture is
    /// the whole frame, or that the record did not measure. The table tests
    /// check that every window fits the frame, can be centered in it to the
    /// pixel, and has the shape of its JPEG size.
    pub(in crate::formats) fn jpeg_window(&self, size: Size) -> Option<Size> {
        self.jpeg_sizes
            .iter()
            .find(|jpeg| jpeg.size == size)
            .map(|jpeg| jpeg.window)
    }

    /// This table with `crops` as its confirmed crops, for tests that place
    /// points in a window no body has.
    #[cfg(test)]
    pub(in crate::formats) fn with_crops(&self, crops: &'static [ConfirmedCrop]) -> PointTable {
        PointTable { crops, ..*self }
    }

    /// This table with `jpeg_sizes` as its confirmed JPEG sizes, for tests
    /// that place points in a window no body has.
    #[cfg(test)]
    pub(in crate::formats) fn with_jpeg_sizes(
        &self,
        jpeg_sizes: &'static [ConfirmedJpegSize],
    ) -> PointTable {
        PointTable {
            jpeg_sizes,
            ..*self
        }
    }
}

/// The table of the body whose Model is `recorded_model`, matched exactly
/// against the table's Model, such as `NIKON D600`. `None` for a body
/// without a table. `recorded_model` is the file's Model as
/// [`Camera::recorded_model`](crate::Camera::recorded_model) gives it.
pub(in crate::formats) fn find(recorded_model: &str) -> Option<&'static PointTable> {
    TABLES
        .iter()
        .copied()
        .find(|table| table.recorded_model == recorded_model)
}

/// The layout of the autofocus points of the body whose Model is
/// `recorded_model`, as
/// [`Metadata::focus_layout`](crate::Metadata::focus_layout) gives it: its
/// table's ([`find`]). `None` for a body without a table.
pub(in crate::formats) fn layout(recorded_model: &str) -> Option<FocusLayout> {
    find(recorded_model).and_then(PointTable::layout)
}

#[cfg(test)]
mod tests;
