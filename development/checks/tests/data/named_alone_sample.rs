// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample for the reports of repeated code given this file alone: the enum, the methods and the trait it uses are
//! those of the checks' own `src/`, the program where the tests run.

fn is_reached(unseen: Unseen) -> bool {
    matches!(unseen, Unseen::TraitItem | Unseen::EntryPoint)
}

fn is_listed(unseen: Unseen) -> bool {
    !matches!(unseen, Unseen::TraitItem | Unseen::EntryPoint)
}

fn reached_count(unseen: Unseen) -> usize {
    match unseen {
        Unseen::TraitItem | Unseen::EntryPoint => 1,
        _ => 0,
    }
}

fn are_own(checks: &Checks) -> [bool; 3] {
    [
        checks.first.defined_enum(FIRST).is_own_method(FIRST),
        checks.second.defined_enum(SECOND).is_own_method(SECOND),
        checks.third.defined_enum(THIRD).is_own_method(THIRD),
    ]
}

impl CodeReader for Counter {
    fn read_all(&mut self, is_whole: bool) {
        self.count(is_whole);
    }
}
