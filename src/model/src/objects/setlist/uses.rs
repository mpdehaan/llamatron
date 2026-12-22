// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds what uses an item of the set, and describes it.

use std::collections::{BTreeSet, HashMap};

use llamatron_core::editing::described::HasSettings as _;
use llamatron_strings::text::fill;
use llamatron_strings::{messages, named};

use super::Setlist;
use crate::file::constants::file_format::SetSectionWords;
use crate::objects::clip::{self, ClipSlot};
use crate::objects::groove::choice::GrooveChoice;
use crate::objects::ids::TrackId;
use crate::objects::rename::step_kind;
use crate::objects::scene::{self, Scene};
use crate::objects::song::{self, Song};
use crate::objects::track::{self, Track};

/// Whether a section's items are generators.
fn is_generator_section(section: &str) -> bool {
    step_kind(section).is_some()
}

/// Whether a song names an item of a section: the scale it plays in, or the groove it plays with.
fn song_mentions(song: &Song, section: &str, name: &str) -> bool {
    match section {
        SetSectionWords::SCALES => song.own(&song::SCALE).as_deref() == Some(name),
        SetSectionWords::GROOVES => song.get(&song::GROOVE) == name,
        _ => false,
    }
}

/// Whether a scene names an item of a section: a scale or a groove by its own settings, or a generator it runs.
fn scene_mentions(scene: &Scene, section: &str, name: &str) -> bool {
    match section {
        SetSectionWords::SCALES => scene.own(&scene::SCALE).as_deref() == Some(name),
        SetSectionWords::GROOVES => {
            scene.own(&scene::GROOVE) == Some(GrooveChoice::Named(name.to_string()))
        }
        _ => {
            is_generator_section(section)
                && scene.get(&scene::GENERATORS).iter().any(|each| each == name)
        }
    }
}

/// Whether a track names an item of a section: a groove by its own setting, or a generator it runs.
fn track_mentions(track: &Track, section: &str, name: &str) -> bool {
    match section {
        SetSectionWords::GROOVES => {
            track.own(&track::GROOVE) == Some(GrooveChoice::Named(name.to_string()))
        }
        _ => {
            is_generator_section(section)
                && track.get(&track::GENERATORS).iter().any(|each| each == name)
        }
    }
}

/// Whether a clip names an item of a section: a pattern it plays or morphs into, a track it grabs, the scale it plays
/// in, or a generator it runs.
fn clip_mentions(clip: &ClipSlot, section: &str, name: &str) -> bool {
    match section {
        SetSectionWords::PATTERNS => clip.plays_pattern(name),
        SetSectionWords::SCALES => clip.own(&clip::SCALE).as_deref() == Some(name),
        _ => {
            is_generator_section(section)
                && clip.get(&clip::GENERATORS).iter().any(|each| each == name)
        }
    }
}

/// A song's scene, by its index, as a list of scenes says it: its number and its name.
pub fn scene_label(song: &Song, index: usize) -> String {
    let name = song.scene_own_name(index);
    let fills = [(fill::NUMBER, (index + 1).into()), (fill::NAME, name.as_str().into())];
    named(messages::MSG_USE_SCENE, &fills)
}

fn songs_naming(setlist: &Setlist, section: &str, name: &str) -> Vec<String> {
    setlist
        .song_names()
        .into_iter()
        .filter(|song| setlist.song(song).is_some_and(|song| song_mentions(song, section, name)))
        .map(str::to_string)
        .collect()
}

/// The scenes that name an item of a section, each as its song's name and its label.
fn scenes_naming(setlist: &Setlist, section: &str, name: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for song_name in setlist.song_names() {
        let Some(song) = setlist.song(song_name) else {
            continue;
        };
        for (index, scene) in song.scenes().iter().enumerate() {
            if scene_mentions(scene, section, name) {
                found.push((song_name.to_string(), scene_label(song, index)));
            }
        }
    }
    found
}

fn tracks_naming(setlist: &Setlist, section: &str, name: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for song_name in setlist.song_names() {
        let Some(song) = setlist.song(song_name) else {
            continue;
        };
        for track in song.tracks() {
            if track_mentions(track, section, name) {
                found.push((song_name.to_string(), track.name()));
            }
        }
    }
    found
}

pub fn tracks_naming_in(scene: &Scene, section: &str, name: &str) -> Vec<TrackId> {
    let mut tracks = Vec::new();
    for (track, clip) in scene.clip_slots() {
        if clip_mentions(clip, section, name) {
            tracks.push(*track);
        }
    }
    tracks
}

/// The clips that name an item of a section, each as its song's name, its scene's index and its track.
pub(crate) fn clip_slots_naming(
    setlist: &Setlist,
    section: &str,
    name: &str,
) -> Vec<(String, usize, TrackId)> {
    let mut found = Vec::new();
    for song_name in setlist.song_names() {
        let Some(song) = setlist.song(song_name) else {
            continue;
        };
        for (index, scene) in song.scenes().iter().enumerate() {
            for track in tracks_naming_in(scene, section, name) {
                found.push((song_name.to_string(), index, track));
            }
        }
    }
    found
}

/// What uses an item of a section, a sentence for each song, scene, track and clip.
pub fn uses_of(setlist: &Setlist, section: &str, name: &str) -> Vec<String> {
    let mut uses = Vec::new();
    for song in songs_naming(setlist, section, name) {
        uses.push(named(messages::MSG_USE_SONG, &[(fill::NAME, song.as_str().into())]));
    }
    for (song, scene) in scenes_naming(setlist, section, name) {
        uses.push(named(
            messages::MSG_USE_SONG_SCENE,
            &[(fill::SONG, song.as_str().into()), (fill::SCENE, scene.as_str().into())],
        ));
    }
    for (song, track) in tracks_naming(setlist, section, name) {
        uses.push(named(
            messages::MSG_USE_SONG_TRACK,
            &[(fill::SONG, song.as_str().into()), (fill::TRACK, track.as_str().into())],
        ));
    }
    for (song, index, track) in clip_slots_naming(setlist, section, name) {
        let Some(named_in) = setlist.song(&song) else { continue };
        let (scene, track) = (scene_label(named_in, index), named_in.track_name(track));
        uses.push(named(
            messages::MSG_USE_SONG_SCENE_TRACK,
            &[
                (fill::SONG, song.as_str().into()),
                (fill::SCENE, scene.as_str().into()),
                (fill::TRACK, track.as_str().into()),
            ],
        ));
    }
    uses
}

/// What uses an item of a section, counted by songs, scenes, tracks and clips, such as "2 tracks and 3 clips"; empty
/// where nothing uses it.
pub fn uses_counted(setlist: &Setlist, section: &str, name: &str) -> String {
    let counts = [
        (songs_naming(setlist, section, name).len(), messages::MSG_SONGS_COUNTED),
        (scenes_naming(setlist, section, name).len(), messages::MSG_SCENES_COUNTED),
        (tracks_naming(setlist, section, name).len(), messages::MSG_TRACKS_COUNTED),
        (clip_slots_naming(setlist, section, name).len(), messages::MSG_CLIPS_COUNTED),
    ];
    let used = counts.iter().filter(|(count, _)| *count > 0);
    let parts: Vec<String> = used.map(|(count, words)| counted(*count, words)).collect();
    join_in_sentence(&parts)
}

/// How many clips play each pattern or morph into it, counted in one walk of the set: the count of a pattern's uses
/// `uses_of` gives, without writing a sentence for each.
pub fn pattern_use_counts(setlist: &Setlist) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    let songs = setlist.song_names().into_iter().filter_map(|name| setlist.song(name));
    for scene in songs.flat_map(Song::scenes) {
        for (_, clip) in scene.clip_slots() {
            let patterns = clip.get(&clip::PATTERNS);
            let morph = clip.own(&clip::MORPH_TO);
            let played: BTreeSet<&str> =
                patterns.iter().map(String::as_str).chain(morph.as_deref()).collect();
            for pattern in played {
                *counts.entry(pattern.to_string()).or_default() += 1;
            }
        }
    }
    counts
}

/// How many clips of every song play any of some patterns or morph into one, each clip counted once.
pub fn clips_playing(setlist: &Setlist, patterns: &[String]) -> usize {
    let songs = setlist.song_names().into_iter().filter_map(|name| setlist.song(name));
    let clips = songs.flat_map(Song::scenes).flat_map(|scene| scene.clip_slots().iter());
    clips.filter(|(_, clip)| patterns.iter().any(|pattern| clip.plays_pattern(pattern))).count()
}

pub fn counted(count: usize, words: &[&str]) -> String {
    named(if count == 1 { words[0] } else { words[1] }, &[(fill::COUNT, count.into())])
}

fn join_in_sentence(parts: &[String]) -> String {
    if parts.len() <= 1 {
        return parts.join(messages::MSG_LIST_JOIN);
    }
    format!(
        "{}{}{}",
        parts[..parts.len() - 1].join(messages::MSG_LIST_JOIN),
        messages::MSG_LIST_LAST_JOIN,
        parts[parts.len() - 1]
    )
}
