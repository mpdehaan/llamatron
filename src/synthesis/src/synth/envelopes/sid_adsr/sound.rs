// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The SID chip's ADSR: its rate table, its sixteen-level sustain and its counter's bugs.

use llamatron_math::constants::units::PAIR;

use crate::synth::envelopes::drawing::{drawn, NotePart, Stage};
use crate::synth::envelopes::{
    EnvelopePart, EnvelopeState, NoteTime, SID_CLOCK, SID_DIVISIONS, SID_PERIODS, SID_SUSTAIN_STEP,
    SID_TOP,
};

/// The shortest span divided by, so that two points at one time divide by nothing.
const SHORTEST_SPAN: f64 = 1e-12;

/// The top of the chip's sixteen sustain steps.
const TOP_SUSTAIN_STEP: f64 = 15.0;

/// The chip's envelope as its registers hold it: the step of its rate table each of attack, decay and release takes,
/// and its sustain, of its sixteen steps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SidSteps {
    pub attack: f64,
    pub decay: f64,
    pub sustain: f64,
    pub release: f64,
}

/// A step of the chip's rate table, in seconds a counter step takes.
fn rate(step: f64) -> f64 {
    SID_PERIODS[(step as usize).min(SID_PERIODS.len() - 1)] / SID_CLOCK
}

pub fn sid_adsr(steps: SidSteps) -> EnvelopePart {
    let sustain = steps.sustain.clamp(0.0, TOP_SUSTAIN_STEP) * SID_SUSTAIN_STEP;
    let rise = SID_TOP * rate(steps.attack);
    let mut held = vec![(0.0, 0.0)];
    for (time, level) in sid_fall(SID_TOP, sustain, rate(steps.decay)) {
        held.push((rise + time, level));
    }
    EnvelopePart::SidAdsr { held, release_step: rate(steps.release) }
}

/// The SID chip's fall from a counter level to a floor, as (seconds, level) points, one straight segment for each division
/// of its exponential counter, each slower.
pub(crate) fn sid_fall(start: f64, floor: f64, step: f64) -> Vec<(f64, f64)> {
    let mut points = vec![(0.0, start)];
    let mut level = start;
    for (below, division) in SID_DIVISIONS {
        let lowest = below.max(floor);
        if level <= lowest {
            continue;
        }
        let time =
            points.last().map(|point| point.0).unwrap_or(0.0) + (level - lowest) * step * division;
        points.push((time, lowest));
        level = lowest;
        if level <= floor {
            break;
        }
    }
    points
}

/// A level read along (time, level) points, held at the last.
pub(crate) fn along(points: &[(f64, f64)], time: f64) -> f64 {
    if time <= points[0].0 {
        return points[0].1;
    }
    for pair in points.windows(PAIR) {
        let (start, end) = (pair[0], pair[1]);
        if time <= end.0 {
            let span = (end.0 - start.0).max(SHORTEST_SPAN);
            return start.1 + (end.1 - start.1) * (time - start.0) / span;
        }
    }
    points[points.len() - 1].1
}

/// The chip's note drawn: its attack up its rate table, its decay to the sustain step, the sustain, and the release
/// from the counter the sustain left.
pub(crate) fn sid_drawn(held: &[(f64, f64)], release_step: f64) -> Vec<Stage> {
    let rise = held.get(1).map_or(0.0, |point| point.0);
    let decayed = held.last().map_or(0.0, |point| point.0);
    let release = sid_fall(along(held, decayed).floor(), 0.0, release_step);
    let lengths = [
        (NotePart::Held, rise),
        (NotePart::Held, decayed - rise),
        (NotePart::Sustained, 0.0),
        (NotePart::Released, release.last().map_or(0.0, |point| point.0)),
    ];
    let mut state = EnvelopeState::default();
    drawn(&lengths, |note| sid_level(held, release_step, &mut state, note))
}

pub(crate) fn sid_level(
    held: &[(f64, f64)],
    release_step: f64,
    state: &mut EnvelopeState,
    note: NoteTime,
) -> f64 {
    let mut counter = along(held, note.age);
    if let Some(released) = note.released {
        let from = *state.released_from.get_or_insert_with(|| along(held, released).floor());
        if note.age >= released {
            counter = along(&sid_fall(from, 0.0, release_step), note.age - released);
            if counter < 1.0 {
                state.done = true;
            }
        }
    }
    counter.floor() / SID_TOP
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
        let part = compiled(
            &spec(&[
                (spec::TYPE, Data::text(spec::SID_ADSR)),
                (spec::ATTACK, Data::whole(0)),
                (spec::DECAY, Data::whole(rate_step)),
                (spec::SUSTAIN, Data::whole(sustain_step)),
                (spec::RELEASE, Data::whole(rate_step)),
            ]),
            0.0,
        );
        let (heard_seconds, released, before_release) = (3.0, 0.5, 499);
        let (levels, done) = play(&part, Some(released), heard_seconds);
        assert!(
            (levels[before_release] * SID_TOP - sustain_step as f64 * SID_SUSTAIN_STEP).abs()
                <= 1.0
        );
        assert!(done);
    }
}
