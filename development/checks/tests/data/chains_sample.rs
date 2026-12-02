// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample for the reader of chains: a lookup in a table of pairs, a search of a table reached by a path, a chain of three
//! working steps, a `let` that holds a half-finished chain, and a call that walks nothing.

fn steps_of(name: &str) -> Option<i64> {
    TENSIONS
        .iter()
        .find(|(found, _)| *found == name)
        .map(|(_, steps)| *steps)
}

fn has_setting(setting: &str) -> bool {
    tables::PEDALS.iter().any(|each| each.name == setting)
}

fn loud_names() -> Vec<String> {
    let loud = WHISTLES.iter().filter(|note| note.velocity > LOUD);
    let named = loud.filter(|note| note.is_named()).map(|note| note.name());
    named.collect()
}

fn half_finished(list: &[i64]) -> usize {
    let entries = list.iter();
    entries.count()
}

fn walks_nothing(text: &str) -> String {
    text.trim().to_string()
}
