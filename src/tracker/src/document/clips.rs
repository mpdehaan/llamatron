// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The rules of a clip's settings that hold whichever page writes them: a clip that no longer repeats loses its morph,
//! a morph is written with its direction and taken away with it, and a grab never goes round in a circle.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::defaults::DEFAULT_MORPH_STYLE;
use llamatron_model::schema::tables::file_format::ClipSlotSetting;

use crate::document::Document;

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
