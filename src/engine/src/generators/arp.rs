// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Arp generator: each chord played one note at a time, a step long, for as long as
//! the chord lasts, in its order, climbing through its octave range, each note moved along the scale by its offsets, a
//! silent offset a rest that uses up no note. With offsets or an octave range a single note is a chord of one.

use std::cell::RefCell;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::{MersenneTwister, Rational, Seed};
use llamatron_model::objects::generators::arp::{
    ArpOrder, OctaveJump, OCTAVE_JUMP, OCTAVE_RANGE, OFFSETS, ORDER, STEP,
};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::values::scale::Scale;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::errors;

use crate::clip::Clip;
use crate::error::{RenderError, Rendered};
use crate::generators::{GeneratorContext, GeneratorState};
use crate::positions::{fit_to_length, total_length};
use crate::sound::{along_scale, NoteSound, Playable};

/// The fewest notes a turn plays, its ends once each and a note between.
const FEWEST_TURNED: usize = 3;

/// One pass of arpeggiating a clip: its random draws, and the scale its notes move along.
struct ArpPass<'s> {
    random: MersenneTwister,
    scale: Option<&'s Scale>,
}

pub(crate) struct Arp {
    step: Rational,
    order: ArpOrder,
    seed: Option<i128>,
    octave_range: i64,
    after_each_note: bool,
    offsets: Option<Vec<Option<i64>>>,
    // Where the draws of the same track's clip before in the run reached, for an Arp that carries on, and where this one's do.
    start_state: Option<MersenneTwister>,
    end_state: RefCell<Option<MersenneTwister>>,
}

impl Arp {
    /// An arpeggiator from its settings at a clip's place: the clip's pattern's step unless its own is set, a step in bars
    /// that many of the song's bars, and the seed its place gives.
    pub(crate) fn of(
        settings: &GeneratorSettings,
        pattern_step: Rational,
        place: &GeneratorContext,
        start_state: Option<GeneratorState>,
    ) -> Rendered<Arp> {
        let GeneratorContext { bar, seed, .. } = *place;
        let step = settings.own(&STEP).map_or(pattern_step, |step| step.to_whole_notes(bar));
        Ok(Arp {
            step,
            order: settings.get(&ORDER),
            seed,
            octave_range: settings.get(&OCTAVE_RANGE),
            after_each_note: settings.get(&OCTAVE_JUMP) == OctaveJump::AfterEachNote,
            offsets: settings.own(&OFFSETS),
            start_state: match start_state {
                Some(GeneratorState::Random(random)) => Some(*random),
                _ => None,
            },
            end_state: RefCell::new(None),
        })
    }

    pub(crate) fn generate(&self, clip: &Clip) -> Rendered<Clip> {
        let random = match (self.seed, &self.start_state) {
            (Some(_), Some(state)) => state.clone(),
            (Some(seed), None) => MersenneTwister::new(Seed::Whole(seed)),
            (None, _) => MersenneTwister::unseeded(),
        };
        let original = clip.resolved_sounds()?;
        let mut pass = ArpPass { random, scale: clip.scale.as_ref() };
        let mut positions = self.arpeggiate(&original, &mut pass)?;
        if let Some(wanted) = clip.length {
            let mut total = total_length(&positions);
            while !positions.is_empty() && total < wanted {
                let more = self.arpeggiate(&original, &mut pass)?;
                total = total + total_length(&more);
                positions.extend(more);
            }
            positions = fit_to_length(&positions, wanted);
        }
        if self.seed.is_some() {
            *self.end_state.borrow_mut() = Some(pass.random);
        }
        Ok(Clip { sounds: positions, time_signature: None, looping: true, ..clip.clone() })
    }

    /// Where its draws reached, for the same track's next clip in its run to carry on from.
    pub(crate) fn end_state(&self) -> Option<GeneratorState> {
        self.end_state.borrow().clone().map(|random| GeneratorState::Random(Box::new(random)))
    }

    fn plays_single_notes(&self) -> bool {
        self.offsets.is_some() || self.octave_range > 1
    }

    fn arpeggiate(
        &self,
        positions: &[Playable],
        pass: &mut ArpPass<'_>,
    ) -> Rendered<Vec<Playable>> {
        let mut result = Vec::new();
        for position in positions {
            match position {
                Playable::Held { length, sound } => result.push(Playable::phrase(
                    self.arpeggiate(std::slice::from_ref(sound), pass)?,
                    *length,
                )),
                Playable::Phrase { length, parts } => {
                    result.push(Playable::phrase(self.arpeggiate(parts, pass)?, *length));
                }
                Playable::Chord { notes, length } => result.extend(self.arpeggiate_chord(
                    &lowest_to_highest(notes),
                    length.unwrap_or(Rational::ZERO),
                    pass,
                )?),
                Playable::Note(note) if self.plays_single_notes() => {
                    result.extend(self.arpeggiate_chord(
                        std::slice::from_ref(note),
                        note.length.unwrap_or(Rational::ZERO),
                        pass,
                    )?);
                }
                other => result.push(other.clone()),
            }
        }
        Ok(result)
    }

    fn arpeggiate_chord(
        &self,
        chord: &[NoteSound],
        length: Rational,
        pass: &mut ArpPass<'_>,
    ) -> Rendered<Vec<Playable>> {
        let notes = self.climb(chord)?;
        let pattern = self.pattern(&notes);
        let mut result = Vec::new();
        let mut remaining = length;
        let mut index = 0;
        let mut place = 0;
        while remaining > Rational::ZERO {
            let length = self.step.min(remaining);
            let offset = match &self.offsets {
                Some(offsets) => offsets[place % offsets.len()],
                None => Some(0),
            };
            place += 1;
            match offset {
                None => result.push(Playable::Rest(length)),
                Some(offset) => {
                    let note = match &pattern {
                        Some(pattern) => pattern[index % pattern.len()],
                        None => *pass.random.choice(&notes),
                    };
                    let moved = along_scale(note, offset, pass.scale)?;
                    result.push(Playable::Note(NoteSound { length: Some(length), ..moved }));
                    index += 1;
                }
            }
            remaining = remaining - length;
        }
        Ok(result)
    }

    /// The chord's notes going up through the octave range, in the octave jump's order.
    fn climb(&self, notes: &[NoteSound]) -> Rendered<Vec<NoteSound>> {
        let up = |note: &NoteSound, octave: i64| {
            note.half_step(HALF_STEPS_PER_OCTAVE * octave).ok_or_else(|| {
                RenderError::Refused(errors::ERR_ARPEGGIATED_NOTE_LEAVES_MIDI_RANGE.to_string())
            })
        };
        let mut climbed = Vec::new();
        if self.after_each_note {
            for note in notes {
                for octave in 0..self.octave_range {
                    climbed.push(up(note, octave)?);
                }
            }
        } else {
            for octave in 0..self.octave_range {
                for note in notes {
                    climbed.push(up(note, octave)?);
                }
            }
        }
        Ok(climbed)
    }

    /// The notes in the order they repeat, or None for a random order; a turn plays neither end twice.
    fn pattern(&self, notes: &[NoteSound]) -> Option<Vec<NoteSound>> {
        let down: Vec<NoteSound> = notes.iter().rev().copied().collect();
        let turn = |notes: &[NoteSound]| -> Vec<NoteSound> {
            if notes.len() < FEWEST_TURNED {
                return Vec::new();
            }
            notes[1..notes.len() - 1].iter().rev().copied().collect()
        };
        Some(match self.order {
            ArpOrder::Up => notes.to_vec(),
            ArpOrder::Down => down,
            ArpOrder::UpDown => [notes.to_vec(), turn(notes)].concat(),
            ArpOrder::DownUp => [down.clone(), turn(&down)].concat(),
            ArpOrder::Random => return None,
        })
    }
}

/// A chord's notes from lowest to highest, each pitch once, the first of a pitch kept.
fn lowest_to_highest(notes: &[NoteSound]) -> Vec<NoteSound> {
    let mut kept: Vec<NoteSound> = Vec::new();
    for note in notes {
        if !kept.iter().any(|found| found.midi == note.midi) {
            kept.push(*note);
        }
    }
    kept.sort_by_key(|note| note.midi);
    kept
}

#[cfg(test)]
mod tests {
    use llamatron_core::editing::kinds::time::Time;
    use llamatron_model::objects::generators::constants::generators::ARP;

    use super::*;

    /// A bar of 3/4 and of 5/4, in whole notes, and a sixteenth note.
    const THREE_FOUR: (i128, i128) = (3, 4);
    const FIVE_FOUR: (i128, i128) = (5, 4);
    const SIXTEENTH: (i128, i128) = (1, 16);
    /// The count of bars a step in bars lasts.
    const TWO_BARS: i128 = 2;

    /// The step an Arp set to a time plays in a meter whose bar lasts a length.
    fn step_in(time: Time, bar: Rational) -> Rational {
        let mut settings = GeneratorSettings::of_kind(ARP).expect("an Arp");
        settings.set(&STEP, Some(time)).expect("the step");
        let place = GeneratorContext { bar, beat: bar, seed: None };
        Arp::of(&settings, Rational::ZERO, &place, None).expect("an Arp plays").step
    }

    /// A step of 2 bars plays two bars of the meter, two bars of 3/4 in 3/4, and after the meter changes to 5/4 two of
    /// 5/4; a step of a sixteenth stays a sixteenth in either meter.
    #[test]
    fn a_step_in_bars_follows_the_meter_and_a_note_length_stays_as_it_is() {
        let three_four = Rational::new(THREE_FOUR.0, THREE_FOUR.1);
        let five_four = Rational::new(FIVE_FOUR.0, FIVE_FOUR.1);
        let two_bars = Time::bars(TWO_BARS);
        for bar in [three_four, five_four] {
            assert_eq!(step_in(two_bars, bar), bar * Rational::whole(TWO_BARS));
        }
        let sixteenth = Time::whole_notes(SIXTEENTH.0, SIXTEENTH.1);
        for bar in [three_four, five_four] {
            assert_eq!(step_in(sixteenth, bar), sixteenth.amount());
        }
    }
}
