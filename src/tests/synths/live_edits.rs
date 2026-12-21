// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's sound edited while its notes sound, as playback writes the sound and the engine takes each edit:
//! the edit's new sound goes on from everything the old one remembered, so that what was not edited plays on as it was,
//! and a voice keeps nothing of the old sound's settings, so that what was edited is heard on the notes sounding.

use llamatron_backend::constants::wire::event::{
    CONTROL, NOTE_OFF, NOTE_ON, TEMPO_COARSE, TEMPO_FINE,
};
use llamatron_backend::constants::wire::{TEMPO_TENTHS, VALUE_PART};
use llamatron_backend::engine::{AudioEngine, EngineEvent};
use llamatron_backend::instrument::patch::Patch;
use llamatron_core::data::Data;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::file_format::{FilterSharingWords, SoundWords};
use llamatron_synthesis::constants::spec::{
    self, EFFECT, EFFECTS, ENVELOPES, FILTER_SHARING, LFOS, OSCILLATORS,
};
use llamatron_synthesis::dsp::MAX_VELOCITY;
use llamatron_synthesis::effects;
use llamatron_synthesis::synth::oscillators::drone::constants as drone;
use llamatron_synthesis::synth::oscillators::{self, Suitability};
use llamatron_tests::sounds::{list, sent_spec};

use crate::synths::testing::{
    differs, edit_turns, energy_of, instrument, route, sound, text, typed, whole, EditPlayings,
    CHUNK, PITCH, RATE, VELOCITY,
};

/// How many chunks are played before the edit, and in all.
const CHUNKS_BEFORE: usize = 40;
const CHUNKS: usize = 80;
/// The chord held: the test note, a major third and a fifth above.
const CHORD: [f64; 3] = [PITCH, PITCH + 4.0, PITCH + 7.0];
/// The song's tempo, in quarter notes a minute, and the mod wheel's place among the CCs and the value it is sent.
const TEMPO: i64 = 128;
const MOD_WHEEL: f64 = 1.0;
const WHEEL_VALUE: f64 = 100.0;

/// Whether the chord is held through the edit, or let go before it, so that only what the effects still ring is heard.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Chord {
    Held,
    LetGo,
}

/// The chunk a chord let go ends at, half the way to the edit.
const LET_GO_CHUNK: usize = CHUNKS_BEFORE / 2;

/// A chord held while one instrument plays, at the song's tempo and with the mod wheel moved, and the instrument the
/// engine takes in its place partway, if any, sample by sample.
fn played_across(before: &Instrument, after: Option<&Instrument>) -> Vec<f32> {
    played_with(before, after, Chord::Held)
}

/// A chord held or let go while one instrument plays, and the instrument the engine takes in its place partway, if any.
fn played_with(before: &Instrument, after: Option<&Instrument>, chord: Chord) -> Vec<f32> {
    let mut engine = AudioEngine::new(RATE, None);
    engine.set_instrument(0, Box::new(Patch::compiled(&sent_spec(before), RATE)));
    let event = |sample: i64, kind: i64, pitch: f64, velocity: f64| EngineEvent {
        sample,
        order: 0,
        kind,
        instrument: 0,
        pitch,
        velocity,
        hit: None,
    };
    let tenths = TEMPO * TEMPO_TENTHS;
    engine.schedule(event(0, TEMPO_COARSE, 0.0, (tenths / VALUE_PART) as f64));
    engine.schedule(event(0, TEMPO_FINE, 0.0, (tenths % VALUE_PART) as f64));
    engine.schedule(event(0, CONTROL, MOD_WHEEL, WHEEL_VALUE));
    let let_go = (LET_GO_CHUNK * CHUNK) as i64;
    for pitch in CHORD {
        engine.schedule(event(0, NOTE_ON, pitch, VELOCITY * MAX_VELOCITY));
        if chord == Chord::LetGo {
            engine.schedule(event(let_go, NOTE_OFF, pitch, 0.0));
        }
    }
    let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
    let mut out = Vec::new();
    for chunk in 0..CHUNKS {
        if let Some(after) = after.filter(|_| chunk == CHUNKS_BEFORE) {
            engine.set_instrument(0, Box::new(Patch::compiled(&sent_spec(after), RATE)));
        }
        engine.render((chunk * CHUNK) as i64, &mut left, &mut right);
        out.extend_from_slice(&left);
    }
    out
}

/// An engine's sound moved by everything a sound remembers between samples apart from its voices: a free LFO and one
/// following the tempo on its pitch, the mod wheel on its cutoff, and a ladder shared by its notes, swept by Env 2 and
/// following the newest key.
fn remembering(engine: &str) -> Instrument {
    let (vibrato, wheel, sweep, tracking) = (10, 30, 50, 50);
    let (free_lfo, synced_lfo, wheel_source) = ("lfo1", "lfo2", "cc1");
    let free = sound(&[(spec::ON, Data::Bool(true))]);
    let synced = sound(&[(spec::ON, Data::Bool(true)), (spec::SYNC, Data::Bool(true))]);
    let ladder = sound(&[
        (spec::TYPE, text(spec::LADDER)),
        (spec::ENV_AMOUNT, whole(sweep)),
        (spec::KEY_TRACK, whole(tracking)),
    ]);
    instrument(sound(&[
        (OSCILLATORS, typed(engine)),
        (SoundWords::FILTER, ladder),
        (FILTER_SHARING, text(FilterSharingWords::SHARED)),
        (LFOS, list(vec![free, synced])),
        (
            spec::MATRIX,
            list(vec![
                route(free_lfo, spec::PITCH, vibrato),
                route(synced_lfo, spec::PITCH, vibrato),
                route(wheel_source, spec::CUTOFF, wheel),
            ]),
        ),
    ]))
}

/// On every engine a track takes, walked from their registry, a held chord's sound sent again unchanged, as an edit
/// that leaves the sound as it was sends it, plays on sample for sample as it would have: no LFO starts its cycle
/// again or loses the tempo, the mod wheel keeps its place, and the shared filter keeps its sweep and its memory.
#[test]
fn a_sound_sent_again_while_its_chord_sounds_plays_on_as_it_was() {
    let taken = |name: &&str| oscillators::is_taken(name, Suitability::Any);
    for engine in oscillators::REGISTRY.iter().map(|entry| entry.name).filter(taken) {
        let sound = remembering(engine);
        let unedited = played_across(&sound, None);
        let sent_again = played_across(&sound, Some(&sound));
        let first_apart = unedited.iter().zip(&sent_again).position(|(was, is)| was != is);
        assert_eq!(first_apart, None, "{engine} plays on as it was");
    }
}

/// Whether an edit from one sound to another, taken while a chord sounds, is heard on the chord: the two play alike up
/// to the edit and apart after it.
fn is_heard_on_a_held_chord(before: &Data, after: &Data) -> bool {
    let (before, after) = (instrument(before.clone()), instrument(after.clone()));
    let (unedited, edited) = (played_across(&before, None), played_across(&before, Some(&after)));
    let edit = CHUNKS_BEFORE * CHUNK;
    unedited[..edit] == edited[..edit] && differs(&unedited[edit..], &edited[edit..])
}

/// A voice keeps nothing it worked out from a setting: Basic's Detune and Fine, which its oscillators' speeds are
/// worked out from, and Drone's Voices and Spread, which its drift reads, are each heard on a chord already sounding.
#[test]
fn tuning_and_the_swarm_edited_on_a_held_chord_are_heard() {
    let (semitone, cents) = (1, 30);
    let saw = |setting: &str, value: i128| {
        let oscillator = sound(&[(spec::WAVEFORM, text(spec::SAW)), (setting, whole(value))]);
        let basic =
            sound(&[(spec::TYPE, text(spec::BASIC)), (OSCILLATORS, list(vec![oscillator]))]);
        sound(&[(OSCILLATORS, basic)])
    };
    for setting in [spec::DETUNE, spec::FINE] {
        let edited = if setting == spec::DETUNE { semitone } else { cents };
        let heard = is_heard_on_a_held_chord(&saw(setting, 0), &saw(setting, edited));
        assert!(heard, "Basic's {setting} is heard on a held chord");
    }
    let (two_voices, six_voices, spread_starting, spread_wide) = (2, 6, 20, 50);
    let swarm = |voices: i128, spread: i128| {
        let ring = sound(&[
            (spec::TYPE, text(drone::NAME)),
            (drone::VOICES, whole(voices)),
            (drone::SPREAD, whole(spread)),
        ]);
        sound(&[(OSCILLATORS, ring)])
    };
    let starting = swarm(six_voices, spread_starting);
    let edits = [
        (drone::VOICES, swarm(two_voices, spread_starting)),
        (drone::SPREAD, swarm(six_voices, spread_wide)),
    ];
    for (setting, edited) in edits {
        assert!(
            is_heard_on_a_held_chord(&starting, &edited),
            "Drone's {setting} is heard on a held chord"
        );
    }
}

/// An instrument whose notes end at once when let go, through one effect at a Mix, so that only the effect rings
/// after.
fn ringing_through(effect: &str, mix: i128) -> Instrument {
    let at_once = 0;
    let block = sound(&[(EFFECT, text(effect)), (spec::MIX, whole(mix))]);
    let ending_at_once = sound(&[(spec::TYPE, text(spec::ADSR)), (spec::RELEASE, whole(at_once))]);
    instrument(sound(&[(EFFECTS, list(vec![block])), (ENVELOPES, list(vec![ending_at_once]))]))
}

/// Every effect, walked from its registry, its Mix moved from all to none while it rings after a chord is let go,
/// fades its echoes or its tail out over the glide with no click, wherever a cut from the one sound to the other would
/// click.
#[test]
fn every_effects_mix_moved_while_it_rings_glides_without_a_click() {
    let (all, none) = (100, 0);
    let (mut could_click, mut clicking) = (0, Vec::new());
    for effect in effects::REGISTRY.iter().map(|entry| entry.name) {
        let (before, after) = (ringing_through(effect, all), ringing_through(effect, none));
        let edited = played_with(&before, Some(&after), Chord::LetGo);
        let unedited = played_with(&before, None, Chord::LetGo);
        let edited_alone = played_with(&after, None, Chord::LetGo);
        let edit = CHUNKS_BEFORE * CHUNK;
        let turns = edit_turns(&EditPlayings {
            edited: &edited,
            unedited: &unedited,
            edited_alone: &edited_alone,
            edit,
        });
        if !turns.can_click() {
            continue;
        }
        could_click += 1;
        if turns.clicks() {
            clicking.push(format!("{effect}: {} against {}", turns.across, turns.alone));
        }
    }
    assert!(could_click > 0, "no effect's Mix cut on its tail clicks");
    assert!(clicking.is_empty(), "{clicking:#?}");
}

/// The least share of the unedited tail's energy an edited tail keeps: an edit of Mix from all to nine tenths keeps
/// about four fifths of it, a tail started again from silence almost none.
const LEAST_TAIL_SHARE: f64 = 0.5;

/// Every effect, walked from its registry, edited while it still rings after a chord is let go goes on from its sound:
/// with its Mix moved from all to nine tenths, its echoes or its tail ring on through the edit, about nine tenths as
/// loud, never cut.
#[test]
fn every_effect_edited_while_it_rings_rings_on() {
    let (all, nine_tenths) = (100, 90);
    let edit = CHUNKS_BEFORE * CHUNK;
    for effect in effects::REGISTRY.iter().map(|entry| entry.name) {
        let (before, after) = (ringing_through(effect, all), ringing_through(effect, nine_tenths));
        let unedited = played_with(&before, None, Chord::LetGo);
        let edited = played_with(&before, Some(&after), Chord::LetGo);
        let (tail, edited_tail) = (energy_of(&unedited[edit..]), energy_of(&edited[edit..]));
        assert!(
            edited_tail >= LEAST_TAIL_SHARE * tail,
            "{effect} rings on: {edited_tail} of {tail}"
        );
    }
}
