// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A step's keyswitch slot on a Guitar track marks its note with the Guitar's technique of that slot, heard in the WAV
//! export.

use llamatron_core::data::Data;
use llamatron_math::constants::units::PAIR;
use llamatron_midi::NOTE_ON;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::realtime::timeline::{song_timeline, TimelineEvent};
use llamatron_synthesis::constants::spec::{OSCILLATORS, TYPE};
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_synthesis::synth::oscillators::guitar::constants::{BEND_AMOUNT, NAME};
use llamatron_synthesis::synth::oscillators::guitar::BEND;
use llamatron_tests_sets::exported_sound::exported_set;
use llamatron_tests_sets::instruments::built_in;
use llamatron_tests_sets::scenarios::{midi_device, pattern_of, rendered, song_of_pattern};
use llamatron_tests_sets::{exported_track_id, test_names};
use llamatron_tests_sound::sounds::settings;
use llamatron_tests_sound::synth_playing::{energy_of_bin, RATE};

/// The bar's steps: the scale's first degree, middle C, then rests that let it ring.
const STEPS: [Option<i64>; 4] = [Some(1), None, None, None];
const MIDDLE_C: f64 = 60.0;
/// When a bent note's pitch is read after it starts, in seconds, once the bend is done; and a half step and a whole step,
/// in semitones.
const BENT_FROM: f64 = 0.3;
const BENT_TO: f64 = 0.45;
const HALF_STEP_UP: f64 = 1.0;
const WHOLE_STEP_UP: f64 = 2.0;
/// A half step, as Bend amount stores it, in cents.
const HALF_STEP_CENTS: i64 = 100;

/// A song whose one track, a Guitar with some of its own settings, plays middle C on its first step with the keyswitch
/// slot of a bend, the rest of the bar silent.
fn bent_song(own: &[(&str, Data)]) -> Setlist {
    let mut bar = pattern_of(&STEPS, &[]);
    let switched = Data::List(vec![Data::whole(BEND as i64)]);
    bar.set_value(PatternRowWords::KEYSWITCH, 0, Some(switched)).expect("the keyswitch");
    let mut pairs = vec![(TYPE, Data::text(NAME))];
    pairs.extend(own.iter().cloned());
    song_of_pattern(bar, TrackType::Normal, built_in(settings(&[(OSCILLATORS, settings(&pairs))])))
}

/// When the first note the song sends the Guitar starts, its keyswitch notes left out, in seconds.
fn first_note_seconds(set: &Setlist) -> f64 {
    let grid = rendered(set);
    let track = exported_track_id(&grid, test_names::LEAD);
    let timeline = song_timeline(&grid, &[(track, midi_device())]).expect("the timeline");
    let is_note = |event: &&TimelineEvent| event.kind == i64::from(NOTE_ON) && !event.switch;
    timeline.iter().find(is_note).expect("a note").seconds
}

/// The bent note of a song's WAV export once its bend is done: its rate, and one channel's samples.
struct BentNote {
    rate: f64,
    samples: Vec<f64>,
}

impl BentNote {
    /// The bent note of a Guitar with some of its own settings.
    fn new(own: &[(&str, Data)]) -> BentNote {
        let set = bent_song(own);
        let start = first_note_seconds(&set);
        let (rate, samples) = exported_set(&set);
        let rate = f64::from(rate);
        let frame = |seconds: f64| ((start + seconds) * rate) as usize * PAIR;
        let read = &samples[frame(BENT_FROM)..frame(BENT_TO)];
        BentNote { rate, samples: read.iter().step_by(PAIR).copied().collect() }
    }

    /// Its energy at middle C raised some semitones: the frequency given to the bin, which reads samples at the tests'
    /// rate, scaled to the export's.
    fn energy_above(&self, semitones: f64) -> f64 {
        energy_of_bin(&self.samples, frequency_of(MIDDLE_C + semitones) * RATE / self.rate)
    }
}

#[test]
fn a_step_marked_bend_rises_by_the_guitars_bend_amount() {
    let whole = BentNote::new(&[]);
    assert!(whole.energy_above(WHOLE_STEP_UP) > whole.energy_above(HALF_STEP_UP));
    let half = BentNote::new(&[(BEND_AMOUNT, Data::whole(HALF_STEP_CENTS))]);
    assert!(half.energy_above(HALF_STEP_UP) > half.energy_above(WHOLE_STEP_UP));
}
