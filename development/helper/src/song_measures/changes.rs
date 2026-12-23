// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What changed in a style's songs since they were recorded: how many songs, how many have another tempo or other
//! sections, and in each track how many songs, how many notes are gone and new, in which kinds of section, and how
//! many songs play it on another sound.

use std::collections::{BTreeMap, BTreeSet};

use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::record::{RecordedBar, RecordedSection, RecordedSong, SongRecord};
use super::text::{
    MSG_CHANGED_SONGS, MSG_CHANGED_TRACK, MSG_OTHER_SECTIONS, MSG_OTHER_SOUND, MSG_OTHER_TEMPO,
};

/// What changed in one track over a style's songs.
#[derive(Default)]
struct TrackChange {
    songs: usize,
    gone: usize,
    new: usize,
    parts: BTreeSet<String>,
    on_another_sound: usize,
}

/// What changed between two records of a style's songs, of the same seeds.
#[derive(Default)]
pub(super) struct SongChanges {
    total: usize,
    songs: usize,
    at_another_tempo: usize,
    with_other_sections: usize,
    tracks: BTreeMap<String, TrackChange>,
}

impl SongChanges {
    pub(super) fn between(before: &SongRecord, after: &SongRecord) -> SongChanges {
        let mut changes = SongChanges {
            total: after.songs.len(),
            ..SongChanges::default()
        };
        for song in &after.songs {
            let recorded = before
                .songs
                .iter()
                .find(|recorded| recorded.seed == song.seed);
            if recorded != Some(song) {
                changes.songs += 1;
                changes.add_song(recorded, song);
            }
        }
        changes
    }

    fn add_song(&mut self, before: Option<&RecordedSong>, after: &RecordedSong) {
        if before.is_some_and(|before| before.tempo != after.tempo) {
            self.at_another_tempo += 1;
        }
        let before = before.map_or(&[][..], |song| &song.sections);
        for (track, sounds) in sounds_of(&after.sections) {
            if sounds_of(before)
                .get(track)
                .is_some_and(|before| *before != sounds)
            {
                self.tracks
                    .entry(track.to_string())
                    .or_default()
                    .on_another_sound += 1;
            }
        }
        let shape = |sections: &[RecordedSection]| -> Vec<(String, usize)> {
            sections
                .iter()
                .map(|section| (section.part.clone(), section.bars))
                .collect()
        };
        if shape(before) != shape(&after.sections) {
            self.with_other_sections += 1;
        }
        let none = RecordedSection::default();
        let mut changed: BTreeSet<&str> = BTreeSet::new();
        for place in 0..before.len().max(after.sections.len()) {
            let old = before.get(place).unwrap_or(&none);
            let new = after.sections.get(place).unwrap_or(&none);
            changed.extend(self.add_section(old, new));
        }
        for track in changed {
            if let Some(change) = self.tracks.get_mut(track) {
                change.songs += 1;
            }
        }
    }

    /// Adds what changed in one section, and gives the names of the tracks that changed in it.
    fn add_section<'s>(
        &mut self,
        old: &'s RecordedSection,
        new: &'s RecordedSection,
    ) -> Vec<&'s str> {
        let names: BTreeSet<&String> = old.tracks.keys().chain(new.tracks.keys()).collect();
        let mut changed = Vec::new();
        for name in names {
            let bars = |section: &'s RecordedSection| {
                section
                    .tracks
                    .get(name)
                    .map_or(&[][..], |track| track.bars.as_slice())
            };
            let gone = notes_missing(bars(old), bars(new));
            let added = notes_missing(bars(new), bars(old));
            if gone + added > 0 {
                let change = self.tracks.entry(name.clone()).or_default();
                change.gone += gone;
                change.new += added;
                let part = if new.part.is_empty() {
                    &old.part
                } else {
                    &new.part
                };
                change.parts.insert(part.clone());
                changed.push(name.as_str());
            }
        }
        changed
    }

    /// The report of the changes, a line for each track that changed.
    pub(super) fn to_text(&self, style: &str) -> String {
        let songs = [
            (fill::NAME, style.into()),
            (fill::COUNT, self.songs.into()),
            (fill::TOTAL, self.total.into()),
        ];
        let mut lines = vec![named(MSG_CHANGED_SONGS, &songs)];
        let counts = [
            (self.at_another_tempo, MSG_OTHER_TEMPO),
            (self.with_other_sections, MSG_OTHER_SECTIONS),
        ];
        let counted = counts.into_iter().filter(|(count, _)| *count > 0);
        lines.extend(counted.map(|(count, said)| named(said, &[(fill::COUNT, count.into())])));
        for (track, change) in &self.tracks {
            if change.on_another_sound > 0 {
                let sound = [
                    (fill::NAME, track.as_str().into()),
                    (fill::COUNT, change.on_another_sound.into()),
                ];
                lines.push(named(MSG_OTHER_SOUND, &sound));
            }
            if change.songs == 0 {
                continue;
            }
            let parts: Vec<&str> = change.parts.iter().map(String::as_str).collect();
            let change = [
                (fill::NAME, track.as_str().into()),
                (fill::COUNT, change.songs.into()),
                (fill::BEFORE, change.gone.into()),
                (fill::AFTER, change.new.into()),
                (fill::NAMES, parts.join(", ").as_str().into()),
            ];
            lines.push(named(MSG_CHANGED_TRACK, &change));
        }
        lines.join("\n")
    }
}

/// The sounds each track of a song plays on.
fn sounds_of(sections: &[RecordedSection]) -> BTreeMap<&str, BTreeSet<Option<i64>>> {
    let mut sounds: BTreeMap<&str, BTreeSet<Option<i64>>> = BTreeMap::new();
    for (name, track) in sections.iter().flat_map(|section| &section.tracks) {
        sounds.entry(name).or_default().insert(track.sound);
    }
    sounds
}

/// How many notes of some bars the same bars of another playing lack.
fn notes_missing(bars: &[RecordedBar], other: &[RecordedBar]) -> usize {
    let none = RecordedBar::new();
    let pairs = bars
        .iter()
        .enumerate()
        .map(|(place, bar)| (bar, other.get(place).unwrap_or(&none)));
    let missing = pairs.map(|(bar, other)| {
        let mut left = other.clone();
        bar.iter()
            .filter(|note| match left.iter().position(|same| same == *note) {
                Some(place) => {
                    left.remove(place);
                    false
                }
                None => true,
            })
            .count()
    });
    missing.sum()
}
