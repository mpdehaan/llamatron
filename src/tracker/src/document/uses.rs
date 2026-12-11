// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds what uses an item of the set, and describes it.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::clip::{self, ClipSlot};
use llamatron_model::objects::groove_choice::GrooveChoice;
use llamatron_model::objects::scene;
use llamatron_model::objects::scene::Scene;
use llamatron_model::objects::setlist::{Item, Setlist};
use llamatron_model::objects::song::{self, Song};
use llamatron_model::objects::track::{self, Track};
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_strings::{messages, names};

use crate::prelude::*;

fn is_generator_section(section: &str) -> bool {
    section == SetSectionWords::CHAINS
        || GENERATOR_REGISTRY.iter().any(|entry| entry.section == section)
}

/// Whether a song names an item of a section: the scale it plays in, or the groove it plays with.
fn song_mentions(song: &Song, section: &str, name: &str) -> bool {
    match section {
        SetSectionWords::SCALES => song.own(&song::SCALE).as_deref() == Some(name),
        SetSectionWords::GROOVES => song.get(&song::GROOVE) == name,
        _ => false,
    }
}

/// Whether a scene names an item of a section: a scale or a groove by its own settings, a chain or a generator in its
/// chains.
fn scene_mentions(scene: &Scene, section: &str, name: &str) -> bool {
    match section {
        SetSectionWords::SCALES => scene.own(&scene::SCALE).as_deref() == Some(name),
        SetSectionWords::GROOVES => {
            scene.own(&scene::GROOVE) == Some(GrooveChoice::Named(name.to_string()))
        }
        _ => {
            is_generator_section(section)
                && scene.get(&scene::CHAINS).iter().any(|chain| chain == name)
        }
    }
}

/// Whether a track names an item of a section: a groove by its own setting, a chain or a generator in its chains.
fn track_mentions(track: &Track, section: &str, name: &str) -> bool {
    match section {
        SetSectionWords::GROOVES => {
            track.own(&track::GROOVE) == Some(GrooveChoice::Named(name.to_string()))
        }
        _ => {
            is_generator_section(section)
                && track.get(&track::CHAINS).iter().any(|chain| chain == name)
        }
    }
}

/// Whether a clip names an item of a section: a pattern it plays or morphs into, a track it grabs, the scale it plays
/// in, a chain or a generator in its chains.
fn clip_mentions(clip: &ClipSlot, section: &str, name: &str) -> bool {
    match section {
        SetSectionWords::PATTERNS => clip.plays_pattern(name),
        SetSectionWords::TRACKS => clip.own(&clip::GRAB_TRACK).as_deref() == Some(name),
        SetSectionWords::SCALES => clip.own(&clip::SCALE).as_deref() == Some(name),
        _ => {
            is_generator_section(section) && clip.get(&clip::CHAINS).iter().any(|each| each == name)
        }
    }
}

pub fn scene_label(number: usize, scene: &Scene) -> String {
    let scene_name =
        scene.own(&scene::NAME).unwrap_or_else(|| names::MSG_DOCUMENT_UNNAMED_SCENE.to_string());
    named(
        messages::MSG_USE_SCENE,
        &[(fill::NUMBER, number.into()), (fill::NAME, scene_name.as_str().into())],
    )
}

pub fn songs_naming(setlist: &Setlist, section: &str, name: &str) -> Vec<String> {
    setlist
        .song_names()
        .into_iter()
        .filter(|song| setlist.song(song).is_some_and(|song| song_mentions(song, section, name)))
        .map(str::to_string)
        .collect()
}

pub fn scenes_naming<'a>(
    setlist: &'a Setlist,
    section: &str,
    name: &str,
) -> Vec<(String, usize, &'a Scene)> {
    let mut found = Vec::new();
    for song_name in setlist.song_names() {
        let Some(song) = setlist.song(song_name) else {
            continue;
        };
        for (index, scene) in song.scenes().iter().enumerate() {
            if scene_mentions(scene, section, name) {
                found.push((song_name.to_string(), index + 1, scene));
            }
        }
    }
    found
}

pub fn tracks_naming(setlist: &Setlist, section: &str, name: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for song_name in setlist.song_names() {
        let Some(song) = setlist.song(song_name) else {
            continue;
        };
        for (track_name, track) in song.tracks() {
            if track_mentions(track, section, name) {
                found.push((song_name.to_string(), track_name.clone()));
            }
        }
    }
    found
}

pub(crate) fn tracks_naming_in(scene: &Scene, section: &str, name: &str) -> Vec<String> {
    let mut tracks = Vec::new();
    for (track, clip) in scene.clip_slots() {
        if clip_mentions(clip, section, name) {
            tracks.push(track.clone());
        }
    }
    tracks
}

pub fn clip_slots_naming<'a>(
    setlist: &'a Setlist,
    section: &str,
    name: &str,
) -> Vec<(String, usize, &'a Scene, String)> {
    let mut found = Vec::new();
    for song_name in setlist.song_names() {
        let Some(song) = setlist.song(song_name) else {
            continue;
        };
        for (index, scene) in song.scenes().iter().enumerate() {
            for track in tracks_naming_in(scene, section, name) {
                found.push((song_name.to_string(), index + 1, scene, track));
            }
        }
    }
    found
}

pub fn chains_naming(setlist: &Setlist, section: &str, name: &str) -> Vec<String> {
    let Some(entry) = GENERATOR_REGISTRY.iter().find(|entry| entry.section == section) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for (chain_name, item) in setlist.items(SetSectionWords::CHAINS) {
        if let Item::Chain(chain) = item {
            if chain.steps().iter().any(|(kind, step)| kind == entry.name && step == name) {
                found.push(chain_name.clone());
            }
        }
    }
    found
}

pub fn uses_of(setlist: &Setlist, section: &str, name: &str) -> Vec<String> {
    let mut uses = Vec::new();
    for song in songs_naming(setlist, section, name) {
        uses.push(named(messages::MSG_USE_SONG, &[(fill::NAME, song.as_str().into())]));
    }
    for (song, number, scene) in scenes_naming(setlist, section, name) {
        uses.push(named(
            messages::MSG_USE_SONG_SCENE,
            &[
                (fill::SONG, song.as_str().into()),
                (fill::SCENE, scene_label(number, scene).as_str().into()),
            ],
        ));
    }
    for (song, track) in tracks_naming(setlist, section, name) {
        uses.push(named(
            messages::MSG_USE_SONG_TRACK,
            &[(fill::SONG, song.as_str().into()), (fill::TRACK, track.as_str().into())],
        ));
    }
    for (song, number, scene, track) in clip_slots_naming(setlist, section, name) {
        let scene = scene_label(number, scene);
        uses.push(named(
            messages::MSG_USE_SONG_SCENE_TRACK,
            &[
                (fill::SONG, song.as_str().into()),
                (fill::SCENE, scene.as_str().into()),
                (fill::TRACK, track.as_str().into()),
            ],
        ));
    }
    for chain in chains_naming(setlist, section, name) {
        uses.push(named(messages::MSG_USE_CHAIN, &[(fill::NAME, chain.as_str().into())]));
    }
    uses
}

pub fn counted(count: usize, words: &[&str]) -> String {
    named(if count == 1 { words[0] } else { words[1] }, &[(fill::COUNT, count.into())])
}

pub fn join_in_sentence(parts: &[String]) -> String {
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
