// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The envelopes' tests, each envelope written as a set holds it: times in milliseconds, a flash in tenths of one,
//! levels and shares in whole percent.
use llamatron_core::data::Data;

use super::*;
use crate::constants::spec;
use crate::dsp::smoother::SETTLED;
use crate::synth::constants::part_values;
use crate::synth::envelopes::testing::{spec, struck, CHIP_TOP_LEVEL, HALF_PERCENT};
use crate::synth::testing::settings_keep_what_is_set_leave_their_start_out_and_refuse_past_their_limits;

/// An envelope set to Off holds at nothing while its note sounds and after it ends, so that Env2 sweeps no filter and
/// Env3 bends no pitch.
#[test]
fn an_envelope_set_off_holds_at_nothing() {
    let off = compiled(&spec(&[(spec::TYPE, Data::text(OFF))]));
    let mut state = EnvelopeState::default();
    let (held, released) = (0.3, 0.5);
    assert_eq!(off.level(&mut state, NoteTime { age: held, released: None }, SETTLED), 0.0);
    assert_eq!(
        off.level(&mut state, NoteTime { age: released + held, released: Some(released) }, SETTLED),
        0.0
    );
}

/// Every envelope type at its snappiest settings is tight, at its top within a millisecond and silent within a few
/// more of its release, yet never steps by more than a twelfth of its swing from one sample to the next, so that
/// neither edge clicks.
#[test]
fn every_envelope_is_snappy_without_clicking() {
    let rate = 48_000.0;
    let twelfths = 12.0;
    let most_step = 1.0 / twelfths;
    let (released, heard) = (0.005, 0.02);
    let snappiest = snappiest_settings();
    // Every envelope type with a shape of its own is held here: a new type fails until its snappiest settings join.
    let held: Vec<&str> =
        snappiest.iter().filter_map(|each| each.get(spec::TYPE).and_then(Data::as_str)).collect();
    for entry in REGISTRY.iter().filter(|entry| entry.name != OFF) {
        assert!(
            held.contains(&entry.name),
            "the envelope type {} has no snappiest settings here",
            entry.name
        );
    }
    for each in &snappiest {
        assert_steps_no_more_than(
            each,
            most_step,
            NoteTime { age: heard, released: Some(released) },
            rate,
        );
    }
    let ar = compiled(&spec(&[
        (spec::TYPE, Data::text(spec::AR)),
        (spec::ATTACK, Data::whole(0)),
        (spec::RELEASE, Data::whole(0)),
    ]));
    let mut state = EnvelopeState::default();
    let at = |age: f64, state: &mut EnvelopeState| {
        ar.level(state, NoteTime { age, released: Some(released) }, SETTLED)
    };
    let (a_millisecond, three_milliseconds, near_top, near_silent) = (0.001, 0.003, 0.99, 0.01);
    assert!(at(a_millisecond, &mut state) > near_top, "at its top within a millisecond");
    assert!(
        at(released + three_milliseconds, &mut state) < near_silent,
        "silent within three milliseconds of its release"
    );
}

/// Every envelope type at its defaults, a note restruck while it sounds, restarts from where the last note had
/// reached: its first level is the last note's last, and it then steps by no more than a twelfth of its swing from one
/// sample to the next, so that a restruck note never drops to silence and clicks.
#[test]
fn every_envelope_restarts_from_where_it_is() {
    let rate = 48_000.0;
    let twelfths = 12.0;
    let most_step = 1.0 / twelfths;
    let (velocity, restruck_at, heard_after, audible) = (0.8, 0.05, 0.01, 0.05);
    for entry in REGISTRY.iter().filter(|entry| entry.name != OFF) {
        let part = compiled(&spec(&[(spec::TYPE, Data::text(entry.name))]));
        let mut memory = EnvelopeMemory::default();
        let mut first = part.start(&mut memory, struck(velocity, 0.0));
        let mut reached = 0.0;
        for sample in 0..(restruck_at * rate) as usize {
            let age = sample as f64 / rate;
            reached = part.level(&mut first, NoteTime { age, released: None }, SETTLED);
        }
        assert!(reached > audible, "{} sounds before the restrike: {reached}", entry.name);
        let mut restruck = part.start(&mut memory, struck(velocity, restruck_at));
        part.restart_from(&mut restruck, &mut memory, reached);
        let mut last = reached;
        for sample in 0..(heard_after * rate) as usize {
            let age = sample as f64 / rate;
            let level = part.level(&mut restruck, NoteTime { age, released: None }, SETTLED);
            let step = (level - last).abs();
            assert!(step <= most_step, "{} steps {step} at {age} after the restrike", entry.name);
            last = level;
        }
    }
}

/// An envelope, struck at full velocity, steps by no more than a share of its swing from one sample to the next, from
/// its start to the note's heard age, released when the note says.
fn assert_steps_no_more_than(envelope: &Data, most_step: f64, heard: NoteTime, rate: f64) {
    let part = compiled(envelope);
    let (full_velocity, struck_at) = (1.0, 0.0);
    let mut state = part.start(&mut EnvelopeMemory::default(), struck(full_velocity, struck_at));
    let mut last = 0.0;
    for sample in 0..(heard.age * rate) as usize {
        let age = sample as f64 / rate;
        let level = part.level(&mut state, NoteTime { age, released: heard.released }, SETTLED);
        assert!(
            (level - last).abs() <= most_step,
            "{envelope:?} steps {} at {age}",
            (level - last).abs()
        );
        last = level;
    }
}

/// Each envelope type at its snappiest settings: every time at its shortest, the Vactrol's cell at its fastest, and
/// the Acid gate's on its Modded circuit, where its soft attack and amp decay are its own.
fn snappiest_settings() -> Vec<Data> {
    let (fastest_cell, shortest_soft_attack, shortest_amp_decay) = (0, 3, 200);
    vec![
        spec(&[
            (spec::TYPE, Data::text(spec::ADSR)),
            (spec::ATTACK, Data::whole(0)),
            (spec::DECAY, Data::whole(0)),
            (spec::SUSTAIN, Data::whole(HALF_PERCENT)),
            (spec::RELEASE, Data::whole(0)),
        ]),
        spec(&[
            (spec::TYPE, Data::text(spec::AD)),
            (spec::ATTACK, Data::whole(0)),
            (spec::DECAY, Data::whole(0)),
        ]),
        spec(&[
            (spec::TYPE, Data::text(spec::AR)),
            (spec::ATTACK, Data::whole(0)),
            (spec::RELEASE, Data::whole(0)),
        ]),
        spec(&[
            (spec::TYPE, Data::text(spec::SID_ADSR)),
            (spec::ATTACK, Data::whole(0)),
            (spec::DECAY, Data::whole(0)),
            (spec::RELEASE, Data::whole(0)),
        ]),
        spec(&[
            (spec::TYPE, Data::text(spec::VACTROL)),
            (spec::RESPONSE, Data::whole(fastest_cell)),
        ]),
        spec(&[
            (spec::TYPE, Data::text(spec::ACID_GATE)),
            (part_values::CIRCUIT, Data::text(part_values::MODDED)),
            (spec::SOFT_ATTACK, Data::whole(shortest_soft_attack)),
            (spec::AMP_DECAY, Data::whole(shortest_amp_decay)),
        ]),
        spec(&[
            (spec::TYPE, Data::text(spec::CHIP_STEPS)),
            (spec::START_LEVEL, Data::whole(CHIP_TOP_LEVEL)),
        ]),
        spec(&[(spec::TYPE, Data::text(spec::CHIP_FALL))]),
    ]
}

#[test]
fn every_envelope_setting_keeps_what_is_set_leaves_its_start_out_and_refuses_past_its_limits() {
    for entry in REGISTRY {
        if let Some(editor) = entry.editor {
            settings_keep_what_is_set_leave_their_start_out_and_refuse_past_their_limits(
                entry.name, &editor,
            );
        }
    }
}
