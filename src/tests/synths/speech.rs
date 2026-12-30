// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Speech, played as playback writes its sound: Toy's "hello" is heard where its vowels are, the Computer's vowels are
//! where a speaker's are, and under Note trigger each note says the next word.

use llamatron_backend::engine::{AudioEngine, EngineEvent};
use llamatron_backend::instrument::patch::Patch;
use llamatron_core::data::Data;
use llamatron_math::Rational;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec::{self, OSCILLATORS};
use llamatron_synthesis::dsp::MILLISECONDS_A_SECOND;
use llamatron_synthesis::synth::note_details::NoteDetails;
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_synthesis::synth::oscillators::speech::frames::{frames_of, FRAME_LENGTH};
use llamatron_synthesis::synth::oscillators::speech::lengths::{SpeechTiming, PLAIN_CONSONANTS};
use llamatron_synthesis::synth::oscillators::speech::line::Phrase;
use llamatron_synthesis::synth::oscillators::speech::{LineFit, SaidLine};
use llamatron_tests::sounds::said_spec;
use llamatron_tests::synth_playing::{
    differs, energy_of, instrument, rendered, sound, squared, struck, text, typed, PITCH, RATE,
};

use crate::synths::guitar_lines::between;

/// How long a note that says a line is held, in seconds, and the length the line is given, in whole notes, which one said
/// at its own speed does not follow.
const HELD_SECONDS: f64 = 2.0;
const SIXTEENTH: (i128, i128) = (1, 16);
/// Where "hello" is heard: its first 25 ms, the toy's first frame, which lands from silence, and the span of its vowels,
/// from 100 ms to 350 ms; and how much quieter the first is at the most.
const FIRST_FRAME_SECONDS: f64 = 0.025;
const VOWELS_FROM_SECONDS: f64 = 0.1;
const VOWELS_TO_SECONDS: f64 = 0.35;
const QUIET_SHARE: f64 = 0.01;
/// The vowels of heed, had, hod and who'd, said between h and d, and Klatt's F1 and F2 for each (Table II, the middle
/// of each glide), in hertz.
const KLATT_VOWELS: [(&str, f64, f64); 4] = [
    ("/h IY d/", 300.0, 2045.0),
    ("/h AE d/", 635.0, 1575.0),
    ("/h AA d/", 700.0, 1220.0),
    ("/h UW d/", 335.0, 1075.0),
];
/// Half of how long the middle of a vowel is read for, in seconds; and how far from Klatt's a formant is looked for, and
/// how near Klatt's it must be, as shares of it.
const HALF_MIDDLE_SECONDS: f64 = 0.05;
const LOOKED_WITHIN: f64 = 0.3;
const NEAR_KLATTS: f64 = 0.15;
/// A line of two words.
const TWO_WORDS: &str = "robinson danger";

/// Speech with its oscillators' settings those given, through no filter.
fn speech(settings: &[(&str, Data)]) -> Instrument {
    let mut pairs = vec![(spec::TYPE, text(spec::SPEECH))];
    pairs.extend(settings.iter().cloned());
    instrument(sound(&[(OSCILLATORS, sound(&pairs)), (SoundWords::FILTER, typed(spec::NONE))]))
}

/// What a note plays that says a piece of the Words' lines from its start, at its own speed.
fn said(speech: &Instrument, lines: &[&str], piece: u16) -> Vec<f32> {
    let mut engine = AudioEngine::new(RATE, None);
    engine.set_instrument(0, Box::new(Patch::compiled(&said_spec(speech, lines), RATE)));
    let length = Rational::new(SIXTEENTH.0, SIXTEENTH.1);
    let words_line = Some(SaidLine { line: piece, length, fit: LineFit::Natural });
    let details = NoteDetails { words_line, ..NoteDetails::default() };
    engine.schedule(EngineEvent { details, ..struck(PITCH) });
    rendered(&mut engine, (HELD_SECONDS * RATE) as i64).0
}

/// The mean power of a span of a playing, in seconds.
fn power_between(playing: &[f32], from: f64, to: f64) -> f64 {
    let span = between(playing, from, to);
    energy_of(span) / span.len() as f64
}

#[test]
fn hello_is_heard_where_its_vowels_are_and_not_before_its_first_frame() {
    let line = "hello";
    let hello = said(&speech(&[(spec::MODE, text(spec::TOY))]), &[line], 0);
    let vowels = power_between(&hello, VOWELS_FROM_SECONDS, VOWELS_TO_SECONDS);
    let first = power_between(&hello, 0.0, FIRST_FRAME_SECONDS);
    assert!(vowels > 0.0, "hello's vowels sound");
    assert!(first < vowels * QUIET_SHARE, "the first frame is quiet: {first} against {vowels}");
}

/// The strength of a frequency in a playing, by its one bin of a Fourier sum.
fn strength_at(playing: &[f32], frequency: f64) -> f64 {
    let step = std::f64::consts::TAU * frequency / RATE;
    let (real, imaginary) = playing.iter().enumerate().fold((0.0, 0.0), |(re, im), (at, value)| {
        let angle = step * at as f64;
        (re + f64::from(*value) * angle.cos(), im - f64::from(*value) * angle.sin())
    });
    (squared(real) + squared(imaginary)).sqrt()
}

/// The strongest harmonic of the test note in a playing near a formant, in hertz, placed between its neighbors by a
/// parabola through the three strengths' logarithms.
fn formant_near(playing: &[f32], formant: f64) -> f64 {
    let pitch_hz = frequency_of(PITCH);
    let first = (formant * (1.0 - LOOKED_WITHIN) / pitch_hz).ceil() as usize;
    let last = (formant * (1.0 + LOOKED_WITHIN) / pitch_hz).floor() as usize;
    let strengths: Vec<f64> = (first - 1..=last + 1)
        .map(|harmonic| strength_at(playing, harmonic as f64 * pitch_hz).ln())
        .collect();
    // Two equal harmonics are a flat top, the formant between them: a peak, whichever rounding makes louder.
    let is_peak =
        |at: &usize| strengths[*at] >= strengths[at - 1] && strengths[*at] >= strengths[at + 1];
    let peak = (1..strengths.len() - 1)
        .filter(is_peak)
        .max_by(|a, b| strengths[*a].total_cmp(&strengths[*b]))
        .unwrap_or(1);
    let (left, middle, right) = (strengths[peak - 1], strengths[peak], strengths[peak + 1]);
    let half = 0.5;
    let shift = ((left - right) / (2.0 * (left - 2.0 * middle + right)).min(-f64::EPSILON))
        .clamp(-half, half);
    ((first - 1 + peak) as f64 + shift) * pitch_hz
}

/// When the middle of a line's vowel is said, its second sound, in seconds.
fn vowel_middle_seconds(line: &str) -> f64 {
    let vowel_place = 1;
    let timing = SpeechTiming { pace: 1.0, consonants: PLAIN_CONSONANTS };
    let frame_seconds = f64::from(FRAME_LENGTH) / MILLISECONDS_A_SECOND;
    let frames = frames_of(&Phrase::from_line(line).expect("the line reads"), timing);
    let vowel: Vec<usize> =
        (0..frames.len()).filter(|at| frames[*at].sound == vowel_place).collect();
    (vowel[0] + vowel[vowel.len() - 1]) as f64 / 2.0 * frame_seconds
}

/// The Computer's vowels are where Klatt's targets put them: heed, had, hod and who'd's F1 and F2 within 15% with the
/// Glottal pulse.
#[test]
fn the_computers_vowels_stand_near_klatts_formants() {
    let computer =
        speech(&[(spec::MODE, text(spec::COMPUTER)), (spec::SOURCE, text(spec::GLOTTAL))]);
    for (line, f1, f2) in KLATT_VOWELS {
        let middle = vowel_middle_seconds(line);
        let playing = said(&computer, &[line], 0);
        let vowel = between(&playing, middle - HALF_MIDDLE_SECONDS, middle + HALF_MIDDLE_SECONDS);
        for formant in [f1, f2] {
            let measured = formant_near(vowel, formant);
            let is_near = (measured / formant - 1.0).abs() < NEAR_KLATTS;
            assert!(is_near, "{line}: {measured:.0} for {formant}");
        }
    }
}

/// Under Note trigger each piece is a word of the lines: the second piece of a line of two words says the second word, as
/// that word says it alone as a line.
#[test]
fn under_note_trigger_each_piece_is_the_next_word_of_the_lines() {
    let [by_note, by_line] =
        [true, false].map(|is_on| speech(&[(spec::NOTE_TRIGGER, Data::Bool(is_on))]));
    let second_word = "danger";
    let word = said(&by_note, &[TWO_WORDS], 1);
    let alone = said(&by_line, &[second_word], 0);
    assert!(energy_of(&word) > 0.0, "the word is said");
    assert!(!differs(&word, &alone), "the second piece says the second word");
}
