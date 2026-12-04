// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron's version, which About shows and every saved file records, and when it was built.
//!
//! The version is 1.1 and a build number, such as 1.1.1. The build number goes up once per push that changes the
//! program, written here whole by development/scripts/bump_version.py from its template,
//! development/scripts/templates/version.rs.template, never by hand, with the build date and time; the user chooses the
//! first two. Versions are compared number by number, never as decimals, so 1.1.10 comes after 1.1.9.

/// The program's version, which every saved file records.
pub const PROGRAM_VERSION: &str = "1.1.20";

/// When the version was last raised, as About says it.
pub const BUILD_DATE: &str = "2026-12-03";
pub const BUILD_TIME: &str = "22:10";
