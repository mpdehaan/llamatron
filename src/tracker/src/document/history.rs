// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Undo and redo, and descriptions of what they change.

use std::collections::VecDeque;

use llamatron_model::objects::setlist::{SetField, Setlist};
use llamatron_model::objects::song::Song;
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_names::pairs::lookup;
use llamatron_names::{file_format, fill, generator_names, spec};
use llamatron_strings::{messages, named};

use crate::document::settings::named_in;

pub const HISTORY_DEPTH: usize = 100;
const FIRST_SCENE_NUMBER: usize = 1;

/// A step of the history: a copy of the set's objects, and the song open.
#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub set: Setlist,
    pub song: String,
}

pub struct History {
    current: Snapshot,
    undo: VecDeque<Snapshot>,
    redo: Vec<Snapshot>,
}

const SETLIST_SECTIONS: [&str; 14] = [
    file_format::Section::SCALES,
    file_format::Section::PATTERNS,
    generator_names::ARPS,
    generator_names::CHORDS,
    generator_names::DRIFTS,
    generator_names::ACCOMPANIMENTS,
    generator_names::HOCKETS,
    generator_names::MUSICIANS,
    generator_names::PHRASINGS,
    generator_names::SHAPES,
    generator_names::TIMINGS,
    file_format::Section::CHAINS,
    file_format::Section::GROOVES,
    file_format::Section::SONGS,
];
/// The set's settings an undo names, each with the word its message says.
const SET_SETTINGS: [(SetField, &str); 9] = [
    (SetField::Title, file_format::SetlistSetting::TITLE),
    (SetField::Author, file_format::SetlistSetting::AUTHOR),
    (
        SetField::Description,
        file_format::SetlistSetting::DESCRIPTION,
    ),
    (SetField::Notes, file_format::SetlistSetting::NOTES),
    (SetField::StepSize, file_format::SetlistSetting::STEP_SIZE),
    (
        SetField::DefaultOctave,
        file_format::SetlistSetting::DEFAULT_OCTAVE,
    ),
    (
        SetField::DefaultDrumOctave,
        file_format::SetlistSetting::DEFAULT_DRUM_OCTAVE,
    ),
    (
        SetField::OctaveLabels,
        file_format::SetlistSetting::OCTAVE_LABELS,
    ),
    (SetField::Protected, file_format::SetlistSetting::PROTECTED),
];

impl History {
    pub fn new(current: Snapshot) -> History {
        History {
            current,
            undo: VecDeque::new(),
            redo: Vec::new(),
        }
    }

    pub fn record(&mut self, snapshot: Snapshot) -> bool {
        if snapshot == self.current {
            return false;
        }
        if self.undo.len() == HISTORY_DEPTH {
            self.undo.pop_front();
        }
        self.undo
            .push_back(std::mem::replace(&mut self.current, snapshot));
        self.redo.clear();
        true
    }

    pub fn extend_last_step(&mut self, snapshot: Snapshot) -> bool {
        if snapshot == self.current {
            return false;
        }
        if self.undo.is_empty() {
            return self.record(snapshot);
        }
        // If the last step is now back where it began, it is no longer a step.
        if self.undo.back() == Some(&snapshot) {
            self.undo.pop_back();
            self.current = snapshot;
            return false;
        }
        self.current = snapshot;
        self.redo.clear();
        true
    }

    pub fn undo(&mut self) -> Option<Snapshot> {
        let before = self.undo.pop_back()?;
        self.redo.push(std::mem::replace(&mut self.current, before));
        Some(self.current.clone())
    }

    pub fn redo(&mut self) -> Option<Snapshot> {
        let after = self.redo.pop()?;
        self.undo
            .push_back(std::mem::replace(&mut self.current, after));
        Some(self.current.clone())
    }
}

fn changed_word(section: &str) -> String {
    use llamatron_strings::generator_texts::{
        accompaniment, arp, chords, drift, hocket, musician, phrasing, shapes, timing,
    };
    let entry = GENERATOR_REGISTRY
        .iter()
        .find(|entry| entry.section == section)
        .map(|entry| entry.name);
    let word = match entry {
        Some(generator_names::ARP) => arp::MSG_CHANGED_WORD,
        Some(generator_names::CHORDS) => chords::MSG_CHANGED_WORD,
        Some(spec::DRIFT) => drift::MSG_CHANGED_WORD,
        Some(generator_names::ACCOMPANIMENT) => accompaniment::MSG_CHANGED_WORD,
        Some(generator_names::HOCKET) => hocket::MSG_CHANGED_WORD,
        Some(generator_names::MUSICIAN) => musician::MSG_CHANGED_WORD,
        Some(generator_names::PHRASING) => phrasing::MSG_CHANGED_WORD,
        Some(generator_names::SHAPES) => shapes::MSG_CHANGED_WORD,
        Some(generator_names::TIMING) => timing::MSG_CHANGED_WORD,
        _ => return named_in(messages::MSG_CHANGED_WORDS, section),
    };
    word.to_string()
}

/// The first name whose item differs between two lists of named items: changed, added or taken out.
fn differing_name<T: PartialEq>(before: &[(String, T)], after: &[(String, T)]) -> Option<String> {
    before
        .iter()
        .chain(after)
        .map(|(name, _)| name)
        .find(|name| lookup(before, name.as_str()) != lookup(after, name.as_str()))
        .cloned()
}

/// The word of the first of the song's settings an undo names that differs between two copies of the song.
fn changed_song_setting(leaving: &Song, arriving: &Song) -> Option<&'static str> {
    let changes = [
        (
            file_format::SongSetting::TEMPO,
            leaving.own_tempo() != arriving.own_tempo(),
        ),
        (
            file_format::SongSetting::TIME_SIGNATURE,
            leaving.own_time_signature() != arriving.own_time_signature(),
        ),
        (
            file_format::SongSetting::SCALE,
            leaving.scale_name() != arriving.scale_name(),
        ),
        (
            file_format::SongSetting::GROOVE,
            leaving.own_groove() != arriving.own_groove(),
        ),
    ];
    changes
        .into_iter()
        .find(|(_, changed)| *changed)
        .map(|(word, _)| word)
}

/// A named item's change, as an undo says it: its kind's word and its name.
fn changed_named(section: &str, name: &str) -> String {
    named(
        messages::MSG_CHANGED_NAMED,
        &[
            (fill::KIND, changed_word(section).as_str().into()),
            (fill::NAME, name.into()),
        ],
    )
}

fn song_change(leaving: Option<&Song>, arriving: Option<&Song>) -> String {
    let (Some(leaving), Some(arriving)) = (leaving, arriving) else {
        return named_in(messages::MSG_CHANGED_WORDS, file_format::Section::SONGS);
    };
    if let Some(name) = differing_name(leaving.draws(), arriving.draws()) {
        return changed_named(file_format::Section::DRAWS, &name);
    }
    if let Some(name) = differing_name(leaving.tracks(), arriving.tracks()) {
        return changed_named(file_format::Section::TRACKS, &name);
    }
    let (before, after) = (leaving.scenes(), arriving.scenes());
    if before != after {
        let first = before
            .iter()
            .zip(after)
            .position(|(one, other)| one != other)
            .unwrap_or(before.len().min(after.len()));
        return named(
            messages::MSG_CHANGED_SCENE,
            &[(fill::NUMBER, (first + FIRST_SCENE_NUMBER).into())],
        );
    }
    let word = changed_song_setting(leaving, arriving).unwrap_or(file_format::Section::SONGS);
    named_in(messages::MSG_CHANGED_WORDS, word)
}

/// What an undo or a redo changes, as its message says it: the first item that differs, in the order the set holds
/// its sections, else the first of the set's settings, compared object by object.
pub fn describe_change(leaving: &Snapshot, arriving: &Snapshot) -> String {
    let (before, after) = (&leaving.set, &arriving.set);
    for section in SETLIST_SECTIONS {
        let Some(name) = differing_name(before.items(section), after.items(section)) else {
            continue;
        };
        if section != file_format::Section::SONGS {
            return changed_named(section, &name);
        }
        let what = song_change(before.song(&name), after.song(&name));
        return named(
            messages::MSG_CHANGED_IN_SONG,
            &[
                (fill::SONG, name.as_str().into()),
                (fill::WHAT, what.as_str().into()),
            ],
        );
    }
    let changed = SET_SETTINGS
        .iter()
        .find(|(field, _)| field.value().own(before) != field.value().own(after));
    match changed {
        Some((_, word)) => named_in(messages::MSG_CHANGED_WORDS, word),
        None => messages::MSG_CHANGED_THE_SET.to_string(),
    }
}

#[derive(Clone, Debug, Default)]
pub struct Renames {
    pub named: Vec<(String, String, String)>,
    /// Indexed by the old index of each scene. Empty if no scene moved.
    moved_scenes: Vec<usize>,
    /// True for a rename on a page, and false for undo and redo.
    pub made_here: bool,
}

impl Renames {
    pub fn new_name(&self, section: &str, old: &str) -> Option<&str> {
        self.named
            .iter()
            .find(|(found, before, _)| found == section && before == old)
            .map(|(_, _, after)| after.as_str())
    }

    pub fn scene_index(&self, old: usize) -> usize {
        self.moved_scenes.get(old).copied().unwrap_or(old)
    }

    pub fn one(section: &str, old: &str, new: &str) -> Renames {
        Renames {
            named: vec![(section.to_string(), old.to_string(), new.to_string())],
            moved_scenes: Vec::new(),
            made_here: true,
        }
    }
}

pub fn renamed_items(leaving: &Snapshot, arriving: &Snapshot) -> Renames {
    let mut renames = Renames::default();
    for section in SETLIST_SECTIONS {
        let before = leaving.set.items(section);
        let after = arriving.set.items(section);
        add_renames(&mut renames, section, before, after);
    }
    let before = leaving.set.song(&arriving.song);
    let after = arriving.set.song(&arriving.song);
    if let (Some(before), Some(after)) = (before, after) {
        let section = file_format::Section::TRACKS;
        add_renames(&mut renames, section, before.tracks(), after.tracks());
        renames.moved_scenes = moved_scenes(before.scenes(), after.scenes());
    }
    renames
}

/// The items renamed between two lists of the same length: those that kept their place and their content.
fn add_renames<T: PartialEq>(
    renames: &mut Renames,
    section: &str,
    before: &[(String, T)],
    after: &[(String, T)],
) {
    if before.len() != after.len() {
        return;
    }
    for ((old, old_item), (new, new_item)) in before.iter().zip(after) {
        if old != new && old_item == new_item {
            renames
                .named
                .push((section.to_string(), old.clone(), new.clone()));
        }
    }
}

fn moved_scenes<T: PartialEq>(before: &[T], after: &[T]) -> Vec<usize> {
    if before == after || before.len() != after.len() {
        return Vec::new();
    }
    // A scene that did not move keeps its index, even if an identical scene did.
    let mut taken: Vec<bool> = before
        .iter()
        .zip(after)
        .map(|(old, new)| old == new)
        .collect();
    let mut new_indexes = Vec::new();
    for (index, scene) in before.iter().enumerate() {
        if after[index] == *scene {
            new_indexes.push(index);
            continue;
        }
        let Some(found) = (0..after.len()).find(|new| !taken[*new] && after[*new] == *scene) else {
            return Vec::new();
        };
        taken[found] = true;
        new_indexes.push(found);
    }
    new_indexes
}
