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
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::constants::spec::{BYPASS, DRIFT, EFFECT, EFFECTS, GLIDES, OSCILLATORS};
use llamatron_synthesis::drums::{render_hit, DrumNote, REGISTRY};
use llamatron_synthesis::dsp::{PlaySeed, MAX_VELOCITY};
use llamatron_synthesis::synth::note_details::NoteDetails;
use llamatron_synthesis::synth::oscillators::growl::constants as growl;
use llamatron_synthesis::synth::oscillators::guitar::constants as guitar;
use llamatron_synthesis::synth::oscillators::{self, offers_glide, Suitability};
use llamatron_tests_sound::item_test::{test, test_of_each};
use llamatron_tests_sound::sounds::{list, sent_spec};
use llamatron_tests_sound::synth_playing::{
    differs, energy_of, envelope_heard, first_note, instrument, played, played_notes, route,
    routed, sound, switched_off, switched_on, text, typed, whole, CHUNK, HELD_SECONDS, PITCH, RATE,
    VELOCITY,
};
use llamatron_tests_sound::tried_settings::{TriedRow, TriedType};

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

/// A glide plays the overlap twice over.
const OVERLAPS_PLAYED: i64 = 2;

/// The tests of this file, that of every setting a test for each type of part.
pub(super) fn tests() -> Vec<Trial> {
    let mut tests =
        test_of_each(TriedType::every(), TriedType::name, every_synth_control_changes_the_sound);
    tests.extend([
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

/// The settings tried apart from the rest, each by a test of `src/tests_sets/`: a list of steps and how fast it goes,
/// what one note leaves the next, Growl's Duo, which acts only with two keys held (`synths/growl_oscillator.rs`),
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

/// The energy of a playing from a time on, in seconds from the note's start.
fn energy_after(playing: &[f32], seconds: f64) -> f64 {
    energy_of(&playing[(seconds * RATE) as usize..])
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
        let kind = instrument.sound().part_type(OSCILLATORS);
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
