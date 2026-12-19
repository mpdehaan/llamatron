// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Speech's settings as an object: its voice, its words, and the settings of the renderer its Mode chooses.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;

use super::frames::frames_of;
use super::intonation::spoken_pitch;
use super::lengths::SpeechTiming;
use super::line::Phrase;
use super::toy::{Toy, ToyBuild, ToyGlide};
use super::toy_frames::{toy_frames, Rounding, ToyFraming};
use super::toy_moves::{ToyGauge, ToyGauges};
use super::{
    text, BREATH, BUZZ, CLOCK, CONSONANTS, GLIDE, GRAIN, MODE, NOTE_END, PACE, PITCH, SIZE,
};
use crate::constants::{spec, tabs};
use crate::dsp::PERCENT;
use crate::registry::part_heading;
use crate::synth::oscillators::{CompiledOscillators, OscillatorSettings};

/// The mark ending a line that asks, which Spoken pitch ends rising.
const QUESTION_MARK: char = '?';

/// The renderer that makes Speech's sound: the toy's lattice, the one built so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SpeechMode {
    Toy,
}

impl ClosedSet for SpeechMode {
    const ALL: &'static [SpeechMode] = &[SpeechMode::Toy];
    const WORDS: &'static [&'static str] = &[spec::TOY];
}

/// Where the voice's pitch comes from: the note played, or the line's own spoken intonation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PitchSource {
    Note,
    Spoken,
}

impl ClosedSet for PitchSource {
    const ALL: &'static [PitchSource] = &[PitchSource::Note, PitchSource::Spoken];
    const WORDS: &'static [&'static str] = &[spec::NOTE, spec::SPOKEN];
}

/// What the line does as its note ends: stops with it, finishes whole, holds its last vowel, or loops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NoteEnd {
    Stop,
    Finish,
    Hold,
    Loop,
}

impl ClosedSet for NoteEnd {
    const ALL: &'static [NoteEnd] = &[NoteEnd::Stop, NoteEnd::Finish, NoteEnd::Hold, NoteEnd::Loop];
    const WORDS: &'static [&'static str] = &[spec::STOP, spec::FINISH, spec::HOLD, spec::LOOP];
}

/// How finely the toy's lattice holds its numbers: in its own few bits, or in full.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SpeechGrain {
    FourBit,
    Fine,
}

impl ClosedSet for SpeechGrain {
    const ALL: &'static [SpeechGrain] = &[SpeechGrain::FourBit, SpeechGrain::Fine];
    const WORDS: &'static [&'static str] = &[spec::FOUR_BIT, spec::FINE];
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SpeechOscillators {
    settings: Settings,
}

impl HasSettings for SpeechOscillators {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for SpeechOscillators {
    fn of(settings: Settings) -> SpeechOscillators {
        SpeechOscillators { settings }
    }

    /// Three columns: the voice, the words, and the Mode's settings under the Mode's name, Toy being the one Mode built.
    fn layout() -> ObjectLayout<SpeechOscillators> {
        let voice = vec![
            ObjectSetting::of(&MODE),
            ObjectSetting::of(&PITCH),
            ObjectSetting::of(&SIZE),
            ObjectSetting::of(&NOTE_END),
            ObjectSetting::of(&GLIDE),
        ];
        let words = vec![ObjectSetting::of(&PACE), ObjectSetting::of(&CONSONANTS)];
        let toy = vec![
            ObjectSetting::of(&BUZZ),
            ObjectSetting::of(&BREATH),
            ObjectSetting::of(&GRAIN),
            ObjectSetting::of(&CLOCK),
        ];
        ObjectLayout::columns(
            tabs::OSCILLATORS,
            vec![
                (Some(text::MSG_VOICE_HEADING), voice),
                (Some(text::MSG_WORDS_HEADING), words),
                (Some(text::MSG_TOY_HEADING), toy),
            ],
        )
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::SPEECH)
    }
}

impl SpeechOscillators {
    /// A gauge as Toy reads it: its value and limits over a unit, such as a percent's hundred.
    fn gauge(&self, setting: &Setting<WholeKind>, unit: f64) -> ToyGauge {
        let (lowest, highest) = setting.kind().limits();
        ToyGauge::new(
            self.get(setting) as f64 / unit,
            (lowest as f64 / unit, highest as f64 / unit),
        )
    }

    /// The gauges the Mod Matrix moves, as set.
    fn toy_gauges(&self) -> ToyGauges {
        ToyGauges {
            size: self.gauge(&SIZE, 1.0),
            pace: self.gauge(&PACE, PERCENT),
            consonants: self.gauge(&CONSONANTS, PERCENT),
            buzz: self.gauge(&BUZZ, PERCENT),
            breath: self.gauge(&BREATH, PERCENT),
            clock: self.gauge(&CLOCK, 1.0),
        }
    }

    /// Speech as Toy's lattice plays the lines it says, each made into frames here, away from the audio thread. A line
    /// the front end refuses says nothing, as an empty one does.
    pub(super) fn compiled_saying(&self, lines: &[&str], rate: f64) -> CompiledOscillators {
        let gauges = self.toy_gauges();
        let timing = SpeechTiming {
            pace: gauges.pace.value() as f32,
            consonants: gauges.consonants.value() as f32,
        };
        let rounding = match self.get(&GRAIN) {
            SpeechGrain::FourBit => Rounding::ToTables,
            SpeechGrain::Fine => Rounding::Unrounded,
        };
        let framing =
            ToyFraming { clock: gauges.clock.value(), size: gauges.size.value(), rounding };
        let is_spoken = self.get(&PITCH) == PitchSource::Spoken;
        let frames_of_line = |line: &&str| {
            let Ok(phrase) = Phrase::from_line(line) else {
                return Vec::new();
            };
            let frames = frames_of(&phrase, timing);
            let pitches = if is_spoken {
                spoken_pitch(&frames, line.trim_end().ends_with(QUESTION_MARK))
            } else {
                vec![0.0; frames.len()]
            };
            toy_frames(&frames, &pitches, framing)
        };
        let build = ToyBuild {
            lines: lines.iter().map(frames_of_line).collect(),
            rounding,
            gauges,
            note_end: self.get(&NOTE_END),
            glide: if self.get(&GLIDE) { ToyGlide::Moves } else { ToyGlide::Steps },
        };
        CompiledOscillators::Speech(Box::new(Toy::new(build, rate)))
    }
}

impl OscillatorSettings for SpeechOscillators {
    /// Speech saying no lines, which sounds nothing; its entry builds it with the lines its sound holds.
    fn compiled(&self, rate: f64) -> CompiledOscillators {
        self.compiled_saying(&[], rate)
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::editing::edited::VisibleColumn;
    use llamatron_core::editing::word::ClosedSet;

    use super::*;
    use crate::synth::oscillators::speech::ENTRY;
    use crate::synth::testing::part_of;

    /// The tab's column of the chosen Mode's settings, after the voice's and the words'.
    const MODE_COLUMN: usize = 2;

    /// Each Mode's word, and the heading and settings of the column of its own.
    const MODE_COLUMNS: [(&str, &str, &[&str]); 1] = [(
        spec::TOY,
        text::MSG_TOY_HEADING,
        &[spec::BUZZ, spec::BREATH, spec::SPEECH_GRAIN, spec::CLOCK],
    )];

    /// The columns Speech's tab shows with a Mode chosen, those with no row shown left out.
    fn shown_columns(mode: &str) -> Vec<VisibleColumn> {
        let part = part_of(spec::SPEECH, &[(spec::MODE, Data::text(mode))]);
        let columns = (ENTRY.editor.columns)(&part, &Data::Null);
        columns.into_iter().filter(|column| !column.rows.is_empty()).collect()
    }

    /// The words of a column's settings, in order.
    fn words(column: &VisibleColumn) -> Vec<&'static str> {
        column.rows.iter().filter_map(|row| row.facts.setting).collect()
    }

    #[test]
    fn the_tab_shows_the_voice_the_words_and_the_chosen_modes_column_under_its_name() {
        for (mode, heading, settings) in MODE_COLUMNS {
            let columns = shown_columns(mode);
            let headings: Vec<Option<&str>> =
                columns.iter().map(|column| column.heading.as_deref()).collect();
            let expected =
                [Some(text::MSG_VOICE_HEADING), Some(text::MSG_WORDS_HEADING), Some(heading)];
            assert_eq!(headings, expected, "{mode}");
            assert_eq!(words(&columns[MODE_COLUMN]), settings, "{mode}");
        }
    }

    #[test]
    fn the_voice_and_words_columns_hold_their_settings_in_every_mode() {
        let voice = [spec::MODE, spec::SPEECH_PITCH, spec::SIZE, spec::NOTE_END, spec::SOUND_GLIDE];
        let words_column = [spec::PACE, spec::CONSONANTS];
        for mode in SpeechMode::WORDS {
            let columns = shown_columns(mode);
            assert_eq!(words(&columns[0]), voice, "{mode}");
            assert_eq!(words(&columns[1]), words_column, "{mode}");
        }
    }

    #[test]
    fn no_modes_column_is_taller_than_the_voice_column_so_the_tab_keeps_its_height() {
        let tallest =
            MODE_COLUMNS.iter().map(|(mode, ..)| shown_columns(mode)[MODE_COLUMN].rows.len()).max();
        let voice = shown_columns(spec::TOY)[0].rows.len();
        assert!(tallest.is_some_and(|tallest| tallest <= voice));
    }

    #[test]
    fn every_mode_has_a_column() {
        let modes: Vec<&str> = MODE_COLUMNS.iter().map(|(mode, ..)| *mode).collect();
        assert_eq!(modes, SpeechMode::WORDS);
    }
}
