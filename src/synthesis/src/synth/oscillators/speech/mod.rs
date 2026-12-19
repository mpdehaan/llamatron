// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Speech: an oscillator type that says a pattern's Words, one line for each note, through the renderer its Mode
//! chooses (`.claude/notes/synthesis/SPEECH.md`). Its front end, the work done away from the audio thread (the
//! chapter's 2 and 3), makes a typed line into speech sounds, each with its formant targets, its source, its lengths
//! and its stress.

pub(crate) mod computer;
mod constants;
pub mod frames;
mod gauges;
mod glottal;
mod intonation;
pub mod lengths;
mod letter_rules;
pub mod line;
pub(crate) mod settings;
pub mod sounds;
pub mod speaker;
pub mod stress;
mod text;
pub(crate) mod toy;
mod toy_frames;

use llamatron_core::data::Data;
use llamatron_core::editing::edited::{SavedObject, SavedObjectAccess};
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_math::Rational;
use llamatron_strings::marks;

use self::settings::{PitchSource, SpeechGrain, SpeechMode, SpeechOscillators, VoiceSource};
use super::{
    offers, tuned, type_move, CompiledOscillators, GlideSupport, OscillatorEntry, Polyphony,
    Suitability,
};
use crate::constants::spec;
use crate::dsp::{QUARTERS_A_WHOLE_NOTE, SECONDS_A_MINUTE};
use crate::synth::matrix::offered::DestinationOffer;
use crate::synth::matrix::Destination;
use crate::synth::text as synth_text;
use crate::{declared, MatrixOffers, Part, Unit};

/// How far Size moves the formants either way, in half steps: an octave.
const MOST_SIZE: i64 = 12;
/// Pace's ends and start, in percent of the words' own lengths.
const SLOWEST_PACE: i64 = 25;
const FASTEST_PACE: i64 = 400;
const STARTING_PACE: i64 = 100;
const STARTING_CONSONANTS: i64 = 60;
const STARTING_BUZZ: i64 = 50;
const STARTING_BREATH: i64 = 20;
/// The toy's clock, in hertz.
const LOWEST_CLOCK: i64 = 4000;
const HIGHEST_CLOCK: i64 = 16000;
const STARTING_CLOCK: i64 = 8000;
/// How many of F1 to F5 the Computer's cascade sounds (Klatt's NFC), and its Width, a share from pressed to breathy.
const FEWEST_FORMANTS: i64 = 3;
const MOST_FORMANTS: i64 = 5;
const STARTING_FORMANTS: i64 = 4;
const STARTING_WIDTH: i64 = 40;

pub(crate) static MODE: Setting<ChoiceKind<SpeechMode>> =
    Setting::new(spec::MODE, synth_text::MSG_MODE, ChoiceKind::named(text::MSG_MODE_NAMES))
        .defaulting_to(SpeechMode::Computer);
pub(crate) static PITCH: Setting<ChoiceKind<PitchSource>> =
    Setting::new(spec::SPEECH_PITCH, text::MSG_PITCH, ChoiceKind::named(text::MSG_PITCH_NAMES))
        .defaulting_to(PitchSource::Note);
pub(crate) static SIZE: Setting<WholeKind> = declared::bounded(
    spec::SIZE,
    text::MSG_SIZE,
    (-MOST_SIZE, MOST_SIZE),
    marks::MSG_SEMITONES_SHOWN,
);
/// Whether the voice moves smoothly from one speech sound into the next, else jumps at each one's start (SYN-37.13);
/// not a glide in pitch.
pub(crate) static GLIDE: Setting<FlagKind> =
    Setting::new(spec::SOUND_GLIDE, text::MSG_GLIDE, FlagKind).defaulting_to(true);
pub(crate) static PACE: Setting<WholeKind> =
    declared::gauge(spec::PACE, text::MSG_PACE, (SLOWEST_PACE, FASTEST_PACE), Unit::Percent)
        .defaulting_to(STARTING_PACE);
pub(crate) static CONSONANTS: Setting<WholeKind> =
    declared::percent(spec::CONSONANTS, text::MSG_CONSONANTS, STARTING_CONSONANTS);
pub(crate) static BUZZ: Setting<WholeKind> =
    declared::percent(spec::BUZZ, text::MSG_BUZZ, STARTING_BUZZ);
pub(crate) static BREATH: Setting<WholeKind> =
    declared::percent(spec::BREATH, text::MSG_BREATH, STARTING_BREATH);
pub(crate) static GRAIN: Setting<ChoiceKind<SpeechGrain>> =
    Setting::new(spec::SPEECH_GRAIN, text::MSG_GRAIN, ChoiceKind::named(text::MSG_GRAIN_NAMES))
        .defaulting_to(SpeechGrain::FourBit);
pub(crate) static SOURCE: Setting<ChoiceKind<VoiceSource>> =
    Setting::new(spec::SOURCE, text::MSG_SOURCE, ChoiceKind::named(text::MSG_SOURCE_NAMES))
        .defaulting_to(VoiceSource::Glottal);
pub(crate) static FORMANTS: Setting<WholeKind> = Setting::new(
    spec::FORMANTS,
    text::MSG_FORMANTS,
    WholeKind::between(FEWEST_FORMANTS, MOST_FORMANTS),
)
.defaulting_to(STARTING_FORMANTS);
pub(crate) static WIDTH: Setting<WholeKind> =
    declared::percent(spec::WIDTH, text::MSG_WIDTH, STARTING_WIDTH);
pub(crate) static CLOCK: Setting<WholeKind> =
    declared::gauge(spec::CLOCK, text::MSG_CLOCK, (LOWEST_CLOCK, HIGHEST_CLOCK), Unit::Hertz)
        .defaulting_to(STARTING_CLOCK);

/// A line of Words a speech synth says from the start of a pass of a pattern, by its place among every line its sound
/// holds (`Setlist::words_lines`), and how long the pass lasts, in whole notes, which the line is squeezed to fit when
/// it is longer (SYN-37.16).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SaidLine {
    pub line: u16,
    pub length: Rational,
}

impl SaidLine {
    /// The line as a voice says it at a tempo, in quarter notes a minute.
    pub fn spoken(self, tempo: f64) -> SpokenLine {
        let quarters = self.length.to_float() * QUARTERS_A_WHOLE_NOTE;
        SpokenLine { line: self.line, seconds: quarters * SECONDS_A_MINUTE / tempo }
    }
}

/// A line as a voice says it: its place among the lines its sound holds, and the seconds it must fit within.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpokenLine {
    pub line: u16,
    pub seconds: f64,
}

/// A gauge of Speech's that the Mod Matrix moves, by its index in `type_move`.
const fn moved(word: &'static str, label: &'static str, index: usize) -> DestinationOffer {
    DestinationOffer::new(word, label, Destination::OfType(index))
}

pub(crate) static SPEECH: Part = Part {
    name: spec::SPEECH,
    shown_name: text::MSG_SPEECH_NAME,
    offers: MatrixOffers {
        sources: &[],
        destinations: &[
            offers::PITCH,
            moved(spec::SIZE, text::MSG_SIZE_OFFER, type_move::SIZE),
            moved(spec::PACE, text::MSG_PACE_OFFER, type_move::PACE),
            moved(spec::CONSONANTS, text::MSG_CONSONANTS_OFFER, type_move::CONSONANTS),
            moved(spec::BUZZ, text::MSG_BUZZ_OFFER, type_move::BUZZ).offered_when(is_toy),
            moved(spec::BREATH, text::MSG_BREATH_OFFER, type_move::BREATH),
            moved(spec::CLOCK, text::MSG_CLOCK_OFFER, type_move::CLOCK).offered_when(is_toy),
            moved(spec::WIDTH, text::MSG_WIDTH_OFFER, type_move::WIDTH).offered_when(is_computer),
        ],
    },
    unhooks: &[],
};

/// Whether Speech's spec chooses Toy, whose Buzz and Clock the Mod Matrix offers to move only then.
fn is_toy(spec: &Data) -> bool {
    SpeechOscillators::from_data(spec).is_toy()
}

/// Whether Speech's spec chooses the Computer, whose Width the Mod Matrix offers to move only then.
fn is_computer(spec: &Data) -> bool {
    SpeechOscillators::from_data(spec).is_computer()
}

/// Speech built from a sound's spec, saying the lines its Words hold.
fn built_saying(spec: &Data, rate: f64) -> CompiledOscillators {
    let lines = spec.get(spec::WORDS).and_then(Data::as_list).unwrap_or_default();
    let lines: Vec<&str> = lines.iter().map(|line| line.as_str().unwrap_or_default()).collect();
    SpeechOscillators::from_data(spec).compiled_saying(&lines, rate)
}

/// Speech says one line at a time, with one voice (3473 A); its notes slide that voice to their pitch at the sound's
/// Pitch glide, while its own Glide moves between speech sounds.
pub(crate) const ENTRY: OscillatorEntry = OscillatorEntry {
    name: SPEECH.name,
    part: &SPEECH,
    build: built_saying,
    tuning: tuned::<SpeechOscillators>,
    editor: SavedObjectAccess::of::<SpeechOscillators>(),
    plays: Polyphony::OneVoice,
    range: Suitability::Speech,
    glide: GlideSupport::PitchGlide,
    part_config: Some(&super::ONE_VOICE),
    gain_decibels: 22.31,
};

#[cfg(test)]
mod tests;
