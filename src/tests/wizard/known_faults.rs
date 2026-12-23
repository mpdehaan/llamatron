// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Holds the faults a check finds in the song wizard's styles to the table of the known ones, known_faults.txt: a check
//! fails on a fault that is not in the table, and on one in the table that is cured until its line is taken out.

use std::collections::BTreeSet;

/// A line a fault: the check that finds it, its style, the fault as the check names it, and what cures it. A line that
/// starts with # is a comment.
const TABLE: &str = include_str!("known_faults.txt");
const COMMENT: char = '#';
const BEFORE_STYLE: char = ' ';
const BEFORE_FAULT: &str = ": ";
const BEFORE_CURE: &str = " | ";

/// The checks whose faults the table holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum StyleCheck {
    /// A part of a style that, whatever it says, changes no song.
    PartHeard,
    /// A part of a song that does not play through its generator.
    PlayedThroughGenerators,
    /// A trait of the catalog that a style marks and none of its songs plays, or that no style marks.
    TraitPlayed,
    /// A rhythm that a style marks at a level its songs reach, and none of them plays there.
    RhythmPlayed,
}

impl StyleCheck {
    const ALL: [StyleCheck; 4] = [
        StyleCheck::PartHeard,
        StyleCheck::PlayedThroughGenerators,
        StyleCheck::TraitPlayed,
        StyleCheck::RhythmPlayed,
    ];

    /// The check a line of the table names.
    fn from_word(word: &str) -> Option<StyleCheck> {
        StyleCheck::ALL.into_iter().find(|check| format!("{check:?}") == word)
    }
}

/// A line of the table: its check, and its fault as the check gives it, a style and what is wrong with it; none where the
/// line lacks one of its parts, its cure among them.
fn known_fault(line: &str) -> Option<(StyleCheck, (String, String))> {
    let (found, cure) = line.split_once(BEFORE_CURE)?;
    let (check, found) = found.split_once(BEFORE_STYLE)?;
    let (style, fault) = found.split_once(BEFORE_FAULT)?;
    let is_whole = !cure.trim().is_empty();
    is_whole.then_some((StyleCheck::from_word(check)?, (style.to_string(), fault.to_string())))
}

fn known_faults(check: StyleCheck) -> BTreeSet<(String, String)> {
    let lines = TABLE.lines().filter(|line| !line.starts_with(COMMENT));
    let faults = lines.map(|line| {
        known_fault(line).unwrap_or_else(|| panic!("known_faults.txt has no such line: {line}"))
    });
    faults.filter(|(of, _)| *of == check).map(|(_, fault)| fault).collect()
}

/// Fails unless the faults a check found, each a style's name and a fault, are the known ones, naming each that is new
/// and each that is cured.
pub(super) fn assert_faults_are_known(check: StyleCheck, found: &BTreeSet<(String, String)>) {
    let known = known_faults(check);
    let named = |(style, fault): &(String, String)| format!("{style}: {fault}");
    let new = found.difference(&known).map(|fault| format!("not known: {}", named(fault)));
    let cured = known
        .difference(found)
        .map(|fault| format!("cured, so its line goes from known_faults.txt: {}", named(fault)));
    let wrong: Vec<String> = new.chain(cured).collect();
    assert!(wrong.is_empty(), "{} faults:\n{}", wrong.len(), wrong.join("\n"));
}
