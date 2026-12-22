// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scene as a set stores it: its hidden id, its settings, each reached through its key (`scene.get(&REPEAT)`,
//! `scene.set(&REPEAT, value)`), which checks a value and refuses a bad one with its text; and its clips by track.

pub mod new_scene;
pub mod settings;
#[cfg(test)]
mod tests;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings as _, ObjectLayout};
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::{NearestValueError, ValueError};
use llamatron_strings::{errors, fill, named};

pub(crate) use self::settings::{draws_without_values, no_draws, resettable_draws};
pub use self::settings::{
    reset_draws_tab, shapes_tab, velocity_tab, SceneContext, ARTICULATE, DENSITY, FADE_IN,
    FADE_OUT, GENERATORS, GROOVE, LAUNCH_TOGETHER, NAME, REPEAT, RESET_DRAWS, SCALE, SECTION,
    TEMPO, TEMPO_IN, TEMPO_OUT, VELOCITY, VELOCITY_IN, VELOCITY_OUT,
};
use crate::file::constants::file_format::SetSectionWords;
use crate::kinds::checked::{leave_out_listed, leave_out_unnamed};
use crate::objects::clip::{self, ClipSlot};
use crate::objects::ids::{item_id, with_id, SceneId, TrackId};
use crate::objects::rename::{step_kind, Rename};
use crate::objects::song::{self, Song};
use crate::schema::validation::KnownNames;

/// A scene: its id, its settings, and its clips, each on a track by the track's id.
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    id: SceneId,
    settings: Settings,
    clip_slots: Vec<(TrackId, ClipSlot)>,
}

/// The scene's layout, wherever it stands: its keys in the file's order.
fn layout<'a>() -> ObjectLayout<Scene, SceneContext<'a>> {
    <Scene as HasLayout<SceneContext<'a>>>::layout()
}

impl Scene {
    /// A scene of no clips read from its data in the set its names are looked up in: its id, then every setting taken by
    /// its key, a scale, groove or generator the set lacks left out.
    pub(crate) fn from_data(
        data: &Data,
        names: &dyn KnownNames,
    ) -> Result<Scene, NearestValueError> {
        if !matches!(data, Data::Map(_)) {
            return Err(NearestValueError::new(errors::ERR_SCENE_EXPECTED_SETTINGS.to_string()));
        }
        let id = item_id(data, SceneId::from_data)?;
        let mut settings = layout().settings_of(data);
        leave_out_unnamed(&mut settings, &SCALE, names);
        leave_out_unnamed(&mut settings, &GROOVE, names);
        leave_out_unnamed(&mut settings, &GENERATORS, names);
        Ok(Scene { id, settings, clip_slots: Vec::new() })
    }

    /// How a message says the scene, by its place in the song, counted from 1, and the name it is shown by: in the words
    /// given, such as "scene 3 (verse)", or by that name alone where it has none of its own, as scene-3 says its place.
    pub fn to_words(&self, words: &str, number: usize, shown: &str) -> String {
        match self.own(&NAME) {
            Some(_) => named(words, &[(fill::NUMBER, number.into()), (fill::NAME, shown.into())]),
            None => shown.to_string(),
        }
    }

    /// The scale the scene plays in, by its name: its own, else its song's; None where neither names one.
    pub fn scale_in(&self, song: &Song) -> Option<String> {
        self.own(&SCALE).or_else(|| song.own(&song::SCALE))
    }

    /// The scene as a file writes it: its id, then its settings; its clips are the song's to write.
    pub fn to_data(&self) -> Data {
        with_id(self.id.to_data(), &Data::Map(self.settings_data()))
    }

    /// The settings the file writes, in the file's order.
    fn settings_data(&self) -> Vec<(Data, Data)> {
        let written = layout().written(&self.settings);
        written.into_iter().map(|(name, value)| (Data::text(name), value)).collect()
    }

    /// The scene's clips as a file writes them, each its scene's id, its track's id and its settings.
    pub(crate) fn clips_data(&self) -> impl Iterator<Item = Data> + '_ {
        self.clip_slots.iter().map(|(track, clip)| {
            Data::List(vec![self.id.to_data(), track.to_data(), clip.to_data()])
        })
    }

    /// A new scene of no clips, under an id and a name.
    pub(crate) fn new(id: SceneId, name: &str) -> Scene {
        let mut settings = Settings::default();
        settings.put(&NAME, Some(name.to_string()));
        Scene { id, settings, clip_slots: Vec::new() }
    }

    /// The scene's id in its song.
    pub fn id(&self) -> SceneId {
        self.id
    }

    /// The scene, under another id, as a copy of it takes.
    pub(crate) fn with_new_id(&self, id: SceneId) -> Scene {
        Scene { id, ..self.clone() }
    }

    pub fn clip_slots(&self) -> &[(TrackId, ClipSlot)] {
        &self.clip_slots
    }

    pub fn clip_slot(&self, track: TrackId) -> Option<&ClipSlot> {
        self.clip_slots.iter().find(|(found, _)| *found == track).map(|(_, clip)| clip)
    }

    /// The tracks it has clips on, in the order of its clips.
    pub fn track_ids(&self) -> Vec<TrackId> {
        self.clip_slots.iter().map(|(track, _)| *track).collect()
    }

    pub fn every_clip_loops(&self) -> bool {
        !self.clip_slots.is_empty() && self.clip_slots.iter().all(|(_, clip)| clip.get(&clip::LOOP))
    }

    /// Takes a clip out of the scene's cell on a track, and hands it back.
    pub(crate) fn take_clip(&mut self, track: TrackId) -> Option<ClipSlot> {
        let place = self.clip_slots.iter().position(|(found, _)| *found == track)?;
        Some(self.clip_slots.remove(place).1)
    }

    /// Puts a clip in the scene's cell on a track in place of the one there, or after the scene's others where there is
    /// none.
    pub(crate) fn replace_or_add_clip(&mut self, track: TrackId, clip: ClipSlot) {
        match self.clip_slots.iter_mut().find(|(found, _)| *found == track) {
            Some((_, held)) => *held = clip,
            None => self.clip_slots.push((track, clip)),
        }
    }

    /// Puts a clip in the scene's cell on a track, its clips in the order of the song's tracks.
    pub(crate) fn put_clip(&mut self, track: TrackId, clip: ClipSlot, order: &[TrackId]) {
        self.clip_slots.retain(|(found, _)| *found != track);
        let rank = |id: TrackId| order.iter().position(|each| *each == id).unwrap_or(usize::MAX);
        let place = self
            .clip_slots
            .iter()
            .position(|(found, _)| rank(*found) > rank(track))
            .unwrap_or(self.clip_slots.len());
        self.clip_slots.insert(place, (track, clip));
    }

    /// The clip in the scene's cell on a track, to change.
    pub fn clip_slot_mut(&mut self, track: TrackId) -> Option<&mut ClipSlot> {
        self.clip_slots.iter_mut().find(|(found, _)| *found == track).map(|(_, clip)| clip)
    }

    /// Follows a rename through the scene: its scale, its groove, its generators, and its clips.
    pub(crate) fn follow_rename(&mut self, rename: &Rename<'_>) -> Result<(), ValueError> {
        if rename.is_in(SetSectionWords::SCALES) {
            rename.follow_in(self, &SCALE)?;
        }
        if rename.is_in(SetSectionWords::GROOVES) {
            rename.follow_in(self, &GROOVE)?;
        }
        if rename.is_of_generators() {
            rename.follow_in(self, &GENERATORS)?;
        }
        for (_, clip) in &mut self.clip_slots {
            clip.follow_rename(rename)?;
        }
        Ok(())
    }

    /// Takes an item of a section that goes out of the scene and its clips: a generator out of every list of
    /// generators, the list left out where none is left; a pattern out of its clips, a clip left with no pattern going.
    pub(crate) fn forget(&mut self, section: &str, name: &str) -> Result<(), ValueError> {
        if step_kind(section).is_some() {
            leave_out_listed(&mut self.settings, &GENERATORS, name)?;
        }
        for (_, clip) in &mut self.clip_slots {
            clip.forget(section, name)?;
        }
        self.clip_slots.retain(|(_, clip)| clip.has_patterns());
        Ok(())
    }

    /// Adds a copy of a track's clip for another track, where the track has one.
    pub(crate) fn copy_clip(&mut self, track: TrackId, new: TrackId) {
        if let Some(clip) = self.clip_slot(track).cloned() {
            self.clip_slots.push((new, clip));
        }
    }

    /// Takes a track's clip out, and every clip that grabbed from the track grabs no more.
    pub(crate) fn forget_track(&mut self, track: TrackId) {
        self.clip_slots.retain(|(each, _)| *each != track);
        for (_, clip) in &mut self.clip_slots {
            clip.forget_grab(track);
        }
    }
}
