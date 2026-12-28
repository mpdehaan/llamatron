// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the synths' tests share, those of every control and those of one part: an instrument of a sound, its notes
//! played by the patch or by the engine, the energy of what it plays, and a Mod Matrix route.

use std::f64::consts::{PI, TAU};

use llamatron_backend::constants::wire::event::{NOTE_OFF, NOTE_ON};
use llamatron_backend::engine::{AudioEngine, EngineEvent};
use llamatron_backend::instrument::patch::voice::{NoteStart, Voice};
use llamatron_backend::instrument::patch::Patch;
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::Rational;
use llamatron_model::objects::instrument::named_keyswitch::{
    NamedKeyswitch, NAME as KEYSWITCH_NAME,
};
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::instrument::{Instrument, SOUND};
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::dsp::{CENTS_A_SEMITONE, MAX_VELOCITY, SEMITONES_AN_OCTAVE};
use llamatron_synthesis::synth::note_details::{NoteDetails, NoteMarks, NoteStyle, Techniques};
use llamatron_synthesis::synth::oscillators;
use llamatron_synthesis::synth::oscillators::speech::{LineFit, SaidLine};
use llamatron_synthesis::synth::sound::SynthSound;
use llamatron_tests::sounds::{built_in, sent_spec, settings, SAID_LINE_PLACE};

/// The sample rate the notes are played at, the note, its velocity, how long it is held and how long it rings after.
pub(crate) const RATE: f64 = 48000.0;

pub(crate) const PITCH: f64 = 45.0;

pub(crate) const VELOCITY: f64 = 0.9;

/// The scenario's first note: the test pitch struck at the very start, at the test velocity, on the first instrument.
pub(crate) fn first_note() -> NoteStart {
    let words_line = SAID_LINE_PLACE;
    NoteStart {
        id: 1,
        instrument: 0,
        pitch: PITCH,
        start: 0,
        level: VELOCITY,
        hit: None,
        words_line,
        marks: NoteMarks::default(),
    }
}

pub(crate) const HELD_SECONDS: f64 = 0.5;

pub(crate) const RINGING_SECONDS: f64 = 0.5;

/// When the notes of a phrase start, how long each is held and how long the phrase is heard, in seconds: none starts as
/// playing does, so that a hand lands before each, and no LFO of a rate a person can set is at one place of its cycle at
/// all three.
const PHRASE_STARTS: [f64; 3] = [0.137, 0.408, 0.731];
const PHRASE_NOTE_SECONDS: f64 = 0.2;
const PHRASE_SECONDS: f64 = 1.2;

pub(crate) const CHUNK: usize = 256;

/// How different two playings must be, as a share of the louder's energy, to count as a different sound.
pub(crate) const LEAST_CHANGE: f64 = 1e-6;

/// An instrument playing a sound built as data.
pub(crate) fn instrument(sound: Data) -> Instrument {
    built_in(sound)
}

/// A sound's settings, each a name and a value.
pub(crate) fn sound(pairs: &[(&str, Data)]) -> Data {
    settings(pairs)
}

/// A setting's text value.
pub(crate) fn text(value: &str) -> Data {
    Data::text(value)
}

/// A setting's whole-number value.
pub(crate) fn whole(value: i128) -> Data {
    Data::Whole(value)
}

/// A setting switched off.
pub(crate) fn switched_off() -> Data {
    Data::Bool(false)
}

/// A part of a sound by its type alone.
pub(crate) fn typed(kind: &str) -> Data {
    sound(&[(spec::TYPE, text(kind))])
}

/// A Mod Matrix slot from a source to a destination at an amount in percent, with no via.
pub(crate) fn route(source: &str, destination: &str, amount: i128) -> Data {
    sound(&[
        (spec::SOURCE, text(source)),
        (spec::VIA, text(spec::NONE)),
        (spec::DESTINATION, text(destination)),
        (spec::AMOUNT, whole(amount)),
    ])
}

/// The instrument with its sound replaced.
pub(crate) fn with_sound(instrument: &Instrument, sound: &Data) -> Instrument {
    let mut changed = instrument.clone();
    changed.set(&SOUND, Some(SynthSound::from_data(sound))).expect("a sound the synth plays");
    changed
}

/// The band-pass's sharpness, and how many cycles of its frequency it is left to settle before it is read.
const BAND_Q: f64 = 2.0;
const SETTLING_CYCLES: usize = 2;
/// How far from a frequency's period its pitch is searched for, as a share of it.
const SEARCHED_SHARE: f64 = 0.03;
/// How many of the times between the two windows a partial's phase is read in there are in the samples read.
const PHASES_APART: usize = 4;

/// The samples through a band-pass at a frequency (R. Bristow-Johnson's band-pass of constant peak), so that only the
/// partial there is left.
fn band_passed(samples: &[f32], hertz: f64) -> Vec<f32> {
    let omega = TAU * hertz / RATE;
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
pub(crate) fn pitch_near(samples: &[f32], hertz: f64) -> f64 {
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

/// The phase of one frequency in some samples, against a wave of it from their first, through a Hann window.
fn phase_of(samples: &[f32], hertz: f64) -> f64 {
    let length = samples.len() as f64;
    let (mut across, mut turned) = (0.0, 0.0);
    for (at, sample) in samples.iter().enumerate() {
        let weighted = f64::from(*sample) * hann_weight(at as f64 / length);
        let (sine, cosine) = (TAU * hertz * at as f64 / RATE).sin_cos();
        across += weighted * cosine;
        turned -= weighted * sine;
    }
    turned.atan2(across)
}

/// The mean frequency of the one partial near a frequency in a few hundredths of a second, by how far its phase turns
/// between two windows a quarter of the samples apart.
pub(crate) fn partial_near(samples: &[f32], hertz: f64) -> f64 {
    let apart = samples.len() / PHASES_APART;
    let length = samples.len() - apart;
    let [earlier, later] = [0, apart].map(|from| phase_of(&samples[from..from + length], hertz));
    let expected = TAU * hertz * apart as f64 / RATE;
    let ahead = (later - earlier - expected + PI).rem_euclid(TAU) - PI;
    hertz + ahead * RATE / (TAU * apart as f64)
}

/// How far one frequency is above another, in cents.
pub(crate) fn cents(higher: f64, lower: f64) -> f64 {
    CENTS_A_SEMITONE * SEMITONES_AN_OCTAVE * (higher / lower).log2()
}

/// The slot of a technique an instrument's Keyswitch Map names.
pub(crate) fn slot_named(played: &Instrument, name: &str) -> usize {
    let is_named = |slot: &Option<NamedKeyswitch>| {
        slot.as_ref().and_then(|keyswitch| keyswitch.own(&KEYSWITCH_NAME)).as_deref() == Some(name)
    };
    played.keyswitch_map().iter().position(is_named).unwrap_or_else(|| panic!("{name} has a slot"))
}

/// The marks a note of a pitch is sent to an instrument with: placed by the instrument's own placing, alone, as the
/// realizer places a clip's note, where it plays in lanes; else as given.
pub(crate) fn placed_marks(instrument: &Instrument, pitch: f64, marks: NoteMarks) -> NoteMarks {
    placed_chord(instrument, &[(pitch, marks)])[0]
}

/// The marks notes started together are sent to an instrument with: placed as one chord by the instrument's own
/// placing where it plays in lanes; else as given.
pub(crate) fn placed_chord(instrument: &Instrument, notes: &[(f64, NoteMarks)]) -> Vec<NoteMarks> {
    oscillators::placed_together(&Sound::of(instrument).part(spec::OSCILLATORS), notes)
}

/// What a note of a pitch with marks carries to an instrument: the line of Words it says to a speech synth, and its
/// marks, placed.
pub(crate) fn sent_details(instrument: &Instrument, pitch: f64, marks: NoteMarks) -> NoteDetails {
    let part = Sound::of(instrument).part(spec::OSCILLATORS);
    let is_speech = part.get(spec::TYPE) == Some(&text(spec::SPEECH));
    let line = SaidLine { line: 0, length: Rational::from(1), fit: LineFit::Natural };
    let marks = placed_marks(instrument, pitch, marks);
    NoteDetails { words_line: is_speech.then_some(line), marks }
}

/// A note struck at the start on an instrument, for the engine to play, placed as playback places it.
pub(crate) fn struck_on(instrument: &Instrument, pitch: f64) -> EngineEvent {
    let marks = placed_marks(instrument, pitch, NoteMarks::default());
    EngineEvent { details: marks.into(), ..struck(pitch) }
}

/// One note of an instrument, held and released, sample by sample.
pub(crate) fn played(instrument: &Instrument) -> Vec<f32> {
    played_notes(instrument, &[PITCH])
}

/// How an instrument is played to hear what a route moves: one held note, which a slow move adds up over, or a phrase,
/// each of whose notes a hand lands before.
#[derive(Clone, Copy, Debug)]
pub(crate) enum PlayedAs {
    HeldNote,
    Phrase,
}

impl PlayedAs {
    pub(crate) const ALL: [PlayedAs; 2] = [PlayedAs::HeldNote, PlayedAs::Phrase];

    /// What an instrument plays so, its notes marked with techniques.
    pub(crate) fn played(self, instrument: &Instrument, techniques: Techniques) -> Vec<f32> {
        match self {
            PlayedAs::HeldNote => played_marked(instrument, techniques),
            PlayedAs::Phrase => played_phrase(instrument, techniques),
        }
    }
}

/// One note of an instrument marked with techniques, held and released, sample by sample.
fn played_marked(instrument: &Instrument, techniques: Techniques) -> Vec<f32> {
    let style = NoteStyle { techniques, ..NoteStyle::NONE };
    played_notes_marked(instrument, &[PITCH], NoteMarks { style, ..NoteMarks::default() })
}

/// A phrase of three notes of an instrument marked with techniques, as playback sends them to the engine: its left side.
fn played_phrase(instrument: &Instrument, techniques: Techniques) -> Vec<f32> {
    let style = NoteStyle { techniques, ..NoteStyle::NONE };
    let details = sent_details(instrument, PITCH, NoteMarks { style, ..NoteMarks::default() });
    let at = |seconds: f64| (seconds * RATE) as i64;
    let mut engine = engine_of(instrument);
    for start in PHRASE_STARTS {
        let starts = EngineEvent { sample: at(start), details, ..struck(PITCH) };
        schedule_note(&mut engine, starts, at(start + PHRASE_NOTE_SECONDS));
    }
    rendered(&mut engine, at(PHRASE_SECONDS)).0
}

/// Notes of an instrument one after another, each held and released, the next starting as the last ends, sample by
/// sample, so that what one note leaves the next can be heard.
pub(crate) fn played_notes(instrument: &Instrument, pitches: &[f64]) -> Vec<f32> {
    played_notes_marked(instrument, pitches, NoteMarks::default())
}

/// Notes of an instrument with marks, one after another, as `played_notes` plays them.
fn played_notes_marked(instrument: &Instrument, pitches: &[f64], marks: NoteMarks) -> Vec<f32> {
    let spec = sent_spec(instrument);
    let mut patch = Patch::compiled(&spec, RATE);
    let note_samples = ((HELD_SECONDS + RINGING_SECONDS) * RATE) as i64;
    let held = (HELD_SECONDS * RATE) as i64;
    let mut out = Vec::new();
    for (number, pitch) in pitches.iter().enumerate() {
        let begins = number as i64 * note_samples;
        let mut voice = Voice::new(NoteStart {
            id: number as u64 + 1,
            pitch: *pitch,
            start: begins,
            marks: placed_marks(instrument, *pitch, marks),
            ..first_note()
        });
        patch.begin(&mut voice);
        let mut start = begins;
        while start < begins + note_samples {
            let frames = CHUNK.min((begins + note_samples - start) as usize);
            if start + frames as i64 > begins + held && voice.release_at.is_none() {
                voice.release_at = Some(begins + held);
            }
            patch.ready(frames);
            patch.buffer[..frames].fill(0.0);
            patch.play(&mut voice, start, frames);
            patch.finish(frames);
            out.extend_from_slice(&patch.buffer[..frames]);
            start += frames as i64;
        }
    }
    out
}

/// An engine playing an instrument as playback sends it.
pub(crate) fn engine_of(instrument: &Instrument) -> AudioEngine {
    let mut engine = AudioEngine::new(RATE, None);
    engine.set_instrument(0, Box::new(Patch::compiled(&sent_spec(instrument), RATE)));
    engine
}

/// A note as the engine is sent it: its pitch and marks, the samples it starts and ends at, and how hard it is struck,
/// from 0 to 1.
#[derive(Clone, Copy)]
pub(crate) struct NoteAtSample {
    pub(crate) pitch: f64,
    pub(crate) marks: NoteMarks,
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) velocity: f64,
}

/// Send an engine a note's start, and its end at a sample.
fn schedule_note(engine: &mut AudioEngine, starts: EngineEvent, end: i64) {
    let EngineEvent { pitch, velocity, details, .. } = starts;
    let ends = EngineEvent { sample: end, kind: NOTE_OFF, velocity, details, ..struck(pitch) };
    engine.schedule(starts);
    engine.schedule(ends);
}

/// Send an engine the start and the end of each note.
pub(crate) fn schedule_notes(engine: &mut AudioEngine, notes: &[NoteAtSample]) {
    for note in notes {
        let starts = EngineEvent {
            sample: note.start as i64,
            velocity: note.velocity * MAX_VELOCITY,
            details: note.marks.into(),
            ..struck(note.pitch)
        };
        schedule_note(engine, starts, note.end as i64);
    }
}

/// What the engine plays of an instrument holding a note for some seconds: its left and right.
pub(crate) fn held_for(instrument: &Instrument, pitch: f64, seconds: f64) -> (Vec<f32>, Vec<f32>) {
    let mut engine = engine_of(instrument);
    engine.schedule(struck_on(instrument, pitch));
    rendered(&mut engine, (seconds * RATE) as i64)
}

/// A note struck at the start, for the engine to play.
pub(crate) fn struck(pitch: f64) -> EngineEvent {
    EngineEvent {
        sample: 0,
        order: 0,
        kind: NOTE_ON,
        instrument: 0,
        pitch,
        velocity: VELOCITY * MAX_VELOCITY,
        hit: None,
        lands_before: 0,
        details: NoteDetails::default(),
    }
}

/// What an engine plays up to a sample, a chunk at a time: its left and right.
pub(crate) fn rendered(engine: &mut AudioEngine, end: i64) -> (Vec<f32>, Vec<f32>) {
    let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
    let (mut lefts, mut rights) = (Vec::new(), Vec::new());
    let mut start = 0;
    while start < end {
        engine.render(start, &mut left, &mut right);
        lefts.extend_from_slice(&left);
        rights.extend_from_slice(&right);
        start += CHUNK as i64;
    }
    (lefts, rights)
}

/// An instrument's Volume, in percent, low enough that the output's limiter, which looks a span ahead and so plays a
/// span's peaks as the span's length has them, never acts.
pub(crate) const UNDER_THE_LIMITER: i128 = 25;

/// How far apart a sound worked out in spans and one sample at a time may be, sample by sample: the rounding of the float
/// arithmetic, a millionth of full scale.
pub(crate) const SAME_WITHIN: f32 = 1e-6;

/// One span a sample long: a sound worked out one sample at a time.
pub(crate) const ONE_SAMPLE: usize = 1;

/// The left channel of events played on a sound by the engine for a number of samples, worked out in spans of a length.
pub(crate) fn played_in_spans(
    sound: &Data,
    events: Vec<EngineEvent>,
    span: usize,
    samples: usize,
) -> Vec<f32> {
    let mut engine = engine_of(&instrument(sound.clone()));
    engine.set_span(span);
    for event in events {
        engine.schedule(event);
    }
    let (mut left, mut right) = (vec![0.0; samples], vec![0.0; samples]);
    engine.render(0, &mut left, &mut right);
    left
}

/// Whether an engine's keys sound from one tone source they share, whose sound depends on the span's length from a
/// fresh note's start on.
pub(crate) fn shares_source(engine: &str) -> bool {
    oscillators::compiled(&typed(engine), RATE).has_shared_source()
}

/// The largest difference between two playings, sample by sample.
pub(crate) fn largest_difference(one: &[f32], other: &[f32]) -> f32 {
    one.iter().zip(other).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max)
}

/// The left and right summed, as a mono speaker plays them.
pub(crate) fn mono(left: &[f32], right: &[f32]) -> Vec<f64> {
    left.iter().zip(right).map(|(left, right)| f64::from(*left) + f64::from(*right)).collect()
}

/// The times, in samples, at which a sound rises through zero, each placed between its two samples.
pub(crate) fn rises(samples: &[f64]) -> Vec<f64> {
    let pair_length = 2;
    samples
        .windows(pair_length)
        .enumerate()
        .filter(|(_, pair)| pair[0] < 0.0 && pair[1] >= 0.0)
        .map(|(place, pair)| place as f64 + pair[0] / (pair[0] - pair[1]))
        .collect()
}

/// The frequency of a wave that rises through zero once a cycle, from its first and last rises, in hertz.
pub(crate) fn hertz_of(samples: &[f64]) -> f64 {
    let times = rises(samples);
    let (first, last) = (times[0], times[times.len() - 1]);
    (times.len() - 1) as f64 * RATE / (last - first)
}

/// The energy of samples at one frequency, read by one bin of a Fourier transform.
pub(crate) fn energy_of_bin(samples: &[f64], hertz: f64) -> f64 {
    goertzel_energy(samples.iter().copied(), hertz)
}

/// The energy of samples at one frequency, by Goertzel's recursion, one multiplication and two sums a sample.
fn goertzel_energy(samples: impl Iterator<Item = f64>, hertz: f64) -> f64 {
    let coefficient = 2.0 * (TAU * hertz / RATE).cos();
    let (mut last, mut before) = (0.0, 0.0);
    for sample in samples {
        (last, before) = (sample + coefficient * last - before, last);
    }
    squared(last) + squared(before) - coefficient * last * before
}

/// A value squared.
pub(crate) fn squared(value: f64) -> f64 {
    value * value
}

/// The energy of some samples: the sum of their squares.
pub(crate) fn energy_of(samples: &[f32]) -> f64 {
    samples.iter().map(|sample| squared(*sample as f64)).sum()
}

/// The weights of four samples in a row whose sum is their third difference.
const THIRD_DIFFERENCE: [f32; 4] = [-1.0, 3.0, -3.0, 1.0];

/// The sharpest turn of some samples: their largest third difference, which a slow tone hardly moves and a step or a cut
/// moves by its whole jump.
pub(crate) fn sharpest_turn(samples: &[f32]) -> f64 {
    let turn = |four: &[f32]| {
        let weighted = four.iter().zip(THIRD_DIFFERENCE).map(|(sample, weight)| sample * weight);
        f64::from(weighted.sum::<f32>().abs())
    };
    samples.windows(THIRD_DIFFERENCE.len()).map(turn).fold(0.0, f64::max)
}

/// How far before and after an edit a click is looked for, in samples: past the longest fade.
const BEFORE_EDIT: usize = 256;
const AFTER_EDIT: usize = 2048;

/// How much sharper than either sound alone the sound across an edit may turn: a fade's or a glide's blend of the two,
/// and the echoes and copies its effects then ring with, stay within it; a cut from one to the other does not.
pub(crate) const CLICK_MARGIN: f64 = 3.0;

/// The sharpest an edit's glide may turn the sound past CLICK_MARGIN times either sound alone, as a share of the turn
/// a cut from the old sound to the new makes: a resonant filter's own peak rings a little as its Resonance glides up in
/// 10 ms (five times either sound alone at full Resonance, thirteen thousand times less than a cut), which a slower
/// glide would not ring.
const CLICK_UNDER_CUT: f64 = 1e-3;

/// The quietest turn across an edit that can be heard, as a share of full scale: 100 dB under it, where a tape's tail
/// lets go of its last millionths as its Drive glides (its turn 6e-6 against the tail's own 3e-7).
const QUIETEST_HEARD_TURN: f64 = 1e-5;

/// The cuts from one sound to the other tried at and after an edit, an eighth of the test note's cycle apart (110 Hz
/// at 48 kHz), so that one falls where the two sounds stand apart, whatever phase the note started at.
const CUTS: usize = 4;
const CUT_SPACING: usize = 55;

/// A sound edited at a sample, played three ways: with the edit, without it, and as the edit leaves it from the start.
pub(crate) struct EditPlayings<'p> {
    pub(crate) edited: &'p [f32],
    pub(crate) unedited: &'p [f32],
    pub(crate) edited_alone: &'p [f32],
    pub(crate) edit: usize,
}

/// How sharply a sound turns about an edit: across the edit, either sound alone there, and the sharpest of the cuts
/// from the unedited sound to the edited one about it.
pub(crate) struct EditTurns {
    pub(crate) across: f64,
    pub(crate) alone: f64,
    pub(crate) cut: f64,
}

/// How many chunks a note is held before an edit, and in all; and the sample the edit is taken at.
const CHUNKS_BEFORE_EDIT: usize = 40;
const EDITED_CHUNKS: usize = 80;
pub(crate) const EDITED_AT: usize = CHUNKS_BEFORE_EDIT * CHUNK;

/// A note held while one instrument plays, and the edit that makes it another taken by the engine at EDITED_AT, as
/// playback sends both, sample by sample.
pub(crate) fn held_through_edit(before: &Instrument, after: &Instrument) -> Vec<f32> {
    let mut engine = engine_of(before);
    engine.schedule(struck_on(before, PITCH));
    let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
    let mut out = Vec::new();
    for chunk in 0..EDITED_CHUNKS {
        if chunk == CHUNKS_BEFORE_EDIT {
            engine.set_instrument(0, Box::new(Patch::compiled(&sent_spec(after), RATE)));
        }
        engine.render((chunk * CHUNK) as i64, &mut left, &mut right);
        out.extend_from_slice(&left);
    }
    out
}

/// How sharply a held note's sound turns about an edit from one instrument to another.
pub(crate) fn turns_of_edit(before: &Instrument, after: &Instrument) -> EditTurns {
    let edited = held_through_edit(before, after);
    let unedited = held_through_edit(before, before);
    let edited_alone = held_through_edit(after, after);
    edit_turns(&EditPlayings {
        edited: &edited,
        unedited: &unedited,
        edited_alone: &edited_alone,
        edit: EDITED_AT,
    })
}

/// The sharpest turn of a playing about an edit at a sample.
pub(crate) fn sharpest_turn_about(playing: &[f32], edit: usize) -> f64 {
    sharpest_turn(&playing[edit - BEFORE_EDIT..edit + AFTER_EDIT])
}

/// How sharply a sound edited while it plays turns about the edit, played three ways.
pub(crate) fn edit_turns(playings: &EditPlayings<'_>) -> EditTurns {
    let EditPlayings { edited, unedited, edited_alone, edit } = *playings;
    let alone = sharpest_turn_about(unedited, edit).max(sharpest_turn_about(edited_alone, edit));
    let cut_at = |place: usize| -> Vec<f32> {
        unedited[..place].iter().chain(&edited_alone[place..]).copied().collect()
    };
    let cut = (0..CUTS)
        .map(|cut| sharpest_turn_about(&cut_at(edit + cut * CUT_SPACING), edit))
        .fold(0.0, f64::max);
    EditTurns { across: sharpest_turn_about(edited, edit), alone, cut }
}

impl EditTurns {
    /// Whether a cut from one sound to the other clicks there, and so whether the edit could.
    pub(crate) fn can_click(&self) -> bool {
        self.cut > self.alone * CLICK_MARGIN
    }

    /// Whether the edit clicks: turns the sound sharper than CLICK_MARGIN times either sound alone.
    pub(crate) fn clicks(&self) -> bool {
        self.across > self.alone * CLICK_MARGIN
    }

    /// Whether the edit clicks where a cut would, by more than CLICK_UNDER_CUT of the cut's turn and louder than
    /// QUIETEST_HEARD_TURN: not glided.
    pub(crate) fn is_unglided(&self) -> bool {
        let heard = self.across > QUIETEST_HEARD_TURN;
        self.can_click() && self.clicks() && self.across > CLICK_UNDER_CUT * self.cut && heard
    }
}

/// The Hann window's half height.
const HANN_HALF: f64 = 0.5;

/// The Hann window's weight at a share of its length.
fn hann_weight(share: f64) -> f64 {
    HANN_HALF - HANN_HALF * (TAU * share).cos()
}

/// The power of one frequency in a window of samples, Hann-weighted.
pub(crate) fn power_at(samples: &[f32], hertz: f64) -> f64 {
    let length = samples.len() as f64;
    let weighted = |(at, value): (usize, &f32)| f64::from(*value) * hann_weight(at as f64 / length);
    goertzel_energy(samples.iter().enumerate().map(weighted), hertz) / squared(length)
}

/// How far apart two playings are: the energy of their difference as a share of the louder's, none between two silences.
pub(crate) fn energy_apart(first: &[f32], second: &[f32]) -> f64 {
    let difference: f64 =
        first.iter().zip(second).map(|(a, b)| squared(*a as f64 - *b as f64)).sum();
    let louder = energy_of(first).max(energy_of(second));
    difference / louder.max(f64::MIN_POSITIVE)
}

/// Whether two playings differ by more than LEAST_CHANGE of the louder's energy.
pub(crate) fn differs(first: &[f32], second: &[f32]) -> bool {
    energy_apart(first, second) > LEAST_CHANGE
}

/// Whether moving an envelope's Attack changes how a sound plays: whether the envelope reaches anything heard.
pub(crate) fn envelope_heard(base: &Data, envelope: &str) -> bool {
    let slow_attack = 400;
    let adsr = llamatron_synthesis::synth::envelopes::adsr::ADSR.name;
    let plain = instrument(base.clone());
    let typed_envelope = Sound::of(&plain).with_part_value(envelope, spec::TYPE, text(adsr));
    let typed = with_sound(&plain, &typed_envelope);
    let moved = Sound::of(&typed).with_part_value(envelope, spec::ATTACK, whole(slow_attack));
    differs(&played(&typed), &played(&with_sound(&typed, &moved)))
}

/// A sound of the basic engine with its Filter and Amp of the given types, and its connections as given.
pub(crate) fn routed(filter: &str, amp: &str, connections: &[(&str, Data)]) -> Data {
    let mut pairs = vec![(SoundWords::FILTER, typed(filter)), (spec::AMP, typed(amp))];
    pairs.extend(connections.iter().cloned());
    sound(&pairs)
}
