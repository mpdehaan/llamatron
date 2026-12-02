// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a scene's Draws are decided: which of its clips a statement can cut short, the timeline of what every clip
//! draws, and the lengths its clips and the scene come to, found by playing where nothing else settles them.

use std::cell::RefCell;
use std::rc::Rc;

use llamatron_math::{MersenneTwister, Rational, Seed};
use llamatron_model::file::data::Data;
use llamatron_model::objects::setlist::{Item, Setlist};
use llamatron_model::objects::song::Song;
use llamatron_model::schema::tables::file_format::{SceneSetting, Section, DRAW_NAMES};
use llamatron_model::schema::tables::rows::ROW_DESCRIPTIONS;
use llamatron_names::{file_format, fill, problem_keys};
use llamatron_strings::errors;

use crate::clip::Clip;
use crate::clip_player::{draws_named, ClipSlotPlayer};
use crate::error::{refused, Rendered};
use crate::realizer::{ClipAt, SongRealizer, WrittenScene};
use crate::registers::{Change, Draw, DrawPlay, Registers, Timeline, Values};
use crate::render_cache::{CountingRun, Guess};
use crate::units::DRAW_COUNT;

/// What the draws' seed adds, so that their random values draw apart from everything else.
pub(super) const REGISTER_SEED_OFFSET: i128 = 7;

/// The row naming a Stop's register, which says a step holds one.
const STOP_REGISTER_ROW: &str = file_format::Row::STOP_C1;

/// The row naming a Restart's register, which says a step holds one.
const RESTART_REGISTER_ROW: &str = file_format::Row::RESTART_C1;

/// What deciding a scene works from: the scene, the draws' values at its start and how the song draws them, the tracks
/// whose clips end the scene and those that fill it, the lengths fixed without playing, and where the draws' random
/// values start each round.
struct Deciding<'s, 'a> {
    scene: &'s WrittenScene<'a>,
    start: Values,
    draws: Option<&'s DrawPlay>,
    ending: &'s [&'s str],
    filling: &'s [&'s str],
    fixed: &'s [Rational],
    drawn: MersenneTwister,
}

/// The song's eight draws, AD first, as the song holds them or blank.
pub(super) fn song_draws(song: &Song) -> Vec<Draw> {
    DRAW_NAMES
        .iter()
        .map(|name| {
            Draw::of(
                song.draws()
                    .iter()
                    .find(|(found, _)| found == name)
                    .map(|(_, draw)| draw.to_data())
                    .as_ref(),
            )
        })
        .collect()
}

/// Whether playing any song of a set can take a draw: a pattern that uses a draw or holds a statement, which reads one, or a
/// song whose draw holding a value redraws in conditions.
pub(super) fn takes_draws(setlist: &Setlist) -> bool {
    let patterns = setlist
        .items(Section::PATTERNS)
        .iter()
        .any(|(_, item)| match item {
            Item::Pattern(pattern) => ROW_DESCRIPTIONS
                .iter()
                .filter(|described| described.reads_draws)
                .map(|described| described.name)
                .any(|row| {
                    pattern.row(row).is_some_and(|values| {
                        values.iter().any(|value| {
                            !value.is_null()
                                && *value != Data::Bool(false)
                                && *value != Data::Whole(0)
                        })
                    })
                }),
            _ => false,
        });
    patterns
        || setlist
            .items(Section::SONGS)
            .iter()
            .any(|(_, item)| match item {
                Item::Song(song) => song_draws(song)
                    .iter()
                    .any(|draw| draw.redraws_in_conditions && !draw.filled_places().is_empty()),
                _ => false,
            })
}

/// Reset the draws a scene names to reset, on the scene's first play.
fn reset_on_first_play(draws: &mut DrawPlay, written: &WrittenScene<'_>) {
    if !written.first_play {
        return;
    }
    let named = written
        .scene
        .get_written(SceneSetting::RESET_DRAWS)
        .map(draws_named)
        .unwrap_or_default();
    for name in named {
        draws.reset(name);
    }
}

impl<'a> SongRealizer<'a> {
    /// The moments in a written-out row at which a draw drew, in whole notes from the row's start, with where every draw
    /// then stood.
    pub fn draw_moments(
        &self,
        place: usize,
    ) -> Rendered<Vec<(Rational, crate::registers::DrawPlaces)>> {
        let Some(scene) = self.scenes.get(place) else {
            return Ok(Vec::new());
        };
        Ok(self.draw_timeline(scene)?.draw_moments().to_vec())
    }

    /// Which of the song's draws a statement reading them draws from.
    pub fn redrawing(&self) -> [bool; DRAW_COUNT] {
        std::array::from_fn(|name| self.draws[name].redraws_in_conditions)
    }

    /// Whether a step of the pattern a track's clip plays in a scene can stop the clip or start the pattern over.
    pub(super) fn cuts_passes(&self, scene: &WrittenScene<'_>, track: &str) -> bool {
        self.patterns_hold(scene, track, &[STOP_REGISTER_ROW, RESTART_REGISTER_ROW])
    }

    /// Whether a track's clip in a scene loops for as long as the scene lasts: a looping clip no step of its pattern can stop.
    pub fn fills_its_scene(&self, scene: &WrittenScene<'_>, track: &str) -> bool {
        scene
            .scene
            .get_clip_slot(track)
            .is_some_and(|clip| clip.loops())
            && !self.patterns_hold(scene, track, &[STOP_REGISTER_ROW])
    }

    fn patterns_hold(&self, scene: &WrittenScene<'_>, track: &str, rows: &[&str]) -> bool {
        let Some(clip_slot) = scene.scene.get_clip_slot(track) else {
            return false;
        };
        clip_slot
            .get_pattern_names()
            .iter()
            .filter_map(|name| self.setlist.get_pattern(name))
            .any(|pattern| {
                rows.iter().any(|row| {
                    pattern.row(row).is_some_and(|values| {
                        values
                            .iter()
                            .any(|value| !value.is_null() && *value != Data::Bool(false))
                    })
                })
            })
    }

    /// Whether any clip of a scene can be cut short by the draws, so that its length and its draws are found together.
    pub(super) fn is_settled_by_playing(&self, scene: &WrittenScene<'_>) -> bool {
        scene
            .scene
            .track_names()
            .iter()
            .any(|track| self.cuts_passes(scene, track))
    }

    /// The draws' values through a written-out scene: a scene starts where the one before left them, the draws it resets on
    /// its first play sent back to their start; a scene before it that can't be played changes nothing.
    pub fn draw_timeline(&self, scene: &WrittenScene<'a>) -> Rendered<Rc<Timeline>> {
        if let Some(found) = self.draw_cache.timeline(scene.number) {
            return Ok(found);
        }
        let mut values: Values = [0; DRAW_COUNT];
        let mut draws = self
            .uses_draws
            .then(|| DrawPlay::new(Rc::clone(&self.draws)));
        for written in &self.scenes[..scene.number as usize] {
            let known = self.draw_cache.timeline(written.number);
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
                            self.draw_cache
                                .cache_timeline(written.number, Rc::clone(&timeline));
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
        self.draw_cache
            .timeline(scene.number)
            .ok_or_else(|| Self::cannot_be_played(scene))
    }

    /// A scene's draws' values from where they start: found by playing where a statement can cut a clip of it short, and
    /// from the draws its clips take otherwise.
    fn timeline_of(
        &self,
        scene: &WrittenScene<'a>,
        start: Values,
        draws: Option<&DrawPlay>,
    ) -> Rendered<Timeline> {
        if self.is_settled_by_playing(scene) {
            return self.decide(scene, start, draws);
        }
        let changes = self.scene_changes(scene)?;
        Ok(self.draw_cache.timeline_from(start, &changes, draws))
    }

    /// Every change a scene's clips make before the scene ends, and at its very end those that draw: a step that stops its
    /// clip, ending the scene, takes its draws before its statements stop it.
    fn scene_changes(&self, scene: &WrittenScene<'a>) -> Rendered<Vec<Change>> {
        if !self.changes_registers {
            return Ok(Vec::new());
        }
        let length = self.scene_length(scene)?;
        let mut changes = Vec::new();
        for track in scene.scene.track_names() {
            let (_, counted) = self.counted_clip(scene, track)?;
            changes.extend(counted.into_iter().filter(|change| {
                change.time < length
                    || (change.time == length
                        && (!change.draws.is_empty() || !change.resets.is_empty()))
            }));
        }
        Ok(changes)
    }

    /// A track's clip in a scene played without grabs or the draws' values, and what its steps draw.
    fn counted_clip(&self, scene: &WrittenScene<'a>, track: &str) -> Rendered<CountingRun> {
        if let Some(found) = self.draw_cache.counting_run(scene.number, track) {
            return Ok(found);
        }
        if self.cuts_passes(scene, track) {
            if self.draw_cache.is_guessing(scene.number) {
                return self.tried(scene, track);
            }
            self.draw_timeline(scene)?;
            return self
                .draw_cache
                .counting_run(scene.number, track)
                .ok_or_else(|| Self::cannot_be_played(scene));
        }
        let Some(clip_slot) = scene.scene.get_clip_slot(track) else {
            return Ok((Clip::of(Vec::new(), None), Vec::new()));
        };
        let registers = Registers::Recorder {
            place: self.track_place(track),
            changes: RefCell::new(Vec::new()),
        };
        let clip =
            ClipSlotPlayer::new(self, ClipAt { scene, track }, clip_slot, &registers).play()?;
        let counted = (clip, registers.get_changes());
        self.draw_cache
            .cache_counting_run(scene.number, track, counted.clone());
        Ok(counted)
    }

    /// A clip the draws can cut short, played against the scene's draws as they are guessed so far, and what it draws.
    fn tried(&self, scene: &WrittenScene<'a>, track: &str) -> Rendered<CountingRun> {
        let place = self.track_place(track);
        let registers = match self.draw_cache.guess(scene.number) {
            Some(Guess::Solo {
                start,
                draws,
                chooser,
            }) => Registers::Solo {
                place,
                changes: RefCell::new(Vec::new()),
                values: RefCell::new(start),
                draws: RefCell::new(draws),
                chooser,
            },
            Some(Guess::Trial(timeline)) => Registers::Trial {
                place,
                changes: RefCell::new(Vec::new()),
                timeline,
            },
            None => {
                return Err(refused(
                    errors::ERR_SCENE_HAS_NO_GUESS,
                    &[(fill::SCENE, &scene.describe())],
                ))
            }
        };
        let Some(clip_slot) = scene.scene.get_clip_slot(track) else {
            return Ok((Clip::of(Vec::new(), None), Vec::new()));
        };
        let clip =
            ClipSlotPlayer::new(self, ClipAt { scene, track }, clip_slot, &registers).play()?;
        Ok((clip, registers.get_changes()))
    }

    /// How long each clip of a scene that no statement cuts short and that does not loop lasts, played once; where
    /// nothing in the scene ends, the scene is refused, or each of its clips goes round once, as any scene whose every
    /// clip loops.
    fn fixed_lengths(
        &self,
        scene: &WrittenScene<'a>,
        cut: &[&str],
        none_ending: bool,
    ) -> Rendered<Vec<Rational>> {
        let every: Vec<&str> = scene.scene.track_names();
        let mut fixed = Vec::new();
        for track in &every {
            let clip_slot = scene.scene.get_clip_slot(track);
            if !cut.contains(track) && !clip_slot.is_some_and(|clip| clip.loops()) {
                fixed.push(self.played_once(scene, track)?);
            }
        }
        if !(none_ending && fixed.is_empty()) {
            return Ok(fixed);
        }
        if !self.looping_scenes_go_round {
            return Err(refused(
                errors::ERR_RENDERER_EVERY_CLIP_LOOPS,
                &[(problem_keys::SCENE, &scene.describe())],
            ));
        }
        for track in &every {
            fixed.push(self.played_once(scene, track)?);
        }
        Ok(fixed)
    }

    /// The draws' values through a scene in which a step's statement can stop a clip or start a pattern over, finding how long
    /// its clips and the scene last: each such clip is played first as if no other track drew, the scene's timeline made from
    /// what every clip then draws, the clips played again reading it, and so on until a play changes nothing.
    fn decide(
        &self,
        scene: &WrittenScene<'a>,
        start: Values,
        draws: Option<&DrawPlay>,
    ) -> Rendered<Timeline> {
        let number = scene.number;
        let every: Vec<&str> = scene.scene.track_names();
        let cut: Vec<&str> = every
            .iter()
            .copied()
            .filter(|track| self.cuts_passes(scene, track))
            .collect();
        let ending: Vec<&str> = cut
            .iter()
            .copied()
            .filter(|track| !self.fills_its_scene(scene, track))
            .collect();
        let filling: Vec<&str> = cut
            .iter()
            .copied()
            .filter(|track| !ending.contains(track))
            .collect();
        let fixed = self.fixed_lengths(scene, &cut, ending.is_empty())?;
        let first = Guess::Solo {
            start,
            draws: draws.cloned().map(Box::new),
            chooser: Rc::new(RefCell::new(MersenneTwister::new(Seed::Whole(0)))),
        };
        let deciding = Deciding {
            scene,
            start,
            draws,
            ending: &ending,
            filling: &filling,
            fixed: &fixed,
            drawn: self.draw_cache.chooser_snapshot(),
        };
        let longest_fixed = fixed.iter().copied().max().unwrap_or(Rational::ZERO);
        self.draw_cache.with_guess(number, first, || {
            self.clip_cache.cache_length(number, longest_fixed);
            self.settled_timeline(&deciding)
        })
    }

    /// The rounds of deciding a scene: its ending clips played, its length and filling clips worked out from them, and
    /// a timeline made from what every clip draws, round after round until a round changes nothing.
    fn settled_timeline(&self, deciding: &Deciding<'_, 'a>) -> Rendered<Timeline> {
        let scene = deciding.scene;
        let number = scene.number;
        let mut settled: Option<(Vec<Change>, Vec<Rational>)> = None;
        loop {
            let lengths = self.ending_lengths(scene, deciding.ending)?;
            let longest = deciding.fixed.iter().chain(&lengths).copied().max();
            self.clip_cache
                .cache_length(number, longest.unwrap_or(Rational::ZERO));
            for track in deciding.filling {
                let play = self.tried(scene, track)?;
                self.draw_cache.cache_counting_run(number, track, play);
            }
            let changes = self.scene_changes(scene)?;
            // Every round draws the draws' random values from the same place, so that the same changes make the same timeline.
            self.draw_cache.set_chooser(deciding.drawn.clone());
            let timeline = self
                .draw_cache
                .timeline_from(deciding.start, &changes, deciding.draws);
            let found = (changes, lengths);
            if settled.as_ref() == Some(&found) {
                return Ok(timeline);
            }
            settled = Some(found);
            self.draw_cache
                .revise_guess(number, Guess::Trial(Rc::new(timeline)));
        }
    }

    /// One round's plays of the clips that end their scene, each cached as a counting run and a decided length, and their lengths.
    fn ending_lengths(&self, scene: &WrittenScene<'a>, ending: &[&str]) -> Rendered<Vec<Rational>> {
        let number = scene.number;
        let mut plays = Vec::new();
        for track in ending {
            plays.push((track.to_string(), self.tried(scene, track)?));
        }
        self.draw_cache.evict_counting_runs(number);
        let mut lengths = Vec::new();
        for (track, play) in plays {
            let length = play.0.total_length()?;
            self.draw_cache.cache_decided_length(number, &track, length);
            self.draw_cache.cache_counting_run(number, &track, play);
            lengths.push(length);
        }
        Ok(lengths)
    }
}
