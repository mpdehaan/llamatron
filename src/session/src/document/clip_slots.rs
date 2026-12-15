// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Puts, moves and removes the clips in Arrange's cells, as its edits make them: a clip goes only onto a track of its
//! patterns' kind.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::value_error::ValueError;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::clip::ClipSlot;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::pattern::notes::{pattern_scale, scale_half_steps};
use llamatron_model::objects::pattern::{MAX_SCALE_LENGTH, MIN_SCALE_LENGTH, SCALE_LENGTH};
use llamatron_model::objects::setlist::shown::sorted_names;
use llamatron_model::objects::setlist::Item;
use llamatron_model::objects::track_type::TRACK_TYPE;
use llamatron_strings::messages;

use crate::document::patterns::BlankPattern;
use crate::document::Document;

/// A cell of Arrange: a scene, by its place, and a track, by its id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArrangeCell {
    pub scene: usize,
    pub track: TrackId,
}

impl Document {
    pub(super) fn clip(&self, index: usize, track: TrackId) -> Option<ClipSlot> {
        self.song().scenes().get(index)?.clip_slot(track).cloned()
    }

    /// Puts a clip in a cell in place of the one there, or after the scene's others where there is none; refused, and
    /// nothing changed, where the clip names something the set does not hold.
    pub fn put_clip(&mut self, index: usize, track: TrackId, clip: ClipSlot) -> Result<(), String> {
        let song = self.current_song_name().to_string();
        let mut changed = self.setlist().clone();
        if let Some(found) = changed.song_mut(&song) {
            found.replace_or_add_clip(index, track, clip);
        }
        changed.check_references()?;
        self.change_set(|setlist| *setlist = changed);
        Ok(())
    }

    pub fn remove_clip(&mut self, index: usize, track: TrackId) {
        let song = self.current_song_name().to_string();
        self.change_set(|setlist| {
            if let Some(found) = setlist.song_mut(&song) {
                found.take_clip(index, track);
            }
        });
    }

    /// The patterns a clip on a track may play, those of the track's kind, by name.
    pub fn patterns_for_track(&self, track: TrackId) -> Vec<String> {
        let kind = self.song().track_type(track);
        let names: Vec<String> = self
            .setlist()
            .items(SetSectionWords::PATTERNS)
            .iter()
            .filter(|(_, item)| matches!(item, Item::Pattern(pattern) if pattern.get(&TRACK_TYPE) == kind))
            .map(|(name, _)| name.clone())
            .collect();
        sorted_names(&names)
    }

    /// Puts a clip playing a pattern in an empty cell.
    pub fn add_clip(&mut self, cell: ArrangeCell, pattern: &str) -> Result<(), String> {
        let clip = ClipSlot::playing(pattern).map_err(ValueError::into_message)?;
        self.put_clip(cell.scene, cell.track, clip)
    }

    /// Puts a clip of a new blank pattern, grouped by the track and written for its scale's length, in a cell; the
    /// pattern's name.
    pub fn add_blank_clip(&mut self, cell: ArrangeCell) -> Result<String, String> {
        let track = self.song().track_own_name(cell.track);
        let name = self.setlist().new_name(SetSectionWords::PATTERNS, &track);
        let kind = self.song().track_type(cell.track);
        let steps = self.new_pattern_steps();
        let blank =
            BlankPattern { name: &name, steps, group: Some(&track), kind, scale_length: None };
        self.add_blank_pattern(&blank)?;
        self.add_clip(cell, &name)?;
        let setlist = self.setlist();
        let length = pattern_scale(setlist, self.song(), &name)
            .filter(|_| !kind.is_drum())
            .map(|scale| scale_half_steps(setlist, &scale).len() as i64)
            .filter(|size| (MIN_SCALE_LENGTH..=MAX_SCALE_LENGTH).contains(size));
        if let Some(length) = length {
            self.change_set(|setlist| {
                // The program's own value, the length of the pattern's scale, so a refusal is not guarded against.
                let _ = setlist
                    .pattern_mut(&name)
                    .map(|pattern| pattern.set(&SCALE_LENGTH, Some(length)));
            });
        }
        Ok(name)
    }

    /// Puts a pattern dragged onto a cell: a clip playing it where the cell is empty, else the cell's clip plays it
    /// alone; refused onto a track of the other kind.
    pub fn drop_pattern(&mut self, cell: ArrangeCell, pattern: &str) -> Result<(), String> {
        let clip = ClipSlot::playing(pattern).map_err(ValueError::into_message)?;
        if !self.song().suits_track(self.setlist(), &clip, cell.track) {
            return Err(messages::MSG_PASTE_CLIP_AMONG_ITS_KIND.to_string());
        }
        match self.clip(cell.scene, cell.track) {
            Some(_) => self.write_clip_patterns(cell.scene, cell.track, vec![pattern.to_string()]),
            None => self.put_clip(cell.scene, cell.track, clip),
        }
    }
}
