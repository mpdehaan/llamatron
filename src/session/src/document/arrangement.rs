// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Changes the scenes and tracks of the current song, as Arrange's edits make them.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::value_error::ValueError;
use llamatron_model::addresses::listed_item::ListedItem;
use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::naming::{new_name, new_track_name};
use llamatron_model::objects::song::{NewTrack, Song};
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::objects::{scene, track};
use llamatron_strings::{messages, names};

use crate::document::Document;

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

    /// Inserts a new scene at a place among the scenes, giving back its id.
    pub fn insert_scene(&mut self, index: usize) -> SceneId {
        let name = self.new_scene_name();
        let mut added = SceneId::default();
        self.change_song(|song| added = song.add_scene(index, &name));
        added
    }

    /// Moves a track or a scene to the place of another of its kind, as one dragged onto another's header takes its
    /// place; refused, nothing moved, for a track among tracks of the other kind. Whether the two are scenes of the song
    /// or tracks, which alone move.
    pub fn move_onto(&mut self, item: &ListedItem, onto: &ListedItem) -> Result<bool, Refused> {
        match (item, onto) {
            (ListedItem::Scene(from), ListedItem::Scene(to)) => {
                let song = self.song();
                let (Some(from), Some(to)) = (song.scene_index(*from), song.scene_index(*to))
                else {
                    return Ok(false);
                };
                self.move_scene_to(from, to);
                Ok(true)
            }
            (ListedItem::Track(from), ListedItem::Track(to)) => {
                self.move_track_onto(*from, *to).map(|()| true).map_err(Refused::said)
            }
            _ => Ok(false),
        }
    }

    /// Moves a scene from one place to another, the scenes between closing up behind it.
    fn move_scene_to(&mut self, from: usize, to: usize) {
        self.change_song(|song| {
            let mut at = from;
            while at != to {
                let step = if to > at { 1 } else { -1 };
                song.move_scene(at, step);
                at = at.saturating_add_signed(step as isize);
            }
        });
    }

    /// Adds a new track at its place playing its kind's starting instrument; its id.
    pub fn add_track(&mut self, track: &NewTrack<'_>) -> Result<TrackId, String> {
        let song = self.current_song_name().to_string();
        let instrument = Instrument::starting(track.kind);
        let mut changed = self.setlist().clone();
        let mut added = None;
        if let Some(held) = changed.song_mut(&song) {
            added = Some(held.add_track(track, instrument));
        }
        changed.check_references()?;
        self.change_set(|setlist| *setlist = changed);
        Ok(added.unwrap_or_default())
    }

    /// Adds a new track of a kind at a place in the file's order, at the end where none is given; its id.
    pub fn insert_track(
        &mut self,
        kind: TrackType,
        place: Option<usize>,
    ) -> Result<TrackId, String> {
        let word = if kind.is_drum() {
            names::MSG_NEW_DRUM_TRACK_WORD
        } else {
            names::MSG_NEW_MAIN_TRACK_WORD
        };
        let name = new_track_name(word, &self.song().track_names());
        self.add_track(&NewTrack { name: &name, place, kind })
    }

    /// Moves a track cut to just after another of its kind in the file's order; refused, nothing moved, for a track of
    /// the other kind.
    fn move_track_after(&mut self, id: TrackId, after: TrackId) -> Result<(), String> {
        self.refuse_other_kind(id, after)?;
        if id == after {
            return Ok(());
        }
        let tracks = self.song().track_ids();
        let after_place = tracks.iter().position(|each| *each == after);
        let next = after_place.and_then(|at| tracks.get(at + 1).copied());
        if next != Some(id) {
            self.change_song(|song| {
                song.move_track_before(id, next);
            });
        }
        Ok(())
    }

    /// Moves a track to the place of another of its kind in the file's order, as a track dragged onto another's header
    /// takes its place; refused, nothing moved, for a track of the other kind.
    fn move_track_onto(&mut self, id: TrackId, onto: TrackId) -> Result<(), String> {
        let tracks = self.song().track_ids();
        let place = |wanted: TrackId| tracks.iter().position(|each| *each == wanted);
        if place(id) <= place(onto) {
            return self.move_track_after(id, onto);
        }
        self.refuse_other_kind(id, onto)?;
        self.change_song(|song| {
            song.move_track_before(id, Some(onto));
        });
        Ok(())
    }

    /// Refuses a track moved among tracks of the other kind.
    fn refuse_other_kind(&self, id: TrackId, other: TrackId) -> Result<(), String> {
        let song = self.song();
        if song.track_type(id).is_drum() == song.track_type(other).is_drum() {
            Ok(())
        } else {
            Err(messages::MSG_PASTE_TRACK_AMONG_ITS_KIND.to_string())
        }
    }

    pub fn is_soloed(&self, id: TrackId) -> bool {
        self.song().track(id).is_some_and(|found| found.get(&track::SOLO))
    }

    /// Solos a track, unsoloing every other, as only one track is soloed at a time; or unsolos a soloed one.
    pub fn switch_solo(&mut self, id: TrackId) {
        let soloed = self.is_soloed(id);
        let tracks = self.song().track_ids();
        self.change_song(|song| {
            for each in tracks {
                // The solo switch is set where the track is soloed, and taken out where it is not.
                let solo = Some(!soloed && each == id).filter(|on| *on);
                if let Some(found) = song.track_mut(each) {
                    // The program's own value, soloed or not, so a refusal is not guarded against.
                    let _ = found.set(&track::SOLO, solo);
                }
            }
        });
    }
}
