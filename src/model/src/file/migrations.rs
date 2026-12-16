// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The migrations: each moves a set file's data from the layout before one breaking change to the layout after it, run
//! in order for a file saved before each, so that the reader only ever sees the layout written now: Live's octave
//! numbers (before 1.0.30), and a pattern's scale length, no longer a setting (before 1.1.24).

use llamatron_core::data::Data;

use crate::file::constants::file_format::{
    PatternRowWords, PatternWords, SetSectionWords, SetlistWords,
};

/// What reading a file moved: whether any migration changed its data.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Conversion {
    pub moved: bool,
}

/// A version's three numbers, or None for text that is not one.
pub(crate) fn version_numbers(text: &str) -> Option<(u64, u64, u64)> {
    let parts: Vec<&str> = text.split(characters::VERSION_SEPARATOR).collect();
    let [first, second, build] = parts.as_slice() else {
        return None;
    };
    if !parts
        .iter()
        .all(|part| !part.is_empty() && part.chars().all(|digit| digit.is_ascii_digit()))
    {
        return None;
    }
    Some((first.parse().ok()?, second.parse().ok()?, build.parse().ok()?))
}

/// The version a file was saved by, if it says.
use crate::constants::characters;

fn saved_version(data: &Data) -> Option<(u64, u64, u64)> {
    data.get(SetlistWords::VERSION).and_then(Data::as_str).and_then(version_numbers)
}

/// One breaking change of the layout: the version that first wrote the new layout, and the change itself.
struct Migration {
    since: &'static str,
    change: fn(Data) -> Data,
}

/// Every migration, oldest first.
const MIGRATIONS: [Migration; 2] = [
    Migration { since: "1.0.30", change: live_octaves },
    Migration { since: "1.1.24", change: without_scale_lengths },
];

/// Each pattern of the file's list without the scale length it was written for.
fn without_scale_lengths(data: Data) -> Data {
    let mut moved = data;
    if let Some(Data::List(patterns)) = moved.get(SetSectionWords::PATTERNS).cloned() {
        let kept = patterns.into_iter().map(|mut pattern| {
            pattern.remove(PatternWords::SCALE_LENGTH);
            pattern
        });
        moved.set(SetSectionWords::PATTERNS, Data::List(kept.collect()));
    }
    moved
}

/// The data moved to the layout written now, with what moving it did.
pub fn migrated(data: Data) -> (Data, Conversion) {
    let mut conversion = Conversion::default();
    let mut data = data;
    for Migration { since, change } in MIGRATIONS {
        if !matches!(data, Data::Map(_)) {
            continue;
        }
        let due = saved_version(&data)
            .is_some_and(|saved| version_numbers(since).is_some_and(|since| saved < since));
        if due {
            let changed = change(data.clone());
            conversion.moved |= changed != data;
            data = changed;
        }
    }
    (data, conversion)
}

/// Octaves numbered as Live labels them, two lower than from C0, moved up.
fn live_octaves(data: Data) -> Data {
    const OFFSET: i128 = 2;
    let mut moved = data;
    for name in [SetlistWords::DEFAULT_OCTAVE, SetlistWords::DEFAULT_DRUM_OCTAVE] {
        if let Some(Data::Whole(octave)) = moved.get(name).cloned() {
            moved.set(name, Data::Whole(octave + OFFSET));
        }
    }
    if let Some(Data::Map(patterns)) = moved.get(SetSectionWords::PATTERNS).cloned() {
        let shifted = patterns
            .into_iter()
            .map(|(name, mut pattern)| {
                if let Some(Data::List(octaves)) = pattern.get(PatternRowWords::OCTAVE).cloned() {
                    let raised = octaves
                        .into_iter()
                        .map(|octave| match octave {
                            Data::Whole(whole) => Data::Whole(whole + OFFSET),
                            other => other,
                        })
                        .collect();
                    pattern.set(PatternRowWords::OCTAVE, Data::List(raised));
                }
                (name, pattern)
            })
            .collect();
        moved.set(SetSectionWords::PATTERNS, Data::Map(shifted));
    }
    moved
}
