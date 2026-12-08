// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Changes a clip's settings, and keeps together the ones that depend on each other.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::defaults::DEFAULT_MORPH_STYLE;
use llamatron_names::file_format::{ClipSlotSetting, PatternSetting};
use llamatron_strings::errors;

use crate::document::patterns::BlankPattern;
use crate::document::Document;

pub struct NewClipPattern<'a> {
    pub name: &'a str,
    pub steps: i64,
}

impl Document {
    /// None means that the clip plays once. A clip that does not repeat cannot morph, so its morph
    /// is removed.
    pub fn set_clip_repeat(&mut self, index: usize, track: &str, repeat: Option<Data>) {
        let repeats = repeat.is_some();
        let mut settings = vec![(ClipSlotSetting::REPEAT, repeat)];
        if !repeats {
            settings.push((ClipSlotSetting::MORPH_TO, None));
            settings.push((ClipSlotSetting::MORPH_STYLE, None));
        }
        self.write_clip_settings(index, track, settings);
    }

    /// Writes the pattern and the direction together, because a file with only one of them is
    /// refused.
    pub fn set_clip_morph_to(&mut self, index: usize, track: &str, pattern: Option<Data>) {
        let morphs = pattern.is_some();
        let direction = morphs.then(|| self.clip_morph_direction(index, track));
        let settings = vec![
            (ClipSlotSetting::MORPH_TO, pattern),
            (ClipSlotSetting::MORPH_STYLE, direction),
        ];
        self.write_clip_settings(index, track, settings);
    }

    fn clip_morph_direction(&self, index: usize, track: &str) -> Data {
        let scene = self.song().scenes().get(index);
        let clip = scene.and_then(|scene| scene.clip_slot(track));
        let settings = clip.and_then(|clip| clip.stored_value(ClipSlotSetting::MORPH_STYLE));
        match settings {
            Some(direction) if !direction.is_null() => direction.clone(),
            _ => Data::text(DEFAULT_MORPH_STYLE),
        }
    }

    pub fn clip_patterns(&self, index: usize, track: &str) -> Vec<String> {
        let scene = self.song().scenes().get(index);
        let clip = scene.and_then(|scene| scene.clip_slot(track));
        let settings = clip.and_then(|clip| clip.stored_value(ClipSlotSetting::PATTERNS));
        let names = settings.and_then(Data::as_list).unwrap_or(&[]);
        names.iter().map(Data::as_written).collect()
    }

    fn write_clip_patterns(&mut self, index: usize, track: &str, names: &[String]) {
        let list = Data::List(names.iter().map(|name| Data::text(name)).collect());
        self.write_clip_settings(index, track, vec![(ClipSlotSetting::PATTERNS, Some(list))]);
    }

    pub fn add_clip_pattern(&mut self, index: usize, track: &str, name: &str) {
        let mut names = self.clip_patterns(index, track);
        names.push(name.to_string());
        self.write_clip_patterns(index, track, &names);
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
        self.write_clip_patterns(index, track, &names);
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

    fn write_clip_settings(
        &mut self,
        index: usize,
        track: &str,
        settings: Vec<(&'static str, Option<Data>)>,
    ) {
        let song = self.current_song_name().to_string();
        self.change_set(|setlist| {
            let Some(song) = setlist.song_mut(&song) else {
                return;
            };
            for (setting, value) in settings {
                if let Some(clip) = song
                    .scene_mut(index)
                    .and_then(|scene| scene.clip_slot_mut(track))
                {
                    clip.set_written(setting, value);
                }
            }
        });
    }

    fn grabbed_track(&self, index: usize, track: &str) -> Option<&str> {
        let scene = self.song().scenes().get(index)?;
        let clip = scene.clip_slot(track)?;
        clip.stored_value(ClipSlotSetting::GRAB_TRACK)?.as_str()
    }

    pub fn grab_circle(&self, index: usize, track: &str, other: &str) -> Option<Vec<String>> {
        let mut circle = vec![track.to_string(), other.to_string()];
        let mut current = other;
        loop {
            let next = self.grabbed_track(index, current)?;
            if next == track {
                circle.push(track.to_string());
                return Some(circle);
            }
            if circle.iter().any(|each| each == next) {
                return None;
            }
            circle.push(next.to_string());
            current = next;
        }
    }
}
