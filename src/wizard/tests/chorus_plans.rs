// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A chorus, or a verse carrying a refrain, written to each line plan, by each writer: every line ends at the strength its plan sets (open, half, or
//! closed on the last line only), and a line the plan makes from the hook unchanged keeps the hook's rhythm, so that
//! the hook is heard where the plan puts it.

use llamatron_math::mersenne_twister::{MersenneTwister, Seed};
use llamatron_music_theory::numeral::{KeyScale, Numeral, I, IV, V, VI};
use llamatron_music_theory::tune::TuneNote;
use llamatron_wizard::chorus_methods::expectation::ExpectationWriter;
use llamatron_wizard::chorus_methods::lines::{LINES, LINE_TICKS};
use llamatron_wizard::chorus_methods::operations::Operation;
use llamatron_wizard::chorus_methods::plans::{
    written_chorus, ChorusRequest, LinePlan, Role, LINE_PLANS, REFRAIN_PLANS,
};
use llamatron_wizard::chorus_methods::stock::StockWriter;
use llamatron_wizard::chorus_methods::writer::Writer;

const SEEDS: [i128; 3] = [1, 17, 40];
/// A chorus's chords, a bar each: two loops of I, V, vi and IV.
const CHORDS: [Numeral; 8] = [I, V, VI, IV, I, V, VI, IV];

/// The notes of one line of a chorus, each placed from the line's start.
fn line_of(notes: &[TuneNote], line: usize) -> Vec<TuneNote> {
    notes
        .iter()
        .filter(|note| note.start / LINE_TICKS == line)
        .map(|note| TuneNote {
            start: note.start % LINE_TICKS,
            ..*note
        })
        .collect()
}

fn rhythm_of(notes: &[TuneNote]) -> Vec<(usize, usize)> {
    notes.iter().map(|note| (note.start, note.length)).collect()
}

/// A chorus by a writer to a plan, from a seed.
fn chorus_by(writer: &dyn Writer, plan: LinePlan, seed: i128) -> Vec<TuneNote> {
    let request = ChorusRequest {
        chords: &CHORDS,
        writer,
        plan,
    };
    written_chorus(&request, &mut MersenneTwister::new(Seed::Whole(seed)))
}

/// Each writer for a seed: the stock figures, and the expectation writer drawn from the seed.
fn writers(seed: i128) -> Vec<Box<dyn Writer>> {
    let scale = KeyScale::Major;
    let drawn = ExpectationWriter::drawn(scale, &mut MersenneTwister::new(Seed::Whole(seed)));
    vec![Box::new(StockWriter::on(scale)), Box::new(drawn)]
}

/// A chorus to every plan by every writer on every seed, each with its plan.
fn every_chorus() -> Vec<(LinePlan, Vec<TuneNote>)> {
    let plans: Vec<LinePlan> = LINE_PLANS.iter().chain(&REFRAIN_PLANS).copied().collect();
    let mut choruses = Vec::new();
    for seed in SEEDS {
        for writer in writers(seed) {
            choruses.extend(
                plans
                    .iter()
                    .map(|plan| (*plan, chorus_by(writer.as_ref(), *plan, seed))),
            );
        }
    }
    choruses
}

#[test]
fn every_line_ends_at_the_strength_its_plan_sets() {
    for (plan, notes) in every_chorus() {
        assert_endings(&notes, plan);
    }
}

fn assert_endings(notes: &[TuneNote], plan: LinePlan) {
    for (place, planned) in plan.lines().iter().enumerate().take(LINES) {
        let line = line_of(notes, place);
        let last = line.last().map(|note| note.degree());
        let ends_well = last.is_some_and(|degree| planned.ending.degrees().contains(&degree));
        assert!(ends_well, "{plan:?}, line {place}: {last:?}");
    }
}

#[test]
fn a_line_made_from_the_hook_unchanged_keeps_the_hooks_rhythm() {
    for (plan, notes) in every_chorus() {
        assert_hook_returns(&notes, plan);
    }
}

fn assert_hook_returns(notes: &[TuneNote], plan: LinePlan) {
    let lines = plan.lines();
    let Some(hook_place) = lines.iter().position(|planned| planned.role == Role::Hook) else {
        return;
    };
    let hook = rhythm_of(&line_of(notes, hook_place));
    for (place, planned) in lines.iter().enumerate() {
        if planned.role == Role::FromHook(&[Operation::Exact]) {
            assert_eq!(
                rhythm_of(&line_of(notes, place)),
                hook,
                "{plan:?}, line {place}"
            );
        }
    }
}
