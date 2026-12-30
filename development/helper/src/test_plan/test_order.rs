// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The order in which cargo-nextest starts the tests: those that took the longest the last time first, so that no long
//! test runs last by itself.

use std::fs;
use std::path::Path;

use super::NEXTEST_CONFIG;
use crate::constants::made_paths::RUN_FILES;
use crate::test_times::{last_slow_tests, problem_at};

/// cargo-nextest's highest priority of a test; one with none has 0.
const HIGHEST_PRIORITY: usize = 100;

/// Write the order for cargo-nextest, from the times recorded.
pub(super) fn write_test_order(top: &Path) -> Result<(), String> {
    let tests = last_slow_tests();
    let mut config = String::new();
    for (place, tests) in tests
        .chunks(tests.len().div_ceil(HIGHEST_PRIORITY).max(1))
        .enumerate()
    {
        let names: Vec<String> = tests.iter().map(|test| format!("test(={test})")).collect();
        let (filter, priority) = (names.join(" | "), HIGHEST_PRIORITY - place);
        config.push_str(&format!(
            "[[profile.default.overrides]]\nfilter = '{filter}'\npriority = {priority}\n"
        ));
    }
    fs::create_dir_all(top.join(RUN_FILES)).map_err(problem_at(RUN_FILES))?;
    fs::write(top.join(NEXTEST_CONFIG), config).map_err(problem_at(NEXTEST_CONFIG))
}
