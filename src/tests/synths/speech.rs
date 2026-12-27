// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Speech's Toy, played as playback writes its sound: the test's line, "hello", is heard where its vowels are; every
//! setting of the Toy's column, and Pitch, Glide and Size, changes what it says; and each gauge the Mod Matrix moves
//! changes it while it sounds, without a step.

use llamatron_backend::constants::wire::event::{NOTE_OFF, NOTE_ON};
use llamatron_backend::engine::{AudioEngine, EngineEvent};
use llamatron_backend::instrument::patch::voice::{NoteStart, Voice};
use llamatron_backend::instrument::patch::Patch;
use llamatron_core::data::Data;
use llamatron_math::Rational;
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec::{self, OSCILLATORS};
use llamatron_synthesis::dsp::testing::loudness::integrated_loudness;
use llamatron_synthesis::dsp::{DECIBELS_A_DECADE, MAX_VELOCITY, MILLISECONDS_A_SECOND};
use llamatron_synthesis::synth::note_details::NoteDetails;
use llamatron_synthesis::synth::oscillators::speech::frames::{frames_of, Frame, FRAME_LENGTH};
use llamatron_synthesis::synth::oscillators::speech::lengths::{SpeechTiming, PLAIN_CONSONANTS};
use llamatron_synthesis::synth::oscillators::speech::line::Phrase;
use llamatron_synthesis::synth::oscillators::speech::{LineFit, SaidLine};
use llamatron_tests::sounds::{list, said_spec, sent_spec};

use crate::synths::testing::{
    differs, energy_of, first_note, instrument, played, power_at, route, sound, squared, text,
    typed, whole, CHUNK, HELD_SECONDS, PITCH, RATE, VELOCITY,
};

/// Where "hello" is heard: its first 25 ms, the toy's first frame, which lands from silence, and the span of its
/// vowels, from 100 ms to 350 ms; and how much quieter the first is at the most.
const FIRST_FRAME_SECONDS: f64 = 0.025;
const VOWELS_FROM_SECONDS: f64 = 0.1;
const VOWELS_TO_SECONDS: f64 = 0.35;
const QUIET_SHARE: f64 = 0.01;

/// One note of Speech saying the test's line, its oscillators' settings those given, through no filter.
fn said(settings: &[(&str, Data)]) -> Vec<f32> {
    let mut pairs = vec![(spec::TYPE, text(spec::SPEECH))];
    pairs.extend(settings.iter().cloned());
    let voice = sound(&[(OSCILLATORS, sound(&pairs)), (SoundWords::FILTER, typed(spec::NONE))]);
    played(&instrument(voice))
}

/// The energy of a span of a playing, in seconds, a sample a second's share of it.
fn energy_between(playing: &[f32], from: f64, to: f64) -> f64 {
    let (first, last) = ((from * RATE) as usize, (to * RATE) as usize);
    energy_of(&playing[first..last]) / (last - first) as f64
}

#[test]
fn hello_is_heard_where_its_vowels_are_and_not_before_its_first_frame() {
    let hello = said(&toy(&[]));
    let vowels = energy_between(&hello, VOWELS_FROM_SECONDS, VOWELS_TO_SECONDS);
    let first = energy_between(&hello, 0.0, FIRST_FRAME_SECONDS);
    assert!(vowels > 0.0, "hello's vowels sound");
    assert!(first < vowels * QUIET_SHARE, "the first frame is quiet: {first} against {vowels}");
}

/// A line of several words, with word-final plosives before a consonant ("fox", "jumps") and plosives meeting across
/// words ("quick brown", "big dog"); how long each note of it is held, and how many notes play one after another.
const WORDS_LINE: &str = "the quick brown fox jumps over the big dog";
const LINE_HELD_SECONDS: f64 = 2.8;
const LINE_NOTES: usize = 3;
/// The span a level is measured over, 10 ms, and the quietest span counted as sounding, as a share of full.
const SPAN_SECONDS: f64 = 0.01;
const SOUNDING: f64 = 0.003;

/// Notes of Speech one after another, each saying a line with its oscillators' settings those given, held and
/// released, through no filter.
fn said_notes(line: &str, settings: &[(&str, Data)], notes: usize) -> Vec<f32> {
    said_notes_at(line, settings, notes, PITCH)
}

/// Notes of Speech saying a line, as `said_notes`, at a pitch.
fn said_notes_at(line: &str, settings: &[(&str, Data)], notes: usize, pitch: f64) -> Vec<f32> {
    let mut pairs = vec![(spec::TYPE, text(spec::SPEECH))];
    pairs.extend(settings.iter().cloned());
    let voice = sound(&[(OSCILLATORS, sound(&pairs)), (SoundWords::FILTER, typed(spec::NONE))]);
    let mut patch = Patch::compiled(&said_spec(&instrument(voice), &[line]), RATE);
    let note_samples = (LINE_HELD_SECONDS * RATE) as i64;
    let mut out = Vec::new();
    for number in 0..notes {
        let begins = number as i64 * note_samples;
        let mut voice =
            Voice::new(NoteStart { id: number as u64 + 1, start: begins, pitch, ..first_note() });
        patch.begin(&mut voice);
        voice.release_at = Some(begins + note_samples - CHUNK as i64);
        for start in (begins..begins + note_samples).step_by(CHUNK) {
            patch.ready(CHUNK);
            patch.buffer[..CHUNK].fill(0.0);
            patch.play(&mut voice, start, CHUNK);
            patch.finish(CHUNK);
            out.extend_from_slice(&patch.buffer[..CHUNK]);
        }
    }
    out
}

/// Where a line's words meet, in seconds from its start: each from the start of a word's last sound to the end of the
/// next word's first sound, where a plosive's burst or breath would click between the words.
fn word_meetings(line: &str) -> Vec<(f64, f64)> {
    let phrase = Phrase::from_line(line).expect("the line reads");
    let timing = SpeechTiming { pace: 1.0, consonants: PLAIN_CONSONANTS };
    let frames = frames_of(&phrase, timing);
    let sounds = phrase.sounds();
    let frame_seconds = f64::from(FRAME_LENGTH) / MILLISECONDS_A_SECOND;
    let seconds_of = |sound: usize| {
        let at: Vec<usize> = (0..frames.len()).filter(|at| frames[*at].sound == sound).collect();
        (at[0] as f64 * frame_seconds, (at[at.len() - 1] + 1) as f64 * frame_seconds)
    };
    (1..sounds.len())
        .filter(|at| sounds[*at].word != sounds[at - 1].word)
        .map(|first_of_next| (seconds_of(first_of_next - 1).0, seconds_of(first_of_next).1))
        .collect()
}

/// Saying a line of words at the defaults, note after note, nothing clicks between the words (the user's report of a
/// loud click between some of the words): the loudest 10 ms span where two words meet stands within 12 dB of the
/// line's median sounding span, where an unreleased plosive's burst and a word-final plosive's breath stood 20 dB
/// above it, and a click of 1 ms planted between "quick" and "brown" stands 18.9 dB above it. Only the meetings are
/// measured, since a sound inside a word, such as Toy's r of "brown" (9.6 dB over the median), stands loud without a
/// click.
#[test]
fn a_line_of_words_says_no_burst_between_them() {
    let meetings = word_meetings(WORDS_LINE);
    for (mode, settings) in [(spec::TOY, toy(&[])), (spec::COMPUTER, computer(&[]))] {
        let playing = said_notes(WORDS_LINE, &settings, LINE_NOTES);
        let span = (SPAN_SECONDS * RATE) as usize;
        let level_of = |chunk: &[f32]| (energy_of(chunk) / chunk.len() as f64).sqrt();
        let mut levels: Vec<f64> =
            playing.chunks(span).map(level_of).filter(|level| *level > SOUNDING).collect();
        levels.sort_by(f64::total_cmp);
        let median = levels[levels.len() / 2];
        let in_a_meeting = |chunk: usize| {
            let seconds = (chunk * span) as f64 / RATE % LINE_HELD_SECONDS;
            meetings.iter().any(|(from, to)| seconds >= *from && seconds < *to)
        };
        let loudest = playing
            .chunks(span)
            .enumerate()
            .filter(|(chunk, _)| in_a_meeting(*chunk))
            .map(|(_, samples)| level_of(samples))
            .fold(0.0, f64::max);
        let above = DECIBELS_A_DECADE * (loudest / median).log10();
        let most_above = 12.0;
        assert!(
            above < most_above,
            "{mode}: the loudest span stands {above:.1} dB above the median"
        );
    }
}

/// How long a line under a melody is played: its whole bar, two whole notes at the song's first tempo; the melody's
/// notes, one every 50 ms, a fifth apart in turn; and the least a line of words lasts, in seconds.
const UNDER_A_MELODY_SECONDS: f64 = 4.0;
const UNDER_A_MELODY_BAR: i128 = 2;
const MELODY_STEP_SECONDS: f64 = 0.05;
const FIFTH: f64 = 7.0;
const PITCHES_IN_TURN: usize = 2;
const SHORTEST_LINE_SECONDS: f64 = 1.0;
/// Pitch glide at none, its default, in milliseconds.
const NO_GLIDE: i128 = 0;

/// Whether notes are struck under a line, or none.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Melody {
    Busy,
    Silent,
}

/// A line said through the engine from the start of its pass, a pass of four seconds, with a busy melody struck under
/// it or none: a note every 50 ms, each let go halfway to the next, between the test's pitch and a fifth above; the
/// sound's Pitch glide, in milliseconds, slides the voice to each note's pitch.
fn said_under_a_melody(melody: Melody, pitch_glide: i128) -> Vec<f32> {
    let voice = sound(&[
        (OSCILLATORS, typed(spec::SPEECH)),
        (SoundWords::FILTER, typed(spec::NONE)),
        (spec::GLIDE, whole(pitch_glide)),
    ]);
    let spec = said_spec(&instrument(voice), &[WORDS_LINE]);
    let mut engine = AudioEngine::new(RATE, None);
    engine.set_instrument(0, Box::new(Patch::compiled(&spec, RATE)));
    let bar = Rational::whole(UNDER_A_MELODY_BAR);
    let step = (MELODY_STEP_SECONDS * RATE) as i64;
    let event = |sample: i64, kind: i64, pitch: f64, words_line: Option<SaidLine>| EngineEvent {
        sample,
        order: 0,
        kind,
        instrument: 0,
        pitch,
        velocity: VELOCITY * MAX_VELOCITY,
        hit: None,
        lands_before: 0,
        details: NoteDetails { words_line, ..NoteDetails::default() },
    };
    let line = SaidLine { line: 0, length: bar, fit: LineFit::Squeezed };
    engine.schedule(event(0, NOTE_ON, PITCH, Some(line)));
    let played = (UNDER_A_MELODY_SECONDS * RATE) as i64;
    if melody == Melody::Busy {
        for (place, start) in (step..played).step_by(step as usize).enumerate() {
            let pitch = if place % PITCHES_IN_TURN == 0 { PITCH + FIFTH } else { PITCH };
            engine.schedule(event(start, NOTE_ON, pitch, None));
            engine.schedule(event(start + step / 2, NOTE_OFF, pitch, None));
        }
    }
    let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
    let mut out = Vec::new();
    for chunk in 0..played as usize / CHUNK {
        engine.render((chunk * CHUNK) as i64, &mut left, &mut right);
        out.extend_from_slice(&left);
    }
    out
}

/// Where a playing last sounds, in seconds.
fn last_sound_seconds(playing: &[f32]) -> f64 {
    playing.iter().rposition(|value| f64::from(value.abs()) > SOUNDING).unwrap_or(0) as f64 / RATE
}

/// However busy the notes under a line, they only steer its pitch: the line is said whole, ending where it ends with no
/// notes at all, never cut or started again by a note, and the notes move it.
#[test]
fn a_busy_melody_under_a_line_never_cuts_a_word() {
    let (alone, steered) = (
        said_under_a_melody(Melody::Silent, NO_GLIDE),
        said_under_a_melody(Melody::Busy, NO_GLIDE),
    );
    let (alone_ends, steered_ends) = (last_sound_seconds(&alone), last_sound_seconds(&steered));
    let within = 0.02;
    let is_said = alone_ends > SHORTEST_LINE_SECONDS;
    assert!(is_said, "the line is said: it ends at {alone_ends:.2} s");
    assert!(
        (alone_ends - steered_ends).abs() < within,
        "the line ends at {steered_ends:.2} s under the melody, at {alone_ends:.2} s alone"
    );
    assert!(differs(&alone, &steered), "the melody's notes move the line's pitch");
}

/// Pitch glide sets how the notes under a line move its pitch: at 0 ms the voice jumps to each note, and at 200 ms it
/// slides, which sounds different (3472 A).
#[test]
fn pitch_glide_slides_the_voice_to_each_notes_pitch() {
    let sliding = 200;
    let (jumping, slid) =
        (said_under_a_melody(Melody::Busy, NO_GLIDE), said_under_a_melody(Melody::Busy, sliding));
    assert!(differs(&jumping, &slid), "Pitch glide changes how the notes move the line");
}

/// Breath at its default is a hiss under the voice, not as loud as it: through a vowel, the breath alone (Buzz at 0%)
/// stands at least 8 dB under the voice alone (Breath at 0%), where it once stood level with it.
#[test]
fn breath_at_its_default_hisses_well_under_the_voice() {
    let (vowel, one_note) = ("ah", 1);
    let level = |settings: &[(&'static str, Data)]| {
        let playing = said_notes(vowel, &toy(settings), one_note);
        energy_between(&playing, VOWELS_FROM_SECONDS, VOWELS_TO_SECONDS).sqrt()
    };
    let hiss = level(&[(spec::BUZZ, whole(0))]);
    let voice = level(&[(spec::BREATH, whole(0))]);
    let under = DECIBELS_A_DECADE * (voice / hiss).log10();
    let least_under = 8.0;
    assert!(under > least_under, "the breath stands {under:.1} dB under the voice");
}

/// The breath after h, p, t and k sits well under the vowel it leads into (3471 A): said before [ɑ], its level over
/// the frames the front end gives it stands between 5 and 11 dB under the vowel's, the vowel's first 50 ms left out,
/// where it moves from the breath; at 48 dB it stood 2 to 6 dB under.
#[test]
fn the_breath_after_h_p_t_and_k_sits_well_under_the_vowel() {
    let one_note = 1;
    let timing = SpeechTiming { pace: 1.0, consonants: PLAIN_CONSONANTS };
    let frame_seconds = f64::from(FRAME_LENGTH) / MILLISECONDS_A_SECOND;
    let vowel_settles = 0.05;
    let mut measured: Vec<(&str, f64)> = Vec::new();
    for line in ["/h AA/", "/p AA/", "/t AA/", "/k AA/"] {
        let frames = frames_of(&Phrase::from_line(line).expect("the line reads"), timing);
        let is_breath =
            |frame: &Frame| frame.source.aspiration > 0.0 && frame.source.voicing == 0.0;
        let breath_first = frames.iter().position(is_breath).expect("a breath");
        let vowel_first = frames.iter().position(|frame| frame.sound == 1).expect("a vowel");
        let breath_last = frames.iter().rposition(is_breath).expect("a breath");
        let playing = said_notes(line, &toy(&[]), one_note);
        let level = |from: f64, to: f64| energy_between(&playing, from, to).sqrt();
        let breath =
            level(breath_first as f64 * frame_seconds, (breath_last + 1) as f64 * frame_seconds);
        let vowel_from = vowel_first as f64 * frame_seconds + vowel_settles;
        let vowel = level(vowel_from, frames.len() as f64 * frame_seconds);
        measured.push((line, DECIBELS_A_DECADE * (vowel / breath).log10()));
    }
    let (least, most) = (5.0, 11.0);
    for (line, under) in measured {
        let is_under = under > least && under < most;
        assert!(is_under, "{line}: the breath stands {under:.1} dB under the vowel");
    }
}

/// Each setting of Toy's column, and the voice's Pitch, Size and Glide and the words' Pace and Consonants, at a value
/// away from its start.
fn moved_settings() -> Vec<(&'static str, Data)> {
    let (buzz, breath, clock, size, pace, consonants) = (100, 0, 16_000, 7, 50, 100);
    vec![
        (spec::BUZZ, whole(buzz)),
        (spec::BREATH, whole(breath)),
        (spec::SPEECH_GRAIN, text(spec::FINE)),
        (spec::CLOCK, whole(clock)),
        (spec::SPEECH_PITCH, text(spec::SPOKEN)),
        (spec::SIZE, whole(size)),
        (spec::SOUND_GLIDE, Data::Bool(false)),
        (spec::PACE, whole(pace)),
        (spec::CONSONANTS, whole(consonants)),
    ]
}

#[test]
fn every_toy_setting_changes_what_it_says() {
    let plain = said(&toy(&[]));
    for (setting, value) in moved_settings() {
        let changed = said(&toy(&[(setting, value)]));
        assert!(differs(&plain, &changed), "{setting} changes the sound");
    }
}

/// Where "hello" is moved, in chunks: in its vowels; where its weak vowel turns through /l/ toward OW, since a move of
/// Pace changes only how fast the sound changes, and the steady OW after it hides one; and in its /h/, its one noisy
/// consonant, which Consonants alone of the gauges moves only there.
const IN_THE_VOWELS: usize = 28;
const IN_THE_TURN: usize = 24;
const IN_THE_H: usize = 6;

/// Every gauge of each Mode's that the Mod Matrix moves, and the chunk it is moved at: Toy's, then the Computer's.
const MOVED_GAUGES: [(&str, &str, usize); 11] = [
    (spec::TOY, spec::SIZE, IN_THE_VOWELS),
    (spec::TOY, spec::PACE, IN_THE_TURN),
    (spec::TOY, spec::CONSONANTS, IN_THE_H),
    (spec::TOY, spec::BUZZ, IN_THE_VOWELS),
    (spec::TOY, spec::BREATH, IN_THE_VOWELS),
    (spec::TOY, spec::CLOCK, IN_THE_VOWELS),
    (spec::COMPUTER, spec::SIZE, IN_THE_VOWELS),
    (spec::COMPUTER, spec::PACE, IN_THE_TURN),
    (spec::COMPUTER, spec::CONSONANTS, IN_THE_H),
    (spec::COMPUTER, spec::BREATH, IN_THE_VOWELS),
    (spec::COMPUTER, spec::WIDTH, IN_THE_VOWELS),
];

/// One held note of Speech, Toy's or the Computer's, with a MIDI CC routed to a gauge, the CC turned from its lowest to
/// its highest at a chunk while the note sounds, or never.
fn said_moved(mode: &str, gauge: &str, moved_at: Option<usize>) -> Vec<f32> {
    let (cc, amount, highest) = (20, 100, 127.0);
    let control = format!("{}{cc}", spec::CC);
    let pairs = in_mode(mode, &[(spec::TYPE, text(spec::SPEECH))]);
    let oscillators = sound(&pairs);
    let voice = sound(&[
        (OSCILLATORS, oscillators),
        (SoundWords::FILTER, typed(spec::NONE)),
        (spec::MATRIX, list(vec![route(&control, gauge, amount)])),
    ]);
    let spec = sent_spec(&instrument(voice));
    let mut patch = Patch::compiled(&spec, RATE);
    let mut voice = Voice::new(first_note());
    patch.begin(&mut voice);
    let mut out = Vec::new();
    for chunk in 0..(HELD_SECONDS * RATE) as usize / CHUNK {
        if moved_at == Some(chunk) {
            patch.set_control(cc, highest);
        }
        patch.ready(CHUNK);
        patch.buffer[..CHUNK].fill(0.0);
        patch.play(&mut voice, (chunk * CHUNK) as i64, CHUNK);
        patch.finish(CHUNK);
        out.extend_from_slice(&patch.buffer[..CHUNK]);
    }
    out
}

/// How much the sound moved differs from the sound unmoved over a span of samples from the move: their difference's
/// energy, a sample's share of it.
fn difference_over(still: &[f32], moved: &[f32], from: usize, span: (usize, usize)) -> f64 {
    let (first, last) = (from + span.0, from + span.1);
    let difference: Vec<f32> = (first..last).map(|at| moved[at] - still[at]).collect();
    energy_of(&difference) / (last - first) as f64
}

/// Each gauge the Mod Matrix moves, moved while "hello" sounds, changes what it says, gliding from where it stood: in
/// the first millisecond after the move, the sound differs from the unmoved sound by a small share of how much it
/// differs once the move has glided most of its way, twenty milliseconds on, rather than jumping there at once. The
/// move glides twice in a row, the CC's own glide and then the gauge's, each about ten milliseconds.
#[test]
fn a_mod_matrix_move_while_a_note_sounds_changes_it_without_a_step() {
    let (first_millisecond, glided_most) = ((0, 48), (960, 1008));
    let small_share = 0.2;
    for (mode, gauge, moved_chunk) in MOVED_GAUGES {
        let moved_from = moved_chunk * CHUNK;
        let still = said_moved(mode, gauge, None);
        let moved = said_moved(mode, gauge, Some(moved_chunk));
        let changes = differs(&still[moved_from..], &moved[moved_from..]);
        assert!(changes, "{mode} {gauge} changes the sound");
        let at_once = difference_over(&still, &moved, moved_from, first_millisecond);
        let later = difference_over(&still, &moved, moved_from, glided_most);
        assert!(at_once < later * small_share, "{mode} {gauge} glides: {at_once} against {later}");
    }
}

/// A Mode chosen, by its word, with other settings over it.
fn in_mode(mode: &str, settings: &[(&'static str, Data)]) -> Vec<(&'static str, Data)> {
    let mut pairs = vec![(spec::MODE, text(mode))];
    pairs.extend(settings.iter().cloned());
    pairs
}

/// The Computer chosen, with other settings over it.
fn computer(settings: &[(&'static str, Data)]) -> Vec<(&'static str, Data)> {
    in_mode(spec::COMPUTER, settings)
}

/// Toy chosen, with other settings over it.
fn toy(settings: &[(&'static str, Data)]) -> Vec<(&'static str, Data)> {
    in_mode(spec::TOY, settings)
}

/// The integrated loudness of a mono playing, in LUFS.
fn loudness_of(playing: &[f32]) -> f64 {
    let stereo: Vec<f64> =
        playing.iter().flat_map(|value| [f64::from(*value), f64::from(*value)]).collect();
    integrated_loudness(&stereo, RATE)
}

/// The vowels of heed, had, hod and who'd, said between h and d, and Klatt's F1 and F2 for each (Table II, the middle
/// of each glide), in hertz.
const KLATT_VOWELS: [(&str, f64, f64); 4] = [
    ("/h IY d/", 300.0, 2045.0),
    ("/h AE d/", 635.0, 1575.0),
    ("/h AA d/", 700.0, 1220.0),
    ("/h UW d/", 335.0, 1075.0),
];

/// The strength of a frequency in a playing, by its one bin of a Fourier sum.
fn strength_at(playing: &[f32], frequency: f64) -> f64 {
    let step = std::f64::consts::TAU * frequency / RATE;
    let (real, imaginary) = playing.iter().enumerate().fold((0.0, 0.0), |(re, im), (at, value)| {
        let angle = step * at as f64;
        (re + f64::from(*value) * angle.cos(), im - f64::from(*value) * angle.sin())
    });
    (real * real + imaginary * imaginary).sqrt()
}

/// The strongest harmonic of a pitch in a playing between two frequencies, in hertz, placed between its neighbors by
/// a parabola through the three strengths' logarithms.
fn formant_between(playing: &[f32], pitch_hz: f64, (low, high): (f64, f64)) -> f64 {
    let first = (low / pitch_hz).ceil() as usize;
    let last = (high / pitch_hz).floor() as usize;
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
    (first - 1 + peak) as f64 * pitch_hz + shift * pitch_hz
}

/// Each vowel's F1 and F2 as a mode says it, from the middle 100 ms of the vowel between h and d, each the strongest
/// harmonic peak within 30% of Klatt's.
fn vowel_formants(line: &str, settings: &[(&'static str, Data)]) -> (f64, f64) {
    let (f1, f2) = KLATT_VOWELS
        .iter()
        .find(|(vowel, ..)| *vowel == line)
        .map(|(_, f1, f2)| (*f1, *f2))
        .expect("a vowel of the table");
    let timing = SpeechTiming { pace: 1.0, consonants: PLAIN_CONSONANTS };
    let frame_seconds = f64::from(FRAME_LENGTH) / MILLISECONDS_A_SECOND;
    let frames = frames_of(&Phrase::from_line(line).expect("the line reads"), timing);
    let vowel: Vec<usize> = (0..frames.len()).filter(|at| frames[*at].sound == 1).collect();
    let middle = (vowel[0] + vowel[vowel.len() - 1]) as f64 / 2.0 * frame_seconds;
    let (one_note, half_span, window) = (1, 0.05, 0.3);
    let playing = said_notes(line, settings, one_note);
    let span =
        &playing[((middle - half_span) * RATE) as usize..((middle + half_span) * RATE) as usize];
    let pitch_hz = llamatron_synthesis::synth::oscillators::frequency_of(PITCH);
    let around = |formant: f64| (formant * (1.0 - window), formant * (1.0 + window));
    (formant_between(span, pitch_hz, around(f1)), formant_between(span, pitch_hz, around(f2)))
}

/// The Computer's vowels stand where Klatt's targets put them: heed, had, hod and who'd's F1 and F2 within 15% with the
/// Glottal pulse. Measured at 110 Hz: [i] 275/2015 Hz, [æ] 630/1504, [ɑ] 669/1177, [u] 300/1058.
#[test]
fn the_computers_vowels_stand_near_klatts_formants() {
    let within = 0.15;
    let glottal = [(spec::SOURCE, text(spec::GLOTTAL))];
    for (line, f1, f2) in KLATT_VOWELS {
        let (measured_f1, measured_f2) = vowel_formants(line, &computer(&glottal));
        assert!((measured_f1 / f1 - 1.0).abs() < within, "{line}: F1 {measured_f1:.0} for {f1}");
        assert!((measured_f2 / f2 - 1.0).abs() < within, "{line}: F2 {measured_f2:.0} for {f2}");
    }
}

/// Robot 1, the talking machine, says hod's vowel through eSpeak NG's UniversalRobot formants: its F1 at 75% of
/// Plain's and its F2 at 90%, each within 10%, with the Glottal pulse.
#[test]
fn robot_1_says_its_vowels_through_the_talking_machines_formants() {
    let (within, hod_place) = (0.1, 2);
    let hod = KLATT_VOWELS[hod_place].0;
    let (first_share, second_share) = (0.75, 0.90);
    let glottal = (spec::SOURCE, text(spec::GLOTTAL));
    let plain = vowel_formants(hod, &computer(std::slice::from_ref(&glottal)));
    let robot = (spec::SPEECH_VOICE, text(spec::ROBOT_1));
    let said = vowel_formants(hod, &computer(&[glottal, robot]));
    let shares = (said.0 / plain.0, said.1 / plain.1);
    let is_near = |share: f64, wanted: f64| (share / wanted - 1.0).abs() < within;
    assert!(is_near(shares.0, first_share) && is_near(shares.1, second_share), "{shares:?}");
}

/// Toy at its defaults says a line as loud as the Computer, so that choosing either plays as loud as the piano the
/// Computer is matched to (SYNTHS.md): over the notes of a tune from A3 to C5, the loudness match's register, the two
/// stand within 1 LU on average. Measured: the Computer 0.04 LU under Toy, each note within 1.7 LU.
#[test]
fn toy_says_a_line_as_loud_as_the_computer() {
    let (line, one_note, most_apart) = ("la la la", 1, 1.0);
    let pitches = [57.0, 60.0, 64.0, 67.0, 72.0];
    let apart = pitches
        .iter()
        .map(|pitch| {
            let toy = loudness_of(&said_notes_at(line, &toy(&[]), one_note, *pitch));
            loudness_of(&said_notes_at(line, &computer(&[]), one_note, *pitch)) - toy
        })
        .sum::<f64>()
        / pitches.len() as f64;
    assert!(apart.abs() < most_apart, "the Computer stands {apart:.2} LU from Toy");
}

/// What a person hears apart (decision 7161): two sayings whose loudness differs by 1 LU or more, or which, their
/// levels matched, differ by 3 dB or more in one third of an octave, over the whole saying or in the middle of its
/// windows, among the bands within 40 dB of the loudest; a listener hears a change of about 1 dB in one band of a
/// steady sound, so 3 dB is plainly heard, and a band 40 dB under speech's loudest is about as far down as is heard
/// through it.
const HEARD_LOUDNESS: f64 = 1.0;
const HEARD_BAND: f64 = 3.0;
const BANDS_HEARD_UNDER_LOUDEST: f64 = 40.0;
/// The third-octave bands measured, from 100 Hz to 8 kHz; the windows their levels are averaged over, in seconds; and
/// how far apart the frequencies summed in a band stand, in hertz.
const LOWEST_BAND: f64 = 100.0;
const BANDS: usize = 20;
const BANDS_AN_OCTAVE: f64 = 3.0;
const BAND_WINDOW_SECONDS: f64 = 0.05;
const BAND_STEP: f64 = 20.0;
/// A band's edges, half a band either side of its center; and an octave's ratio.
const HALF_BAND: f64 = 0.5;
const OCTAVE: f64 = 2.0;
/// A setting moved, with the settings it needs to be heard.
type MovedSetting = (Vec<(&'static str, Data)>, (&'static str, Data));
/// What a setting is heard in: the test's line of words, and a held [ɑ], where no consonant covers the vowel's top.
const HELD_VOWEL: &str = "/AA/";

/// A playing's level in each third-octave band, in dB, its power averaged over the windows.
fn band_levels(playing: &[f32]) -> Vec<f64> {
    let window = (BAND_WINDOW_SECONDS * RATE) as usize;
    let windows: Vec<&[f32]> = playing.chunks_exact(window).collect();
    let edge = OCTAVE.powf(HALF_BAND / BANDS_AN_OCTAVE);
    (0..BANDS)
        .map(|band| {
            let center = LOWEST_BAND * OCTAVE.powf(band as f64 / BANDS_AN_OCTAVE);
            let mut hertz = (center / edge / BAND_STEP).ceil() * BAND_STEP;
            let mut power = 0.0;
            while hertz < center * edge {
                power += windows.iter().map(|samples| power_at(samples, hertz)).sum::<f64>();
                hertz += BAND_STEP;
            }
            DECIBELS_A_DECADE * (power / windows.len() as f64).max(f64::MIN_POSITIVE).log10()
        })
        .collect()
}

/// The most two playings' band levels differ, their levels matched, over the bands within reach of the loudest.
fn largest_band_change(first: &[f32], second: &[f32]) -> f64 {
    let (first, second) = (band_levels(first), band_levels(second));
    let loudest = first.iter().chain(&second).copied().fold(f64::MIN, f64::max);
    let heard: Vec<usize> = (0..BANDS)
        .filter(|band| first[*band].max(second[*band]) > loudest - BANDS_HEARD_UNDER_LOUDEST)
        .collect();
    let offset =
        heard.iter().map(|band| first[*band] - second[*band]).sum::<f64>() / heard.len() as f64;
    heard.iter().map(|band| (first[*band] - second[*band] - offset).abs()).fold(0.0, f64::max)
}

/// How much one band of two playings differs, window by window, in the middle of the windows where the first sounds:
/// a change of how the sound moves, such as Glide's, which the average over the whole playing hides.
fn middle_window_change(first: &[f32], second: &[f32]) -> f64 {
    let window = (BAND_WINDOW_SECONDS * RATE) as usize;
    let mut changes: Vec<f64> = first
        .chunks_exact(window)
        .zip(second.chunks_exact(window))
        .filter(|(samples, _)| (energy_of(samples) / window as f64).sqrt() > SOUNDING)
        .map(|(first, second)| largest_band_change(first, second))
        .collect();
    changes.sort_by(f64::total_cmp);
    changes.get(changes.len() / 2).copied().unwrap_or_default()
}

/// Whether a person hears two playings apart: in loudness, in one band over the whole playing, or in one band in the
/// middle of the windows.
fn is_heard_apart(first: &[f32], second: &[f32]) -> bool {
    let louder = (loudness_of(first) - loudness_of(second)).abs();
    louder >= HEARD_LOUDNESS
        || largest_band_change(first, second) >= HEARD_BAND
        || middle_window_change(first, second) >= HEARD_BAND
}

/// Each setting of the Computer's column, and the voice's and the words' settings, at a value away from its start,
/// changes what the Computer says enough for a person to hear, in the test's line or in a held vowel. Formants is
/// heard with the default Saw, whose top it shapes; Width with the Glottal pulse, whose opening it sets, since the Saw
/// does not read it; Breath with the Glottal pulse, since under the Saw's bright top neither 0% nor 100% is heard
/// apart from its 20%.
#[test]
fn every_computer_setting_changes_what_it_says_as_a_person_hears() {
    let (fewest, most, narrow, wide, none) = (3, 5, 0, 100, 0);
    let glottal = (spec::SOURCE, text(spec::GLOTTAL));
    let moved: Vec<MovedSetting> = vec![
        (vec![], glottal.clone()),
        (vec![], (spec::SOURCE, text(spec::PULSE))),
        (vec![], (spec::FORMANTS, whole(fewest))),
        (vec![], (spec::FORMANTS, whole(most))),
        (vec![glottal.clone()], (spec::WIDTH, whole(narrow))),
        (vec![glottal.clone()], (spec::WIDTH, whole(wide))),
        (vec![glottal], (spec::BREATH, whole(none))),
    ];
    let shared = moved_settings().into_iter().filter(|(setting, _)| is_shared(setting));
    let one_note = 1;
    for (under, (setting, value)) in moved.into_iter().chain(shared.map(|pair| (vec![], pair))) {
        let mut changed = under.clone();
        changed.push((setting, value));
        let is_heard = [WORDS_LINE, HELD_VOWEL].iter().any(|line| {
            let plain = said_notes(line, &computer(&under), one_note);
            is_heard_apart(&plain, &said_notes(line, &computer(&changed), one_note))
        });
        assert!(is_heard, "{setting} changes the Computer's sound as a person hears");
    }
}

/// Whether a setting of Toy's walk is the voice's or the words', which the Computer shares.
fn is_shared(setting: &str) -> bool {
    [spec::SPEECH_PITCH, spec::SIZE, spec::SOUND_GLIDE, spec::PACE, spec::CONSONANTS]
        .contains(&setting)
}

/// A piece of the Words started by a note: when, in seconds, which piece, and how it is fitted to its time.
struct NotePiece {
    seconds: f64,
    piece: u16,
    fit: LineFit,
}

/// How long the notes saying pieces are played, in seconds, and the shortest time a piece is given: one sixteenth
/// note, in whole notes, far shorter than any word.
const PIECES_SECONDS: f64 = 2.0;
const SIXTEENTH: (i128, i128) = (1, 16);

/// Notes of Speech, its Note trigger on or off, each starting a piece of lines given one sixteenth note, said through
/// the engine as playback sends them.
fn said_pieces(note_trigger: bool, lines: &[&str], pieces: &[NotePiece]) -> Vec<f32> {
    let oscillators =
        sound(&[(spec::TYPE, text(spec::SPEECH)), (spec::NOTE_TRIGGER, Data::Bool(note_trigger))]);
    let voice = sound(&[(OSCILLATORS, oscillators), (SoundWords::FILTER, typed(spec::NONE))]);
    let mut engine = AudioEngine::new(RATE, None);
    engine
        .set_instrument(0, Box::new(Patch::compiled(&said_spec(&instrument(voice), lines), RATE)));
    let length = Rational::new(SIXTEENTH.0, SIXTEENTH.1);
    for NotePiece { seconds, piece, fit } in pieces {
        let words_line = Some(SaidLine { line: *piece, length, fit: *fit });
        engine.schedule(EngineEvent {
            sample: (seconds * RATE) as i64,
            order: 0,
            kind: NOTE_ON,
            instrument: 0,
            pitch: PITCH,
            velocity: VELOCITY * MAX_VELOCITY,
            hit: None,
            lands_before: 0,
            details: NoteDetails { words_line, ..NoteDetails::default() },
        });
    }
    let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
    let mut out = Vec::new();
    for chunk in 0..(PIECES_SECONDS * RATE) as usize / CHUNK {
        engine.render((chunk * CHUNK) as i64, &mut left, &mut right);
        out.extend_from_slice(&left);
    }
    out
}

/// A piece said from the start, at its own speed.
fn from_the_start(piece: u16) -> NotePiece {
    NotePiece { seconds: 0.0, piece, fit: LineFit::Natural }
}

/// Two words, and Note trigger's on and off.
const TWO_WORDS: &str = "robinson danger";
const ON: bool = true;
const OFF: bool = false;
/// How near two endings of a word are, in seconds.
const SAME_ENDING: f64 = 0.02;

/// Under Note trigger each piece is a word of the lines: the second piece of "robinson danger" says "danger", as
/// "danger" says it alone as a line.
#[test]
fn under_note_trigger_each_piece_is_the_next_word_of_the_lines() {
    let second_word = 1;
    let word = said_pieces(ON, &[TWO_WORDS], &[from_the_start(second_word)]);
    let second_alone = "danger";
    let alone = said_pieces(OFF, &[second_alone], &[from_the_start(0)]);
    assert!(last_sound_seconds(&word) > 0.0, "the word is said");
    assert!(!differs(&word, &alone), "the second piece says the second word");
}

/// A word on a note is said at its own speed however short its note: given a sixteenth note, it lasts as long as it
/// does given all the time it needs, where a line squeezed into a sixteenth note is over far sooner.
#[test]
fn a_word_on_a_note_is_said_at_its_own_speed() {
    let first_word = 0;
    let natural = last_sound_seconds(&said_pieces(ON, &[TWO_WORDS], &[from_the_start(first_word)]));
    let squeezed_piece = NotePiece { fit: LineFit::Squeezed, ..from_the_start(first_word) };
    let squeezed = last_sound_seconds(&said_pieces(ON, &[TWO_WORDS], &[squeezed_piece]));
    let sixteenth_seconds = 0.125;
    assert!(
        natural > 2.0 * sixteenth_seconds,
        "the word takes {natural:.2} s, longer than its sixteenth note"
    );
    assert!(
        squeezed < natural / 2.0,
        "squeezed it ends at {squeezed:.2} s, said at its own speed at {natural:.2} s"
    );
}

/// A note arriving before a word ends cuts it and starts the next word (3492 A): "robinson" cut at 150 ms ends where
/// "danger" started there ends, though "robinson" alone sounds well past it.
#[test]
fn a_note_before_the_word_ends_cuts_it_and_starts_the_next() {
    let (first_word, second_word, cut_at) = (0, 1, 0.15);
    let next = NotePiece { seconds: cut_at, ..from_the_start(second_word) };
    let cut = said_pieces(ON, &[TWO_WORDS], &[from_the_start(first_word), next]);
    let first_alone =
        last_sound_seconds(&said_pieces(ON, &[TWO_WORDS], &[from_the_start(first_word)]));
    let second_alone =
        last_sound_seconds(&said_pieces(ON, &[TWO_WORDS], &[from_the_start(second_word)]));
    assert!(
        first_alone > cut_at + SAME_ENDING,
        "\"robinson\" alone sounds until {first_alone:.2} s"
    );
    let ends = last_sound_seconds(&cut);
    assert!(
        (ends - (cut_at + second_alone)).abs() < SAME_ENDING,
        "cut, the line ends at {ends:.2} s; \"danger\" from {cut_at} s ends at {:.2} s",
        cut_at + second_alone
    );
}

/// How long the start of a vowel is measured over, in seconds: one window of the band levels, 50 ms.
const VOWEL_START_SECONDS: f64 = BAND_WINDOW_SECONDS;

/// The first 50 ms of the vowel of a consonant and a vowel, as the Computer says it.
fn vowel_start(line: &str) -> Vec<f32> {
    let (vowel_place, one_note) = (1, 1);
    let timing = SpeechTiming { pace: 1.0, consonants: PLAIN_CONSONANTS };
    let frames = frames_of(&Phrase::from_line(line).expect("the line reads"), timing);
    let first = (0..frames.len()).find(|at| frames[*at].sound == vowel_place).expect("a vowel");
    let start = first as f64 * f64::from(FRAME_LENGTH) / MILLISECONDS_A_SECOND;
    let playing = said_notes(line, &computer(&[]), one_note);
    playing[(start * RATE) as usize..((start + VOWEL_START_SECONDS) * RATE) as usize].to_vec()
}

/// b, d and g bend the vowel after them apart (eSpeak NG's Vowelin), as a person hears: the first 50 ms of [i] after
/// g stands 3 dB or more apart from it after b and after d in one third-octave band, as do those of [ɑ] and [o] after
/// each pair. Measured before the bends and with them: [i] after b and g 0.5 dB and 8.0, d and g 0.6 and 8.2; [ɑ]
/// b and d 7.3 and 30.8, b and g 20.3 and 34.3, d and g 11.7 and 13.2; [o] b and d 18.1 and 35.7, b and g 16.0 and
/// 21.6, d and g 3.8 and 16.2. [i] after b and after d stand 0.4 dB apart, both bends lowering its F2.
#[test]
fn a_consonant_bends_the_start_of_the_vowel_after_it() {
    let pairs = [
        ("/b IY/", "/g IY/"),
        ("/d IY/", "/g IY/"),
        ("/b AA/", "/d AA/"),
        ("/b AA/", "/g AA/"),
        ("/d AA/", "/g AA/"),
        ("/b OW/", "/d OW/"),
        ("/b OW/", "/g OW/"),
        ("/d OW/", "/g OW/"),
    ];
    let apart: Vec<(&str, &str, f64)> = pairs
        .iter()
        .map(|(first, second)| {
            (*first, *second, largest_band_change(&vowel_start(first), &vowel_start(second)))
        })
        .collect();
    assert!(apart.iter().all(|(.., change)| *change >= HEARD_BAND), "{apart:?}");
}

/// The span a hiss's spectrum is averaged over, window by window, in seconds; where its peak is looked for and how
/// finely, in hertz; and how many steps either side each step's power is averaged with, so that the peak is the hiss's
/// and not one noisy bin's.
const HISS_WINDOW_SECONDS: f64 = 0.01;
const HISS_LOWEST: f64 = 1_000.0;
const HISS_HIGHEST: f64 = 11_000.0;
const HISS_STEP: f64 = 100.0;
const HISS_SMOOTHING: usize = 3;
/// A vowel's level as Jongman, Wayland and Wong took it: its loudest three pitch periods, at the tests' pitch, A2.
const VOWEL_PERIODS_SECONDS: f64 = 3.0 / 110.0;

/// A consonant said before a vowel by the Computer: the playing, and the consonant's and the vowel's spans in seconds,
/// from the frames the front end gives them (the consonant's from its first noisy frame).
struct ConsonantBeforeVowel {
    playing: Vec<f32>,
    consonant: (f64, f64),
    vowel: (f64, f64),
}

fn consonant_before_vowel(line: &str) -> ConsonantBeforeVowel {
    let one_note = 1;
    let timing = SpeechTiming { pace: 1.0, consonants: PLAIN_CONSONANTS };
    let frames = frames_of(&Phrase::from_line(line).expect("the line reads"), timing);
    let frame_seconds = f64::from(FRAME_LENGTH) / MILLISECONDS_A_SECOND;
    let span_of = |is_in: &dyn Fn(&Frame) -> bool| {
        let first = frames.iter().position(is_in).expect("a frame");
        let last = frames.iter().rposition(is_in).expect("a frame");
        (first as f64 * frame_seconds, (last + 1) as f64 * frame_seconds)
    };
    let consonant = span_of(&|frame: &Frame| {
        frame.sound == 0 && (frame.source.frication > 0.0 || frame.source.aspiration > 0.0)
    });
    let vowel = span_of(&|frame: &Frame| frame.sound == 1);
    ConsonantBeforeVowel { playing: said_notes(line, &computer(&[]), one_note), consonant, vowel }
}

/// The samples of a span of a playing, in seconds.
fn span(playing: &[f32], (from, to): (f64, f64)) -> &[f32] {
    &playing[(from * RATE) as usize..(to * RATE) as usize]
}

/// Where a span's hiss is strongest, in hertz: its power at each step, averaged over its windows and with its
/// neighbors' either side.
fn hiss_peak(samples: &[f32]) -> f64 {
    let window = (HISS_WINDOW_SECONDS * RATE) as usize;
    let windows: Vec<&[f32]> = samples.chunks_exact(window).collect();
    let steps = ((HISS_HIGHEST - HISS_LOWEST) / HISS_STEP) as usize;
    let powers: Vec<f64> = (0..=steps)
        .map(|step| {
            let hertz = HISS_LOWEST + step as f64 * HISS_STEP;
            windows.iter().map(|samples| power_at(samples, hertz)).sum::<f64>()
        })
        .collect();
    let smoothed = |at: usize| {
        let (from, to) = (at.saturating_sub(HISS_SMOOTHING), (at + HISS_SMOOTHING).min(steps));
        powers[from..=to].iter().sum::<f64>() / (to - from + 1) as f64
    };
    let peak = (0..=steps).max_by(|a, b| smoothed(*a).total_cmp(&smoothed(*b))).unwrap_or(0);
    HISS_LOWEST + peak as f64 * HISS_STEP
}

/// How far a consonant stands under the vowel after it, in dB, as Jongman, Wayland and Wong measured it: the
/// consonant's level over its whole noise against the vowel's loudest three pitch periods.
fn under_its_vowel(said: &ConsonantBeforeVowel) -> f64 {
    let level = |samples: &[f32]| (energy_of(samples) / samples.len() as f64).sqrt();
    let consonant = level(span(&said.playing, said.consonant));
    let periods = (VOWEL_PERIODS_SECONDS * RATE) as usize;
    let step = (HISS_WINDOW_SECONDS * RATE) as usize / 2;
    let vowel = span(&said.playing, said.vowel)
        .windows(periods)
        .step_by(step)
        .map(level)
        .fold(0.0, f64::max);
    DECIBELS_A_DECADE * (vowel / consonant).log10()
}

/// Each fricative's hiss peaks where English speakers' does (Jongman, Wayland and Wong, "Acoustic characteristics of
/// English fricatives", JASA 108(3), 2000, Table 1: the mean spectral peak of s and z 6882 Hz, of sh and zh 3712 Hz,
/// over women and men, whose peaks average 6809 and 6066 Hz), said before [ɑ] by the Computer at its defaults: s and z
/// between 5.5 and 7.5 kHz, sh and zh between 3 and 4.5 kHz, as listeners hear them (Heinz and Stevens 1961, as the
/// paper gives them: a peak below 3 kHz is heard as sh, 4.5 to 6.5 kHz as s, above 6.5 kHz as f or th).
#[test]
fn each_hiss_peaks_where_english_speakers_hiss() {
    let wanted = [
        ("/s AA/", (5_500.0, 7_500.0)),
        ("/z AA/", (5_500.0, 7_500.0)),
        ("/SH AA/", (3_000.0, 4_500.0)),
        ("/ZH AA/", (3_000.0, 4_500.0)),
    ];
    let peaks: Vec<(&str, f64)> = wanted
        .iter()
        .map(|(line, _)| {
            let said = consonant_before_vowel(line);
            (*line, hiss_peak(span(&said.playing, said.consonant)))
        })
        .collect();
    let is_right =
        wanted.iter().zip(&peaks).all(|((_, (low, high)), (_, peak))| (low..=high).contains(&peak));
    assert!(is_right, "{peaks:?}");
}

/// Each fricative stands under the vowel after it as English speakers' does (Jongman, Wayland and Wong 2000, Table 3,
/// the noise against the vowel over voiced and voiceless together: f and v -17 dB, th and dh -18, s and z -10, sh and
/// zh -9.1; voiceless ones -11.1 and voiced ones -15.9 over every place, so a voiceless one stands 2.4 dB over its
/// place's mean and a voiced one 2.4 under), said before [ɑ] by the Computer at its defaults, within 3 dB.
#[test]
fn each_fricative_stands_under_its_vowel_as_english_speakers_do() {
    let (place_means, voicing_half) =
        ([("f", "v", 17.0), ("TH", "DH", 18.0), ("s", "z", 10.0), ("SH", "ZH", 9.1)], 2.4);
    let near = 3.0;
    let mut measured = Vec::new();
    for (voiceless, voiced, mean) in place_means {
        for (consonant, wanted) in [(voiceless, mean - voicing_half), (voiced, mean + voicing_half)]
        {
            let line = format!("/{consonant} AA/");
            let under = under_its_vowel(&consonant_before_vowel(&line));
            measured.push((consonant, wanted, under));
        }
    }
    let is_right = measured.iter().all(|(_, wanted, under)| (under - wanted).abs() <= near);
    assert!(is_right, "(sound, wanted dB under, measured): {measured:?}");
}

/// A velar plosive's burst takes its peak from the vowel after it, as a speaker's does, the tongue meeting the palate
/// further forward before a front vowel: k's and g's bursts before [i] peak at least 500 Hz above theirs before [u].
#[test]
fn a_velar_burst_peaks_higher_before_a_front_vowel() {
    let (apart, velars) = (500.0, ["k", "g"]);
    let burst_peak = |line: &str| {
        let said = consonant_before_vowel(line);
        let burst_seconds = 0.02;
        let (from, _) = said.consonant;
        hiss_peak(span(&said.playing, (from, from + burst_seconds)))
    };
    let peaks: Vec<(&str, f64, f64)> = velars
        .iter()
        .map(|plosive| {
            (
                *plosive,
                burst_peak(&format!("/{plosive} IY/")),
                burst_peak(&format!("/{plosive} UW/")),
            )
        })
        .collect();
    assert!(peaks.iter().all(|(_, front, back)| front - back >= apart), "{peaks:?}");
}

/// The power of each sound Sacia and Beck measured said in words alone ("The power of fundamental speech sounds", Bell
/// System Technical Journal 5(3), 1926, Table V, column B, the normal values of peak power, in their arbitrary units),
/// with its key word, written as Speech's sound. ER is only in column A (conversational mean power), against its top
/// (AA) there.
const AA_POWER: f64 = 1430.0;
const VOWEL_POWERS: [(&str, f64); 10] = [
    ("AO", 688.0),  // talk
    ("OW", 630.0),  // tone
    ("EY", 632.0),  // tape
    ("EH", 975.0),  // ten
    ("AH", 688.0),  // ton
    ("UW", 344.0),  // tool
    ("IY", 402.0),  // teem
    ("AE", 2170.0), // tap
    ("IH", 688.0),  // tip
    ("UH", 688.0),  // took
];
const ER_AGAINST_AA: (f64, f64) = (384.0, 1380.0);
/// How near a sound stands to its measured level, in dB.
const NEAR_MEASURED: f64 = 1.0;

/// The middle half of a sound's frames in a line said at the voice's defaults, in seconds: its steady part, where the
/// formants have left the sounds beside it.
fn middle_of(line: &str, sound: usize) -> (f64, f64) {
    let timing = SpeechTiming { pace: 1.0, consonants: PLAIN_CONSONANTS };
    let frames = frames_of(&Phrase::from_line(line).expect("the line reads"), timing);
    let first = frames.iter().position(|frame| frame.sound == sound).expect("the sound has frames");
    let end =
        frames.iter().rposition(|frame| frame.sound == sound).expect("the sound has frames") + 1;
    let quarters = 4;
    let quarter = (end - first) / quarters;
    let frame_seconds = f64::from(FRAME_LENGTH) / MILLISECONDS_A_SECOND;
    ((first + quarter) as f64 * frame_seconds, (end - quarter) as f64 * frame_seconds)
}

/// The mean level of some samples, in dB.
fn level_of(samples: &[f32]) -> f64 {
    DECIBELS_A_DECADE / 2.0 * (energy_of(samples) / samples.len() as f64).log10()
}

/// A sound's mean level over its middle in a line said by the Computer at its defaults, in dB.
fn middle_level(line: &str, sound: usize) -> f64 {
    middle_level_in(line, sound, &computer(&[]))
}

/// A sound's mean level over its middle in a line said with some settings, in dB.
fn middle_level_in(line: &str, sound: usize, settings: &[(&str, Data)]) -> f64 {
    level_of(span(&said_notes(line, settings, 1), middle_of(line, sound)))
}

/// A power against another as Sacia and Beck give them, in dB.
fn power_apart(power: f64, against: f64) -> f64 {
    DECIBELS_A_DECADE / 2.0 * (power / against).log10()
}

/// Each vowel said alone stands against [ɑ] within 1 dB of where English speakers' stands, as Sacia and Beck measured
/// it: [æ] 1.8 dB over [ɑ], the open and middle vowels 2 to 4 dB under, [u] and [i] 6 dB under.
#[test]
fn each_vowel_stands_against_ah_as_english_speakers_vowels_do() {
    let aa = middle_level("/AA/", 0);
    let mut wanted: Vec<(&str, f64)> =
        VOWEL_POWERS.iter().map(|(vowel, power)| (*vowel, power_apart(*power, AA_POWER))).collect();
    wanted.push(("ER", power_apart(ER_AGAINST_AA.0, ER_AGAINST_AA.1)));
    let apart: Vec<(&str, f64, f64)> = wanted
        .into_iter()
        .map(|(vowel, wanted)| (vowel, middle_level(&format!("/{vowel}/"), 0) - aa, wanted))
        .collect();
    let far: Vec<_> =
        apart.iter().filter(|(_, said, wanted)| (said - wanted).abs() > NEAR_MEASURED).collect();
    assert!(far.is_empty(), "{far:?} of {apart:?}");
}

/// Each nasal and l, said between two [ɑ], stands under the first within 1 dB of where English speakers' stands under
/// [ɑ], as Sacia and Beck measured them: n 12.6 dB under, m 8.9, ng 9.5 and l 8.2.
#[test]
fn each_nasal_and_l_stands_under_ah_as_english_speakers_do() {
    // Each with its key word: no, me, ring, let.
    let powers = [("n", 78.0), ("m", 185.0), ("NG", 162.0), ("l", 218.0)];
    let apart: Vec<(&str, f64, f64)> = powers
        .iter()
        .map(|(consonant, power)| {
            let line = format!("/AA {consonant} AA/");
            let said = middle_level(&line, 1) - middle_level(&line, 0);
            (*consonant, said, power_apart(*power, AA_POWER))
        })
        .collect();
    let far: Vec<_> =
        apart.iter().filter(|(_, said, wanted)| (said - wanted).abs() > NEAR_MEASURED).collect();
    assert!(far.is_empty(), "{far:?} of {apart:?}");
}

/// Every way Speech sounds its plain voice: the Computer with each Source, and Toy.
fn every_voice() -> Vec<Vec<(&'static str, Data)>> {
    let sources = [spec::SAW, spec::GLOTTAL, spec::PULSE];
    let mut voices: Vec<Vec<(&'static str, Data)>> =
        sources.iter().map(|source| computer(&[(spec::SOURCE, text(source))])).collect();
    voices.push(toy(&[]));
    voices
}

/// w, y and r, said between two [ɑ], each stand well under the vowel they lead into, in every voice, as Klatt voices a
/// sonorant about 10 dB under its vowel ("Software for a cascade/parallel formant synthesizer", JASA 67(3), 1980, p.
/// 987).
#[test]
fn w_y_and_r_stand_well_under_the_vowel_they_lead_into() {
    let least_under = 6.0;
    let sonorants = ["w", "y", "r"];
    let (sonorant_place, vowel_place) = (1, 2);
    let near: Vec<(&str, usize, f64)> = sonorants
        .iter()
        .flat_map(|sonorant| (0..every_voice().len()).map(move |voice| (*sonorant, voice)))
        .map(|(sonorant, voice)| {
            let (line, settings) = (format!("/AA {sonorant} AA/"), &every_voice()[voice]);
            let vowel = middle_level_in(&line, vowel_place, settings);
            (sonorant, voice, vowel - middle_level_in(&line, sonorant_place, settings))
        })
        .collect();
    assert!(near.iter().all(|(.., under)| *under >= least_under), "{near:?}");
}

/// A long flat C3 saying "danger danger will robinson" rings no high tone on the r of "robinson": the note's fourth
/// harmonic, 1047 Hz, which falls on r's second formant (1060 Hz), stands at least 14 dB under the same harmonic in the
/// vowel after it, however the voice is made; with r voiced as loud as a vowel it stood 6 to 11 dB under.
#[test]
fn a_flat_c3_rings_no_high_tone_on_an_r() {
    let (c3, line, r, vowel) = (60.0, "danger danger will robinson", 13, 14);
    let least_under = 14.0;
    let pitch_hz = llamatron_synthesis::synth::oscillators::frequency_of(c3);
    let (over_the_third, under_the_fifth) = (3.5, 4.5);
    let fourth_harmonic = (over_the_third * pitch_hz, under_the_fifth * pitch_hz);
    let under: Vec<f64> = every_voice()
        .iter()
        .map(|settings| {
            let playing = said_notes_at(line, settings, 1, c3);
            let tone_in = |sound| {
                harmonics_power(span(&playing, middle_of(line, sound)), pitch_hz, fourth_harmonic)
            };
            tone_in(vowel) - tone_in(r)
        })
        .collect();
    assert!(under.iter().all(|under| *under >= least_under), "{under:?}");
}

/// A stressed vowel is louder than an unstressed one, a stressed vowel of a word typed in capitals louder still, and a
/// line's last vowel held near an unstressed one, as eSpeak NG's English amplitudes set them (18 unstressed, 20
/// stressed, 25 in capitals, at most 19 last): 0.9, 2.9 and 0.5 dB over an unstressed vowel, within 0.3 dB.
#[test]
fn a_stressed_vowel_is_louder_than_an_unstressed_one_and_one_in_capitals_louder_still() {
    let near = 0.3;
    let (stressed_first, unstressed_last) = ("/b'AA bAA/", 3);
    let stress = middle_level(stressed_first, 1) - middle_level(stressed_first, unstressed_last);
    let bob = "bob bob";
    let emphasized = middle_level("BOB bob", 1) - middle_level(bob, 1);
    let bob_last = 4;
    let last = middle_level(bob, bob_last) - middle_level(stressed_first, unstressed_last);
    let (stressed_over, emphasized_over, last_over) = (0.92, 2.85, 0.46);
    let wanted =
        [(stress, stressed_over), (emphasized + stressed_over, emphasized_over), (last, last_over)];
    assert!(wanted.iter().all(|(said, want)| (said - want).abs() < near), "{wanted:?}");
}

/// The mean power of a steady span's harmonics of a pitch between two frequencies, in dB, read through a Hann window so
/// that the strong low harmonics' leakage does not cover the weak high ones.
fn harmonics_power(span: &[f32], pitch_hz: f64, (low, high): (f64, f64)) -> f64 {
    let length = span.len() as f64;
    let half = 0.5;
    let windowed: Vec<f32> = span
        .iter()
        .enumerate()
        .map(|(at, value)| {
            let hann = half - half * (std::f64::consts::TAU * at as f64 / length).cos();
            value * hann as f32
        })
        .collect();
    let (first, last) = ((low / pitch_hz).ceil() as usize, (high / pitch_hz).floor() as usize);
    let power: f64 = (first..=last)
        .map(|harmonic| strength_at(&windowed, harmonic as f64 * pitch_hz))
        .map(|strength| squared(strength / length))
        .sum();
    DECIBELS_A_DECADE / 2.0 * power.log10()
}

/// The Computer's voice has a top, as eSpeak NG's Klatt renderer gives its voice with F6 to F8 at 6500, 7000 and 8000
/// Hz: a vowel's harmonics from 6 to 7.5 kHz stand over those from 5 to 6 kHz, at each Source, where the five formants
/// alone fell 60 dB an octave above F5. Measured, [ɑ] with the Saw: 72 dB under its power below 1 kHz from 6 to 7.5
/// kHz, 4 dB over 5 to 6 kHz; 93 and 13 under before.
#[test]
fn the_computers_voice_peaks_at_its_top_between_six_and_seven_and_a_half_kilohertz() {
    let (one_note, steady) = (1, (0.08, 0.18));
    let (under_the_top, the_top) = ((5_000.0, 6_000.0), (6_000.0, 7_500.0));
    let pitch_hz = llamatron_synthesis::synth::oscillators::frequency_of(PITCH);
    let sources = [spec::SAW, spec::GLOTTAL, spec::PULSE];
    let readings: Vec<(&str, &str, f64)> = sources
        .iter()
        .flat_map(|source| ["/AA/", "/IY/"].map(|line| (*source, line)))
        .map(|(source, line)| {
            let playing = said_notes(line, &computer(&[(spec::SOURCE, text(source))]), one_note);
            let span = span(&playing, steady);
            let over = harmonics_power(span, pitch_hz, the_top)
                - harmonics_power(span, pitch_hz, under_the_top);
            (source, line, over)
        })
        .collect();
    assert!(readings.iter().all(|(.., over)| *over > 0.0), "{readings:?}");
}
