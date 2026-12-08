// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Timing generator: four rows of steps, each with
//! its own step and amount. Its Glide holds a single note starting on a lit step into a next note of another pitch, and its
//! Shorten plays such a note for a share of its length, both as a step of the chain; its Rush and Drag move the notes on their
//! lit steps early or late after every chain has run, on top of the groove.

use llamatron_math::Rational;
use llamatron_model::objects::generators::timing::{TimingPart, TimingSettings};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::schema::validation::TimeLength;

use crate::clip::Clip;
use crate::error::Rendered;
use crate::sound::{NoteSound, Sound};

/// A part's row of steps, on or off, and how long each step is.
struct StepRow {
    steps: Vec<bool>,
    step: Rational,
}

impl StepRow {
    fn of(
        settings: &GeneratorSettings,
        part: TimingPart,
        pattern_step: Rational,
        bar: Rational,
    ) -> Option<StepRow> {
        let steps = settings.part_steps(part);
        if !steps.iter().any(|step| *step) {
            return None;
        }
        let step = match settings.part_step(part) {
            None => pattern_step,
            Some(TimeLength::Bars(count)) => bar * Rational::whole(count as i128),
            Some(TimeLength::Length(length)) => length,
        };
        Some(StepRow { steps, step })
    }

    /// Whether the step a time from the clip's start falls in is on, the row carried on from offset into its run.
    fn is_on(&self, time: Rational, offset: Rational) -> bool {
        self.steps[((time + offset) / self.step)
            .floor()
            .rem_euclid(self.steps.len() as i128) as usize]
    }
}

enum Change {
    Glide(Rational),
    Shorten(Rational),
}

/// Glide and then Shorten, the parts that change notes, each a lit row.
pub struct TimingGenerator {
    rows: Vec<(StepRow, Change)>,
    offset: Rational,
}

impl TimingGenerator {
    pub fn of(
        settings: &GeneratorSettings,
        pattern_step: Rational,
        bar: Rational,
        offset: Rational,
    ) -> Rendered<TimingGenerator> {
        let mut rows = Vec::new();
        if let Some(row) = StepRow::of(settings, TimingPart::Glide, pattern_step, bar) {
            rows.push((row, Change::Glide(settings.glide_amount())));
        }
        if let Some(row) = StepRow::of(settings, TimingPart::Shorten, pattern_step, bar) {
            let shorten = settings.part_share(TimingPart::Shorten);
            rows.push((row, Change::Shorten(shorten)));
        }
        Ok(TimingGenerator { rows, offset })
    }

    /// The generator without its Glide row, for a track whose instrument has Glide off, where a glide plays nothing.
    pub fn without_glide(mut self) -> TimingGenerator {
        self.rows
            .retain(|(_, change)| !matches!(change, Change::Glide(_)));
        self
    }

    pub fn generate(&self, clip: &Clip) -> Rendered<Clip> {
        let mut sounds = clip.resolved_sounds()?;
        for (row, change) in &self.rows {
            let mut result = Vec::new();
            let mut now = Rational::ZERO;
            for (place, sound) in sounds.iter().enumerate() {
                match sound {
                    Sound::Note(note) if row.is_on(now, self.offset) => {
                        result.extend(changed(note, change, &sounds[place + 1..]));
                    }
                    other => result.push(other.clone()),
                }
                now = now + sound.place();
            }
            sounds = result;
        }
        Ok(Clip {
            sounds,
            time_signature: None,
            looping: true,
            ..clip.clone()
        })
    }
}

/// The positions a note starting on a lit step becomes.
fn changed(note: &NoteSound, change: &Change, following: &[Sound]) -> Vec<Sound> {
    let length = note.length.unwrap_or(Rational::ZERO);
    match change {
        Change::Glide(amount) => {
            let next = match following.first() {
                Some(Sound::Note(next)) => Some(next.midi),
                _ => None,
            };
            if next.is_none() || next == Some(note.midi) {
                return vec![Sound::Note(*note)];
            }
            vec![Sound::held(
                Sound::Note(NoteSound {
                    length: Some(length + *amount),
                    ..*note
                }),
                length,
            )]
        }
        Change::Shorten(share) => {
            let short = length * *share;
            vec![
                Sound::Note(NoteSound {
                    length: Some(short),
                    ..*note
                }),
                Sound::Rest(length - short),
            ]
        }
    }
}

/// One Rush's or Drag's row: how far a note on one of its lit steps moves, later for a drag and earlier for a rush.
#[derive(Clone, Debug, PartialEq)]
pub struct MovingRow {
    steps: Vec<bool>,
    step: Rational,
    amount: Rational,
    offset: Rational,
}

impl MovingRow {
    /// A Timing generator's lit Rush and Drag rows, carried on from offset into their run.
    pub fn of(
        settings: &GeneratorSettings,
        pattern_step: Rational,
        bar: Rational,
        offset: Rational,
    ) -> Rendered<Vec<MovingRow>> {
        let mut rows = Vec::new();
        for (part, later) in [(TimingPart::Rush, false), (TimingPart::Drag, true)] {
            let Some(row) = StepRow::of(settings, part, pattern_step, bar) else {
                continue;
            };
            let share = settings.part_share(part);
            let amount = if later { share } else { Rational::ZERO - share };
            rows.push(MovingRow {
                steps: row.steps,
                step: row.step,
                amount,
                offset,
            });
        }
        Ok(rows)
    }

    fn moved(&self, time: Rational) -> Rational {
        let place = ((time + self.offset) / self.step)
            .floor()
            .rem_euclid(self.steps.len() as i128) as usize;
        if !self.steps[place] {
            return Rational::ZERO;
        }
        self.step * self.amount
    }
}

/// A clip's rushes and drags together, the moves of every row its chains name added up.
#[derive(Clone, Debug, PartialEq)]
pub struct NudgePlan {
    pub rows: Vec<MovingRow>,
}

impl NudgePlan {
    /// How much later a note starting at a time from the clip's start plays, early being less than nothing.
    pub fn moved(&self, time: Rational) -> Rational {
        self.rows
            .iter()
            .fold(Rational::ZERO, |total, row| total + row.moved(time))
    }
}
