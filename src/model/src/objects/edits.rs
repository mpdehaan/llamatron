// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Renaming, copying, removing, moving and sorting the named items of a set's sections, worked on the set's data as its
//! objects hold it: a rename follows every setting that names
//! the item, so that nothing is left naming a name that has gone.

use llamatron_names::file_format::{
    ClipSlotSetting, FileLayout, PatternSetting, Section, SongSetting, TrackSetting,
};

use crate::file::data::Data;
use crate::objects::naming::copy_name;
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

/// The scenes of a song in a set's data, to change.
fn scenes_mut<'a>(set: &'a mut Data, song: &str) -> Option<&'a mut Vec<Data>> {
    match entry_mut(song_mut(set, song)?, Section::SCENES)? {
        Data::List(scenes) => Some(scenes),
        _ => None,
    }
}

/// The clips of a scene of a song, by track, to change; a scene without any is given an empty map of them.
fn clips_mut<'a>(set: &'a mut Data, song: &str, index: usize) -> Option<&'a mut Vec<(Data, Data)>> {
    let scene = scenes_mut(set, song)?.get_mut(index)?;
    if scene.get(Section::TRACKS).is_none() {
        scene.set(Section::TRACKS, Data::Map(Vec::new()));
    }
    match entry_mut(scene, Section::TRACKS)? {
        Data::Map(clips) => Some(clips),
        _ => None,
    }
}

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

/// A set's data with a new scene of no clips put at a place in a song, under a name.
pub fn added_scene(set: &Data, song: &str, index: usize, name: &str) -> Data {
    let mut set = set.clone();
    if let Some(scenes) = scenes_mut(&mut set, song) {
        let scene = Data::Map(vec![
            (Data::text(FileLayout::NAME), Data::text(name)),
            (Data::text(Section::TRACKS), Data::Map(Vec::new())),
        ]);
        scenes.insert(index.min(scenes.len()), scene);
    }
    set
}

/// A set's data with a copy of a scene of a song, its clips with it, put right after it under a new name.
pub fn copied_scene(set: &Data, song: &str, index: usize, name: &str) -> Data {
    let mut set = set.clone();
    if let Some(scenes) = scenes_mut(&mut set, song) {
        if let Some(mut scene) = scenes.get(index).cloned() {
            scene.set(FileLayout::NAME, Data::text(name));
            scenes.insert(index + 1, scene);
        }
    }
    set
}

/// A set's data with a scene of a song taken out, with its clips.
pub fn removed_scene(set: &Data, song: &str, index: usize) -> Data {
    let mut set = set.clone();
    if let Some(scenes) = scenes_mut(&mut set, song) {
        if index < scenes.len() {
            scenes.remove(index);
        }
    }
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

/// Where a clip stands: the song, the place of its scene among the song's scenes, and its track.
pub struct ClipSpot<'s> {
    pub song: &'s str,
    pub index: usize,
    pub track: &'s str,
}

/// A set's data with a clip put on a track in a scene of a song, in place of any there, a new one after the scene's others.
pub fn put_clip(set: &Data, spot: &ClipSpot<'_>, clip: &Data) -> Data {
    let mut set = set.clone();
    if let Some(clips) = clips_mut(&mut set, spot.song, spot.index) {
        match clips
            .iter_mut()
            .find(|(each, _)| each.as_str() == Some(spot.track))
        {
            Some((_, held)) => *held = clip.clone(),
            None => clips.push((Data::text(spot.track), clip.clone())),
        }
    }
    set
}

/// A new clip's data, playing a pattern once.
pub fn new_clip(pattern: &str) -> Data {
    Data::Map(vec![(
        Data::text(ClipSlotSetting::PATTERN),
        Data::text(pattern),
    )])
}

/// A set's data with the clip on a track in a scene of a song taken out.
pub fn removed_clip(set: &Data, song: &str, index: usize, track: &str) -> Data {
    let mut set = set.clone();
    if let Some(clips) = clips_mut(&mut set, song, index) {
        clips.retain(|(each, _)| each.as_str() != Some(track));
    }
    set
}

/// A clip's data playing other patterns in place of its own, each name its new one, as written: one pattern or several.
pub fn clip_playing(clip: &Data, renamed: &dyn Fn(&str) -> String) -> Data {
    let mut clip = clip.clone();
    if let Some(Data::Text(name)) = clip.get(ClipSlotSetting::PATTERN).cloned() {
        clip.set(ClipSlotSetting::PATTERN, Data::text(&renamed(&name)));
    }
    if let Some(Data::List(names)) = clip.get(Section::PATTERNS).cloned() {
        let names = names
            .iter()
            .map(|name| {
                name.as_str()
                    .map_or(name.clone(), |name| Data::text(&renamed(name)))
            })
            .collect();
        clip.set(Section::PATTERNS, Data::List(names));
    }
    clip
}

/// The names of the patterns a clip's data plays, in order.
pub fn clip_patterns(clip: &Data) -> Vec<String> {
    if let Some(name) = clip.get(ClipSlotSetting::PATTERN).and_then(Data::as_str) {
        return vec![name.to_string()];
    }
    clip.get(Section::PATTERNS)
        .and_then(Data::as_list)
        .map_or(Vec::new(), |names| {
            names
                .iter()
                .filter_map(|name| name.as_str().map(str::to_string))
                .collect()
        })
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

/// The fracturing of a song's patterns as it goes: every pattern name taken, the patterns a clip has played so far, and
/// each copy made, by the pattern it copies.
struct Fracturing {
    taken: Vec<String>,
    seen: Vec<String>,
    copies: Vec<(String, String)>,
}

impl Fracturing {
    /// A clip given patterns of its own: each it names that an earlier clip played becomes a copy, a pattern named twice
    /// in its own list staying one.
    fn give_own_patterns(&mut self, clip: &mut Data) {
        let mut own: Vec<(String, String)> = Vec::new();
        for name in clip_patterns(clip) {
            if own.iter().any(|(old, _)| *old == name) {
                continue;
            }
            let new = self.own_name(&name);
            own.push((name, new));
        }
        self.seen.extend(own.iter().map(|(_, new)| new.clone()));
        let renamed = |name: &str| {
            own.iter()
                .find(|(old, _)| old == name)
                .map_or(name.to_string(), |(_, new)| new.clone())
        };
        *clip = clip_playing(clip, &renamed);
    }

    /// The pattern a clip plays for one it names: the pattern itself the first time it is played, else a new copy.
    fn own_name(&mut self, name: &str) -> String {
        if !self.seen.iter().any(|each| each == name) {
            return name.to_string();
        }
        let new = copy_name(name, &self.taken);
        self.taken.push(new.clone());
        self.copies.push((name.to_string(), new.clone()));
        new
    }
}

/// The names of a mapping's keys, in order.
fn key_names(pairs: &[(Data, Data)]) -> Vec<String> {
    pairs
        .iter()
        .filter_map(|(name, _)| name.as_str().map(str::to_string))
        .collect()
}

/// A set's data with every clip of a song given a pattern of its own, and the names of the copies made: the first clip to
/// play a pattern, reading the scenes from the top and each scene's tracks from the left, keeps it, and every later clip
/// that plays it plays a copy, named as a duplicate is and kept in the pattern's group. A pattern a clip names twice in its
/// own list stays one pattern there.
pub fn fractured(set: &Data, song: &str) -> (Data, Vec<String>) {
    let mut set = set.clone();
    let taken = set
        .get(Section::PATTERNS)
        .and_then(Data::as_map)
        .map(key_names)
        .unwrap_or_default();
    let tracks: Vec<String> = song_mut(&mut set, song)
        .and_then(|held| {
            held.get(Section::TRACKS)
                .and_then(Data::as_map)
                .map(key_names)
        })
        .unwrap_or_default();
    let scene_count = scenes_mut(&mut set, song).map_or(0, |scenes| scenes.len());
    let mut fracturing = Fracturing {
        taken,
        seen: Vec::new(),
        copies: Vec::new(),
    };
    for index in 0..scene_count {
        for track in &tracks {
            let Some(clips) = clips_mut(&mut set, song, index) else {
                continue;
            };
            let found = clips
                .iter_mut()
                .find(|(each, _)| each.as_str() == Some(track.as_str()));
            if let Some((_, clip)) = found {
                fracturing.give_own_patterns(clip);
            }
        }
    }
    let copies = fracturing.copies;
    if let Some(Data::Map(patterns)) = entry_mut(&mut set, Section::PATTERNS) {
        for (old, new) in &copies {
            copy_pattern(patterns, old, new);
        }
    }
    (set, copies.into_iter().map(|(_, new)| new).collect())
}

/// A set's patterns with a copy of one added under a new name.
fn copy_pattern(patterns: &mut Vec<(Data, Data)>, old: &str, new: &str) {
    let found = patterns.iter().find(|(each, _)| each.as_str() == Some(old));
    if let Some((_, pattern)) = found.cloned() {
        patterns.push((Data::text(new), pattern));
    }
}
