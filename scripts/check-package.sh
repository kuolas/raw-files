#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# check-package.sh — run the unit tests and doctests from the packaged crate,
# the files that crates.io publishes. They fail here when the package leaves
# out a file they need, and not for whoever tests the published crate.
#
#   scripts/check-package.sh
#
# The script takes three steps:
#
#   1. `cargo package` packages the working tree: the files that the include
#      list of Cargo.toml selects.
#   2. `tar` extracts the package.
#   3. `cargo test` runs in it: the library's unit tests and its doctests.
#
# The integration tests are not published, so they do not run here. `cargo
# package` alone would not catch a missing file: it builds the library, never
# its tests. The unit tests compile some files of tests/support through
# `#[path]` (src/lib.rs), and include must list each of them.
#
# Uncommitted changes are packaged too, so a change to include can be checked
# before it is committed. Everything goes to package-check/ under
# CARGO_TARGET_DIR, or under target/ when that is unset, and `cargo clean`
# removes it.
set -euo pipefail

cd "$(dirname "$0")/.."

# Every run starts from an empty folder. Cargo gives every file of a package
# the same date, so a build kept from the last run would not see that a file
# changed. A file kept from the last extraction would hide one that the
# package no longer holds.
check=${CARGO_TARGET_DIR:-target}/package-check
rm -rf "$check"

# --quiet leaves out cargo's warning for each integration test, which says
# only that the package does not hold it.
cargo package --no-verify --allow-dirty --quiet --target-dir "$check"

# The folder was empty, so package/ holds one .crate file. Its files are in a
# folder named for the crate and its version, which --strip-components drops.
mkdir "$check/crate"
tar -xzf "$check"/package/*.crate -C "$check/crate" --strip-components 1

# The tests run from the crate's own folder, as for whoever tests the
# published crate.
cd "$check/crate"
cargo test --target-dir ../target
