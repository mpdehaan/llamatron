// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Guitar's Bass mode as a person plays it: its open strings and the string count its Tuning sets, and a note marked
//! Slap or Pop.

use llamatron_core::data::Data;
use llamatron_synthesis::constants::spec::{self, OSCILLATORS};
use llamatron_synthesis::synth::note_details::{LanePlace, NoteMarks, Techniques};
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_synthesis::synth::oscillators::guitar::constants::{
    BASS, BASS_PLAYED_WITH, BASS_TUNING, FINGERS, FIVE_STRING, NAME, PICK_POSITION, SLAP,
};
use llamatron_tests_sets::instruments::slot_named;
use llamatron_tests_sound::played_instrument::PlayedInstrument;
use llamatron_tests_sound::synth_playing::{
    cents, energy_of, instrument, largest_difference, pitch_near, placed_marks, sound, text, whole,
    LEAST_CHANGE,
};

use crate::synths::guitar_lines::{between, highs_of, line_note, played_line, LineNote, SIXTEENTH};

/// E1, the open low E string of a four-string bass, B0, the open low B of a five-string, G1, fretted on the E string,
/// and C3, high on the G string.
const LOW_E: f64 = 28.0;
const LOW_B: f64 = 23.0;
const LOW_G: f64 = 31.0;
const HIGH_C: f64 = 48.0;
/// How long a single note is held and how long it is played, in seconds, and a half, in sixteenths.
const HELD_SECONDS: f64 = 1.2;
const PLAYED_SECONDS: f64 = 1.5;
const HALF: i128 = 8;
/// When a note's highs are read, in seconds.
const HIGHS_FROM: f64 = 0.2;
const HIGHS_TO: f64 = 0.5;
/// When a held note's pitch is read, in seconds, and how near its note it must be, in cents: nearer it than either
/// neighboring note, a plucked string's stretch raising it a little.
const SETTLED_FROM: f64 = 0.8;
const SETTLED_TO: f64 = 1.1;
const IN_TUNE_CENTS: f64 = 50.0;
/// Where the bass's first preset plucks, in millimeters from the bridge.
const BASS_PICK_POSITION: i128 = 60;
/// The names of the bass's slap and pop techniques, as its Keyswitch Map shows them.
const SLAP_NAME: &str = "Slap";
const POP_NAME: &str = "Pop";

/// A Guitar sound in Bass mode with some of its own settings.
fn bass(settings: &[(&str, Data)]) -> PlayedInstrument {
    let mut pairs = vec![
        (spec::TYPE, text(NAME)),
        (spec::MODE, text(BASS)),
        (PICK_POSITION, whole(BASS_PICK_POSITION)),
    ];
    pairs.extend(settings.iter().cloned());
    instrument(sound(&[(OSCILLATORS, sound(&pairs))]))
}

/// What one note plays, held for HELD_SECONDS.
fn played_note(played: &PlayedInstrument, pitch: f64) -> Vec<f32> {
    let held = (HELD_SECONDS / SIXTEENTH) as i128;
    played_line(played, &[line_note(pitch, 0, held)], PLAYED_SECONDS)
}

#[test]
fn a_bass_plays_e1_on_its_open_low_e_string_a_low_round_note() {
    let played = bass(&[]);
    let marks = placed_marks(&played, LOW_E, NoteMarks::default());
    assert_eq!(marks.style.place, Some(LanePlace::new(0, 0)));
    let playing = played_note(&played, LOW_E);
    let heard = pitch_near(between(&playing, SETTLED_FROM, SETTLED_TO), frequency_of(LOW_E));
    assert!(cents(heard, frequency_of(LOW_E)).abs() < IN_TUNE_CENTS, "E1 sounds at {heard} Hz");
    let held = between(&playing, HIGHS_FROM, HIGHS_TO);
    assert!(highs_of(held) < energy_of(held), "a round note is mostly its low partials");
}

#[test]
fn a_five_string_bass_plays_b0_on_its_open_b_string_and_a_four_string_bass_is_silent_there() {
    let five = bass(&[(BASS_TUNING, text(FIVE_STRING))]);
    let marks = placed_marks(&five, LOW_B, NoteMarks::default());
    assert_eq!(marks.style.place, Some(LanePlace::new(0, 0)));
    let held = played_note(&five, LOW_B);
    let heard = pitch_near(between(&held, SETTLED_FROM, SETTLED_TO), frequency_of(LOW_B));
    assert!(cents(heard, frequency_of(LOW_B)).abs() < IN_TUNE_CENTS, "B0 sounds at {heard} Hz");
    let four = bass(&[]);
    assert_eq!(placed_marks(&four, LOW_B, NoteMarks::default()).style.place, None);
    assert_eq!(energy_of(&played_note(&four, LOW_B)), 0.0);
}

/// A note held for a half, marked with techniques, as a bass plays it.
fn marked_note(played: &PlayedInstrument, pitch: f64, techniques: Techniques) -> Vec<f32> {
    let line = [LineNote { techniques, ..line_note(pitch, 0, HALF) }];
    played_line(played, &line, PLAYED_SECONDS)
}

#[test]
fn a_note_marked_slap_or_pop_is_slapped_or_popped_whatever_played_with_says() {
    let fingerstyle = bass(&[(BASS_PLAYED_WITH, text(FINGERS))]);
    let slapping = bass(&[(BASS_PLAYED_WITH, text(SLAP))]);
    let (slap, pop) = (slot_named(&fingerstyle, SLAP_NAME), slot_named(&fingerstyle, POP_NAME));
    for (pitch, slot) in [(LOW_G, slap), (LOW_G, pop), (HIGH_C, slap), (HIGH_C, pop)] {
        let marked = Techniques::default().with(slot);
        let on_fingers = marked_note(&fingerstyle, pitch, marked);
        assert_eq!(on_fingers, marked_note(&slapping, pitch, marked), "{pitch}, slot {slot}");
        let plain = marked_note(&fingerstyle, pitch, Techniques::default());
        let differs = largest_difference(&on_fingers, &plain) > LEAST_CHANGE as f32;
        assert!(differs, "{pitch}, slot {slot}");
    }
    let low = |slot: usize| marked_note(&slapping, LOW_G, Techniques::default().with(slot));
    let differs = largest_difference(&low(slap), &low(pop)) > LEAST_CHANGE as f32;
    assert!(differs, "a pop is not a slap");
}
