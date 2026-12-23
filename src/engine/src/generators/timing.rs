// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Timing generator: four rows of steps, each with its own step and amount. Its Glide marks every note starting on a
//! lit step as gliding and, where the instrument's Glide is on, holds a single one into a next note of another pitch,
//! and its Shorten plays a single note for a share of its length, both as a step of the clip's generators; its Rush and
//! Drag move the notes on their lit steps early or late after every generator has run, on top of the groove.

use llamatron_math::Rational;
use llamatron_model::objects::generators::timing::{
    glide_amount, part_share, part_step, part_steps, TimingPart,
};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_synthesis::synth::note_details::NoteMarks;

use crate::clip::{Clip, Glides};
use crate::error::Rendered;
use crate::generators::loose_timing::LooseTiming;
use crate::sound::{NoteSound, Playable};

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
        let steps = part_steps(settings, part).unwrap_or_default();
        if !steps.iter().any(|step| *step) {
            return None;
        }
        let step = part_step(settings, part).map_or(pattern_step, |step| step.to_whole_notes(bar));
        Some(StepRow { steps, step })
    }

    /// Whether the step a time from the clip's start falls in is on, the row carried on from offset into its run.
    fn is_on(&self, time: Rational, offset: Rational) -> bool {
        self.steps
            [((time + offset) / self.step).floor().rem_euclid(self.steps.len() as i128) as usize]
    }
}

enum NoteChange {
    Glide(Rational),
    Shorten(Rational),
}

/// Glide and then Shorten, the parts that change notes, each a lit row, and whether the track's instrument plays glides.
pub(crate) struct TimingGenerator {
    rows: Vec<(StepRow, NoteChange)>,
    offset: Rational,
    glides: Glides,
}

impl TimingGenerator {
    pub(crate) fn of(
        settings: &GeneratorSettings,
        pattern_step: Rational,
        bar: Rational,
        offset: Rational,
    ) -> Rendered<TimingGenerator> {
        let mut rows = Vec::new();
        if let Some(row) = StepRow::of(settings, TimingPart::Glide, pattern_step, bar) {
            rows.push((row, NoteChange::Glide(glide_amount(settings))));
        }
        if let Some(row) = StepRow::of(settings, TimingPart::Shorten, pattern_step, bar) {
            let shorten = part_share(settings, TimingPart::Shorten);
            rows.push((row, NoteChange::Shorten(shorten)));
        }
        Ok(TimingGenerator { rows, offset, glides: Glides::Played })
    }

    /// The generator for a track whose instrument plays glides or ignores them, where a glide only marks its notes.
    pub(crate) fn with_glides(self, glides: Glides) -> TimingGenerator {
        TimingGenerator { glides, ..self }
    }

    pub(crate) fn generate(&self, clip: &Clip) -> Rendered<Clip> {
        let mut sounds = clip.resolved_sounds()?;
        for (row, change) in &self.rows {
            if let NoteChange::Glide(_) = change {
                sounds = self.glide_marked(row, sounds);
                if self.glides == Glides::Ignored {
                    continue;
                }
            }
            let mut result = Vec::new();
            let mut now = Rational::ZERO;
            for (place, sound) in sounds.iter().enumerate() {
                match sound {
                    Playable::Note(note) if row.is_on(now, self.offset) => {
                        result.extend(changed(note, change, &sounds[place + 1..]));
                    }
                    other => result.push(other.clone()),
                }
                now = now + sound.place();
            }
            sounds = result;
        }
        Ok(Clip { sounds, time_signature: None, looping: true, ..clip.clone() })
    }

    /// The sounds with every note starting on a lit step of the Glide row marked as gliding.
    fn glide_marked(&self, row: &StepRow, sounds: Vec<Playable>) -> Vec<Playable> {
        let marks_at =
            |time| NoteMarks { glide: row.is_on(time, self.offset), ..NoteMarks::default() };
        let mut now = Rational::ZERO;
        let marked = |sound: Playable| {
            let start = now;
            now = now + sound.place();
            sound.marked_by(start, &marks_at)
        };
        sounds.into_iter().map(marked).collect()
    }
}

/// The positions a note starting on a lit step becomes.
fn changed(note: &NoteSound, change: &NoteChange, following: &[Playable]) -> Vec<Playable> {
    let length = note.length.unwrap_or(Rational::ZERO);
    match change {
        NoteChange::Glide(amount) => {
            let next = match following.first() {
                Some(Playable::Note(next)) => Some(next.midi),
                _ => None,
            };
            if next.is_none() || next == Some(note.midi) {
                return vec![Playable::Note(*note)];
            }
            vec![Playable::held(
                Playable::Note(NoteSound { length: Some(length + *amount), ..*note }),
                length,
            )]
        }
        NoteChange::Shorten(share) => {
            let short = length * *share;
            vec![
                Playable::Note(NoteSound { length: Some(short), ..*note }),
                Playable::Rest(length - short),
            ]
        }
    }
}

/// One Rush's or Drag's row: how far a note on one of its lit steps moves, later for a drag and earlier for a rush.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MovingRow {
    steps: Vec<bool>,
    step: Rational,
    amount: Rational,
    offset: Rational,
}

impl MovingRow {
    /// A Timing generator's lit Rush and Drag rows, carried on from offset into their run.
    pub(crate) fn of(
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
            let share = part_share(settings, part);
            let amount = if later { share } else { Rational::ZERO - share };
            rows.push(MovingRow { steps: row.steps, step: row.step, amount, offset });
        }
        Ok(rows)
    }

    fn moved(&self, time: Rational) -> Rational {
        let place = ((time + self.offset) / self.step).floor().rem_euclid(self.steps.len() as i128)
            as usize;
        if !self.steps[place] {
            return Rational::ZERO;
        }
        self.step * self.amount
    }
}

/// A clip's rushes and drags and its loose musicians' moves together, those of every row and Musician its generators name
/// added up.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct NudgePlan {
    pub(crate) rows: Vec<MovingRow>,
    pub(crate) loose: Vec<LooseTiming>,
}

impl NudgePlan {
    /// Whether it moves no note.
    pub(crate) fn is_empty(&self) -> bool {
        self.rows.is_empty() && self.loose.is_empty()
    }

    /// How much later a note starting at a time from the clip's start plays, early being less than nothing.
    pub(crate) fn moved(&self, time: Rational) -> Rational {
        let rows = self.rows.iter().map(|row| row.moved(time));
        let loose = self.loose.iter().map(|loose| loose.moved(time));
        rows.chain(loose).fold(Rational::ZERO, |total, moved| total + moved)
    }
}
