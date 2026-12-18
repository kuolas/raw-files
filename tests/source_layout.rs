// SPDX-License-Identifier: GPL-3.0-or-later

//! Checks where the unit tests of `src/` are: those of `src/limits.rs`
//! are in `src/limits/tests.rs`, which `src/limits.rs` declares, and so
//! for every file. CONTRIBUTING.md states the rule, under "Code style and
//! checks". No Clippy lint checks it.
//!
//! The second test is for a mistake that nothing else shows. The compiler
//! never reads a `tests.rs` that no file declares, so its tests would
//! silently stop running.

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

/// The `.rs` files under `src/`, at any depth, each with its text.
fn source_files() -> Vec<(PathBuf, String)> {
    let mut folders = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
    let mut files = Vec::new();
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension() == Some(OsStr::new("rs")) {
                let text = fs::read_to_string(&path).unwrap();
                files.push((path, text));
            }
        }
    }
    files.sort();
    files
}

/// Whether `path` is a file of unit tests, by its name.
fn is_tests_rs(path: &Path) -> bool {
    path.file_name() == Some(OsStr::new("tests.rs"))
}

#[test]
fn every_unit_test_of_src_is_in_a_tests_rs() {
    let mut misplaced = Vec::new();
    for (path, text) in source_files() {
        if is_tests_rs(&path) {
            continue;
        }
        for (index, line) in text.lines().enumerate() {
            if line.trim_start() == "#[test]" {
                misplaced.push(format!("{}:{}", path.display(), index + 1));
            }
        }
    }
    assert!(
        misplaced.is_empty(),
        "unit tests outside a tests.rs; move each to the `tests.rs` in the folder \
         named for its file:\n{}",
        misplaced.join("\n")
    );
}

#[test]
fn every_tests_rs_is_declared_by_the_file_its_folder_is_named_for() {
    let files = source_files();
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut checked = 0;
    let mut undeclared = Vec::new();
    for (path, _) in files.iter().filter(|(path, _)| is_tests_rs(path)) {
        let folder = path.parent().unwrap();
        let parent = if folder == src {
            src.join("lib.rs")
        } else {
            folder.with_extension("rs")
        };
        let declared = files
            .iter()
            .find(|(path, _)| *path == parent)
            .is_some_and(|(_, text)| {
                let lines: Vec<&str> = text.lines().collect();
                lines
                    .windows(2)
                    .any(|pair| pair == ["#[cfg(test)]", "mod tests;"])
            });
        checked += 1;
        if !declared {
            undeclared.push(format!("{} in {}", path.display(), parent.display()));
        }
    }
    assert!(checked > 0, "no tests.rs under {}", src.display());
    assert!(
        undeclared.is_empty(),
        "tests.rs files that never run; add `#[cfg(test)]` and `mod tests;` for each:\n{}",
        undeclared.join("\n")
    );
}
