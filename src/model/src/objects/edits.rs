// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Renaming, copying, removing, moving and sorting the named items of a set's sections, worked on the set's data as its
//! objects hold it: a rename follows every setting that names
//! the item, so that nothing is left naming a name that has gone.

use llamatron_names::file_format::{PatternSetting, Section, SongSetting, TrackSetting};

use crate::file::data::Data;
use crate::objects::track_kind::TrackKind;

/// A mapping's value under a name, to change.
fn entry_mut<'a>(data: &'a mut Data, name: &str) -> Option<&'a mut Data> {
    match data {
        Data::Map(pairs) => pairs
            .iter_mut()
            .find(|(key, _)| key.as_str() == Some(name))
            .map(|(_, value)| value),
        _ => None,
    }
}

/// A song's data in a set's, to change.
fn song_mut<'a>(set: &'a mut Data, song: &str) -> Option<&'a mut Data> {
    match entry_mut(set, Section::SONGS)? {
        Data::Map(songs) => songs
            .iter_mut()
            .find(|(name, _)| name.as_str() == Some(song))
            .map(|(_, held)| held),
        _ => None,
    }
}

// Arrange's edits of a song's scenes, tracks and clips.

/// A set's data with a new song of no tracks and no scenes added after the others, at a tempo.
pub fn added_song(set: &Data, name: &str, tempo: i64) -> Data {
    let mut set = set.clone();
    let song = Data::map_of(vec![
        (SongSetting::TEMPO, Data::whole(tempo)),
        (Section::TRACKS, Data::Map(Vec::new())),
        (Section::SCENES, Data::List(Vec::new())),
    ]);
    let mut songs = match set.get(Section::SONGS) {
        Some(Data::Map(pairs)) => pairs.clone(),
        _ => Vec::new(),
    };
    songs.push((Data::text(name), song));
    set.set(Section::SONGS, Data::Map(songs));
    set
}

/// A track to add to a song: its name, its place among the tracks in the file's order (the end where None), and its kind.
pub struct NewTrack<'n> {
    pub name: &'n str,
    pub place: Option<usize>,
    pub kind: TrackKind,
}

/// The settings that mark a track or a pattern as its kind.
fn kind_settings(kind: TrackKind) -> Vec<(Data, Data)> {
    let on = |name: &str| vec![(Data::text(name), Data::Bool(true))];
    match kind {
        TrackKind::Normal => Vec::new(),
        TrackKind::Drum => on(TrackSetting::DRUM),
        TrackKind::Kit => on(TrackSetting::KIT),
    }
}

/// A set's data with a new track of no clips added to a song, holding an instrument where one is given.
pub fn added_track(
    set: &Data,
    song: &str,
    track: &NewTrack<'_>,
    instrument: Option<&Data>,
) -> Data {
    let mut set = set.clone();
    let Some(held) = song_mut(&mut set, song) else {
        return set;
    };
    if held.get(Section::TRACKS).is_none() {
        held.set(Section::TRACKS, Data::Map(Vec::new()));
    }
    let Some(Data::Map(tracks)) = entry_mut(held, Section::TRACKS) else {
        return set;
    };
    let at = track.place.unwrap_or(tracks.len()).min(tracks.len());
    let mut settings = kind_settings(track.kind);
    if let Some(instrument) = instrument {
        settings.push((Data::text(TrackSetting::INSTRUMENT), instrument.clone()));
    }
    tracks.insert(at, (Data::text(track.name), Data::Map(settings)));
    set
}

/// A blank pattern's data: its steps, its group, and its kind, or a pattern written for a scale of a number of notes.
pub fn blank_pattern(
    steps: i64,
    group: Option<&str>,
    kind: TrackKind,
    scale_length: Option<i64>,
) -> Data {
    let mut pairs = vec![(Data::text(PatternSetting::STEPS), Data::whole(steps))];
    if let Some(group) = group {
        pairs.push((Data::text(PatternSetting::GROUP), Data::text(group)));
    }
    pairs.extend(kind_settings(kind));
    if let Some(length) = scale_length.filter(|_| !kind.is_drum()) {
        pairs.push((
            Data::text(PatternSetting::SCALE_LENGTH),
            Data::whole(length),
        ));
    }
    Data::Map(pairs)
}
