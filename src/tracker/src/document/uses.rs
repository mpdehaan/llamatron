// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds what uses an item of the set, and describes it.

use llamatron_model::file::data::Data;
use llamatron_model::objects::setlist::{Item, Setlist};
use llamatron_model::objects::song::{ClipSlot, Scene, Song, Track};
use llamatron_model::schema::tables::defaults;
use llamatron_model::schema::tables::generator_registry::GENERATOR_REGISTRY;
use llamatron_names::file_format::{
    ClipSlotSetting, SceneSetting, Section, SongSetting, TrackSetting,
};
use llamatron_names::fill;
use llamatron_strings::{messages, named, names};

const SONG_REFERENCES: &[(&str, &[&str])] = &[
    (Section::SCALES, &[SongSetting::SCALE]),
    (Section::GROOVES, &[SongSetting::GROOVE]),
    (Section::INSTRUMENTS, &[SongSetting::PREVIEW_INSTRUMENT]),
];
const SCENE_REFERENCES: &[(&str, &[&str])] = &[
    (Section::SCALES, &[SceneSetting::SCALE]),
    (Section::GROOVES, &[SceneSetting::GROOVE]),
];
const TRACK_REFERENCES: &[(&str, &[&str])] = &[
    (Section::GROOVES, &[TrackSetting::GROOVE]),
    (Section::INSTRUMENTS, &[TrackSetting::INSTRUMENT]),
];
const CLIP_REFERENCES: &[(&str, &[&str])] = &[
    (
        Section::PATTERNS,
        &[ClipSlotSetting::PATTERNS, ClipSlotSetting::MORPH_TO],
    ),
    (Section::TRACKS, &[ClipSlotSetting::GRAB_TRACK]),
    (Section::SCALES, &[ClipSlotSetting::SCALE]),
];

fn is_generator_section(section: &str) -> bool {
    section == Section::CHAINS
        || GENERATOR_REGISTRY
            .iter()
            .any(|entry| entry.section == section)
}

fn mentions(value: Option<&Data>, name: &str) -> bool {
    match value {
        Some(Data::List(items)) => items.iter().any(|item| item.as_str() == Some(name)),
        Some(Data::Text(text)) => text == name,
        _ => false,
    }
}

struct ReferenceSource<'a> {
    get: &'a dyn Fn(&str) -> Option<Data>,
    references: &'a [(&'a str, &'a [&'a str])],
    chains: Option<&'a str>,
}

impl ReferenceSource<'_> {
    fn setting_mentions(&self, setting: &str, name: &str) -> bool {
        mentions((self.get)(setting).as_ref(), name)
    }

    fn mentions_item(&self, section: &str, name: &str) -> bool {
        for (found, settings) in self.references {
            if *found != section {
                continue;
            }
            if settings
                .iter()
                .any(|setting| self.setting_mentions(setting, name))
            {
                return true;
            }
        }
        let is_generator = is_generator_section(section);
        is_generator
            && self
                .chains
                .is_some_and(|setting| self.setting_mentions(setting, name))
    }
}

fn song_mentions(song: &Song, section: &str, name: &str) -> bool {
    if section == Section::GROOVES {
        let groove = song
            .stored_value(SongSetting::GROOVE)
            .and_then(Data::as_str)
            .unwrap_or(defaults::DEFAULT_GROOVE);
        return groove == name;
    }
    let song = ReferenceSource {
        get: &|setting| song.stored_value(setting).cloned(),
        references: SONG_REFERENCES,
        chains: None,
    };
    song.mentions_item(section, name)
}

fn scene_mentions(scene: &Scene, section: &str, name: &str) -> bool {
    let scene = ReferenceSource {
        get: &|setting| scene.stored_value(setting).cloned(),
        references: SCENE_REFERENCES,
        chains: Some(SceneSetting::CHAINS),
    };
    scene.mentions_item(section, name)
}

fn track_mentions(track: &Track, section: &str, name: &str) -> bool {
    let track = ReferenceSource {
        get: &|setting| track.stored_value(setting).cloned(),
        references: TRACK_REFERENCES,
        chains: Some(TrackSetting::CHAINS),
    };
    track.mentions_item(section, name)
}

fn clip_mentions(clip: &ClipSlot, section: &str, name: &str) -> bool {
    let get = |setting: &str| {
        if setting == ClipSlotSetting::PATTERNS {
            return Some(Data::List(
                clip.pattern_names().into_iter().map(Data::Text).collect(),
            ));
        }
        clip.stored_value(setting).cloned()
    };
    let clip = ReferenceSource {
        get: &get,
        references: CLIP_REFERENCES,
        chains: Some(ClipSlotSetting::CHAINS),
    };
    clip.mentions_item(section, name)
}

pub fn scene_label(number: usize, scene: &Scene) -> String {
    let scene_name = scene
        .name()
        .unwrap_or_else(|| names::MSG_DOCUMENT_UNNAMED_SCENE.to_string());
    named(
        messages::MSG_USE_SCENE,
        &[
            (fill::NUMBER, number.into()),
            (fill::NAME, scene_name.as_str().into()),
        ],
    )
}

pub fn songs_naming(setlist: &Setlist, section: &str, name: &str) -> Vec<String> {
    setlist
        .song_names()
        .into_iter()
        .filter(|song| {
            setlist
                .song(song)
                .is_some_and(|song| song_mentions(song, section, name))
        })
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

fn tracks_naming_in(scene: &Scene, section: &str, name: &str) -> Vec<String> {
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
    let Some(entry) = GENERATOR_REGISTRY
        .iter()
        .find(|entry| entry.section == section)
    else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for (chain_name, item) in setlist.items(Section::CHAINS) {
        if let Item::Chain(chain) = item {
            if chain
                .steps()
                .iter()
                .any(|(kind, step)| kind == entry.name && step == name)
            {
                found.push(chain_name.clone());
            }
        }
    }
    found
}

pub fn uses_of(setlist: &Setlist, section: &str, name: &str) -> Vec<String> {
    let mut uses = Vec::new();
    for song in songs_naming(setlist, section, name) {
        uses.push(named(
            messages::MSG_USE_SONG,
            &[(fill::NAME, song.as_str().into())],
        ));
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
            &[
                (fill::SONG, song.as_str().into()),
                (fill::TRACK, track.as_str().into()),
            ],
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
        uses.push(named(
            messages::MSG_USE_CHAIN,
            &[(fill::NAME, chain.as_str().into())],
        ));
    }
    uses
}

pub fn counted(count: usize, words: &[&str]) -> String {
    named(
        if count == 1 { words[0] } else { words[1] },
        &[(fill::COUNT, count.into())],
    )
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
