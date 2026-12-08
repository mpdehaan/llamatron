// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chords generator's settings: its Mode, the track it follows, its voicing, its progression's chords and each
//! chord's accidental, inversion, scale, tensions and quality, and what its Auto chord builds. Each getter gives the
//! setting's default where the generator leaves it out; a progression's row gives one value for each of its chords.

use llamatron_description::refusal::Refusal;
use llamatron_names::file_format::{PartSetting, Row, Section, TrackSetting, ONE_BAR_WRITTEN};
use llamatron_names::{file_format, generator_names};
use llamatron_strings::generator_texts::chords;

use crate::file::data::Data;
use crate::objects::generators::{
    GeneratorSettings, DEFAULT_VOICING_HIGHEST_OCTAVE, DEFAULT_VOICING_LOWEST_OCTAVE,
};
use crate::objects::named_choice::NamedChoice;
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

/// The chord an Auto chord builds on each note.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutoChordKind {
    FromScale,
    Major,
    Minor,
    Augmented,
    Diminished,
    Power,
}

impl NamedChoice for AutoChordKind {
    fn every() -> &'static [AutoChordKind] {
        &[
            AutoChordKind::FromScale,
            AutoChordKind::Major,
            AutoChordKind::Minor,
            AutoChordKind::Augmented,
            AutoChordKind::Diminished,
            AutoChordKind::Power,
        ]
    }

    fn word(self) -> &'static str {
        match self {
            AutoChordKind::FromScale => generator_names::FROM_SCALE,
            AutoChordKind::Major => file_format::Quality::MAJOR,
            AutoChordKind::Minor => file_format::NamedProgression::MINOR,
            AutoChordKind::Augmented => file_format::Quality::AUGMENTED,
            AutoChordKind::Diminished => file_format::Quality::DIMINISHED,
            AutoChordKind::Power => generator_names::POWER,
        }
    }

    fn shown_name(self) -> &'static str {
        match self {
            AutoChordKind::FromScale => chords::MSG_FROM_SCALE_NAME,
            AutoChordKind::Major => chords::MSG_MAJOR_NAME,
            AutoChordKind::Minor => chords::MSG_MINOR_NAME,
            AutoChordKind::Augmented => chords::MSG_AUGMENTED_NAME,
            AutoChordKind::Diminished => chords::MSG_DIMINISHED_NAME,
            AutoChordKind::Power => chords::MSG_POWER_NAME,
        }
    }
}

impl NamedChoice for ChordsMode {
    fn every() -> &'static [ChordsMode] {
        &[
            ChordsMode::Voicing,
            ChordsMode::Progression,
            ChordsMode::FollowProgression,
            ChordsMode::AutoChord,
        ]
    }

    fn word(self) -> &'static str {
        match self {
            ChordsMode::Voicing => generator_names::VOICING,
            ChordsMode::Progression => generator_names::PROGRESSION,
            ChordsMode::FollowProgression => generator_names::FOLLOW_PROGRESSION,
            ChordsMode::AutoChord => generator_names::AUTO_CHORD,
        }
    }

    fn shown_name(self) -> &'static str {
        match self {
            ChordsMode::Voicing => chords::MSG_VOICING_NAME,
            ChordsMode::Progression => chords::MSG_PROGRESSION_NAME,
            ChordsMode::FollowProgression => chords::MSG_FOLLOW_PROGRESSION_NAME,
            ChordsMode::AutoChord => chords::MSG_AUTOCHORD_NAME,
        }
    }
}

/// A Chords generator's settings, through its generator's settings.
pub trait ChordsSettings {
    fn set_progression_chords(&mut self, chords: Option<Vec<i64>>) -> Result<(), Refusal>;
    /// Stores each chord's accidental, None for a chord with none; None takes the row out.
    fn set_accidentals(&mut self, row: Option<Vec<Option<String>>>) -> Result<(), Refusal>;
    fn set_inversions(&mut self, row: Option<Vec<Option<i64>>>) -> Result<(), Refusal>;
    fn set_scale_names(&mut self, row: Option<Vec<Option<String>>>) -> Result<(), Refusal>;
    fn set_qualities(&mut self, row: Option<Vec<Option<String>>>) -> Result<(), Refusal>;
    fn set_tensions(&mut self, row: Option<Vec<Option<Vec<String>>>>) -> Result<(), Refusal>;
    /// The Mode as written; None where the generator names none.
    fn own_mode_word(&self) -> Option<String>;
    fn set_mode_word(&mut self, mode: Option<String>) -> Result<(), Refusal>;
    /// How long each chord of the progression lasts, as written; None where it lasts a bar.
    fn own_every(&self) -> Option<String>;
    /// Stores how long each chord lasts, written as the file writes a length, such as 1/2.
    fn set_every(&mut self, length: Option<String>) -> Result<(), Refusal>;
    fn own_auto_chord(&self) -> Option<String>;
    fn set_auto_chord(&mut self, chord: Option<String>) -> Result<(), Refusal>;
    fn own_note_on_top(&self) -> Option<bool>;
    fn set_note_on_top(&mut self, on_top: Option<bool>) -> Result<(), Refusal>;
    fn set_voice_leading(&mut self, leading: Option<bool>) -> Result<(), Refusal>;
    fn own_voicing_lowest_octave(&self) -> Option<i64>;
    fn set_voicing_lowest_octave(&mut self, octave: Option<i64>) -> Result<(), Refusal>;
    fn own_voicing_highest_octave(&self) -> Option<i64>;
    fn set_voicing_highest_octave(&mut self, octave: Option<i64>) -> Result<(), Refusal>;
    fn own_root_in_bass(&self) -> Option<bool>;
    fn set_root_in_bass(&mut self, in_bass: Option<bool>) -> Result<(), Refusal>;
    /// The Mode as written, Voicing where the generator names none.
    fn mode_word(&self) -> String;
    /// The Mode; None where its word names no mode.
    fn mode(&self) -> Option<ChordsMode>;
    /// Whether it voices each chord nearest the one before; None where it leaves it out.
    fn voice_leading(&self) -> Option<bool>;
    /// The progression's chords, by degree; the first degree alone where it names none.
    fn progression_chords(&self) -> Vec<i64>;
    /// The progression's chords as written, by degree; None where it writes none.
    fn own_progression_chords(&self) -> Option<Vec<i64>>;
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

/// A progression's row as the file writes it: one value for each chord, nothing for a chord the row leaves out.
fn row_data<T>(row: Option<Vec<Option<T>>>, value: impl Fn(T) -> Data) -> Option<Data> {
    let row = row?;
    let values = row.into_iter().map(|each| each.map_or(Data::Null, &value));
    Some(Data::List(values.collect()))
}

/// A chord's tensions as the file writes them, a list of names.
fn tension_names(tensions: Vec<String>) -> Data {
    Data::List(tensions.into_iter().map(Data::Text).collect())
}

impl ChordsSettings for GeneratorSettings {
    fn set_progression_chords(&mut self, chords: Option<Vec<i64>>) -> Result<(), Refusal> {
        let listed = chords.map(|chords| Data::List(chords.into_iter().map(Data::whole).collect()));
        self.put(generator_names::CHORDS, listed)
    }

    fn set_accidentals(&mut self, row: Option<Vec<Option<String>>>) -> Result<(), Refusal> {
        self.put(generator_names::ACCIDENTALS, row_data(row, Data::Text))
    }

    fn set_inversions(&mut self, row: Option<Vec<Option<i64>>>) -> Result<(), Refusal> {
        self.put(generator_names::INVERSIONS, row_data(row, Data::whole))
    }

    fn set_scale_names(&mut self, row: Option<Vec<Option<String>>>) -> Result<(), Refusal> {
        self.put(Section::SCALES, row_data(row, Data::Text))
    }

    fn set_qualities(&mut self, row: Option<Vec<Option<String>>>) -> Result<(), Refusal> {
        self.put(generator_names::QUALITIES, row_data(row, Data::Text))
    }

    fn set_tensions(&mut self, row: Option<Vec<Option<Vec<String>>>>) -> Result<(), Refusal> {
        self.put(generator_names::TENSIONS, row_data(row, tension_names))
    }

    fn own_mode_word(&self) -> Option<String> {
        self.written_text(PartSetting::MODE)
    }

    fn set_mode_word(&mut self, mode: Option<String>) -> Result<(), Refusal> {
        self.put(PartSetting::MODE, Data::optional_text(mode))
    }

    fn own_every(&self) -> Option<String> {
        self.written_text(generator_names::EVERY)
    }

    fn set_every(&mut self, length: Option<String>) -> Result<(), Refusal> {
        self.put(generator_names::EVERY, Data::optional_text(length))
    }

    fn own_auto_chord(&self) -> Option<String> {
        self.written_text(Row::CHORD)
    }

    fn set_auto_chord(&mut self, chord: Option<String>) -> Result<(), Refusal> {
        self.put(Row::CHORD, Data::optional_text(chord))
    }

    fn own_note_on_top(&self) -> Option<bool> {
        self.stored_value(generator_names::NOTE_ON_TOP)
            .map(Data::is_true)
    }

    fn set_note_on_top(&mut self, on_top: Option<bool>) -> Result<(), Refusal> {
        self.put(generator_names::NOTE_ON_TOP, on_top.map(Data::Bool))
    }

    fn set_voice_leading(&mut self, leading: Option<bool>) -> Result<(), Refusal> {
        self.put(generator_names::VOICE_LEADING, leading.map(Data::Bool))
    }

    fn own_voicing_lowest_octave(&self) -> Option<i64> {
        self.stored_value(TrackSetting::LOWEST_OCTAVE)
            .and_then(Data::as_i64)
    }

    fn set_voicing_lowest_octave(&mut self, octave: Option<i64>) -> Result<(), Refusal> {
        self.put(TrackSetting::LOWEST_OCTAVE, Data::optional_whole(octave))
    }

    fn own_voicing_highest_octave(&self) -> Option<i64> {
        self.stored_value(TrackSetting::HIGHEST_OCTAVE)
            .and_then(Data::as_i64)
    }

    fn set_voicing_highest_octave(&mut self, octave: Option<i64>) -> Result<(), Refusal> {
        self.put(TrackSetting::HIGHEST_OCTAVE, Data::optional_whole(octave))
    }

    fn own_root_in_bass(&self) -> Option<bool> {
        self.stored_value(generator_names::ROOT_IN_BASS)
            .map(Data::is_true)
    }

    fn set_root_in_bass(&mut self, in_bass: Option<bool>) -> Result<(), Refusal> {
        self.put(generator_names::ROOT_IN_BASS, in_bass.map(Data::Bool))
    }

    fn mode_word(&self) -> String {
        self.written_text(PartSetting::MODE)
            .unwrap_or_else(|| generator_names::VOICING.to_string())
    }

    fn mode(&self) -> Option<ChordsMode> {
        ChordsMode::of_word(&self.mode_word())
    }

    fn voice_leading(&self) -> Option<bool> {
        match self.stored_value(generator_names::VOICE_LEADING)? {
            Data::Null => None,
            Data::Bool(on) => Some(*on),
            _ => Some(true),
        }
    }

    fn own_progression_chords(&self) -> Option<Vec<i64>> {
        let written = self.stored_value(generator_names::CHORDS)?.as_list()?;
        let chords = written.iter().filter_map(Data::as_whole);
        Some(chords.map(|chord| chord as i64).collect())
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
