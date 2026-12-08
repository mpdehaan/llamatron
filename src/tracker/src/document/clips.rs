// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Changes a clip's settings through the clip's own setters, which keep together the ones that depend on each other.

use llamatron_description::refusal::Refusal;
use llamatron_model::file::data::Data;
use llamatron_model::objects::clip::ClipSlot;
use llamatron_names::file_format::PatternSetting;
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
        track: &str,
        change: impl FnOnce(&mut ClipSlot) -> Result<(), Refusal>,
    ) -> Result<(), Refusal> {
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

    /// None means that the clip plays once; the clip takes its morph out with its repeat, since a clip that does
    /// not repeat cannot morph.
    pub fn set_clip_repeat(&mut self, index: usize, track: &str, repeat: Option<Data>) {
        let repeat = repeat.and_then(|repeat| repeat.as_i64());
        // The count comes from the Repeat field's own range, so the clip's check passes it.
        let _ = self.change_clip(index, track, |clip| clip.set_repeat(repeat));
    }

    /// The clip keeps its morph's target and direction together, the direction its own or the default.
    pub fn set_clip_morph_to(&mut self, index: usize, track: &str, pattern: Option<Data>) {
        let pattern = pattern.and_then(|pattern| pattern.as_text());
        // The target is one of the song's patterns, which the field offers, so the clip's check passes it.
        let _ = self.change_clip(index, track, |clip| clip.set_morph_to(pattern));
    }

    pub fn clip_patterns(&self, index: usize, track: &str) -> Vec<String> {
        let scene = self.song().scenes().get(index);
        let clip = scene.and_then(|scene| scene.clip_slot(track));
        clip.map(ClipSlot::pattern_names).unwrap_or_default()
    }

    fn write_clip_patterns(&mut self, index: usize, track: &str, names: Vec<String>) {
        // The names are the clip's own and one of the set's patterns, so the clip's check passes them.
        let _ = self.change_clip(index, track, |clip| clip.set_patterns(Some(names)));
    }

    pub fn add_clip_pattern(&mut self, index: usize, track: &str, name: &str) {
        let mut names = self.clip_patterns(index, track);
        names.push(name.to_string());
        self.write_clip_patterns(index, track, names);
    }

    /// Refuses to remove the last one, because a clip must play something.
    pub fn remove_clip_pattern(
        &mut self,
        index: usize,
        track: &str,
        position: usize,
    ) -> Result<(), &'static str> {
        let mut names = self.clip_patterns(index, track);
        if names.len() <= 1 {
            return Err(errors::ERR_CLIP_NEEDS_A_PATTERN);
        }
        names.remove(position);
        self.write_clip_patterns(index, track, names);
        Ok(())
    }

    pub fn add_new_clip_pattern(
        &mut self,
        index: usize,
        track: &str,
        new: &NewClipPattern<'_>,
    ) -> Result<(), String> {
        let names = self.clip_patterns(index, track);
        let first = names.first();
        let first = first.and_then(|first| self.setlist().pattern(first));
        let Some(first) = first.cloned() else {
            return Ok(());
        };
        let scale_length = first.stored_value(PatternSetting::SCALE_LENGTH);
        let blank = BlankPattern {
            name: new.name,
            steps: new.steps,
            group: Some(track),
            kind: first.kind(),
            scale_length: scale_length.and_then(Data::as_i64),
        };
        self.add_blank_pattern(&blank)?;
        self.add_clip_pattern(index, track, new.name);
        Ok(())
    }

    fn grabbed_track(&self, index: usize, track: &str) -> Option<String> {
        let scene = self.song().scenes().get(index)?;
        scene.clip_slot(track)?.grab_track()
    }

    pub fn grab_circle(&self, index: usize, track: &str, other: &str) -> Option<Vec<String>> {
        let mut circle = vec![track.to_string(), other.to_string()];
        let mut current = other.to_string();
        loop {
            let next = self.grabbed_track(index, &current)?;
            if next == track {
                circle.push(track.to_string());
                return Some(circle);
            }
            if circle.contains(&next) {
                return None;
            }
            circle.push(next.clone());
            current = next;
        }
    }
}
