// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The engine's tests.
use rmpv::Value;

use super::*;
use crate::dsp::testing::{RATE, TENTH_SECOND};

/// The voices a basic test instrument has; its envelopes' quick attack and short release, and its glide, in seconds;
/// the velocity its notes play at; the notes the tests play, middle C and the C under it; and the chunk the engine
/// renders.
const FOUR_VOICES: i64 = 4;
const QUICK_ATTACK: f64 = 0.001;
const SHORT_RELEASE: f64 = 0.05;
const GLIDE_SECONDS: f64 = 0.06;
const VELOCITY: f64 = 100.0;
const MIDDLE_C: f64 = 60.0;
const LOW_C: f64 = 48.0;
const CHUNK: usize = 128;
/// Forty chunks, long enough for a note to sound and be released.
const FORTY_CHUNKS: usize = 40;

fn basic() -> Box<Patch> {
    basic_with_voices(FOUR_VOICES)
}

fn basic_with_voices(voices: i64) -> Box<Patch> {
    let oscillators = Value::Map(vec![
        (spec::TYPE.into(), spec::BASIC.into()),
        (
            spec::OSCILLATORS.into(),
            Value::Array(vec![Value::Array(vec![
                spec::SAW.into(),
                0.into(),
                1.0.into(),
            ])]),
        ),
    ]);
    let envelope = Value::Map(vec![
        (spec::TYPE.into(), spec::ADSR.into()),
        (spec::ATTACK.into(), QUICK_ATTACK.into()),
        (spec::RELEASE.into(), SHORT_RELEASE.into()),
    ]);
    let spec = Value::Map(vec![
        (spec::OSCILLATORS.into(), oscillators),
        (
            spec::ENVELOPES.into(),
            Value::Array(vec![envelope.clone(), envelope.clone(), envelope]),
        ),
        (spec::VOICES.into(), voices.into()),
        (spec::GLIDE.into(), GLIDE_SECONDS.into()),
    ]);
    Box::new(Patch::compiled(&spec, RATE))
}

fn note(sample: i64, kind: i64, pitch: f64) -> Event {
    Event {
        sample,
        order: 0,
        kind,
        instrument: 0,
        pitch,
        velocity: VELOCITY,
        hit: None,
    }
}

/// A ladder-filtered saw whose Env 2 sweeps a low cutoff through an Env amount, with Disconnect filter on or off.
fn swept(env_amount: f64, disconnected: bool) -> Vec<f32> {
    swept_with(env_amount, disconnected, Vec::new())
}

/// The same, with Mod Matrix routes.
fn swept_with(env_amount: f64, disconnected: bool, routes: Vec<Value>) -> Vec<f32> {
    let oscillators = Value::Map(vec![
        (spec::TYPE.into(), spec::BASIC.into()),
        (
            spec::OSCILLATORS.into(),
            Value::Array(vec![Value::Array(vec![
                spec::SAW.into(),
                0.into(),
                1.0.into(),
            ])]),
        ),
    ]);
    let envelope = Value::Map(vec![
        (spec::TYPE.into(), spec::ADSR.into()),
        (spec::ATTACK.into(), QUICK_ATTACK.into()),
        (spec::RELEASE.into(), SHORT_RELEASE.into()),
    ]);
    let low_cutoff = 200.0;
    let filter = Value::Map(vec![
        (spec::TYPE.into(), spec::LADDER.into()),
        (spec::CUTOFF.into(), low_cutoff.into()),
        (spec::ENV_AMOUNT.into(), env_amount.into()),
    ]);
    let spec = Value::Map(vec![
        (spec::OSCILLATORS.into(), oscillators),
        (
            spec::ENVELOPES.into(),
            Value::Array(vec![envelope.clone(), envelope.clone(), envelope]),
        ),
        (spec::FILTER.into(), filter),
        (spec::DISCONNECT_FILTER.into(), disconnected.into()),
        (spec::MATRIX.into(), Value::Array(routes)),
    ]);
    let mut engine = Engine::new(RATE, None);
    engine.set_instrument(0, Box::new(Patch::compiled(&spec, RATE)));
    engine.schedule(note(0, NOTE_ON, LOW_C));
    let chunk = 512;
    let (mut left, mut right) = (vec![0.0; chunk], vec![0.0; chunk]);
    engine.render(0, &mut left, &mut right);
    left
}

/// With no Env amount, Env2's level is never worked out, and the note sounds exactly as when something else makes it
/// work Env2 out, here a Mod Matrix route of nothing: the skipped path and the worked one are the same.
#[test]
fn an_env2_nothing_hears_is_skipped_without_changing_the_sound() {
    let skipped = swept_with(0.0, false, Vec::new());
    let route = Value::Map(vec![
        (spec::SOURCE.into(), spec::ENV2.into()),
        (spec::VIA.into(), spec::NONE.into()),
        (spec::DESTINATION.into(), spec::PITCH.into()),
        (spec::AMOUNT.into(), 0.0.into()),
    ]);
    let worked = swept_with(0.0, false, vec![route]);
    assert_eq!(skipped, worked);
}

/// Disconnect filter unhooks Env 2 from the cutoff: the note sounds as if the Env amount were nothing, and unlike the
/// same note with Env 2 sweeping the filter open.
#[test]
fn disconnect_filter_leaves_the_cutoff_where_the_filter_sets_it() {
    let full_amount = 1.0;
    let disconnected = swept(full_amount, true);
    assert_eq!(disconnected, swept(0.0, false));
    assert_ne!(disconnected, swept(full_amount, false));
}

/// A delay's echoes ring out after the last note ends: a short note through a half-second echo is heard again half a
/// second later, when no voice plays any more.
#[test]
fn a_delays_echoes_ring_out_after_the_last_note() {
    let mut spec = Value::Map(Vec::new());
    let oscillators = Value::Map(vec![
        (spec::TYPE.into(), spec::BASIC.into()),
        (
            spec::OSCILLATORS.into(),
            Value::Array(vec![Value::Array(vec![
                spec::SAW.into(),
                0.into(),
                1.0.into(),
            ])]),
        ),
    ]);
    let (quickest_release, echo_seconds, feedback, note_seconds, echo_ends, heard) =
        (0.01, 0.5, 0.5, 0.1, 0.6, 0.01);
    let envelope = Value::Map(vec![
        (spec::TYPE.into(), spec::ADSR.into()),
        (spec::ATTACK.into(), QUICK_ATTACK.into()),
        (spec::RELEASE.into(), quickest_release.into()),
    ]);
    let milliseconds = 1000.0;
    let delay = Value::Map(vec![
        (
            spec::EFFECT.into(),
            crate::parts::effects::multitap::names::NAME.into(),
        ),
        (spec::SYNC.into(), false.into()),
        (
            crate::parts::effects::multitap::names::TAP1_MS.into(),
            (echo_seconds * milliseconds).into(),
        ),
        (
            crate::parts::effects::multitap::names::TAP1_LEVEL.into(),
            1.0.into(),
        ),
        (
            crate::parts::effects::multitap::names::TAP1_ON.into(),
            true.into(),
        ),
        (
            crate::parts::effects::multitap::names::TAP2_ON.into(),
            false.into(),
        ),
        (
            crate::parts::effects::multitap::names::TAP3_ON.into(),
            false.into(),
        ),
        (
            crate::parts::effects::multitap::names::TAP4_ON.into(),
            false.into(),
        ),
        (spec::FEEDBACK.into(), feedback.into()),
        (spec::MIX.into(), 1.0.into()),
    ]);
    if let Value::Map(pairs) = &mut spec {
        pairs.push((spec::OSCILLATORS.into(), oscillators));
        pairs.push((
            spec::ENVELOPES.into(),
            Value::Array(vec![envelope.clone(), envelope.clone(), envelope]),
        ));
        pairs.push((spec::EFFECTS.into(), Value::Array(vec![delay])));
    }
    let rate = 48000.0;
    let mut engine = Engine::new(rate, None);
    engine.set_instrument(0, Box::new(Patch::compiled(&spec, rate)));
    let note_ends = (note_seconds * rate) as i64;
    engine.schedule(note(0, NOTE_ON, MIDDLE_C));
    engine.schedule(note(note_ends, NOTE_OFF, MIDDLE_C));
    let chunk = 512;
    let (mut left, mut right) = (vec![0.0; chunk], vec![0.0; chunk]);
    let mut loudest_echo = 0.0f32;
    let echo_from = (echo_seconds * rate) as i64;
    let echo_to = (echo_ends * rate) as i64;
    let mut start = 0;
    while start < (1.0 * rate) as i64 {
        engine.render(start, &mut left, &mut right);
        if start >= echo_from && start < echo_to {
            loudest_echo = left
                .iter()
                .fold(loudest_echo, |most, sample| most.max(sample.abs()));
        }
        start += chunk as i64;
    }
    assert!(loudest_echo > heard, "the echo is heard: {loudest_echo}");
}

#[test]
fn a_note_begins_on_its_exact_sample() {
    let mut engine = Engine::new(RATE, None);
    engine.set_instrument(0, basic());
    let (begins, settled) = (70, 72);
    engine.schedule(note(begins, NOTE_ON, MIDDLE_C));
    let mut mix = vec![0.0; CHUNK];
    let mut right = vec![0.0; CHUNK];
    engine.render(0, &mut mix, &mut right);
    // The guard's high pass lets nothing through before the note, and the note sounds from its sample.
    assert!(mix[..begins as usize].iter().all(|sample| *sample == 0.0));
    assert!(mix[settled as usize..].iter().any(|sample| *sample != 0.0));
}

#[test]
fn a_released_note_falls_silent_and_its_voice_is_freed() {
    let mut engine = Engine::new(RATE, None);
    engine.set_instrument(0, basic());
    engine.schedule(note(0, NOTE_ON, MIDDLE_C));
    engine.schedule(note(TENTH_SECOND as i64, NOTE_OFF, MIDDLE_C));
    let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
    let chunks: usize = 200;
    for chunk in 0..chunks {
        engine.render((chunk * CHUNK) as i64, &mut left, &mut right);
    }
    assert_eq!(engine.voices_in_order().len(), 0);
}

/// A one-voice instrument slides only into a note that overlaps the last: an end that lands a few samples after the
/// next start, as the live clocks can put it, still strikes the next note afresh, while a gliding note's overlap slides.
#[test]
fn a_one_voice_instrument_slides_only_into_a_real_overlap() {
    let (start, next, low, high) = (0, 4800, 48.0, 55.0);
    let sounding_voice = |late: i64| {
        let mut engine = Engine::new(RATE, None);
        engine.set_instrument(0, basic_with_voices(1));
        engine.schedule(note(start, NOTE_ON, low));
        engine.schedule(note(next, NOTE_ON, high));
        engine.schedule(note(next + late, NOTE_OFF, low));
        let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
        for chunk in 0..FORTY_CHUNKS {
            engine.render((chunk * CHUNK) as i64, &mut left, &mut right);
        }
        engine
            .voices_in_order()
            .iter()
            .filter(|voice| voice.cut_at.is_none())
            .map(|voice| voice.id)
            .max()
    };
    let (jitter, overlap) = (20, 1000);
    let first_voice = Some(1);
    assert_ne!(
        sounding_voice(jitter),
        first_voice,
        "struck afresh on a voice of its own"
    );
    assert_eq!(
        sounding_voice(overlap),
        first_voice,
        "slid on the first note's voice"
    );
}

/// A one-voice instrument given a chord plays its lowest note, whichever order the chord's notes arrive in.
#[test]
fn a_one_voice_instrument_plays_a_chords_lowest_note() {
    let (low, middle, high) = (48.0, 52.0, 55.0);
    for order in [
        [high, low, middle],
        [low, high, middle],
        [middle, high, low],
    ] {
        let mut engine = Engine::new(RATE, None);
        engine.set_instrument(0, basic_with_voices(1));
        for pitch in order {
            engine.schedule(note(0, NOTE_ON, pitch));
        }
        let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
        engine.render(0, &mut left, &mut right);
        let sounding: Vec<f64> = engine
            .sounding()
            .into_iter()
            .map(|(_, pitch)| pitch)
            .collect();
        assert_eq!(sounding, vec![low], "{order:?}");
    }
}

/// A one-voice instrument struck again during its last note's release restrikes in place, its envelope rising from
/// where it had fallen rather than from silence beside a cut voice, so that it does not click.
#[test]
fn a_one_voice_instrument_restruck_rises_from_where_it_was() {
    let mut engine = Engine::new(RATE, None);
    let mut patch = basic_with_voices(1);
    patch.glides = false;
    engine.set_instrument(0, patch);
    let (pitch, released, again) = (60.0, 4800, 4900);
    engine.schedule(note(0, NOTE_ON, pitch));
    engine.schedule(note(released, NOTE_OFF, pitch));
    let a_tone = 2.0;
    engine.schedule(note(again, NOTE_ON, pitch + a_tone));
    let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
    for chunk in 0..FORTY_CHUNKS {
        engine.render((chunk * CHUNK) as i64, &mut left, &mut right);
    }
    assert_eq!(
        engine.voices_in_order().len(),
        1,
        "one voice, not a cut one fading beside a new one"
    );
    assert!(
        engine.voices_in_order()[0].envelope_starts()[0] > 0.0,
        "Env1 rose from where it was"
    );
}

/// Several instruments shared among helper threads sound exactly as they do worked out on the audio thread alone,
/// sample for sample, since each instrument touches only itself and they are mixed in their order.
#[test]
fn instruments_shared_among_helpers_sound_the_same_as_on_one_thread() {
    let instruments = 6;
    let helpers = 3;
    let played = |shared: bool| {
        let mut engine = Engine::new(RATE, None);
        engine.workers =
            workers::Workers::with_helpers(MOST_INSTRUMENTS, if shared { helpers } else { 0 });
        let chord = [0.0, 4.0, 7.0];
        for instrument in 0..instruments {
            engine.set_instrument(instrument, basic_with_voices(chord.len() as i64));
            for (place, step) in chord.iter().enumerate() {
                let mut event = note(
                    place as i64 * CHUNK as i64,
                    NOTE_ON,
                    LOW_C + instrument as f64 + step,
                );
                event.instrument = instrument;
                engine.schedule(event);
            }
        }
        let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
        let mut heard = Vec::new();
        for chunk in 0..FORTY_CHUNKS {
            engine.shares = shared;
            engine.render((chunk * CHUNK) as i64, &mut left, &mut right);
            heard.extend_from_slice(&left);
        }
        heard
    };
    let alone = played(false);
    assert!(
        alone.iter().any(|sample| *sample != 0.0),
        "the instruments sound"
    );
    assert_eq!(
        played(true),
        alone,
        "shared among helpers, every sample the same"
    );
}

/// An instrument whose every voice is busy takes its oldest for a new note and restarts it in place, as an analog
/// polysynth reassigns a voice: it never sounds more voices than it may, none fades beside the new note, the new
/// note rises from where the taken voice was, and the next note takes the next oldest.
#[test]
fn a_busy_instrument_restarts_its_oldest_voice_in_place() {
    let most = 2;
    let mut engine = Engine::new(RATE, None);
    engine.set_instrument(0, basic_with_voices(most));
    let (first, second, third, fourth) = (60.0, 64.0, 67.0, 71.0);
    let later = 2400;
    engine.schedule(note(0, NOTE_ON, first));
    engine.schedule(note(0, NOTE_ON, second));
    engine.schedule(note(later, NOTE_ON, third));
    engine.schedule(note(later + later, NOTE_ON, fourth));
    let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
    for chunk in 0..FORTY_CHUNKS {
        engine.render((chunk * CHUNK) as i64, &mut left, &mut right);
    }
    let pitches: Vec<f64> = engine
        .voices_in_order()
        .iter()
        .map(|voice| voice.pitch)
        .collect();
    assert_eq!(
        pitches,
        vec![third, fourth],
        "the oldest taken each time, no voice beside"
    );
    assert!(
        engine
            .voices_in_order()
            .iter()
            .all(|voice| voice.envelope_starts()[0] > 0.0),
        "each new note rose from where its voice was"
    );
}

#[test]
fn the_callbacks_work_allocates_nothing_once_its_instruments_are_set() {
    let instruments = 6;
    let (bin, _trash) = rtrb::RingBuffer::new(CHUNK);
    let mut engine = Engine::new(RATE, Some(bin));
    for number in 0..instruments {
        engine.set_instrument(number, basic());
    }
    let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
    // Each note is let go halfway through its chunk.
    let halves = 2;
    let released = (CHUNK / halves) as i64;
    let played = |engine: &mut Engine, left: &mut [f32], right: &mut [f32], first: usize| {
        for chunk in first..first + FORTY_CHUNKS {
            let start = (chunk * CHUNK) as i64;
            for number in 0..instruments {
                let pitch = MIDDLE_C + number as f64;
                engine.schedule(Event {
                    instrument: number,
                    ..note(start, NOTE_ON, pitch)
                });
                engine.schedule(Event {
                    instrument: number,
                    ..note(start + released, NOTE_OFF, pitch)
                });
            }
            engine.render(start, left, right);
        }
    };
    played(&mut engine, &mut left, &mut right, 0);
    assert_no_alloc::reset_violation_count();
    assert_no_alloc::assert_no_alloc(|| {
        played(&mut engine, &mut left, &mut right, FORTY_CHUNKS);
    });
    assert_eq!(
        assert_no_alloc::violation_count(),
        0,
        "the callback's work allocated"
    );
}
