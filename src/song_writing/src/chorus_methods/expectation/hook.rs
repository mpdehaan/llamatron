// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The hook of a chorus drawn from expectation: its long note is chosen first, a tone of its chord near the top of the
//! tune's range, and the notes before it are drawn plainly until the one surprise, a leap of a fourth to a sixth up
//! into the long note, can be made from where they arrive. Nothing but the note's length follows the leap, so nothing
//! softens it (Huron's contrastive valence: the surprise lands on a welcome, held note).

use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_music_theory::tune::{degree_of, TuneNote};

use crate::chorus_methods::expectation::line::{HOOK_LEAD_BITS, TRIES};
use crate::chorus_methods::expectation::weights::{LineWeighingInputs, RANGE};
use crate::main_idea::shape::nearest_tone;

/// The leaps into the long note, in scale steps: a fourth, a fifth and a sixth.
const HOOK_LEAPS: [i64; 3] = [3, 4, 5];
/// The degrees a hook may start on.
const FIRST_DEGREES: [i64; 4] = [1, 3, 5, 6];

/// The hook over a line's chords and rhythm.
pub(crate) fn hook_of(
    context: &LineWeighingInputs<'_>,
    generator: &mut MersenneTwister,
) -> Vec<TuneNote> {
    let long = long_place(context);
    let goal = goal_step(context, long);
    let mut steps = lead_in(context, long, goal, generator);
    steps.push(goal);
    let drawn = context.drawn_until(&steps, context.row.len(), generator);
    context.notes_of(&drawn.steps)
}

/// The place of the row's longest note, the earliest of the longest, past the first.
fn long_place(context: &LineWeighingInputs<'_>) -> usize {
    let mut long = context.row.len().saturating_sub(1);
    for (place, (_, length)) in context.row.iter().enumerate().skip(1) {
        if *length > context.row[long].1 {
            long = place;
        }
    }
    long
}

/// The long note's step: a tone of its chord at the top of the range or one step under it.
fn goal_step(context: &LineWeighingInputs<'_>, long: usize) -> i64 {
    let top = context.middle + RANGE;
    let tones = context.tones_under(long);
    [top, top - 1]
        .into_iter()
        .find(|step| tones.contains(&degree_of(*step)))
        .unwrap_or_else(|| nearest_tone(top - 1, &tones))
}

/// The notes before the long note, drawn plainly until the leap into the goal can be made from the last of them; after
/// the tries, the last draw with its last note moved to make the nearest leap.
fn lead_in(
    context: &LineWeighingInputs<'_>,
    long: usize,
    goal: i64,
    generator: &mut MersenneTwister,
) -> Vec<i64> {
    let mut steps = Vec::new();
    for _ in 0..TRIES {
        let first = first_step(context, generator);
        let drawn = context.drawn_until(&[first], long, generator);
        let is_plain_enough = drawn.is_below(HOOK_LEAD_BITS);
        steps = drawn.steps;
        let leaps_in = steps.last().is_some_and(|last| HOOK_LEAPS.contains(&(goal - last)));
        if leaps_in && is_plain_enough {
            return steps;
        }
    }
    let smallest_leap = HOOK_LEAPS[0];
    if let Some(last) = steps.last_mut() {
        *last = goal - smallest_leap;
    }
    steps
}

/// The hook's first step: one of its starting degrees near the middle, drawn by weight.
fn first_step(context: &LineWeighingInputs<'_>, generator: &mut MersenneTwister) -> i64 {
    let weighted: Vec<(i64, f64)> = context
        .weighted_steps(&[])
        .into_iter()
        .filter(|(step, _)| FIRST_DEGREES.contains(&degree_of(*step)))
        .collect();
    let weights: Vec<f64> = weighted.iter().map(|(_, weight)| *weight).collect();
    let place = generator.choices_places(weights.len(), Some(&weights), 1)[0];
    weighted.get(place).map_or(context.middle, |(step, _)| *step)
}
