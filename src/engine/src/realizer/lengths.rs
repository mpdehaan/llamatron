// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How many seconds each scene and the whole current song last, worked out without playing, as playing times them: a
//! scene in which every clip loops lasting its longest clip played once.

use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;

use crate::realizer::SongRealizer;

/// Each written-out scene's seconds, none where it could not play, and the written-out scenes of each of the song's.
pub struct Lengths {
    written: Vec<Option<f64>>,
    rows: Vec<Vec<usize>>,
}

impl Lengths {
    pub fn estimate(setlist: &Setlist, song: &Song) -> Lengths {
        let realizer = SongRealizer::new(setlist, song, None).looping_scenes_go_round();
        let rows = (0..song.scenes().len()).map(|index| realizer.rows_of_scene(index)).collect();
        Lengths { written: realizer.written_scene_seconds(), rows }
    }

    /// The seconds of some written-out scenes together; none where any could not play.
    fn all_or_none(&self, mut rows: impl Iterator<Item = usize>) -> Option<f64> {
        rows.try_fold(0.0, |total, row| Some(total + self.written.get(row).copied().flatten()?))
    }

    /// How long a scene of the song lasts, every repeat together.
    pub fn scene_seconds(&self, index: usize) -> Option<f64> {
        self.all_or_none(self.rows.get(index)?.iter().copied())
    }

    /// How long the song lasts.
    pub fn song_seconds(&self) -> Option<f64> {
        self.all_or_none(0..self.written.len())
    }
}
