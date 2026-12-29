// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The timeline of a scene's draws: what the steps of each of its clips draw, and the draws' values through the scene,
//! from where the scene before it left them.

use std::cell::RefCell;
use std::rc::Rc;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::{SetSectionWords, DRAW_NAMES};
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::pattern::rows::reads_draws;
use llamatron_model::objects::scene;
use llamatron_model::objects::setlist::{Item, Setlist};
use llamatron_model::objects::song::Song;

use crate::clip_player::ClipSlotPlayer;
use crate::error::Rendered;
use crate::realizer::{ClipLocation, SceneRepeat, SongRealizer};
use crate::registers::{
    draw_place, DrawAccess, DrawPositions, DrawSlots, StepDrawEvent, Timeline, Values,
};
use crate::units::DRAW_COUNT;

/// What the draws' seed adds, so that their random values draw apart from everything else.
pub(super) const REGISTER_SEED_OFFSET: i128 = 7;

/// The song's eight draws, AD first, as the song has them or blank.
pub(super) fn song_draws(song: &Song) -> Vec<DrawSlots> {
    DRAW_NAMES.iter().map(|name| DrawSlots::of(&song.draw(name))).collect()
}

/// Whether playing any song of a set can take a draw: whether a pattern uses or resets one.
pub(super) fn takes_draws(setlist: &Setlist) -> bool {
    setlist.items(SetSectionWords::PATTERNS).iter().any(|(_, item)| match item {
        Item::Pattern(pattern) => {
            let mut read = pattern.present_rows().filter(|(row, _)| reads_draws(row));
            read.any(|(_, values)| {
                values.iter().any(|value| {
                    !value.is_null() && *value != Data::Bool(false) && *value != Data::Whole(0)
                })
            })
        }
        _ => false,
    })
}

/// The places of the draws named, each once, in order.
fn draw_places(names: &[String]) -> Vec<usize> {
    let mut places: Vec<usize> = names.iter().filter_map(|name| draw_place(name)).collect();
    places.sort();
    places.dedup();
    places
}

/// Reset the draws a scene names to reset, on the scene's first play.
fn reset_on_first_play(draws: &mut DrawPositions, written: &SceneRepeat<'_>) {
    if !written.first_play {
        return;
    }
    let named = draw_places(&written.scene.get(&scene::RESET_DRAWS));
    for name in named {
        draws.reset(name);
    }
}

impl<'a> SongRealizer<'a> {
    /// The draws' values through a written-out scene: a scene starts where the one before left them, the draws it resets on
    /// its first play sent back to their start; a scene before it that can't be played changes nothing.
    pub(crate) fn draw_timeline(&self, scene: &SceneRepeat<'a>) -> Rendered<Rc<Timeline>> {
        if let Some(found) = self.draw_cache.timelines.get(&scene.number) {
            return Ok(found);
        }
        let mut values: Values = [0; DRAW_COUNT];
        let mut draws = self.uses_draws.then(|| DrawPositions::new(Rc::clone(&self.draws)));
        for written in &self.scenes[..scene.number as usize] {
            let known = self.draw_cache.timelines.get(&written.number);
            let timeline = match known {
                Some(timeline) => timeline,
                None => {
                    let mut start = values;
                    if let Some(draws) = &mut draws {
                        reset_on_first_play(draws, written);
                        start = draws.values();
                    }
                    match self.timeline_of(written, start, draws.as_ref()) {
                        Ok(timeline) => {
                            let timeline = Rc::new(timeline);
                            self.draw_cache.timelines.put(written.number, Rc::clone(&timeline));
                            timeline
                        }
                        Err(problem) if written.number == scene.number => return Err(problem),
                        Err(_) => continue,
                    }
                }
            };
            values = timeline.end_values();
            draws = timeline.end_draws().cloned();
        }
        self.draw_cache.timelines.get(&scene.number).ok_or_else(|| Self::cannot_be_played(scene))
    }

    /// A scene's draws' values from where they start, from the draws its clips take.
    fn timeline_of(
        &self,
        scene: &SceneRepeat<'a>,
        start: Values,
        draws: Option<&DrawPositions>,
    ) -> Rendered<Timeline> {
        let changes = self.scene_changes(scene)?;
        Ok(self.draw_cache.timeline_from(start, &changes, draws))
    }

    /// Every change the steps of a scene's clips make before the scene's end, since a looping clip's step at the end
    /// itself is not heard.
    fn scene_changes(&self, scene: &SceneRepeat<'a>) -> Rendered<Vec<StepDrawEvent>> {
        if !self.changes_registers {
            return Ok(Vec::new());
        }
        let length = self.scene_length(scene)?;
        let mut changes = Vec::new();
        for track in scene.scene.track_ids() {
            let counted = self.counted_draws(scene, track)?;
            changes.extend(counted.into_iter().filter(|change| change.time < length));
        }
        Ok(changes)
    }

    /// What the steps of a track's clip in a scene draw, the clip played without grabs or the draws' values.
    fn counted_draws(
        &self,
        scene: &SceneRepeat<'a>,
        track: TrackId,
    ) -> Rendered<Vec<StepDrawEvent>> {
        if let Some(found) = self.draw_cache.counted.get(&(scene.number, track)) {
            return Ok(found);
        }
        let Some(clip_slot) = scene.scene.clip_slot(track) else {
            return Ok(Vec::new());
        };
        let registers = DrawAccess::Recorder {
            place: self.track_index(track),
            changes: RefCell::new(Vec::new()),
        };
        ClipSlotPlayer::new(self, ClipLocation { scene, track }, clip_slot, &registers).play()?;
        let counted = registers.recorded_changes();
        self.draw_cache.counted.put((scene.number, track), counted.clone());
        Ok(counted)
    }
}
