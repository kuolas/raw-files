// SPDX-License-Identifier: GPL-3.0-or-later

//! Checks where the unit tests of `src/` are: those of `src/limits.rs`
//! are in `src/limits/tests.rs`, which `src/limits.rs` declares, and so
//! for every file. CONTRIBUTING.md states the rule, under "Code style and
//! checks". No Clippy lint checks it.
//!
//! The second test is for a mistake that nothing else shows. The compiler
//! never reads a `tests.rs` that no file declares, so its tests would
//! silently stop running.
//!
//! The third test checks a rule of the same section that Clippy checks
//! only in part: a public function whose only effect is its result is
//! `#[must_use]`. Clippy's `must_use_candidate` passes over some, such as
//! the methods of `CameraFile`.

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

/// Whether a function of this signature needs no `#[must_use]` of its own:
/// it returns nothing, or a `Result` or an iterator, which are marked
/// themselves.
fn needs_no_must_use(signature: &str) -> bool {
    // The bounds of a `where` may hold an arrow of their own.
    let signature = signature.split(" where ").next().unwrap_or(signature);
    let Some((_, returned)) = signature.rsplit_once(") -> ") else {
        return true;
    };
    let name = returned.split('<').next().unwrap_or(returned);
    name == "Result" || name == "impl Iterator" || name.ends_with("Iter")
}

#[test]
fn every_public_function_that_returns_a_value_is_must_use() {
    let mut checked = 0;
    let mut unmarked = Vec::new();
    for (path, text) in source_files() {
        if is_tests_rs(&path) {
            continue;
        }
        let lines: Vec<&str> = text.lines().map(str::trim).collect();
        for (index, line) in lines.iter().enumerate() {
            if !line.starts_with("pub fn ") && !line.starts_with("pub const fn ") {
                continue;
            }
            // A signature of several lines ends at the one that opens the
            // body, or that holds a short body whole.
            let length = lines[index..]
                .iter()
                .position(|line| line.ends_with('{') || line.ends_with('}'))
                .unwrap_or_else(|| panic!("no body at {}:{}", path.display(), index + 1));
            if needs_no_must_use(&lines[index..=index + length].join(" ")) {
                continue;
            }
            checked += 1;
            let marked = lines[..index]
                .iter()
                .rev()
                .take_while(|line| line.starts_with("#["))
                .any(|line| line.starts_with("#[must_use"));
            if !marked {
                unmarked.push(format!("{}:{}", path.display(), index + 1));
            }
        }
    }
    assert!(checked > 0, "no public function found under src/");
    assert!(
        unmarked.is_empty(),
        "public functions that return a value and are not `#[must_use]`; mark each:\n{}",
        unmarked.join("\n")
    );
}
