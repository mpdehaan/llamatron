// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A generator's setting that a page shows as one field, named for what it is: its value through the generator's own
//! getters and setters, and its description in the generator's table.

use llamatron_core::editing::value::ValueAccess;
use llamatron_strings::generator_texts::{accompaniment, chords, musician};

use crate::file::constants::file_format::{
    AccompanimentWords, PatternRowWords, SetlistWords, TrackWords, GENERATOR_ENABLED,
    GENERATOR_RESTART,
};
use crate::objects::generators::accompaniment::AccompanimentSettings;
use crate::objects::generators::chords::ChordsSettings;
use crate::objects::generators::constants::generators;
use crate::objects::generators::musician::MusicianSettings;
use crate::objects::generators::GeneratorSettings;
use crate::schema::tables::settings::{self as tables, Described, Setting};

/// One field of a generator's page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeneratorField {
    SwitchedOn,
    Restart,
    ChordsFrom,
    AccompanimentMode,
    Style,
    StrumDirection,
    HoldsShape,
    Tuning,
    Position,
    Capo,
    Strings,
    SingleNotes,
    Color,
    Strikes,
    Cell,
    LetsRing,
    Spread,
    Fade,
    LooseTiming,
    Upstroke,
    Approach,
    ChordsMode,
    ChordsEvery,
    AutoChord,
    NoteOnTop,
    VoiceLeading,
    VoicingLowestOctave,
    VoicingHighestOctave,
    RootInBass,
    Player,
    TuneFrom,
    Activity,
    Loudness,
    Looseness,
    GivesWay,
    MusicianAccents,
    MusicianNotes,
    Range,
}

/// Every field, in the order the enum lists them.
pub const EVERY_FIELD: [GeneratorField; 38] = [
    GeneratorField::SwitchedOn,
    GeneratorField::Restart,
    GeneratorField::ChordsFrom,
    GeneratorField::AccompanimentMode,
    GeneratorField::Style,
    GeneratorField::StrumDirection,
    GeneratorField::HoldsShape,
    GeneratorField::Tuning,
    GeneratorField::Position,
    GeneratorField::Capo,
    GeneratorField::Strings,
    GeneratorField::SingleNotes,
    GeneratorField::Color,
    GeneratorField::Strikes,
    GeneratorField::Cell,
    GeneratorField::LetsRing,
    GeneratorField::Spread,
    GeneratorField::Fade,
    GeneratorField::LooseTiming,
    GeneratorField::Upstroke,
    GeneratorField::Approach,
    GeneratorField::ChordsMode,
    GeneratorField::ChordsEvery,
    GeneratorField::AutoChord,
    GeneratorField::NoteOnTop,
    GeneratorField::VoiceLeading,
    GeneratorField::VoicingLowestOctave,
    GeneratorField::VoicingHighestOctave,
    GeneratorField::RootInBass,
    GeneratorField::Player,
    GeneratorField::TuneFrom,
    GeneratorField::Activity,
    GeneratorField::Loudness,
    GeneratorField::Looseness,
    GeneratorField::GivesWay,
    GeneratorField::MusicianAccents,
    GeneratorField::MusicianNotes,
    GeneratorField::Range,
];

impl GeneratorField {
    /// What the generator's table says of the setting: its kind, its limits and its choices; None where the table
    /// holds no such setting.
    pub fn described_in(self, table: &'static [Setting]) -> Option<&'static Described> {
        let name = self.file_name();
        let found = table.iter().find(|setting| setting.name == name)?;
        Some(&found.described)
    }

    /// Whether a generator writes the field at the value it plays with the field left out, so that the file need not
    /// write it.
    pub(super) fn is_at_default(self, settings: &GeneratorSettings) -> bool {
        self.is_of(settings.table()) && self.value().is_at_default(settings)
    }

    /// Whether the field is one of the generator kind's whose table this is.
    fn is_of(self, table: &'static [Setting]) -> bool {
        let Some(own) = self.own_table() else {
            return self.described_in(table).is_some();
        };
        std::ptr::eq(own, table)
    }

    /// The table of the one kind the field belongs to; None for a field several kinds share.
    fn own_table(self) -> Option<&'static [Setting]> {
        use GeneratorField as G;
        Some(match self {
            G::SwitchedOn | G::Restart | G::ChordsFrom => return None,
            G::AccompanimentMode | G::Style | G::StrumDirection | G::HoldsShape | G::Tuning => {
                tables::ACCOMPANIMENT_SETTINGS
            }
            G::Position | G::Capo | G::Strings | G::SingleNotes | G::Color | G::Strikes => {
                tables::ACCOMPANIMENT_SETTINGS
            }
            G::Cell | G::LetsRing | G::Spread | G::Fade | G::LooseTiming | G::Upstroke => {
                tables::ACCOMPANIMENT_SETTINGS
            }
            G::Approach => tables::ACCOMPANIMENT_SETTINGS,
            G::ChordsMode | G::ChordsEvery | G::AutoChord | G::NoteOnTop | G::VoiceLeading => {
                tables::CHORDS_SETTINGS
            }
            G::VoicingLowestOctave | G::VoicingHighestOctave | G::RootInBass => {
                tables::CHORDS_SETTINGS
            }
            G::Player | G::TuneFrom | G::Activity | G::Loudness | G::Looseness | G::GivesWay => {
                tables::MUSICIAN_SETTINGS
            }
            G::MusicianAccents | G::MusicianNotes | G::Range => tables::MUSICIAN_SETTINGS,
        })
    }

    /// The field's label on a generator's page; None for the switch that turns the generator on.
    pub fn label(self) -> Option<&'static str> {
        Some(match self {
            GeneratorField::Style => accompaniment::MSG_STYLE_LABEL,
            GeneratorField::ChordsFrom => chords::MSG_CHORDS_FROM_LABEL,
            GeneratorField::StrumDirection => accompaniment::MSG_DIRECTION_LABEL,
            GeneratorField::Spread => accompaniment::MSG_SPREAD_LABEL,
            GeneratorField::Fade => accompaniment::MSG_FADE_LABEL,
            GeneratorField::LooseTiming => accompaniment::MSG_LOOSE_TIMING_LABEL,
            GeneratorField::Upstroke => accompaniment::MSG_UPSTROKE_STRINGS_LABEL,
            GeneratorField::HoldsShape => accompaniment::MSG_SHAPE_CHORDS_LABEL,
            GeneratorField::Tuning => accompaniment::MSG_TUNING_LABEL,
            GeneratorField::Position => accompaniment::MSG_POSITION_LABEL,
            GeneratorField::Capo => accompaniment::MSG_CAPO_LABEL,
            GeneratorField::Strings => accompaniment::MSG_STRINGS_LABEL,
            GeneratorField::SingleNotes => accompaniment::MSG_SINGLE_NOTES_LABEL,
            GeneratorField::Color => accompaniment::MSG_COLOR_LABEL,
            GeneratorField::Strikes => accompaniment::MSG_PLAY_STROKES_LABEL,
            GeneratorField::LetsRing => accompaniment::MSG_LET_RING_LABEL,
            GeneratorField::Approach => accompaniment::MSG_APPROACH_LABEL,
            GeneratorField::AccompanimentMode => accompaniment::MSG_MODE_LABEL,
            GeneratorField::ChordsEvery => chords::MSG_EVERY_LABEL,
            GeneratorField::AutoChord => chords::MSG_CHORD_LABEL,
            GeneratorField::NoteOnTop => chords::MSG_NOTE_ON_TOP_LABEL,
            GeneratorField::VoiceLeading => chords::MSG_VOICE_LEADING_LABEL,
            GeneratorField::VoicingLowestOctave => chords::MSG_LOWEST_OCTAVE_LABEL,
            GeneratorField::VoicingHighestOctave => chords::MSG_HIGHEST_OCTAVE_LABEL,
            GeneratorField::RootInBass => chords::MSG_KEEP_THE_ROOT_IN_THE_BASS_LABEL,
            GeneratorField::ChordsMode => chords::MSG_MODE_LABEL,
            GeneratorField::Player => musician::MSG_INSTRUMENT_LABEL,
            GeneratorField::TuneFrom => musician::MSG_TUNE_FROM_LABEL,
            GeneratorField::Activity => musician::MSG_ACTIVITY_LABEL,
            GeneratorField::Loudness => musician::MSG_LOUDNESS_LABEL,
            GeneratorField::Looseness => musician::MSG_LOOSENESS_LABEL,
            GeneratorField::GivesWay => musician::MSG_GIVES_WAY_LABEL,
            GeneratorField::MusicianAccents => musician::MSG_ACCENTS_LABEL,
            GeneratorField::MusicianNotes => musician::MSG_NOTES_LABEL,
            GeneratorField::Range => musician::MSG_RANGE_LABEL,
            _ => return None,
        })
    }

    /// The setting's value through the generator's own getters and setter.
    pub fn value(self) -> ValueAccess<GeneratorSettings> {
        type S = GeneratorSettings;
        match self {
            GeneratorField::SwitchedOn => ValueAccess::held(S::own_switched_on, S::set_switched_on),
            GeneratorField::Restart => ValueAccess::held(S::own_restart_word, S::set_restart_word),
            GeneratorField::ChordsFrom => ValueAccess::held(S::chords_from, S::set_chords_from),
            _ => self.accompaniment_value().unwrap_or_else(|| self.other_value()),
        }
    }

    /// The value of one of the Accompaniment's fields; None for another kind's.
    fn accompaniment_value(self) -> Option<ValueAccess<GeneratorSettings>> {
        type S = GeneratorSettings;
        Some(match self {
            GeneratorField::AccompanimentMode => {
                ValueAccess::of(S::own_mode, AccompanimentSettings::set_mode, |settings: &S| {
                    AccompanimentSettings::mode(settings)
                })
            }
            GeneratorField::Style => ValueAccess::held(S::style_word, S::set_style_word),
            GeneratorField::StrumDirection => {
                ValueAccess::of(S::own_strum_direction, S::set_strum_direction, S::strum_direction)
            }
            GeneratorField::HoldsShape => {
                ValueAccess::of(S::own_holds_shape, S::set_holds_shape, S::holds_shape)
            }
            GeneratorField::Tuning => ValueAccess::of(S::own_tuning, S::set_tuning, S::tuning),
            GeneratorField::Position => {
                ValueAccess::of(S::own_position, S::set_position, S::position)
            }
            GeneratorField::Capo => ValueAccess::of(S::own_capo, S::set_capo, S::capo),
            GeneratorField::Strings => ValueAccess::of(S::own_strings, S::set_strings, S::strings),
            GeneratorField::SingleNotes => {
                ValueAccess::of(S::own_single_notes, S::set_single_notes, S::single_notes)
            }
            GeneratorField::Color => ValueAccess::of(S::own_color, S::set_color, S::color),
            GeneratorField::Strikes => ValueAccess::of(S::own_strikes, S::set_strikes, S::strikes),
            GeneratorField::Cell => ValueAccess::held(S::own_cell, S::set_cell),
            GeneratorField::LetsRing => {
                ValueAccess::of(S::own_lets_ring, S::set_lets_ring, S::lets_ring)
            }
            GeneratorField::Spread => ValueAccess::of(S::own_spread, S::set_spread, S::spread),
            GeneratorField::Fade => ValueAccess::of(S::own_fade, S::set_fade, S::fade),
            GeneratorField::LooseTiming => {
                ValueAccess::of(S::own_loose_timing, S::set_loose_timing, S::loose_timing)
            }
            GeneratorField::Upstroke => {
                ValueAccess::of(S::own_upstroke, S::set_upstroke, S::upstroke)
            }
            GeneratorField::Approach => {
                ValueAccess::of(S::own_approach, S::set_approach, S::approach)
            }
            _ => return None,
        })
    }

    /// The value of one of the Chords' or the Musician's fields.
    fn other_value(self) -> ValueAccess<GeneratorSettings> {
        type S = GeneratorSettings;
        match self {
            GeneratorField::ChordsMode => {
                ValueAccess::of(S::own_mode_word, S::set_mode_word, S::mode_word)
            }
            GeneratorField::ChordsEvery => {
                ValueAccess::held(ChordsSettings::own_every, ChordsSettings::set_every)
            }
            GeneratorField::AutoChord => {
                ValueAccess::of(S::own_auto_chord, S::set_auto_chord, S::auto_chord)
            }
            GeneratorField::NoteOnTop => {
                ValueAccess::of(S::own_note_on_top, S::set_note_on_top, S::note_on_top)
            }
            GeneratorField::VoiceLeading => {
                ValueAccess::held(S::voice_leading, S::set_voice_leading)
            }
            GeneratorField::VoicingLowestOctave => ValueAccess::of(
                S::own_voicing_lowest_octave,
                S::set_voicing_lowest_octave,
                S::voicing_lowest_octave,
            ),
            GeneratorField::VoicingHighestOctave => ValueAccess::of(
                S::own_voicing_highest_octave,
                S::set_voicing_highest_octave,
                S::voicing_highest_octave,
            ),
            GeneratorField::RootInBass => {
                ValueAccess::of(S::own_root_in_bass, S::set_root_in_bass, S::root_in_bass)
            }
            _ => self.player_value(),
        }
    }

    /// The value of one of the Musician's fields.
    fn player_value(self) -> ValueAccess<GeneratorSettings> {
        type S = GeneratorSettings;
        match self {
            GeneratorField::Player => {
                ValueAccess::of(S::own_player_name, S::set_player_name, S::player_name)
            }
            GeneratorField::TuneFrom => ValueAccess::held(S::tune_from, S::set_tune_from),
            GeneratorField::Activity => {
                ValueAccess::of(S::own_activity, S::set_activity, S::activity)
            }
            GeneratorField::Loudness => {
                ValueAccess::of(S::own_loudness, S::set_loudness, S::loudness)
            }
            GeneratorField::Looseness => {
                ValueAccess::of(S::own_looseness, S::set_looseness, S::looseness)
            }
            GeneratorField::GivesWay => ValueAccess::held(S::own_gives_way, S::set_gives_way),
            GeneratorField::MusicianAccents => ValueAccess::of(
                MusicianSettings::own_accents,
                MusicianSettings::set_accents,
                MusicianSettings::accents,
            ),
            GeneratorField::Range => ValueAccess::of(S::own_range, S::set_range, S::range),
            _ => ValueAccess::held(S::own_notes, S::set_notes),
        }
    }

    /// The setting's name in the file.
    pub(super) fn file_name(self) -> &'static str {
        match self {
            GeneratorField::SwitchedOn => GENERATOR_ENABLED,
            GeneratorField::Restart => GENERATOR_RESTART,
            GeneratorField::ChordsFrom => generators::CHORDS_FROM,
            GeneratorField::AccompanimentMode => AccompanimentWords::MODE,
            GeneratorField::Style => AccompanimentWords::STYLE,
            GeneratorField::StrumDirection => AccompanimentWords::DIRECTION,
            GeneratorField::HoldsShape => AccompanimentWords::SHAPE,
            GeneratorField::Tuning => AccompanimentWords::TUNING,
            GeneratorField::Position => AccompanimentWords::POSITION,
            GeneratorField::Capo => AccompanimentWords::CAPO,
            GeneratorField::Strings => AccompanimentWords::STRINGS,
            GeneratorField::SingleNotes => AccompanimentWords::SINGLE_NOTES,
            GeneratorField::Color => AccompanimentWords::COLOR,
            GeneratorField::Strikes => AccompanimentWords::STROKES,
            GeneratorField::Cell => AccompanimentWords::CELL,
            GeneratorField::LetsRing => AccompanimentWords::LET_RING,
            GeneratorField::Spread => AccompanimentWords::SPREAD,
            GeneratorField::Fade => AccompanimentWords::FADE,
            GeneratorField::LooseTiming => AccompanimentWords::LOOSE_TIMING,
            GeneratorField::Upstroke => AccompanimentWords::UPSTROKE,
            GeneratorField::Approach => AccompanimentWords::APPROACH,
            _ => self.other_file_name(),
        }
    }

    /// The name in the file of one of the Chords' or the Musician's fields.
    fn other_file_name(self) -> &'static str {
        match self {
            GeneratorField::ChordsMode => generators::MODE,
            GeneratorField::ChordsEvery => generators::EVERY,
            GeneratorField::AutoChord => PatternRowWords::CHORD,
            GeneratorField::NoteOnTop => generators::NOTE_ON_TOP,
            GeneratorField::VoiceLeading => generators::VOICE_LEADING,
            GeneratorField::VoicingLowestOctave => TrackWords::LOWEST_OCTAVE,
            GeneratorField::VoicingHighestOctave => TrackWords::HIGHEST_OCTAVE,
            GeneratorField::RootInBass => generators::ROOT_IN_BASS,
            GeneratorField::Player => TrackWords::INSTRUMENT,
            GeneratorField::TuneFrom => generators::TUNE_FROM,
            GeneratorField::Activity => generators::ACTIVITY,
            GeneratorField::Loudness => generators::LOUDNESS,
            GeneratorField::Looseness => generators::LOOSENESS,
            GeneratorField::GivesWay => generators::GIVES_WAY,
            GeneratorField::MusicianAccents => AccompanimentWords::ACCENTS,
            GeneratorField::MusicianNotes => SetlistWords::NOTES,
            _ => generators::RANGE,
        }
    }
}
