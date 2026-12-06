// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Renaming, copying, removing, moving and sorting the named items of a set's sections, worked on the set's data as its
//! objects hold it: a rename follows every setting that names
//! the item, so that nothing is left naming a name that has gone.

use llamatron_names::file_format::{
    ClipSlotSetting, FileLayout, InstrumentKind, InstrumentSetting, PatternSetting, SceneSetting,
    Section, SetlistSetting, SongSetting, TrackSetting,
};
use llamatron_names::{generator_names, spec};

use crate::file::data::Data;
use crate::objects::naming::{copy_name, name_order};
use crate::objects::track_kind::TrackKind;
use crate::schema::tables::generator_registry::GENERATOR_REGISTRY;

/// Each kind of object's settings that name an item of a section, by the section; the settings that list generators are
/// the generators' own, below.
const SONG_REFERENCES: [(&str, &str); 3] = [
    (Section::TRACKS, SongSetting::PREVIEW_INSTRUMENT),
    (Section::SCALES, SongSetting::SCALE),
    (Section::GROOVES, SongSetting::GROOVE),
];
const TRACK_REFERENCES: [(&str, &str); 1] = [(Section::GROOVES, TrackSetting::GROOVE)];
const INSTRUMENT_REFERENCES: [(&str, &str); 1] = [(Section::TRACKS, InstrumentSetting::TRACK)];
const SCENE_REFERENCES: [(&str, &str); 2] = [
    (Section::SCALES, SceneSetting::SCALE),
    (Section::GROOVES, SceneSetting::GROOVE),
];
const CLIP_REFERENCES: [(&str, &str); 5] = [
    (Section::PATTERNS, ClipSlotSetting::PATTERN),
    (Section::PATTERNS, ClipSlotSetting::PATTERNS),
    (Section::PATTERNS, ClipSlotSetting::MORPH_TO),
    (Section::TRACKS, ClipSlotSetting::GRAB_TRACK),
    (Section::SCALES, ClipSlotSetting::SCALE),
];
/// The settings of the generators that name a track, by the generator's kind.
const TRACK_NAMING_SETTINGS: [(&str, &[&str]); 4] = [
    (
        generator_names::ACCOMPANIMENT,
        &[generator_names::CHORDS_FROM],
    ),
    (generator_names::CHORDS, &[generator_names::CHORDS_FROM]),
    (generator_names::HOCKET, &[spec::SOURCE]),
    (
        generator_names::MUSICIAN,
        &[generator_names::CHORDS_FROM, generator_names::TUNE_FROM],
    ),
];

/// A rename followed through a set: the section of the item renamed, and its old and new names.
struct Rename<'r> {
    section: &'r str,
    old: &'r str,
    new: &'r str,
}

/// Whether a section's items are generators or chains, which lists of generators name.
fn is_generator_section(section: &str) -> bool {
    section == Section::CHAINS
        || GENERATOR_REGISTRY
            .iter()
            .any(|entry| entry.section == section)
}

/// The kind a chain's step names a section's item by: the generator kind's name, or chain.
fn step_kind(section: &str) -> Option<&'static str> {
    if section == Section::CHAINS {
        return Some(FileLayout::CHAIN);
    }
    GENERATOR_REGISTRY
        .iter()
        .find(|entry| entry.section == section)
        .map(|entry| entry.name)
}

/// A set's data with an item of one of its own sections renamed, keeping its place, and everything that named it following.
pub fn renamed_in_set(set: &Data, section: &str, old: &str, new: &str) -> Data {
    let mut set = set.clone();
    if let Some(items) = entry_mut(&mut set, section) {
        rename_key(items, old, new);
    }
    let rename = Rename { section, old, new };
    if let Some(kind) = step_kind(section) {
        rename_steps(&mut set, kind, &rename);
    }
    for song in values_mut(&mut set, Section::SONGS) {
        rename_in_song(song, &rename);
    }
    set
}

/// Follow the rename of a generator or a chain, named by a kind, through the Generators page's order and every chain's
/// steps.
fn rename_steps(set: &mut Data, kind: &str, rename: &Rename<'_>) {
    for step in items_mut(set, SetlistSetting::GENERATOR_ORDER) {
        rename_step(step, kind, rename.old, rename.new);
    }
    for chain in values_mut(set, Section::CHAINS) {
        for step in chain_steps_mut(chain).into_iter().flatten() {
            rename_step(step, kind, rename.old, rename.new);
        }
    }
}

/// A set's data with a track of one of its songs renamed: its clips in every scene keep their places under the new name,
/// every grab from it follows, and so does every generator of the set that names it.
pub fn renamed_track(set: &Data, song: &str, old: &str, new: &str) -> Data {
    let mut set = set.clone();
    if let Some(held) = song_mut(&mut set, song) {
        rename_track_in_song(held, old, new);
    }
    for (kind, settings) in TRACK_NAMING_SETTINGS {
        let Some(section) = GENERATOR_REGISTRY
            .iter()
            .find(|entry| entry.name == kind)
            .map(|entry| entry.section)
        else {
            continue;
        };
        for generator in values_mut(&mut set, section) {
            for setting in settings {
                rename_value(generator, setting, old, new);
            }
        }
    }
    set
}

/// Follow a rename through a song: its own settings, its tracks', its scenes' and their clips'.
fn rename_in_song(song: &mut Data, rename: &Rename<'_>) {
    rename_references(song, &SONG_REFERENCES, rename);
    for track in values_mut(song, Section::TRACKS) {
        rename_references(track, &TRACK_REFERENCES, rename);
        rename_holder(track, rename);
        if let Some(instrument) = entry_mut(track, TrackSetting::INSTRUMENT) {
            rename_references(instrument, &INSTRUMENT_REFERENCES, rename);
        }
    }
    for scene in items_mut(song, Section::SCENES) {
        rename_references(scene, &SCENE_REFERENCES, rename);
        rename_holder(scene, rename);
        for clip in values_mut(scene, Section::TRACKS) {
            rename_references(clip, &CLIP_REFERENCES, rename);
            rename_holder(clip, rename);
        }
    }
}

/// Follow a rename through what a track, a scene or a clip runs: its list of generators, and its built-in generators'
/// settings that name a track.
fn rename_holder(holder: &mut Data, rename: &Rename<'_>) {
    if is_generator_section(rename.section) {
        rename_value(holder, Section::CHAINS, rename.old, rename.new);
    }
    if rename.section != Section::TRACKS {
        return;
    }
    let Some(Data::Map(built_ins)) = entry_mut(holder, TrackSetting::BUILT_IN) else {
        return;
    };
    for (kind, settings) in built_ins.iter_mut() {
        let Some((_, names)) = TRACK_NAMING_SETTINGS
            .iter()
            .find(|(each, _)| kind.as_str() == Some(each))
        else {
            continue;
        };
        for setting in names.iter() {
            rename_value(settings, setting, rename.old, rename.new);
        }
    }
}

/// Follow a rename through an object's own settings that name an item of the section.
fn rename_references(object: &mut Data, references: &[(&str, &str)], rename: &Rename<'_>) {
    for (named, setting) in references {
        if *named == rename.section {
            rename_value(object, setting, rename.old, rename.new);
        }
    }
}

/// Rename a setting's value where it is the old name, or each of a list's items that is.
fn rename_value(object: &mut Data, setting: &str, old: &str, new: &str) {
    match entry_mut(object, setting) {
        Some(Data::Text(text)) if text == old => *text = new.to_string(),
        Some(Data::List(items)) => {
            for item in items.iter_mut() {
                if item.as_str() == Some(old) {
                    *item = Data::text(new);
                }
            }
        }
        _ => {}
    }
}

/// Rename a step of a chain or of the generators' order, a mapping of a kind to a name.
fn rename_step(step: &mut Data, kind: &str, old: &str, new: &str) {
    if let Data::Map(pairs) = step {
        for (each, name) in pairs.iter_mut() {
            if each.as_str() == Some(kind) && name.as_str() == Some(old) {
                *name = Data::text(new);
            }
        }
    }
}

/// Rename a key of a mapping, keeping its place.
fn rename_key(items: &mut Data, old: &str, new: &str) {
    if let Data::Map(pairs) = items {
        if let Some(pair) = pairs
            .iter_mut()
            .find(|(name, _)| name.as_str() == Some(old))
        {
            pair.0 = Data::text(new);
        }
    }
}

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

/// The values of the mapping under a name, to change; none where the name holds no mapping.
fn values_mut<'a>(data: &'a mut Data, name: &str) -> impl Iterator<Item = &'a mut Data> {
    let pairs: &mut [(Data, Data)] = match entry_mut(data, name) {
        Some(Data::Map(pairs)) => pairs,
        _ => &mut [],
    };
    pairs.iter_mut().map(|(_, value)| value)
}

/// The items of the list under a name, to change; none where the name holds no list.
fn items_mut<'a>(data: &'a mut Data, name: &str) -> impl Iterator<Item = &'a mut Data> {
    let items: &mut [Data] = match entry_mut(data, name) {
        Some(Data::List(items)) => items,
        _ => &mut [],
    };
    items.iter_mut()
}

/// A chain's steps, to change: the chain itself where it is written as a list, or its Steps where it is a mapping.
fn chain_steps_mut(chain: &mut Data) -> Option<&mut Vec<Data>> {
    match chain {
        Data::List(steps) => Some(steps),
        Data::Map(_) => match entry_mut(chain, PatternSetting::STEPS) {
            Some(Data::List(steps)) => Some(steps),
            _ => None,
        },
        _ => None,
    }
}

/// A set's data with an item of a section moved up or down its section, or None where that would pass either end.
pub fn moved_in_section(items: &Data, place: usize, offset: i64) -> Option<Data> {
    let Data::Map(pairs) = items else { return None };
    let target = place as i64 + offset;
    if place >= pairs.len() || target < 0 || target as usize >= pairs.len() {
        return None;
    }
    let mut moved = pairs.clone();
    let item = moved.remove(place);
    moved.insert(target as usize, item);
    Some(Data::Map(moved))
}

/// A section's items in order of name, ignoring capitals and reading a number a name ends in as a number.
pub fn sorted_section(items: &Data) -> Data {
    let Data::Map(pairs) = items else {
        return items.clone();
    };
    let mut sorted = pairs.clone();
    sorted.sort_by_key(|(name, _)| name_order(name.as_str().unwrap_or_default()));
    Data::Map(sorted)
}

/// A set's data with a copy of an item of one of its own sections added at the end under a new name; a generator's copy
/// comes straight after what it copies in the Generators page's order, where the set keeps one.
pub fn copied_in_set(set: &Data, section: &str, name: &str, new: &str) -> Data {
    let mut set = set.clone();
    if let Some(Data::Map(items)) = entry_mut(&mut set, section) {
        if let Some((_, item)) = items
            .iter()
            .find(|(each, _)| each.as_str() == Some(name))
            .cloned()
        {
            items.push((Data::text(new), item));
        }
    }
    let Some(kind) = step_kind(section) else {
        return set;
    };
    if let Some(Data::List(order)) = entry_mut(&mut set, SetlistSetting::GENERATOR_ORDER) {
        let step = |named: &str| Data::Map(vec![(Data::text(kind), Data::text(named))]);
        order.retain(|each| *each != step(new));
        if let Some(place) = order.iter().position(|each| *each == step(name)) {
            order.insert(place + 1, step(new));
        }
    }
    set
}

/// A set's data with an item of one of its own sections taken out; a generator or a chain is taken out of every chain's
/// steps and every list of generators of every song as well.
pub fn removed_from_set(set: &Data, section: &str, name: &str) -> Data {
    let mut set = set.clone();
    if let Some(Data::Map(items)) = entry_mut(&mut set, section) {
        items.retain(|(each, _)| each.as_str() != Some(name));
    }
    let Some(kind) = step_kind(section) else {
        return set;
    };
    let step = Data::Map(vec![(Data::text(kind), Data::text(name))]);
    for chain in values_mut(&mut set, Section::CHAINS) {
        if let Some(steps) = chain_steps_mut(chain) {
            steps.retain(|each| *each != step);
        }
    }
    for song in values_mut(&mut set, Section::SONGS) {
        forget_generator(song, name);
    }
    set
}

/// Take a generator out of every list of generators of a song: its tracks', its scenes' and its clips'.
fn forget_generator(song: &mut Data, name: &str) {
    for track in values_mut(song, Section::TRACKS) {
        forget_in(track, name);
    }
    for scene in items_mut(song, Section::SCENES) {
        forget_in(scene, name);
        for clip in values_mut(scene, Section::TRACKS) {
            forget_in(clip, name);
        }
    }
}

/// Take a generator out of a track's, a scene's or a clip's list of generators, a list left empty left out, as a holder
/// with no generators writes none.
fn forget_in(holder: &mut Data, name: &str) {
    if let Some(Data::List(names)) = entry_mut(holder, Section::CHAINS) {
        names.retain(|each| each.as_str() != Some(name));
    }
    if let Data::Map(settings) = holder {
        settings.retain(|(key, value)| {
            !(key.as_str() == Some(Section::CHAINS)
                && value.as_list().is_some_and(<[Data]>::is_empty))
        });
    }
}

/// A set's data with a copy of a track of a song added right after it, with a copy of its clip in every scene.
pub fn copied_track(set: &Data, song: &str, name: &str, new: &str) -> Data {
    let mut set = set.clone();
    let Some(held) = song_mut(&mut set, song) else {
        return set;
    };
    if let Some(Data::Map(tracks)) = entry_mut(held, Section::TRACKS) {
        if let Some(place) = tracks
            .iter()
            .position(|(each, _)| each.as_str() == Some(name))
        {
            let track = tracks[place].1.clone();
            tracks.insert(place + 1, (Data::text(new), track));
        }
    }
    for scene in items_mut(held, Section::SCENES) {
        if let Some(Data::Map(clips)) = entry_mut(scene, Section::TRACKS) {
            copy_clip(clips, name, new);
        }
    }
    set
}

/// A scene's clips with a copy of a track's clip added for another track, where the track has one.
fn copy_clip(clips: &mut Vec<(Data, Data)>, name: &str, new: &str) {
    let found = clips.iter().find(|(each, _)| each.as_str() == Some(name));
    if let Some((_, clip)) = found.cloned() {
        clips.push((Data::text(new), clip));
    }
}

/// A set's data with a track of a song taken out, with its clips, and every clip that grabbed from it grabbing no more.
pub fn removed_track(set: &Data, song: &str, name: &str) -> Data {
    let mut set = set.clone();
    let Some(held) = song_mut(&mut set, song) else {
        return set;
    };
    if let Some(Data::Map(tracks)) = entry_mut(held, Section::TRACKS) {
        hand_over_instrument(tracks, name);
        tracks.retain(|(each, _)| each.as_str() != Some(name));
    }
    if let Data::Map(settings) = held {
        settings.retain(|(key, value)| {
            !(key.as_str() == Some(SongSetting::PREVIEW_INSTRUMENT) && value.as_str() == Some(name))
        });
    }
    for scene in items_mut(held, Section::SCENES) {
        if let Some(Data::Map(clips)) = entry_mut(scene, Section::TRACKS) {
            remove_track_from_clips(clips, name);
        }
    }
    set
}

/// Whether a track's instrument plays through another track's, by that track's name.
fn uses_instrument_of(track: &Data, other: &str) -> bool {
    track
        .get(TrackSetting::INSTRUMENT)
        .is_some_and(|instrument| {
            let kind = instrument
                .get(InstrumentSetting::KIND)
                .and_then(Data::as_str);
            let from = instrument
                .get(InstrumentSetting::TRACK)
                .and_then(Data::as_str);
            kind == Some(InstrumentKind::OTHER_TRACK) && from == Some(other)
        })
}

/// Give the instrument of a track about to go to the first track that plays through it, and have the others that do play
/// through that track's.
fn hand_over_instrument(tracks: &mut [(Data, Data)], name: &str) {
    let leaving = tracks.iter().find(|(each, _)| each.as_str() == Some(name));
    let Some(instrument) = leaving.and_then(|(_, track)| track.get(TrackSetting::INSTRUMENT))
    else {
        return;
    };
    let instrument = instrument.clone();
    let mut users = tracks
        .iter_mut()
        .filter(|(_, track)| uses_instrument_of(track, name));
    let Some((heir, heirs_track)) = users.next() else {
        return;
    };
    heirs_track.set(TrackSetting::INSTRUMENT, instrument);
    for (_, track) in users {
        if let Some(instrument) = entry_mut(track, TrackSetting::INSTRUMENT) {
            instrument.set(InstrumentSetting::TRACK, heir.clone());
        }
    }
}

/// A song's data with a track renamed: the track, its clips in every scene, and every grab from it.
fn rename_track_in_song(song: &mut Data, old: &str, new: &str) {
    if let Some(tracks) = entry_mut(song, Section::TRACKS) {
        rename_key(tracks, old, new);
    }
    for scene in items_mut(song, Section::SCENES) {
        if let Some(clips) = entry_mut(scene, Section::TRACKS) {
            rename_key(clips, old, new);
        }
    }
    let rename = Rename {
        section: Section::TRACKS,
        old,
        new,
    };
    rename_in_song(song, &rename);
}

/// A scene's clips with a track's taken out, and every clip that grabbed from the track grabbing no more.
fn remove_track_from_clips(clips: &mut Vec<(Data, Data)>, name: &str) {
    clips.retain(|(each, _)| each.as_str() != Some(name));
    for (_, clip) in clips.iter_mut() {
        if let Data::Map(settings) = clip {
            settings.retain(|(key, value)| {
                !(key.as_str() == Some(ClipSlotSetting::GRAB_TRACK) && value.as_str() == Some(name))
            });
        }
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
