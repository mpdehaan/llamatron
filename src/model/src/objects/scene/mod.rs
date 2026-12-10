// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scene as a set stores it: its settings, each reached through its key (`scene.get(&REPEAT)`,
//! `scene.set(&REPEAT, value)`), which checks a value and refuses a bad one with its text; and its clips by track.

pub mod keys;
#[cfg(test)]
mod tests;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{Described, Fault, Layout, TabPlacing};
use llamatron_core::editing::key::KeyId;
use llamatron_core::editing::refusal::Refused;
use llamatron_core::editing::row::Row;
use llamatron_core::editing::settings::Settings;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, named};

pub use self::keys::{
    loudness_key, shape_key, tempo_ramp_key, SceneSurroundings, ARTICULATE, CHAINS, DENSITY,
    GROOVE, LAUNCH_TOGETHER, NAME, REPEAT, RESET_DRAWS, SCALE, SECTION, TEMPO, TEMPO_IN, TEMPO_OUT,
    VELOCITY, VELOCITY_IN, VELOCITY_OUT,
};
use crate::file::constants::file_format::Section;
use crate::file::layout::OBJECT_SCENE_TRACKS;
use crate::kinds::checked::checked_in;
use crate::objects::clip::ClipSlot;
use crate::objects::named_list::copy_named;
use crate::objects::rename::{rename_named, Rename};
use crate::schema::validation::{Context, InvalidValue, NearestValue};

#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    settings: Settings,
    clip_slots: Option<Vec<(String, ClipSlot)>>,
}

/// The scene's layout, wherever it stands: its keys in the file's order.
fn layout<'a>() -> Layout<Scene, SceneSurroundings<'a>> {
    <Scene as Described<SceneSurroundings<'a>>>::layout()
}

/// A key's refusal of a file's value, as the file's reading refuses it.
fn invalid(refused: Refused) -> InvalidValue {
    let nearest = refused.nearest.map_or(NearestValue::None, NearestValue::Value);
    InvalidValue { nearest, ..InvalidValue::new(refused.refusal.into_message()) }
}

impl Scene {
    /// A scene read from its data in the set its names are looked up in: every setting checked by its key, then the
    /// names its scale, groove and chains give, then its clips.
    pub fn from_data(data: &Data, names: &dyn Context) -> Result<Scene, InvalidValue> {
        if !matches!(data, Data::Map(_)) {
            return Err(InvalidValue::new(errors::ERR_SCENE_EXPECTED_SETTINGS.to_string()));
        }
        let settings = layout().read_checked(data).map_err(|(_, refused)| invalid(refused))?;
        let held = |name| settings.held(name);
        checked_in(&SCALE, held(SCALE.name()), names).map_err(invalid)?;
        checked_in(&GROOVE, held(GROOVE.name()), names).map_err(invalid)?;
        checked_in(&CHAINS, held(CHAINS.name()), names).map_err(invalid)?;
        let clip_slots =
            data.get(OBJECT_SCENE_TRACKS).map(|tracks| clips_of(tracks, names)).transpose()?;
        Ok(Scene { settings, clip_slots })
    }

    pub fn to_data(&self) -> Data {
        let mut pairs: Vec<(Data, Data)> = layout()
            .written(&self.settings)
            .into_iter()
            .map(|(name, value)| (Data::text(name), value))
            .collect();
        if let Some(clip_slots) = self.clip_slots.as_ref().filter(|slots| !slots.is_empty()) {
            let clips = clip_slots.iter().map(|(track, clip)| (Data::text(track), clip.to_data()));
            pairs.push((Data::text(OBJECT_SCENE_TRACKS), Data::Map(clips.collect())));
        }
        Data::Map(pairs)
    }

    /// A new scene of no clips, under a name.
    /// A scene with a name whose file lists no clips at all.
    pub(crate) fn named_without_clips(name: &str) -> Scene {
        Scene { clip_slots: None, ..Scene::named(name) }
    }

    pub(crate) fn named(name: &str) -> Scene {
        let mut settings = Settings::default();
        // A name a set gives is text, which a scene's name always takes.
        let _ = settings.set(&NAME, Some(name.to_string()));
        Scene { settings, clip_slots: Some(Vec::new()) }
    }

    /// Every value of a scene's data its key does not take, with the value nearest it each key takes, for a correction.
    pub fn faults(data: &Data) -> Vec<Fault> {
        layout().faults(data)
    }

    /// The row of one of the scene's keys, as its page draws it.
    pub fn row<'a>(id: KeyId) -> Option<Row<Scene, SceneSurroundings<'a>>> {
        layout().row(id)
    }

    /// Every one of the scene's rows, in the file's order.
    pub fn rows<'a>() -> Vec<Row<Scene, SceneSurroundings<'a>>> {
        layout().rows()
    }

    /// The tabs the scene's page places its keys on.
    pub fn placed() -> Vec<TabPlacing> {
        layout().placed()
    }

    /// A copy holding only the scene's own settings, none of what it holds under it, for working out what its
    /// settings play: no setting's default depends on what it holds.
    pub fn with_settings_only(&self) -> Scene {
        Scene { settings: self.settings.clone(), clip_slots: None }
    }
}

/// A scene's clips, by track, each read in the set and refused where its track is none of the song's.
fn clips_of(tracks: &Data, names: &dyn Context) -> Result<Vec<(String, ClipSlot)>, InvalidValue> {
    let mut read = Vec::new();
    for (track, clip_slot) in tracks.as_map().unwrap_or(&[]) {
        let track = track.as_written();
        if !names.has_track(&track) {
            let words = [(fill::TRACK, track.as_str().into())];
            return Err(InvalidValue::new(named(errors::ERR_NO_SUCH_TRACK, &words)));
        }
        read.push((track.clone(), ClipSlot::from_data(clip_slot, names, &track)?));
    }
    Ok(read)
}

impl Scene {
    pub fn clip_slots(&self) -> &[(String, ClipSlot)] {
        self.clip_slots.as_deref().unwrap_or(&[])
    }

    pub fn clip_slot(&self, track: &str) -> Option<&ClipSlot> {
        self.clip_slots().iter().find(|(found, _)| found == track).map(|(_, clip)| clip)
    }

    pub fn track_names(&self) -> Vec<&str> {
        self.clip_slots().iter().map(|(name, _)| name.as_str()).collect()
    }

    pub fn every_clip_loops(&self) -> bool {
        !self.clip_slots().is_empty() && self.clip_slots().iter().all(|(_, clip)| clip.loops())
    }

    /// Takes a clip out of the scene's cell on a track, and hands it back.
    pub fn take_clip(&mut self, track: &str) -> Option<ClipSlot> {
        let clips = self.clip_slots.as_mut()?;
        let place = clips.iter().position(|(found, _)| found == track)?;
        Some(clips.remove(place).1)
    }

    /// Puts a clip in the scene's cell on a track in place of the one there, or after the scene's others where there is
    /// none.
    pub(crate) fn replace_or_add_clip(&mut self, track: &str, clip: ClipSlot) {
        let clips = self.clip_slots.get_or_insert_with(Vec::new);
        match clips.iter_mut().find(|(found, _)| found == track) {
            Some((_, held)) => *held = clip,
            None => clips.push((track.to_string(), clip)),
        }
    }

    /// Puts a clip in the scene's cell on a track, its clips kept in the order of the song's tracks.
    pub fn put_clip(&mut self, track: &str, clip: ClipSlot, order: &[String]) {
        let clips = self.clip_slots.get_or_insert_with(Vec::new);
        clips.retain(|(found, _)| found != track);
        let rank = |name: &str| order.iter().position(|each| each == name).unwrap_or(usize::MAX);
        let place =
            clips.iter().position(|(found, _)| rank(found) > rank(track)).unwrap_or(clips.len());
        clips.insert(place, (track.to_string(), clip));
    }

    /// The clip in the scene's cell on a track, to change.
    pub fn clip_slot_mut(&mut self, track: &str) -> Option<&mut ClipSlot> {
        self.clip_slots.iter_mut().flatten().find(|(found, _)| found == track).map(|(_, clip)| clip)
    }

    /// Follows a rename through the scene: its scale, its groove, its chains, and its clips.
    pub(crate) fn follow_rename(&mut self, rename: &Rename<'_>) {
        if rename.is_in(Section::SCALES) {
            self.settings.change(&SCALE, |scale| rename.follow_in(scale));
        }
        if rename.is_in(Section::GROOVES) {
            self.settings.change(&GROOVE, |groove| rename.follow_in(groove));
        }
        if rename.is_of_generators() {
            self.settings.change(&CHAINS, |chains| rename.follow_in(chains));
        }
        for (_, clip) in self.clip_slots.iter_mut().flatten() {
            clip.follow_rename(rename);
        }
    }

    /// Takes a generator or a chain out of the scene's chains and its clips', the chains left out where none is left.
    pub(crate) fn forget_generator(&mut self, name: &str) {
        let mut chains = self.own(&CHAINS).unwrap_or_default();
        chains.retain(|chain| chain != name);
        // The chains left are names the scene held, which its chains take.
        let _ = self.set(&CHAINS, Some(chains).filter(|chains| !chains.is_empty()));
        for (_, clip) in self.clip_slots.iter_mut().flatten() {
            clip.forget_generator(name);
        }
    }

    /// Adds a copy of a track's clip for another track, where the track has one.
    pub(crate) fn copy_clip(&mut self, track: &str, new: &str) {
        if let Some(clips) = self.clip_slots.as_mut() {
            copy_named(clips, track, new);
        }
    }

    /// Takes a track's clip out, and every clip that grabbed from the track grabs no more.
    pub(crate) fn forget_track(&mut self, track: &str) {
        let Some(clips) = self.clip_slots.as_mut() else {
            return;
        };
        clips.retain(|(each, _)| each != track);
        for (_, clip) in clips.iter_mut() {
            clip.forget_grab(track);
        }
    }

    /// Keeps a track's clip under the track's new name, in its place.
    pub(crate) fn rename_clip_track(&mut self, old: &str, new: &str) {
        if let Some(clips) = self.clip_slots.as_mut() {
            rename_named(clips, old, new);
        }
    }
}
