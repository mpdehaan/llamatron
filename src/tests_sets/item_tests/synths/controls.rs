// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The controls of a built-in synth that a test of every control passes over, since each is heard only in a sound or in
//! notes of its own: each changes the sound. The sounds are read from a file.

use libtest_mimic::Trial;
use llamatron_backend::constants::wire::event::{NOTE_OFF, NOTE_ON};
use llamatron_backend::engine::{AudioEngine, EngineEvent};
use llamatron_backend::instrument::patch::Patch;
use llamatron_core::data::Data;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_model::file::data::loading::load;
use llamatron_strings::text::fill;
use llamatron_synthesis::constants::spec::{
    self, ENVELOPES, GLIDES, GLIDE_SHAPE, LFOS, OSCILLATORS, VOLUME,
};
use llamatron_synthesis::dsp::MAX_VELOCITY;
use llamatron_synthesis::synth::matrix::Source;
use llamatron_synthesis::synth::note_details::NoteDetails;
use llamatron_synthesis::synth::sound::settings::GlideShape;
use llamatron_tests_sets::{set_text, test_names};
use llamatron_tests_sound::item_test::test;
use llamatron_tests_sound::played_instrument::PlayedInstrument;
use llamatron_tests_sound::sounds::{list, sent_spec, source_word};
use llamatron_tests_sound::synth_playing::{
    differs, instrument, played, played_notes, route, sound, switched_on, text, typed, whole,
    CHUNK, HELD_SECONDS, PITCH, RATE, VELOCITY,
};

/// How far a first note runs on into a second, as a glided step's does.
const OVERLAP_SECONDS: f64 = 0.02;
/// The second note ends a held note after it starts, and the playing runs three held notes long.
const NOTES_HELD: i64 = 2;
const PLAYED_HELD: i64 = 3;

/// The data file of the trials of the controls tried apart, beside the tests, and its keys.
const TRIALS_FILE: &str = "sounds/synth_trials.yml";

/// The tests of this file.
pub(super) fn tests() -> Vec<Trial> {
    vec![test(every_control_tried_apart_changes_the_sound)]
}

/// The trials of the controls tried apart, from their data file: each control's name, and a sound before and after.
fn trials() -> Vec<(String, Data, Data)> {
    let data = load(&set_text(TRIALS_FILE)).expect("the trials' file is YAML");
    let entries = data.get(test_names::TRIALS).and_then(Data::as_list).expect("the trials' list");
    entries
        .iter()
        .map(|entry| {
            let name =
                entry.get(fill::NAME).and_then(Data::as_str).expect("a trial's name").to_string();
            let before = entry.get(test_names::BEFORE).cloned().expect("a trial's sound before");
            let after = entry.get(test_names::AFTER).cloned().expect("a trial's sound after");
            (name, before, after)
        })
        .collect()
}

/// A note of an instrument overlapped by a second, as a glided step runs into the next, played through the engine so
/// that the instrument slides or strikes the second afresh as its Glide switch says.
fn slid(instrument: &PlayedInstrument, first: f64, second: f64) -> Vec<f32> {
    let spec = sent_spec(instrument);
    let mut engine = AudioEngine::new(RATE, None);
    engine.set_instrument(0, Box::new(Patch::compiled(&spec, RATE)));
    let held = (HELD_SECONDS * RATE) as i64;
    let overlap = (OVERLAP_SECONDS * RATE) as i64;
    let note = |sample: i64, kind: i64, pitch: f64| EngineEvent {
        sample,
        order: 0,
        kind,
        instrument: 0,
        pitch,
        velocity: VELOCITY * MAX_VELOCITY,
        hit: None,
        lands_before: 0,
        details: NoteDetails::default(),
    };
    engine.schedule(note(0, NOTE_ON, first));
    engine.schedule(note(held, NOTE_ON, second));
    engine.schedule(note(held + overlap, NOTE_OFF, first));
    engine.schedule(note(NOTES_HELD * held, NOTE_OFF, second));
    let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
    let mut out = Vec::new();
    let mut start = 0;
    while start < PLAYED_HELD * held {
        engine.render(start, &mut left, &mut right);
        out.extend_from_slice(&left);
        start += CHUNK as i64;
    }
    out
}

/// The trials' controls that change nothing: each trial plays a note with the control at two settings.
fn unheard_trials() -> Vec<String> {
    let played_with = |setting: Data| played(&instrument(setting));
    let is_unheard =
        |first: Data, second: Data| !differs(&played_with(first), &played_with(second));
    let unheard = |(control, first, second)| is_unheard(first, second).then_some(control);
    trials().into_iter().filter_map(unheard).collect()
}

/// The controls with a memory or a restart that change nothing over two notes: the vactrol's Memory and
/// an LFO's restart.
fn unheard_memories() -> Vec<String> {
    let mut unwired = Vec::new();
    let basic = (OSCILLATORS, typed(spec::BASIC));
    let (forgetting, most_memory) = (0, 100);
    let remembering = |memory: i128| {
        let vactrol = sound(&[(spec::TYPE, text(spec::VACTROL)), (spec::MEMORY, whole(memory))]);
        played_notes(
            &instrument(sound(&[basic.clone(), (ENVELOPES, list(vec![vactrol]))])),
            &[PITCH, PITCH],
        )
    };
    if !differs(&remembering(forgetting), &remembering(most_memory)) {
        unwired.push("env1 vactrol memory".to_string());
    }
    // Restart is heard from the second note on: "each note" starts the LFO again with it, "never" lets it run on.
    let (slow_rate_percent, vibrato_percent) = (20, 30);
    let restarting = |restart: &str| {
        let lfo = sound(&[
            (spec::ON, switched_on()),
            (spec::RATE_PERCENT, whole(slow_rate_percent)),
            (spec::RESTART, text(restart)),
        ]);
        let routed = route(source_word(Source::Lfo(0)), spec::PITCH, vibrato_percent);
        played_notes(
            &instrument(sound(&[
                basic.clone(),
                (LFOS, list(vec![lfo])),
                (spec::MATRIX, list(vec![routed])),
            ])),
            &[PITCH, PITCH],
        )
    };
    if !differs(&restarting(spec::NEVER), &restarting(spec::EACH_NOTE)) {
        unwired.push("lfo restart".to_string());
    }
    unwired
}

/// The voice's controls that change nothing: Oh3's glide time and switch, and the volume.
fn unheard_voice_controls() -> Vec<String> {
    let mut unwired = Vec::new();
    let basic = (OSCILLATORS, typed(spec::BASIC));
    // Oh3's slide is heard where a note overlaps the next a fifth higher, as a glided step does: its Glide time at
    // two ends, and the Glide switch on against off.
    let (quick_glide_ms, slow_glide_ms, a_fifth) = (30, 300, 7.0);
    let sliding = |glide: i128, glides: bool| {
        let acid = sound(&[
            (GLIDES, Data::Bool(glides)),
            (spec::GLIDE, whole(glide)),
            (OSCILLATORS, typed(spec::OH3)),
        ]);
        slid(&instrument(acid), PITCH, PITCH + a_fifth)
    };
    let (glide_on, glide_off) = (true, false);
    if !differs(&sliding(quick_glide_ms, glide_on), &sliding(slow_glide_ms, glide_on)) {
        unwired.push("voice glide".to_string());
    }
    if !differs(&sliding(slow_glide_ms, glide_on), &sliding(slow_glide_ms, glide_off)) {
        unwired.push("voice glides".to_string());
    }
    // Volume is the engine's, applied to the patch's buffer as it mixes, so it is read from the compiled patch.
    let (loud_percent, quiet_percent) = (80, 20);
    let volume = |percent: i128| {
        let played = instrument(sound(&[basic.clone(), (VOLUME, whole(percent))]));
        let spec = sent_spec(&played);
        Patch::compiled(&spec, RATE).placing.volume
    };
    if volume(loud_percent) == volume(quiet_percent) {
        unwired.push("voice volume".to_string());
    }
    unwired
}

/// The voice's glide shapes that sound as another does, over a slide of a fifth, where an octave's time differs from
/// the whole slide's.
fn unheard_glide_shapes() -> Vec<String> {
    let glide_ms = 300;
    let a_fifth = 7.0;
    let shaped = |shape: &str| {
        let basic = sound(&[
            (spec::VOICES, whole(1)),
            (GLIDES, Data::Bool(true)),
            (spec::GLIDE, whole(glide_ms)),
            (GLIDE_SHAPE, text(shape)),
        ]);
        slid(&instrument(basic), PITCH, PITCH + a_fifth)
    };
    let shapes = GlideShape::WORDS;
    let heard: Vec<_> = shapes.iter().map(|shape| shaped(shape)).collect();
    let mut unwired = Vec::new();
    for (place, shape) in shapes.iter().enumerate() {
        let next = (place + 1) % heard.len();
        if !differs(&heard[place], &heard[next]) {
            unwired.push(format!("voice glide shape {shape}"));
        }
    }
    unwired
}

/// The controls tried apart each change the sound, and the vactrol's Memory, how far its cell's past lengthens its
/// fall, is heard over two notes.
fn every_control_tried_apart_changes_the_sound() {
    let mut unwired = unheard_trials();
    unwired.extend(unheard_memories());
    unwired.extend(unheard_voice_controls());
    unwired.extend(unheard_glide_shapes());
    assert!(unwired.is_empty(), "these controls change nothing: {unwired:#?}");
}
