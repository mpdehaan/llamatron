// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Puts, pastes, moves and removes the clips in Arrange's cells, as its edits make them: a clip goes only onto a track
//! of its patterns' kind, and loses a grab that would go round in a circle where it lands.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::value_error::ValueError;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::clip::{self, ClipSlot};
use llamatron_model::objects::pattern::{MAX_SCALE_LENGTH, MIN_SCALE_LENGTH, SCALE_LENGTH};
use llamatron_model::objects::setlist::Item;
use llamatron_model::objects::track_type::TRACK_TYPE;
use llamatron_strings::messages;

use crate::document::patterns::BlankPattern;
use crate::document::settings::sorted_names;
use crate::document::Document;
use crate::music::patterns::{pattern_scale, scale_half_steps};
use crate::prelude::*;

/// A cell of Arrange: a scene, by its place, and a track, by its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArrangeCell<'a> {
    pub scene: usize,
    pub track: &'a str,
}

impl Document {
    pub(super) fn clip(&self, index: usize, track: &str) -> Option<ClipSlot> {
        self.song().scenes().get(index)?.clip_slot(track).cloned()
    }

    /// Puts a clip in a cell in place of the one there, or after the scene's others where there is none; refused, and
    /// nothing changed, where the clip names something the set does not hold.
    pub fn put_clip(&mut self, index: usize, track: &str, clip: ClipSlot) -> Result<(), String> {
        let song = self.current_song_name().to_string();
        let mut changed = self.setlist().clone();
        if let Some(found) = changed.song_mut(&song) {
            found.replace_or_add_clip(index, track, clip);
        }
        changed.check_references()?;
        self.change_set(|setlist| *setlist = changed);
        Ok(())
    }

    /// Takes the clip out of a cell, to be pasted; none where the cell is empty.
    pub fn take_clip(&mut self, cell: ArrangeCell<'_>) -> Option<ClipSlot> {
        let clip = self.clip(cell.scene, cell.track)?;
        self.remove_clip(cell.scene, cell.track);
        Some(clip)
    }

    pub fn remove_clip(&mut self, index: usize, track: &str) {
        let song = self.current_song_name().to_string();
        self.change_set(|setlist| {
            if let Some(found) = setlist.song_mut(&song) {
                found.take_clip(index, track);
            }
        });
    }

    /// The patterns a clip on a track may play, those of the track's kind, by name.
    pub fn patterns_for_track(&self, track: &str) -> Vec<String> {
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
    pub fn add_clip(&mut self, cell: ArrangeCell<'_>, pattern: &str) -> Result<(), String> {
        let clip = ClipSlot::playing(pattern).map_err(ValueError::into_message)?;
        self.put_clip(cell.scene, cell.track, clip)
    }

    /// Puts a clip of a new blank pattern, grouped by the track and written for its scale's length, in a cell; the
    /// pattern's name.
    pub fn add_blank_clip(&mut self, cell: ArrangeCell<'_>) -> Result<String, String> {
        let name = self.new_name(SetSectionWords::PATTERNS, cell.track);
        let kind = self.song().track_type(cell.track);
        let steps = self.new_pattern_steps();
        let blank =
            BlankPattern { name: &name, steps, group: Some(cell.track), kind, scale_length: None };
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

    /// Whether a clip's patterns are of a track's kind.
    fn suits_track(&self, clip: &ClipSlot, track: &str) -> bool {
        let pattern = self.setlist().pattern(&clip.first_pattern_name());
        let kind = self.song().track_type(track);
        pattern.is_none_or(|pattern| pattern.get(&TRACK_TYPE) == kind)
    }

    /// Whether a clip in a cell grabbing another track would go round in a circle, the track itself among them.
    fn grab_circles(&self, cell: ArrangeCell<'_>, grab: &str) -> bool {
        grab == cell.track || self.song().grab_circle(cell.scene, cell.track, grab).is_some()
    }

    /// A clip as it lands in a cell: its grab dropped where it would go round in a circle there, and what is then said.
    fn landed(&self, mut clip: ClipSlot, cell: ArrangeCell<'_>) -> (ClipSlot, Option<String>) {
        let dropped = clip.own(&clip::GRAB_TRACK).filter(|grab| self.grab_circles(cell, grab));
        let said = dropped.map(|track| {
            clip.unset(&clip::GRAB_TRACK);
            named(messages::MSG_PASTED_WITHOUT_GRAB, &[(fill::TRACK, track.as_str().into())])
        });
        (clip, said)
    }

    /// Pastes a copy of a clip into a cell; refused onto a track of the other kind. What is said of a grab dropped.
    pub fn paste_clip(
        &mut self,
        cell: ArrangeCell<'_>,
        clip: &ClipSlot,
    ) -> Result<Option<String>, String> {
        if !self.suits_track(clip, cell.track) {
            return Err(messages::MSG_PASTE_CLIP_AMONG_ITS_KIND.to_string());
        }
        let (clip, said) = self.landed(clip.clone(), cell);
        self.put_clip(cell.scene, cell.track, clip)?;
        Ok(said)
    }

    /// Puts a pattern dragged onto a cell: a clip playing it where the cell is empty, else the cell's clip plays it
    /// alone; refused onto a track of the other kind.
    pub fn drop_pattern(&mut self, cell: ArrangeCell<'_>, pattern: &str) -> Result<(), String> {
        let clip = ClipSlot::playing(pattern).map_err(ValueError::into_message)?;
        if !self.suits_track(&clip, cell.track) {
            return Err(messages::MSG_PASTE_CLIP_AMONG_ITS_KIND.to_string());
        }
        match self.clip(cell.scene, cell.track) {
            Some(_) => self.write_clip_patterns(cell.scene, cell.track, vec![pattern.to_string()]),
            None => self.put_clip(cell.scene, cell.track, clip),
        }
    }

    /// Moves a clip cut from its cell into an empty one; refused onto a filled cell or a track of the other kind. What
    /// is said of a grab dropped.
    pub fn move_clip(
        &mut self,
        from: ArrangeCell<'_>,
        to: ArrangeCell<'_>,
    ) -> Result<Option<String>, String> {
        if self.clip(to.scene, to.track).is_some() {
            return Err(messages::MSG_PASTE_NEEDS_AN_EMPTY_CELL.to_string());
        }
        let Some(clip) = self.clip(from.scene, from.track) else {
            return Ok(None);
        };
        if !self.suits_track(&clip, to.track) {
            return Err(messages::MSG_PASTE_CLIP_AMONG_ITS_KIND.to_string());
        }
        let (clip, said) = self.landed(clip, to);
        let song = self.current_song_name().to_string();
        self.change_set(|setlist| {
            if let Some(found) = setlist.song_mut(&song) {
                found.take_clip(from.scene, from.track);
                found.put_clip(to.scene, to.track, clip);
            }
        });
        Ok(said)
    }
}
