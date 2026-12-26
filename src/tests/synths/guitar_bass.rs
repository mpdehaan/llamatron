// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Guitar's Bass mode as a person plays it: its open strings and the string count its Tuning sets, a line of
//! short notes each stopped at its end, the darker flat winding, the fretless's light rub, slide and vibrato, the ways
//! of playing it, and the keyswitches as in the Electric mode.

use llamatron_backend::constants::wire::event::{NOTE_OFF, NOTE_ON};
use llamatron_backend::engine::EngineEvent;
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::constants::units::PAIR;
use llamatron_math::Rational;
use llamatron_model::objects::instrument::named_keyswitch::{
    NamedKeyswitch, NAME as KEYSWITCH_NAME,
};
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::spec::{self, OSCILLATORS};
use llamatron_synthesis::dsp::{
    CENTS_A_SEMITONE, DECIBELS_A_DECADE, MAX_VELOCITY, SECONDS_A_MINUTE, SEMITONES_AN_OCTAVE,
};
use llamatron_synthesis::synth::note_details::{
    LanePlace, NoteMarks, NoteStyle, NoteToPlace, Techniques,
};
use llamatron_synthesis::synth::oscillators::guitar::constants::{
    ALWAYS_PALM_MUTE, BASS, BASS_PLAYED_WITH, BASS_STRINGS, BASS_TUNING, ELECTRIC, FINGERS,
    FIVE_STRING, FLAT_WOUND, FOUR_STRING, FOUR_STRING_DROP_D, FRETLESS, MUTED_THUMB, MWAH, NAME,
    PICK_POSITION, PLECTRUM, ROUND_WOUND, SLAP,
};
use llamatron_synthesis::synth::oscillators::guitar::PALM_MUTE;
use llamatron_synthesis::synth::oscillators::{frequency_of, NotePlacer};
use llamatron_synthesis::synth::sound::editor;

use crate::synths::edited_effects::tempo_at;
use crate::synths::testing::{
    energy_of, engine_of, instrument, largest_difference, placed_marks, rendered, sound, struck,
    text, whole, LEAST_CHANGE, RATE,
};

/// E1, the open low E string of a four-string bass, and B0, the open low B of a five-string.
const LOW_E: f64 = 28.0;
const LOW_B: f64 = 23.0;
/// How long a single note is held and how long it is played, in seconds.
const HELD_SECONDS: f64 = 1.2;
const PLAYED_SECONDS: f64 = 1.5;
/// The tempo the lines are played at, in quarter notes a minute, and a sixteenth at it, in seconds.
const LINE_TEMPO: i64 = 100;
const SIXTEENTH: f64 = 0.15;
/// Sixteenths in a whole note.
const SIXTEENTHS: i128 = 16;
/// How long after a note's end its level is read, and over how long, in seconds; how far it must have fallen.
const STOPPED_AFTER: f64 = 0.030;
const LEVEL_WINDOW: f64 = 0.010;
const STOPPED_DECIBELS: f64 = 20.0;
/// How far a rest must be below the notes, in decibels, read from 60 ms into it.
const REST_FROM: f64 = 0.060;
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
const PITCH_WINDOW: f64 = 0.050;
/// The band-pass's sharpness, and how many cycles of its frequency it is left to settle before it is read.
const BAND_Q: f64 = 2.0;
const SETTLING_CYCLES: usize = 2;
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
/// How far from a frequency's period its pitch is searched for, as a share of it.
const SEARCHED_SHARE: f64 = 0.03;
/// How hard each note is played, from 0 to 1: a medium touch, so that a hard pluck's stretch of the string does not
/// raise its pitch.
const PLAYED_VELOCITY: f64 = 0.6;
/// Where the bass's presets pluck, in millimeters from the bridge.
const BASS_PICK_POSITION: i128 = 140;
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
    let mut pairs = vec![
        (spec::TYPE, text(NAME)),
        (spec::MODE, text(BASS)),
        (PICK_POSITION, whole(BASS_PICK_POSITION)),
    ];
    pairs.extend(settings.iter().cloned());
    instrument(sound(&[(OSCILLATORS, sound(&pairs))]))
}

/// One note of a line: its pitch, its start and end in sixteenths, whether it glides into the next, and its
/// techniques.
#[derive(Clone, Copy)]
struct LineNote {
    pitch: f64,
    start: i128,
    end: i128,
    glide: bool,
    techniques: Techniques,
}

/// A plain note of a line.
fn line_note(pitch: f64, start: i128, end: i128) -> LineNote {
    LineNote { pitch, start, end, glide: false, techniques: Techniques::default() }
}

/// The marks each note of a line is sent with, placed by the instrument's own placing as a clip's notes are.
fn placed_line(played: &Instrument, line: &[LineNote]) -> Vec<NoteMarks> {
    let to_place = |note: &LineNote| NoteToPlace {
        start: Rational::new(note.start, SIXTEENTHS),
        end: Rational::new(note.end, SIXTEENTHS),
        pitch: note.pitch as i64,
        marks: NoteMarks {
            glide: note.glide,
            style: NoteStyle { techniques: note.techniques, ..NoteStyle::NONE },
            ..NoteMarks::default()
        },
    };
    let mut notes: Vec<NoteToPlace> = line.iter().map(to_place).collect();
    let spec = Sound::of(played).part(OSCILLATORS);
    NotePlacer::from_spec(&spec).expect("a Guitar plays in lanes").place(&mut notes);
    notes.iter().map(|note| note.marks).collect()
}

/// The sample a time in sixteenths of the line is at.
fn sample_at(sixteenths: i128) -> i64 {
    (sixteenths as f64 * SIXTEENTH * RATE) as i64
}

/// How a line is played: how hard each note is, from 0 to 1, and the song's tempo, in quarter notes a minute.
#[derive(Clone, Copy)]
struct LineTouch {
    velocity: f64,
    tempo: i64,
}

/// A medium touch at the line's own tempo.
const PLAIN_TOUCH: LineTouch = LineTouch { velocity: PLAYED_VELOCITY, tempo: LINE_TEMPO };

/// What a line of notes plays, each started and let go at its times, for some seconds.
fn played_line(played: &Instrument, line: &[LineNote], seconds: f64) -> Vec<f32> {
    played_line_with(played, line, seconds, PLAIN_TOUCH)
}

/// What a line of notes plays with a touch, each started and let go at its times, for some seconds, the song's tempo
/// sent before the first.
fn played_line_with(
    played: &Instrument,
    line: &[LineNote],
    seconds: f64,
    touch: LineTouch,
) -> Vec<f32> {
    let mut engine = engine_of(played);
    for event in tempo_at(0, touch.tempo) {
        engine.schedule(event);
    }
    for (note, marks) in line.iter().zip(placed_line(played, line)) {
        let event = |sample: i64, kind: i64| EngineEvent {
            sample,
            kind,
            details: marks.into(),
            velocity: touch.velocity * MAX_VELOCITY,
            ..struck(note.pitch)
        };
        engine.schedule(event(sample_at(note.start), NOTE_ON));
        engine.schedule(event(sample_at(note.end), NOTE_OFF));
    }
    rendered(&mut engine, (seconds * RATE) as i64).0
}

/// What one note plays, held for HELD_SECONDS.
fn played_note(played: &Instrument, pitch: f64) -> Vec<f32> {
    let held = (HELD_SECONDS / SIXTEENTH) as i128;
    played_line(played, &[line_note(pitch, 0, held)], PLAYED_SECONDS)
}

/// The samples of a playing between two times, in seconds.
fn between(playing: &[f32], from: f64, to: f64) -> &[f32] {
    let at = |seconds: f64| ((seconds * RATE) as usize).min(playing.len());
    &playing[at(from)..at(to)]
}

/// The energy of the samples' highs: of their differences from one sample to the next, which rise with frequency.
fn highs_of(samples: &[f32]) -> f64 {
    let differences: Vec<f32> = samples.windows(PAIR).map(|pair| pair[1] - pair[0]).collect();
    energy_of(&differences)
}

/// How much louder one energy is than another, in decibels.
fn decibels(louder: f64, quieter: f64) -> f64 {
    DECIBELS_A_DECADE / 2.0 * (louder / quieter).log10()
}

/// The samples through a band-pass at a frequency (R. Bristow-Johnson's band-pass of constant peak), so that only the
/// partial there is left.
fn band_passed(samples: &[f32], hertz: f64) -> Vec<f32> {
    let omega = std::f64::consts::TAU * hertz / RATE;
    let alpha = omega.sin() / (2.0 * BAND_Q);
    let scale = 1.0 + alpha;
    let (b0, a1, a2) = (alpha / scale, -2.0 * omega.cos() / scale, (1.0 - alpha) / scale);
    let (mut x1, mut x2, mut y1, mut y2) = (0.0, 0.0, 0.0, 0.0);
    let mut out = Vec::with_capacity(samples.len());
    for sample in samples {
        let x = f64::from(*sample);
        let y = b0 * x - b0 * x2 - a1 * y1 - a2 * y2;
        (x2, x1, y2, y1) = (x1, x, y1, y);
        out.push(y as f32);
    }
    out
}

/// The pitch of samples near a frequency, in hertz: the partial there alone, the lag within 3% of its period at
/// which it best matches itself, between samples by the parabola through its neighbors.
fn pitch_near(samples: &[f32], hertz: f64) -> f64 {
    let samples = &band_passed(samples, hertz)[(RATE / hertz) as usize * SETTLING_CYCLES..];
    let period = RATE / hertz;
    let span = (period * SEARCHED_SHARE).ceil() as usize + 1;
    let likeness = |lag: usize| -> f64 {
        let pairs = samples.iter().zip(&samples[lag..]);
        pairs.map(|(one, other)| f64::from(*one) * f64::from(*other)).sum()
    };
    let lags = (period as usize - span)..=(period as usize + span);
    let best = lags.max_by(|one, other| likeness(*one).total_cmp(&likeness(*other))).unwrap_or(1);
    let (before, at, after) = (likeness(best - 1), likeness(best), likeness(best + 1));
    let shift = 0.5 * (before - after) / (before - 2.0 * at + after);
    RATE / (best as f64 + shift)
}

/// How far one frequency is above another, in cents.
fn cents(higher: f64, lower: f64) -> f64 {
    CENTS_A_SEMITONE * SEMITONES_AN_OCTAVE * (higher / lower).log2()
}

/// The pitch of a playing in a window around a time, near a frequency.
fn pitch_at(playing: &[f32], seconds: f64, hertz: f64) -> f64 {
    let half = PITCH_WINDOW / 2.0;
    pitch_near(between(playing, seconds - half, seconds + half), hertz)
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
    let playing = played_line(&bass(&[]), &line, last_end as f64 * SIXTEENTH + SIXTEENTH);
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
    assert!(decibels(notes, resting) >= SILENT_DECIBELS, "the rest is not silent");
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

/// The highs of a fretless's stopped note at a Mwah, as a share of its whole, over its first half second.
fn fretless_highs(mwah: i128) -> f64 {
    let fretless = bass(&[(FRETLESS, Data::Bool(true)), (MWAH, whole(mwah))]);
    let playing = played_note(&fretless, VIBRATO_NOTE);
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
    let fretless = bass(&[(FRETLESS, Data::Bool(true))]);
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
    let fretless = bass(&[(FRETLESS, Data::Bool(true))]);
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

/// The slot of a technique the bass's Keyswitch Map names.
fn slot_named(played: &Instrument, name: &str) -> usize {
    let is_named = |slot: &Option<NamedKeyswitch>| {
        slot.as_ref().and_then(|keyswitch| keyswitch.own(&KEYSWITCH_NAME)).as_deref() == Some(name)
    };
    played.keyswitch_map().iter().position(is_named).unwrap_or_else(|| panic!("{name} has a slot"))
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
    for (pitch, tuning) in [(LOW_E, FOUR_STRING), (LOW_B, FIVE_STRING)] {
        let played = bass(&[(BASS_TUNING, text(tuning))]);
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
