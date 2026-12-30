// SPDX-License-Identifier: GPL-3.0-or-later

//! The name of an entry's tag, from the table of [`crate::tags`] for its
//! kind of directory.
//!
//! A tag's name depends on the kind of directory it lies in, not on its
//! number alone: the GPS IFD's numbers repeat other directories', and
//! Exif names its own tags in the Exif IFD only, not where a camera writes
//! one of them in IFD0. So an entry gets a name only where a specification
//! names its tag in its kind of directory.

use super::Directory;
use crate::tags;

/// The name a published specification gives `tag` in a directory of the
/// kind `directory` is; `None` when none of the documents names it there.
pub(super) fn name(directory: Directory, tag: u16) -> Option<&'static str> {
    let table = match directory {
        Directory::Ifd(_) | Directory::SubIfd(_) => tags::tiff::NAMES,
        Directory::Exif | Directory::TimedExif(_) => tags::exif::NAMES,
        Directory::Gps => tags::gps::NAMES,
        Directory::Interop => tags::interop::NAMES,
        Directory::MpIndex => tags::mp_index::NAMES,
        // A maker's own directories: no standard names their tags.
        Directory::MakerNote
        | Directory::MakerNoteSub(_)
        | Directory::Private
        | Directory::TimedMakerNote(_) => return None,
    };
    let at = table.binary_search_by_key(&tag, |&(tag, _)| tag).ok()?;
    table.get(at).map(|&(_, name)| name)
}

#[cfg(test)]
mod tests;
