// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every control the Instrument page shows for a built-in synth changes the sound: each part's type is played, a note
//! held and released, and played again with each of its settings moved across its range, the two compared sample for
//! sample, all without a sound card. A setting that changes nothing is a control wired to nothing.

use libtest_mimic::Trial;
use llamatron_backend::instrument::patch::voice::Voice;
use llamatron_backend::instrument::patch::Patch;
use llamatron_core::data::Data;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_model::file::constants::file_format::{
    FileLayout, InstrumentWords, SoundEngineWords,
};
use llamatron_model::file::data::loading::load;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::instrument::{Instrument, MIXER, PAN};
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::constants::spec::{
    BYPASS, DRIFT, EFFECT, EFFECTS, ENVELOPES, GLIDES, GLIDE_SHAPE, LFOS, OSCILLATORS, VOLUME,
};
use llamatron_synthesis::drums::{render_hit, DrumNote, REGISTRY};
use llamatron_synthesis::dsp::{PlaySeed, MAX_VELOCITY};
use llamatron_synthesis::instrument_spec::{CENTER_PAN, RIGHTMOST_PAN};
use llamatron_synthesis::synth::matrix::Source;
use llamatron_synthesis::synth::note_details::NoteDetails;
use llamatron_synthesis::synth::oscillators::growl::constants as growl;
use llamatron_synthesis::synth::oscillators::guitar::constants as guitar;
use llamatron_synthesis::synth::oscillators::{self, offers_glide, Suitability};
use llamatron_synthesis::synth::sound::settings::GlideShape;
use llamatron_tests::sounds::{list, sent_spec, settings, source_word};
use llamatron_tests::synth_playing::{
    differs, energy_of, envelope_heard, first_note, instrument, played, played_notes, route,
    routed, sound, switched_off, text, typed, whole, CHUNK, HELD_SECONDS, PITCH, RATE, VELOCITY,
};
use llamatron_tests::tried_settings::{TriedRow, TriedType};
use llamatron_tests::{set_text, test_names};

use crate::item_test::{test, test_of_each};

/// The knobs a drum machine's voice has.
const DRUM_KNOBS: usize = 5;

/// How many notes the test plays.
const NOTES_PLAYED: usize = 8;

/// How far a first note runs on into a second, as a glided step's does.
const OVERLAP_SECONDS: f64 = 0.02;

const TAIL_AFTER_SECONDS: f64 = 0.05;

const FIFTH: f64 = 7.0;

const MIX_LOUDER: f64 = 2.0;

const STARTS_APART: f64 = 1.5;

/// The second note ends a held note after it starts, and the playing runs three held notes long; a glide plays the
/// overlap twice over.
const NOTES_HELD: i64 = 2;

const PLAYED_HELD: i64 = 3;

const OVERLAPS_PLAYED: i64 = 2;

/// The data file of the trials of the controls tried apart, beside the tests, and its keys.
const TRIALS_FILE: &str = "sounds/synth_trials.yml";

/// The tests of this file, that of every setting a test for each type of part.
pub(super) fn tests() -> Vec<Trial> {
    let mut tests =
        test_of_each(TriedType::every(), TriedType::name, every_synth_control_changes_the_sound);
    tests.extend([
        test(every_control_tried_apart_changes_the_sound),
        test(an_instruments_mixer_and_pan_reach_the_engine),
        test(every_effect_at_full_mix_sounds),
        test(every_effect_bypassed_leaves_the_sound_as_it_was),
        test(every_drum_knob_changes_the_hit),
        test(a_midi_cc_in_the_matrix_moves_its_destination),
        test(every_engine_slides_a_glided_step_without_striking_it_again),
        test(oscillators_in_tune_mix_rather_than_lock),
        test(every_engine_plays_the_same_twice_within_its_headroom),
        test(to_amp_off_opens_the_amp_by_the_notes_gate_without_a_click),
    ]);
    tests
}

/// A setting switched on.
fn switched_on() -> Data {
    Data::Bool(true)
}

/// The trials of the controls tried apart, from their data file: each control's name, and a sound before and after.
fn trials() -> Vec<(String, Data, Data)> {
    let data = load(&set_text(TRIALS_FILE)).expect("the trials' file is YAML");
    let entries = data.get(test_names::TRIALS).and_then(Data::as_list).expect("the trials' list");
    entries
        .iter()
        .map(|entry| {
            let name = entry
                .get(llamatron_strings::text::fill::NAME)
                .and_then(Data::as_str)
                .expect("a trial's name")
                .to_string();
            let before = entry.get(test_names::BEFORE).cloned().expect("a trial's sound before");
            let after = entry.get(test_names::AFTER).cloned().expect("a trial's sound after");
            (name, before, after)
        })
        .collect()
}

/// A note of an instrument overlapped by a second, as a glided step runs into the next, played through the engine so
/// that the instrument slides or strikes the second afresh as its Glide switch says.
fn slid(instrument: &Instrument, first: f64, second: f64) -> Vec<f32> {
    let spec = sent_spec(instrument);
    let mut engine = llamatron_backend::engine::AudioEngine::new(RATE, None);
    engine.set_instrument(0, Box::new(Patch::compiled(&spec, RATE)));
    let held = (HELD_SECONDS * RATE) as i64;
    let overlap = (OVERLAP_SECONDS * RATE) as i64;
    let note = |sample: i64, kind: i64, pitch: f64| llamatron_backend::engine::EngineEvent {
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
    engine.schedule(note(0, llamatron_backend::constants::wire::event::NOTE_ON, first));
    engine.schedule(note(held, llamatron_backend::constants::wire::event::NOTE_ON, second));
    engine.schedule(note(
        held + overlap,
        llamatron_backend::constants::wire::event::NOTE_OFF,
        first,
    ));
    engine.schedule(note(
        NOTES_HELD * held,
        llamatron_backend::constants::wire::event::NOTE_OFF,
        second,
    ));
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

/// The settings tried apart from the rest: a list of steps and how fast it goes, what one note leaves the next,
/// Growl's Duo, which acts only with two keys held (`synths/growl_oscillator.rs`),
/// Speech's Note trigger, which changes what each note of a pattern says (`synths/speech.rs`), the Guitar's Palm mute
/// depth, Bend amount and Bend time, which act only on a note with Palm mute or Bend (`synths/guitar.rs`), its Strum
/// chords, which acts only on notes that start together (`synths/guitar_chords.rs`), its Pick noise, which sounds
/// before a note as the hand lands (`synths/guitar_pick_noise.rs`), its Strings ring, which acts once a note has ended,
/// and its Ring time, which acts once no note is down (`synths/guitar_ringing.rs`), the bass's Tuning, which acts only
/// on a note its strings place apart (`synths/guitar_bass.rs`), and the drum's knobs, which a hit renders apart.
fn tried_apart(part_type: &str, setting: &str) -> bool {
    matches!(
        (part_type, setting),
        (spec::SID, spec::ARPEGGIO | spec::ARPEGGIO_SPEED | spec::FRAME_RATE)
            | (spec::VACTROL, spec::MEMORY)
            | (growl::NAME, growl::DUO)
            | (spec::SPEECH, spec::NOTE_TRIGGER)
            | (guitar::NAME, guitar::PALM_MUTE_DEPTH | guitar::BEND_AMOUNT | guitar::BEND_TIME)
            | (guitar::NAME, guitar::STRUM_CHORDS | guitar::PICK_NOISE)
            | (guitar::NAME, guitar::STRINGS_RING | guitar::RING_TIME | guitar::BASS_RING_TIME)
            | (guitar::NAME, guitar::BASS_TUNING)
            | (spec::DRUM, _)
    )
}

/// Every setting of a type of part: moved across its range, at least two of its values sound different.
fn every_synth_control_changes_the_sound(tried: &TriedType) {
    let unwired = tried.problems(unwired_control);
    assert!(unwired.is_empty(), "these controls change nothing: {unwired:#?}");
}

/// A control of one type of part, named by its part, type and setting, when moving its row across its range changes
/// nothing, or when its row is not shown with the settings it needs to be heard; None when it changes the sound, or is
/// tried apart.
fn unwired_control(part: &'static str, part_type: &str, setting: &str) -> Option<String> {
    if tried_apart(part_type, setting) {
        return None;
    }
    let tried = match TriedRow::of(part, part_type, setting)? {
        Ok(tried) => tried,
        Err(not_shown) => return Some(not_shown),
    };
    let values = tried.values();
    // A setting offering one value has nothing to move to.
    let fewest_values = 2;
    if values.len() < fewest_values {
        return None;
    }
    let playings: Vec<Vec<f32>> = values
        .iter()
        .filter_map(|value| tried.with_value(value))
        .map(|changed| played(&changed))
        .collect();
    let any_differ = playings.iter().skip(1).any(|playing| differs(&playings[0], playing));
    (!any_differ).then(|| format!("{part} {part_type} {setting}"))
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
    // Restart is heard from the second note on: Each note starts the LFO again with it, On play lets it run on.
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
    if !differs(&restarting(spec::ON_PLAY), &restarting(spec::EACH_NOTE)) {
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

/// The energy of a playing from a time on, in seconds from the note's start.
fn energy_after(playing: &[f32], seconds: f64) -> f64 {
    energy_of(&playing[(seconds * RATE) as usize..])
}

/// An instrument's Mixer and Pan, as the Engine tab writes them, reach the engine: the submixer it plays into and where
/// it stands between the speakers.
fn an_instruments_mixer_and_pan_reach_the_engine() {
    let (last_mixer, hard_left) = (3, 0);
    let placed = |pairs: &[(&str, Data)]| {
        let mut instrument = settings(&[
            (FileLayout::NAME, text(test_names::TRIED)),
            (InstrumentWords::SOUND_ENGINE, text(SoundEngineWords::BUILT_IN)),
            (InstrumentWords::SOUND, sound(&[(OSCILLATORS, typed(spec::BASIC))])),
        ]);
        for (key, value) in pairs {
            instrument.set(key, value.clone());
        }
        let held = Instrument::from_data(&instrument).expect("the instrument is valid");
        let spec = sent_spec(&held);
        Patch::compiled(&spec, RATE).placing
    };
    let plain = placed(&[]);
    assert_eq!(plain.submixer, 0, "the first submixer by default");
    let middle = CENTER_PAN as f64 / RIGHTMOST_PAN as f64;
    assert_eq!(plain.pan, middle, "the middle by default");
    let moved = placed(&[(MIXER.name(), whole(last_mixer)), (PAN.name(), whole(hard_left))]);
    assert_eq!(moved.submixer, (last_mixer - 1) as usize);
    assert_eq!(moved.pan, 0.0);
}

/// An effect heard alone at a Mix of 100 still sounds, as a person hears it on an engine's defaults: MultiTap's echoes
/// ring on after the note, and every other effect plays the note through it.
fn every_effect_at_full_mix_sounds() {
    let after_the_note = HELD_SECONDS + TAIL_AFTER_SECONDS;
    let full_mix = 100;
    let asheville = (OSCILLATORS, typed(spec::ASHEVILLE));
    let through = |effect: &str| {
        let block = sound(&[(EFFECT, text(effect)), (spec::MIX, whole(full_mix))]);
        played(&instrument(sound(&[asheville.clone(), (EFFECTS, list(vec![block]))])))
    };
    let dry = played(&instrument(sound(std::slice::from_ref(&asheville))));
    let delayed = through(llamatron_synthesis::effects::multitap::constants::NAME);
    assert!(
        energy_after(&delayed, after_the_note) > energy_after(&dry, after_the_note),
        "MultiTap's echoes ring on after the note"
    );
    for effect in llamatron_synthesis::effects::REGISTRY.iter().map(|entry| entry.name) {
        let wet = through(effect);
        let audible_share = 0.01;
        assert!(
            energy_after(&wet, 0.0) > energy_after(&dry, 0.0) * audible_share,
            "{effect} at full Mix is heard"
        );
    }
}

/// Every effect, bypassed, lets the sound through untouched, as if its slot were empty; switched back on, it is heard.
fn every_effect_bypassed_leaves_the_sound_as_it_was() {
    let full_mix = 100;
    let asheville = (OSCILLATORS, typed(spec::ASHEVILLE));
    let through = |effect: &str, bypass: Data| {
        let block =
            sound(&[(EFFECT, text(effect)), (spec::MIX, whole(full_mix)), (BYPASS, bypass)]);
        played(&instrument(sound(&[asheville.clone(), (EFFECTS, list(vec![block]))])))
    };
    let dry = played(&instrument(sound(std::slice::from_ref(&asheville))));
    for effect in llamatron_synthesis::effects::REGISTRY.iter().map(|entry| entry.name) {
        assert!(
            !differs(&through(effect, switched_on()), &dry),
            "{effect} bypassed changes the sound"
        );
    }
    let echoes = llamatron_synthesis::effects::multitap::constants::NAME;
    assert!(differs(&through(echoes, switched_off()), &dry), "MultiTap not bypassed is heard");
}

/// Each of MechaDrum's five knobs changes each drum's hit, moved from its lowest to its highest with the others in the
/// middle.
fn every_drum_knob_changes_the_hit() {
    let knob_names = ["pitch", "decay", "color", "shape", "sweep"];
    let middle = 64.0;
    let (lowest, highest) = (0.0, 127.0);
    let note = 60.0;
    let mut unwired = Vec::new();
    for machine in REGISTRY.iter().map(|entry| entry.name) {
        for (place, knob) in knob_names.iter().enumerate() {
            let hit_at = |value: f64| {
                let mut knobs = [middle; DRUM_KNOBS];
                knobs[place] = value;
                render_hit(&DrumNote {
                    machine,
                    knobs: &knobs,
                    pitch: note,
                    velocity: VELOCITY,
                    rate: RATE,
                    seed: PlaySeed::default(),
                })
            };
            let (low, high) = (hit_at(lowest), hit_at(highest));
            let longer = low.len().max(high.len());
            let padded = |hit: &[f32]| {
                let mut samples = hit.to_vec();
                samples.resize(longer, 0.0);
                samples
            };
            if !differs(&padded(&low), &padded(&high)) {
                unwired.push(format!("{machine} {knob}"));
            }
        }
    }
    assert!(unwired.is_empty(), "these drum knobs change nothing: {unwired:#?}");
}

/// A MIDI CC routed through the Mod Matrix moves what it is routed to: the same note with CC 74 at its lowest and at its
/// highest, routed to the cutoff, sounds different, and a CC the matrix does not read changes nothing.
fn a_midi_cc_in_the_matrix_moves_its_destination() {
    let (cutoff_cc, other_cc, lowest, highest, amount) = (74, 20, 0.0, 127.0, 80);
    let control = format!("{}{cutoff_cc}", spec::CC);
    let instrument =
        instrument(sound(&[(spec::MATRIX, list(vec![route(&control, spec::CUTOFF, amount)]))]));
    let spec = sent_spec(&instrument);
    let at = |number: usize, control: f64| {
        let mut patch = Patch::compiled(&spec, RATE);
        patch.set_control(number, control);
        let mut voice = Voice::new(first_note());
        patch.begin(&mut voice);
        let mut out = Vec::new();
        let chunks = (HELD_SECONDS * RATE) as usize / CHUNK;
        for chunk in 0..chunks {
            patch.ready(CHUNK);
            patch.buffer[..CHUNK].fill(0.0);
            patch.play(&mut voice, (chunk * CHUNK) as i64, CHUNK);
            patch.finish(CHUNK);
            out.extend_from_slice(&patch.buffer[..CHUNK]);
        }
        out
    };
    assert!(differs(&at(cutoff_cc, lowest), &at(cutoff_cc, highest)), "CC 74 moves the cutoff");
    assert!(
        !differs(&at(other_cc, lowest), &at(other_cc, highest)),
        "a CC the matrix does not read changes nothing"
    );
}

/// On every engine but the drums whose type offers Glide, a one-voice instrument with Glide on slides into an
/// overlapping note on the voice it was playing, its pitch moved and nothing struck again: a glided step never restarts
/// the amp envelope or the filter's. The first note's voice is the one still sounding, at the second note's pitch. A
/// type that offers no Glide strikes the second note afresh, unless its notes that touch are one held note (Drone's),
/// which takes the voice on too.
fn every_engine_slides_a_glided_step_without_striking_it_again() {
    let (first, second) = (PITCH, PITCH + FIFTH);
    let held = (HELD_SECONDS * RATE) as i64;
    let overlap = (OVERLAP_SECONDS * RATE) as i64;
    let (first_voice, glide_ms) = (1, 60);
    let engines = oscillators::offered();
    for (engine_name, _) in engines.iter().filter(|(name, _)| *name != spec::DRUM) {
        let one_voice_gliding = sound(&[
            (OSCILLATORS, typed(engine_name)),
            (spec::VOICES, whole(1)),
            (GLIDES, Data::Bool(true)),
            (spec::GLIDE, whole(glide_ms)),
        ]);
        let instrument = instrument(one_voice_gliding);
        let spec = sent_spec(&instrument);
        let mut engine = llamatron_backend::engine::AudioEngine::new(RATE, None);
        engine.set_instrument(0, Box::new(Patch::compiled(&spec, RATE)));
        let note = |sample: i64, kind: i64, pitch: f64| llamatron_backend::engine::EngineEvent {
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
        engine.schedule(note(0, llamatron_backend::constants::wire::event::NOTE_ON, first));
        engine.schedule(note(held, llamatron_backend::constants::wire::event::NOTE_ON, second));
        engine.schedule(note(
            held + overlap,
            llamatron_backend::constants::wire::event::NOTE_OFF,
            first,
        ));
        let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
        let mut start = 0;
        while start < held + OVERLAPS_PLAYED * overlap {
            engine.render(start, &mut left, &mut right);
            start += CHUNK as i64;
        }
        let slid = engine.sounding() == vec![(first_voice, second)];
        let kind = Sound::of(&instrument).part_type(OSCILLATORS);
        let joins = Patch::compiled(&spec, RATE).joins_notes();
        assert_eq!(
            slid,
            offers_glide(&kind) || joins,
            "{engine_name} slides on its first voice only where its type offers Glide or joins notes that touch"
        );
    }
}

/// Oscillators run free, so that two in tune mix rather than lock: a saw and a square started together add up to a saw
/// an octave up, no louder than the saw alone, while running free they are on average far louder, as two unrelated
/// waves are, and each note starts them differently. Asheville's, with Drift at nothing, so that only their phases
/// differ.
fn oscillators_in_tune_mix_rather_than_lock() {
    let notes = [PITCH; NOTES_PLAYED];
    let (eight_foot, quiet_mix) = (8, 100);
    let energy = |waves: &[(&str, Data)]| {
        let mut oscillators = vec![
            (spec::TYPE, text(spec::ASHEVILLE)),
            (spec::OSC1_RANGE, whole(eight_foot)),
            (spec::OSC2_RANGE, whole(eight_foot)),
            (spec::OSC1_TUNE, whole(0)),
            (spec::OSC2_TUNE, whole(0)),
            (spec::OSC3_ON, switched_off()),
            (DRIFT, whole(0)),
        ];
        oscillators.extend(waves.iter().cloned());
        let played_sound =
            sound(&[(OSCILLATORS, sound(&oscillators)), (SoundWords::FILTER, typed(spec::NONE))]);
        let out = played_notes(&instrument(played_sound), &notes);
        let note = out.len() / notes.len();
        (0..notes.len()).map(|n| energy_of(&out[n * note..(n + 1) * note])).collect::<Vec<f64>>()
    };
    let saw_alone = [
        (spec::OSC1_WAVE, text(spec::SAW)),
        (spec::OSC1_MIX, whole(quiet_mix)),
        (spec::OSC2_ON, switched_off()),
    ];
    let saw_and_square = [
        (spec::OSC1_WAVE, text(spec::SAW)),
        (spec::OSC1_MIX, whole(quiet_mix)),
        (spec::OSC2_WAVE, text(spec::SQUARE)),
        (spec::OSC2_MIX, whole(quiet_mix)),
    ];
    let saw = energy(&saw_alone);
    let mixed = energy(&saw_and_square);
    let average = |energies: &[f64]| energies.iter().sum::<f64>() / energies.len() as f64;
    assert!(
        average(&mixed) > MIX_LOUDER * average(&saw),
        "{} against {}",
        average(&mixed),
        average(&saw)
    );
    let spread = mixed.iter().cloned().fold(f64::MIN, f64::max)
        / mixed.iter().cloned().fold(f64::MAX, f64::min);
    assert!(spread > STARTS_APART, "each note starts the oscillators afresh: {spread}");
}

/// Every type of oscillators a normal track takes, walked from their registry, plays the same note the same way every time, so that every
/// render is the same, and keeps within its headroom: its voice, before the instrument's Volume and the engine's safety,
/// peaks under half as much again as full scale. The drum machines are held by their own tests.
fn every_engine_plays_the_same_twice_within_its_headroom() {
    let headroom = 1.5f32;
    let taken = |name: &&str| oscillators::is_taken(name, Suitability::Any);
    let engines = oscillators::REGISTRY.iter().map(|entry| entry.name).filter(taken);
    for engine in engines {
        let plain = sound(&[(OSCILLATORS, typed(engine))]);
        let first = played(&instrument(plain.clone()));
        assert_eq!(first, played(&instrument(plain)), "{engine} plays the same twice");
        let peak = first.iter().fold(0.0f32, |most, sample| most.max(sample.abs()));
        assert!(peak > 0.0 && peak < headroom, "{engine}: {peak}");
    }
}

/// With To Amp off, the note's gate opens the Amp, as a gate patched into an amp
/// would: Env 1 shapes nothing heard, the note starts without a click, sounds while held and falls silent just after
/// its release.
fn to_amp_off_opens_the_amp_by_the_notes_gate_without_a_click() {
    use llamatron_synthesis::synth::{amp, filters};
    let gated = routed(
        filters::NO_FILTER,
        amp::clean::CLEAN.name,
        &[(spec::DISCONNECT_AMP, switched_on())],
    );
    assert!(!envelope_heard(&gated, spec::ENV1), "Env 1 shapes nothing heard");
    let playing = played(&instrument(gated));
    let (first_sample, quiet) = (0, 1e-3);
    assert!(f64::from(playing[first_sample].abs()) < quiet, "no click as it starts");
    let held_most = playing[..(HELD_SECONDS * RATE) as usize]
        .iter()
        .fold(0.0_f32, |most, sample| most.max(sample.abs()));
    let heard = 0.1;
    assert!(f64::from(held_most) > heard, "sounds while held: {held_most}");
    let after_release = HELD_SECONDS + TAIL_AFTER_SECONDS;
    assert_eq!(energy_after(&playing, after_release), 0.0, "silent just after its release");
}
