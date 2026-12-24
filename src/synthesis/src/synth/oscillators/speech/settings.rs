// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Speech's settings as an object: its voice, its words, and the settings of the renderer its Mode chooses.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;

use super::computer::{Computer, ComputerBuild};
use super::constants::voices::{self, VoiceRow};
use super::frames::SaidFrames;
use super::gauges::{SpeechGauge, SpeechGauges};
use super::lengths::SpeechTiming;
use super::speaker::Speaker;
use super::toy::{Toy, ToyBuild};
use super::toy_frames::{toy_frames, Rounding, ToyFraming};
use super::{
    text, SpeechCue, BREATH, BUZZ, CLOCK, CONSONANTS, FORMANTS, GLIDE, GRAIN, MODE, NOTE_TRIGGER,
    PACE, PITCH, SIZE, SOURCE, VOICE, WIDTH,
};
use crate::constants::{spec, tabs};
use crate::dsp::PERCENT;
use crate::registry::part_heading;
use crate::synth::oscillators::{CompiledOscillators, OscillatorSettings};

/// The renderer that makes Speech's sound: a formant synthesizer, or the toy's lattice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SpeechMode {
    Computer,
    Toy,
}

impl ClosedSet for SpeechMode {
    const ALL: &'static [SpeechMode] = &[SpeechMode::Computer, SpeechMode::Toy];
    const WORDS: &'static [&'static str] = &[spec::COMPUTER, spec::TOY];
    const ORDER: PickerOrder = PickerOrder::ByName;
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
    const ORDER: PickerOrder = PickerOrder::ByName;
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
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// The Computer's buzz: a glottal pulse, a saw, or a pulse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VoiceSource {
    Glottal,
    Saw,
    Pulse,
}

impl ClosedSet for VoiceSource {
    const ALL: &'static [VoiceSource] =
        &[VoiceSource::Glottal, VoiceSource::Saw, VoiceSource::Pulse];
    const WORDS: &'static [&'static str] = &[spec::GLOTTAL, spec::SAW, spec::PULSE];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// The character the Computer says its lines in, before its knobs move it (SYN-37.19).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SpeechVoice {
    Plain,
    Robot1,
}

impl ClosedSet for SpeechVoice {
    const ALL: &'static [SpeechVoice] = &[SpeechVoice::Plain, SpeechVoice::Robot1];
    const WORDS: &'static [&'static str] = &[spec::PLAIN, spec::ROBOT_1];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

impl SpeechVoice {
    /// The voice's row of the table of voices.
    pub(super) const fn row(self) -> &'static VoiceRow {
        match self {
            SpeechVoice::Plain => &voices::PLAIN,
            SpeechVoice::Robot1 => &voices::ROBOT_1,
        }
    }
}

/// How a renderer goes from one speech sound to the next, Glide's choice: moving smoothly, or each sound's landing
/// at its start, the toy's stepping (SYN-37.13).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SpeechGlide {
    Moves,
    Steps,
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

    /// Three columns: the voice, the words, and under the chosen Mode's name its own settings, which no other Mode
    /// shows; Breath stands in both.
    fn layout() -> ObjectLayout<SpeechOscillators> {
        let voice = vec![
            ObjectSetting::of(&MODE),
            ObjectSetting::of(&PITCH),
            ObjectSetting::of(&SIZE),
            ObjectSetting::of(&GLIDE),
        ];
        let words = vec![
            ObjectSetting::of(&PACE),
            ObjectSetting::of(&CONSONANTS),
            ObjectSetting::of(&NOTE_TRIGGER),
        ];
        let computer = vec![
            ObjectSetting::of(&VOICE).when(SpeechOscillators::is_computer),
            ObjectSetting::of(&SOURCE).when(SpeechOscillators::is_computer),
            ObjectSetting::of(&FORMANTS).when(SpeechOscillators::is_computer),
            ObjectSetting::of(&WIDTH).when(SpeechOscillators::is_computer),
            ObjectSetting::of(&BREATH).again().when(SpeechOscillators::is_computer),
        ];
        let toy = vec![
            ObjectSetting::of(&BUZZ).when(SpeechOscillators::is_toy),
            ObjectSetting::of(&BREATH).when(SpeechOscillators::is_toy),
            ObjectSetting::of(&GRAIN).when(SpeechOscillators::is_toy),
            ObjectSetting::of(&CLOCK).when(SpeechOscillators::is_toy),
        ];
        ObjectLayout::columns(
            tabs::OSCILLATORS,
            vec![
                (text::MSG_VOICE_HEADING, voice),
                (text::MSG_WORDS_HEADING, words),
                (text::MSG_COMPUTER_HEADING, computer),
                (text::MSG_TOY_HEADING, toy),
            ],
        )
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::SPEECH)
    }
}

impl SpeechOscillators {
    pub(crate) fn is_computer(&self) -> bool {
        self.get(&MODE) == SpeechMode::Computer
    }

    pub(crate) fn is_toy(&self) -> bool {
        self.get(&MODE) == SpeechMode::Toy
    }

    /// A gauge as a renderer reads it: its value and limits over a unit, such as a percent's hundred.
    fn gauge(&self, setting: &Setting<WholeKind>, unit: f64) -> SpeechGauge {
        let (lowest, highest) = setting.kind().limits();
        SpeechGauge::new(
            self.get(setting) as f64 / unit,
            (lowest as f64 / unit, highest as f64 / unit),
        )
    }

    /// How the voice goes from one speech sound to the next, as Glide says.
    fn glide(&self) -> SpeechGlide {
        if self.get(&GLIDE) {
            SpeechGlide::Moves
        } else {
            SpeechGlide::Steps
        }
    }

    /// What cues each piece of the Words, as Note trigger says.
    pub(super) fn cue(&self) -> SpeechCue {
        if self.get(&NOTE_TRIGGER) {
            SpeechCue::EachNote
        } else {
            SpeechCue::EachPass
        }
    }

    /// The gauges the Mod Matrix moves, as set.
    fn gauges(&self) -> SpeechGauges {
        SpeechGauges {
            size: self.gauge(&SIZE, 1.0),
            pace: self.gauge(&PACE, PERCENT),
            consonants: self.gauge(&CONSONANTS, PERCENT),
            buzz: self.gauge(&BUZZ, PERCENT),
            breath: self.gauge(&BREATH, PERCENT),
            clock: self.gauge(&CLOCK, 1.0),
            width: self.gauge(&WIDTH, PERCENT),
        }
    }

    /// Speech as its Mode's renderer says the lines it holds, or under Note trigger their words, each laid out in
    /// frames here, away from the audio thread. A piece the front end refuses says nothing, as an empty one does.
    pub(super) fn compiled_saying(&self, lines: &[&str], rate: f64) -> CompiledOscillators {
        let gauges = self.gauges();
        let timing = SpeechTiming {
            pace: gauges.pace.value() as f32,
            consonants: gauges.consonants.value() as f32,
        };
        let pitch = self.get(&PITCH);
        let mode = self.get(&MODE);
        let voice = match mode {
            SpeechMode::Computer => self.get(&VOICE).row(),
            SpeechMode::Toy => &voices::PLAIN,
        };
        let pieces = self.cue().pieces(lines);
        let said: Vec<SaidFrames> =
            pieces.into_iter().map(|piece| SaidFrames::of(piece, timing, pitch, voice)).collect();
        let speaker = match mode {
            SpeechMode::Toy => Speaker::Toy(self.toy(&said, rate)),
            SpeechMode::Computer => {
                let build = ComputerBuild {
                    lines: said,
                    voice,
                    source: self.get(&SOURCE),
                    formants: self.get(&FORMANTS) as usize,
                    gauges,
                    glide: self.glide(),
                };
                Speaker::Computer(Computer::new(build, rate))
            }
        };
        CompiledOscillators::Speech(Box::new(speaker))
    }

    /// Toy's lattice saying the lines, each line's frames made into Toy's at its Grain and Clock.
    fn toy(&self, said: &[SaidFrames], rate: f64) -> Toy {
        let (gauges, glide) = (self.gauges(), self.glide());
        let rounding = match self.get(&GRAIN) {
            SpeechGrain::FourBit => Rounding::ToTables,
            SpeechGrain::Fine => Rounding::Unrounded,
        };
        let framing =
            ToyFraming { clock: gauges.clock.value(), size: gauges.size.value(), rounding };
        let lines =
            said.iter().map(|line| toy_frames(&line.frames, &line.pitches, framing)).collect();
        Toy::new(ToyBuild { lines, rounding, gauges, glide }, rate)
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
    use llamatron_core::editing::column::ColumnHeading;
    use llamatron_core::editing::edited::VisibleColumn;
    use llamatron_core::editing::word::ClosedSet;

    use super::*;
    use crate::synth::oscillators::speech::ENTRY;
    use crate::synth::testing::part_of;

    /// The tab's column of the chosen Mode's settings, after the voice's and the words'.
    const MODE_COLUMN: usize = 2;

    /// Each Mode's word, and the heading and settings of the column of its own.
    const MODE_COLUMNS: [(&str, &str, &[&str]); 2] = [
        (
            spec::COMPUTER,
            text::MSG_COMPUTER_HEADING,
            &[spec::SPEECH_VOICE, spec::SOURCE, spec::FORMANTS, spec::WIDTH, spec::BREATH],
        ),
        (
            spec::TOY,
            text::MSG_TOY_HEADING,
            &[spec::BUZZ, spec::BREATH, spec::SPEECH_GRAIN, spec::CLOCK],
        ),
    ];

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
            let headings: Vec<Option<ColumnHeading>> =
                columns.iter().map(|column| column.heading.clone()).collect();
            let expected = [text::MSG_VOICE_HEADING, text::MSG_WORDS_HEADING, heading]
                .map(|heading| Some(ColumnHeading::Own(heading.to_string())));
            assert_eq!(headings, expected, "{mode}");
            assert_eq!(words(&columns[MODE_COLUMN]), settings, "{mode}");
        }
    }

    #[test]
    fn the_voice_and_words_columns_hold_their_settings_in_every_mode() {
        let voice = [spec::MODE, spec::SPEECH_PITCH, spec::SIZE, spec::SOUND_GLIDE];
        let words_column = [spec::PACE, spec::CONSONANTS, spec::NOTE_TRIGGER];
        for mode in SpeechMode::WORDS {
            let columns = shown_columns(mode);
            assert_eq!(words(&columns[0]), voice, "{mode}");
            assert_eq!(words(&columns[1]), words_column, "{mode}");
        }
    }

    #[test]
    fn every_mode_has_a_column() {
        let modes: Vec<&str> = MODE_COLUMNS.iter().map(|(mode, ..)| *mode).collect();
        assert_eq!(modes, SpeechMode::WORDS);
    }
}
