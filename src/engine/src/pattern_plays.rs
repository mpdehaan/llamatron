// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where each pattern played in a clip and the steps it played there, as the render chose them, and the step sounding
//! at a moment of the clip, for the pattern editor's play head.

use llamatron_math::Rational;

use crate::fades::ClipSpan;
use crate::order::OrderedStep;
use crate::pattern_player::Pass;

/// One step a pass played: when it starts, in whole notes from the pass's start, the step, and whether the pass plays
/// it backward.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PlayedStep {
    pub(crate) start: Rational,
    pub(crate) step: usize,
    pub(crate) is_backward: bool,
}

/// A pass's steps in the order it plays them, each starting a step after the one before.
pub(crate) fn played_steps(order: &[OrderedStep], step_length: Rational) -> Vec<PlayedStep> {
    (0..)
        .zip(order)
        .map(|(slot, ordered)| PlayedStep {
            start: step_length * Rational::whole(slot),
            step: ordered.step,
            is_backward: ordered.is_backward,
        })
        .collect()
}

/// One time a pattern plays in a clip: its name, where, and the steps it played in the order it played them.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PatternPlay {
    pub(crate) name: String,
    pub(crate) place: ClipSpan,
    pub(crate) steps: Vec<PlayedStep>,
}

impl PatternPlay {
    /// A pass of a pattern from a start in the clip.
    pub(crate) fn new(name: &str, start: Rational, pass: &Pass) -> PatternPlay {
        PatternPlay {
            name: name.to_string(),
            place: ClipSpan { start, end: start + pass.length },
            steps: pass.steps.clone(),
        }
    }

    /// The steps that start before the play's end, which a scene that ends first cuts short.
    pub(crate) fn heard_steps(&self) -> impl Iterator<Item = usize> + '_ {
        let length = self.place.end - self.place.start;
        self.steps.iter().filter(move |played| played.start < length).map(|played| played.step)
    }
}

/// Every time a pattern plays in a clip, in time order, and every time one it morphs into does under them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PatternPlays {
    pub(crate) played: Vec<PatternPlay>,
    pub(crate) aimed: Vec<PatternPlay>,
}

/// Where a pattern plays at a moment: the step sounding, how far through the step's time it is, from 0 to 1, and
/// whether it plays that step backward.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlayingPlace {
    pub step: usize,
    pub through: f64,
    pub is_backward: bool,
}

impl PlayingPlace {
    /// How far across the step, from its left, the moment playing stands: as far as through its time, from the right
    /// where the step plays backward.
    pub fn across(&self) -> f64 {
        if self.is_backward {
            1.0 - self.through
        } else {
            self.through
        }
    }
}

impl PatternPlays {
    /// The same plays with none after a clip's end, the last cut there.
    pub(crate) fn cut_at(mut self, end: Rational) -> PatternPlays {
        for plays in [&mut self.played, &mut self.aimed] {
            plays.retain(|play| play.place.start < end);
            for play in plays {
                play.place.end = play.place.end.min(end);
            }
        }
        self
    }

    /// The first time a pattern plays in the clip; None where it never does.
    pub(crate) fn first_of(&self, pattern: &str) -> Option<&PatternPlay> {
        self.played.iter().find(|play| play.name == pattern)
    }

    /// Where a pattern plays so many whole notes into the clip, or None where the clip plays another pattern then, or
    /// nothing.
    pub fn place(&self, pattern: &str, wholes: f64) -> Option<PlayingPlace> {
        let play = self.played.iter().find(|play| {
            play.place.start.to_float() <= wholes && wholes < play.place.end.to_float()
        })?;
        if play.name != pattern {
            return None;
        }
        let into = wholes - play.place.start.to_float();
        let at = play.steps.iter().rposition(|step| step.start.to_float() <= into)?;
        let played = play.steps[at];
        let start = played.start.to_float();
        let end = play.steps.get(at + 1).map_or_else(
            || (play.place.end - play.place.start).to_float(),
            |next| next.start.to_float(),
        );
        let through = if end > start { (into - start) / (end - start) } else { 0.0 };
        Some(PlayingPlace { step: played.step, through, is_backward: played.is_backward })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod test_names {
        pub(super) const PATTERN: &str = "verse";
        pub(super) const OTHER: &str = "chorus";
    }
    use test_names::{OTHER, PATTERN};

    /// How near two shares must be to count as the same, against rounding.
    const NEAR: f64 = 1e-9;
    /// A pass of four steps, each a sixteenth note long, played in the order a jumping direction chose.
    const STEPS_A_WHOLE_NOTE: i128 = 16;
    const CHOSEN: [usize; 4] = [2, 0, 3, 3];
    /// A quarter of the way through a step's time.
    const QUARTER: f64 = 0.25;

    fn step_length() -> Rational {
        Rational::new(1, STEPS_A_WHOLE_NOTE)
    }

    fn pass(name: &str, start: Rational, order: &[usize]) -> PatternPlay {
        let ordered: Vec<OrderedStep> =
            order.iter().map(|step| OrderedStep { step: *step, is_backward: false }).collect();
        let steps = played_steps(&ordered, step_length());
        let length = step_length() * Rational::whole(steps.len() as i128);
        PatternPlay {
            name: name.to_string(),
            place: ClipSpan { start, end: start + length },
            steps,
        }
    }

    fn plays(played: Vec<PatternPlay>) -> PatternPlays {
        PatternPlays { played, ..PatternPlays::default() }
    }

    /// The moment a quarter of the way through the step at a place of the clip's steps.
    fn moment(place: usize) -> f64 {
        (place as f64 + QUARTER) * step_length().to_float()
    }

    /// Each moment finds the step the render played then, wherever it jumped, as far through it as the moment is.
    #[test]
    fn the_place_is_the_step_played_then_wherever_the_order_jumps() {
        let plays = plays(vec![pass(PATTERN, Rational::ZERO, &CHOSEN)]);
        for (place, step) in CHOSEN.iter().enumerate() {
            let found = plays.place(PATTERN, moment(place)).expect("a place");
            assert_eq!(found.step, *step, "place {place}");
            assert!((found.through - QUARTER).abs() < NEAR, "place {place}");
            assert!((found.across() - QUARTER).abs() < NEAR, "forward across the step");
        }
    }

    /// While another pattern of the clip plays, the pattern has no place.
    #[test]
    fn a_pattern_has_no_place_while_another_plays() {
        let second = step_length() * Rational::whole(CHOSEN.len() as i128);
        let plays =
            plays(vec![pass(PATTERN, Rational::ZERO, &CHOSEN), pass(OTHER, second, &CHOSEN)]);
        let in_second = moment(CHOSEN.len());
        assert_eq!(plays.place(PATTERN, in_second), None);
        assert_eq!(plays.place(OTHER, in_second).map(|place| place.step), Some(CHOSEN[0]));
    }

    /// A step played backward is crossed from its right.
    #[test]
    fn a_step_played_backward_is_crossed_from_its_right() {
        let mut play = pass(PATTERN, Rational::ZERO, &CHOSEN);
        play.steps[0].is_backward = true;
        let found = plays(vec![play]).place(PATTERN, moment(0)).expect("a place");
        assert!((found.across() - (1.0 - QUARTER)).abs() < NEAR);
    }
}
