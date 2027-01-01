// SPDX-License-Identifier: GPL-3.0-or-later

//! From the four components to the colors of the mosaic
//! (`docs/formats/nef/high-efficiency.md`, section 10).
//!
//! Each component has one value for each cell of two by two places:
//!
//! | | Even column | Odd column |
//! |---|---|---|
//! | Even row | the red difference, then red | the average, then the second luma, then the second green |
//! | Odd row | the difference of the lumas, then the first luma, then the first green | the blue difference, then blue |
//!
//! Four steps give the colors. The notes have each step go over the whole picture
//! before the next. Here each goes over a row of cells as soon as the rows it
//! needs are there, which gives the same values.

/// The values of a row of cells, one a cell for each of the four places.
///
/// The names are those of the four components, in the order of the packets.
#[derive(Clone, Copy, Debug)]
pub(super) struct Components<'a> {
    pub(super) average: &'a [i32],
    pub(super) red: &'a [i32],
    pub(super) lumas: &'a [i32],
    pub(super) blue: &'a [i32],
}

/// A row of cells in the middle of the steps.
#[derive(Clone, Debug)]
struct Started {
    /// The components that the row below and the steps left still need.
    red: Vec<i32>,
    lumas: Vec<i32>,
    blue: Vec<i32>,
    /// What the steps made of the average.
    second_luma: Vec<i32>,
    second_green: Vec<i32>,
}

/// A finished row of cells: two rows of the mosaic.
#[derive(Debug)]
pub(super) struct Cells {
    pub(super) red: Vec<i32>,
    pub(super) second_green: Vec<i32>,
    pub(super) first_green: Vec<i32>,
    pub(super) blue: Vec<i32>,
}

/// The four steps, for rows of cells that come in order from the top.
///
/// A row needs values of the one below it. So each call of [`add`](Self::add)
/// finishes the row before the one it is given, and [`finish`](Self::finish) the
/// last one.
#[derive(Debug)]
pub(super) struct Colors {
    /// The last row given.
    last: Started,
    /// How many rows were given.
    rows: u32,
    /// Room for the next one.
    next: Started,
    /// The last row finished.
    finished: Cells,
}

impl Colors {
    /// The steps for a picture `width` cells wide.
    pub(super) fn new(width: usize) -> Self {
        let row = || vec![0; width];
        let started = || Started {
            red: row(),
            lumas: row(),
            blue: row(),
            second_luma: row(),
            second_green: row(),
        };
        Self {
            last: started(),
            rows: 0,
            next: started(),
            finished: Cells {
                red: row(),
                second_green: row(),
                first_green: row(),
                blue: row(),
            },
        }
    }

    /// Adds the next row of cells, and gives the one before it, finished. `None`
    /// for the first.
    pub(super) fn add(&mut self, row: Components<'_>) -> Option<&Cells> {
        let is_first = self.rows == 0;
        // Above the first row, the steps take the values of the row below.
        let (lumas_above, blue_above) = if is_first {
            (row.lumas, row.blue)
        } else {
            (&self.last.lumas[..], &self.last.blue[..])
        };
        let next = &mut self.next;
        next.red.copy_from_slice(row.red);
        next.lumas.copy_from_slice(row.lumas);
        next.blue.copy_from_slice(row.blue);
        for (x, &average) in row.average.iter().enumerate() {
            let right = (x + 1).min(row.average.len() - 1);
            let diagonal = lumas_above[x] + lumas_above[right] + row.lumas[x] + row.lumas[right];
            let luma = average - (diagonal >> 3);
            let cross = row.red[x] + row.red[right] + blue_above[x] + row.blue[x];
            next.second_luma[x] = luma;
            next.second_green[x] = luma - (cross >> 3);
        }
        if !is_first {
            self.finished.finish(&self.last, &self.next, self.rows == 1);
        }
        std::mem::swap(&mut self.last, &mut self.next);
        self.rows += 1;
        (!is_first).then_some(&self.finished)
    }

    /// Finishes the last row given.
    pub(super) fn finish(&mut self) -> &Cells {
        // Below it, the steps take the values of the row above, which are its own.
        self.finished.finish(&self.last, &self.last, self.rows == 1);
        &self.finished
    }
}

impl Cells {
    /// Makes this row, which holds the one above, the finished form of `row`. The
    /// row under it is `below`. `is_first` says that there is none above.
    fn finish(&mut self, row: &Started, below: &Started, is_first: bool) {
        let width = self.red.len();
        self.second_green.copy_from_slice(&row.second_green);
        for x in 0..width {
            let left = x.saturating_sub(1);
            let diagonal = row.second_luma[left]
                + row.second_luma[x]
                + below.second_luma[left]
                + below.second_luma[x];
            let luma = row.lumas[x] + (diagonal >> 2);
            let cross = row.blue[left] + row.blue[x] + row.red[x] + below.red[x];
            let green = luma - (cross >> 3);
            let green_above = std::mem::replace(&mut self.first_green[x], green);
            let green_above = if is_first { green } else { green_above };
            let cross = row.second_green[left] + row.second_green[x] + green_above + green;
            self.red[x] = row.red[x] + (cross >> 2);
        }
        for x in 0..width {
            let right = (x + 1).min(width - 1);
            let cross = self.first_green[x]
                + self.first_green[right]
                + row.second_green[x]
                + below.second_green[x];
            self.blue[x] = row.blue[x] + (cross >> 2);
        }
    }
}

#[cfg(test)]
mod tests;
