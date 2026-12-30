// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How many bars a scene of the song and a clip of it play, worked out without playing, which their ramps take place in.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::Rational;
use llamatron_model::objects::clip;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;

use crate::realizer::{SceneRepeat, SongRealizer};

/// The lengths of a song's scenes and clips, in bars of its time signature.
pub struct PlayedBars<'a> {
    realizer: SongRealizer<'a>,
}

impl<'a> PlayedBars<'a> {
    pub fn new(setlist: &'a Setlist, song: &'a Song) -> PlayedBars<'a> {
        PlayedBars { realizer: SongRealizer::new(setlist, song, None).looping_scenes_go_round() }
    }

    /// The first play of a scene of the song, by its place.
    fn first_play(&self, scene: usize) -> Option<&SceneRepeat<'a>> {
        let first = *self.realizer.rows_of_scene(scene).first()?;
        self.realizer.scenes.get(first)
    }

    fn bars(&self, length: Rational) -> Rational {
        length / self.realizer.time_signature().bar_length()
    }

    /// How long a scene plays, every repeat of it together; none where it could not play.
    pub fn of_scene(&self, scene: usize) -> Option<Rational> {
        let length = self.realizer.launch_length(self.first_play(scene)?).ok()?;
        Some(self.bars(length))
    }

    /// How long a track's clip plays in one play of its scene: its repeats, or where it loops as long as the scene; none
    /// where it could not play.
    pub fn of_clip(&self, scene: usize, track: TrackId) -> Option<Rational> {
        let scene = self.first_play(scene)?;
        let is_looping = scene.scene.clip_slot(track)?.get(&clip::LOOP);
        let length = if is_looping {
            self.realizer.scene_length(scene)
        } else {
            self.realizer.played_once(scene, track)
        };
        Some(self.bars(length.ok()?))
    }
}
