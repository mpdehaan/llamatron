// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The munges of a pattern's page, which rearrange, copy, clear and reshape its steps, for every front end: each munge
//! with its label and group, what it asks before it is made (a number, or another pattern), what it refuses, and the
//! edit itself, made through the pattern's own methods.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::typed::WholeRange;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_engine::realizer::scene_notes::chord_scale;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_midi::{MAX_VELOCITY, MIN_VELOCITY};
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::instrument::previews::is_preview;
use llamatron_model::objects::pattern::notes::{covering_notes, scales_of_pattern, value};
use llamatron_model::objects::pattern::voice_leading::apply_voice_leading;
use llamatron_model::objects::pattern::{Pattern, MAX_STEPS, MIN_STEPS, SCALE_LENGTH};
use llamatron_model::objects::track_type::TRACK_TYPE;
use llamatron_strings::labels::{MungeGroup, MSG_MUNGE_CHOICES};
use llamatron_strings::shown::listed;
use llamatron_strings::{errors, messages};

use crate::document::whole_pattern::WholePattern;
use crate::document::Document;
use crate::prelude::*;

/// The fewest steps a roll or a split moves, and the steps a split's parts have unless told.
const MIN_ROLL: usize = 1;
const SPLIT_STEPS: usize = 16;
/// The most new patterns a split's message names.
const MAX_LISTED_SPLITS: usize = 8;
const MIN_CHORDS_TO_LEAD: usize = 2;
const MIN_STEPS_TO_REORDER: usize = 2;
const DOUBLED: usize = 2;

/// A munge, in the order of its label in the munges' list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Munge {
    ReverseAfter,
    ReverseBefore,
    Reverse,
    Pivot,
    Randomize,
    CopyBeforeToEnd,
    CopyAfterToEnd,
    CopyBeforeToStart,
    CopyAfterToStart,
    RandomizeAfter,
    RandomizeBefore,
    ClearAllButPitch,
    ClearStatements,
    RollLeft,
    RollRight,
    ClearChords,
    Mirror,
    Interleave,
    SmoothCcs,
    SmoothVelocity,
    Splice,
    SpliceBefore,
    Split,
    SpliceAtCursor,
    RollLeftAtCursor,
    RollRightAtCursor,
    JoinNotes,
    DivideNotes,
    RandomizeRhythm,
    RandomizePitches,
    ReversePitches,
    ClearEvery,
    Crop,
    HumanizeVelocity,
    InvertMelody,
    VoiceLeading,
    VoiceLeadingOctaves,
}

/// The munges by group, each group in the table's order.
const MUNGE_GROUPS: [(&str, &[Munge]); 8] = [
    (
        MungeGroup::CLEAR,
        &[
            Munge::ClearAllButPitch,
            Munge::ClearChords,
            Munge::ClearStatements,
            Munge::ClearEvery,
            Munge::Crop,
        ],
    ),
    (
        MungeGroup::COPY,
        &[
            Munge::CopyBeforeToEnd,
            Munge::CopyAfterToEnd,
            Munge::CopyBeforeToStart,
            Munge::CopyAfterToStart,
            Munge::Mirror,
        ],
    ),
    (
        MungeGroup::OTHER_PATTERNS,
        &[
            Munge::Interleave,
            Munge::Splice,
            Munge::SpliceBefore,
            Munge::SpliceAtCursor,
            Munge::Split,
        ],
    ),
    (
        MungeGroup::PITCH,
        &[
            Munge::ReversePitches,
            Munge::RandomizePitches,
            Munge::InvertMelody,
            Munge::VoiceLeading,
            Munge::VoiceLeadingOctaves,
        ],
    ),
    (
        MungeGroup::REORDER,
        &[
            Munge::ReverseAfter,
            Munge::ReverseBefore,
            Munge::Reverse,
            Munge::Pivot,
            Munge::Randomize,
            Munge::RandomizeAfter,
            Munge::RandomizeBefore,
        ],
    ),
    (MungeGroup::RHYTHM, &[Munge::JoinNotes, Munge::DivideNotes, Munge::RandomizeRhythm]),
    (
        MungeGroup::ROLL,
        &[Munge::RollLeft, Munge::RollRight, Munge::RollLeftAtCursor, Munge::RollRightAtCursor],
    ),
    (
        MungeGroup::VELOCITY_AND_CCS,
        &[Munge::HumanizeVelocity, Munge::SmoothVelocity, Munge::SmoothCcs],
    ),
];

impl Munge {
    /// The munge as its list labels it.
    pub fn label(self) -> &'static str {
        MSG_MUNGE_CHOICES[self as usize]
    }

    /// Every munge under its group's heading, as the munges' list shows them: the groups by heading, each group's
    /// munges by label, whatever their letters' case.
    pub fn groups() -> Vec<(&'static str, Vec<Munge>)> {
        let mut groups: Vec<(&str, Vec<Munge>)> =
            MUNGE_GROUPS.iter().map(|(heading, munges)| (*heading, munges.to_vec())).collect();
        groups.sort_by_key(|(heading, _)| *heading);
        for (_, munges) in &mut groups {
            munges.sort_by_key(|munge| munge.label().to_lowercase());
        }
        groups
    }
}

/// What a munge asks before it is made: nothing; a whole number, typed in a box under a title, between two bounds, the
/// box holding one first where told; or another pattern of the set, chosen from a list under a title.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MungeQuestion {
    Nothing,
    Number(NumberQuestion),
    Pattern { title: &'static str, names: Vec<String> },
}

/// A whole number asked: its title, the numbers it takes, and the number the box holds first, none where it starts
/// empty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NumberQuestion {
    pub title: &'static str,
    pub range: WholeRange,
    pub initial: Option<i64>,
}

/// The answer a munge takes: none, the number typed, or the pattern chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MungeAnswer {
    Nothing,
    Number(i64),
    Pattern(String),
}

/// A munge and the answer it was given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnsweredMunge {
    pub munge: Munge,
    pub answer: MungeAnswer,
}

/// What a munge did beside the pattern: the step the cursor moves to, so that it stays on the same note, and the
/// message a split's new patterns are named in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MungeDone {
    pub step: Option<usize>,
    pub message: Option<String>,
}

impl Document {
    /// What a munge asks of a pattern before it is made; refused where it cannot be made whatever the answer.
    pub fn munge_question(
        &self,
        target: &WholePattern,
        munge: Munge,
    ) -> Result<MungeQuestion, String> {
        let (step, steps) = (target.step, target.steps);
        let last = steps.saturating_sub(1);
        let refusal = match munge {
            Munge::ReverseAfter | Munge::RollRightAtCursor if step >= last => {
                Some(errors::ERR_NOTHING_AFTER)
            }
            Munge::ReverseBefore | Munge::RollLeftAtCursor if step == 0 => {
                Some(errors::ERR_NOTHING_BEFORE)
            }
            Munge::Pivot if steps < MIN_STEPS_TO_REORDER => Some(errors::ERR_NOTHING_TO_PIVOT),
            Munge::Reverse | Munge::Randomize | Munge::RandomizeAfter | Munge::RandomizeBefore
                if steps < MIN_STEPS_TO_REORDER =>
            {
                Some(errors::ERR_ONE_STEP)
            }
            Munge::Crop if step >= last => Some(errors::ERR_NOTHING_TO_CROP),
            Munge::Split if is_preview(&target.name) => Some(errors::ERR_PREVIEW_KEEPS_ITS_NAME),
            Munge::Split if last < MIN_ROLL => Some(errors::ERR_ONE_STEP),
            _ => None,
        };
        if let Some(refusal) = refusal {
            return Err(refusal.to_string());
        }
        let number = |title, lowest, highest, refusal| {
            let range = WholeRange { lowest, highest, refusal };
            Ok(MungeQuestion::Number(NumberQuestion { title, range, initial: None }))
        };
        let pattern = |title| {
            let names = self.other_pattern_names(&target.name);
            if names.is_empty() {
                return Err(errors::ERR_NO_OTHER_PATTERNS.to_string());
            }
            Ok(MungeQuestion::Pattern { title, names })
        };
        let roll = steps as i64;
        match munge {
            Munge::ClearEvery => number(
                messages::MSG_CLEAR_EVERY_PROMPT,
                MIN_STEPS,
                roll,
                errors::ERR_MUNGE_NUMBER_OUT_OF_RANGE,
            ),
            Munge::HumanizeVelocity => number(
                messages::MSG_HUMANIZE_PROMPT,
                MIN_VELOCITY,
                MAX_VELOCITY,
                errors::ERR_MUNGE_NUMBER_OUT_OF_RANGE,
            ),
            Munge::RollLeft => number(
                messages::MSG_ROLL_LEFT_PROMPT,
                MIN_ROLL as i64,
                roll,
                errors::ERR_ROLL_OUT_OF_RANGE,
            ),
            Munge::RollRight => number(
                messages::MSG_ROLL_RIGHT_PROMPT,
                MIN_ROLL as i64,
                roll,
                errors::ERR_ROLL_OUT_OF_RANGE,
            ),
            Munge::Split => {
                let most = last as i64;
                let initial = Some(SPLIT_STEPS.min(last) as i64);
                let range = WholeRange {
                    lowest: MIN_ROLL as i64,
                    highest: most,
                    refusal: errors::ERR_SPLIT_OUT_OF_RANGE,
                };
                let question = NumberQuestion { title: messages::MSG_SPLIT_PROMPT, range, initial };
                Ok(MungeQuestion::Number(question))
            }
            Munge::Interleave => pattern(messages::MSG_INTERLEAVE_CHOICE_TITLE),
            Munge::Splice => pattern(messages::MSG_SPLICE_CHOICE_TITLE),
            Munge::SpliceBefore => pattern(messages::MSG_SPLICE_BEFORE_CHOICE_TITLE),
            Munge::SpliceAtCursor => pattern(messages::MSG_SPLICE_AT_CURSOR_CHOICE_TITLE),
            _ => Ok(MungeQuestion::Nothing),
        }
    }

    /// Makes a munge of a pattern with the answer it asked for, drawing what is random from a generator; refused, the
    /// pattern as it was, where the munge cannot be made.
    pub fn munge(
        &mut self,
        target: &WholePattern,
        answered: &AnsweredMunge,
        random: &mut MersenneTwister,
    ) -> Result<MungeDone, String> {
        let AnsweredMunge { munge, answer } = answered;
        self.munge_question(target, *munge)?;
        let step = target.step;
        match (munge, answer) {
            (Munge::Pivot, _) => {
                let mut moved = step;
                self.munge_pattern(target, |pattern| {
                    pattern.pivot_around(step).map(|to| moved = to)
                })?;
                Ok(MungeDone { step: Some(moved), message: None })
            }
            (
                Munge::CopyBeforeToEnd
                | Munge::CopyAfterToEnd
                | Munge::CopyBeforeToStart
                | Munge::CopyAfterToStart,
                _,
            ) => self.copy_steps(target, *munge),
            (Munge::Split, MungeAnswer::Number(steps)) => {
                let made = self.split_pattern(&target.name, *steps as usize)?;
                Ok(MungeDone { step: None, message: Some(split_message(&made)) })
            }
            (
                Munge::Interleave | Munge::Splice | Munge::SpliceBefore | Munge::SpliceAtCursor,
                MungeAnswer::Pattern(other),
            ) => self.combine(target, *munge, other),
            _ => {
                self.munge_in_place(target, answered, random)?;
                Ok(MungeDone::default())
            }
        }
    }

    /// The munges that change the pattern alone, the cursor staying where it is, with the number one is given.
    fn munge_in_place(
        &mut self,
        target: &WholePattern,
        answered: &AnsweredMunge,
        random: &mut MersenneTwister,
    ) -> Result<(), String> {
        let AnsweredMunge { munge, answer } = answered;
        let number = match answer {
            MungeAnswer::Number(number) => *number,
            _ => 0,
        };
        let (step, steps) = (target.step, target.steps);
        match *munge {
            Munge::ReverseAfter => {
                self.munge_pattern(target, |pattern| pattern.reverse_after(step))
            }
            Munge::ReverseBefore => {
                self.munge_pattern(target, |pattern| pattern.reverse_before(step))
            }
            Munge::Reverse => self.munge_pattern(target, Pattern::reverse),
            Munge::Randomize => self.munge_pattern(target, |pattern| pattern.shuffle(random)),
            Munge::RandomizeAfter => {
                self.munge_pattern(target, |pattern| pattern.shuffle_from(step, random))
            }
            Munge::RandomizeBefore => {
                self.munge_pattern(target, |pattern| pattern.shuffle_through(step, random))
            }
            Munge::InvertMelody => self.invert_melody(target),
            Munge::VoiceLeading | Munge::VoiceLeadingOctaves => self.lead_voices(target, *munge),
            Munge::DivideNotes => {
                let pattern = self.setlist().pattern(&target.name);
                let covering = pattern.map(|pattern| covering_notes(pattern, target.step_size));
                let covering = covering.unwrap_or_default();
                self.munge_pattern(target, |pattern| {
                    pattern.divide_long_notes(&covering);
                    Ok(())
                })
            }
            Munge::Crop => {
                self.munge_pattern(target, |pattern| pattern.set_steps(step as i128 + 1))
            }
            Munge::ClearEvery => self.munge_pattern(target, |pattern| pattern.clear_every(number)),
            Munge::HumanizeVelocity => self.munge_pattern(target, |pattern| {
                pattern.humanize_velocity(number, random);
                Ok(())
            }),
            Munge::RollLeftAtCursor => {
                self.munge_pattern(target, |pattern| pattern.roll_through(step))
            }
            Munge::RollRightAtCursor => {
                self.munge_pattern(target, |pattern| pattern.roll_from(step))
            }
            Munge::RollLeft => self.munge_pattern(target, |pattern| pattern.roll(number)),
            Munge::RollRight => self.munge_pattern(target, |pattern| pattern.roll(-number)),
            Munge::Mirror => {
                refuse_if_too_long(steps * DOUBLED)?;
                self.munge_pattern(target, Pattern::mirror)
            }
            Munge::RandomizeRhythm => {
                self.munge_pattern(target, |pattern| pattern.randomize_rhythm(random))
            }
            Munge::RandomizePitches => self.change_pattern(&target.name, |pattern| {
                pattern.randomize_pitches(random);
                Ok(())
            }),
            Munge::ClearAllButPitch => self.change_in_place(target, Pattern::clear_all_but_pitch),
            Munge::ClearStatements => self.change_in_place(target, Pattern::clear_statements),
            Munge::ClearChords => self.change_in_place(target, Pattern::clear_chords),
            Munge::SmoothCcs => self.change_in_place(target, Pattern::smooth_ccs),
            Munge::SmoothVelocity => self.change_in_place(target, Pattern::smooth_velocity),
            Munge::JoinNotes => self.change_in_place(target, Pattern::join_repeated_notes),
            Munge::ReversePitches => self.change_in_place(target, Pattern::reverse_pitches),
            // A munge that moves the cursor or takes another pattern is made by `munge`, never without its answer.
            _ => Ok(()),
        }
    }

    /// Changes the pattern by a method that refuses nothing.
    fn change_in_place(
        &mut self,
        target: &WholePattern,
        change: fn(&mut Pattern),
    ) -> Result<(), String> {
        self.change_pattern(&target.name, |pattern| {
            change(pattern);
            Ok(())
        })
    }

    /// Changes the pattern through its own methods; refused, the pattern as it was, where they refuse.
    fn munge_pattern(
        &mut self,
        target: &WholePattern,
        change: impl FnOnce(&mut Pattern) -> Result<(), NearestValueError>,
    ) -> Result<(), String> {
        self.change_pattern(&target.name, |pattern| {
            change(pattern).map_err(|problem| problem.error.into_message())
        })
    }

    /// Copies the steps before or after the cursor's, it among them, to the pattern's start or end; the cursor stays on
    /// its note.
    fn copy_steps(&mut self, target: &WholePattern, munge: Munge) -> Result<MungeDone, String> {
        let before = matches!(munge, Munge::CopyBeforeToEnd | Munge::CopyBeforeToStart);
        let (first, last) = if before { (0, target.step) } else { (target.step, target.steps - 1) };
        let copied = last - first + 1;
        refuse_if_too_long(target.steps + copied)?;
        let to_start = matches!(munge, Munge::CopyBeforeToStart | Munge::CopyAfterToStart);
        self.munge_pattern(target, |pattern| {
            if to_start {
                pattern.repeat_at_start(first, last)
            } else {
                pattern.repeat_at_end(first, last)
            }
        })?;
        Ok(MungeDone { step: to_start.then_some(target.step + copied), message: None })
    }

    /// Interleaves or splices another pattern of the same kind into the pattern; the cursor stays on its note.
    fn combine(
        &mut self,
        target: &WholePattern,
        munge: Munge,
        other: &str,
    ) -> Result<MungeDone, String> {
        let Some(other) = self.setlist().pattern(other).cloned() else {
            return Ok(MungeDone::default());
        };
        if other.get(&TRACK_TYPE) != target.kind {
            return Err(errors::ERR_INTERLEAVE_DRUM_MISMATCH.to_string());
        }
        let added =
            if munge == Munge::Interleave { target.steps } else { other.step_count() as usize };
        refuse_if_too_long(target.steps + added)?;
        if munge == Munge::Interleave {
            self.munge_pattern(target, |pattern| pattern.interleave(&other))?;
            return Ok(MungeDone { step: Some(target.step * DOUBLED), message: None });
        }
        let at = match munge {
            Munge::Splice => None,
            Munge::SpliceBefore => Some(0),
            _ => Some(target.step),
        };
        self.munge_pattern(target, |pattern| pattern.splice(&other, at))?;
        Ok(MungeDone { step: at.map(|_| target.step + added), message: None })
    }

    fn invert_melody(&mut self, target: &WholePattern) -> Result<(), String> {
        let pattern = self.setlist().pattern(&target.name);
        let written = pattern.and_then(|pattern| pattern.own(&SCALE_LENGTH));
        let size = target.scale_size.or(written).ok_or(errors::ERR_MUNGE_NO_SCALE.to_string())?;
        let (step, octave) = (target.step, target.default_octave);
        self.munge_pattern(target, |pattern| pattern.invert_melody(step, size, octave))
    }

    fn lead_voices(&mut self, target: &WholePattern, munge: Munge) -> Result<(), String> {
        if target.scale_size.is_none() {
            return Err(errors::ERR_MUNGE_NO_SCALE.to_string());
        }
        let is_chord = |pattern: &Pattern, step: usize| {
            value(pattern, PatternRowWords::DEGREE, step).is_some()
                && value(pattern, PatternRowWords::CHORD, step).is_some()
        };
        let pattern = self.setlist().pattern(&target.name);
        let chords = pattern
            .map_or(0, |pattern| (0..target.steps).filter(|step| is_chord(pattern, *step)).count());
        if chords < MIN_CHORDS_TO_LEAD {
            return Err(errors::ERR_VOICE_LEADING_NEEDS_CHORDS.to_string());
        }
        let setlist = self.setlist();
        let scales = scales_of_pattern(setlist, self.song(), &target.name);
        let Some(scale) = scales.first().and_then(|name| chord_scale(setlist, name)) else {
            return Ok(());
        };
        let (octave, octaves) = (target.default_octave, munge == Munge::VoiceLeadingOctaves);
        self.munge_pattern(target, |pattern| apply_voice_leading(pattern, &scale, octave, octaves))
    }
}

/// Refused where a munge would leave the pattern more steps than a pattern has.
fn refuse_if_too_long(steps: usize) -> Result<(), String> {
    if steps > MAX_STEPS as usize {
        let words = [(fill::STEPS, steps.into()), (fill::MOST, MAX_STEPS.into())];
        return Err(named(errors::ERR_MUNGE_TOO_MANY_STEPS, &words));
    }
    Ok(())
}

/// The message naming a split's new patterns, the first few where it made many.
fn split_message(made: &[String]) -> String {
    let shown = listed(&made[..made.len().min(MAX_LISTED_SPLITS)]);
    if made.len() > MAX_LISTED_SPLITS {
        let words = [
            (fill::COUNT, made.len().into()),
            (fill::NAMES, shown.as_str().into()),
            (fill::MORE, (made.len() - MAX_LISTED_SPLITS).into()),
        ];
        return named(messages::MSG_SPLIT_CREATED_MANY, &words);
    }
    named(
        messages::MSG_SPLIT_CREATED,
        &[(fill::COUNT, made.len().into()), (fill::NAMES, shown.as_str().into())],
    )
}
