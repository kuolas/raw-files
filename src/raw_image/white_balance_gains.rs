// SPDX-License-Identifier: GPL-3.0-or-later

//! The gains that balance the colors of a raw image.

use std::fmt;

use crate::{CfaColor, ValueError};

/// The gain of each color of a raw image, a [`Mosaic`](crate::Mosaic) or a
/// [`LinearRaw`](crate::LinearRaw): the number a color's samples are
/// multiplied by, so that what was white in the scene comes out white.
///
/// Sensors record more green than red or blue under most light, so the
/// gains of red and blue are usually above green's. Only their ratios set
/// the balance; doubling every gain makes the picture brighter, not
/// warmer.
///
/// The gains are a record: they start from `default()`, which holds none,
/// and [`with_gain`](Self::with_gain) sets one color's at a time. This is
/// not the camera's setting, such as "Daylight", which
/// [`CameraSettings::white_balance`](crate::CameraSettings::white_balance)
/// gives.
///
/// The gains are floating-point numbers, so there is no `Eq` and no `Hash`.
/// [`Debug`](fmt::Debug) prints the gains that are set.
///
/// # Examples
///
/// ```
/// use raw_files::{CfaColor, WhiteBalanceGains};
///
/// # fn main() -> Result<(), raw_files::ValueError> {
/// let gains = WhiteBalanceGains::default()
///     .with_gain(CfaColor::Red, 2.5)?
///     .with_gain(CfaColor::Green, 1.0)?
///     .with_gain(CfaColor::Blue, 1.5)?;
/// assert_eq!(gains.gain(CfaColor::Red), Some(2.5));
/// assert_eq!(gains.gain(CfaColor::Cyan), None);
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Copy, Default, PartialEq)]
pub struct WhiteBalanceGains {
    /// One place a color, in the order the colors are declared.
    gains: [Option<f32>; CfaColor::ALL.len()],
}

impl WhiteBalanceGains {
    /// The gains with that of `color` set to `gain`, in place of one it
    /// had.
    ///
    /// # Errors
    ///
    /// [`ValueError::WhiteBalanceGainOutOfRange`]: `gain` is zero, below
    /// zero, infinite or not a number.
    pub fn with_gain(mut self, color: CfaColor, gain: f32) -> Result<Self, ValueError> {
        // A NaN is not above zero, so the test refuses it too.
        if gain > 0.0 && gain.is_finite() {
            self.gains[color as usize] = Some(gain);
            Ok(self)
        } else {
            Err(ValueError::WhiteBalanceGainOutOfRange)
        }
    }

    /// The gain of `color`, or `None` when none was set.
    #[must_use]
    pub fn gain(&self, color: CfaColor) -> Option<f32> {
        self.gains[color as usize]
    }
}

impl fmt::Debug for WhiteBalanceGains {
    /// Writes each color that has a gain, and its gain.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let set = CfaColor::ALL
            .into_iter()
            .filter_map(|color| Some((color, self.gain(color)?)));
        f.write_str("WhiteBalanceGains ")?;
        f.debug_map().entries(set).finish()
    }
}

#[cfg(test)]
mod tests;
