// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The SID chip's ADSR: its rate table, its sixteen-level sustain, and its counter's straight rise and exponential fall.

use crate::synth::envelopes::{EnvelopeState, NoteTime};

/// The chip's clock, and the clocks its counter takes a step at each of the sixteen steps of its rate table.
const CLOCK: f64 = 985248.0;
const PERIODS: [f64; 16] = [
    9.0, 32.0, 63.0, 95.0, 149.0, 220.0, 267.0, 313.0, 392.0, 977.0, 1954.0, 3126.0, 3907.0,
    11720.0, 19532.0, 31251.0,
];
/// The counter's top, and the levels it has, nothing among them.
const TOP: f64 = 255.0;
const LEVELS: usize = 256;
/// The top of the chip's sixteen sustain steps, and how far apart they are.
const TOP_SUSTAIN_STEP: f64 = 15.0;
const SUSTAIN_STEP: f64 = 17.0;
/// The exponential counter's divisions as the counter falls: the level each lasts down to, and how many of the rate
/// table's periods a step takes in it.
const DIVISIONS: [(usize, f64); 6] =
    [(93, 1.0), (54, 2.0), (26, 4.0), (14, 8.0), (6, 16.0), (0, 30.0)];

/// The periods of the rate table the counter has taken from its top as it reaches each level, by the steps it has
/// fallen, its top first: the one fall of every decay and release, whatever its rate and whatever level it starts from.
static PERIODS_FALLEN: [f64; LEVELS] = periods_fallen();

const fn periods_fallen() -> [f64; LEVELS] {
    let mut periods = [0.0; LEVELS];
    let mut division = 0;
    let mut fallen = 1;
    while fallen < LEVELS {
        if LEVELS - fallen <= DIVISIONS[division].0 {
            division += 1;
        }
        periods[fallen] = periods[fallen - 1] + DIVISIONS[division].1;
        fallen += 1;
    }
    periods
}

/// The chip's envelope as its registers hold it: the step of its rate table each of attack, decay and release takes,
/// and its sustain, of its sixteen steps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SidSteps {
    pub(crate) attack: f64,
    pub(crate) decay: f64,
    pub(crate) sustain: f64,
    pub(crate) release: f64,
}

/// The chip's envelope as it plays: the seconds its attack takes from nothing to the top, the counter's level it
/// sustains and the seconds into the note it reaches it at, and the seconds a period of its rate table lasts in its
/// decay and in its release.
pub struct SidAdsr {
    rise: f64,
    sustain: f64,
    sustained_at: f64,
    decay_period: f64,
    release_period: f64,
}

/// The seconds a period of a step of the chip's rate table lasts.
fn period(step: f64) -> f64 {
    PERIODS[(step as usize).min(PERIODS.len() - 1)] / CLOCK
}

/// The counter's level some periods into a fall from a level, read from the one table of its fall.
fn fallen_from(level: f64, periods: f64) -> f64 {
    let taken = PERIODS_FALLEN[(TOP - level) as usize] + periods;
    let steps = PERIODS_FALLEN.partition_point(|fallen| *fallen < taken);
    (TOP - steps as f64).max(0.0)
}

impl SidAdsr {
    pub(crate) fn new(steps: SidSteps) -> SidAdsr {
        let sustain = steps.sustain.clamp(0.0, TOP_SUSTAIN_STEP) * SUSTAIN_STEP;
        let (rise, decay_period) = (TOP * period(steps.attack), period(steps.decay));
        SidAdsr {
            rise,
            sustain,
            sustained_at: rise + PERIODS_FALLEN[(TOP - sustain) as usize] * decay_period,
            decay_period,
            release_period: period(steps.release),
        }
    }

    /// The counter's level at a time into a note not yet released.
    fn unreleased(&self, age: f64) -> f64 {
        if age <= self.rise {
            (TOP * age.max(0.0) / self.rise).floor()
        } else if age >= self.sustained_at {
            self.sustain
        } else {
            fallen_from(TOP, (age - self.rise) / self.decay_period).max(self.sustain)
        }
    }

    /// The envelope's level at a time into its note.
    pub(crate) fn level(&self, state: &mut EnvelopeState, note: NoteTime) -> f64 {
        // A restruck note's attack climbs on from the counter the last had reached, as the chip's counter does: its
        // place along the attack, which climbs evenly from nothing to the top.
        let climbed = state.start_level * self.rise;
        let age = note.age + climbed;
        let released = note.released.map(|released| released + climbed);
        let counter = match released {
            Some(released) if age >= released => {
                let from = *state.released_from.get_or_insert_with(|| self.unreleased(released));
                let counter = fallen_from(from, (age - released) / self.release_period);
                state.done |= counter == 0.0;
                counter
            }
            _ => self.unreleased(age),
        };
        counter / TOP
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;

    use super::*;
    use crate::constants::spec;
    use crate::synth::envelopes::compiled;
    use crate::synth::envelopes::testing::{play, spec};

    #[test]
    fn the_sid_adsr_holds_its_sixteen_level_sustain() {
        let (rate_step, sustain_step) = (9, 8);
        let part = compiled(&spec(&[
            (spec::TYPE, Data::text(spec::SID_ADSR)),
            (spec::ATTACK, Data::whole(0)),
            (spec::DECAY, Data::whole(rate_step)),
            (spec::SUSTAIN, Data::whole(sustain_step)),
            (spec::RELEASE, Data::whole(rate_step)),
        ]));
        let (heard_seconds, released, before_release) = (3.0, 0.5, 499);
        let (levels, done) = play(&part, Some(released), heard_seconds);
        let counter = levels[before_release] * TOP;
        assert!((counter - sustain_step as f64 * SUSTAIN_STEP).abs() <= 1.0);
        assert!(done);
    }
}
