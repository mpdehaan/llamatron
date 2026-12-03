// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Undo and redo, and descriptions of what they change.

use std::collections::VecDeque;

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_names::pairs::lookup;
use llamatron_names::{file_format, fill, generator_names, spec};
use llamatron_strings::{messages, named};

use crate::document::settings::named_in;

pub const HISTORY_DEPTH: usize = 100;
const FIRST_SCENE_NUMBER: usize = 1;

#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub data: Data,
    pub song: String,
}

pub struct History {
    current: Snapshot,
    undo: VecDeque<Snapshot>,
    redo: Vec<Snapshot>,
}

const SETLIST_SECTIONS: [&str; 15] = [
    file_format::Section::SCALES,
    file_format::Section::PATTERNS,
    generator_names::ARPS,
    generator_names::CHORDS,
    generator_names::DRIFTS,
    generator_names::GUITARIFIES,
    generator_names::HOCKETS,
    generator_names::MUSICIANS,
    generator_names::PHRASINGS,
    generator_names::SHAPES,
    generator_names::TIMINGS,
    file_format::Section::CHAINS,
    file_format::Section::GROOVES,
    file_format::Section::INSTRUMENTS,
    file_format::Section::SONGS,
];
const SONG_SECTIONS: [&str; 2] = [file_format::Section::DRAWS, file_format::Section::TRACKS];
const SET_SETTINGS: [&str; 9] = [
    file_format::SetlistSetting::TITLE,
    file_format::SetlistSetting::AUTHOR,
    file_format::SetlistSetting::DESCRIPTION,
    file_format::SetlistSetting::NOTES,
    file_format::SetlistSetting::STEP_SIZE,
    file_format::SetlistSetting::DEFAULT_OCTAVE,
    file_format::SetlistSetting::DEFAULT_DRUM_OCTAVE,
    file_format::SetlistSetting::OCTAVE_LABELS,
    file_format::SetlistSetting::PROTECTED,
];
const SONG_SETTINGS: [&str; 4] = [
    file_format::SongSetting::TEMPO,
    file_format::SongSetting::TIME_SIGNATURE,
    file_format::SongSetting::SCALE,
    file_format::SongSetting::GROOVE,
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
        arp, chords, drift, guitarify, hocket, musician, phrasing, shapes, timing,
    };
    let entry = GENERATOR_REGISTRY
        .iter()
        .find(|entry| entry.section == section)
        .map(|entry| entry.name);
    let word = match entry {
        Some(generator_names::ARP) => arp::MSG_CHANGED_WORD,
        Some(generator_names::CHORDS) => chords::MSG_CHANGED_WORD,
        Some(spec::DRIFT) => drift::MSG_CHANGED_WORD,
        Some(generator_names::GUITARIFY) => guitarify::MSG_CHANGED_WORD,
        Some(generator_names::HOCKET) => hocket::MSG_CHANGED_WORD,
        Some(generator_names::MUSICIAN) => musician::MSG_CHANGED_WORD,
        Some(generator_names::PHRASING) => phrasing::MSG_CHANGED_WORD,
        Some(generator_names::SHAPES) => shapes::MSG_CHANGED_WORD,
        Some(generator_names::TIMING) => timing::MSG_CHANGED_WORD,
        _ => return named_in(messages::MSG_CHANGED_WORDS, section),
    };
    word.to_string()
}

fn named_items(data: &Data, section: &str) -> Vec<(String, Data)> {
    match data.get(section) {
        Some(Data::Map(pairs)) => pairs
            .iter()
            .map(|(name, item)| (name.as_str().unwrap_or("").to_string(), item.clone()))
            .collect(),
        _ => Vec::new(),
    }
}

fn differing_name(section: &str, leaving: &Data, arriving: &Data) -> Option<String> {
    let before = named_items(leaving, section);
    let after = named_items(arriving, section);
    let of = |items: &[(String, Data)], name: &str| lookup(items, name).cloned();
    before
        .iter()
        .chain(after.iter())
        .map(|(name, _)| name.clone())
        .find(|name| of(&before, name) != of(&after, name))
}

fn song_change(leaving: Option<&Data>, arriving: Option<&Data>) -> String {
    let (Some(leaving), Some(arriving)) = (leaving, arriving) else {
        return named_in(messages::MSG_CHANGED_WORDS, file_format::Section::SONGS);
    };
    for section in SONG_SECTIONS {
        if let Some(name) = differing_name(section, leaving, arriving) {
            return named(
                messages::MSG_CHANGED_NAMED,
                &[
                    (fill::KIND, changed_word(section).as_str().into()),
                    (fill::NAME, name.as_str().into()),
                ],
            );
        }
    }
    let scenes = |data: &Data| {
        data.get(file_format::Section::SCENES)
            .and_then(Data::as_list)
            .map(<[Data]>::to_vec)
            .unwrap_or_default()
    };
    let (before, after) = (scenes(leaving), scenes(arriving));
    if before != after {
        let first = before
            .iter()
            .zip(&after)
            .position(|(one, other)| one != other)
            .unwrap_or(before.len().min(after.len()));
        return named(
            messages::MSG_CHANGED_SCENE,
            &[(fill::NUMBER, (first + FIRST_SCENE_NUMBER).into())],
        );
    }
    for setting in SONG_SETTINGS {
        if leaving.get(setting) != arriving.get(setting) {
            return named_in(messages::MSG_CHANGED_WORDS, setting);
        }
    }
    named_in(messages::MSG_CHANGED_WORDS, file_format::Section::SONGS)
}

pub fn describe_change(leaving: &Snapshot, arriving: &Snapshot) -> String {
    for section in SETLIST_SECTIONS {
        let Some(name) = differing_name(section, &leaving.data, &arriving.data) else {
            continue;
        };
        if section == file_format::Section::SONGS {
            let of = |data: &Data| {
                data.get(file_format::Section::SONGS)
                    .and_then(|songs| songs.get(&name))
                    .cloned()
            };
            let what = song_change(of(&leaving.data).as_ref(), of(&arriving.data).as_ref());
            return named(
                messages::MSG_CHANGED_IN_SONG,
                &[
                    (fill::SONG, name.as_str().into()),
                    (fill::WHAT, what.as_str().into()),
                ],
            );
        }
        return named(
            messages::MSG_CHANGED_NAMED,
            &[
                (fill::KIND, changed_word(section).as_str().into()),
                (fill::NAME, name.as_str().into()),
            ],
        );
    }
    for setting in SET_SETTINGS {
        if leaving.data.get(setting) != arriving.data.get(setting) {
            return named_in(messages::MSG_CHANGED_WORDS, setting);
        }
    }
    messages::MSG_CHANGED_THE_SET.to_string()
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
        add_renames(
            &mut renames,
            section,
            leaving.data.get(section),
            arriving.data.get(section),
        );
    }
    let song_of = |data: &Data| {
        data.get(file_format::Section::SONGS)
            .and_then(|songs| songs.get(&arriving.song))
            .cloned()
    };
    if let (Some(before), Some(after)) = (song_of(&leaving.data), song_of(&arriving.data)) {
        add_renames(
            &mut renames,
            file_format::Section::TRACKS,
            before.get(file_format::Section::TRACKS),
            after.get(file_format::Section::TRACKS),
        );
        renames.moved_scenes = moved_scenes(
            before.get(file_format::Section::SCENES),
            after.get(file_format::Section::SCENES),
        );
    }
    renames
}

fn add_renames(
    renames: &mut Renames,
    section: &str,
    leaving: Option<&Data>,
    arriving: Option<&Data>,
) {
    let before = leaving.and_then(Data::as_map).unwrap_or(&[]);
    let after = arriving.and_then(Data::as_map).unwrap_or(&[]);
    if before.len() != after.len() {
        return;
    }
    for ((old, old_item), (new, new_item)) in before.iter().zip(after) {
        if let (Some(old), Some(new)) = (old.as_str(), new.as_str()) {
            if old != new && old_item == new_item {
                renames
                    .named
                    .push((section.to_string(), old.to_string(), new.to_string()));
            }
        }
    }
}

fn moved_scenes(leaving: Option<&Data>, arriving: Option<&Data>) -> Vec<usize> {
    let before = leaving.and_then(Data::as_list).unwrap_or(&[]);
    let after = arriving.and_then(Data::as_list).unwrap_or(&[]);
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
