// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The rules of a clip's settings that hold whichever page writes them: a clip that no longer repeats loses its morph,
//! a morph is written with its direction and taken away with it, a grab never goes round in a circle, a clip plays at
//! least one pattern, and a new pattern made for a clip is of the kind its first pattern is.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::defaults::DEFAULT_MORPH_STYLE;
use llamatron_model::schema::tables::file_format::ClipSlotSetting;
use llamatron_names::file_format::PatternSetting;
use llamatron_strings::errors;

use crate::document::patterns::BlankPattern;
use crate::document::Document;

/// A new pattern to make for a clip: its name and its steps.
pub struct NewClipPattern<'a> {
    pub name: &'a str,
    pub steps: i64,
}

impl Document {
    /// Store how many times the clip on a track in a scene of the current song repeats, None for once; a clip that no
    /// longer repeats loses its morph, in the same change.
    pub fn set_clip_repeat(&mut self, index: usize, track: &str, repeat: Option<Data>) {
        let repeats = repeat.is_some();
        let mut written = vec![(ClipSlotSetting::REPEAT, repeat)];
        if !repeats {
            written.push((ClipSlotSetting::MORPH_TO, None));
            written.push((ClipSlotSetting::MORPH_STYLE, None));
        }
        self.write_clip_settings(index, track, written);
    }

    /// Store the pattern the clip on a track in a scene of the current song morphs to, in one change with the morph's
    /// direction, since a file holding one without the other is refused: a clip given a pattern keeps the direction
    /// it has or takes the first, and none takes the direction away.
    pub fn set_clip_morph_to(&mut self, index: usize, track: &str, pattern: Option<Data>) {
        let morphs = pattern.is_some();
        let direction = morphs.then(|| self.clip_morph_direction(index, track));
        let written = vec![
            (ClipSlotSetting::MORPH_TO, pattern),
            (ClipSlotSetting::MORPH_STYLE, direction),
        ];
        self.write_clip_settings(index, track, written);
    }

    /// The direction the clip on a track in a scene of the current song morphs in: the one written, else the first.
    fn clip_morph_direction(&self, index: usize, track: &str) -> Data {
        let scene = self.song().scenes().get(index);
        let clip = scene.and_then(|scene| scene.get_clip_slot(track));
        let written = clip.and_then(|clip| clip.get_written(ClipSlotSetting::MORPH_STYLE));
        match written {
            Some(direction) if !direction.is_null() => direction.clone(),
            _ => Data::text(DEFAULT_MORPH_STYLE),
        }
    }

    /// The patterns the clip on a track in a scene of the current song plays, in its list's order.
    pub fn clip_patterns(&self, index: usize, track: &str) -> Vec<String> {
        let scene = self.song().scenes().get(index);
        let clip = scene.and_then(|scene| scene.get_clip_slot(track));
        let written = clip.and_then(|clip| clip.get_written(ClipSlotSetting::PATTERNS));
        let names = written.and_then(Data::as_list).unwrap_or(&[]);
        names.iter().map(Data::as_written).collect()
    }

    /// Store the patterns the clip plays, in their order.
    fn write_clip_patterns(&mut self, index: usize, track: &str, names: &[String]) {
        let list = Data::List(names.iter().map(|name| Data::text(name)).collect());
        self.write_clip_settings(index, track, vec![(ClipSlotSetting::PATTERNS, Some(list))]);
    }

    /// Put a pattern the set has at the end of the clip's list.
    pub fn add_clip_pattern(&mut self, index: usize, track: &str, name: &str) {
        let mut names = self.clip_patterns(index, track);
        names.push(name.to_string());
        self.write_clip_patterns(index, track, &names);
    }

    /// Take the pattern at a place out of the clip's list, which deletes no pattern; the last one stays, since a clip
    /// plays something, and the refusal says so.
    pub fn remove_clip_pattern(
        &mut self,
        index: usize,
        track: &str,
        place: usize,
    ) -> Result<(), &'static str> {
        let mut names = self.clip_patterns(index, track);
        if names.len() <= 1 {
            return Err(errors::ERR_CLIP_NEEDS_A_PATTERN);
        }
        names.remove(place);
        self.write_clip_patterns(index, track, &names);
        Ok(())
    }

    /// Make a pattern of empty steps of the kind the clip's first pattern is, a drum pattern or one written for the
    /// same scale length, listed in the group of the clip's track, and put it at the end of the clip's list; a name
    /// taken is refused. A clip with no pattern is left as it is.
    pub fn add_new_clip_pattern(
        &mut self,
        index: usize,
        track: &str,
        new: &NewClipPattern<'_>,
    ) -> Result<(), String> {
        let names = self.clip_patterns(index, track);
        let first = names.first();
        let first = first.and_then(|first| self.get_setlist().get_pattern(first));
        let Some(first) = first.cloned() else {
            return Ok(());
        };
        let scale_length = first.get_written(PatternSetting::SCALE_LENGTH);
        let blank = BlankPattern {
            name: new.name,
            steps: new.steps,
            group: Some(track),
            drum: first.is_drum(),
            scale_length: scale_length.and_then(Data::as_i64),
        };
        self.add_blank_pattern(&blank)?;
        self.add_clip_pattern(index, track, new.name);
        Ok(())
    }

    /// Write settings of the clip on a track in a scene of the current song, as one change of the set.
    fn write_clip_settings(
        &mut self,
        index: usize,
        track: &str,
        written: Vec<(&'static str, Option<Data>)>,
    ) {
        let song = self.get_current_song_name().to_string();
        self.change_set(|setlist| {
            let Some(song) = setlist.get_song_mut(&song) else {
                return;
            };
            for (setting, value) in written {
                song.set_clip_written(index, track, setting, value);
            }
        });
    }

    /// The track the clip on a track in a scene of the current song grabs from, where it grabs.
    fn grabbed_track(&self, index: usize, track: &str) -> Option<&str> {
        let scene = self.song().scenes().get(index)?;
        let clip = scene.get_clip_slot(track)?;
        clip.get_written(ClipSlotSetting::GRAB_TRACK)?.as_str()
    }

    /// The circle the clip on a track in a scene of the current song would make by grabbing from another track, the
    /// tracks in order from the clip's own back to it, or None where the grabs end without coming back.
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
