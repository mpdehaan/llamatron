// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The folders and files of llamatron's source, as the helper reads them to tell whether the last whole build was
//! before the latest change.

/// The folder of the program's crates, and the folder of the development tools, which this crate is in, both in the top
/// folder.
pub(crate) const PROGRAM_SOURCE: &str = "src";
pub(crate) const TOOLS_SOURCE: &str = "development";
/// The folder a build writes into, each crate's folder of tests, and the folders of the tests' own two crates.
pub(crate) const BUILD_OUTPUT: &str = "target";
pub(crate) const TESTS: &str = "tests";
pub(crate) const TESTS_SETS: &str = "tests_sets";
pub(crate) const TESTS_SOUND: &str = "tests_sound";
/// The folder of the analysis tool, beside this crate's.
pub(crate) const ANALYSIS: &str = "analysis";
/// The release build's folder, and the stamp `make build` leaves there when a whole build has finished.
pub(crate) const RELEASE: &str = "release";
pub(crate) const BUILD_STAMP: &str = "built_at";
/// The folder of what the tests share, and the name a file of tests has or ends with, before its extension: each goes
/// into test builds alone.
pub(crate) const TESTING: &str = "testing";
pub(crate) const TESTS_FILE_END: &str = "tests";
/// The extension of a Rust file, and the name of each crate's manifest.
pub(crate) const RUST_EXTENSION: &str = "rs";
pub(crate) const MANIFEST: &str = "Cargo.toml";
/// The folder of the example sets, which the comparisons walk.
pub(crate) const EXAMPLES: &str = "examples";
