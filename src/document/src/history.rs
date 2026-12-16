// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Undo and redo, and descriptions of what they change.

use std::collections::VecDeque;

use llamatron_core::editing::described::{HasLayout as _, HasSettings as _};
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::word::ClosedSet;
use llamatron_model::file::constants::file_format;
use llamatron_model::objects::choices::set_section::SetSection;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::registry::GENERATOR_REGISTRY;
use llamatron_model::objects::setlist::{self, Setlist};
use llamatron_model::objects::song::{self, Song};
use llamatron_model::objects::track::Track;
use llamatron_strings::text::fill;
use llamatron_strings::utils::pairs::lookup;
use llamatron_strings::{messages, named};

pub(crate) const HISTORY_DEPTH: usize = 100;
const FIRST_SCENE_NUMBER: usize = 1;

/// A step of the history: a copy of the set's objects, and the song open.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Snapshot {
    pub(crate) set: Setlist,
    pub(crate) song: String,
}

pub(crate) struct History {
    current: Snapshot,
    undo: VecDeque<Snapshot>,
    redo: Vec<Snapshot>,
}

const SETLIST_SECTIONS: [&str; 13] = [
    file_format::SetSectionWords::SCALES,
    file_format::SetSectionWords::PATTERNS,
    generators::ARPS,
    generators::CHORDS,
    generators::DRIFTS,
    generators::ACCOMPANIMENTS,
    generators::HOCKETS,
    generators::MUSICIANS,
    generators::PHRASINGS,
    generators::SHAPES,
    generators::TIMINGS,
    file_format::SetSectionWords::GROOVES,
    file_format::SetSectionWords::SONGS,
];
/// The set's settings an undo names, each with what its message says changed.
const SET_SETTINGS: [(SettingId, &str); 9] = [
    (setlist::TITLE.id(), messages::MSG_TITLE_CHANGED),
    (setlist::AUTHOR.id(), messages::MSG_AUTHOR_CHANGED),
    (setlist::DESCRIPTION.id(), messages::MSG_DESCRIPTION_CHANGED),
    (setlist::NOTES.id(), messages::MSG_NOTES_CHANGED),
    (setlist::STEP_SIZE.id(), messages::MSG_STEP_SIZE_CHANGED),
    (setlist::DEFAULT_OCTAVE.id(), messages::MSG_DEFAULT_OCTAVE_CHANGED),
    (setlist::DEFAULT_DRUM_OCTAVE.id(), messages::MSG_DEFAULT_DRUM_OCTAVE_CHANGED),
    (setlist::OCTAVE_LABELS.id(), messages::MSG_OCTAVE_LABELS_CHANGED),
    (setlist::PROTECTED.id(), messages::MSG_PROTECTED_CHANGED),
];

impl History {
    pub(crate) fn new(current: Snapshot) -> History {
        History { current, undo: VecDeque::new(), redo: Vec::new() }
    }

    pub(crate) fn record(&mut self, snapshot: Snapshot) -> bool {
        if snapshot == self.current {
            return false;
        }
        if self.undo.len() == HISTORY_DEPTH {
            self.undo.pop_front();
        }
        self.undo.push_back(std::mem::replace(&mut self.current, snapshot));
        self.redo.clear();
        true
    }

    pub(crate) fn extend_last_step(&mut self, snapshot: Snapshot) -> bool {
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

    pub(crate) fn undo(&mut self) -> Option<Snapshot> {
        let before = self.undo.pop_back()?;
        self.redo.push(std::mem::replace(&mut self.current, before));
        Some(self.current.clone())
    }

    pub(crate) fn redo(&mut self) -> Option<Snapshot> {
        let after = self.redo.pop()?;
        self.undo.push_back(std::mem::replace(&mut self.current, after));
        Some(self.current.clone())
    }
}

fn changed_word(section: &str) -> String {
    let generator = GENERATOR_REGISTRY.iter().find(|entry| entry.section == section);
    let word = match generator {
        Some(entry) => entry.changed_word,
        None => SetSection::from_word(section).map_or(section, |value| value.shown_name()),
    };
    word.to_string()
}

/// The name of the first track, of either list, that the other holds differently or not at all.
fn differing_track(before: &[Track], after: &[Track]) -> Option<String> {
    let found = |tracks: &[Track], id| tracks.iter().find(|track| track.id() == id).cloned();
    let differs = |track: &&Track| found(before, track.id()) != found(after, track.id());
    before.iter().chain(after).find(differs).map(Track::name)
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

/// What an undo says changed for the first of the song's settings that differs between two copies of the song.
fn changed_song_setting(leaving: &Song, arriving: &Song) -> Option<&'static str> {
    let changes = [
        (messages::MSG_SONG_TEMPO_CHANGED, leaving.own(&song::TEMPO) != arriving.own(&song::TEMPO)),
        (
            messages::MSG_SONG_TIME_SIGNATURE_CHANGED,
            leaving.own(&song::TIME_SIGNATURE) != arriving.own(&song::TIME_SIGNATURE),
        ),
        (messages::MSG_SONG_SCALE_CHANGED, leaving.own(&song::SCALE) != arriving.own(&song::SCALE)),
        (
            messages::MSG_SONG_GROOVE_CHANGED,
            leaving.own(&song::GROOVE) != arriving.own(&song::GROOVE),
        ),
    ];
    changes.into_iter().find(|(_, changed)| *changed).map(|(said, _)| said)
}

/// A named item's change, as an undo says it: its kind's word and its name.
fn changed_named(section: &str, name: &str) -> String {
    named(
        messages::MSG_CHANGED_NAMED,
        &[(fill::KIND, changed_word(section).as_str().into()), (fill::NAME, name.into())],
    )
}

fn song_change(leaving: Option<&Song>, arriving: Option<&Song>) -> String {
    let (Some(leaving), Some(arriving)) = (leaving, arriving) else {
        return SetSection::Songs.shown_name().to_string();
    };
    if let Some(name) = differing_name(leaving.draws(), arriving.draws()) {
        return changed_named(file_format::SetSectionWords::DRAWS, &name);
    }
    if let Some(name) = differing_track(leaving.tracks(), arriving.tracks()) {
        return changed_named(file_format::SetSectionWords::TRACKS, &name);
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
    let said = changed_song_setting(leaving, arriving).unwrap_or(SetSection::Songs.shown_name());
    said.to_string()
}

/// What an undo or a redo changes, as its message says it: the first item that differs, in the order the set holds
/// its sections, else the first of the set's settings, compared object by object.
pub(crate) fn describe_change(leaving: &Snapshot, arriving: &Snapshot) -> String {
    let (before, after) = (&leaving.set, &arriving.set);
    for section in SETLIST_SECTIONS {
        let Some(name) = differing_name(before.items(section), after.items(section)) else {
            continue;
        };
        if section != file_format::SetSectionWords::SONGS {
            return changed_named(section, &name);
        }
        let what = song_change(before.song(&name), after.song(&name));
        return named(
            messages::MSG_CHANGED_IN_SONG,
            &[(fill::SONG, name.as_str().into()), (fill::WHAT, what.as_str().into())],
        );
    }
    let layout = Setlist::layout();
    let own = |setlist: &Setlist, setting: SettingId| {
        layout.setting(setting).map(|entry| entry.value().own(setlist))
    };
    let changed =
        SET_SETTINGS.iter().find(|(setting, _)| own(before, *setting) != own(after, *setting));
    match changed {
        Some((_, said)) => said.to_string(),
        None => messages::MSG_CHANGED_THE_SET.to_string(),
    }
}

#[derive(Clone, Debug, Default)]
pub struct Renames {
    pub(crate) named: Vec<(String, String, String)>,
    /// Indexed by the old index of each scene. Empty if no scene moved.
    moved_scenes: Vec<usize>,
}

impl Renames {
    /// Follow a name through a rename of its section's item, where one was made.
    pub fn follow(&self, name: &mut String, section: &str) {
        if let Some(new) = self.new_name(section, name) {
            *name = new.to_string();
        }
    }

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
        }
    }
}

pub(crate) fn renamed_items(leaving: &Snapshot, arriving: &Snapshot) -> Renames {
    let mut renames = Renames::default();
    for section in SETLIST_SECTIONS {
        let before = leaving.set.items(section);
        let after = arriving.set.items(section);
        add_renames(&mut renames, section, before, after);
    }
    let before = leaving.set.song(&arriving.song);
    let after = arriving.set.song(&arriving.song);
    if let (Some(before), Some(after)) = (before, after) {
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
            renames.named.push((section.to_string(), old.clone(), new.clone()));
        }
    }
}

fn moved_scenes<T: PartialEq>(before: &[T], after: &[T]) -> Vec<usize> {
    if before == after || before.len() != after.len() {
        return Vec::new();
    }
    // A scene that did not move keeps its index, even if an identical scene did.
    let mut taken: Vec<bool> = before.iter().zip(after).map(|(old, new)| old == new).collect();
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
