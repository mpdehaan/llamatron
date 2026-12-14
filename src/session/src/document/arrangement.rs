// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Changes the scenes and tracks of the current song, as Arrange's edits make them, and words the questions and
//! refusals of their deletions for every front end.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::value_error::ValueError;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::clip::ClipSlot;
use llamatron_model::objects::fluidsynth_tracks::fluidsynth_full;
use llamatron_model::objects::instrument::{Instrument, SOUND_ENGINE};
use llamatron_model::objects::naming::{
    copy_name, name_refusal, new_name, new_track_name, MAX_NAME_LENGTH,
};
use llamatron_model::objects::scene::Scene;
use llamatron_model::objects::song::{NewTrack, Song};
use llamatron_model::objects::track::Track;
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::objects::{clip, scene, track};
use llamatron_strings::labels::MSG_COPY_PATTERNS_CHOICES;
use llamatron_strings::{errors, messages, names};

use crate::document::Document;
use crate::prelude::*;

/// What a copied scene's or track's clips play: the same patterns as the original's, or copies of their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopiedPatterns {
    Same,
    Own,
}

impl CopiedPatterns {
    /// The choices, in the order the question lists them.
    pub const ALL: [CopiedPatterns; 2] = [CopiedPatterns::Same, CopiedPatterns::Own];

    /// The choice as the question words it.
    pub fn label(self) -> &'static str {
        MSG_COPY_PATTERNS_CHOICES[self as usize]
    }
}

/// The question asked before a deletion, and the lines under it saying what else goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeleteQuestion {
    pub question: String,
    pub lines: Vec<String>,
}

/// What is on Arrange's clipboard: a scene cut with its clips, a track cut with its clip in each scene by the scene's
/// place, or a clip cut or copied.
#[derive(Clone, Debug, PartialEq)]
pub enum ArrangeItem {
    Scene(Scene),
    Track { name: String, track: Box<Track>, clips: Vec<(usize, ClipSlot)> },
    Clip(ClipSlot),
}

/// A track just copied: the copy's name, and whether its instrument was switched off for want of a FluidSynth channel,
/// as the refusal then says.
pub struct CopiedTrack {
    pub name: String,
    pub refusal: Option<String>,
}

impl Document {
    /// Changes the current song.
    fn change_song(&mut self, change: impl FnOnce(&mut Song)) {
        let song = self.current_song_name().to_string();
        self.change_set(|setlist| {
            if let Some(found) = setlist.song_mut(&song) {
                change(found);
            }
        });
    }

    pub fn fracture(&mut self) -> Result<Vec<String>, String> {
        let song = self.current_song_name().to_string();
        let mut changed = self.setlist().clone();
        let copies = changed.fracture(&song).map_err(ValueError::into_message)?;
        if !copies.is_empty() {
            self.change_set(|setlist| *setlist = changed);
        }
        Ok(copies)
    }

    /// A new scene's name, unlike every scene's own.
    fn new_scene_name(&self) -> String {
        let taken: Vec<String> =
            self.song().scenes().iter().filter_map(|scene| scene.own(&scene::NAME)).collect();
        new_name(names::MSG_NEW_SCENE_WORD, &taken)
    }

    /// Inserts a new scene at a place among the scenes, giving back its name.
    pub fn insert_scene(&mut self, index: usize) -> String {
        let name = self.new_scene_name();
        self.add_scene(index, &name);
        name
    }

    pub fn add_scene(&mut self, index: usize, name: &str) {
        self.change_song(|song| song.add_scene(index, name));
    }

    /// Copies a scene to just after it, its clips playing the same patterns or copies of their own.
    pub fn copy_scene(&mut self, index: usize, copies: CopiedPatterns) -> Result<(), String> {
        let Some(scene) = self.song().scenes().get(index).cloned() else {
            return Ok(());
        };
        self.paste_scene_copy(index, &scene, copies).map(|_| ())
    }

    /// Puts a copy of a scene just after the scene at a place, under a name of its own, its clips playing the same
    /// patterns or copies of their own; the place it lands.
    pub fn paste_scene_copy(
        &mut self,
        after: usize,
        scene: &Scene,
        copies: CopiedPatterns,
    ) -> Result<usize, String> {
        let taken: Vec<String> =
            self.song().scenes().iter().filter_map(|each| each.own(&scene::NAME)).collect();
        let name = scene.own(&scene::NAME).unwrap_or(names::MSG_SCENE_WITHOUT_A_NAME.to_string());
        let mut copy = scene.clone();
        copy.put(&scene::NAME, Some(copy_name(&name, &taken)));
        let at = self.paste_scene(after, copy);
        if copies == CopiedPatterns::Own {
            let clips = self.song().scenes().get(at).map(|each| each.clip_slots().to_vec());
            let tracks: Vec<(usize, String)> =
                clips.unwrap_or_default().into_iter().map(|(track, _)| (at, track)).collect();
            self.give_own_patterns(&tracks)?;
        }
        Ok(at)
    }

    /// A scene as it stands, with its clips, for the clipboard.
    pub fn scene_item(&self, index: usize) -> Option<ArrangeItem> {
        self.song().scenes().get(index).cloned().map(ArrangeItem::Scene)
    }

    /// A track as it stands, with its clip in each scene, for the clipboard.
    pub fn track_item(&self, name: &str) -> Option<ArrangeItem> {
        let track = self.song().track(name).cloned()?;
        let clips = (0..self.song().scenes().len())
            .filter_map(|index| Some((index, self.clip(index, name)?)))
            .collect();
        Some(ArrangeItem::Track { name: name.to_string(), track: Box::new(track), clips })
    }

    /// Why a scene cannot be deleted, as the dialog saying so words it: it is the song's last, or it has clips while
    /// the song plays; none where it can be.
    pub fn scene_refusal(&self, index: usize, is_playing: bool) -> Option<&'static str> {
        let scenes = self.song().scenes();
        if scenes.len() <= 1 {
            return Some(errors::ERR_LAST_SCENE_SHOWN);
        }
        let has_clips = scenes.get(index).is_some_and(|scene| !scene.clip_slots().is_empty());
        (has_clips && is_playing).then_some(errors::ERR_SCENE_PLAYING_SHOWN)
    }

    /// The question asked before deleting a scene, saying how many clips go with it.
    pub fn scene_deletion(&self, index: usize) -> DeleteQuestion {
        let name = self.song().scene_name(index);
        let question = named(messages::MSG_DELETE_SCENE_QUESTION, &[(fill::NAME, name.into())]);
        let count = self.song().scenes().get(index).map_or(0, |scene| scene.clip_slots().len());
        DeleteQuestion { question, lines: also_deleted(count) }
    }

    /// Renames a scene; refused, nothing changed, for a name that is empty or another scene's.
    pub fn rename_scene(&mut self, index: usize, new: &str) -> Result<(), String> {
        let song = self.song();
        let others: Vec<String> = (0..song.scenes().len())
            .filter(|other| *other != index)
            .map(|other| song.scene_name(other))
            .collect();
        if let Some(refusal) = name_refusal(new, name_most(), &others) {
            return Err(refusal);
        }
        let mut changed = song.clone();
        let renamed =
            changed.scene_mut(index).map(|scene| scene.set(&scene::NAME, Some(new.to_string())));
        renamed.transpose().map_err(ValueError::into_message)?;
        self.change_song(|song| *song = changed);
        Ok(())
    }

    /// Takes a scene out with its clips, to be pasted; refused as a deletion is, and none where the song has no scene
    /// there.
    pub fn cut_scene(
        &mut self,
        index: usize,
        is_playing: bool,
    ) -> Result<Option<ArrangeItem>, String> {
        if let Some(refusal) = self.scene_refusal(index, is_playing) {
            return Err(refusal.to_string());
        }
        let scene = self.song().scenes().get(index).cloned();
        self.remove_scene(index);
        Ok(scene.map(ArrangeItem::Scene))
    }

    /// Puts a scene cut back just after the scene at a place; the place it lands.
    pub fn paste_scene(&mut self, after: usize, scene: Scene) -> usize {
        let at = (after + 1).min(self.song().scenes().len());
        self.change_song(|song| song.insert_scene(at, scene));
        at
    }

    /// Takes a track out with its clips, to be pasted; refused as a deletion is, and none where the song has no track
    /// of the name.
    pub fn cut_track(
        &mut self,
        name: &str,
        is_playing: bool,
    ) -> Result<Option<ArrangeItem>, String> {
        if let Some(refusal) = self.track_refusal(name, is_playing) {
            return Err(refusal.to_string());
        }
        let Some(item) = self.track_item(name) else {
            return Ok(None);
        };
        self.delete_named(SetSectionWords::TRACKS, name)?;
        Ok(Some(item))
    }

    /// Puts a track cut back, with its clips, just after another of its kind in the file's order; refused, nothing
    /// changed, after a track of the other kind or where another track has taken its name.
    pub fn paste_track(
        &mut self,
        after: &str,
        (name, track, clips): (&str, &Track, &[(usize, ClipSlot)]),
    ) -> Result<(), String> {
        if track.is_drum() != self.song().track_type(after).is_drum() {
            return Err(messages::MSG_PASTE_TRACK_AMONG_ITS_KIND.to_string());
        }
        let taken = self.names_taken(SetSectionWords::TRACKS);
        if let Some(refusal) = name_refusal(name, name_most(), &taken) {
            return Err(refusal);
        }
        let place = self.place_after_track(after).unwrap_or_default();
        let song = self.current_song_name().to_string();
        let mut changed = self.setlist().clone();
        if let Some(found) = changed.song_mut(&song) {
            found.insert_track(place, name, track.clone());
            for (index, clip) in clips {
                found.put_clip(*index, name, clip.clone());
            }
        }
        changed.check_references()?;
        self.change_set(|setlist| *setlist = changed);
        Ok(())
    }

    pub fn remove_scene(&mut self, index: usize) {
        self.change_song(|song| song.remove_scene(index));
    }

    /// Moves a scene cut from one place to just after the scene at another; the place it lands.
    pub fn move_scene_after(&mut self, from: usize, after: usize) -> usize {
        let to = if after >= from { after } else { after + 1 };
        self.move_scene_to(from, to);
        to
    }

    /// Moves a scene from one place to another, the scenes between closing up behind it, as a scene dragged onto
    /// another's header takes its place.
    pub fn move_scene_to(&mut self, from: usize, to: usize) {
        self.change_song(|song| {
            let mut at = from;
            while at != to {
                let step = if to > at { 1 } else { -1 };
                song.move_scene(at, step);
                at = at.saturating_add_signed(step as isize);
            }
        });
    }

    pub fn add_track(&mut self, track: &NewTrack<'_>) -> Result<(), String> {
        let song = self.current_song_name().to_string();
        let instrument = Instrument::starting(track.kind);
        let mut changed = self.setlist().clone();
        if let Some(held) = changed.song_mut(&song) {
            held.add_track(track, instrument);
        }
        changed.check_references()?;
        self.change_set(|setlist| *setlist = changed);
        Ok(())
    }

    /// Adds a new track of a kind at a place in the file's order, at the end where none is given; its name.
    pub fn insert_track(
        &mut self,
        kind: TrackType,
        place: Option<usize>,
    ) -> Result<String, String> {
        let word = if kind.is_drum() {
            names::MSG_NEW_DRUM_TRACK_WORD
        } else {
            names::MSG_NEW_MAIN_TRACK_WORD
        };
        let name = new_track_name(word, &self.song().track_names());
        self.add_track(&NewTrack { name: &name, place, kind })?;
        Ok(name)
    }

    /// The place in the file's order just after a track.
    pub fn place_after_track(&self, track: &str) -> Option<usize> {
        let tracks = self.song().tracks();
        tracks.iter().position(|(name, _)| name == track).map(|at| at + 1)
    }

    /// Copies a track, its clips playing the same patterns or copies of their own; the copy's instrument is switched
    /// off where FluidSynth has no channel left for it.
    pub fn copy_track(
        &mut self,
        name: &str,
        copies: CopiedPatterns,
    ) -> Result<CopiedTrack, String> {
        let copy = self.copy_named(SetSectionWords::TRACKS, name)?;
        self.finish_track_copy(copy, copies)
    }

    /// Puts a copy of a track, with its clips, just after another of its kind, under a name of its own, its clips
    /// playing the same patterns or copies of their own; refused, nothing changed, after a track of the other kind.
    pub fn paste_track_copy(
        &mut self,
        after: &str,
        (name, track, clips): (&str, &Track, &[(usize, ClipSlot)]),
        copies: CopiedPatterns,
    ) -> Result<CopiedTrack, String> {
        let copy = copy_name(name, &self.names_taken(SetSectionWords::TRACKS));
        self.paste_track(after, (&copy, track, clips))?;
        self.finish_track_copy(copy, copies)
    }

    /// A track just copied, its instrument switched off where FluidSynth has no channel left for it, and its clips
    /// given copies of their patterns where asked.
    fn finish_track_copy(
        &mut self,
        copy: String,
        copies: CopiedPatterns,
    ) -> Result<CopiedTrack, String> {
        let refusal = self
            .silence_past_fluidsynth(&copy)
            .then(|| fluidsynth_full(errors::ERR_NO_FLUIDSYNTH_CHANNEL));
        if copies == CopiedPatterns::Own {
            let clips: Vec<(usize, String)> = (0..self.song().scenes().len())
                .filter(|index| self.clip(*index, &copy).is_some())
                .map(|index| (index, copy.clone()))
                .collect();
            self.give_own_patterns(&clips)?;
        }
        Ok(CopiedTrack { name: copy, refusal })
    }

    /// Switch off the instrument of a track just copied, if FluidSynth has no channel for it. Returns whether it did.
    pub fn silence_past_fluidsynth(&mut self, track: &str) -> bool {
        if !self.song().exceeds_fluidsynth(track) {
            return false;
        }
        let track = track.to_string();
        self.change_song(|song| {
            // Off is an engine every instrument may take.
            let _ = song.change_instrument(&track, |instrument| {
                instrument.set(&SOUND_ENGINE, Some(SoundEngine::Off))
            });
        });
        true
    }

    /// Why a track cannot be deleted, as the dialog saying so words it: it has clips while the song plays; none where it
    /// can be.
    pub fn track_refusal(&self, name: &str, is_playing: bool) -> Option<&'static str> {
        (self.track_clip_count(name) > 0 && is_playing).then_some(errors::ERR_TRACK_PLAYING_SHOWN)
    }

    /// The question asked before deleting a track, saying how many clips go with it and how many clips stop grabbing it.
    pub fn track_deletion(&self, name: &str) -> DeleteQuestion {
        let question = named(messages::MSG_DELETE_TRACK_QUESTION, &[(fill::NAME, name.into())]);
        let mut lines = also_deleted(self.track_clip_count(name));
        let grabbing = self
            .song()
            .scenes()
            .iter()
            .flat_map(|scene| scene.clip_slots())
            .filter(|(_, clip)| clip.own(&clip::GRAB_TRACK).as_deref() == Some(name))
            .count();
        if grabbing > 0 {
            lines.push(named(messages::MSG_GRABBERS_STOP, &[(fill::COUNT, grabbing.into())]));
        }
        DeleteQuestion { question, lines }
    }

    fn track_clip_count(&self, name: &str) -> usize {
        self.song().scenes().iter().filter(|scene| scene.clip_slot(name).is_some()).count()
    }

    /// Moves a track cut to just after another of its kind in the file's order; refused, nothing moved, for a track of
    /// the other kind.
    pub fn move_track_after(&mut self, name: &str, after: &str) -> Result<(), String> {
        self.refuse_other_kind(name, after)?;
        if name == after {
            return Ok(());
        }
        let tracks = self.song().tracks();
        let next = tracks
            .iter()
            .position(|(each, _)| each == after)
            .and_then(|at| tracks.get(at + 1))
            .map(|(each, _)| each.clone());
        if next.as_deref() != Some(name) {
            let name = name.to_string();
            self.change_song(|song| {
                song.move_track_before(&name, next.as_deref());
            });
        }
        Ok(())
    }

    /// Moves a track to the place of another of its kind in the file's order, as a track dragged onto another's header
    /// takes its place; refused, nothing moved, for a track of the other kind.
    pub fn move_track_onto(&mut self, name: &str, onto: &str) -> Result<(), String> {
        let tracks = self.song().tracks();
        let place = |wanted: &str| tracks.iter().position(|(each, _)| each == wanted);
        if place(name) <= place(onto) {
            return self.move_track_after(name, onto);
        }
        self.refuse_other_kind(name, onto)?;
        let (name, onto) = (name.to_string(), onto.to_string());
        self.change_song(|song| {
            song.move_track_before(&name, Some(&onto));
        });
        Ok(())
    }

    /// Refuses a track moved among tracks of the other kind.
    fn refuse_other_kind(&self, name: &str, other: &str) -> Result<(), String> {
        let song = self.song();
        if song.track_type(name).is_drum() == song.track_type(other).is_drum() {
            Ok(())
        } else {
            Err(messages::MSG_PASTE_TRACK_AMONG_ITS_KIND.to_string())
        }
    }

    pub fn is_muted(&self, name: &str) -> bool {
        self.song().track(name).is_some_and(|found| found.get(&track::MUTE))
    }

    pub fn is_soloed(&self, name: &str) -> bool {
        self.song().track(name).is_some_and(|found| found.get(&track::SOLO))
    }

    /// Mutes a track, or unmutes a muted one.
    pub fn switch_mute(&mut self, name: &str) {
        let muted = Some(!self.is_muted(name)).filter(|muted| *muted);
        let name = name.to_string();
        self.change_song(|song| {
            if let Some(found) = song.track_mut(&name) {
                // The program's own value, muted or not, so a refusal is not guarded against.
                let _ = found.set(&track::MUTE, muted);
            }
        });
    }

    /// Solos a track, unsoloing every other, as only one track is soloed at a time; or unsolos a soloed one.
    pub fn switch_solo(&mut self, name: &str) {
        let soloed = self.is_soloed(name);
        let names: Vec<String> =
            self.song().track_names().into_iter().map(str::to_string).collect();
        self.change_song(|song| {
            for each in &names {
                // The solo switch is set where the track is soloed, and taken out where it is not.
                let solo = Some(!soloed && each == name).filter(|on| *on);
                if let Some(found) = song.track_mut(each) {
                    // The program's own value, soloed or not, so a refusal is not guarded against.
                    let _ = found.set(&track::SOLO, solo);
                }
            }
        });
    }
}

/// The line saying how many clips a deletion takes with it; none where it takes none.
fn also_deleted(count: usize) -> Vec<String> {
    (count > 0)
        .then(|| named(messages::MSG_ALSO_DELETES_CLIPS, &[(fill::COUNT, count.into())]))
        .into_iter()
        .collect()
}

/// The most characters a name has.
fn name_most() -> usize {
    usize::try_from(MAX_NAME_LENGTH).unwrap_or_default()
}
