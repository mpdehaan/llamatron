// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The four generators of the tab Timing, each a row of steps with its own step and amount. A Glide marks every note
//! starting on a lit step as gliding and, where the instrument's Glide is on, holds a single one into a next note of
//! another pitch, and a Shorten plays a single note for a share of its length, each as a step of the clip's generators; a
//! Rush and a Drag move the notes on their lit steps early or late after every generator has run, on top of the groove.

use llamatron_math::Rational;
use llamatron_model::objects::generators::timing::{
    glide_amount, part_share, part_step, part_steps, TimingPart,
};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_synthesis::synth::note_details::NoteMarks;

use crate::clip::{Clip, Glides};
use crate::error::Rendered;
use crate::sound::{NoteSound, Playable};

/// A part's row of steps, on or off, and how long each step is.
#[derive(Clone, Debug, PartialEq)]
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

    /// Whether the step a time from the clip's start falls in is on.
    fn is_on(&self, time: Rational) -> bool {
        self.steps[(time / self.step).floor().rem_euclid(self.steps.len() as i128) as usize]
    }
}

enum NoteChange {
    Glide(Rational),
    Shorten(Rational),
}

/// A Glide or a Shorten with a lit row; where the track's instrument ignores glides, a Glide only marks its notes.
pub(crate) struct TimingGenerator {
    row: StepRow,
    change: NoteChange,
    glides: Glides,
}

impl TimingGenerator {
    /// None where the part has no lit step, and for a Rush and a Drag, whose notes move after every generator has run.
    pub(crate) fn of(
        settings: &GeneratorSettings,
        part: TimingPart,
        glides: Glides,
        (pattern_step, bar): (Rational, Rational),
    ) -> Option<TimingGenerator> {
        let change = match part {
            TimingPart::Glide => NoteChange::Glide(glide_amount(settings)),
            TimingPart::Shorten => NoteChange::Shorten(part_share(settings, part)),
            TimingPart::Rush | TimingPart::Drag => return None,
        };
        let row = StepRow::of(settings, part, pattern_step, bar)?;
        Some(TimingGenerator { row, change, glides })
    }

    pub(crate) fn generate(&self, clip: &Clip) -> Rendered<Clip> {
        let mut sounds = clip.resolved_sounds()?;
        if let NoteChange::Glide(_) = self.change {
            sounds = glide_marked(&self.row, sounds);
            if self.glides == Glides::Ignored {
                return Ok(Clip { sounds, ..clip.clone() });
            }
        }
        let mut result = Vec::new();
        let mut now = Rational::ZERO;
        for (place, sound) in sounds.iter().enumerate() {
            match sound {
                Playable::Note(note) if self.row.is_on(now) => {
                    result.extend(changed(note, &self.change, &sounds[place + 1..]));
                }
                other => result.push(other.clone()),
            }
            now = now + sound.place();
        }
        Ok(Clip { sounds: result, ..clip.clone() })
    }
}

/// The sounds with every note starting on a lit step of the Glide row marked as gliding.
fn glide_marked(row: &StepRow, sounds: Vec<Playable>) -> Vec<Playable> {
    let marks_at = |time| NoteMarks { glide: row.is_on(time), ..NoteMarks::default() };
    let mut now = Rational::ZERO;
    let marked = |sound: Playable| {
        let start = now;
        now = now + sound.place();
        sound.marked_by(start, &marks_at)
    };
    sounds.into_iter().map(marked).collect()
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
    row: StepRow,
    amount: Rational,
}

impl MovingRow {
    /// None where the part has no lit step, and for a Glide and a Shorten, which move no note.
    pub(crate) fn of(
        settings: &GeneratorSettings,
        part: TimingPart,
        pattern_step: Rational,
        bar: Rational,
    ) -> Option<MovingRow> {
        let amount = match part {
            TimingPart::Rush => Rational::ZERO - part_share(settings, part),
            TimingPart::Drag => part_share(settings, part),
            TimingPart::Glide | TimingPart::Shorten => return None,
        };
        Some(MovingRow { row: StepRow::of(settings, part, pattern_step, bar)?, amount })
    }

    fn moved(&self, time: Rational) -> Rational {
        if !self.row.is_on(time) {
            return Rational::ZERO;
        }
        self.row.step * self.amount
    }
}

/// A clip's rushes and drags together, those of every row added up.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct NudgePlan {
    pub(crate) rows: Vec<MovingRow>,
}

impl NudgePlan {
    /// Whether it moves no note.
    pub(crate) fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// How much later a note starting at a time from the clip's start plays, early being less than nothing.
    pub(crate) fn moved(&self, time: Rational) -> Rational {
        self.rows.iter().fold(Rational::ZERO, |total, row| total + row.moved(time))
    }
}
