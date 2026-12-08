// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chords generator's settings: its Mode, the track it follows, its voicing, its progression's chords and each
//! chord's accidental, inversion, scale, tensions and quality, and what its Auto chord builds. Each getter gives the
//! setting's default where the generator leaves it out; a progression's row gives one value for each of its chords.

use llamatron_names::file_format::{PartSetting, Row, Section, TrackSetting, ONE_BAR_WRITTEN};
use llamatron_names::generator_names;

use crate::file::data::Data;
use crate::objects::named::{
    GeneratorSettings, DEFAULT_VOICING_HIGHEST_OCTAVE, DEFAULT_VOICING_LOWEST_OCTAVE,
};
use crate::schema::validation::{time_length, TimeLength};

/// The degree a progression plays where it names no chord.
const FIRST_DEGREE: i64 = 1;
/// The length of one chord of a progression where it names none, a bar.
const ONE_BAR: TimeLength = TimeLength::Bars(1);

/// What a Chords generator does to a clip's notes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChordsMode {
    Voicing,
    Progression,
    FollowProgression,
    AutoChord,
}

impl ChordsMode {
    /// The mode a word of the file names; None for a word no mode has.
    fn of_word(word: &str) -> Option<ChordsMode> {
        match word {
            generator_names::VOICING => Some(ChordsMode::Voicing),
            generator_names::PROGRESSION => Some(ChordsMode::Progression),
            generator_names::FOLLOW_PROGRESSION => Some(ChordsMode::FollowProgression),
            generator_names::AUTO_CHORD => Some(ChordsMode::AutoChord),
            _ => None,
        }
    }
}

/// A Chords generator's settings, through its generator's settings.
pub trait ChordsSettings {
    /// The Mode as written, Voicing where the generator names none.
    fn mode_word(&self) -> String;
    /// The Mode; None where its word names no mode.
    fn mode(&self) -> Option<ChordsMode>;
    /// The track whose chords a Follow progression follows; None where it names none.
    fn chords_from(&self) -> Option<String>;
    /// Whether it voices each chord nearest the one before; None where it leaves it out.
    fn voice_leading(&self) -> Option<bool>;
    /// The progression's chords, by degree; the first degree alone where it names none.
    fn progression_chords(&self) -> Vec<i64>;
    /// How long each chord of the progression lasts, a bar where it names none.
    fn every(&self) -> TimeLength;
    /// Each chord's accidental, by its name; None for a chord with none.
    fn accidentals(&self, count: usize) -> Vec<Option<String>>;
    /// Each chord's inversion; None for a chord with none.
    fn inversions(&self, count: usize) -> Vec<Option<i64>>;
    /// Each chord's scale type, as written; None for a chord with none.
    fn scale_names(&self, count: usize) -> Vec<Option<String>>;
    /// Each chord's tensions, by name; None for a chord with none.
    fn tensions(&self, count: usize) -> Vec<Option<Vec<String>>>;
    /// Each chord's quality, as written; None for a chord with none.
    fn qualities(&self, count: usize) -> Vec<Option<String>>;
    /// The lowest octave a voiced chord reaches.
    fn voicing_lowest_octave(&self) -> i64;
    /// The highest octave a voiced chord reaches.
    fn voicing_highest_octave(&self) -> i64;
    /// Whether a voiced chord keeps its root in the bass.
    fn root_in_bass(&self) -> bool;
    /// The chord an Auto chord builds, From scale where it names none.
    fn auto_chord(&self) -> String;
    /// Whether an Auto chord keeps the note written on top.
    fn note_on_top(&self) -> bool;
}

/// One value for each of a progression's chords from a row, None where the row leaves a chord out.
fn chord_row<'s>(
    settings: &'s GeneratorSettings,
    name: &str,
    count: usize,
) -> Vec<Option<&'s Data>> {
    let values = settings
        .stored_value(name)
        .and_then(Data::as_list)
        .unwrap_or(&[]);
    (0..count)
        .map(|place| values.get(place).filter(|value| !value.is_null()))
        .collect()
}

impl ChordsSettings for GeneratorSettings {
    fn mode_word(&self) -> String {
        self.written_text(PartSetting::MODE)
            .unwrap_or_else(|| generator_names::VOICING.to_string())
    }

    fn mode(&self) -> Option<ChordsMode> {
        ChordsMode::of_word(&self.mode_word())
    }

    fn chords_from(&self) -> Option<String> {
        self.written_text(generator_names::CHORDS_FROM)
    }

    fn voice_leading(&self) -> Option<bool> {
        match self.stored_value(generator_names::VOICE_LEADING)? {
            Data::Null => None,
            Data::Bool(on) => Some(*on),
            _ => Some(true),
        }
    }

    fn progression_chords(&self) -> Vec<i64> {
        let written = self.stored_value(generator_names::CHORDS);
        let chords: Vec<i64> = written
            .and_then(Data::as_list)
            .unwrap_or(&[])
            .iter()
            .filter_map(Data::as_whole)
            .map(|chord| chord as i64)
            .collect();
        if chords.is_empty() {
            return vec![FIRST_DEGREE];
        }
        chords
    }

    fn every(&self) -> TimeLength {
        let written = self
            .stored_value(generator_names::EVERY)
            .filter(|every| !every.is_null() && every.as_str() != Some(""));
        let every = written.map_or_else(|| time_length(&Data::text(ONE_BAR_WRITTEN)), time_length);
        every.unwrap_or(ONE_BAR)
    }

    fn accidentals(&self, count: usize) -> Vec<Option<String>> {
        let row = chord_row(self, generator_names::ACCIDENTALS, count);
        row.into_iter()
            .map(|value| value.and_then(Data::as_str).map(str::to_string))
            .collect()
    }

    fn inversions(&self, count: usize) -> Vec<Option<i64>> {
        let row = chord_row(self, generator_names::INVERSIONS, count);
        row.into_iter()
            .map(|value| value.and_then(Data::as_i64))
            .collect()
    }

    fn scale_names(&self, count: usize) -> Vec<Option<String>> {
        let row = chord_row(self, Section::SCALES, count);
        row.into_iter()
            .map(|value| value.map(Data::as_written))
            .collect()
    }

    fn tensions(&self, count: usize) -> Vec<Option<Vec<String>>> {
        let row = chord_row(self, generator_names::TENSIONS, count);
        row.into_iter()
            .map(|value| {
                let names = value.map(|value| value.as_list().unwrap_or(&[]));
                names.map(|names| names.iter().map(Data::as_written).collect())
            })
            .collect()
    }

    fn qualities(&self, count: usize) -> Vec<Option<String>> {
        let row = chord_row(self, generator_names::QUALITIES, count);
        row.into_iter()
            .map(|value| value.map(Data::as_written))
            .collect()
    }

    fn voicing_lowest_octave(&self) -> i64 {
        let written = self.stored_value(TrackSetting::LOWEST_OCTAVE);
        written
            .and_then(Data::as_i64)
            .unwrap_or(DEFAULT_VOICING_LOWEST_OCTAVE)
    }

    fn voicing_highest_octave(&self) -> i64 {
        let written = self.stored_value(TrackSetting::HIGHEST_OCTAVE);
        written
            .and_then(Data::as_i64)
            .unwrap_or(DEFAULT_VOICING_HIGHEST_OCTAVE)
    }

    fn root_in_bass(&self) -> bool {
        self.stored_value(generator_names::ROOT_IN_BASS)
            .is_some_and(Data::is_true)
    }

    fn auto_chord(&self) -> String {
        self.written_text(Row::CHORD)
            .unwrap_or_else(|| generator_names::FROM_SCALE.to_string())
    }

    fn note_on_top(&self) -> bool {
        self.stored_value(generator_names::NOTE_ON_TOP)
            .is_some_and(Data::is_true)
    }
}
