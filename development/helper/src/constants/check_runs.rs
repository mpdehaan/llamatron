// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The words that the record of the check's runs is written with.

/// The first word of a line: a run of the check that started, one that ended, a test that ran, and before the stamp of
/// the files that check-changes passed on.
pub(crate) const STARTED: &str = "started";
pub(crate) const ENDED: &str = "ended";
pub(crate) const TEST: &str = "test";
pub(crate) const CHANGES_PASSED: &str = "changes_passed";

/// How a run or a test ended.
pub(crate) const PASSED: &str = "passed";
pub(crate) const FAILED: &str = "failed";
