// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A function whose getters are renamed, with a line break moved: this pair's files are it before and after.

fn bar_length(pattern: &Pattern, song: &Song) -> i64 {
    let steps = pattern.step_count_of_the_whole_pattern()
        * song.time_signature().beats();
    steps.rem_euclid(BAR)
}

fn first_long(patterns: &[Pattern]) -> Option<&Pattern> {
    patterns.iter().find(|pattern| pattern.step_count() > LONG)
}
