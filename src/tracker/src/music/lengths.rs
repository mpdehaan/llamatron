// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Estimates how many seconds each scene and clip of the current song lasts.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_engine::realizer::estimates::SceneEstimate;
use llamatron_engine::realizer::SongRealizer;
use llamatron_model::objects::scene;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;
use llamatron_strings::messages;

use crate::prelude::*;

pub(crate) struct Lengths {
    plays: Vec<SceneEstimate>,
    play_ranges: Vec<std::ops::Range<usize>>,
}

impl Lengths {
    pub(crate) fn estimate(setlist: &Setlist, song: &Song) -> Lengths {
        let mut play_ranges = Vec::new();
        let mut start = 0;
        for scene in song.scenes() {
            let repeat = scene.get(&scene::REPEAT).max(0) as usize;
            play_ranges.push(start..start + repeat);
            start += repeat;
        }
        Lengths { plays: SongRealizer::new(setlist, song, None).estimate(), play_ranges }
    }

    fn all_or_none(values: impl Iterator<Item = Option<f64>>) -> Option<f64> {
        let mut total = 0.0;
        for value in values {
            total += value?;
        }
        Some(total)
    }

    pub(crate) fn scene_seconds(&self, index: usize) -> Option<f64> {
        let play_indexes = self.play_ranges.get(index)?.clone();
        Self::all_or_none(
            play_indexes.map(|play_index| self.plays.get(play_index).and_then(|play| play.seconds)),
        )
    }

    pub(crate) fn longest_scene_seconds(&self) -> Option<f64> {
        (0..self.play_ranges.len()).filter_map(|index| self.scene_seconds(index)).reduce(f64::max)
    }

    /// The first play only, because the lengths of clips are compared with it.
    pub(crate) fn scene_play_seconds(&self, index: usize) -> Option<f64> {
        let first = self.play_ranges.get(index)?.start;
        self.plays.get(first).and_then(|play| play.seconds)
    }

    pub(crate) fn clip_seconds(&self, index: usize, track: &str) -> Option<f64> {
        let first = self.play_ranges.get(index)?.start;
        self.plays
            .get(first)?
            .clips
            .iter()
            .find(|(found, _)| found == track)
            .map(|(_, seconds)| *seconds)
    }

    pub(crate) fn scene_problem(&self, index: usize) -> Option<String> {
        let play_indexes = self.play_ranges.get(index)?.clone();
        play_indexes
            .filter_map(|play_index| self.plays.get(play_index))
            .find_map(|play| play.problem.clone())
    }

    pub(crate) fn song_seconds(&self) -> Option<f64> {
        Self::all_or_none(self.plays.iter().map(|play| play.seconds))
    }
}

pub(crate) fn problem_line(lengths: &Lengths, index: usize, width: usize) -> Option<Text> {
    let problem = lengths.scene_problem(index)?;
    let mut line = Text::plain(&named(
        messages::MSG_PROBLEM_NOTE,
        &[(fill::PROBLEM, problem.as_str().into())],
    ));
    line.truncate(width);
    Some(line)
}
