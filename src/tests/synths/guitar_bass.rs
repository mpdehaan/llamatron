// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Guitar's Bass mode as a person plays it: its open strings and the string count its Tuning sets, a line of
//! short notes each stopped at its end, the darker flat winding, the fretless's light rub, slide and vibrato, the ways
//! of playing it, and the keyswitches as in the Electric mode.

use std::ops::RangeInclusive;

use llamatron_core::data::Data;
use llamatron_math::constants::units::PAIR;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::spec::{self, OSCILLATORS};
use llamatron_synthesis::dsp::SECONDS_A_MINUTE;
use llamatron_synthesis::synth::note_details::{LanePlace, NoteMarks, Techniques};
use llamatron_synthesis::synth::oscillators::guitar::constants::{
    ALWAYS_PALM_MUTE, BASS, BASS_PLAYED_WITH, BASS_STRINGS, BASS_TUNING, DROP_D, ELECTRIC, FINGERS,
    FIVE_STRING, FLAT_WOUND, FOUR_STRING, FOUR_STRING_DROP_D, FRETLESS, MUTED_THUMB, MWAH, NAME,
    PICK_POSITION, PLECTRUM, ROUND_WOUND, SLAP, STANDARD, STRINGS_RING, TUNING, WRITTEN,
};
use llamatron_synthesis::synth::oscillators::guitar::PALM_MUTE;
use llamatron_synthesis::synth::oscillators::{frequency_of, REGISTRY};
use llamatron_synthesis::synth::sound::editor;

use crate::synths::guitar_balance::FRETLESS_PLUCKED;
use crate::synths::guitar_lines::{
    between, decibels, highs_of, line_note, pitch_at, placed_line, played_line, played_line_with,
    LineNote, LineTouch, PLAIN_TOUCH, PLAYED_VELOCITY, SIXTEENTH, STEP_TOUCH,
};
use crate::synths::testing::{
    cents, energy_of, instrument, largest_difference, pitch_near, placed_marks, slot_named, sound,
    text, whole, LEAST_CHANGE,
};

/// E1, the open low E string of a four-string bass, and B0, the open low B of a five-string.
const LOW_E: f64 = 28.0;
const LOW_B: f64 = 23.0;
/// How long a single note is held and how long it is played, in seconds.
const HELD_SECONDS: f64 = 1.2;
const PLAYED_SECONDS: f64 = 1.5;
/// How long after a note's end its level is read, and over how long, in seconds; how far it must have fallen. A finger
/// eases off a heavy string over 30 ms and then takes 300 dB a second from it.
const STOPPED_AFTER: f64 = 0.100;
const LEVEL_WINDOW: f64 = 0.010;
const STOPPED_DECIBELS: f64 = 19.0;
/// How far a rest must be below the notes, in decibels, read from 220 ms into it.
const REST_FROM: f64 = 0.220;
const SILENT_DECIBELS: f64 = 40.0;
/// How many times the largest sample-to-sample step in the 20 ms before a note's end the step across its end may be.
const CLICK_WINDOW: f64 = 0.020;
const CLICK_MARGIN: f64 = 2.0;
/// When a note's highs are read, in seconds.
const HIGHS_FROM: f64 = 0.2;
const HIGHS_TO: f64 = 0.5;
/// A note's attack, in seconds.
const ATTACK_TO: f64 = 0.030;
/// The pluck itself, its first 10 ms, in seconds.
const PLUCK_TO: f64 = 0.010;
/// The fretless's slide, in sixteenths of its line: a note on the G string's fifth fret gliding into the seventh.
const SLID_FROM: f64 = 48.0;
const SLID_TO: f64 = 50.0;
/// When the slide is read after the second note starts: during it and after it, in sixteenths at the song's tempo;
/// the tempos it is read at, in quarter notes a minute; and sixteenths a quarter note.
const SLIDING_AT: f64 = 0.5;
const SLID_AT: f64 = 1.6;
const SLIDE_TEMPOS: [i64; 2] = [60, 160];
const SIXTEENTHS_A_QUARTER: f64 = 4.0;
/// A fretless note stopped high on the G string, long enough for its vibrato, and the windows its pitch is read in:
/// before the vibrato, and at its crest and trough once it is in, in seconds.
const VIBRATO_NOTE: f64 = 55.0;
const STEADY_AT: [f64; 2] = [0.12, 0.22];
const CREST_AT: f64 = 0.75;
const TROUGH_AT: f64 = 0.65;
/// How steady a note before its vibrato must be, and how far its vibrato swings crest to trough, in cents: the string's
/// stretch after the pluck still dying down a little before the vibrato.
const STEADY_CENTS: f64 = 6.0;
const LEAST_SWING_CENTS: f64 = 12.0;
const MOST_SWING_CENTS: f64 = 26.0;
/// How near a slide's end the pitch must be, in cents.
const ARRIVED_CENTS: f64 = 10.0;
/// When a held note's pitch is read, in seconds, and how near its note it must be, in cents: nearer it than either
/// neighboring note, a plucked string's stretch raising it a little.
const SETTLED_FROM: f64 = 0.8;
const SETTLED_TO: f64 = 1.1;
const IN_TUNE_CENTS: f64 = 50.0;
/// Mwah at none, at its start and at its most, in percent.
const NO_MWAH: i128 = 0;
const GENTLE_MWAH: i128 = 35;
const MOST_MWAH: i128 = 100;
/// How close the gentle contact's highs are to the fingertip alone's, and how much more the most Mwah has, in dB.
const GENTLE_WITHIN_DECIBELS: f64 = 2.0;
const MORE_BUZZ_DECIBELS: f64 = 2.0;
/// How much brighter a plectrum's attack is than a fingertip's, a slap's than fingers', and how much darker and
/// quieter a muted thumb is late in its note, in dB.
const BRIGHTER_DECIBELS: f64 = 3.0;
const SHARPER_DECIBELS: f64 = 1.5;
const MUTED_DECIBELS: f64 = 6.0;
/// The G string, and the A string of a four-string and of a five-string bass.
const G_STRING: usize = 3;
const A_ON_FOUR: usize = 1;
const A_ON_FIVE: usize = 2;
/// G1, a note fretted on the E string.
const LOW_G: f64 = 31.0;
/// A quarter and a half, in sixteenths, and the rest of the sixteenths line, from its start to its end.
const QUARTER: i128 = 4;
const HALF: i128 = 8;
const REST_START: i128 = 4;
const REST_END: i128 = 6;
/// Where the bass's first preset plucks, and its five-string one, in millimeters from the bridge.
const BASS_PICK_POSITION: i128 = 60;
const FIVE_STRING_PLUCKED: i128 = 140;
/// A hard and a soft pluck, from 0 to 1; the windows a held note's pitch is read in, just after the pluck and late,
/// in seconds; and how far a hard pluck may raise a note over a soft one, in cents (4405 A).
const HARD_VELOCITY: f64 = 0.9;
const SOFT_VELOCITY: f64 = 0.1;
const RISE_READ_IN: [(f64, f64); 2] = [(0.05, 0.35), (0.8, 1.1)];
const FEW_CENTS: f64 = 4.0;
/// The names of the bass's slap and pop techniques, as its Keyswitch Map shows them.
const SLAP_NAME: &str = "Slap";
const POP_NAME: &str = "Pop";
/// The first column's heading in Bass mode and in Electric mode.
const BASS_HEADING: &str = "BASS";
const GUITAR_HEADING: &str = "GUITAR";

/// A Guitar sound in Bass mode with some of its own settings.
fn bass(settings: &[(&str, Data)]) -> Instrument {
    bass_plucked_at(BASS_PICK_POSITION, settings)
}

/// The same plucked at a place, in millimeters from the bridge.
fn bass_plucked_at(place: i128, settings: &[(&str, Data)]) -> Instrument {
    let mut pairs =
        vec![(spec::TYPE, text(NAME)), (spec::MODE, text(BASS)), (PICK_POSITION, whole(place))];
    pairs.extend(settings.iter().cloned());
    instrument(sound(&[(OSCILLATORS, sound(&pairs))]))
}

/// A fretless bass plucked where the fretless presets are, with some of its settings.
fn fretless_bass(settings: &[(&str, Data)]) -> Instrument {
    let fretless = [(FRETLESS, Data::Bool(true))];
    bass_plucked_at(FRETLESS_PLUCKED, &[&fretless[..], settings].concat())
}

/// What one note plays, held for HELD_SECONDS.
fn played_note(played: &Instrument, pitch: f64) -> Vec<f32> {
    played_note_with(played, pitch, PLAIN_TOUCH)
}

/// What one note plays with a touch, held for HELD_SECONDS.
fn played_note_with(played: &Instrument, pitch: f64, touch: LineTouch) -> Vec<f32> {
    let held = (HELD_SECONDS / SIXTEENTH) as i128;
    played_line_with(played, &[line_note(pitch, 0, held)], PLAYED_SECONDS, touch)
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

#[test]
fn drop_d_plays_its_low_d_on_its_lowest_string_where_a_four_string_bass_is_silent() {
    let low_d = 26.0;
    let drop_d = bass(&[(BASS_TUNING, text(FOUR_STRING_DROP_D))]);
    assert_eq!(
        placed_marks(&drop_d, low_d, NoteMarks::default()).style.place,
        Some(LanePlace::new(0, 0))
    );
    assert!(energy_of(&played_note(&drop_d, low_d)) > 0.0);
    assert_eq!(energy_of(&played_note(&bass(&[]), low_d)), 0.0);
}

/// The suggested range of an instrument's Guitar, by MIDI number.
fn suggested_range(played: &Instrument) -> Option<RangeInclusive<u8>> {
    let entry = REGISTRY.iter().find(|entry| entry.name == NAME);
    (entry?.suggested_range)(&Sound::of(played).part(OSCILLATORS))
}

/// The suggested ranges of the bass in its three tunings, from its open low E, D and B to its G string's twenty-second
/// fret, and of the guitar in standard and drop D tuning, from its open low E and D to its high E string's.
const FOUR_STRING_RANGE: RangeInclusive<u8> = 28..=65;
const DROP_D_BASS_RANGE: RangeInclusive<u8> = 26..=65;
const FIVE_STRING_RANGE: RangeInclusive<u8> = 23..=65;
const STANDARD_RANGE: RangeInclusive<u8> = 40..=86;
const DROP_D_GUITAR_RANGE: RangeInclusive<u8> = 38..=86;

#[test]
fn the_suggested_range_runs_from_the_lowest_open_string_to_the_top_strings_last_fret() {
    let guitar = |tuning: &str| {
        let pairs = [(spec::TYPE, text(NAME)), (TUNING, text(tuning))];
        instrument(sound(&[(OSCILLATORS, sound(&pairs))]))
    };
    let cases = [
        (bass(&[]), FOUR_STRING_RANGE),
        (bass(&[(BASS_TUNING, text(FOUR_STRING_DROP_D))]), DROP_D_BASS_RANGE),
        (bass(&[(BASS_TUNING, text(FIVE_STRING))]), FIVE_STRING_RANGE),
        (guitar(STANDARD), STANDARD_RANGE),
        (guitar(DROP_D), DROP_D_GUITAR_RANGE),
    ];
    for (played, range) in cases {
        assert_eq!(suggested_range(&played), Some(range));
    }
}

#[test]
fn the_open_a_string_is_heard_by_the_pickup_half_its_string_count_puts_it_under() {
    let open_a = 33.0;
    let four = bass(&[]);
    let five = bass(&[(BASS_TUNING, text(FIVE_STRING))]);
    assert_eq!(
        placed_marks(&four, open_a, NoteMarks::default()).style.place,
        Some(LanePlace::new(A_ON_FOUR, 0))
    );
    assert_eq!(
        placed_marks(&five, open_a, NoteMarks::default()).style.place,
        Some(LanePlace::new(A_ON_FIVE, 0))
    );
    let (on_four, on_five) = (played_note(&four, open_a), played_note(&five, open_a));
    assert!(
        largest_difference(&on_four, &on_five) > LEAST_CHANGE as f32,
        "the halves hear the string apart"
    );
}

/// A funk line of sixteenths on E, G and A with a rest of two sixteenths after the fourth note.
fn sixteenths_line() -> Vec<LineNote> {
    let pitches = [LOW_E, 31.0, 33.0, 31.0, LOW_E, 33.0, 35.0, LOW_E];
    let starts = [0, 1, 2, 3, 6, 7, 8, 9];
    pitches.iter().zip(starts).map(|(pitch, start)| line_note(*pitch, start, start + 1)).collect()
}

#[test]
fn each_sixteenth_stops_at_its_end_rests_are_silent_and_no_end_clicks() {
    let line = sixteenths_line();
    let last_end = line.last().map_or(0, |note| note.end);
    let as_written = bass(&[(STRINGS_RING, text(WRITTEN))]);
    let playing = played_line(&as_written, &line, last_end as f64 * SIXTEENTH + SIXTEENTH);
    let level = |from: f64| energy_of(between(&playing, from, from + LEVEL_WINDOW));
    for note in &line {
        let end = note.end as f64 * SIXTEENTH;
        let next_starts = line.iter().any(|other| other.start == note.end);
        if next_starts {
            continue;
        }
        let fallen = decibels(level(end - LEVEL_WINDOW), level(end + STOPPED_AFTER));
        assert!(fallen >= STOPPED_DECIBELS, "the note ending at {end} s fell {fallen} dB");
        let steps = |from: f64, to: f64| {
            let window = between(&playing, from, to);
            window.windows(PAIR).map(|pair| (pair[1] - pair[0]).abs()).fold(0.0f32, f32::max)
        };
        let before = steps(end - CLICK_WINDOW, end);
        let across = steps(end, end + CLICK_WINDOW);
        assert!(
            across <= before * CLICK_MARGIN as f32,
            "a click at {end} s: {across} against {before}"
        );
    }
    let rest = (REST_START as f64 * SIXTEENTH, REST_END as f64 * SIXTEENTH);
    let notes = energy_of(between(&playing, 0.0, rest.0)) / rest.0;
    let resting =
        energy_of(between(&playing, rest.0 + REST_FROM, rest.1)) / (rest.1 - rest.0 - REST_FROM);
    let under = decibels(notes, resting);
    assert!(under >= SILENT_DECIBELS, "the rest is only {under} dB under the notes");
}

#[test]
fn flat_wound_strings_are_darker_than_round_wound_soon_after_the_pluck() {
    let highs = |set: &str| {
        let playing = played_note(&bass(&[(BASS_STRINGS, text(set))]), LOW_E);
        let held = between(&playing, HIGHS_FROM, HIGHS_TO);
        highs_of(held) / energy_of(held)
    };
    let (round, flat) = (highs(ROUND_WOUND), highs(FLAT_WOUND));
    assert!(flat < round, "flat wound {flat} against round wound {round}");
}

/// The highs of a fretless's stopped note at a Mwah, as a share of its whole, over its first half second, at the touch
/// of a step with no velocity typed.
fn fretless_highs(mwah: i128) -> f64 {
    let fretless = fretless_bass(&[(MWAH, whole(mwah))]);
    let playing = played_note_with(&fretless, VIBRATO_NOTE, STEP_TOUCH);
    let early = between(&playing, 0.0, HIGHS_TO);
    highs_of(early) / energy_of(early)
}

#[test]
fn a_fretless_at_its_starting_mwah_adds_only_a_light_rub_and_more_mwah_buzzes_more() {
    let (alone, gentle, most) =
        (fretless_highs(NO_MWAH), fretless_highs(GENTLE_MWAH), fretless_highs(MOST_MWAH));
    assert!(gentle != alone, "the board touches the string at the starting Mwah");
    let apart = decibels(gentle, alone).abs();
    assert!(
        apart < GENTLE_WITHIN_DECIBELS,
        "the starting Mwah is {apart} dB from the fingertip alone"
    );
    let more = decibels(most, gentle);
    assert!(more >= MORE_BUZZ_DECIBELS, "the most Mwah buzzes only {more} dB more");
}

#[test]
fn a_fretless_slides_into_a_note_a_glide_runs_into_over_a_sixteenth_at_the_songs_tempo() {
    let fretless = fretless_bass(&[]);
    let first = LineNote { glide: true, ..line_note(SLID_FROM, 0, QUARTER) };
    let line = [first, line_note(SLID_TO, QUARTER, HALF)];
    let marks = placed_line(&fretless, &line);
    assert!(marks[1].style.slid, "the second note is reached by sliding");
    assert_eq!(marks[1].style.place.map(LanePlace::lane), Some(G_STRING));
    let second = QUARTER as f64 * SIXTEENTH;
    let target = frequency_of(SLID_TO);
    for tempo in SLIDE_TEMPOS {
        let touch = LineTouch { tempo, ..PLAIN_TOUCH };
        let playing = played_line_with(&fretless, &line, (HALF + 1) as f64 * SIXTEENTH, touch);
        let sixteenth = SECONDS_A_MINUTE / tempo as f64 / SIXTEENTHS_A_QUARTER;
        let sliding = pitch_at(&playing, second + SLIDING_AT * sixteenth, target);
        let arrived = pitch_at(&playing, second + SLID_AT * sixteenth, target);
        let after = cents(arrived, target);
        assert!(after.abs() < ARRIVED_CENTS, "at {tempo}, after the slide it is {after} cents off");
        let during = cents(sliding, target);
        assert!(
            during < -ARRIVED_CENTS && sliding > frequency_of(SLID_FROM),
            "at {tempo}, while sliding it is {during} cents off"
        );
    }
}

#[test]
fn a_long_fretless_note_gains_a_vibrato_of_about_ten_cents_each_way_from_three_tenths_of_a_second()
{
    let fretless = fretless_bass(&[]);
    let playing = played_note(&fretless, VIBRATO_NOTE);
    let hertz = frequency_of(VIBRATO_NOTE);
    let steady =
        cents(pitch_at(&playing, STEADY_AT[1], hertz), pitch_at(&playing, STEADY_AT[0], hertz));
    assert!(steady.abs() < STEADY_CENTS, "before the vibrato the note moves {steady} cents");
    let swing = cents(pitch_at(&playing, CREST_AT, hertz), pitch_at(&playing, TROUGH_AT, hertz));
    assert!(
        (LEAST_SWING_CENTS..=MOST_SWING_CENTS).contains(&swing),
        "the vibrato swings {swing} cents"
    );
}

/// The highs of a stopped note played some way, as a share of its whole, between two times.
fn highs_played(played_with: &str, (from, to): (f64, f64)) -> f64 {
    let playing = played_note(&bass(&[(BASS_PLAYED_WITH, text(played_with))]), SLID_FROM);
    let window = between(&playing, from, to);
    highs_of(window) / energy_of(window)
}

#[test]
fn a_plectrum_attacks_brighter_than_fingers() {
    let attack = (0.0, PLUCK_TO);
    let brighter = decibels(highs_played(PLECTRUM, attack), highs_played(FINGERS, attack));
    assert!(brighter >= SHARPER_DECIBELS, "the plectrum is only {brighter} dB brighter");
}

#[test]
fn a_slapped_low_note_thumps_and_buzzes_on_the_frets() {
    let slapped = |played_with: &str| {
        let playing = played_note(&bass(&[(BASS_PLAYED_WITH, text(played_with))]), LOW_G);
        let window = between(&playing, 0.0, HIGHS_TO);
        (highs_of(window) / energy_of(window), energy_of(between(&playing, 0.0, ATTACK_TO)))
    };
    let ((slap_highs, slap_attack), (finger_highs, finger_attack)) =
        (slapped(SLAP), slapped(FINGERS));
    let brighter = decibels(slap_highs, finger_highs);
    assert!(brighter >= BRIGHTER_DECIBELS, "the slap buzzes only {brighter} dB brighter");
    assert!(slap_attack > finger_attack, "the slap thumps louder than fingers");
}

#[test]
fn a_muted_thumb_is_shorter_and_darker_than_fingers() {
    let late = |played_with: &str| {
        let playing = played_note(&bass(&[(BASS_PLAYED_WITH, text(played_with))]), SLID_FROM);
        energy_of(between(&playing, HIGHS_FROM, HIGHS_TO))
    };
    let quieter = decibels(late(FINGERS), late(MUTED_THUMB));
    assert!(
        quieter >= MUTED_DECIBELS,
        "the muted thumb is only {quieter} dB quieter late in its note"
    );
    let darker =
        highs_played(MUTED_THUMB, (0.0, HIGHS_FROM)) < highs_played(FINGERS, (0.0, HIGHS_FROM));
    assert!(darker, "the muted thumb is darker");
}

#[test]
fn the_palm_mute_keyswitch_darkens_a_bass_note_as_on_the_electric_guitar() {
    let played = bass(&[]);
    let muted = Techniques::default().with(PALM_MUTE);
    let note = |techniques: Techniques| {
        let line = [LineNote { techniques, ..line_note(SLID_FROM, 0, HALF) }];
        let playing = played_line(&played, &line, PLAYED_SECONDS);
        let window = between(&playing, HIGHS_FROM, HIGHS_TO);
        highs_of(window)
    };
    assert!(note(muted) < note(Techniques::default()), "a palm-muted note is darker");
}

/// A note held for a half, marked with techniques, as a bass plays it.
fn marked_note(played: &Instrument, pitch: f64, techniques: Techniques) -> Vec<f32> {
    let line = [LineNote { techniques, ..line_note(pitch, 0, HALF) }];
    played_line(played, &line, PLAYED_SECONDS)
}

#[test]
fn a_note_marked_slap_or_pop_is_slapped_or_popped_whatever_played_with_says() {
    let fingerstyle = bass(&[(BASS_PLAYED_WITH, text(FINGERS))]);
    let slapping = bass(&[(BASS_PLAYED_WITH, text(SLAP))]);
    let (slap, pop) = (slot_named(&fingerstyle, SLAP_NAME), slot_named(&fingerstyle, POP_NAME));
    for (pitch, slot) in [(LOW_G, slap), (LOW_G, pop), (SLID_FROM, slap), (SLID_FROM, pop)] {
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

#[test]
fn always_palm_mute_mutes_every_note_as_the_palm_mute_keyswitch_does() {
    let muted = Techniques::default().with(PALM_MUTE);
    for mode in [BASS, ELECTRIC] {
        let guitar = |settings: &[(&str, Data)]| {
            let mut pairs = vec![(spec::TYPE, text(NAME)), (spec::MODE, text(mode))];
            pairs.extend(settings.iter().cloned());
            instrument(sound(&[(OSCILLATORS, sound(&pairs))]))
        };
        let (switched, plain_guitar) =
            (guitar(&[(ALWAYS_PALM_MUTE, Data::Bool(true))]), guitar(&[]));
        let always = marked_note(&switched, SLID_FROM, Techniques::default());
        assert_eq!(always, marked_note(&plain_guitar, SLID_FROM, muted), "{mode}");
        let plain = marked_note(&plain_guitar, SLID_FROM, Techniques::default());
        assert!(largest_difference(&always, &plain) > LEAST_CHANGE as f32, "{mode}");
    }
}

#[test]
fn a_hard_pluck_raises_a_bass_note_only_a_few_cents_over_a_soft_one() {
    let mut risen = Vec::new();
    let plucked =
        [(LOW_E, FOUR_STRING, BASS_PICK_POSITION), (LOW_B, FIVE_STRING, FIVE_STRING_PLUCKED)];
    for (pitch, tuning, place) in plucked {
        let played = bass_plucked_at(place, &[(BASS_TUNING, text(tuning))]);
        let hertz = frequency_of(pitch);
        let pitch_in = |velocity: f64, (from, to): (f64, f64)| {
            let touch = LineTouch { velocity, ..PLAIN_TOUCH };
            let held = (HELD_SECONDS / SIXTEENTH) as i128;
            let line = [line_note(pitch, 0, held)];
            let playing = played_line_with(&played, &line, PLAYED_SECONDS, touch);
            pitch_near(between(&playing, from, to), hertz)
        };
        for velocity in [PLAYED_VELOCITY, HARD_VELOCITY] {
            for window in RISE_READ_IN {
                let rise = cents(pitch_in(velocity, window), pitch_in(SOFT_VELOCITY, window));
                risen.push((pitch, velocity, window.0, rise));
            }
        }
    }
    let far = risen.iter().any(|(_, _, _, rise)| rise.abs() >= FEW_CENTS);
    assert!(!far, "pitch, velocity, from, cents over a soft pluck: {risen:?}");
}

/// The heading of the first column a Guitar's tab shows in a mode.
fn first_heading(mode: &str) -> Option<String> {
    let spec = sound(&[(spec::TYPE, text(NAME)), (spec::MODE, text(mode))]);
    let editor = editor(OSCILLATORS, NAME)?;
    let columns = (editor.columns)(&spec, &Data::Null);
    columns.into_iter().find_map(|column| column.heading).map(|heading| heading.text(""))
}

#[test]
fn the_first_column_is_headed_bass_in_bass_mode_and_guitar_in_electric_mode() {
    assert_eq!(first_heading(BASS).as_deref(), Some(BASS_HEADING));
    assert_eq!(first_heading(ELECTRIC).as_deref(), Some(GUITAR_HEADING));
}
