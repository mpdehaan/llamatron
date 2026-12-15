// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Changes a clip's settings through the clip's own setters, which keep together the ones that depend on each other.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::value_error::ValueError;
use llamatron_model::objects::clip::{self, ClipSlot};
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::pattern::SCALE_LENGTH;
use llamatron_model::objects::track_type::TRACK_TYPE;
use llamatron_strings::errors;

use crate::document::patterns::BlankPattern;
use crate::document::Document;

pub struct NewClipPattern<'a> {
    pub name: &'a str,
    pub steps: i64,
}

impl Document {
    /// Changes the clip at a scene's place on a track through its own setters; the clip refuses what it cannot hold.
    fn change_clip(
        &mut self,
        index: usize,
        track: TrackId,
        change: impl FnOnce(&mut ClipSlot) -> Result<(), ValueError>,
    ) -> Result<(), ValueError> {
        let song = self.current_song_name().to_string();
        let mut changed = Ok(());
        self.change_set(|setlist| {
            let clip = setlist
                .song_mut(&song)
                .and_then(|song| song.scene_mut(index))
                .and_then(|scene| scene.clip_slot_mut(track));
            if let Some(clip) = clip {
                changed = change(clip);
            }
        });
        changed
    }

    pub(crate) fn clip_patterns(&self, index: usize, track: TrackId) -> Vec<String> {
        let scene = self.song().scenes().get(index);
        let clip = scene.and_then(|scene| scene.clip_slot(track));
        clip.map(|clip| clip.get(&clip::PATTERNS)).unwrap_or_default()
    }

    pub(super) fn write_clip_patterns(
        &mut self,
        index: usize,
        track: TrackId,
        names: Vec<String>,
    ) -> Result<(), Refused> {
        Ok(self.change_clip(index, track, |clip| clip.set_patterns(Some(names)))?)
    }

    pub fn add_clip_pattern(
        &mut self,
        index: usize,
        track: TrackId,
        name: &str,
    ) -> Result<(), Refused> {
        let mut names = self.clip_patterns(index, track);
        names.push(name.to_string());
        self.write_clip_patterns(index, track, names)
    }

    /// Refuses to remove the last one, because a clip must play something.
    pub fn remove_clip_pattern(
        &mut self,
        index: usize,
        track: TrackId,
        position: usize,
    ) -> Result<(), Refused> {
        let mut names = self.clip_patterns(index, track);
        if names.len() <= 1 {
            return Err(Refused::said(errors::ERR_CLIP_NEEDS_A_PATTERN.to_string()));
        }
        names.remove(position);
        self.write_clip_patterns(index, track, names)
    }

    pub fn add_new_clip_pattern(
        &mut self,
        index: usize,
        track: TrackId,
        new: &NewClipPattern<'_>,
    ) -> Result<(), Refused> {
        let names = self.clip_patterns(index, track);
        let first = names.first();
        let first = first.and_then(|first| self.setlist().pattern(first));
        let Some(first) = first.cloned() else {
            return Ok(());
        };
        let scale_length = first.own(&SCALE_LENGTH);
        let group = self.song().track_own_name(track);
        let blank = BlankPattern {
            name: new.name,
            steps: new.steps,
            group: Some(&group),
            kind: first.get(&TRACK_TYPE),
            scale_length,
        };
        self.add_blank_pattern(&blank)?;
        self.add_clip_pattern(index, track, new.name)
    }
}
