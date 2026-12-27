// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Texture Space, played as playback writes its sound: every setting changes the sound, and a hold the Mod Matrix
//! switches on after the last note keeps the instrument sounding, where without it the instrument falls silent, and a
//! held space goes on holding when dragged to another slot.

use llamatron_backend::constants::wire::event::{CONTROL, NOTE_OFF, NOTE_ON};
use llamatron_backend::engine::{AudioEngine, EngineEvent};
use llamatron_backend::instrument::patch::Patch;
use llamatron_core::data::Data;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::spec::{self, EFFECT, EFFECTS};
use llamatron_synthesis::dsp::{MAX_CC_VALUE, MAX_VELOCITY};
use llamatron_synthesis::effects::knobs::Knob;
use llamatron_synthesis::effects::texture_space::constants as space;
use llamatron_synthesis::synth::matrix::Destination;
use llamatron_synthesis::synth::note_details::NoteDetails;
use llamatron_synthesis::synth::sound::{editor, SynthSound};
use llamatron_tests::sounds::{destination_word, list, moved, sent_spec, shown_rows};

use crate::synths::testing::{
    differs, instrument, played, route, sound, text, whole, CHUNK, PITCH, RATE, VELOCITY,
};
use crate::synths::tried::FULL_MIX;

/// A Decay short enough that its tail is gone well within the test, in milliseconds.
const SHORT_DECAY: i128 = 1000;
/// A sample at least this large is heard.
const HEARD: f32 = 1e-3;

/// Texture Space's block with the settings given, at full Mix.
fn space_block(settings: &[(&str, Data)]) -> Data {
    let mut block = vec![(EFFECT, text(space::NAME)), (spec::MIX, whole(FULL_MIX))];
    block.extend(settings.iter().cloned());
    sound(&block)
}

/// An instrument playing its note through a block in its first place, and the routes given.
fn through(block: Data, routes: Vec<Data>) -> Instrument {
    instrument(sound(&[(EFFECTS, list(vec![block])), (spec::MATRIX, list(routes))]))
}

/// The settings a setting is tried among, where alone it changes nothing: the Interval with Shimmer at full, and Sync
/// with each Decay on its swell side.
fn settings_needed(setting: &str) -> Vec<(&'static str, Data)> {
    let full = 100;
    let (free_swell, synced_swell) = (-1000, -4);
    match setting {
        space::INTERVAL => vec![(space::SHIMMER, whole(full))],
        space::SYNC | space::SYNCED_DECAY => {
            vec![(space::DECAY, whole(free_swell)), (space::SYNCED_DECAY, whole(synced_swell))]
        }
        _ => Vec::new(),
    }
}

/// Every setting Texture Space's tab shows, with Sync off and on, moved across its range, changes the sound.
#[test]
fn every_texture_space_setting_changes_the_sound() {
    let editor = editor(EFFECTS, space::NAME).expect("Texture Space has an object");
    let mut unheard = Vec::new();
    for synced in [false, true] {
        let shown = space_block(&[(space::SYNC, Data::Bool(synced))]);
        for row in shown_rows(&editor, &shown) {
            let Some(setting) = row.facts.setting else {
                continue;
            };
            let mut settings = settings_needed(setting);
            settings.push((space::SYNC, Data::Bool(synced)));
            let block = space_block(&settings);
            let playings: Vec<Vec<f32>> = moved(&row.facts)
                .into_iter()
                .filter_map(|value| (editor.store)(&block, &Data::Null, row.key, &value).ok())
                .map(|mut changed| {
                    // The object's data contains its settings; the block names its effect.
                    changed.set(EFFECT, text(space::NAME));
                    played(&through(changed, Vec::new()))
                })
                .collect();
            if !playings.iter().skip(1).any(|playing| differs(&playings[0], playing)) {
                unheard.push(setting);
            }
        }
    }
    assert!(unheard.is_empty(), "these settings change nothing: {unheard:?}");
}

/// An edit the engine takes after the note has ended: the instrument it makes, and when, in seconds.
struct LaterEdit<'a> {
    seconds: f64,
    instrument: &'a Instrument,
}

/// What the engine plays of an instrument's short note, with a MIDI CC raised to its highest after the note has ended
/// where one is given, and each later edit taken at its time, over some seconds: the left side.
fn after_the_note(
    instrument: &Instrument,
    raised: Option<usize>,
    edits: &[LaterEdit<'_>],
    seconds: f64,
) -> Vec<f32> {
    let mut engine = AudioEngine::new(RATE, None);
    engine.set_instrument(0, Box::new(Patch::compiled(&sent_spec(instrument), RATE)));
    let event = |sample: f64, kind: i64, pitch: f64, velocity: f64| EngineEvent {
        sample: (sample * RATE) as i64,
        order: 0,
        kind,
        instrument: 0,
        pitch,
        velocity,
        hit: None,
        lands_before: 0,
        details: NoteDetails::default(),
    };
    let (note_ends, raised_at) = (0.2, 0.5);
    engine.schedule(event(0.0, NOTE_ON, PITCH, VELOCITY * MAX_VELOCITY));
    engine.schedule(event(note_ends, NOTE_OFF, PITCH, 0.0));
    if let Some(control) = raised {
        engine.schedule(event(raised_at, CONTROL, control as f64, MAX_CC_VALUE));
    }
    let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
    let mut heard = Vec::new();
    let mut start = 0;
    while start < (seconds * RATE) as i64 {
        let ends = start + CHUNK as i64;
        let due =
            edits.iter().filter(|edit| (start..ends).contains(&((edit.seconds * RATE) as i64)));
        for edit in due {
            engine.set_instrument(0, Box::new(Patch::compiled(&sent_spec(edit.instrument), RATE)));
        }
        engine.render(start, &mut left, &mut right);
        heard.extend_from_slice(&left);
        start += CHUNK as i64;
    }
    heard
}

/// Hold switched on by a MIDI CC through the Mod Matrix after the last note has ended keeps the instrument sounding
/// long after its tail would have ended; with no effect holding, the instrument falls silent once its tail ends.
#[test]
fn a_hold_the_mod_matrix_switches_on_after_the_last_note_keeps_sounding() {
    let control = 1;
    let hold = destination_word(Destination::Knob(0, Knob::Hold));
    let cc = format!("{}{control}", spec::CC);
    let whole_amount = 100;
    let instrument = through(
        space_block(&[(space::DECAY, whole(SHORT_DECAY))]),
        vec![route(&cc, hold, whole_amount)],
    );
    let seconds = 8.0;
    let last_second = (RATE as usize) * (seconds as usize - 1);
    let held = after_the_note(&instrument, Some(control), &[], seconds);
    let let_go = after_the_note(&instrument, None, &[], seconds);
    assert!(loudest(&held[last_second..]) > HEARD, "held: {}", loudest(&held[last_second..]));
    assert!(
        let_go[last_second..].iter().all(|sample| *sample == 0.0),
        "the instrument falls silent"
    );
}

/// The loudest sample of a playing, by its size.
fn loudest(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0f32, |most, sample| most.max(sample.abs()))
}

/// Hold switched on from the page after the last note has ended keeps the tail sounding, and the slot then dragged
/// from FX 1 to FX 3 holds on there, long after its tail would have ended; let go instead, it falls silent.
#[test]
fn a_held_texture_space_dragged_to_another_slot_keeps_holding() {
    let decay = (space::DECAY, whole(SHORT_DECAY));
    let free = through(space_block(std::slice::from_ref(&decay)), Vec::new());
    let held_block = space_block(&[decay, (space::HOLD, Data::Bool(true))]);
    let held = through(held_block.clone(), Vec::new());
    let mut moved = SynthSound::from_data(&sound(&[(EFFECTS, list(vec![held_block]))]));
    let (first, third) = (1, 3);
    moved.swap_effect_blocks(first, third);
    let moved = instrument(moved.to_data());
    let (held_at, moved_at, seconds) = (0.5, 2.0, 8.0);
    let edits = [
        LaterEdit { seconds: held_at, instrument: &held },
        LaterEdit { seconds: moved_at, instrument: &moved },
    ];
    let last_second = (RATE as usize) * (seconds as usize - 1);
    let holding = after_the_note(&free, None, &edits, seconds);
    let let_go = after_the_note(&free, None, &[], seconds);
    assert!(
        loudest(&holding[last_second..]) > HEARD,
        "moved: {}",
        loudest(&holding[last_second..])
    );
    assert!(let_go[last_second..].iter().all(|sample| *sample == 0.0), "let go, it falls silent");
}
