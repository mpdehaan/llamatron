// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A function whose getters are renamed, with a line break moved: this pair's files are it before and after.

fn bar_length(pattern: &Pattern, song: &Song) -> i64 {
    let steps = pattern.get_steps() * song.get_time_signature().get_beats();
    steps.rem_euclid(BAR)
}

fn first_long(patterns: &[Pattern]) -> Option<&Pattern> {
    patterns.iter().find(|pattern| {
        pattern.get_steps_of_the_whole_pattern_as_the_set_holds_it() > LONG
    })
}
