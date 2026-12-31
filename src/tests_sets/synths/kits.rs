// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A kit as a person plays it: the sound playback writes, its voices struck on their notes. Every setting of a voice
//! changes what is heard, voices sound together, a hat stops the other, and a pan moves a voice to a side.

use std::collections::HashSet;

use llamatron_backend::constants::wire::event;
use llamatron_backend::daemon::{DrumHitRequest, HitStore};
use llamatron_backend::engine::{AudioEngine, EngineEvent};
use llamatron_backend::instrument::patch::Patch;
use llamatron_core::data::Data;
use llamatron_core::editing::edited::{ObjectRow, RowIndex, SavedObject as _, SavedObjectAccess};
use llamatron_core::editing::plain::PlainValue;
use llamatron_midi::drums::GmDrum;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_synthesis::constants::file_format::{KitVoiceWords, SoundWords};
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::constants::spec::{ENVELOPES, KIT_VOICES, OSCILLATORS};
use llamatron_synthesis::dsp::PlaySeed;
use llamatron_synthesis::synth::envelopes;
use llamatron_synthesis::synth::matrix::Source;
use llamatron_synthesis::synth::note_details::NoteDetails;
use llamatron_synthesis::synth::oscillators::kit::{Kit, KitVoiceSettings};
use llamatron_tests_sets::instruments::{built_in, to_played};
use llamatron_tests_sound::sounds::{moved, sent_spec, settings, shown_rows, source_word};
use llamatron_tests_sound::synth_playing::{energy_apart, energy_of, route};

const RATE: f64 = 48000.0;
const FRAMES: usize = 4096;
const CHUNKS: usize = 12;
const VELOCITY: f64 = 100.0;
/// The voices the tests change, by their numbers.
const KICK: usize = 1;
const SNARE: usize = 3;
const OPEN_HAT: usize = 9;
const RIM: usize = 10;
/// When the notes of a tune start, in seconds, close enough that a drum still rings as the next starts.
const FIRST: f64 = 0.0;
const SECOND: f64 = 0.08;
const THIRD: f64 = 0.16;

/// Quieter than this is silence: the output's own filter leaves a trace of what it took out.
const SILENT: f32 = 1e-4;

/// What is heard on each side.
#[derive(PartialEq)]
struct KitStereoSamples {
    left: Vec<f32>,
    right: Vec<f32>,
}

fn a_kit() -> Data {
    settings(&[(OSCILLATORS, settings(&[(spec::TYPE, Data::text(spec::KIT))]))])
}

/// The editor of a kit's voice, which stores a value through one of the voice's rows.
const VOICE: SavedObjectAccess = SavedObjectAccess::of::<KitVoiceSettings>();

/// A kit's sound with a voice's data changed, the voice replaced in the kit.
fn with_voice(
    sound: &Data,
    voice: usize,
    change: impl FnOnce(Data) -> Option<Data>,
) -> Option<Data> {
    let held = Sound::of(&built_in(sound.clone()));
    let mut kit = Kit::of(&held.part(OSCILLATORS));
    let changed = change(kit.voice(voice)?.to_data())?;
    kit.with_voice(voice, &KitVoiceSettings::from_data(&changed));
    Some(held.with_part_value(OSCILLATORS, KIT_VOICES, kit.voices_data()))
}

/// A kit's sound with one setting of a voice written as its data holds it.
fn with_setting(sound: &Data, voice: usize, key: &str, value: Data) -> Data {
    let written = with_voice(sound, voice, |mut data| {
        data.set(key, value);
        Some(data)
    });
    written.expect("the kit has the voice")
}

/// A kit's sound with a value stored through a row of a voice; None where the voice refuses it.
fn with_row(sound: &Data, voice: usize, key: RowIndex, value: &PlainValue) -> Option<Data> {
    with_voice(sound, voice, |data| (VOICE.store)(&data, &Data::Null, key, value).ok())
}

/// The rows a voice of a kit's sound shows, as it stands.
fn voice_rows(sound: &Data, voice: usize) -> Vec<ObjectRow> {
    let held = Sound::of(&built_in(sound.clone()));
    let data = Kit::of(&held.part(OSCILLATORS)).voice(voice).map(|voice| voice.to_data());
    shown_rows(&VOICE, &data.unwrap_or(Data::Null))
}

/// What a kit plays of notes, each a moment and a MIDI note, in the tests' fixed play.
fn heard(sound: &Data, notes: &[(f64, i64)]) -> KitStereoSamples {
    heard_in_play(sound, notes, PlaySeed::default())
}

/// What a kit plays of notes in a play of a seed, its hits rendered by the store the sender renders them with.
fn heard_in_play(sound: &Data, notes: &[(f64, i64)], seed: PlaySeed) -> KitStereoSamples {
    let written = sent_spec(&to_played(&built_in(sound.clone())));
    let patch = Box::new(Patch::compiled(&written, RATE));
    let mut hits = HitStore::default();
    hits.set_play_seed(seed);
    let instrument = 0;
    hits.set_instrument(instrument, &patch);
    let no_bin = None;
    let mut engine = AudioEngine::new(RATE, no_bin);
    engine.set_play_seed(seed);
    engine.set_instrument(instrument, patch);
    for (seconds, note) in notes {
        let pitch = *note as f64;
        let struck = DrumHitRequest { instrument, pitch, velocity: VELOCITY };
        engine.schedule(EngineEvent {
            sample: (seconds * RATE) as i64,
            order: 0,
            kind: event::NOTE_ON,
            instrument,
            pitch,
            velocity: VELOCITY,
            hit: hits.hit(&struck, RATE),
            lands_before: 0,
            details: NoteDetails::default(),
        });
    }
    let mut heard =
        KitStereoSamples { left: vec![0.0; FRAMES * CHUNKS], right: vec![0.0; FRAMES * CHUNKS] };
    let chunks = heard.left.chunks_mut(FRAMES).zip(heard.right.chunks_mut(FRAMES));
    for (place, (left, right)) in chunks.enumerate() {
        engine.render((place * FRAMES) as i64, left, right);
    }
    heard
}

/// The kick twice and then the snare, which stops the kick where the two are of one choke group.
fn kick_kick_snare(sound: &Data) -> KitStereoSamples {
    let notes = [(FIRST, GmDrum::KICK), (SECOND, GmDrum::KICK), (THIRD, GmDrum::SNARE)];
    heard(sound, &notes)
}

fn loudest(samples: &[f32]) -> f32 {
    let mut loudest = 0.0_f32;
    for sample in samples {
        loudest = loudest.max(sample.abs());
    }
    loudest
}

/// The kit in which the kick's settings are heard: its Decay long enough for its hits to run into each other, and the
/// snare of the choke group that the kick's Choke is moved to.
fn kit_for_hearing() -> Data {
    let most_choke = 16;
    let (middle, long_decay) = (64, 110);
    let long = [middle, long_decay, middle, middle, middle];
    let sound = with_setting(&a_kit(), SNARE, spec::CHOKE, Data::Whole(most_choke));
    with_setting(&sound, KICK, spec::KNOBS, Data::List(long.map(Data::Whole).to_vec()))
}

/// Every row of a voice but its Name, which no sound is made from, changes what the kit plays, under the first machine
/// that shows it.
#[test]
fn every_setting_of_a_voice_changes_the_kit() {
    let hearing = kit_for_hearing();
    let machine =
        voice_rows(&hearing, KICK).into_iter().find(|row| row.facts.setting == Some(spec::MACHINE));
    let machines = machine.and_then(|row| row.facts.choices).expect("a voice chooses its machine");
    let mut tried = HashSet::new();
    for machine in machines {
        let sound = with_setting(
            &hearing,
            KICK,
            spec::MACHINE,
            machine.value.into_data().unwrap_or(Data::Null),
        );
        let before = kick_kick_snare(&sound);
        let mut rows = voice_rows(&sound, KICK);
        rows.retain(|row| row.facts.setting != Some(KitVoiceWords::NAME) && tried.insert(row.key));
        for row in rows {
            let heard_otherwise = |value: &PlainValue| {
                with_row(&sound, KICK, row.key, value)
                    .is_some_and(|changed| kick_kick_snare(&changed) != before)
            };
            assert!(
                moved(&row.facts).iter().any(heard_otherwise),
                "{} changes nothing",
                row.facts.label
            );
        }
    }
}

#[test]
fn voices_struck_together_all_sound() {
    let kit = a_kit();
    let kick = heard(&kit, &[(FIRST, GmDrum::KICK)]);
    let snare = heard(&kit, &[(FIRST, GmDrum::SNARE)]);
    let both = heard(&kit, &[(FIRST, GmDrum::KICK), (FIRST, GmDrum::SNARE)]);
    assert!(both != kick && both != snare);
    assert!(loudest(&both.left) > loudest(&kick.left).max(loudest(&snare.left)));
}

#[test]
fn a_snare_sounds_apart_in_two_plays_and_alike_in_one() {
    let (first_seed, second_seed) = (7, 8);
    let (first_play, second_play) = (PlaySeed::new(first_seed), PlaySeed::new(second_seed));
    let snare = [(FIRST, GmDrum::SNARE)];
    let first = heard_in_play(&a_kit(), &snare, first_play);
    assert!(first == heard_in_play(&a_kit(), &snare, first_play));
    assert!(first != heard_in_play(&a_kit(), &snare, second_play));
}

#[test]
fn a_note_that_no_voice_answers_is_silent() {
    let no_voice = GmDrum::KICK_2 - 1;
    let silence = heard(&a_kit(), &[(FIRST, no_voice)]);
    assert_eq!(loudest(&silence.left), 0.0);
}

#[test]
fn a_closed_hat_stops_an_open_one_and_leaves_the_kick() {
    let kit = a_kit();
    let closed = (THIRD, GmDrum::CLOSED_HAT);
    let after = ((THIRD + SECOND) * RATE) as usize;
    let open = heard(&kit, &[(FIRST, GmDrum::OPEN_HAT)]);
    let choked = heard(&kit, &[(FIRST, GmDrum::OPEN_HAT), closed]);
    let alone = heard(&kit, &[closed]);
    let left_of_open_hat = |played: &KitStereoSamples| {
        let mut difference = Vec::new();
        for (sample, other) in played.left[after..].iter().zip(&alone.left[after..]) {
            difference.push(sample - other);
        }
        loudest(&difference)
    };
    assert!(loudest(&open.left[after..]) > SILENT);
    assert!(left_of_open_hat(&choked) < SILENT);
    let apart = with_setting(&kit, OPEN_HAT, spec::CHOKE, Data::Whole(0));
    let ringing = heard(&apart, &[(FIRST, GmDrum::OPEN_HAT), closed]);
    assert!(left_of_open_hat(&ringing) > SILENT);
}

/// How bright a played sound is: the power of its change from sample to sample against its own power, which a low-pass
/// filter lowers.
fn brightness(samples: &[f32]) -> f64 {
    let power: f64 = samples.iter().map(|sample| f64::from(sample * sample)).sum();
    let neighbors = 2;
    let change: f64 = samples
        .windows(neighbors)
        .map(|pair| {
            let step = pair[1] - pair[0];
            f64::from(step * step)
        })
        .sum();
    change / power.max(f64::MIN_POSITIVE)
}

/// A sound of a type of drum oscillators, with a low-pass filter far down its range in the Filter slot where
/// asked.
fn drums_of(engine: &str, filter: Option<&str>) -> Data {
    let dark_cutoff = 300;
    let mut pairs = vec![(OSCILLATORS, settings(&[(spec::TYPE, Data::text(engine))]))];
    if let Some(kind) = filter {
        let filtered =
            settings(&[(spec::TYPE, Data::text(kind)), (spec::CUTOFF, Data::Whole(dark_cutoff))]);
        pairs.push((SoundWords::FILTER, filtered));
    }
    settings(&pairs)
}

/// A kit's filter acts on the whole kit, and a single drum's on each of its hits: with a low cutoff each is darker than
/// with no filter, which is how both start.
#[test]
fn a_kits_and_a_drums_filter_darken_their_hits() {
    for engine in [spec::KIT, spec::DRUM] {
        let open = heard(&drums_of(engine, None), &[(FIRST, GmDrum::SNARE)]);
        let filtered = heard(&drums_of(engine, Some(spec::LADDER)), &[(FIRST, GmDrum::SNARE)]);
        assert!(loudest(&open.left) > SILENT, "{engine} sounds");
        let (bright, dark) = (brightness(&open.left), brightness(&filtered.left));
        let darker = 0.5;
        assert!(dark < darker * bright, "{engine}: {dark} against {bright}");
    }
}

/// A kit's filter follows no key: a hit's note only chooses its drum, so Key track at its top plays the same as at 0.
#[test]
fn a_kits_filter_is_the_same_at_any_key_track() {
    let following = |percent: i128| {
        let filter = settings(&[
            (spec::TYPE, Data::text(spec::LADDER)),
            (spec::KEY_TRACK, Data::Whole(percent)),
        ]);
        let mut kit = a_kit();
        kit.set(SoundWords::FILTER, filter);
        heard(&kit, &[(FIRST, GmDrum::KICK), (SECOND, GmDrum::SNARE)]).left
    };
    let whole_key = 100;
    assert!(loudest(&following(0)) > SILENT);
    assert_eq!(following(0), following(whole_key));
}

/// A kit whose open hat rings long and whose rim is short, through a filter far down its range.
fn long_hat_and_short_rim() -> Data {
    let dark_cutoff = 1000;
    let (middle, longest, shortest) = (64, 127, 0);
    let ringing =
        |decay| Data::List([middle, decay, middle, middle, middle].map(Data::Whole).to_vec());
    let hat = with_setting(&a_kit(), OPEN_HAT, spec::KNOBS, ringing(longest));
    let mut kit = with_setting(&hat, RIM, spec::KNOBS, ringing(shortest));
    let filter = [(spec::TYPE, Data::text(spec::LADDER)), (spec::CUTOFF, Data::Whole(dark_cutoff))];
    kit.set(SoundWords::FILTER, settings(&filter));
    kit
}

/// An LFO that moves a kit's Cutoff goes on sweeping the drums that still ring once the newest hit has ended: an open
/// hat struck with a short rim after it sounds, when the rim is over, as it does struck alone, on both sides.
#[test]
fn a_kits_filter_goes_on_sweeping_once_its_newest_hit_has_ended() {
    let whole_reach = 100;
    let still = long_hat_and_short_rim();
    let mut swept = still.clone();
    swept.set(spec::LFOS, Data::List(vec![settings(&[(spec::ON, Data::Bool(true))])]));
    swept.set(
        spec::MATRIX,
        Data::List(vec![route(source_word(Source::Lfo(0)), spec::CUTOFF, whole_reach)]),
    );
    let hat = [(FIRST, GmDrum::OPEN_HAT)];
    let hat_and_rim = [(FIRST, GmDrum::OPEN_HAT), (SECOND, GmDrum::RIM)];
    let sides_once_rim_is_over = |sound: &Data, notes: &[(f64, i64)]| {
        let rim_over = 0.32;
        let played = heard(sound, notes);
        [played.left, played.right].map(|side| side[(rim_over * RATE) as usize..].to_vec())
    };
    let unswept = sides_once_rim_is_over(&still, &hat);
    let alone = sides_once_rim_is_over(&swept, &hat);
    let struck = sides_once_rim_is_over(&swept, &hat_and_rim);
    let (much, hardly) = (0.1, 1e-4);
    for ((unswept, alone), struck) in unswept.iter().zip(&alone).zip(&struck) {
        assert!(energy_apart(unswept, alone) > much, "the LFO sweeps the open hat");
        let apart = energy_apart(struck, alone);
        assert!(apart < hardly, "and sweeps it on once the rim is over: {apart} apart");
    }
}

/// Every type of envelope in a single drum's Env 2 sweeps its filter through the Env amount, which makes the hit at
/// least twice as bright.
#[test]
fn every_envelope_sweeps_a_drums_filter() {
    let whole_amount = 100;
    let mut drum = drums_of(spec::DRUM, Some(spec::LADDER));
    let mut filter = drum.get(SoundWords::FILTER).cloned().expect("the filter");
    filter.set(spec::ENV_AMOUNT, Data::Whole(whole_amount));
    drum.set(SoundWords::FILTER, filter);
    let swept_by = |kind: &str| {
        let none = settings(&[(spec::TYPE, Data::text(spec::NONE))]);
        let envelope = settings(&[(spec::TYPE, Data::text(kind))]);
        let mut sound = drum.clone();
        sound.set(ENVELOPES, Data::List(vec![none.clone(), envelope, none]));
        heard(&sound, &[(FIRST, GmDrum::SNARE)]).left
    };
    let still = brightness(&swept_by(spec::NONE));
    let brighter = 2.0;
    for entry in envelopes::REGISTRY.iter().filter(|entry| entry.name != spec::NONE) {
        let swept = brightness(&swept_by(entry.name));
        assert!(swept > brighter * still, "{}: {swept} against {still}", entry.name);
    }
}

/// How much louder the second of two like hits, apart from each other, is played than the first, by a sound whose
/// Per Note S&H moves a destination at an amount.
fn second_hit_against_first(engine: &str, destination: &str, amount: i128) -> f64 {
    let mut sound = drums_of(engine, Some(spec::LADDER));
    let from_random = route(source_word(Source::Random), destination, amount);
    sound.set(spec::MATRIX, Data::List(vec![from_random]));
    let half = FRAMES * CHUNKS / 2;
    let kicks = [(FIRST, GmDrum::KICK), (half as f64 / RATE, GmDrum::KICK)];
    let played = heard(&sound, &kicks).left;
    energy_of(&played[half..]) / energy_of(&played[..half])
}

/// Per Note S&H gives each hit of a single drum and of a kit a value of its own: two like kicks, which play alike with
/// the route at no Amount, play apart with it on the Amp's Level and on the filter's Cutoff.
#[test]
fn per_note_s_and_h_moves_each_hit_of_a_drum_and_of_a_kit_apart() {
    let (whole_amount, no_amount) = (100, 0);
    let (alike, apart) = (0.01, 0.1);
    for engine in [spec::DRUM, spec::KIT] {
        for destination in [spec::AMP, spec::CUTOFF] {
            let away = |amount| (second_hit_against_first(engine, destination, amount) - 1.0).abs();
            assert!(away(no_amount) < alike, "{engine} {destination}: {}", away(no_amount));
            assert!(away(whole_amount) > apart, "{engine} {destination}: {}", away(whole_amount));
        }
    }
}

/// A single drum's Env 1, placed in its slot, shapes each hit's level on top of the hit's own decay: a short envelope
/// cuts its tail.
#[test]
fn a_drums_first_envelope_cuts_its_hit_short() {
    let short_ms = 10;
    let envelope = settings(&[
        (spec::TYPE, Data::text(spec::ADSR)),
        (spec::ATTACK, Data::Whole(0)),
        (spec::DECAY, Data::Whole(short_ms)),
        (spec::SUSTAIN, Data::Whole(0)),
        (spec::RELEASE, Data::Whole(short_ms)),
    ]);
    let none = settings(&[(spec::TYPE, Data::text(spec::NONE))]);
    let plain = drums_of(spec::DRUM, None);
    let enveloped = [
        (OSCILLATORS, settings(&[(spec::TYPE, Data::text(spec::DRUM))])),
        (ENVELOPES, Data::List(vec![envelope, none.clone(), none])),
    ];
    let whole = heard(&plain, &[(FIRST, GmDrum::KICK)]);
    let cut = heard(&settings(&enveloped), &[(FIRST, GmDrum::KICK)]);
    let tail = (SECOND * RATE) as usize;
    assert!(loudest(&whole.left[tail..]) > SILENT, "the hit rings on its own");
    assert!(loudest(&cut.left[tail..]) < loudest(&whole.left[tail..]) / 2.0);
}

/// A kit's Amp acts once on the whole kit: with a saturating Amp, two drums struck together drive it together, so what
/// is heard strays further from the two heard apart added up than with the clean Amp, whose sum strays only as far as
/// the engine's own output protections take a loud sum.
#[test]
fn a_kits_amp_colors_the_whole_kit_at_once() {
    let driven_amp = settings(&[(spec::TYPE, Data::text(spec::TRANSISTOR))]);
    let kit = settings(&[(spec::TYPE, Data::text(spec::KIT))]);
    let driven = settings(&[(OSCILLATORS, kit), (spec::AMP, driven_amp)]);
    let kick = [(FIRST, GmDrum::KICK)];
    let snare = [(FIRST, GmDrum::SNARE)];
    let both = [(FIRST, GmDrum::KICK), (FIRST, GmDrum::SNARE)];
    let apart_added = |sound: &Data| {
        let (one, other) = (heard(sound, &kick), heard(sound, &snare));
        let added: Vec<f32> = one.left.iter().zip(&other.left).map(|(a, b)| a + b).collect();
        let together = heard(sound, &both);
        let difference: Vec<f32> = added.iter().zip(&together.left).map(|(a, b)| a - b).collect();
        loudest(&difference)
    };
    let clean_difference = apart_added(&a_kit());
    let driven_difference = apart_added(&driven);
    let further = 1.5;
    assert!(
        driven_difference > further * clean_difference,
        "a saturating Amp drives them together: {driven_difference} against {clean_difference}"
    );
}

#[test]
fn a_voice_panned_to_a_side_is_heard_there_alone() {
    let hard_left = -50;
    let panned = with_setting(&a_kit(), KICK, KitVoiceWords::PAN, Data::Whole(hard_left));
    let kick = heard(&panned, &[(FIRST, GmDrum::KICK)]);
    assert!(loudest(&kick.right) < SILENT);
    assert!(loudest(&kick.left) > SILENT);
}
