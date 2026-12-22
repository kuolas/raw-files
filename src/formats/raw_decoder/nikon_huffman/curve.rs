// SPDX-License-Identifier: GPL-3.0-or-later

//! The curve of Nikon's compression, which gives the sample for each value
//! the data decodes to (`docs/formats/nef/raw-data.md`, "The curve").

/// The sample for each value from zero up.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Curve(Vec<u16>);

impl Curve {
    /// The curve of lossless data: each value is the sample, at `bit_depth`
    /// bits, at most 16.
    pub(super) fn identity(bit_depth: u32) -> Self {
        Self((0..=u16::MAX >> (16 - bit_depth)).collect())
    }

    /// The curve that `samples` give in full. `None` when there are none.
    pub(super) fn full(samples: Vec<u16>) -> Option<Self> {
        (!samples.is_empty()).then_some(Self(samples))
    }

    /// The curve through `anchors`, which stand at values an equal distance
    /// apart from 0 to `end`. A value between two of them lies on the
    /// straight line between them, rounded down.
    ///
    /// `None` when they do not divide `end` evenly, or are fewer than two.
    pub(super) fn sparse(anchors: &[u16], end: u32) -> Option<Self> {
        let steps = u32::try_from(anchors.len()).ok()?.checked_sub(1)?;
        if end.checked_rem(steps) != Some(0) {
            return None;
        }
        let step = end / steps;
        // At most 65,535 times `end`, 2^14 or less: it fits in 32 bits.
        let mut samples: Vec<u16> = anchors
            .iter()
            .zip(&anchors[1..])
            .flat_map(|(&low, &high)| {
                (0..step).map(move |past| {
                    ((u32::from(low) * (step - past) + u32::from(high) * past) / step) as u16
                })
            })
            .collect();
        samples.extend(anchors.last());
        Some(Self(samples))
    }

    /// The largest sample.
    pub(super) fn largest(&self) -> u16 {
        self.0.iter().copied().max().unwrap_or_default()
    }

    /// The sample for `value`, and whether the value is in range: on the
    /// curve, or at most `slack` outside it. A value outside the curve takes
    /// the sample of the curve's nearer end.
    #[inline]
    pub(super) fn sample(&self, value: i64, slack: i64) -> (u16, bool) {
        let samples = &self.0;
        if let Some(&sample) = usize::try_from(value).ok().and_then(|at| samples.get(at)) {
            return (sample, true);
        }
        // Never empty, by what builds it.
        let last = samples.len() as i64 - 1;
        let sample = if value < 0 {
            samples.first()
        } else {
            samples.last()
        };
        (
            sample.copied().unwrap_or_default(),
            (-slack..=last + slack).contains(&value),
        )
    }
}

#[cfg(test)]
mod tests;
