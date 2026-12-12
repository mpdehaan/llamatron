// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The folders and files of llamatron's source, as the comparer reads them to tell whether it was built before the
//! latest change.

/// The folder of the program's crates, beside the folder of development tools this crate stands in.
pub(crate) const PROGRAM_SOURCE: &str = "src";
/// The folder a build writes into, and each crate's folder of tests.
pub(crate) const BUILD_OUTPUT: &str = "target";
pub(crate) const TESTS: &str = "tests";
/// The release build's folder, and the stamp `build.sh` leaves there when a whole build has finished.
pub(crate) const RELEASE: &str = "release";
pub(crate) const BUILD_STAMP: &str = "built_at";
/// The folder of what the tests share, and the name a file of tests has or ends with, before its extension: each goes
/// into test builds alone.
pub(crate) const TESTING: &str = "testing";
pub(crate) const TESTS_FILE_END: &str = "tests";
/// The extension of a Rust file, and the name of each crate's manifest.
pub(crate) const RUST_EXTENSION: &str = "rs";
pub(crate) const MANIFEST: &str = "Cargo.toml";
/// The extension of the list of source files a build leaves beside each program, and what parts the program's own path
/// from them in it.
pub(crate) const BUILT_FROM_EXTENSION: &str = "d";
pub(crate) const BUILT_FROM_SEPARATOR: &str = ": ";
/// The folder of the example sets, which check-screens --all walks.
pub(crate) const EXAMPLES: &str = "examples";
