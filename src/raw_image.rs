// SPDX-License-Identifier: GPL-3.0-or-later

//! The raw image: the samples a file stores as its raw data, decoded and
//! not developed, with what the file says about them (ADR026).
//!
//! Each file of this folder holds one value of it, checked when it is
//! built, so that a program can build one without a file.

use crate::{Rectangle, Size, ValueError};

pub(crate) mod black_levels;
pub(crate) mod cfa_pattern;
pub(crate) mod mosaic;
pub(crate) mod plane;
pub(crate) mod raw_damage;
pub(crate) mod samples;
mod tile;
pub(crate) mod white_balance_gains;
pub(crate) mod ycbcr;

/// Checks that `crop` can be where the picture lies in a grid of `grid`.
///
/// # Errors
///
/// [`ZeroCropSide`](ValueError::ZeroCropSide), then
/// [`CropOffGrid`](ValueError::CropOffGrid).
fn check_crop(crop: Rectangle, grid: Size) -> Result<(), ValueError> {
    if crop.size.width == 0 || crop.size.height == 0 {
        return Err(ValueError::ZeroCropSide);
    }
    if !crop.fits_inside(grid) {
        return Err(ValueError::CropOffGrid);
    }
    Ok(())
}
