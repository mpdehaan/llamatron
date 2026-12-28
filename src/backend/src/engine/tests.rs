// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The engine's tests.
use std::sync::Arc;

use llamatron_core::data::Data;
use llamatron_math::constants::units::PAIR;
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::constants::spec::{
    EFFECT, EFFECTS, ENVELOPES, LFOS, MASTER, OSCILLATORS, VOLUME,
};
use llamatron_synthesis::dsp::testing::{
    decibels, largest_jump, sharpest_corner, CLICK_ABOVE, RATE, TENTH_SECOND,
};
use llamatron_synthesis::dsp::{Biquad, MAX_VELOCITY, MIDDLE_C, SEMITONES_AN_OCTAVE};
use llamatron_synthesis::synth::note_details::{NoteDetails, NoteMarks, CUT_FADE_SECONDS};
use llamatron_synthesis::synth::oscillators::{self, placed_together, NotePlacer};
use llamatron_synthesis::FULL_PERCENT;

use super::metering::MeteredOutput;
use super::*;
use crate::constants::wire::event::{ALL_OFF, NOTE_OFF, NOTE_ON, RINGING_STOPPED};
use crate::instrument::patch::voice::Voice;

/// The voices a basic test instrument has; its envelopes' quick attack and short release, and its glide, in milliseconds as a set holds them;
/// the velocity its notes play at; the notes the tests play, middle C and the C under it; and the chunk the engine
/// renders.
const FOUR_VOICES: i64 = 4;
/// An ADSR's attack and release as a set holds them, in milliseconds.
const QUICK_ATTACK: i64 = 1;
const SHORT_RELEASE: i64 = 50;
const GLIDE_MILLISECONDS: i64 = 60;
const VELOCITY: f64 = 100.0;
const LOW_C: f64 = 48.0;
const CHUNK: usize = 128;
/// Forty chunks, long enough for a note to sound and be released.
const FORTY_CHUNKS: usize = 40;
/// The Volume a sound is turned down to, in percent.
const LOW_VOLUME: i64 = 20;

/// Which channel of the engine's stereo output a test hears.
#[derive(Clone, Copy)]
enum OutputChannel {
    Left,
    Right,
}

/// One channel of what the engine renders over a run of chunks, end to end.
fn rendered_channel(
    engine: &mut AudioEngine,
    chunks: std::ops::Range<usize>,
    channel: OutputChannel,
) -> Vec<f32> {
    let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
    let mut heard = Vec::new();
    for chunk in chunks {
        engine.render((chunk * CHUNK) as i64, &mut left, &mut right);
        heard.extend_from_slice(match channel {
            OutputChannel::Left => &left,
            OutputChannel::Right => &right,
        });
    }
    heard
}

/// A channel's energy: the sum of its samples' squares.
fn energy(samples: &[f32]) -> f64 {
    samples.iter().map(|sample| f64::from(*sample) * f64::from(*sample)).sum()
}

fn one_saw() -> Data {
    Data::Map(vec![
        (spec::TYPE.into(), spec::BASIC.into()),
        (
            OSCILLATORS.into(),
            Data::List(vec![Data::Map(vec![(spec::WAVEFORM.into(), spec::SAW.into())])]),
        ),
    ])
}

fn basic() -> Box<Patch> {
    basic_with_voices(FOUR_VOICES)
}

/// The basic instrument at a Volume, in percent.
fn basic_at_volume(percent: i64) -> Box<Patch> {
    let pairs = vec![(OSCILLATORS.into(), one_saw()), (VOLUME.into(), percent.into())];
    Box::new(Patch::compiled(&Data::Map(pairs), RATE))
}

fn basic_with_voices(voices: i64) -> Box<Patch> {
    let oscillators = one_saw();
    let envelope = Data::Map(vec![
        (spec::TYPE.into(), spec::ADSR.into()),
        (spec::ATTACK.into(), QUICK_ATTACK.into()),
        (spec::RELEASE.into(), SHORT_RELEASE.into()),
    ]);
    let spec = Data::Map(vec![
        (OSCILLATORS.into(), oscillators),
        (ENVELOPES.into(), Data::List(vec![envelope.clone(), envelope.clone(), envelope])),
        (spec::VOICES.into(), voices.into()),
        (spec::GLIDE.into(), GLIDE_MILLISECONDS.into()),
    ]);
    Box::new(Patch::compiled(&spec, RATE))
}

/// A one-voice patch with Glide on, sliding into a note that overlaps the last.
fn gliding_one_voice() -> Box<Patch> {
    let mut patch = basic_with_voices(1);
    patch.glides = true;
    patch
}

fn note(sample: i64, kind: i64, pitch: f64) -> EngineEvent {
    let velocity = VELOCITY;
    EngineEvent {
        sample,
        order: 0,
        kind,
        instrument: 0,
        pitch,
        velocity,
        hit: None,
        lands_before: 0,
        details: NoteDetails::default(),
    }
}

/// Whether some oscillators play in lanes, their notes placed before they are played.
fn plays_in_lanes(oscillators: &Data) -> bool {
    NotePlacer::from_spec(oscillators).is_some()
}

/// A note struck on an instrument of some oscillators, placed as playback places it where they play in lanes.
fn placed_note(oscillators: &Data, sample: i64, pitch: f64) -> EngineEvent {
    let marks = placed_together(oscillators, &[(pitch, NoteMarks::default())])[0];
    EngineEvent { details: marks.into(), ..note(sample, NOTE_ON, pitch) }
}

/// Whether Env 2 reaches the filter's cutoff, as the sound's Disconnect filter says.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Env2ToFilter {
    Connected,
    Disconnected,
}

/// A ladder-filtered saw whose Env 2 sweeps a low cutoff through an Env amount, with Disconnect filter on or off.
fn swept(env_amount: f64, env2: Env2ToFilter) -> Vec<f32> {
    swept_with(env_amount, env2, Vec::new())
}

/// The same, with Mod Matrix routes.
fn swept_with(env_amount: f64, env2: Env2ToFilter, routes: Vec<Data>) -> Vec<f32> {
    let disconnected = env2 == Env2ToFilter::Disconnected;
    let oscillators = one_saw();
    let envelope = Data::Map(vec![
        (spec::TYPE.into(), spec::ADSR.into()),
        (spec::ATTACK.into(), QUICK_ATTACK.into()),
        (spec::RELEASE.into(), SHORT_RELEASE.into()),
    ]);
    // The filter as a set holds it: its cutoff in hertz and its Env amount in percent, with no resonance or key
    // tracking, so that only the envelope's sweep differs between the notes compared.
    let low_cutoff: i64 = 200;
    let percent = 100.0;
    let filter = Data::map_of(vec![
        (spec::TYPE, Data::text(spec::LADDER)),
        (spec::CUTOFF, Data::whole(low_cutoff)),
        (spec::RESONANCE, Data::whole(0)),
        (spec::KEY_TRACK, Data::whole(0)),
        (spec::ENV_AMOUNT, Data::whole((env_amount * percent).round() as i64)),
    ]);
    let spec = Data::Map(vec![
        (OSCILLATORS.into(), oscillators),
        (ENVELOPES.into(), Data::List(vec![envelope.clone(), envelope.clone(), envelope])),
        (SoundWords::FILTER.into(), filter),
        (spec::DISCONNECT_FILTER.into(), disconnected.into()),
        (spec::MATRIX.into(), Data::List(routes)),
    ]);
    let mut engine = AudioEngine::new(RATE, None);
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
    let skipped = swept_with(0.0, Env2ToFilter::Connected, Vec::new());
    let route = Data::Map(vec![
        (spec::SOURCE.into(), spec::ENV2.into()),
        (spec::VIA.into(), spec::NONE.into()),
        (spec::DESTINATION.into(), spec::PITCH.into()),
        (spec::AMOUNT.into(), Data::whole(0)),
    ]);
    let worked = swept_with(0.0, Env2ToFilter::Connected, vec![route]);
    assert_eq!(skipped, worked);
}

/// Disconnect filter unhooks Env 2 from the cutoff: the note sounds as if the Env amount were nothing, and unlike the
/// same note with Env 2 sweeping the filter open.
#[test]
fn disconnect_filter_leaves_the_cutoff_where_the_filter_sets_it() {
    let full_amount = 1.0;
    let disconnected = swept(full_amount, Env2ToFilter::Disconnected);
    assert_eq!(disconnected, swept(0.0, Env2ToFilter::Connected));
    assert_ne!(disconnected, swept(full_amount, Env2ToFilter::Connected));
}

/// A delay's echoes ring out after the last note ends: a short note through a half-second echo is heard again half a
/// second later, when no voice plays any more, as loud where the song stopped playing the instrument meanwhile.
#[test]
fn a_delays_echoes_ring_out_after_the_last_note() {
    let heard = 0.01;
    let played_on = loudest_echo(|_| {});
    assert!(played_on > heard, "the echo is heard: {played_on}");
    let ended = loudest_echo(|engine| {
        engine.change_instruments(vec![InstrumentChange { number: 0, patch: None }]);
    });
    assert_eq!(ended, played_on, "the echo of an instrument the song no longer plays");
}

/// The loudest sample of a short note's echo half a second later, a change made to the engine once the note has ended.
fn loudest_echo(change: fn(&mut AudioEngine)) -> f32 {
    let mut spec = Data::Map(Vec::new());
    let oscillators = one_saw();
    let quickest_release_milliseconds: i64 = 10;
    let (echo_seconds, feedback, note_seconds, echo_ends) = (0.5, 0.5, 0.1, 0.6);
    let change_seconds = 0.2;
    let envelope = Data::Map(vec![
        (spec::TYPE.into(), spec::ADSR.into()),
        (spec::ATTACK.into(), QUICK_ATTACK.into()),
        (spec::RELEASE.into(), quickest_release_milliseconds.into()),
    ]);
    // The delay as a set holds it: its time in milliseconds, its level, feedback and mix in whole percent.
    let milliseconds = 1000.0;
    let (full, percent) = (100, 100.0);
    let delay = Data::Map(vec![
        (EFFECT.into(), llamatron_synthesis::effects::multitap::constants::NAME.into()),
        (spec::SYNC.into(), false.into()),
        (
            llamatron_synthesis::effects::multitap::constants::TAP1_MS.into(),
            Data::whole((echo_seconds * milliseconds) as i64),
        ),
        (llamatron_synthesis::effects::multitap::constants::TAP1_LEVEL.into(), Data::whole(full)),
        (llamatron_synthesis::effects::multitap::constants::TAP1_ON.into(), true.into()),
        (llamatron_synthesis::effects::multitap::constants::TAP2_ON.into(), false.into()),
        (llamatron_synthesis::effects::multitap::constants::TAP3_ON.into(), false.into()),
        (llamatron_synthesis::effects::multitap::constants::TAP4_ON.into(), false.into()),
        (spec::FEEDBACK.into(), Data::whole((feedback * percent) as i64)),
        (spec::MIX.into(), Data::whole(full)),
    ]);
    if let Data::Map(pairs) = &mut spec {
        pairs.push((OSCILLATORS.into(), oscillators));
        pairs.push((
            ENVELOPES.into(),
            Data::List(vec![envelope.clone(), envelope.clone(), envelope]),
        ));
        pairs.push((EFFECTS.into(), Data::List(vec![delay])));
    }
    let rate = 48000.0;
    let mut engine = AudioEngine::new(rate, None);
    engine.set_instrument(0, Box::new(Patch::compiled(&spec, rate)));
    let note_ends = (note_seconds * rate) as i64;
    engine.schedule(note(0, NOTE_ON, MIDDLE_C));
    engine.schedule(note(note_ends, NOTE_OFF, MIDDLE_C));
    let chunk = 512;
    let (mut left, mut right) = (vec![0.0; chunk], vec![0.0; chunk]);
    let mut loudest_echo = 0.0f32;
    let echo_from = (echo_seconds * rate) as i64;
    let echo_to = (echo_ends * rate) as i64;
    let changed_at = (change_seconds * rate) as i64;
    let mut start = 0;
    while start < (1.0 * rate) as i64 {
        if (start..start + chunk as i64).contains(&changed_at) {
            change(&mut engine);
        }
        engine.render(start, &mut left, &mut right);
        if start >= echo_from && start < echo_to {
            loudest_echo = left.iter().fold(loudest_echo, |most, sample| most.max(sample.abs()));
        }
        start += chunk as i64;
    }
    loudest_echo
}

/// An instrument plays through the song's mixers: a master turned down to nothing silences it, and mixers set again to
/// their plain settings let it through as before.
#[test]
fn an_instrument_plays_through_the_mixers_the_engine_is_given() {
    let heard = |mixers: Option<Data>, channel: OutputChannel| {
        let mut engine = AudioEngine::new(RATE, None);
        engine.set_instrument(0, basic());
        if let Some(spec) = mixers {
            engine.set_mixers(Box::new(Mixers::compiled(&spec, RATE)));
        }
        engine.schedule(note(0, NOTE_ON, MIDDLE_C));
        rendered_channel(&mut engine, 0..1, channel)
    };
    let played = |mixers: Option<Data>| heard(mixers, OutputChannel::Left);
    let shut = Data::Map(vec![(MASTER.into(), Data::Map(vec![(VOLUME.into(), Data::whole(0))]))]);
    assert!(played(Some(shut)).iter().all(|sample| *sample == 0.0));
    assert_eq!(played(Some(Data::Null)), played(None));
    assert!(played(None).iter().any(|sample| *sample != 0.0));
    let centered = heard(None, OutputChannel::Right);
    assert_eq!(centered, played(None), "a centered instrument sounds alike on both sides");
}

/// The master's Character plays on through an edit of another mixer, as playback sends one, all mixers set again while a
/// note sounds: to the sample as with no edit.
#[test]
fn a_mixers_character_plays_on_as_the_mixers_are_set_again() {
    let of_type = Data::Map(vec![(spec::TYPE.into(), spec::TRANSISTOR.into())]);
    let shaped = Data::Map(vec![(spec::CHARACTER.into(), of_type)]);
    let spec = Data::Map(vec![(MASTER.into(), shaped)]);
    let set_mixers =
        |engine: &mut AudioEngine| engine.set_mixers(Box::new(Mixers::compiled(&spec, RATE)));
    let [untouched, edited] = [MixersEdit::None, MixersEdit::SetAgain].map(|edit| {
        let mut engine = AudioEngine::new(RATE, None);
        engine.set_instrument(0, basic());
        set_mixers(&mut engine);
        engine.schedule(note(0, NOTE_ON, MIDDLE_C));
        rendered_channel(&mut engine, 0..FORTY_CHUNKS, OutputChannel::Left);
        if edit == MixersEdit::SetAgain {
            set_mixers(&mut engine);
        }
        let after = FORTY_CHUNKS..FORTY_CHUNKS * PAIR;
        rendered_channel(&mut engine, after, OutputChannel::Left)
    });
    assert!(untouched.iter().any(|sample| *sample != 0.0), "the note is heard");
    let first_apart = untouched.iter().zip(&edited).position(|(one, other)| one != other);
    assert_eq!(first_apart, None, "the first sample the edit changes");
}

/// Whether the mixers are set again in the middle of a note.
#[derive(Clone, Copy, PartialEq, Eq)]
enum MixersEdit {
    None,
    SetAgain,
}

/// Something of the engine turned down from full Volume to a low one, as playback sends it.
type TurnDown = fn(&mut AudioEngine);

/// The master turned down to the low Volume.
fn turn_the_master_down(engine: &mut AudioEngine) {
    let master = Data::Map(vec![(VOLUME.into(), LOW_VOLUME.into())]);
    let mixers = Data::Map(vec![(MASTER.into(), master)]);
    engine.set_mixers(Box::new(Mixers::compiled(&mixers, RATE)));
}

/// The basic instrument turned down to the low Volume.
fn turn_the_instrument_down(engine: &mut AudioEngine) {
    engine.set_instrument(0, basic_at_volume(LOW_VOLUME));
}

/// How loud a held note is, against its loudness at full Volume, in the first chunk after its Volume is turned down and
/// long after, the edit made in the same play or as a new one starts.
fn loudness_after(turn_down: TurnDown, play: PlaySeed) -> [f64; PAIR] {
    let held = || {
        let mut engine = AudioEngine::new(RATE, None);
        engine.set_instrument(0, basic_at_volume(FULL_PERCENT));
        engine.schedule(note(0, NOTE_ON, MIDDLE_C));
        rendered_channel(&mut engine, 0..FORTY_CHUNKS, OutputChannel::Left);
        engine
    };
    let (mut full, mut turned) = (held(), held());
    turned.set_play_seed(play);
    turn_down(&mut turned);
    let (edited, long_after) = (FORTY_CHUNKS, FORTY_CHUNKS + FORTY_CHUNKS * PAIR);
    [edited..edited + 1, edited + 1..long_after].map(|chunks| {
        let last = |sound: Vec<f32>| energy(&sound[sound.len() - CHUNK..]).sqrt();
        let heard = [&mut turned, &mut full]
            .map(|engine| last(rendered_channel(engine, chunks.clone(), OutputChannel::Left)));
        heard[0] / heard[1]
    })
}

/// A mixer's Volume and an instrument's, turned down while a note sounds, glide: the first chunk after the edit, three
/// thousandths of a second, is nearly as loud as before, and the note settles at the new Volume. As a new play starts,
/// each is at its new Volume from the first chunk on.
#[test]
fn a_volume_edited_while_a_note_sounds_glides_and_a_new_play_starts_at_its_own() {
    let (nearly_all, near) = (0.9, 0.02);
    let low = LOW_VOLUME as f64 / FULL_PERCENT as f64;
    let (same_play, new_play) = (PlaySeed::default(), PlaySeed::new(1));
    let turns_down: [TurnDown; PAIR] = [turn_the_master_down, turn_the_instrument_down];
    for turn_down in turns_down {
        let [first, settled] = loudness_after(turn_down, same_play);
        assert!(first > nearly_all, "it glides from the old Volume: {first}");
        assert!((settled - low).abs() < near, "it settles at the new one: {settled}");
        let [first, _] = loudness_after(turn_down, new_play);
        assert!((first - low).abs() < near, "a new play starts at its own: {first}");
    }
}

#[test]
fn a_note_begins_on_its_exact_sample() {
    let mut engine = AudioEngine::new(RATE, None);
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

/// How long before a picked note the pick lands, in samples and in chunks: 8 ms.
const PICK_LANDS_BEFORE: u32 = 384;
const PICK_LANDS_CHUNKS: usize = 3;
/// A note of a Guitar's low E string, A2 at its fifth fret; and the chunk the string is picked again at, how many are
/// played, and a chunk after the pick has landed and before the note.
const LOW_A: f64 = 45.0;
const AGAIN_AT: usize = 188;
const CHUNKS_PLAYED: usize = 260;
const ON_THE_STRING: usize = 186;

/// A Guitar's oscillators at their defaults, picked without a scrape, so that what is read is the string's own.
fn guitar() -> Data {
    let quiet = 0i64;
    Data::Map(vec![
        (spec::TYPE.into(), oscillators::guitar::constants::NAME.into()),
        (oscillators::guitar::constants::PICK_NOISE.into(), quiet.into()),
    ])
}

/// An engine that plays a Guitar.
fn guitar_engine() -> AudioEngine {
    let mut engine = AudioEngine::new(RATE, None);
    let spec = Data::Map(vec![(OSCILLATORS.into(), guitar())]);
    engine.set_instrument(0, Box::new(Patch::compiled(&spec, RATE)));
    engine
}

/// The note the string is picked again for.
fn note_again() -> EngineEvent {
    placed_note(&guitar(), (AGAIN_AT * CHUNK) as i64, LOW_A)
}

/// What an edit does to the second note of a string: sends it, or takes back every note still to come.
#[derive(Clone, Copy, PartialEq, Eq)]
enum EditStep {
    Send,
    TakeBack,
}

/// What a string picked at the start plays, the note that picks it again sent and taken back at some chunks.
fn picked_with(steps: &[(usize, EditStep)]) -> Vec<f32> {
    let mut engine = guitar_engine();
    engine.schedule(placed_note(&guitar(), 0, LOW_A));
    let mut heard = Vec::new();
    for chunk in 0..CHUNKS_PLAYED {
        for (_, step) in steps.iter().filter(|(at, _)| *at == chunk) {
            match step {
                EditStep::Send => engine.schedule(note_again()),
                EditStep::TakeBack => engine.forget(0, 0, (chunk * CHUNK) as i64),
            }
        }
        heard.extend(rendered_channel(&mut engine, chunk..chunk + 1, OutputChannel::Left));
    }
    heard
}

/// A string whose note ends beside another string's, a step above it: when the first ends and when the second starts,
/// none where it does not play, in milliseconds, and when the first string is stopped, none where it rings on.
struct EndedString {
    ends: i64,
    next: Option<i64>,
    stopped: Option<i64>,
}

/// The samples in a millisecond.
const MILLISECOND: i64 = (RATE / 1_000.0) as i64;
/// B2, a step above A2 and placed on another string.
const LOW_B: f64 = 47.0;

/// The engine after A2 has been struck and ended and B2 perhaps struck, up to a moment in milliseconds.
fn with_ended_string(string: &EndedString, until: i64) -> AudioEngine {
    let mut engine = guitar_engine();
    let struck = |sample: i64, pitch: f64| {
        let marks = placed_together(
            &guitar(),
            &[(LOW_A, NoteMarks::default()), (LOW_B, NoteMarks::default())],
        );
        let own = marks[usize::from(pitch == LOW_B)];
        EngineEvent { details: own.into(), ..note(sample, NOTE_ON, pitch) }
    };
    engine.schedule(struck(0, LOW_A));
    engine.schedule(note(string.ends * MILLISECOND, NOTE_OFF, LOW_A));
    if let Some(next) = string.next {
        engine.schedule(struck(next * MILLISECOND, LOW_B));
    }
    let chunks = (until * MILLISECOND) as usize / CHUNK + 1;
    rendered_channel(&mut engine, 0..chunks, OutputChannel::Left);
    engine
}

/// The voice that plays the string of a pitch.
fn voice_of(engine: &AudioEngine, pitch: f64) -> &Voice {
    let patch = engine.instruments[0].as_ref().expect("the Guitar");
    patch.playing.iter().find(|voice| voice.pitch == pitch).expect("its string sounds")
}

/// When the string of a pitch is stopped, in milliseconds: none while it rings.
fn stopped_at(engine: &AudioEngine, pitch: f64) -> Option<i64> {
    voice_of(engine, pitch).release_at.map(|sample| sample / MILLISECOND)
}

#[test]
fn a_note_that_moves_to_another_string_falls_silent_where_it_was_with_no_hands_stop() {
    let mut engine = guitar_engine();
    let struck = placed_note(&guitar(), 0, LOW_A);
    let details = struck.details;
    let (moves, sounded) = (100, 0.1);
    let mut moved = EngineEvent { details, ..note(moves * MILLISECOND, NOTE_OFF, LOW_A) };
    moved.details.marks.style = moved.details.marks.style.moved_after(Some(sounded));
    engine.schedule(struck);
    engine.schedule(moved);
    let heard = rendered_channel(&mut engine, 0..FORTY_CHUNKS, OutputChannel::Left);
    let at = (moves * MILLISECOND) as usize;
    let left = &heard[at + (CUT_FADE_SECONDS * RATE) as usize..];
    let before = &heard[at - left.len()..at];
    // 50 dB under it: the output's own filter against direct current is still settling.
    let much_louder = 1e5;
    let [left, before] = [left, before].map(energy);
    assert!(left < before / much_louder, "{left} against {before}");
    assert_eq!(engine.voices_in_order().len(), 0);
}

/// Within 80 ms two notes are one chord, and neither stops the other's string.
const ENDED_IN_CHORD: EndedString = EndedString { ends: 40, next: Some(70), stopped: None };
/// Strings whose notes end. A finger that is late lifts at its note's end; one that waits lets its string ring.
const ENDED_STRINGS: &[EndedString] = &[
    EndedString { ends: 300, next: None, stopped: None },
    EndedString { ends: 300, next: Some(500), stopped: Some(500) },
    ENDED_IN_CHORD,
    EndedString { ends: 400, next: Some(300), stopped: Some(400) },
    EndedString { ends: 500, next: Some(300), stopped: None },
];

#[test]
fn a_string_rings_past_its_notes_end_until_a_later_note_stops_it() {
    let read = 600;
    for string in ENDED_STRINGS {
        let engine = with_ended_string(string, read);
        let EndedString { ends, next, stopped } = string;
        assert_eq!(stopped_at(&engine, LOW_A), *stopped, "ends at {ends}, next at {next:?}");
    }
}

#[test]
fn stopping_ringing_strings_leaves_a_string_whose_note_has_not_ended() {
    let (both_sound, told, until) = (200, 300, 400);
    let mut engine = with_ended_string(&ENDED_IN_CHORD, both_sound);
    engine.schedule(note(told * MILLISECOND, RINGING_STOPPED, 0.0));
    let chunks = |at: i64| (at * MILLISECOND) as usize / CHUNK + 1;
    rendered_channel(&mut engine, chunks(both_sound)..chunks(until), OutputChannel::Left);
    assert_eq!(stopped_at(&engine, LOW_A), Some(told));
    assert_eq!(stopped_at(&engine, LOW_B), None);
}

/// When the song is stopped, in milliseconds, its strings all sounding; and A3, a key beside the song's A2 and B2.
const SONG_STOPS: i64 = 500;
const HIGH_A: f64 = 57.0;
/// When the song's A2 and B2 and the key start, within 80 ms, so that they are one chord and none stops another; and when
/// the A2 ends, in milliseconds.
const ONE_CHORD: [i64; 3] = [0, 30, 60];
const LOW_A_ENDS: i64 = 100;

/// Whether a key is down as the song stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KeyAtStop {
    Down,
    Up,
}

/// A song's A2 whose note has ended and whose string rings on, and its B2 whose end is to come, stopped with or without
/// a key down: the engine so many milliseconds after the stop, and what it has played.
fn stopped_song(key: KeyAtStop, after: i64) -> (AudioEngine, Vec<f32>) {
    let mut engine = guitar_engine();
    let chord = [LOW_A, LOW_B, HIGH_A].map(|pitch| (pitch, NoteMarks::default()));
    let placed = placed_together(&guitar(), &chord);
    let starts = ONE_CHORD.into_iter().zip(chord).zip(placed);
    for ((at, (pitch, _)), marks) in starts {
        if pitch == HIGH_A && key == KeyAtStop::Up {
            continue;
        }
        let struck = note(at * MILLISECOND, NOTE_ON, pitch);
        engine.schedule(EngineEvent { details: marks.into(), ..struck });
    }
    engine.schedule(note(LOW_A_ENDS * MILLISECOND, NOTE_OFF, LOW_A));
    engine.schedule(note(2 * SONG_STOPS * MILLISECOND, NOTE_OFF, LOW_B));
    let stops = SONG_STOPS * MILLISECOND;
    let [before, all] = [stops, stops + after * MILLISECOND].map(|sample| sample as usize / CHUNK);
    let mut heard = rendered_channel(&mut engine, 0..before, OutputChannel::Left);
    // What the sender and the player send as the song stops: the ends to come are taken back, each of the song's sounding
    // notes ends, every sound ends where no key is down, and then the strings that ring stop.
    engine.forget(0, 0, stops);
    engine.schedule(note(stops, NOTE_OFF, LOW_B));
    if key == KeyAtStop::Up {
        engine.schedule(note(stops, ALL_OFF, 0.0));
    }
    engine.schedule(note(stops, RINGING_STOPPED, 0.0));
    heard.extend(rendered_channel(&mut engine, before..all, OutputChannel::Left));
    (engine, heard)
}

/// How far under the strings' own sound what is left of it once they have stopped is, in decibels, at the most.
const UNDER_STRINGS: f64 = -50.0;

/// The samples between two moments, in milliseconds from the song's stop.
fn from_the_stop(heard: &[f32], from: i64, to: i64) -> &[f32] {
    let at = |after: i64| ((SONG_STOPS + after) * MILLISECOND) as usize;
    &heard[at(from)..at(to)]
}

#[test]
fn a_song_that_stops_silences_its_strings_within_five_milliseconds_without_a_click() {
    let (faded, read) = (5, 50);
    let (engine, _) = stopped_song(KeyAtStop::Up, faded);
    assert_eq!(engine.voices_in_order().len(), 0, "no string sounds");
    let (_, heard) = stopped_song(KeyAtStop::Up, SONG_STOPS);
    let own = largest_jump(from_the_stop(&heard, -read, 0));
    let stopping = largest_jump(from_the_stop(&heard, -1, faded));
    assert!(stopping <= own + CLICK_ABOVE, "a jump of {stopping} against {own}");
    // The output's own filter against direct current still settles, in a slow curve with no string's sound in it: the
    // sound is read by its jumps, 50 dB under the strings' own.
    let left = largest_jump(from_the_stop(&heard, faded, faded + read));
    let under = decibels(f64::from(left / own));
    assert!(under < UNDER_STRINGS, "{under} dB");
}

#[test]
fn a_song_that_stops_under_a_key_stops_its_own_strings_and_leaves_the_keys_note() {
    let read = 50;
    let (engine, heard) = stopped_song(KeyAtStop::Down, read + 1);
    for (pitch, stopped) in [(LOW_A, Some(SONG_STOPS)), (LOW_B, Some(SONG_STOPS)), (HIGH_A, None)] {
        assert_eq!(stopped_at(&engine, pitch), stopped, "{pitch}");
    }
    let own = largest_jump(from_the_stop(&heard, -read, 0));
    let stopping = largest_jump(from_the_stop(&heard, -1, read - 1));
    assert!(stopping <= own + CLICK_ABOVE, "a jump of {stopping} against {own}");
    let sounding = |song: &[f32]| energy(from_the_stop(song, SONG_STOPS - read, SONG_STOPS - 1));
    let [under_a_key, with_none] =
        [KeyAtStop::Down, KeyAtStop::Up].map(|key| sounding(&stopped_song(key, SONG_STOPS).1));
    let much_louder = 1e6;
    assert!(under_a_key > much_louder * with_none, "the key's note sounds on");
}

#[test]
fn a_note_is_taken_as_its_hand_lands_and_again_at_its_own_sample() {
    let note_on = |sample: i64, lands_before: u32| EngineEvent {
        lands_before,
        ..note(sample, NOTE_ON, LOW_A)
    };
    let (sooner, later) = (1_000, 1_200);
    let mut events = BinaryHeap::from([note_on(sooner, 0), note_on(later, PICK_LANDS_BEFORE)]);
    let mut landed = events.pop().expect("an event");
    assert_eq!(landed.sample, later, "the hand of the later note lands before the sooner note");
    landed.lands_before = 0;
    events.push(landed);
    let left = std::iter::from_fn(|| events.pop()).map(|event| event.sample);
    assert_eq!(left.collect::<Vec<i64>>(), [sooner, later]);
}

#[test]
fn a_note_taken_back_after_its_hand_has_landed_leaves_nothing_to_come() {
    let mut engine = guitar_engine();
    engine.schedule(note_again());
    let to_come = |engine: &AudioEngine| engine.events.peek().map(|event| event.lands_before);
    rendered_channel(&mut engine, 0..AGAIN_AT - PICK_LANDS_CHUNKS, OutputChannel::Left);
    assert_eq!(to_come(&engine), Some(PICK_LANDS_BEFORE), "the hand has not landed");
    rendered_channel(&mut engine, AGAIN_AT - PICK_LANDS_CHUNKS..ON_THE_STRING, OutputChannel::Left);
    assert_eq!(to_come(&engine), Some(0), "the hand has landed and the note is to come");
    engine.forget(0, 0, (ON_THE_STRING * CHUNK) as i64);
    assert_eq!(to_come(&engine), None);
}

#[test]
fn a_note_taken_back_before_its_hand_lands_leaves_the_note_before_it_as_it_was() {
    let before_it_lands = AGAIN_AT - PICK_LANDS_CHUNKS - 1;
    let taken_back = [(0, EditStep::Send), (before_it_lands, EditStep::TakeBack)];
    assert_eq!(picked_with(&taken_back), picked_with(&[]));
}

#[test]
fn a_note_taken_back_after_its_hand_has_landed_damps_the_note_before_without_a_click() {
    let taken_back = [(0, EditStep::Send), (ON_THE_STRING, EditStep::TakeBack)];
    let (playing, alone) = (picked_with(&taken_back), picked_with(&[]));
    let note = AGAIN_AT * CHUNK;
    let landing = note - PICK_LANDS_BEFORE as usize;
    assert!(energy(&playing[note..]) < energy(&alone[note..]), "the hand has damped the string");
    // 2 dB over the sharpest corner in the 20 ms before the landing.
    let (before, sharper) = (960, 1.26);
    let own = sharpest_corner(&playing[landing - before..landing]);
    let after = sharpest_corner(&playing[landing..]);
    assert!(after <= own * sharper, "a corner of {after} against {own}");
}

#[test]
fn a_note_sent_again_after_its_hand_has_landed_leaves_one_rest_on_its_string() {
    let (sent, taken_back) = ((0, EditStep::Send), (ON_THE_STRING, EditStep::TakeBack));
    let again = picked_with(&[sent, taken_back, (ON_THE_STRING, EditStep::Send)]);
    let once = picked_with(&[sent]);
    let still_on = ON_THE_STRING * CHUNK..AGAIN_AT * CHUNK;
    let apart = energy(&again[still_on.clone()]) / energy(&once[still_on]);
    let a_tenth_of_a_decibel = 0.023;
    assert!((apart - 1.0).abs() < a_tenth_of_a_decibel, "{apart} times as loud");
}

#[test]
fn a_released_note_falls_silent_and_its_voice_is_freed() {
    let mut engine = AudioEngine::new(RATE, None);
    engine.set_instrument(0, basic());
    engine.schedule(note(0, NOTE_ON, MIDDLE_C));
    engine.schedule(note(TENTH_SECOND as i64, NOTE_OFF, MIDDLE_C));
    let chunks: usize = 200;
    rendered_channel(&mut engine, 0..chunks, OutputChannel::Left);
    assert_eq!(engine.voices_in_order().len(), 0);
}

/// A one-voice instrument slides only into a note that overlaps the last: an end that lands a few samples after the
/// next start, as the live clocks can put it, still strikes the next note afresh, while a gliding note's overlap slides.
#[test]
fn a_one_voice_instrument_slides_only_into_a_real_overlap() {
    let (start, next, low, high) = (0, 4800, 48.0, 55.0);
    let sounding_voice = |late: i64| {
        let mut engine = AudioEngine::new(RATE, None);
        engine.set_instrument(0, gliding_one_voice());
        engine.schedule(note(start, NOTE_ON, low));
        engine.schedule(note(next, NOTE_ON, high));
        engine.schedule(note(next + late, NOTE_OFF, low));
        rendered_channel(&mut engine, 0..FORTY_CHUNKS, OutputChannel::Left);
        engine
            .voices_in_order()
            .iter()
            .filter(|voice| voice.cut_at.is_none())
            .map(|voice| voice.id)
            .max()
    };
    let (jitter, overlap) = (20, 1000);
    let first_voice = Some(1);
    assert_ne!(sounding_voice(jitter), first_voice, "struck afresh on a voice of its own");
    assert_eq!(sounding_voice(overlap), first_voice, "slid on the first note's voice");
}

/// A one-voice instrument given a chord plays its lowest note, whichever order the chord's notes arrive in.
#[test]
fn a_one_voice_instrument_plays_a_chords_lowest_note() {
    let (low, middle, high) = (48.0, 52.0, 55.0);
    for order in [[high, low, middle], [low, high, middle], [middle, high, low]] {
        let mut engine = AudioEngine::new(RATE, None);
        engine.set_instrument(0, basic_with_voices(1));
        for pitch in order {
            engine.schedule(note(0, NOTE_ON, pitch));
        }
        let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
        engine.render(0, &mut left, &mut right);
        let sounding: Vec<f64> = engine.sounding().into_iter().map(|(_, pitch)| pitch).collect();
        assert_eq!(sounding, vec![low], "{order:?}");
    }
}

/// A one-voice instrument struck again during its last note's release restrikes in place, its envelope rising from
/// where it had fallen rather than from silence beside a cut voice, so that it does not click.
#[test]
fn a_one_voice_instrument_restruck_rises_from_where_it_was() {
    let mut engine = AudioEngine::new(RATE, None);
    let mut patch = basic_with_voices(1);
    patch.glides = false;
    engine.set_instrument(0, patch);
    let (pitch, released, again) = (60.0, 4800, 4900);
    engine.schedule(note(0, NOTE_ON, pitch));
    engine.schedule(note(released, NOTE_OFF, pitch));
    let a_tone = 2.0;
    engine.schedule(note(again, NOTE_ON, pitch + a_tone));
    rendered_channel(&mut engine, 0..FORTY_CHUNKS, OutputChannel::Left);
    assert_eq!(
        engine.voices_in_order().len(),
        1,
        "one voice, not a cut one fading beside a new one"
    );
    assert!(engine.voices_in_order()[0].envelope_starts()[0] > 0.0, "Env1 rose from where it was");
}

/// Several instruments shared among helper threads sound exactly as they do worked out on the audio thread alone,
/// sample for sample, since each instrument touches only itself and they are mixed in their order.
#[test]
fn instruments_shared_among_helpers_sound_the_same_as_on_one_thread() {
    let instruments = 6;
    let helpers = 3;
    let played = |shared: bool| {
        let mut engine = AudioEngine::new(RATE, None);
        engine.workers =
            workers::Workers::with_helpers(MOST_INSTRUMENTS, if shared { helpers } else { 0 });
        let chord = [0.0, 4.0, 7.0];
        for instrument in 0..instruments {
            engine.set_instrument(instrument, basic_with_voices(chord.len() as i64));
            for (place, step) in chord.iter().enumerate() {
                let mut event =
                    note(place as i64 * CHUNK as i64, NOTE_ON, LOW_C + instrument as f64 + step);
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
    assert!(alone.iter().any(|sample| *sample != 0.0), "the instruments sound");
    assert_eq!(played(true), alone, "shared among helpers, every sample the same");
}

/// Give an instrument another buffer to work its block out in, and hand back the one it had.
fn replace_buffer(engine: &mut AudioEngine, instrument: usize, buffer: Vec<f32>) -> Vec<f32> {
    let patch = engine.instruments[instrument].as_mut().expect("the instrument is in place");
    std::mem::replace(&mut patch.buffer, buffer)
}

/// An instrument that fails as it is worked out, on the engine's own thread or on a helper's, is silent from then on, as
/// one that ran away is, and is counted, which fails an export; the other instruments sound on.
#[test]
fn an_instrument_that_fails_is_silent_and_counted_and_the_others_sound_on() {
    let (failing, sounding) = (0, 1);
    for helpers in [0, 1] {
        let mut engine = AudioEngine::offline(RATE);
        engine.workers = workers::Workers::with_helpers(MOST_INSTRUMENTS, helpers);
        for instrument in [failing, sounding] {
            engine.set_instrument(instrument, basic());
            engine.schedule(EngineEvent { instrument, ..note(0, NOTE_ON, LOW_C) });
        }
        rendered_channel(&mut engine, 0..1, OutputChannel::Left);
        assert_eq!(engine.counts.failures, 0);
        // With no room for its block, working it out fails.
        let room = replace_buffer(&mut engine, failing, Vec::new());
        rendered_channel(&mut engine, 1..PAIR, OutputChannel::Left);
        replace_buffer(&mut engine, failing, room);
        assert_eq!(engine.counts.failures, 1, "{helpers} helpers");
        assert!(engine.voices_of(failing).next().is_none(), "its notes ended");
        let after = rendered_channel(&mut engine, PAIR..FORTY_CHUNKS, OutputChannel::Left);
        assert_eq!(engine.counts.failures, 1, "it fails no more");
        assert!(energy(&after[after.len() - CHUNK..]) > 0.0, "the other's note sounds on");
    }
}

/// An instrument whose every voice is busy takes its oldest for a new note and restarts it in place, as an analog
/// polysynth reassigns a voice: it never sounds more voices than it may, none fades beside the new note, the new
/// note rises from where the taken voice was, and the next note takes the next oldest.
#[test]
fn a_busy_instrument_restarts_its_oldest_voice_in_place() {
    let most = 2;
    let mut engine = AudioEngine::new(RATE, None);
    engine.set_instrument(0, basic_with_voices(most));
    let (first, second, third, fourth) = (60.0, 64.0, 67.0, 71.0);
    let later = 2400;
    engine.schedule(note(0, NOTE_ON, first));
    engine.schedule(note(0, NOTE_ON, second));
    engine.schedule(note(later, NOTE_ON, third));
    engine.schedule(note(later + later, NOTE_ON, fourth));
    rendered_channel(&mut engine, 0..FORTY_CHUNKS, OutputChannel::Left);
    let pitches: Vec<f64> = engine.voices_in_order().iter().map(|voice| voice.pitch).collect();
    assert_eq!(pitches, vec![third, fourth], "the oldest taken each time, no voice beside");
    assert!(
        engine.voices_in_order().iter().all(|voice| voice.envelope_starts()[0] > 0.0),
        "each new note rose from where its voice was"
    );
}

/// A two-voice saw whose level an LFO that each note restarts moves, with a silent second note or without one.
fn tremolo(second_note: Option<f64>) -> Vec<f32> {
    let slowest_rate = 1;
    let lfo = Data::Map(vec![
        (spec::SHAPE.into(), spec::SINE.into()),
        (spec::RATE_PERCENT.into(), Data::whole(slowest_rate)),
        (spec::RESTART.into(), spec::EACH_NOTE.into()),
    ]);
    let full_amount = 100;
    let route = Data::Map(vec![
        (spec::SOURCE.into(), Data::Text(format!("{}1", spec::LFO))),
        (spec::DESTINATION.into(), spec::AMP.into()),
        (spec::AMOUNT.into(), Data::whole(full_amount)),
    ]);
    let voices = 2;
    let spec = Data::Map(vec![
        (OSCILLATORS.into(), one_saw()),
        (LFOS.into(), Data::List(vec![lfo])),
        (spec::MATRIX.into(), Data::List(vec![route])),
        (spec::VOICES.into(), voices.into()),
    ]);
    let mut engine = AudioEngine::new(RATE, None);
    engine.set_instrument(0, Box::new(Patch::compiled(&spec, RATE)));
    engine.schedule(note(0, NOTE_ON, LOW_C));
    if let Some(pitch) = second_note {
        let later = 1_000;
        engine.schedule(EngineEvent { velocity: 0.0, ..note(later, NOTE_ON, pitch) });
    }
    rendered_channel(&mut engine, 0..FORTY_CHUNKS, OutputChannel::Left)
}

#[test]
fn a_new_note_leaves_the_lfo_of_a_held_note_alone() {
    let alone = tremolo(None);
    assert!(alone.iter().any(|sample| *sample != 0.0));
    assert_eq!(alone, tremolo(Some(MIDDLE_C)));
}

#[test]
fn key_tracking_follows_a_glide() {
    let mut engine = AudioEngine::new(RATE, None);
    engine.set_instrument(0, gliding_one_voice());
    let (low, high, slides_at) = (48.0, 72.0, 2_400);
    engine.schedule(note(0, NOTE_ON, low));
    engine.schedule(note(slides_at, NOTE_ON, high));
    let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
    let mut followed = Vec::new();
    for chunk in 0..FORTY_CHUNKS {
        engine.render((chunk * CHUNK) as i64, &mut left, &mut right);
        followed.extend(engine.voices_in_order().iter().map(|voice| voice.gliding_pitch()));
    }
    assert!(followed.is_sorted(), "{followed:?}");
    let between = followed.iter().filter(|pitch| **pitch > low && **pitch < high);
    let fewest = 5;
    assert!(between.count() > fewest, "{followed:?}");
}

/// A drum whose hits overlap and play through no filter, struck by flat hits of some levels together and stopped a
/// while after.
fn stopped_hits(levels: &[f32]) -> Vec<f32> {
    let oscillators = Data::Map(vec![
        (spec::TYPE.into(), spec::DRUM.into()),
        (spec::OVERLAP.into(), true.into()),
    ]);
    let no_filter = Data::Map(vec![(spec::TYPE.into(), spec::NONE.into())]);
    let spec =
        Data::Map(vec![(OSCILLATORS.into(), oscillators), (SoundWords::FILTER.into(), no_filter)]);
    let mut engine = AudioEngine::new(RATE, None);
    engine.set_instrument(0, Box::new(Patch::compiled(&spec, RATE)));
    for level in levels {
        engine.schedule(EngineEvent {
            hit: Some(Arc::new(vec![*level; TENTH_SECOND])),
            ..note(0, NOTE_ON, MIDDLE_C)
        });
    }
    let stopped_at = (CHUNK + CHUNK) as i64;
    engine.schedule(note(stopped_at, ALL_OFF, MIDDLE_C));
    rendered_channel(&mut engine, 0..FORTY_CHUNKS, OutputChannel::Left)
}

#[test]
fn a_cut_note_fades_alone() {
    let (low, high) = (0.05, 0.1);
    let together = stopped_hits(&[low, low]);
    let as_one = stopped_hits(&[high]);
    let near = 1e-5;
    let most =
        together.iter().zip(&as_one).fold(0.0f32, |most, (two, one)| most.max((two - one).abs()));
    assert!(most < near, "{most}");
}

/// An instrument of every type of oscillators, one of each chip's noise, the SID's rung and synced through an
/// arpeggio, and one of a saw through every type of envelope.
fn one_of_every_oscillators_and_envelope() -> Vec<Box<Patch>> {
    use llamatron_synthesis::synth::{envelopes, oscillators};
    let typed = |name: &str| Data::Map(vec![(spec::TYPE.into(), name.into())]);
    let oscillator_types = oscillators::offered()
        .into_iter()
        .map(|(name, _)| Data::Map(vec![(OSCILLATORS.into(), typed(name))]));
    let (root, octave) = (0, 12);
    let arpeggio = Data::List(vec![Data::whole(root), Data::whole(octave)]);
    let chip_noises = [
        Data::Map(vec![
            (spec::TYPE.into(), spec::SID.into()),
            (spec::WAVE.into(), spec::NOISE.into()),
            (spec::RING_ON.into(), Data::from(true)),
            (spec::SYNC_ON.into(), Data::from(true)),
            (spec::ARPEGGIO.into(), arpeggio),
        ]),
        Data::Map(vec![
            (spec::TYPE.into(), spec::POCKET.into()),
            (spec::CHIP_VOICE.into(), spec::NOISE.into()),
        ]),
    ]
    .map(|noise| Data::Map(vec![(OSCILLATORS.into(), noise)]));
    let envelope_types = envelopes::offered().into_iter().map(|(name, _)| {
        Data::Map(vec![
            (OSCILLATORS.into(), one_saw()),
            (ENVELOPES.into(), Data::List(vec![typed(name)])),
        ])
    });
    let sounds = oscillator_types.chain(chip_noises).chain(envelope_types);
    sounds.map(|sound| Box::new(Patch::compiled(&sound, RATE))).collect()
}

/// The callback allocates nothing, with a tap on one of its instruments' outputs and newest notes too.
#[test]
fn the_callbacks_work_allocates_nothing_once_its_instruments_are_set() {
    let patches = one_of_every_oscillators_and_envelope();
    let instruments = patches.len();
    let (bin, _trash) = rtrb::RingBuffer::new(CHUNK);
    let mut engine = AudioEngine::new(RATE, Some(bin));
    for (number, patch) in patches.into_iter().enumerate() {
        engine.set_instrument(number, patch);
    }
    let (tap, _tapped) = OutputTap::new(MeteredOutput::Instrument(0));
    engine.set_tap(Some(Box::new(tap)));
    let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
    // Each note is let go halfway through its chunk.
    let halves = 2;
    let released = (CHUNK / halves) as i64;
    let played = |engine: &mut AudioEngine, left: &mut [f32], right: &mut [f32], first: usize| {
        for chunk in first..first + FORTY_CHUNKS {
            let start = (chunk * CHUNK) as i64;
            for number in 0..instruments {
                let pitch = MIDDLE_C + number as f64;
                engine.schedule(EngineEvent { instrument: number, ..note(start, NOTE_ON, pitch) });
                engine.schedule(EngineEvent {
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
    assert_eq!(assert_no_alloc::violation_count(), 0, "the callback's work allocated");
}

/// A type of part's spec of its every setting at its default: its type alone, each setting left out for the type's
/// object to play at its default.
fn part_of_defaults(part: &llamatron_synthesis::Part) -> Data {
    Data::Map(vec![(spec::TYPE.into(), part.name.into())])
}

/// How a one-voice patch plays a note that overlaps the one before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NoteOverlap {
    Restruck,
    Slid,
}

/// A one-voice patch of an oscillator type's defaults, through an ADSR and no filter, sliding into overlapping notes
/// or striking each afresh.
fn one_voice_of(oscillators: &Data, overlap: NoteOverlap) -> Box<Patch> {
    let adsr = part_of_defaults(&llamatron_synthesis::synth::envelopes::adsr::ADSR);
    let spec = Data::Map(vec![
        (OSCILLATORS.into(), oscillators.clone()),
        (ENVELOPES.into(), Data::List(vec![adsr.clone(), adsr.clone(), adsr])),
        (spec::VOICES.into(), 1.into()),
    ]);
    let mut patch = Box::new(Patch::compiled(&spec, RATE));
    patch.glides = overlap == NoteOverlap::Slid;
    patch
}

/// The loudest sample of a few chunks the engine renders from a chunk on, and how many times what sounds near a pitch
/// rises through zero: from under a hair below zero to over a hair above, so that a near-silent onset's dither about zero
/// counts as none. What sounds near the pitch is read through two band-passes, so that a note that still rings under it
/// adds no rises.
fn loudest_and_rises(
    engine: &mut AudioEngine,
    first_chunk: usize,
    chunks: usize,
    pitch: f64,
) -> (f32, usize) {
    let near = Biquad::band_pass(oscillators::frequency_of(pitch), NEAR_QUALITY, RATE);
    let mut stages = [near; PAIR];
    let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
    let (mut loudest, mut rises, mut was_under) = (0.0_f32, 0, false);
    for chunk in first_chunk..first_chunk + chunks {
        engine.render((chunk * CHUNK) as i64, &mut left, &mut right);
        for sample in &left {
            loudest = loudest.max(sample.abs());
            let heard =
                stages.iter_mut().fold(f64::from(*sample), |heard, near| near.process(heard));
            if heard < -RISE_HAIR {
                was_under = true;
            } else if heard > RISE_HAIR && was_under {
                rises += 1;
                was_under = false;
            }
        }
    }
    (loudest, rises)
}

/// How far either side of zero a sample must reach to count in a rise, against a built-in instrument's level into its
/// submixer.
const RISE_HAIR: f64 = 2e-4;
/// How narrow a band around a pitch its rises are counted in: a partial a tritone from it is 15 dB under it in each of
/// the two band-passes.
const NEAR_QUALITY: f64 = 8.0;

/// Every oscillator type that plays one voice where its Voices is one, by its defaults, or at settings whose every cycle
/// is alike: not a type that plays every key held, nor one that says Words, whose voice a bar line starts and its notes
/// only steer (its own tests in `src/tests/synths/speech.rs` hold how its notes move it).
fn every_oscillator_of_one_voice() -> Vec<(&'static str, Data)> {
    use llamatron_synthesis::synth::oscillators::{self, Polyphony, Suitability};
    oscillators::REGISTRY
        .iter()
        .filter(|entry| entry.plays.has_voices() && entry.plays != Polyphony::Keys)
        .filter(|entry| entry.range != Suitability::Speech)
        .map(|entry| (entry.name, steady_spec(entry.part)))
        .collect()
}

/// A type's defaults, each of its settings that makes its cycles differ set so that every cycle is alike: Drone's a
/// lone triangle through its band-pass at its lowest, open and still, gliding at once; Asheville's first oscillator
/// alone, since its others, detuned and an octave down, rise through zero as the phases a note starts at fall; Growl's
/// Osc 1 alone and still, since two saws a slow beat apart rise through zero once or twice a cycle by where they stand;
/// the Guitar's Tone and Hardness at 0, so that its string's high partials, which a restruck string goes on sounding,
/// add no rises of their own.
fn steady_spec(part: &llamatron_synthesis::Part) -> Data {
    use llamatron_synthesis::synth::oscillators::drone::{self, constants as drone_words};
    use llamatron_synthesis::synth::oscillators::growl::constants as growl_words;
    use llamatron_synthesis::synth::oscillators::guitar::constants as guitar_words;
    use llamatron_synthesis::synth::oscillators::ultrasawrus;
    let mut spec = part_of_defaults(part);
    let editor = llamatron_synthesis::synth::sound::editor(OSCILLATORS, part.name);
    for name in editor.map(|editor| (editor.names)()).unwrap_or_default() {
        let steady = match name {
            spec::TONE => spec::TONE_A.into(),
            spec::SPREAD | spec::SUB | spec::BREATH => Data::whole(0),
            spec::OSC2_ON | spec::OSC3_ON => false.into(),
            spec::SAWS => Data::whole(ultrasawrus::SAW_COUNTS[0]),
            spec::MODE => spec::NORMAL.into(),
            spec::DECAY => Data::whole(STEADY_MILLISECONDS),
            spec::BODY => Data::whole(FULL_PERCENT),
            drone_words::FREQ => Data::whole(drone::FREQ_HERTZ.0),
            drone_words::GLIDE
            | drone_words::SHAPE1
            | drone_words::BALANCE
            | drone_words::PULL
            | drone_words::DIRT
            | drone_words::RESO
            | drone_words::HOWL
            | drone_words::ENV_AMOUNT
            | drone_words::SUB
            | drone_words::SWEEP
            | drone_words::PULSE_AMOUNT
            | drone_words::DRIFT
            | growl_words::LEVEL2
            | growl_words::DRIFT
            | guitar_words::TONE
            | guitar_words::HARDNESS => Data::whole(0),
            _ => continue,
        };
        spec.set(name, steady);
    }
    spec
}

/// Longer than these tests play.
const STEADY_MILLISECONDS: i64 = 10_000;

/// How many chunks each part of these tests plays.
const PLAYED_CHUNKS: usize = 64;
/// Where the third part of these tests starts, after two parts of PLAYED_CHUNKS.
const THIRD_PART: usize = 2 * PLAYED_CHUNKS;
/// The notes these tests play, one after the other: a tritone apart, so that no partial of the first is nearer than a
/// tritone to the second; and how near two counts of cycles agree.
const LOW_NOTE: f64 = 48.0;
const NEXT_NOTE: f64 = LOW_NOTE + SEMITONES_AN_OCTAVE / 2.0;
const RISES_APART: usize = 2;

/// A note sounding as its instrument's sound is swapped for one of another oscillator type plays on in the new one,
/// and the next note restrikes it at the new type's own loudness and pitch, as a listened pattern does when its
/// oscillators change: from every voiced oscillator type to every other.
#[test]
fn a_note_carried_into_every_oscillator_type_sounds_in_it() {
    let types = every_oscillator_of_one_voice();
    // Each type alone, played once: its sound is the same whichever type the note is carried from.
    let fresh_sounds: Vec<(f32, usize)> = types
        .iter()
        .map(|(_, oscillators)| {
            let mut alone = AudioEngine::new(RATE, None);
            alone.set_instrument(0, one_voice_of(oscillators, NoteOverlap::Restruck));
            alone.schedule(placed_note(oscillators, 0, NEXT_NOTE));
            loudest_and_rises(&mut alone, 0, PLAYED_CHUNKS, NEXT_NOTE)
        })
        .collect();
    // Each type's own note, as loud as it is once held as long as a carried note has been, which a string dies away by.
    let held_sounds: Vec<f32> = types
        .iter()
        .map(|(_, oscillators)| {
            let mut alone = AudioEngine::new(RATE, None);
            alone.set_instrument(0, one_voice_of(oscillators, NoteOverlap::Restruck));
            alone.schedule(placed_note(oscillators, 0, LOW_NOTE));
            let _ = loudest_and_rises(&mut alone, 0, PLAYED_CHUNKS, LOW_NOTE);
            loudest_and_rises(&mut alone, PLAYED_CHUNKS, PLAYED_CHUNKS, LOW_NOTE).0
        })
        .collect();
    for (from_name, from) in &types {
        let sounds = fresh_sounds.iter().zip(&held_sounds);
        for ((to_name, to), (fresh, held)) in types.iter().zip(sounds) {
            let mut engine = AudioEngine::new(RATE, None);
            engine.set_instrument(0, one_voice_of(from, NoteOverlap::Restruck));
            engine.schedule(placed_note(from, 0, LOW_NOTE));
            let _ = loudest_and_rises(&mut engine, 0, PLAYED_CHUNKS, LOW_NOTE);
            engine.set_instrument(0, one_voice_of(to, NoteOverlap::Restruck));
            let (carried, _) =
                loudest_and_rises(&mut engine, PLAYED_CHUNKS, PLAYED_CHUNKS, LOW_NOTE);
            let again = (THIRD_PART * CHUNK) as i64;
            engine.schedule(placed_note(to, again, NEXT_NOTE));
            let restruck = loudest_and_rises(&mut engine, THIRD_PART, PLAYED_CHUNKS, NEXT_NOTE);
            let half = 0.5;
            // A note reaches a type that plays in lanes placed before it is played, so one carried into it from a type
            // that does not has no place there and is silent until the next note.
            let has_place = !plays_in_lanes(to) || plays_in_lanes(from);
            assert!(
                !has_place || carried > held * half,
                "{from_name} carried into {to_name}: {carried}"
            );
            assert!(restruck.0 > fresh.0 * half, "{from_name} to {to_name} restruck: {restruck:?}");
            assert!(
                restruck.1.abs_diff(fresh.1) <= RISES_APART,
                "{from_name} to {to_name} restruck at its pitch: {restruck:?} against {fresh:?}"
            );
        }
    }
}

/// A one-voice instrument of every oscillator type plays the new note's pitch as it is restruck, and as it slides into
/// a note, a tritone up.
#[test]
fn every_oscillator_type_restruck_or_slid_plays_the_new_note() {
    for (name, oscillators) in every_oscillator_of_one_voice() {
        for overlap in [NoteOverlap::Restruck, NoteOverlap::Slid] {
            let mut engine = AudioEngine::new(RATE, None);
            engine.set_instrument(0, one_voice_of(&oscillators, overlap));
            engine.schedule(note(0, NOTE_ON, LOW_NOTE));
            let _ = loudest_and_rises(&mut engine, 0, PLAYED_CHUNKS, LOW_NOTE);
            engine.schedule(note((PLAYED_CHUNKS * CHUNK) as i64, NOTE_ON, NEXT_NOTE));
            let _ = loudest_and_rises(&mut engine, PLAYED_CHUNKS, PLAYED_CHUNKS, NEXT_NOTE);
            let (_, moved) = loudest_and_rises(&mut engine, THIRD_PART, PLAYED_CHUNKS, NEXT_NOTE);
            let mut alone = AudioEngine::new(RATE, None);
            alone.set_instrument(0, one_voice_of(&oscillators, overlap));
            alone.schedule(note(0, NOTE_ON, NEXT_NOTE));
            let _ = loudest_and_rises(&mut alone, 0, PLAYED_CHUNKS, NEXT_NOTE);
            let (_, fresh) = loudest_and_rises(&mut alone, PLAYED_CHUNKS, PLAYED_CHUNKS, NEXT_NOTE);
            assert!(
                moved.abs_diff(fresh) <= RISES_APART,
                "{name}, {overlap:?}: {moved} cycles against {fresh}"
            );
        }
    }
}

/// A Mod Matrix route to an oscillator's level moves it by exactly its amount, never rounded to a knob's steps: velocity
/// at full lowering Asheville's Osc 1 / Mix or Basic's Osc (All) / Level by 30% plays quieter than by 0%, and by 31% quieter
/// still.
#[test]
fn a_route_to_an_oscillators_level_moves_it_unrounded() {
    use llamatron_synthesis::synth::oscillators::{asheville, basic};
    let oscillator_levels = [
        (part_of_defaults(&asheville::ASHEVILLE), spec::OSC1_MIX),
        (part_of_defaults(&basic::BASIC), spec::LEVEL),
    ];
    for (oscillators, destination) in oscillator_levels {
        let loudness = |percent: i64| {
            let route = Data::Map(vec![
                (spec::SOURCE.into(), spec::VELOCITY.into()),
                (spec::DESTINATION.into(), destination.into()),
                (spec::AMOUNT.into(), Data::whole(percent)),
                (spec::POLARITY.into(), spec::UNIPOLAR.into()),
            ]);
            let spec = Data::Map(vec![
                (OSCILLATORS.into(), oscillators.clone()),
                (spec::MATRIX.into(), Data::List(vec![route])),
            ]);
            let mut engine = AudioEngine::new(RATE, None);
            engine.set_instrument(0, Box::new(Patch::compiled(&spec, RATE)));
            let mut struck = note(0, NOTE_ON, LOW_NOTE);
            struck.velocity = MAX_VELOCITY;
            engine.schedule(struck);
            energy(&rendered_channel(&mut engine, 0..PLAYED_CHUNKS, OutputChannel::Left))
        };
        let (none, lowered, lowered_further) = (0, -30, -31);
        let (full, less, lesser) = (loudness(none), loudness(lowered), loudness(lowered_further));
        assert!(less < full, "{destination}: {less} against {full}");
        assert!(lesser < less, "{destination} moved by a hundredth: {lesser} against {less}");
    }
}

/// A key struck while another is held is told the other keys are down, so that the Organ's percussion stays silent;
/// a key struck once every key was let go is told they are all up, and strikes it.
#[test]
fn a_key_is_told_whether_the_other_keys_were_up() {
    use llamatron_synthesis::synth::oscillators::organ::{self, KeysDown};
    let organ = part_of_defaults(&organ::ORGAN);
    let voices = 8;
    let spec = Data::Map(vec![(OSCILLATORS.into(), organ), (spec::VOICES.into(), voices.into())]);
    let mut engine = AudioEngine::new(RATE, None);
    engine.set_instrument(0, Box::new(Patch::compiled(&spec, RATE)));
    let octave = SEMITONES_AN_OCTAVE;
    let (low, high, later) = (LOW_NOTE, LOW_NOTE + octave, LOW_NOTE + octave + octave);
    let (second, let_go, third) = (1, 2, 4);
    let at = |chunk: usize| (chunk * CHUNK) as i64;
    let (second_at, let_go_at, third_at) = (at(second), at(let_go), at(third));
    engine.schedule(note(0, NOTE_ON, low));
    engine.schedule(note(second_at, NOTE_ON, high));
    engine.schedule(note(let_go_at, NOTE_OFF, low));
    engine.schedule(note(let_go_at, NOTE_OFF, high));
    engine.schedule(note(third_at, NOTE_ON, later));
    let told = |engine: &AudioEngine, pitch: f64| {
        let voices = engine.voices_in_order();
        voices.iter().find(|voice| voice.pitch == pitch).map(|voice| voice.keys_down)
    };
    let (both_held, all_played) = (2, 5);
    rendered_channel(&mut engine, 0..both_held, OutputChannel::Left);
    assert_eq!(told(&engine, high), Some(KeysDown::OthersHeld));
    rendered_channel(&mut engine, both_held..all_played, OutputChannel::Left);
    assert_eq!(told(&engine, later), Some(KeysDown::AllUp));
}

/// On every type whose keys sound from one shared source, every key of a chord past an octave held at once sounds, its
/// Voices setting no limit, as a divide-down or tonewheel keyboard plays every key: none is stolen or dropped.
#[test]
fn every_key_held_on_a_shared_source_sounds() {
    use llamatron_synthesis::synth::oscillators::{self, Polyphony};
    let keys = 16;
    let voices = 8;
    for entry in oscillators::REGISTRY.iter().filter(|entry| entry.plays == Polyphony::Keys) {
        let spec = Data::Map(vec![
            (OSCILLATORS.into(), part_of_defaults(entry.part)),
            (spec::VOICES.into(), voices.into()),
        ]);
        let mut engine = AudioEngine::new(RATE, None);
        engine.set_instrument(0, Box::new(Patch::compiled(&spec, RATE)));
        for key in 0..keys {
            engine.schedule(note(0, NOTE_ON, LOW_C + key as f64));
        }
        let heard = energy(&rendered_channel(&mut engine, 0..FORTY_CHUNKS, OutputChannel::Left));
        assert_eq!(engine.sounding().len(), keys, "{}", entry.name);
        assert_eq!(engine.counts.dropped_notes, 0, "{}", entry.name);
        assert!(heard > 0.0, "{}", entry.name);
    }
}
