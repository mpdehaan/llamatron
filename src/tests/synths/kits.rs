// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A kit as a person plays it: the sound the tracker writes, its voices struck on their notes. Every setting of a voice
//! changes what is heard, voices sound together, a hat stops the other, and a pan moves a voice to a side.

use llamatron_backend::daemon::{HitStore, Struck};
use llamatron_backend::engine::{Engine, Event};
use llamatron_backend::instrument::patch::Patch;
use llamatron_backend::parts::synth::oscillators::oscillator;
use llamatron_backend::parts::{Condition, Control, Layout, LayoutItem, Setting};
use llamatron_model::file::data::Data;
use llamatron_names::file_format::{GmDrum, KitVoiceSetting};
use llamatron_names::spec;
use llamatron_names::wire::event;
use llamatron_tests::sounds::{built_in, settings, DRUMS_FROM};
use llamatron_tracker::playback::instrument_sound::{PartList, Sound};
use llamatron_tracker::playback::msgpack::value_of;
use llamatron_tracker::playback::sound_spec::synth_spec;

use crate::controls::values_of;

const RATE: f64 = 48000.0;
const FRAMES: usize = 4096;
const CHUNKS: usize = 12;
const VELOCITY: f64 = 100.0;
/// The voices the tests change, by their numbers.
const KICK: usize = 1;
const SNARE: usize = 3;
const OPEN_HAT: usize = 9;
/// When the notes of a tune start, in seconds, close enough that a drum still rings as the next starts.
const FIRST: f64 = 0.0;
const SECOND: f64 = 0.08;
const THIRD: f64 = 0.16;

/// Quieter than this is silence: the output's own filter leaves a trace of what it took out.
const SILENT: f32 = 1e-4;

/// What is heard on each side.
#[derive(PartialEq)]
struct Heard {
    left: Vec<f32>,
    right: Vec<f32>,
}

fn a_kit() -> Data {
    settings(&[(spec::ENGINE, Data::text(spec::KIT))])
}

fn voices(sound: &Sound) -> PartList {
    let layout = oscillator(spec::KIT).map(|part| part.layout);
    let Some(Layout::OneOfList(list)) = layout else {
        panic!("a kit shows one voice at a time");
    };
    let first = list.columns[0].items.iter().find_map(setting_of);
    assert!(sound.part_type(spec::OSCILLATORS) == spec::KIT);
    PartList {
        part: spec::OSCILLATORS,
        key: list.key,
        first: first.expect("a voice has a setting"),
    }
}

fn setting_of(item: &LayoutItem) -> Option<&'static Setting> {
    match item {
        LayoutItem::Setting(setting) | LayoutItem::When(_, setting) => Some(setting),
        LayoutItem::Row(_) => None,
    }
}

/// A kit's sound with one setting of a voice changed.
fn with_setting(sound: &Data, voice: usize, key: &str, value: Data) -> Data {
    let sound = Sound::of(&built_in(sound.clone()));
    sound.with_list_item(&voices(&sound), voice, key, value)
}

/// What a kit plays of notes, each a moment and a MIDI note.
fn heard(sound: &Data, notes: &[(f64, i64)]) -> Heard {
    let written = synth_spec(&Sound::of(&built_in(sound.clone())), DRUMS_FROM);
    let patch = Box::new(Patch::compiled(&value_of(&written), RATE));
    let mut hits = HitStore::default();
    let instrument = 0;
    hits.set_instrument(instrument, &patch);
    let no_bin = None;
    let mut engine = Engine::new(RATE, no_bin);
    engine.set_instrument(instrument, patch);
    for (seconds, note) in notes {
        let pitch = *note as f64;
        let struck = Struck {
            instrument,
            pitch,
            velocity: VELOCITY,
        };
        engine.schedule(Event {
            sample: (seconds * RATE) as i64,
            order: 0,
            kind: event::NOTE_ON,
            instrument,
            pitch,
            velocity: VELOCITY,
            hit: hits.hit(&struck, RATE),
        });
    }
    let mut heard = Heard {
        left: vec![0.0; FRAMES * CHUNKS],
        right: vec![0.0; FRAMES * CHUNKS],
    };
    let chunks = heard
        .left
        .chunks_mut(FRAMES)
        .zip(heard.right.chunks_mut(FRAMES));
    for (place, (left, right)) in chunks.enumerate() {
        engine.render((place * FRAMES) as i64, left, right);
    }
    heard
}

/// The kick twice and then the snare, which stops the kick where the two are of one choke group.
fn kick_kick_snare(sound: &Data) -> Heard {
    let notes = [
        (FIRST, GmDrum::KICK),
        (SECOND, GmDrum::KICK),
        (THIRD, GmDrum::SNARE),
    ];
    heard(sound, &notes)
}

fn loudest(samples: &[f32]) -> f32 {
    let mut loudest = 0.0_f32;
    for sample in samples {
        loudest = loudest.max(sample.abs());
    }
    loudest
}

/// The kit in which a setting of the kick is heard: its machine one that shows the setting, its Decay long enough for
/// its hits to run into each other, and the snare of the choke group that the kick's Choke is moved to.
fn kit_for(item: &LayoutItem) -> Data {
    let most_choke = 16;
    let (middle, long_decay) = (64, 110);
    let long = [middle, long_decay, middle, middle, middle];
    let long = long.map(Data::Whole).to_vec();
    let mut sound = with_setting(&a_kit(), SNARE, spec::CHOKE, Data::Whole(most_choke));
    sound = with_setting(&sound, KICK, spec::KNOBS, Data::List(long));
    if let LayoutItem::When(Condition::Is(key, value), _) = item {
        sound = with_setting(&sound, KICK, key, Data::text(value));
    }
    sound
}

/// The values a voice's setting is moved to: for a list of knobs, each knob at each of its ends.
fn moved(setting: &Setting) -> Vec<Data> {
    let Control::Gauges { highest, labels } = setting.control else {
        return values_of(setting.control);
    };
    let middle = 64;
    let mut lists = Vec::new();
    for knob in 0..labels.len() {
        for end in [0, highest] {
            let mut knobs = vec![Data::Whole(middle); labels.len()];
            knobs[knob] = Data::whole(end);
            lists.push(Data::List(knobs));
        }
    }
    lists
}

#[test]
fn every_setting_of_a_voice_changes_the_kit() {
    let layout = oscillator(spec::KIT).map(|part| part.layout);
    let Some(Layout::OneOfList(list)) = layout else {
        panic!("a kit shows one voice at a time");
    };
    for item in list.columns.iter().flat_map(|column| column.items) {
        let setting = setting_of(item).expect("a voice's item is a setting");
        let sound = kit_for(item);
        let before = kick_kick_snare(&sound);
        let mut changes = 0;
        for value in moved(setting) {
            let changed = with_setting(&sound, KICK, setting.key, value);
            if kick_kick_snare(&changed) != before {
                changes += 1;
            }
        }
        assert!(changes > 0, "{} changes nothing", setting.key);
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
    let left_of_open_hat = |played: &Heard| {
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
    let power: f64 = samples
        .iter()
        .map(|sample| f64::from(sample * sample))
        .sum();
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

/// A sound of an engine, with a low-pass filter far down its range in the Filter slot where asked.
fn drums_of(engine: &str, filter: Option<&str>) -> Data {
    let dark_cutoff = 300;
    let mut pairs = vec![(spec::ENGINE, Data::text(engine))];
    if let Some(kind) = filter {
        let filtered = settings(&[
            (spec::TYPE, Data::text(kind)),
            (spec::CUTOFF, Data::Whole(dark_cutoff)),
        ]);
        pairs.push((spec::FILTER, filtered));
    }
    settings(&pairs)
}

/// A kit's filter acts on the whole kit, and a single drum's on each of its hits: with a low cutoff each is darker than
/// with no filter, which is how both start.
#[test]
fn a_kits_and_a_drums_filter_darken_their_hits() {
    for engine in [spec::KIT, spec::DRUM] {
        let open = heard(&drums_of(engine, None), &[(FIRST, GmDrum::SNARE)]);
        let filtered = heard(
            &drums_of(engine, Some(spec::LADDER)),
            &[(FIRST, GmDrum::SNARE)],
        );
        assert!(loudest(&open.left) > SILENT, "{engine} sounds");
        let (bright, dark) = (brightness(&open.left), brightness(&filtered.left));
        let darker = 0.5;
        assert!(dark < darker * bright, "{engine}: {dark} against {bright}");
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
        (spec::ENGINE, Data::text(spec::DRUM)),
        (
            spec::ENVELOPES,
            Data::List(vec![envelope, none.clone(), none]),
        ),
    ];
    let whole = heard(&plain, &[(FIRST, GmDrum::KICK)]);
    let cut = heard(&settings(&enveloped), &[(FIRST, GmDrum::KICK)]);
    let tail = (SECOND * RATE) as usize;
    assert!(
        loudest(&whole.left[tail..]) > SILENT,
        "the hit rings on its own"
    );
    assert!(loudest(&cut.left[tail..]) < loudest(&whole.left[tail..]) / 2.0);
}

/// A kit's Amp acts once on the whole kit: with a saturating Amp, two drums struck together drive it together, so what
/// is heard strays further from the two heard apart added up than with the clean Amp, whose sum strays only as far as
/// the engine's own output protections take a loud sum.
#[test]
fn a_kits_amp_colors_the_whole_kit_at_once() {
    let driven_amp = settings(&[(spec::TYPE, Data::text(spec::TRANSISTOR))]);
    let driven = settings(&[
        (spec::ENGINE, Data::text(spec::KIT)),
        (spec::AMP, driven_amp),
    ]);
    let kick = [(FIRST, GmDrum::KICK)];
    let snare = [(FIRST, GmDrum::SNARE)];
    let both = [(FIRST, GmDrum::KICK), (FIRST, GmDrum::SNARE)];
    let apart_added = |sound: &Data| {
        let (one, other) = (heard(sound, &kick), heard(sound, &snare));
        let added: Vec<f32> = one
            .left
            .iter()
            .zip(&other.left)
            .map(|(a, b)| a + b)
            .collect();
        let together = heard(sound, &both);
        let difference: Vec<f32> = added
            .iter()
            .zip(&together.left)
            .map(|(a, b)| a - b)
            .collect();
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
    let panned = with_setting(&a_kit(), KICK, KitVoiceSetting::PAN, Data::Whole(hard_left));
    let kick = heard(&panned, &[(FIRST, GmDrum::KICK)]);
    assert!(loudest(&kick.right) < SILENT);
    assert!(loudest(&kick.left) > SILENT);
}
