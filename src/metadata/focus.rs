// SPDX-License-Identifier: GPL-3.0-or-later

//! Where the camera's autofocus aimed.
//!
//! A viewer can mark on a preview the place where the camera focused. The
//! camera records it as the center of the focus area, the area's size when
//! it records one, the frame the two are measured in, which has the
//! picture's framing, and, when the file says, whether focus was confirmed.
//! [`Focus`] holds them, with where the point came from, a
//! [`FocusOrigin`], and a caller's tests build one through its checked
//! constructors.
//!
//! The camera may use several autofocus points for one picture, and may name
//! one of them the primary. [`FocusPoints`] holds them all, each a
//! [`FocusPoint`], in one frame, with the primary marked and where they
//! came from. The AF-area mode the camera was set to is a camera setting,
//! [`CameraSettings::focus_area_mode`](crate::CameraSettings::focus_area_mode).
//!
//! [`Metadata::focus_points`](crate::Metadata::focus_points) gives the points a
//! file records, if any, and
//! [`FocusPoints::primary_focus`] the primary alone, as a [`Focus`].
//! [`Metadata::focus_layout`](crate::Metadata::focus_layout) gives
//! every point of the body, a [`FocusLayout`] of [`FocusLayoutPoint`]s,
//! where raw-files has its table of them.

use std::fmt;

use crate::geometry::{Point, Size};
use crate::orientation::Orientation;
use crate::value_error::ValueError;

/// Where the camera's autofocus aimed, as the camera recorded it: the
/// center of the focus area, the area's size when the file records one,
/// the frame the two are measured in, whether the camera confirmed focus,
/// when the file says, and where the point came from.
///
/// It is the camera's record, never an estimate from the pixels, and not
/// proof of where the picture is sharpest: a body that focuses in front of
/// or behind the subject, or a subject that moved, puts the sharpest area
/// elsewhere.
///
/// # Coordinates
///
/// The center is a [`Point`], and the frame and the area are [`Size`]s,
/// all in pixels and in the orientation of the stored image, like every
/// size and preview the library reports: a viewer that rotates a preview
/// to show it upright turns the focus with it, by
/// [`turned_by`](Self::turned_by).
///
/// The center is a distance from the frame's left and top edges, so the
/// middle of the frame is at (width / 2, height / 2), as the cameras
/// record it: a Nikon Coolpix A focusing at the middle of its 4928 × 3264
/// frame records (2464, 1632), as on the raw.pixls.us sample 2238. An area
/// `w` × `h` centered at (x, y) spans from x - w / 2 to x + w / 2 across
/// and from y - h / 2 to y + h / 2 down. The values are whole numbers, as
/// the cameras store them; to place the focus in fractions of the frame,
/// divide x and the area's width by the [`frame`](Self::frame)'s width,
/// and y and the area's height by its height.
///
/// An odd side puts the area's two edges on that axis on half a pixel:
/// 291 pixels centered at x = 4905 span from 4759.5 to 5050.5. To draw
/// the area on whole pixels, keep its size and move the left edge half a
/// pixel toward the center. Rust's integer division, which drops the
/// half, does it: `x - w / 2` is 4760 here. Column x is then the middle
/// column of the area, with 145 columns on each side. The same holds
/// down, for the top edge, `y - h / 2`, and row y. Moved either way, an
/// area that fits by the rule of [`with_size`](Self::with_size) stays
/// inside the frame. [`top_left`](Self::top_left) gives the corner so
/// placed.
///
/// The frame has the framing of the picture, at whatever scale the file
/// records. A preview of the picture's shape has it too. A thumbnail may not:
/// most CR3 files have one of 160 × 120, with black bars above and below a 3:2
/// picture. To place the focus on a preview, scale x and the width by the
/// preview's width over the frame's, and y and the height by the heights;
/// [`scaled_to`](Self::scaled_to) does it, and says how far a preview's
/// shape may be from the frame's. Do not assume that the frame
/// equals [`Metadata::image_size`](crate::Metadata::image_size). They
/// differ where the camera's framing differs from the default crop, as on a
/// Sony picture taken at another aspect ratio than the sensor's; where the
/// stored raw is a smaller copy of the camera's output, as on a small raw;
/// and on the older Nikon bodies that record no crop area, whose image size
/// includes the border pixels.
///
/// # Which files record one
///
/// Nikon mirrorless bodies, Nikon DSLRs in live view, Sony bodies from
/// the ILCE-7RM2 on, and Canon cameras record a position. A Canon camera
/// records one for each of its focus areas. Where several are in focus, only its
/// compact cameras say which is the primary. The file of any other then gives
/// no `Focus`, and [`FocusPoints`] has the areas. A Nikon DSLR shot through the
/// viewfinder records only the number of an autofocus point, which the
/// library places in pixels from its table of the body's points, for a
/// body whose table it has, the Nikon D600: such a `Focus` has the
/// [`origin`](Self::origin) [`Table`](FocusOrigin::Table). The same shot
/// of any other body, the older bodies, which record only a point's
/// number, and a Nikon mirrorless body in some auto-area modes, which
/// records only the points it used, one bit per point, give no `Focus`; nor
/// does a shot in manual focus, which records none that means anything.
///
/// What each maker's files record, and which of its values a body leaves
/// out, is in
/// [the notes on Nikon's focus point](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#86-focus-point),
/// [the notes on Sony's](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/makernote-and-metadata.md#96-focus-point)
/// and [the notes on Canon's](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/makernote-and-metadata.md#13-the-focus).
///
/// The JPEG files ([`Format::Jpeg`](crate::Format::Jpeg)) and TIFF pictures
/// ([`Format::Tiff`](crate::Format::Tiff)) of those cameras record one too,
/// given under the shape rule that
/// [`Metadata::focus_points`](crate::Metadata::focus_points) states.
///
/// # Equality
///
/// Two values are equal when every value is the same as stored, the
/// [`origin`](Self::origin) included: a point the camera recorded and one
/// placed from a table at the same place are not equal. There is no
/// order: no order of focus records means anything, and sorting them
/// would suggest one. There is no `Default` either, since there is no
/// empty focus: a file that records none gives `None`.
///
/// # Examples
///
/// A Nikon Z 9's record, built a step at a time, the center and where it
/// came from first, then the area and whether focus was confirmed, and
/// placed on a 1920 × 1280 preview:
///
/// ```
/// use raw_files::{Focus, FocusOrigin, Point, Size};
///
/// # fn main() -> Result<(), raw_files::ValueError> {
/// let frame = Size { width: 8256, height: 5504 };
/// let focus = Focus::new(frame, Point { x: 4905, y: 2461 }, FocusOrigin::Recorded)?
///     .with_size(Size { width: 291, height: 323 })?
///     .with_in_focus(true);
/// let on_preview = focus.scaled_to(Size { width: 1920, height: 1280 })?;
/// assert_eq!(on_preview.center(), Point { x: 1141, y: 572 });
/// assert_eq!(on_preview.size(), Some(Size { width: 68, height: 75 }));
/// assert_eq!(on_preview.frame(), Size { width: 1920, height: 1280 });
/// assert_eq!(on_preview.in_focus(), Some(true));
/// assert_eq!(on_preview.origin(), FocusOrigin::Recorded);
/// # Ok(())
/// # }
/// ```
///
/// Where the camera focused on a file's largest preview:
///
/// ```no_run
/// use raw_files::{CameraFile, FocusPoints};
///
/// # fn main() -> raw_files::Result<()> {
/// let file = CameraFile::open("photo.nef")?;
/// let points = file.metadata().focus_points();
/// let focus = points.and_then(FocusPoints::primary_focus);
/// if let (Some(focus), Some(preview)) = (focus, file.largest_preview()) {
///     if let Ok(focus) = focus.scaled_to(preview.size()) {
///         let center = focus.center();
///         println!("focused at {center} on the preview");
///         if let Some(size) = focus.size() {
///             println!("on an area of {size} pixels");
///         }
///     }
/// }
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Focus {
    frame: Size,
    center: Point,
    size: Option<Size>,
    in_focus: Option<bool>,
    origin: FocusOrigin,
}

impl Focus {
    /// The focus centered at `center`, measured in `frame`, with where it
    /// came from, `origin`, no area and nothing said about whether the
    /// camera confirmed focus. [`with_size`](Self::with_size) adds the
    /// area and [`with_in_focus`](Self::with_in_focus) whether focus was
    /// confirmed.
    ///
    /// This is how the readers start every focus they return, and how a
    /// caller starts one for its tests. The origin is given here, and only
    /// here, so that every focus says where it came from as soon as it is
    /// built: [`Recorded`](FocusOrigin::Recorded) for a position the camera
    /// measured and wrote, and [`Table`](FocusOrigin::Table) for a point
    /// placed from a table of the body's autofocus points.
    ///
    /// # Errors
    ///
    /// In the order they are checked:
    ///
    /// - [`ZeroFrameSide`](ValueError::ZeroFrameSide) when either side of
    ///   `frame` is zero;
    /// - [`CenterOffFrame`](ValueError::CenterOffFrame) when `center` lies
    ///   outside the frame: its x is more than the frame's width, or its y
    ///   more than its height. The edges are on the frame, so a center at
    ///   x = width, on its right edge, is accepted.
    pub fn new(frame: Size, center: Point, origin: FocusOrigin) -> Result<Self, ValueError> {
        check_center(frame, center)?;
        Ok(Self {
            frame,
            center,
            size: None,
            in_focus: None,
            origin,
        })
    }

    /// This focus with an area of `size` around its center, in place of
    /// any area it had.
    ///
    /// A focus is `Copy`, and a refused area leaves the one it was offered
    /// to as it was, so whoever builds a focus chooses what an area that
    /// cannot be used costs.
    /// `Focus::new(frame, center, origin)?.with_size(size)?` gives no
    /// focus at all, and `focus.with_size(size).unwrap_or(focus)` keeps
    /// the point without an area. The readers choose by what the
    /// file means by an area with a zero side: no focus where the format
    /// writes it to say that it recorded no position, and the point alone
    /// where it writes it to say only that it recorded no size.
    ///
    /// # Errors
    ///
    /// In the order they are checked:
    ///
    /// - [`ZeroAreaSide`](ValueError::ZeroAreaSide) when either side of
    ///   `size` is zero;
    /// - [`AreaOffFrame`](ValueError::AreaOffFrame) when the area does not
    ///   fit inside the frame around its center. An area `w` pixels wide
    ///   centered at x spans from x - w / 2 to x + w / 2, which must lie
    ///   between 0 and the frame's width; in whole numbers, `w` is at most
    ///   2 × x and at most 2 × (width - x). The same holds down, for the
    ///   height, y and the frame's height. So an area 10 pixels wide fits
    ///   a center from x = 5 to x = width - 5, and one 11 pixels wide,
    ///   whose half is 5.5, from x = 6 to x = width - 6.
    pub fn with_size(self, size: Size) -> Result<Self, ValueError> {
        check_area(self.frame, self.center, size)?;
        Ok(Self {
            size: Some(size),
            ..self
        })
    }

    /// This focus with whether the camera confirmed focus, in place of
    /// what it had: `true` when the file records that the camera found
    /// focus, and `false` when it records a miss.
    ///
    /// A focus built without it says nothing, and its
    /// [`in_focus`](Self::in_focus) is `None`, as for a file that does not
    /// say. Once set, it can be replaced but not taken back to `None`.
    #[must_use]
    pub fn with_in_focus(self, in_focus: bool) -> Self {
        Self {
            in_focus: Some(in_focus),
            ..self
        }
    }

    /// The size of the frame the center and the area are measured in. It
    /// never has a zero side.
    #[must_use]
    pub fn frame(&self) -> Size {
        self.frame
    }

    /// The center of the focus area, as its distances from the left and top
    /// edges of the frame. It always lies within the frame, from 0 to the
    /// frame's width across and from 0 to its height down, the edges
    /// included.
    ///
    /// A caller reading the pixel at the center takes the pixel at column x
    /// and row y; for a center on the right edge, x = width, that is the
    /// last column, x - 1, and likewise the last row, y - 1, for a center
    /// on the bottom edge, y = height.
    #[must_use]
    pub fn center(&self) -> Point {
        self.center
    }

    /// The width and height of the focus area, or `None` when the file
    /// records no size.
    ///
    /// It never has a zero side, and it fits inside the frame around the
    /// center: across, from x - width / 2 to x + width / 2 lies between 0
    /// and the frame's width, so the width is at most 2 × x and at most
    /// 2 × (frame width - x); down, the same holds for the height, y and
    /// the frame's height.
    #[must_use]
    pub fn size(&self) -> Option<Size> {
        self.size
    }

    /// The top-left corner of the focus area, as its distances from the
    /// left and top edges of the frame, or `None` when the file records no
    /// size.
    ///
    /// For an area `w` × `h` centered at (x, y), it is at `x - w / 2`
    /// across and `y - h / 2` down, in whole numbers, so that an odd
    /// side's half pixel goes toward the center, as the
    /// [coordinates](Self#coordinates) say. The area fits inside the frame
    /// around its center, so the corner always lies on the frame, and the
    /// area spans from it `w` pixels across and `h` down, inside the frame.
    ///
    /// It is read from the center and the area each time it is asked for,
    /// so it has no `with_…` method of its own: [`new`](Self::new) sets the
    /// center and [`with_size`](Self::with_size) the area.
    ///
    /// To show the area turned with the picture, turn the focus with
    /// [`turned_by`](Self::turned_by) first, then take the corner. A corner
    /// taken first and then turned may be a pixel away on an axis whose
    /// side is odd, since the half pixel goes toward the center after the
    /// turn, not before it.
    ///
    /// # Examples
    ///
    /// The Z 9's 291 × 323 area centered at (4905, 2461), on its own and
    /// mirrored left to right:
    ///
    /// ```
    /// use raw_files::{Focus, FocusOrigin, Orientation, Point, Size};
    ///
    /// # fn main() -> Result<(), raw_files::ValueError> {
    /// let frame = Size { width: 8256, height: 5504 };
    /// let focus = Focus::new(frame, Point { x: 4905, y: 2461 }, FocusOrigin::Recorded)?
    ///     .with_size(Size { width: 291, height: 323 })?;
    /// // 4905 - 291 / 2 and 2461 - 323 / 2, each half dropped.
    /// assert_eq!(focus.top_left(), Some(Point { x: 4760, y: 2300 }));
    ///
    /// let mirrored = focus.turned_by(Orientation::FlipHorizontal);
    /// assert_eq!(mirrored.top_left(), Some(Point { x: 3206, y: 2300 }));
    ///
    /// // A focus recorded without its area has no corner.
    /// let point = Focus::new(frame, Point { x: 4905, y: 2461 }, FocusOrigin::Recorded)?;
    /// assert_eq!(point.top_left(), None);
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn top_left(&self) -> Option<Point> {
        self.size.map(|size| corner(self.center, size))
    }

    /// Whether the camera confirmed focus: `Some(true)` when it records that
    /// it found focus, `Some(false)` when it records a miss, and `None` when
    /// the file does not say.
    #[must_use]
    pub fn in_focus(&self) -> Option<bool> {
        self.in_focus
    }

    /// Where this point came from, as [`new`](Self::new) was given it. The
    /// readers give [`Recorded`](FocusOrigin::Recorded) for every position
    /// a camera wrote, and [`Table`](FocusOrigin::Table) for every point
    /// placed from a table.
    #[must_use]
    pub fn origin(&self) -> FocusOrigin {
        self.origin
    }

    /// The same focus measured in `frame`, such as a preview's size: always
    /// a focus when `frame` has no zero side, whose frame is `frame` and
    /// whose [`in_focus`](Self::in_focus) is this one's. It keeps this
    /// one's [`origin`](Self::origin) too.
    ///
    /// The center's x and the area's width are multiplied by the new width
    /// over the old, and y and the height by the heights, each rounded to
    /// the nearest pixel, a half rounding up, so the center stays within the
    /// new frame, from 0 to its width and height. An area that rounds to
    /// nothing keeps a side of one pixel.
    ///
    /// Each axis is scaled on its own, so the center keeps its place in
    /// proportion: a third of the way across the frame is a third of the way
    /// across the new one.
    ///
    /// A preview may not have quite the frame's shape. On the raw.pixls.us
    /// files measured, the largest preview is at most 8 pixels wider or
    /// narrower than the frame's shape gives at its height. For one, 1616 ×
    /// 1080 is 4 pixels narrower than a 6000 × 4000 frame scaled to that
    /// height. A smaller preview may differ by more: a 160 × 120 thumbnail
    /// of that frame is 20 pixels narrower. raw-files reads no pixel of a
    /// preview, so it cannot tell whether the camera cropped, padded or
    /// stretched one. Where it cropped or padded, the scaled center is off
    /// by up to that many pixels.
    ///
    /// Rounding can leave the area too large to fit around the center.
    /// The center is kept where it rounded to, and the area is trimmed on
    /// that axis, by as little as it takes, to fit by the rule of
    /// [`with_size`](Self::with_size). A center on an edge of the frame
    /// leaves no room for an area on that axis, and the size becomes
    /// `None`; on a frame only a few pixels across, rounding often puts the
    /// center there.
    ///
    /// Each call rounds to whole pixels. To place the focus on several
    /// frames, scale it from the focus as read each time, not from one
    /// already scaled, so that it is not rounded twice.
    ///
    /// # Errors
    ///
    /// [`ZeroFrameSide`](ValueError::ZeroFrameSide) when either side of
    /// `frame` is zero.
    pub fn scaled_to(&self, frame: Size) -> Result<Self, ValueError> {
        check_frame(frame)?;
        let (center, size) = scaled_point(self.center, self.size, self.frame, frame);
        // The scaled center lies on the frame, which has no zero side, so
        // this never refuses it.
        let mut focus = Self::new(frame, center, self.origin)?;
        if let Some(area) = size {
            // The scaled area fits around the center, so `with_size` never
            // refuses it; were it to, the focus would keep its point
            // without an area.
            focus = focus.with_size(area).unwrap_or(focus);
        }
        if let Some(in_focus) = self.in_focus {
            focus = focus.with_in_focus(in_focus);
        }
        Ok(focus)
    }

    /// The same focus where a viewer shows it once it has applied
    /// `orientation` to the picture, as a viewer does to show a preview
    /// upright. The frame, the center and the area turn with the picture;
    /// whether focus was confirmed and the [`origin`](Self::origin) are
    /// kept.
    ///
    /// An orientation is a turn clockwise, then a mirror left to right or
    /// none, as [`Orientation`'s table](Orientation#rotation-and-mirror)
    /// shows, so "turned" here covers the mirror too. The frame's and the
    /// area's width and height change places when
    /// [`swaps_dimensions`](Orientation::swaps_dimensions) says so. The
    /// rule an area fits by, that of [`with_size`](Self::with_size), is
    /// the same from either edge and on either axis, so the turned area
    /// still fits around the turned center, and this always gives a focus.
    ///
    /// Nothing is rounded: every value moves by whole pixels. So an
    /// orientation and then its inverse give this focus back:
    /// [`Rotate90`](Orientation::Rotate90) and
    /// [`Rotate270`](Orientation::Rotate270) undo each other, and each of
    /// the other six undoes itself.
    ///
    /// To show the focus on a preview, scale it to the preview's stored
    /// size first, then turn it, as the example does. A focus turned
    /// first would be scaled to the upright size, and the rounding of
    /// [`scaled_to`](Self::scaled_to), a half up, may then put it a pixel
    /// away.
    ///
    /// # Examples
    ///
    /// The Z 9's focus of [`Focus`]'s example, placed on a 1920 × 1280
    /// preview that a viewer turns 90 degrees clockwise to show upright:
    ///
    /// ```
    /// use raw_files::{Focus, FocusOrigin, Orientation, Point, Size};
    ///
    /// # fn main() -> Result<(), raw_files::ValueError> {
    /// let frame = Size { width: 8256, height: 5504 };
    /// let focus = Focus::new(frame, Point { x: 4905, y: 2461 }, FocusOrigin::Recorded)?
    ///     .with_size(Size { width: 291, height: 323 })?
    ///     .with_in_focus(true);
    /// let on_preview = focus.scaled_to(Size { width: 1920, height: 1280 })?;
    /// assert_eq!(on_preview.center(), Point { x: 1141, y: 572 });
    ///
    /// let upright = on_preview.turned_by(Orientation::Rotate90);
    /// assert_eq!(upright.frame(), Size { width: 1280, height: 1920 });
    /// assert_eq!(upright.center(), Point { x: 708, y: 1141 });
    /// assert_eq!(upright.size(), Some(Size { width: 75, height: 68 }));
    /// assert_eq!(upright.in_focus(), Some(true));
    /// // A turn the other way gives the focus on the preview back.
    /// assert_eq!(upright.turned_by(Orientation::Rotate270), on_preview);
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn turned_by(&self, orientation: Orientation) -> Self {
        // A turned focus passes the checks of `new` and `with_size`, as
        // the docs above say, so its values are set here, with no
        // `Result` to unwrap.
        Self {
            frame: turned_size(self.frame, orientation),
            center: turned_center(self.center, self.frame, orientation),
            size: self.size.map(|size| turned_size(size, orientation)),
            ..*self
        }
    }
}

/// Where a focus point came from: a position the camera measured, or a
/// point the camera named by number that raw-files placed from a table.
///
/// A viewer or a culler reads it to know what a [`Focus`] means and how
/// far it may lie from where the camera focused. A recorded position is
/// the camera's own measurement. A point placed from a table is where the
/// viewfinder's point lies on the picture, measured by the project on
/// frames shot with that body, to a few pixels. The two differ in error
/// and in meaning, so every point says which it is, as the
/// [decision to place focus points from a table](https://github.com/kuolas/raw-files/blob/master/docs/architecture-decisions/adr018-focus-points-placed-from-a-table-and-the-points-used.md)
/// records.
///
/// `FocusOrigin` is `#[non_exhaustive]`, so match on it with a wildcard
/// arm. It orders as its variants are listed, and a new variant is added
/// after the existing ones, so an order once observed holds. Its
/// [`name`](Self::name)s, which `Display` writes too, are "Recorded" and
/// "Placed from a table".
///
/// # Examples
///
/// ```
/// use raw_files::FocusOrigin;
///
/// assert_eq!(FocusOrigin::Recorded.name(), "Recorded");
/// assert_eq!(FocusOrigin::Table.to_string(), "Placed from a table");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum FocusOrigin {
    /// A position the camera measured and wrote: a Nikon mirrorless
    /// body's, a Nikon DSLR's in live view, a Sony body's with a
    /// FocusLocation, a Canon camera's focus areas.
    Recorded,
    /// A point the camera named by number, placed by raw-files from its
    /// table of the body's autofocus points, measured on frames shot with
    /// that body and read in the maker's software, such as a Nikon D600's
    /// point through the viewfinder: an estimate of where the viewfinder's
    /// point lies on the picture, not a position the camera measured. The
    /// [format notes](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/autofocus-points.md)
    /// record each body's table and its tolerance, a few pixels.
    Table,
}

impl FocusOrigin {
    /// The origin's name, for an information panel, such as "Placed from
    /// a table"; the type's docs list them all.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            FocusOrigin::Recorded => "Recorded",
            FocusOrigin::Table => "Placed from a table",
        }
    }
}

impl fmt::Display for FocusOrigin {
    /// Writes [`name`](FocusOrigin::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// One autofocus point of a picture, as a [`FocusPoints`] holds it: its
/// number, when the file gives one, the center of its area, the area's size
/// when the file records one, and whether the camera confirmed focus
/// there, when the file says.
///
/// The number is the camera's own name for the point, such as one of 1 to
/// 39 on a body with 39 points; a position the camera measured and wrote
/// has none. The center and the size are in pixels of the frame of the
/// list that holds the point, by the rules of [`Focus`]'s coordinates. A
/// point alone has no frame, so it is checked against one when it is
/// added to a list, by [`FocusPoints::with_point`], not when it is built.
///
/// Two points are equal when every value is the same as stored. There is
/// no order, as there is none for [`Focus`], and no `Default`, since a
/// point has a center.
///
/// # Examples
///
/// A point built a step at a time, and read back:
///
/// ```
/// use raw_files::{FocusPoint, Point, Size};
///
/// let point = FocusPoint::new(Point { x: 3008, y: 2008 })
///     .with_number(21)
///     .with_size(Size { width: 164, height: 164 })
///     .with_in_focus(true);
/// assert_eq!(point.number(), Some(21));
/// assert_eq!(point.center(), Point { x: 3008, y: 2008 });
/// assert_eq!(point.size(), Some(Size { width: 164, height: 164 }));
/// assert_eq!(point.in_focus(), Some(true));
///
/// let bare = FocusPoint::new(Point { x: 3008, y: 2008 });
/// assert_eq!((bare.number(), bare.size(), bare.in_focus()), (None, None, None));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FocusPoint {
    number: Option<u16>,
    center: Point,
    size: Option<Size>,
    in_focus: Option<bool>,
}

impl FocusPoint {
    /// The point centered at `center`, with no number, no area and nothing
    /// said about whether the camera confirmed focus there.
    /// [`with_number`](Self::with_number),
    /// [`with_size`](Self::with_size) and
    /// [`with_in_focus`](Self::with_in_focus) add them.
    ///
    /// Any center is accepted: [`FocusPoints::with_point`] checks it
    /// against the list's frame.
    #[must_use]
    pub fn new(center: Point) -> Self {
        Self {
            number: None,
            center,
            size: None,
            in_focus: None,
        }
    }

    /// This point with the camera's number for it, in place of any it had;
    /// [`number`](Self::number) reads it.
    #[must_use]
    pub fn with_number(self, number: u16) -> Self {
        Self {
            number: Some(number),
            ..self
        }
    }

    /// This point with an area of `size` around its center, in place of any
    /// it had; [`size`](Self::size) reads it.
    ///
    /// The size is stored as given: [`FocusPoints::with_point`] refuses a
    /// point whose area has a zero side or does not fit around its center
    /// in the list's frame, by the rule of [`Focus::with_size`].
    #[must_use]
    pub fn with_size(self, size: Size) -> Self {
        Self {
            size: Some(size),
            ..self
        }
    }

    /// This point with whether the camera confirmed focus there, in place
    /// of what it had: `true` when the file records that the camera found
    /// focus, and `false` when it records a miss;
    /// [`in_focus`](Self::in_focus) reads it.
    #[must_use]
    pub fn with_in_focus(self, in_focus: bool) -> Self {
        Self {
            in_focus: Some(in_focus),
            ..self
        }
    }

    /// The camera's number for the point, or `None` when the file gives
    /// none, as for a position the camera measured.
    #[must_use]
    pub fn number(&self) -> Option<u16> {
        self.number
    }

    /// The center of the point's area, as its distances from the left and
    /// top edges of the frame of the list that holds it.
    #[must_use]
    pub fn center(&self) -> Point {
        self.center
    }

    /// The width and height of the point's area, or `None` when the file
    /// records no size.
    #[must_use]
    pub fn size(&self) -> Option<Size> {
        self.size
    }

    /// The top-left corner of the point's area, as its distances from the
    /// left and top edges of the frame of the list that holds it, or `None`
    /// when the point has no size: for an area `w` × `h` centered at
    /// (x, y), `x - w / 2` across and `y - h / 2` down, in whole numbers,
    /// as [`Focus::top_left`] gives it.
    ///
    /// A point of a [`FocusPoints`] always has its corner on the list's
    /// frame, since [`FocusPoints::with_point`] refuses an area that does
    /// not fit around its center. A point built alone, which no frame has
    /// checked, gives 0 on an axis where its area would reach past zero:
    /// one centered at x = 10 with an area 30 pixels wide has its corner at
    /// x = 0, not at -5.
    ///
    /// It is read from the center and the area each time it is asked for,
    /// so it has no `with_…` method of its own: [`new`](Self::new) sets the
    /// center and [`with_size`](Self::with_size) the area. To show the
    /// points turned with the picture, turn the list with
    /// [`FocusPoints::turned_by`] first, then take the corners, as
    /// [`Focus::top_left`] says.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::{FocusPoint, Point, Size};
    ///
    /// let point = FocusPoint::new(Point { x: 3008, y: 2007 });
    /// assert_eq!(point.top_left(), None);
    /// let boxed = point.with_size(Size { width: 164, height: 164 });
    /// assert_eq!(boxed.top_left(), Some(Point { x: 2926, y: 1925 }));
    /// ```
    #[must_use]
    pub fn top_left(&self) -> Option<Point> {
        self.size.map(|size| corner(self.center, size))
    }

    /// Whether the camera confirmed focus at this point: `Some(true)` when
    /// it records that it found focus, `Some(false)` when it records a
    /// miss, and `None` when the file does not say.
    #[must_use]
    pub fn in_focus(&self) -> Option<bool> {
        self.in_focus
    }
}

/// The autofocus points the camera used for a picture: every point, each a
/// [`FocusPoint`], in the one frame they are all measured in; which of them
/// is the primary, when the file names one; and where the points came from.
///
/// A viewer draws the points over a preview, marks the primary and labels
/// them with the AF-area mode, a camera setting
/// ([`CameraSettings::focus_area_mode`](crate::CameraSettings::focus_area_mode)).
/// A caller that wants only one point reads
/// [`primary_focus`](Self::primary_focus). It is `None` where the file does not
/// say which of several points is the primary, and the caller then chooses among
/// [`points`](Self::points) by a rule of its own. The frame and the
/// points follow the rules of [`Focus`]: the frame has the framing of the
/// picture and no zero side, every center lies on the frame, its edges
/// included, and every area fits inside the frame around its center.
/// [`scaled_to`](Self::scaled_to) places the points on a preview. They are
/// in the order they were added, and the [`origin`](Self::origin) is the
/// whole list's.
///
/// A list of recorded positions has the origin
/// [`Recorded`](FocusOrigin::Recorded), and its points have no number. A Nikon or
/// a Sony camera records one position, which is the primary. A Canon camera records
/// one for each area in focus. Where it has several, only a compact camera says which
/// is the primary, and any other's list has none. A list placed from a table of the
/// body's points has a point for each point the camera used, each with its number, and
/// the origin [`Table`](FocusOrigin::Table);
/// [`Metadata::focus_points`](crate::Metadata::focus_points) says which.
///
/// # Equality
///
/// Two lists are equal when every value is the same as stored: the frame,
/// the points in order, the primary and the origin. There
/// is no order, as there is none for [`Focus`]. There is no `Default`
/// either, since a list has a frame: a file that records no point gives
/// `None`, and a list built for a test starts from its frame and its
/// origin ([`new`](Self::new)).
///
/// # Examples
///
/// Two points of a Nikon D600 shot in auto area, as a list placed from
/// its table holds them: points 1 and 13, in number order, each with its
/// 164 × 164 box at its place in the body's 6016 × 4016 frame, the second
/// the primary; then placed on a 1504 × 1004 preview:
///
/// ```
/// use raw_files::{FocusOrigin, FocusPoint, FocusPoints, Point, Size};
///
/// # fn main() -> Result<(), raw_files::ValueError> {
/// let frame = Size { width: 6016, height: 4016 };
/// let area = Size { width: 164, height: 164 };
/// let points = FocusPoints::new(frame, FocusOrigin::Table)?
///     .with_point(FocusPoint::new(Point { x: 3008, y: 2007 }).with_number(1).with_size(area))?
///     .with_point(FocusPoint::new(Point { x: 2768, y: 1503 }).with_number(13).with_size(area))?
///     .with_primary_index(1)?;
///
/// let on_preview = points.scaled_to(Size { width: 1504, height: 1004 })?;
/// let centers: Vec<Point> = on_preview.points().iter().map(FocusPoint::center).collect();
/// assert_eq!(centers, [Point { x: 752, y: 502 }, Point { x: 692, y: 376 }]);
/// assert_eq!(on_preview.primary().and_then(|point| point.number()), Some(13));
/// assert_eq!(
///     on_preview.primary().and_then(|point| point.size()),
///     Some(Size { width: 41, height: 41 })
/// );
/// assert_eq!(on_preview.origin(), FocusOrigin::Table);
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FocusPoints {
    frame: Size,
    points: Vec<FocusPoint>,
    primary: Option<usize>,
    origin: FocusOrigin,
}

impl FocusPoints {
    /// An empty list of points measured in `frame`, which came from
    /// `origin`, with no primary. [`with_point`](Self::with_point) adds the
    /// points, and [`with_primary_index`](Self::with_primary_index) marks
    /// the primary.
    ///
    /// This is how a caller starts a list for its tests. A file whose
    /// list would be empty gives none instead.
    ///
    /// # Errors
    ///
    /// [`ZeroFrameSide`](ValueError::ZeroFrameSide) when either side of
    /// `frame` is zero.
    pub fn new(frame: Size, origin: FocusOrigin) -> Result<Self, ValueError> {
        check_frame(frame)?;
        Ok(Self {
            frame,
            points: Vec::new(),
            primary: None,
            origin,
        })
    }

    /// This list with `point` added after the others.
    ///
    /// The list is taken by value, so a refused point costs the whole list:
    /// the error is the whole answer, and a caller that wants to keep the
    /// list without the point clones it first.
    ///
    /// # Errors
    ///
    /// In the order they are checked:
    ///
    /// - [`CenterOffFrame`](ValueError::CenterOffFrame) when the point's
    ///   center lies outside the frame, by the rule of [`Focus::new`];
    /// - [`ZeroAreaSide`](ValueError::ZeroAreaSide) when the point has an
    ///   area with a zero side;
    /// - [`AreaOffFrame`](ValueError::AreaOffFrame) when the point's area
    ///   does not fit inside the frame around the center, by the rule of
    ///   [`Focus::with_size`].
    pub fn with_point(mut self, point: FocusPoint) -> Result<Self, ValueError> {
        check_point(self.frame, point.center, point.size)?;
        self.points.push(point);
        Ok(self)
    }

    /// This list with the point at `index`, counted from 0 in the order the
    /// points were added, marked as the primary, in place of any marked
    /// before. [`primary_index`](Self::primary_index) reads the
    /// index back, and [`primary`](Self::primary) the point.
    ///
    /// # Errors
    ///
    /// [`PointIndexOutOfRange`](ValueError::PointIndexOutOfRange) when
    /// `index` is not that of a point added so far.
    pub fn with_primary_index(mut self, index: usize) -> Result<Self, ValueError> {
        if index >= self.points.len() {
            return Err(ValueError::PointIndexOutOfRange);
        }
        self.primary = Some(index);
        Ok(self)
    }

    /// The size of the frame every point is measured in. It never has a
    /// zero side.
    #[must_use]
    pub fn frame(&self) -> Size {
        self.frame
    }

    /// Where the points came from, the same for the whole list: a
    /// position the camera measured, or points placed from a table of the
    /// body's points.
    #[must_use]
    pub fn origin(&self) -> FocusOrigin {
        self.origin
    }

    /// Every point, in the order they were added. Each center lies on the
    /// frame, and each area fits inside it around its center. It is a
    /// slice: iterate it to draw every point, or index it with
    /// [`primary_index`](Self::primary_index) to find the primary among
    /// them. Empty only for a list built with no point added: a list a file
    /// gives has one at least.
    #[must_use]
    pub fn points(&self) -> &[FocusPoint] {
        &self.points
    }

    /// The primary point, or `None` when no point is marked as the primary.
    /// [`with_primary_index`](Self::with_primary_index) marks it, and
    /// [`primary_focus`](Self::primary_focus) gives it with its frame.
    #[must_use]
    pub fn primary(&self) -> Option<FocusPoint> {
        self.points.get(self.primary?).copied()
    }

    /// Where the primary point is in [`points`](Self::points), counted
    /// from 0 in the order the points were added, as
    /// [`with_primary_index`](Self::with_primary_index) takes it, or `None`
    /// when no point is marked as the primary.
    ///
    /// A viewer that draws every point and marks the primary compares each
    /// point's place with this index, not the point with
    /// [`primary`](Self::primary): two points of a list can hold the same
    /// values, and only the index says which of them is the primary.
    ///
    /// # Examples
    ///
    /// Points 1 and 13 of a Nikon D600, the second the primary, each
    /// marked by its place in the list:
    ///
    /// ```
    /// use raw_files::{FocusOrigin, FocusPoint, FocusPoints, Point, Size};
    ///
    /// # fn main() -> Result<(), raw_files::ValueError> {
    /// let frame = Size { width: 6016, height: 4016 };
    /// let points = FocusPoints::new(frame, FocusOrigin::Table)?
    ///     .with_point(FocusPoint::new(Point { x: 3008, y: 2007 }).with_number(1))?
    ///     .with_point(FocusPoint::new(Point { x: 2768, y: 1503 }).with_number(13))?;
    /// assert_eq!(points.primary_index(), None);
    ///
    /// let points = points.with_primary_index(1)?;
    /// assert_eq!(points.primary_index(), Some(1));
    /// let marks: Vec<bool> = (0..points.points().len())
    ///     .map(|index| points.primary_index() == Some(index))
    ///     .collect();
    /// assert_eq!(marks, [false, true]);
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn primary_index(&self) -> Option<usize> {
        self.primary
    }

    /// The same list measured in `frame`, such as a preview's size: always
    /// a list when `frame` has no zero side, whose frame is `frame`, with
    /// the same points in the same order, the same primary and the same
    /// origin.
    ///
    /// Each point is scaled as [`Focus::scaled_to`] scales one, by the same
    /// rounding and the same trimming: the center lands where it rounds to,
    /// on the new frame, an area that rounds to nothing keeps a side of one
    /// pixel, an area too large to fit around the center is trimmed to fit,
    /// and an area that cannot fit at all, around a center on an edge,
    /// becomes `None`. Its number and whether focus was confirmed are kept.
    ///
    /// Each call rounds to whole pixels. To place the points on several
    /// frames, scale them from the list as read each time, not from one
    /// already scaled, so that they are not rounded twice.
    ///
    /// # Errors
    ///
    /// [`ZeroFrameSide`](ValueError::ZeroFrameSide) when either side of
    /// `frame` is zero.
    pub fn scaled_to(&self, frame: Size) -> Result<Self, ValueError> {
        let mut scaled = Self::new(frame, self.origin)?;
        scaled.points.reserve(self.points.len());
        for point in &self.points {
            let (center, size) = scaled_point(point.center, point.size, self.frame, frame);
            // Every scaled center lies on the frame, and every area kept
            // fits around it, so `with_point` refuses none: the `?` never
            // returns.
            scaled = scaled.with_point(FocusPoint {
                center,
                size,
                ..*point
            })?;
        }
        scaled.primary = self.primary;
        Ok(scaled)
    }

    /// The same list where a viewer shows it once it has applied
    /// `orientation` to the picture, as a viewer does to show a preview
    /// upright: the frame and each point turned as [`Focus::turned_by`]
    /// turns a focus, by the same rule, so that it always gives a list.
    /// The points keep their numbers, their order and whether focus was
    /// confirmed at each, and the list keeps its primary and its
    /// [`origin`](Self::origin).
    ///
    /// An orientation is a turn, then a mirror or none, so "turned" here
    /// covers the mirror too. Nothing is rounded, so an orientation and
    /// then its inverse give this list back. To show the points on a
    /// preview, scale the list to the preview's stored size first, then
    /// turn it, as the example does; [`Focus::turned_by`] says why.
    ///
    /// # Examples
    ///
    /// The two points of the Nikon D600 of the type's example, placed on a
    /// 1504 × 1004 preview that a viewer turns 90 degrees
    /// counterclockwise to show upright:
    ///
    /// ```
    /// use raw_files::{FocusOrigin, FocusPoint, FocusPoints, Orientation, Point, Size};
    ///
    /// # fn main() -> Result<(), raw_files::ValueError> {
    /// let frame = Size { width: 6016, height: 4016 };
    /// let area = Size { width: 164, height: 164 };
    /// let points = FocusPoints::new(frame, FocusOrigin::Table)?
    ///     .with_point(FocusPoint::new(Point { x: 3008, y: 2007 }).with_number(1).with_size(area))?
    ///     .with_point(FocusPoint::new(Point { x: 2768, y: 1503 }).with_number(13).with_size(area))?
    ///     .with_primary_index(1)?;
    /// let on_preview = points.scaled_to(Size { width: 1504, height: 1004 })?;
    ///
    /// let upright = on_preview.turned_by(Orientation::Rotate270);
    /// assert_eq!(upright.frame(), Size { width: 1004, height: 1504 });
    /// let centers: Vec<Point> = upright.points().iter().map(FocusPoint::center).collect();
    /// assert_eq!(centers, [Point { x: 502, y: 752 }, Point { x: 376, y: 812 }]);
    /// assert_eq!(upright.primary().and_then(|point| point.number()), Some(13));
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn turned_by(&self, orientation: Orientation) -> Self {
        // Each turned point passes the checks of `with_point` in the
        // turned frame, as `Focus::turned_by` says, so the list is built
        // here, with no `Result` to unwrap.
        let points = self
            .points
            .iter()
            .map(|point| FocusPoint {
                center: turned_center(point.center, self.frame, orientation),
                size: point.size.map(|size| turned_size(size, orientation)),
                ..*point
            })
            .collect();
        Self {
            frame: turned_size(self.frame, orientation),
            points,
            ..*self
        }
    }

    /// The primary point as a [`Focus`], which holds this list's frame and its
    /// origin too, so that it is scaled and turned alone. `None` when no point is
    /// the primary.
    ///
    /// # Examples
    ///
    /// Where the camera focused, and whether it confirmed focus there:
    ///
    /// ```no_run
    /// use raw_files::{CameraFile, FocusPoints};
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// let points = file.metadata().focus_points();
    /// if let Some(focus) = points.and_then(FocusPoints::primary_focus) {
    ///     let (center, frame) = (focus.center(), focus.frame());
    ///     println!("focused at {center} on a frame of {frame} pixels");
    ///     match focus.in_focus() {
    ///         Some(true) => println!("in focus"),
    ///         Some(false) => println!("missed focus"),
    ///         None => println!("focus not recorded"),
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn primary_focus(&self) -> Option<Focus> {
        let point = self.primary()?;
        // `with_point` checked the point by the rules `Focus::new` and
        // `Focus::with_size` apply, in this frame, which has no zero side,
        // so neither refuses it: the two `?`s below never return.
        let mut focus = Focus::new(self.frame, point.center, self.origin).ok()?;
        if let Some(size) = point.size {
            focus = focus.with_size(size).ok()?;
        }
        if let Some(in_focus) = point.in_focus {
            focus = focus.with_in_focus(in_focus);
        }
        Some(focus)
    }
}

impl From<Focus> for FocusPoints {
    /// A list of one point, `focus`'s: in its frame and with its origin,
    /// the point with no number, `focus`'s center, area and whether focus
    /// was confirmed, as the primary. A single point is a list of one.
    fn from(focus: Focus) -> Self {
        Self {
            frame: focus.frame,
            points: vec![FocusPoint {
                number: None,
                center: focus.center,
                size: focus.size,
                in_focus: focus.in_focus,
            }],
            primary: Some(0),
            origin: focus.origin,
        }
    }
}

/// One autofocus point of a body's layout, as a [`FocusLayout`] holds it:
/// the camera's number for the point, the center of its box and the box's
/// size, in pixels of the layout's frame, by the rules of [`Focus`]'s
/// coordinates.
///
/// The number is the one the camera writes for the point, such as one of 1
/// to 39 on a body with 39 points, so a point of
/// [`Metadata::focus_points`](crate::Metadata::focus_points) is found in
/// the layout by its [`number`](FocusPoint::number). A point alone has no
/// frame, so it is checked against one, and against the layout's other
/// points, by [`FocusLayout::new`], not when it is built.
///
/// Two points are equal when the number, the center and the size are the
/// same. There is no order, as there is none for [`FocusPoint`], and no
/// `Default`, since a point has a number and a box.
///
/// # Examples
///
/// The center point of the Nikon D600's layout, from the record of the
/// Nikon D600 in the NEF format notes:
///
/// ```
/// use raw_files::{FocusLayoutPoint, Point, Size};
///
/// let size = Size { width: 164, height: 164 };
/// let point = FocusLayoutPoint::new(1, Point { x: 3008, y: 2007 }, size);
/// assert_eq!(point.number(), 1);
/// assert_eq!(point.center(), Point { x: 3008, y: 2007 });
/// assert_eq!(point.size(), Size { width: 164, height: 164 });
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FocusLayoutPoint {
    number: u16,
    center: Point,
    size: Size,
}

impl FocusLayoutPoint {
    /// The point numbered `number`, with a box of `size` centered at
    /// `center`, each stored as given: [`FocusLayout::new`] checks them
    /// against the layout's frame and its other points.
    ///
    /// It is `const`, so that a layout's points can be written as a
    /// `static` array, which [`FocusLayout::new`] borrows.
    #[must_use]
    pub const fn new(number: u16, center: Point, size: Size) -> Self {
        Self {
            number,
            center,
            size,
        }
    }

    /// The camera's number for the point, as it writes it in a file that
    /// names the point.
    #[must_use]
    pub fn number(&self) -> u16 {
        self.number
    }

    /// The center of the point's box, as its distances from the left and
    /// top edges of the layout's frame.
    #[must_use]
    pub fn center(&self) -> Point {
        self.center
    }

    /// The width and height of the point's box.
    #[must_use]
    pub fn size(&self) -> Size {
        self.size
    }

    /// The top-left corner of the point's box, as its distances from the
    /// left and top edges of the layout's frame: for a box `w` × `h`
    /// centered at (x, y), `x - w / 2` across and `y - h / 2` down, in
    /// whole numbers, as [`Focus::top_left`] gives it.
    ///
    /// A point of a [`FocusLayout`] or of a [`PlacedFocusLayout`] always
    /// has its corner on the layout's frame, since their constructors
    /// refuse a box that does not fit around its center. A point built
    /// alone, which no frame has checked, gives 0 on an axis where its box
    /// would reach past zero.
    ///
    /// It is read from the center and the box each time it is asked for,
    /// so it has no `with_…` method of its own: [`new`](Self::new) sets
    /// both. To draw the grid turned with the picture, turn the placed
    /// layout with [`PlacedFocusLayout::turned_by`] first, then take the
    /// corners, as [`Focus::top_left`] says.
    ///
    /// # Examples
    ///
    /// The center point of the Nikon D600's layout:
    ///
    /// ```
    /// use raw_files::{FocusLayoutPoint, Point, Size};
    ///
    /// let size = Size { width: 164, height: 164 };
    /// let point = FocusLayoutPoint::new(1, Point { x: 3008, y: 2007 }, size);
    /// assert_eq!(point.top_left(), Point { x: 2926, y: 1925 });
    /// ```
    #[must_use]
    pub fn top_left(&self) -> Point {
        corner(self.center, self.size)
    }
}

/// Where every autofocus point of a body lies on the picture, as
/// raw-files' table of that body holds it: each point's number, as the
/// camera writes it, the center of its box and the box's size, each a
/// [`FocusLayoutPoint`], all in one frame, the body's full-size output. The
/// table is measured by the project on frames shot with that body and
/// read in the maker's software, as the
/// [decision to measure per-body tables in the project](https://github.com/kuolas/raw-files/blob/master/docs/architecture-decisions/adr017-per-body-tables-measured-by-the-project.md)
/// sets out.
///
/// A viewer reads from it the grid of points the photographer saw in the
/// viewfinder, and finds in it each point of
/// [`Metadata::focus_points`](crate::Metadata::focus_points) by its number
/// with [`point`](Self::point). The points are in rising order of their
/// numbers, each number above 0 and given once. The centers and the boxes
/// follow the rules of [`Focus`]'s coordinates: every center lies on the
/// frame, its edges included, and every box fits inside the frame around
/// its center.
///
/// The frame is the table's, whatever the shot. On a shot in a crop mode,
/// and in a JPEG of a size whose picture shows a window of the frame
/// rather than the whole of it, such as the Nikon D600's Medium JPEG, the
/// picture and its previews
/// [ready to show](crate::PreviewFormat::is_ready_to_show) have the framing of
/// that window, as the
/// [decision to report the points the camera used, and to keep each crop's and JPEG size's window in the table](https://github.com/kuolas/raw-files/blob/master/docs/architecture-decisions/adr018-focus-points-placed-from-a-table-and-the-points-used.md)
/// says. A [`PlacedFocusLayout`] holds the layout placed on the picture,
/// in the picture's frame, and is the one to scale onto a preview:
/// [`Metadata::placed_focus_layout`](crate::Metadata::placed_focus_layout)
/// gives it.
///
/// The readers give a layout only for a body whose table is in raw-files;
/// [`Metadata::focus_layout`](crate::Metadata::focus_layout) says which
/// files have one.
///
/// # Equality
///
/// Two layouts are equal when every value is the same: the Model text,
/// the frame and the points, compared by their values and in order, not by
/// where they are stored, so two `static` arrays of the same points give
/// equal layouts. There is no order, as there is none for [`Focus`]. There
/// is no `Default` either, since a layout has a body and at least one
/// point: a body without a table gives `None`.
///
/// # Examples
///
/// Three points of the Nikon D600's layout, from the record of the
/// Nikon D600 in the NEF format notes: the center point, 1, the top point
/// of the left one of the three middle columns, 13, and the top point
/// of the leftmost column, 38, each with its 164 × 164 box, in the
/// body's 6016 × 4016 frame. [`FocusLayoutPoint::new`] is `const`, so the
/// points can be a `static` array, which the layout borrows:
///
/// ```
/// use raw_files::{FocusLayout, FocusLayoutPoint, Point, Size};
///
/// const BOX: Size = Size { width: 164, height: 164 };
/// static POINTS: [FocusLayoutPoint; 3] = [
///     FocusLayoutPoint::new(1, Point { x: 3008, y: 2007 }, BOX),
///     FocusLayoutPoint::new(13, Point { x: 2768, y: 1503 }, BOX),
///     FocusLayoutPoint::new(38, Point { x: 1812, y: 1705 }, BOX),
/// ];
///
/// # fn main() -> Result<(), raw_files::ValueError> {
/// let frame = Size { width: 6016, height: 4016 };
/// let layout = FocusLayout::new("NIKON D600", frame, &POINTS)?;
/// assert_eq!(layout.recorded_model(), "NIKON D600");
/// assert_eq!(layout.frame(), frame);
/// assert_eq!(layout.points().len(), 3);
/// assert_eq!(
///     layout.point(38).map(|point| point.center()),
///     Some(Point { x: 1812, y: 1705 })
/// );
/// // The D600 has a point 2, but these three points leave it out.
/// assert_eq!(layout.point(2), None);
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FocusLayout {
    recorded_model: &'static str,
    frame: Size,
    points: &'static [FocusLayoutPoint],
}

impl FocusLayout {
    /// The layout of the body whose Model is `recorded_model`, its points
    /// `points`, all in `frame`.
    ///
    /// The Model is stored as given, and the points are borrowed, in the
    /// order given, not copied, so a layout is `Copy`: a text, a frame and
    /// a slice. This is how a caller builds a layout for its tests.
    ///
    /// Both are `'static`, since raw-files' own layouts are static tables. A
    /// caller that loads a layout at run time leaks its Model and its points,
    /// with [`String::leak`] and [`Vec::leak`]. Leaked memory is never freed,
    /// even when `new` refuses the layout, so this suits a layout loaded once
    /// and kept for the rest of the program.
    ///
    /// # Errors
    ///
    /// In the order they are checked, the points one at a time, in the
    /// order given, each by the last four rules:
    ///
    /// - [`ZeroFrameSide`](ValueError::ZeroFrameSide) when either side of
    ///   `frame` is zero;
    /// - [`NoPoints`](ValueError::NoPoints) when `points` is empty;
    /// - [`PointNumbersNotRising`](ValueError::PointNumbersNotRising) when
    ///   a point's number is 0, which Nikon writes for no point, or is not
    ///   greater than the number of the point before it, so the points are
    ///   in rising order of their numbers and no number is given twice;
    /// - [`CenterOffFrame`](ValueError::CenterOffFrame) when a point's
    ///   center lies outside the frame, by the rule of [`Focus::new`];
    /// - [`ZeroAreaSide`](ValueError::ZeroAreaSide) when a point's box has
    ///   a zero side;
    /// - [`AreaOffFrame`](ValueError::AreaOffFrame) when a point's box does
    ///   not fit inside the frame around its center, by the rule of
    ///   [`Focus::with_size`].
    ///
    /// # Examples
    ///
    /// A layout loaded at run time:
    ///
    /// ```
    /// use raw_files::{FocusLayout, FocusLayoutPoint, Point, Size};
    ///
    /// # fn main() -> Result<(), raw_files::ValueError> {
    /// // The values a program read from a file of its own.
    /// let model = String::from("NIKON D600");
    /// let frame = Size { width: 6016, height: 4016 };
    /// let size = Size { width: 164, height: 164 };
    /// let center = FocusLayoutPoint::new(1, Point { x: 3008, y: 2007 }, size);
    /// let points = vec![center];
    ///
    /// let layout = FocusLayout::new(model.leak(), frame, points.leak())?;
    /// assert_eq!(layout.point(1), Some(center));
    /// # Ok(())
    /// # }
    /// ```
    pub fn new(
        recorded_model: &'static str,
        frame: Size,
        points: &'static [FocusLayoutPoint],
    ) -> Result<Self, ValueError> {
        check_frame(frame)?;
        if points.is_empty() {
            return Err(ValueError::NoPoints);
        }
        check_layout_points(frame, points)?;
        Ok(Self {
            recorded_model,
            frame,
            points,
        })
    }

    /// The Model the layout is for, as the camera writes it in the Model
    /// tag, trimmed of padding as
    /// [`Camera::recorded_model`](crate::Camera::recorded_model) gives it,
    /// such as `NIKON D600`.
    #[must_use]
    pub fn recorded_model(&self) -> &'static str {
        self.recorded_model
    }

    /// The size of the frame every point is measured in: the body's
    /// full-size output, whatever the shot. It never has a zero side.
    #[must_use]
    pub fn frame(&self) -> Size {
        self.frame
    }

    /// Every point, in rising order of their numbers, as given to
    /// [`new`](Self::new). There is at least one; each number is above 0
    /// and above the number before it, so no two points share one; each
    /// center lies on the frame, and each box fits inside it around its
    /// center.
    #[must_use]
    pub fn points(&self) -> &'static [FocusLayoutPoint] {
        self.points
    }

    /// The point numbered `number`, or `None` when the layout has no point of
    /// that number, as for 0, which no point has. A point of
    /// [`Metadata::focus_points`](crate::Metadata::focus_points) is found here
    /// by its [`number`](FocusPoint::number).
    #[must_use]
    pub fn point(&self, number: u16) -> Option<FocusLayoutPoint> {
        // `new` takes the points only in rising order of their numbers.
        point_numbered(self.points, number)
    }
}

/// The layout of a body's autofocus points placed on a file's picture:
/// every point of the body's table that the picture shows, each a
/// [`FocusLayoutPoint`] with its number, the center of its box and the
/// box's size, in the picture's frame: the part of the table's frame
/// that the picture shows, in the table's pixels.
/// [`Metadata::placed_focus_layout`](crate::Metadata::placed_focus_layout)
/// gives it, and says which files have one.
///
/// A viewer draws from it the grid of points the photographer saw in the
/// viewfinder over a preview of the picture, a crop's included.
/// [`scaled_to`](Self::scaled_to) places the grid on the preview's size,
/// and [`point`](Self::point) finds in it, by number, each point of
/// [`Metadata::focus_points`](crate::Metadata::focus_points) placed from
/// the table.
///
/// It differs from [`FocusLayout`] in its frame. A [`FocusLayout`] is the
/// body's table, in the table's frame, the body's full-size output,
/// whatever the shot. A placed layout is in the frame of the picture,
/// which on a crop is a window of the table's frame. So only a placed
/// layout has the framing of the previews
/// [ready to show](crate::PreviewFormat::is_ready_to_show) on every file, and
/// only it can be scaled onto one; [`FocusLayout`] has no
/// [`scaled_to`](Self::scaled_to).
///
/// The points are in rising order of their numbers, each number above 0
/// and given once. The centers and the boxes follow the rules of
/// [`Focus`]'s coordinates: every center lies on the frame, its edges
/// included, and every box fits inside the frame around its center. A
/// point of the table whose box the picture does not hold whole is left
/// out, so a placed layout may hold fewer points than the table, or none.
///
/// # Equality
///
/// Two placed layouts are equal when the frame and the points, in order,
/// are the same. There is no order, as there is none for [`Focus`]. There
/// is no `Default` either, since a placed layout has a frame: a file whose
/// picture's place in the table is not known gives `None`.
///
/// # Examples
///
/// Three points of the Nikon D600's layout placed on its DX crop, whose
/// picture is the centered 3936 × 2624 window of the body's 6016 × 4016
/// frame: the center point, 1, the top point of the left one of the three
/// middle columns, 13, and the top point of the leftmost column, 38, each
/// with its 164 × 164 box, moved by the window's origin, (1040, 696). Then
/// placed on a 984 × 656 preview, a quarter of the window:
///
/// ```
/// use raw_files::{FocusLayoutPoint, PlacedFocusLayout, Point, Size};
///
/// # fn main() -> Result<(), raw_files::ValueError> {
/// let window = Size { width: 3936, height: 2624 };
/// let size = Size { width: 164, height: 164 };
/// let layout = PlacedFocusLayout::new(
///     window,
///     vec![
///         FocusLayoutPoint::new(1, Point { x: 1968, y: 1311 }, size),
///         FocusLayoutPoint::new(13, Point { x: 1728, y: 807 }, size),
///         FocusLayoutPoint::new(38, Point { x: 772, y: 1009 }, size),
///     ],
/// )?;
/// assert_eq!(layout.frame(), window);
/// assert_eq!(layout.points().len(), 3);
///
/// let on_preview = layout.scaled_to(Size { width: 984, height: 656 })?;
/// let point = on_preview.point(38);
/// assert_eq!(point.map(|point| point.center()), Some(Point { x: 193, y: 252 }));
/// assert_eq!(point.map(|point| point.size()), Some(Size { width: 41, height: 41 }));
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PlacedFocusLayout {
    frame: Size,
    points: Vec<FocusLayoutPoint>,
}

impl PlacedFocusLayout {
    /// The layout placed on a picture of size `frame`, its points
    /// `points`, in the order given. It may hold no points: a picture can
    /// leave every point of the table out.
    ///
    /// The points are taken by value, and kept. This is how a caller
    /// builds a placed layout for its tests.
    ///
    /// # Errors
    ///
    /// In the order they are checked, the points one at a time, in the
    /// order given, each by the last four rules:
    ///
    /// - [`ZeroFrameSide`](ValueError::ZeroFrameSide) when either side of
    ///   `frame` is zero;
    /// - [`PointNumbersNotRising`](ValueError::PointNumbersNotRising) when
    ///   a point's number is 0 or is not greater than the number of the
    ///   point before it, as for [`FocusLayout::new`];
    /// - [`CenterOffFrame`](ValueError::CenterOffFrame) when a point's
    ///   center lies outside the frame, by the rule of [`Focus::new`];
    /// - [`ZeroAreaSide`](ValueError::ZeroAreaSide) when a point's box has
    ///   a zero side;
    /// - [`AreaOffFrame`](ValueError::AreaOffFrame) when a point's box does
    ///   not fit inside the frame around its center, by the rule of
    ///   [`Focus::with_size`].
    pub fn new(frame: Size, points: Vec<FocusLayoutPoint>) -> Result<Self, ValueError> {
        check_frame(frame)?;
        check_layout_points(frame, &points)?;
        Ok(Self { frame, points })
    }

    /// The size of the frame every point is measured in: the part of the
    /// table's frame that the picture shows, in the table's pixels. It
    /// has the framing of the picture and its previews
    /// [ready to show](crate::PreviewFormat::is_ready_to_show), but not always
    /// the picture's size: on a JPEG smaller than the table's frame it is
    /// still the table's. So scale the layout onto any picture or such
    /// preview, the picture itself included ([`scaled_to`](Self::scaled_to)).
    /// It never has a zero side.
    #[must_use]
    pub fn frame(&self) -> Size {
        self.frame
    }

    /// Every point the picture shows, in rising order of their numbers.
    /// Each number is above 0 and above the number before it, so no two
    /// points share one; each center lies on the frame, and each box fits
    /// inside it around its center. Empty when the picture holds no point's
    /// box whole.
    #[must_use]
    pub fn points(&self) -> &[FocusLayoutPoint] {
        &self.points
    }

    /// The point numbered `number`, or `None` when the layout has no point
    /// of that number: the body has none, as for 0, or the picture leaves
    /// it out. A point of
    /// [`Metadata::focus_points`](crate::Metadata::focus_points) placed
    /// from the table is found here by its
    /// [`number`](FocusPoint::number).
    #[must_use]
    pub fn point(&self, number: u16) -> Option<FocusLayoutPoint> {
        // `new` takes the points only in rising order of their numbers.
        point_numbered(&self.points, number)
    }

    /// The same layout measured in `frame`, such as a preview's size:
    /// always a layout when `frame` has no zero side, whose frame is
    /// `frame`, with the same points in the same order but for those left
    /// out below.
    ///
    /// Each point is scaled as [`FocusPoints::scaled_to`] scales one, by
    /// the same rounding and the same trimming: the center lands where it
    /// rounds to, on the new frame, a box that rounds to nothing keeps a
    /// side of one pixel, and a box too large to fit around the center is
    /// trimmed to fit. A point whose box cannot fit at all, around a
    /// center on an edge of the new frame, is left out, since every point
    /// of a layout has a box. Rounding puts a center on an edge only on a
    /// frame a few pixels across: on the Nikon D600's layout, one or two.
    ///
    /// Each call rounds to whole pixels. To place the layout on several
    /// frames, scale it from the layout as read each time, not from one
    /// already scaled, so that it is not rounded twice.
    ///
    /// # Errors
    ///
    /// [`ZeroFrameSide`](ValueError::ZeroFrameSide) when either side of
    /// `frame` is zero.
    pub fn scaled_to(&self, frame: Size) -> Result<Self, ValueError> {
        check_frame(frame)?;
        let points = self
            .points
            .iter()
            .filter_map(|point| {
                let (center, size) =
                    scaled_point(point.center, Some(point.size), self.frame, frame);
                Some(FocusLayoutPoint {
                    center,
                    size: size?,
                    ..*point
                })
            })
            .collect();
        // Every scaled center lies on the frame, every box kept fits
        // around it, and the numbers keep their order, so `new` refuses
        // none: it returns the layout, never an error.
        Self::new(frame, points)
    }

    /// The same layout where a viewer shows it once it has applied
    /// `orientation` to the picture, as a viewer does to show a preview
    /// upright: the frame and each point's center and box turned as
    /// [`Focus::turned_by`] turns a focus, by the same rule, so that it
    /// always gives a layout. Every point is kept, with its number, in the
    /// same order, so [`point`](Self::point) still finds each by its
    /// number.
    ///
    /// An orientation is a turn, then a mirror or none, so "turned" here
    /// covers the mirror too. Nothing is rounded, so an orientation and
    /// then its inverse give this layout back. To draw the grid on a
    /// preview, scale the layout to the preview's stored size first, then
    /// turn it, as the example does; [`Focus::turned_by`] says why.
    ///
    /// # Examples
    ///
    /// Point 38 of the type's example, placed on the 984 × 656 preview,
    /// then mirrored left to right, as a viewer shows a preview whose
    /// orientation is [`FlipHorizontal`](Orientation::FlipHorizontal):
    ///
    /// ```
    /// use raw_files::{FocusLayoutPoint, Orientation, PlacedFocusLayout, Point, Size};
    ///
    /// # fn main() -> Result<(), raw_files::ValueError> {
    /// let window = Size { width: 3936, height: 2624 };
    /// let size = Size { width: 164, height: 164 };
    /// let layout = PlacedFocusLayout::new(
    ///     window,
    ///     vec![FocusLayoutPoint::new(38, Point { x: 772, y: 1009 }, size)],
    /// )?;
    /// let on_preview = layout.scaled_to(Size { width: 984, height: 656 })?;
    /// assert_eq!(on_preview.point(38).map(|point| point.center()), Some(Point { x: 193, y: 252 }));
    ///
    /// let shown = on_preview.turned_by(Orientation::FlipHorizontal);
    /// assert_eq!(shown.frame(), Size { width: 984, height: 656 });
    /// assert_eq!(shown.point(38).map(|point| point.center()), Some(Point { x: 791, y: 252 }));
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn turned_by(&self, orientation: Orientation) -> Self {
        // Each turned point passes the checks of `new` in the turned
        // frame, its number in its place, as `Focus::turned_by` says, so
        // the layout is built here, with no `Result` to unwrap.
        let points = self
            .points
            .iter()
            .map(|point| FocusLayoutPoint {
                center: turned_center(point.center, self.frame, orientation),
                size: turned_size(point.size, orientation),
                ..*point
            })
            .collect();
        Self {
            frame: turned_size(self.frame, orientation),
            points,
        }
    }
}

/// Whether `points`, the points of a layout in the frame `frame`, are
/// in rising order of their numbers, the first above 0, and each lies on
/// the frame by [`check_point`], checked a point at a time, in the order
/// given: the rules [`FocusLayout::new`] and [`PlacedFocusLayout::new`]
/// check their points by. `frame` has no zero side, checked first by the
/// callers.
fn check_layout_points(frame: Size, points: &[FocusLayoutPoint]) -> Result<(), ValueError> {
    // Each number must be greater than the one before it, the first
    // greater than 0, which Nikon writes for no point: so no number is
    // 0 or given twice, and `point_numbered` can search the points by
    // number.
    let mut before = 0;
    for point in points {
        if point.number <= before {
            return Err(ValueError::PointNumbersNotRising);
        }
        check_point(frame, point.center, Some(point.size))?;
        before = point.number;
    }
    Ok(())
}

/// The point of `points` numbered `number`, or `None` when none is.
/// `points` is in rising order of their numbers, as
/// [`check_layout_points`] checks it, so it is searched by halves.
fn point_numbered(points: &[FocusLayoutPoint], number: u16) -> Option<FocusLayoutPoint> {
    points
        .binary_search_by_key(&number, |point| point.number)
        .ok()
        .and_then(|index| points.get(index))
        .copied()
}

/// Whether a point centered at `center`, with an area of `size` when it has
/// one, lies on the frame `frame`: [`Focus::new`]'s check of the center
/// ([`check_center`]), then [`Focus::with_size`]'s of the area
/// ([`check_area`]). The one rule a focus is checked by is so the one a
/// [`FocusPoints`], a [`FocusLayout`] and a [`PlacedFocusLayout`] check
/// each of their points by,
/// and its `is_ok()` the one by which the Nikon MakerNote's reader drops a
/// point placed from a table that the crop's window leaves out.
pub(crate) fn check_point(
    frame: Size,
    center: Point,
    size: Option<Size>,
) -> Result<(), ValueError> {
    check_center(frame, center)?;
    match size {
        Some(size) => check_area(frame, center, size),
        None => Ok(()),
    }
}

/// Whether `frame` has no zero side, the first rule of [`Focus::new`].
fn check_frame(frame: Size) -> Result<(), ValueError> {
    if frame.width == 0 || frame.height == 0 {
        return Err(ValueError::ZeroFrameSide);
    }
    Ok(())
}

/// Whether a center at `center` lies on the frame `frame`, the rule of
/// [`Focus::new`]: the frame has no zero side ([`check_frame`]), and the
/// center is no further across than the frame's width and no further down
/// than its height, so that a center on an edge lies on it.
fn check_center(frame: Size, center: Point) -> Result<(), ValueError> {
    check_frame(frame)?;
    if center.x > frame.width || center.y > frame.height {
        return Err(ValueError::CenterOffFrame);
    }
    Ok(())
}

/// Whether an area of `size` around a center at `center` lies on the frame
/// `frame`, the rule of [`Focus::with_size`]: the area has no zero side,
/// and it fits inside the frame around the center across and down
/// ([`fits`]).
fn check_area(frame: Size, center: Point, size: Size) -> Result<(), ValueError> {
    if size.width == 0 || size.height == 0 {
        return Err(ValueError::ZeroAreaSide);
    }
    if !(fits(center.x, size.width, frame.width) && fits(center.y, size.height, frame.height)) {
        return Err(ValueError::AreaOffFrame);
    }
    Ok(())
}

/// Whether an area `side` pixels across, centered at `center`, lies inside
/// a frame `frame` pixels across, on one axis: from `center - side / 2` to
/// `center + side / 2` lies between 0 and `frame`, that is, `side` is at
/// most `2 * center` and at most `2 * (frame - center)`. Half the side is
/// rounded up, which in whole numbers is the same test. Summed in 64 bits,
/// so that no `u32` can overflow it.
fn fits(center: u32, side: u32, frame: u32) -> bool {
    let half = side.div_ceil(2);
    half <= center && u64::from(center) + u64::from(half) <= u64::from(frame)
}

/// `value`, measured on an axis `old` pixels long, measured on one `new`
/// pixels long instead: multiplied by `new` over `old` and rounded to the
/// nearest whole number, a half rounding up.
///
/// The product and the half of `old` added to it fit in 64 bits for any
/// `u32`s. `old` must not be zero, for it divides: here it is a side of
/// the frame of a [`Focus`] or of a [`FocusPoints`], which never is, and
/// the Nikon MakerNote's reader, which sizes a crop's window to a JPEG's
/// shape with it, refuses a JPEG side of zero first. A result too large
/// for a `u32`, which a value on the old frame cannot give but a window's
/// side can, saturates, at `u32::MAX`.
pub(crate) fn scale(value: u32, old: u32, new: u32) -> u32 {
    let old = u64::from(old);
    let scaled = (u64::from(value) * u64::from(new) + old / 2) / old;
    u32::try_from(scaled).unwrap_or(u32::MAX)
}

/// `side`, shortened as little as it takes for an area centered at `center`
/// to fit a frame `frame` pixels across by the rule of [`fits`]: to no more
/// than twice the smaller of `center` and `frame - center`, the center's
/// distances from the two edges. Zero when the center is on either edge,
/// at 0 or at `frame`, where no area fits.
fn trim(side: u32, center: u32, frame: u32) -> u32 {
    let room = 2 * u64::from(center.min(frame.saturating_sub(center)));
    u32::try_from(u64::from(side).min(room)).unwrap_or(u32::MAX)
}

/// A point centered at `center`, with an area of `size` when it has one,
/// measured in the frame `old`, measured in the frame `new` instead, by
/// the rule of [`Focus::scaled_to`], which [`FocusPoints::scaled_to`]
/// shares: the center's x and the area's width multiplied by the new width
/// over the old, and y and the height by the heights, each rounded to the
/// nearest pixel, a half rounding up ([`scale`]); an area side that rounds
/// to nothing kept at one pixel; and the area then trimmed on each axis,
/// by as little as it takes, to fit around the center ([`trim`]). The area
/// is `None` when a side is left with no room, as for a center on an edge
/// of `new`.
///
/// The center lies on `new`: the old center is at most the old side, so
/// the scaled one is at most the new side, since rounding cannot pass it,
/// the old side scaling to exactly the new one. An area kept fits around
/// it by the rule of [`fits`].
///
/// `old` must have no zero side, for [`scale`] divides by its sides: it is
/// the frame of a [`Focus`] or of a [`FocusPoints`], which never has one.
/// The callers refuse a `new` with a zero side before they call it.
fn scaled_point(center: Point, size: Option<Size>, old: Size, new: Size) -> (Point, Option<Size>) {
    let center = Point {
        x: scale(center.x, old.width, new.width),
        y: scale(center.y, old.height, new.height),
    };
    let size = size.and_then(|size| {
        let width = scale(size.width, old.width, new.width).max(1);
        let height = scale(size.height, old.height, new.height).max(1);
        let area = Size {
            width: trim(width, center.x, new.width),
            height: trim(height, center.y, new.height),
        };
        (area.width != 0 && area.height != 0).then_some(area)
    });
    (center, size)
}

/// The top-left corner of an area of `size` centered at `center`, by the
/// rule of [`Focus::top_left`]: half of each side, the half pixel of an
/// odd one dropped, taken from the center. An area that fits around its
/// center, as every focus type checks, never reaches past zero; for one
/// that no frame has checked, the difference saturates at 0, so that no
/// value can make it panic.
fn corner(center: Point, size: Size) -> Point {
    Point {
        x: center.x.saturating_sub(size.width / 2),
        y: center.y.saturating_sub(size.height / 2),
    }
}

/// `size`, the size of a frame or of an area, as a viewer shows it once
/// it has applied `orientation`: its width and height change places when
/// the orientation stands the picture on its side, by the rule of
/// [`Focus::turned_by`].
fn turned_size(size: Size, orientation: Orientation) -> Size {
    if orientation.swaps_dimensions() {
        Size {
            width: size.height,
            height: size.width,
        }
    } else {
        size
    }
}

/// `center`, a point of the frame `frame`, where a viewer shows it once it
/// has applied `orientation`, by the rule of [`Focus::turned_by`]: turned
/// clockwise first, a turn of 90 degrees taking (x, y) on a frame W × H to
/// (H - y, x), one of 180 to (W - x, H - y) and one of 270 to (y, W - x);
/// then mirrored, where the orientation mirrors, across the turned frame,
/// x going to its width less x.
///
/// The center lies on its frame, as every focus type checks, so no
/// difference here is below zero; each saturates all the same, so that
/// no value can make it panic.
fn turned_center(center: Point, frame: Size, orientation: Orientation) -> Point {
    let Point { x, y } = center;
    let Size { width, height } = frame;
    let (x, y) = match orientation.rotation_degrees() {
        90 => (height.saturating_sub(y), x),
        180 => (width.saturating_sub(x), height.saturating_sub(y)),
        270 => (y, width.saturating_sub(x)),
        _ => (x, y),
    };
    // The mirror acts on the turned picture, so across its width.
    let width = turned_size(frame, orientation).width;
    let x = if orientation.is_mirrored() {
        width.saturating_sub(x)
    } else {
        x
    };
    Point { x, y }
}

#[cfg(test)]
mod tests;
