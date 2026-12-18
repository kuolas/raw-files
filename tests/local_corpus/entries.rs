// SPDX-License-Identifier: GPL-3.0-or-later

//! The tally of the entries: how many files have each directory, and how
//! many entries it lists and leaves out. Then how many entries have each
//! field type.

use std::collections::BTreeMap;
use std::fmt::{self, Write};
use std::io::{Read, Seek};

use raw_files::CameraFile;

/// What the entries of a section's files hold, counted: for each
/// directory, by the name the library gives it, such as "Exif", how many
/// files have it and how many entries it lists and leaves out over them;
/// how many entries have each field type; and how many values could not be
/// read under the default cap. No tag, no value, no file.
#[derive(Default)]
pub(crate) struct EntriesTally {
    /// Per directory: the files with it, its entries listed and its
    /// entries left out, over those files.
    directories: BTreeMap<String, (usize, usize, u64)>,
    types: BTreeMap<String, usize>,
    /// The directories left out, by the directory that holds the link,
    /// its tag ("next" for a next-directory pointer) and the cause.
    skipped_directories: BTreeMap<String, usize>,
    pub(crate) unreadable_values: usize,
}

impl EntriesTally {
    /// Counts the entries of `file` and reads every value.
    pub(crate) fn record<R: Read + Seek>(&mut self, file: &CameraFile<R>) {
        let entries = file.entries();
        for &directory in entries.directories() {
            let counts = self.directories.entry(directory.to_string()).or_default();
            counts.0 += 1;
            counts.1 += entries.in_directory(directory).len();
            counts.2 += u64::from(entries.skipped_entries(directory));
        }
        for skipped in entries.skipped_directories() {
            let tag = skipped
                .tag()
                .map_or_else(|| "next".to_owned(), |tag| format!("{tag:#06X}"));
            let key = format!("{} {tag} {}", skipped.parent(), skipped.kind());
            *self.skipped_directories.entry(key).or_default() += 1;
        }
        for entry in entries {
            *self
                .types
                .entry(entry.field_type().to_string())
                .or_default() += 1;
            if file.read_value(entry).is_err() {
                self.unreadable_values += 1;
            }
        }
    }

    pub(crate) fn print(&self, out: &mut impl Write) -> fmt::Result {
        for (directory, (files, listed, skipped)) in &self.directories {
            writeln!(
                out,
                "directory {directory}: in {files} files, {listed} entries listed, {skipped} left out"
            )?;
        }
        writeln!(out, "entries by field type: {:?}", self.types)?;
        writeln!(out, "directories left out: {:?}", self.skipped_directories)?;
        writeln!(
            out,
            "values that could not be read: {}",
            self.unreadable_values
        )?;
        Ok(())
    }
}
