// SPDX-License-Identifier: GPL-3.0-or-later

//! From the coefficients of the precincts to the samples of the image: the steps
//! that reach from one precinct into the next
//! (`docs/formats/nef/high-efficiency.md`, section 12).

use std::ops::Range;

use super::components::{Cells, Colors, Components};
use super::layout::{ROWS_A_PRECINCT, StreamLayout};
use super::output;
use super::packets::PACKETS;
use super::wavelet::{self, Down};

/// How many rows above its own a precinct takes part in, and how many below.
const ROWS_ABOVE: u32 = 4;
const ROWS_BELOW: u32 = 6;

/// The rows of the image that `precincts` of a stream of `layout` take part in,
/// for at least one precinct.
pub(super) fn rows_reached(precincts: Range<u32>, layout: &StreamLayout) -> Range<u32> {
    let [start, end, height] =
        [precincts.start, precincts.end, layout.precincts].map(|count| count * ROWS_A_PRECINCT);
    start.saturating_sub(ROWS_ABOVE)..(end + ROWS_BELOW).min(height)
}

/// The picture as it is put together, a precinct at a time from the top.
///
/// It keeps the few rows that the next precinct is still needed for, and no more.
#[derive(Debug)]
pub(super) struct Picture {
    /// The step down of components 0, 1 and 3.
    average: Down,
    red: Down,
    blue: Down,
    /// The second line of component 2 in the last precinct.
    lumas: Vec<i32>,
    colors: Colors,
    /// Whether a precinct was added.
    is_started: bool,
    /// Room for a line while its bands are joined.
    scratch: Vec<i32>,
}

impl Picture {
    /// The picture of a stream of `layout`.
    pub(super) fn new(layout: &StreamLayout) -> Self {
        let line = layout.line;
        Self {
            average: Down::new(line),
            red: Down::new(line),
            blue: Down::new(line),
            lumas: vec![0; line],
            colors: Colors::new(line),
            is_started: false,
            scratch: vec![0; line],
        }
    }

    /// Adds the next precinct, whose coefficients are `lines`: a line for each of
    /// its packets, with its bands one after another. The samples that it
    /// completes go to the end of `samples`. What `lines` holds afterwards means
    /// nothing.
    pub(super) fn add(&mut self, lines: &mut [i32], layout: &StreamLayout, samples: &mut Vec<u16>) {
        for (line, bands) in lines.chunks_exact_mut(layout.line).zip(PACKETS) {
            wavelet::across(line, &layout.widths[bands], &mut self.scratch);
        }
        let line = |packet: usize| &lines[packet * layout.line..][..layout.line];
        self.average.add(line(0), line(4));
        self.red.add(line(1), line(5));
        self.blue.add(line(3), line(7));
        if self.is_started {
            self.add_odd_row(samples);
        }
        let cells = self.colors.add(Components {
            average: &self.average.even,
            red: &self.red.even,
            lumas: line(2),
            blue: &self.blue.even,
        });
        if let Some(cells) = cells {
            write(cells, samples);
        }
        self.lumas.copy_from_slice(line(6));
        self.is_started = true;
    }

    /// Adds what is left of the last precinct's samples to `samples`.
    pub(super) fn finish(&mut self, samples: &mut Vec<u16>) {
        self.average.finish();
        self.red.finish();
        self.blue.finish();
        self.add_odd_row(samples);
        write(self.colors.finish(), samples);
    }

    /// Takes the second row of the planes of a precinct, which the one after it
    /// completed, through the steps after the wavelet.
    fn add_odd_row(&mut self, samples: &mut Vec<u16>) {
        let cells = self.colors.add(Components {
            average: &self.average.odd,
            red: &self.red.odd,
            lumas: &self.lumas,
            blue: &self.blue.odd,
        });
        if let Some(cells) = cells {
            write(cells, samples);
        }
    }
}

/// Adds the two rows of the mosaic that `cells` are to `samples`.
fn write(cells: &Cells, samples: &mut Vec<u16>) {
    for (even, odd) in [
        (&cells.red, &cells.second_green),
        (&cells.first_green, &cells.blue),
    ] {
        let pairs = even.iter().zip(odd);
        samples.extend(pairs.flat_map(|(&even, &odd)| [output::sample(even), output::sample(odd)]));
    }
}

#[cfg(test)]
mod tests;
