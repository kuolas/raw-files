// SPDX-License-Identifier: GPL-3.0-or-later

//! Sizes, positions and rectangles in pixels.

use std::fmt;

/// The size of an image in pixels, as stored in the file, before any
/// [`Orientation`](crate::Orientation) is applied.
///
/// For an orientation that swaps the dimensions, the size a viewer shows is
/// this size with its width and height exchanged.
///
/// Sizes order by width, then by height, so that they can key a map or be
/// sorted; to compare how large two pictures are, compare their
/// [`area`](Self::area)s.
///
/// As text ([`Display`](fmt::Display)), a size is its width and its height
/// around a plain `x`, `8256x5504`, as command-line tools write sizes: the
/// text is ASCII, so it fits a file name or a log line as it is. The docs
/// write sizes with a multiplication sign in prose.
///
/// Its fields are public. There is no `Default`: a size of 0 × 0 is no
/// image, and [`Focus::new`](crate::Focus::new) refuses it as a frame.
///
/// # Examples
///
/// The size a viewer shows, once the orientation is applied:
///
/// ```
/// use raw_files::{Orientation, Size};
///
/// let stored = Size { width: 8256, height: 5504 };
/// let orientation = Orientation::Rotate270;
/// let shown = if orientation.swaps_dimensions() {
///     Size { width: stored.height, height: stored.width }
/// } else {
///     stored
/// };
/// assert_eq!(shown, Size { width: 5504, height: 8256 });
/// assert_eq!(shown.to_string(), "5504x8256");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Size {
    /// The number of pixel columns, as stored.
    pub width: u32,
    /// The number of pixel rows, as stored.
    pub height: u32,
}

impl Size {
    /// How many pixels an image of this size has. It is a `u64`, so it
    /// cannot overflow: two `u32`s multiplied always fit.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::Size;
    ///
    /// let z9 = Size { width: 8256, height: 5504 };
    /// assert_eq!(z9.area(), 45_441_024);
    /// // Wider is not larger: 8256 × 5504 orders after 6000 × 9000, yet
    /// // has fewer pixels.
    /// let tall = Size { width: 6000, height: 9000 };
    /// assert!(z9 > tall && z9.area() < tall.area());
    /// // The largest sides there are do not overflow.
    /// let largest = Size { width: u32::MAX, height: u32::MAX };
    /// assert_eq!(largest.area(), 18_446_744_065_119_617_025);
    /// ```
    #[must_use]
    pub fn area(self) -> u64 {
        u64::from(self.width) * u64::from(self.height)
    }

    /// Whether focus points measured in a frame of this size fit a picture
    /// of `picture` pixels: whether this size has the picture's aspect
    /// ratio, to within one pixel of rounding in either of the two sizes,
    /// the rule a JPEG's points are held to (ADR014).
    ///
    /// That is when the frame's width times the picture's height and the
    /// frame's height times the picture's width differ by at most the longest
    /// of the four sides. When one of the two sizes is the other scaled, each
    /// side rounded to the nearest pixel, the products differ by at most half
    /// the sum of the other size's two sides, which is within the longest
    /// side: a 640 by 427 frame, 3:2 rounded, against a 6000 by 4000 picture
    /// differs by 2,000, within 6,000. A picture cut to another shape, or
    /// turned upright in its pixels, does not pass. Both sizes are in the
    /// stored orientation: Orientation turns neither.
    ///
    /// The products are of two `u32`s, which a `u64` always holds, so nothing
    /// here can overflow.
    ///
    /// The tables of a body's points hold the window of each JPEG size they
    /// list to this rule against the size, in their tests, so that the
    /// points placed in such a window are kept.
    pub(crate) fn same_shape(self, picture: Size) -> bool {
        let [fw, fh, pw, ph] =
            [self.width, self.height, picture.width, picture.height].map(u64::from);
        let longest = fw.max(fh).max(pw).max(ph);
        (fw * ph).abs_diff(fh * pw) <= longest
    }
}

impl fmt::Display for Size {
    /// Writes the width, a plain `x` and the height, with no spaces:
    /// `8256x5504`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}x{}", self.width, self.height)
    }
}

/// A position on an image, in pixels, measured from its edges: `x` is the
/// distance from the left edge and `y` the distance from the top edge of
/// the image as stored in the file, before any
/// [`Orientation`](crate::Orientation) is applied. So the middle of an
/// image `width` pixels wide is at `x = width / 2`, and the middle of one
/// `height` pixels high at `y = height / 2`.
///
/// Points order by `x`, then by `y`, so that they can key a map or be
/// sorted; that order is only a convention, and says nothing more about
/// where two points lie on the picture.
///
/// As text ([`Display`](fmt::Display)), a point is its `x` and its `y` in
/// parentheses, `x` first: `(4128, 2752)`.
///
/// Its fields are public. There is no `Default`: (0, 0) is a real place,
/// the top-left corner.
///
/// # Examples
///
/// The center of a stored image, half its width from the left edge and
/// half its height from the top:
///
/// ```
/// use raw_files::{Point, Size};
///
/// let stored = Size { width: 8256, height: 5504 };
/// let center = Point { x: stored.width / 2, y: stored.height / 2 };
/// assert_eq!(center, Point { x: 4128, y: 2752 });
/// assert_eq!(center.to_string(), "(4128, 2752)");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Point {
    /// The distance in pixels from the left edge, as stored.
    pub x: u32,
    /// The distance in pixels from the top edge, as stored.
    pub y: u32,
}

impl fmt::Display for Point {
    /// Writes `x`, then `y`, in parentheses: `(4128, 2752)`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

/// A rectangle on an image, in pixels: where its top-left corner lies and
/// how large it is, on the image as stored in the file, before any
/// [`Orientation`](crate::Orientation) is applied.
///
/// The corner is a [`Point`], so it counts from the image's top-left. The
/// rectangle covers `size.width` columns from column `top_left.x` on, and
/// `size.height` rows from row `top_left.y` on.
///
/// Rectangles order by their corner, then by their size, so that they can
/// key a map or be sorted; that order is only a convention.
///
/// As text ([`Display`](fmt::Display)), a rectangle is its size and its
/// corner, `8640x5760 at (12, 12)`.
///
/// Its fields are public, and [`from_size`](Self::from_size) covers a whole
/// image. There is no `Default`: a rectangle of 0 × 0 covers nothing.
///
/// # Examples
///
/// The rows and the columns of a stored image that a rectangle covers:
///
/// ```
/// use raw_files::{Point, Rectangle, Size};
///
/// let picture = Rectangle {
///     top_left: Point { x: 12, y: 8 },
///     size: Size { width: 7008, height: 4672 },
/// };
/// let columns = picture.top_left.x..picture.top_left.x + picture.size.width;
/// let rows = picture.top_left.y..picture.top_left.y + picture.size.height;
/// assert_eq!((columns, rows), (12..7020, 8..4680));
/// assert_eq!(picture.to_string(), "7008x4672 at (12, 8)");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Rectangle {
    /// The top-left corner: the first column and the first row covered.
    pub top_left: Point,
    /// How many columns and rows the rectangle covers.
    pub size: Size,
}

impl Rectangle {
    /// The rectangle that covers the whole of an image of `size`: its corner is
    /// the image's own.
    ///
    /// It serves where a method asks for a part of an image and the image has none,
    /// such as [`GainMap::gain_at`](crate::GainMap::gain_at) for an image with no
    /// active area.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::{Rectangle, Size};
    ///
    /// let whole = Rectangle::from_size(Size { width: 6048, height: 4024 });
    /// assert_eq!(whole.to_string(), "6048x4024 at (0, 0)");
    /// ```
    #[must_use]
    pub fn from_size(size: Size) -> Self {
        Self {
            top_left: Point { x: 0, y: 0 },
            size,
        }
    }

    /// Whether every place of this rectangle lies in a grid of `grid`,
    /// whose own top-left corner is at (0, 0).
    ///
    /// The sums are of two `u32`s, which a `u64` always holds.
    pub(crate) fn fits_inside(self, grid: Size) -> bool {
        let Self { top_left, size } = self;
        let right = u64::from(top_left.x) + u64::from(size.width);
        let bottom = u64::from(top_left.y) + u64::from(size.height);
        right <= u64::from(grid.width) && bottom <= u64::from(grid.height)
    }
}

impl fmt::Display for Rectangle {
    /// Writes the size, then the corner: `8640x5760 at (12, 12)`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at {}", self.size, self.top_left)
    }
}

#[cfg(test)]
mod tests;
