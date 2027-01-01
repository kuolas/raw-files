// SPDX-License-Identifier: GPL-3.0-or-later

//! From the coefficients of a component to the rows of its plane
//! (`docs/formats/nef/high-efficiency.md`, section 9).
//!
//! One step of the filter joins a low part and a high part into a line twice as
//! long. Across, the bands of a line are joined one after another ([`across`]).
//! Down, the low lines of all precincts are joined with the high ones, once
//! ([`Down`]).

/// Joins the bands of `line`, which lie in it one after another and are as wide as
/// `widths` says, in place. The first is the low part. Each one after it is the
/// high part of a step, and is as wide as what was joined before it, or one less.
/// `scratch` is as long as `line`, and what it holds means nothing.
pub(super) fn across(line: &mut [i32], widths: &[u32], scratch: &mut [i32]) {
    let mut joined = 0;
    for &width in widths {
        let low = joined;
        joined += width as usize;
        if low > 0 {
            let (low, high) = line[..joined].split_at(low);
            join(low, high, &mut scratch[..joined]);
            line[..joined].copy_from_slice(&scratch[..joined]);
        }
    }
}

/// Joins `low` and `high`, which is as long or one shorter, and not empty, into
/// `line`, which is as long as both.
fn join(low: &[i32], high: &[i32], line: &mut [i32]) {
    let last = high.len() - 1;
    for (place, &low) in low.iter().enumerate() {
        // A place past either end takes the value of the one inside it.
        let (before, after) = (high[place.saturating_sub(1)], high[place.min(last)]);
        line[2 * place] = even(low, before, after);
    }
    for (place, &high) in high.iter().enumerate() {
        let before = line[2 * place];
        let after = line.get(2 * place + 2).copied().unwrap_or(before);
        line[2 * place + 1] = odd(high, before, after);
    }
}

/// The value at an even place, from the low part's value there and the high part's
/// on its two sides.
#[inline]
fn even(low: i32, before: i32, after: i32) -> i32 {
    low - ((before + after + 2) >> 2)
}

/// The value at an odd place, from the high part's value there and the even places
/// on its two sides.
#[inline]
fn odd(high: i32, before: i32, after: i32) -> i32 {
    high + ((before + after) >> 1)
}

/// The step down, for one component: the lines of its precincts come in order from
/// the top, and the rows of its plane go out.
///
/// Precinct p gives the rows 2p and 2p + 1, and the second needs the low line of
/// the precinct after it. So a call of [`add`](Self::add) gives the rows 2p - 1 and
/// 2p, and [`finish`](Self::finish) the last one.
#[derive(Debug)]
pub(super) struct Down {
    /// The last odd row. It means nothing until the second precinct.
    pub(super) odd: Vec<i32>,
    /// The last even row.
    pub(super) even: Vec<i32>,
    /// The high line of the last precinct. `None` before the first.
    high: Option<Vec<i32>>,
}

impl Down {
    /// The step for a plane `width` columns wide.
    pub(super) fn new(width: usize) -> Self {
        Self {
            odd: vec![0; width],
            even: vec![0; width],
            high: None,
        }
    }

    /// Adds the next precinct's two lines, as wide as the plane.
    pub(super) fn add(&mut self, low: &[i32], high: &[i32]) {
        // Above the first high line, the filter takes that line again.
        let above = self.high.get_or_insert_with(|| high.to_vec());
        let rows = self.odd.iter_mut().zip(&mut self.even);
        for (((odd_row, even_row), above), (&low, &high)) in
            rows.zip(above).zip(low.iter().zip(high))
        {
            let next = even(low, *above, high);
            *odd_row = odd(*above, *even_row, next);
            (*even_row, *above) = (next, high);
        }
    }

    /// Makes the odd row the plane's last one, below which there is no even row.
    pub(super) fn finish(&mut self) {
        for ((odd_row, &even_row), &high) in self
            .odd
            .iter_mut()
            .zip(&self.even)
            .zip(self.high.iter().flatten())
        {
            *odd_row = odd(high, even_row, even_row);
        }
    }
}

#[cfg(test)]
mod tests;
