// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The folders and files of llamatron's source workspace, as its development tools read them.

/// The folder a build writes into, the checks' crate, and each crate's folder of tests.
pub const BUILD_OUTPUT: &str = "target";
pub const CHECKS_CRATE: &str = "checks";
pub const TESTS: &str = "tests";
/// The folder of what the tests share, and the name a file of tests has or ends with, before its extension: each goes
/// into test builds alone.
pub const TESTING: &str = "testing";
pub const TESTS_FILE_END: &str = "tests";
/// The extension of a Rust file, and the name of each crate's manifest.
pub const RUST_EXTENSION: &str = "rs";
pub const MANIFEST: &str = "Cargo.toml";
