// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A generator's setting that a page shows as one field, named for what it is: its value through the generator's own
//! getters and setters, and its description in the generator's table.

use llamatron_core::editing::value::ValueAccess;
use llamatron_strings::generator_texts::{
    accompaniment, arp, chords, drift, hocket, musician, phrasing, shapes, timing,
};

use crate::file::constants::file_format::{
    AccompanimentWords, ClipSlotWords, PatternRowWords, RampPartWords, SetlistWords,
    ShapePartWords, ShapeWords, TrackWords, GENERATOR_ENABLED, GENERATOR_RESTART,
};
use crate::objects::generators::accompaniment::AccompanimentSettings;
use crate::objects::generators::arp::ArpSettings;
use crate::objects::generators::chords::ChordsSettings;
use crate::objects::generators::constants::generators;
use crate::objects::generators::drift::DriftSettings;
use crate::objects::generators::hocket::HocketSettings;
use crate::objects::generators::musician::MusicianSettings;
use crate::objects::generators::phrasing::PhrasingSettings;
use crate::objects::generators::shapes::{part_name, ShapesSettings};
use crate::objects::generators::timing::{TimingPart, TimingSettings};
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
    ArpStep,
    ArpOrder,
    OctaveRange,
    OctaveJump,
    ChordsMode,
    ChordsEvery,
    AutoChord,
    NoteOnTop,
    VoiceLeading,
    VoicingLowestOctave,
    VoicingHighestOctave,
    RootInBass,
    DriftEvery,
    StepsToB,
    DriftPath,
    HocketSource,
    Player,
    TuneFrom,
    Activity,
    Loudness,
    Looseness,
    GivesWay,
    MusicianAccents,
    MusicianNotes,
    Range,
    LineBars,
    Breath,
    RiseAndFall,
    NoteJoin,
    DensityStart,
    DensityEnd,
    DensityOver,
    DensityThen,
    SwellStart,
    SwellEnd,
    SwellOver,
    SwellThen,
    ArticulateStart,
    ArticulateEnd,
    ArticulateOver,
    ArticulateThen,
    SwellAccent,
    RushStep,
    RushAmount,
    DragStep,
    DragAmount,
    ShortenStep,
    ShortenAmount,
    GlideStep,
    GlideAmount,
}

/// Every field, in the order the enum lists them.
pub const EVERY_FIELD: [GeneratorField; 71] = [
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
    GeneratorField::ArpStep,
    GeneratorField::ArpOrder,
    GeneratorField::OctaveRange,
    GeneratorField::OctaveJump,
    GeneratorField::ChordsMode,
    GeneratorField::ChordsEvery,
    GeneratorField::AutoChord,
    GeneratorField::NoteOnTop,
    GeneratorField::VoiceLeading,
    GeneratorField::VoicingLowestOctave,
    GeneratorField::VoicingHighestOctave,
    GeneratorField::RootInBass,
    GeneratorField::DriftEvery,
    GeneratorField::StepsToB,
    GeneratorField::DriftPath,
    GeneratorField::HocketSource,
    GeneratorField::Player,
    GeneratorField::TuneFrom,
    GeneratorField::Activity,
    GeneratorField::Loudness,
    GeneratorField::Looseness,
    GeneratorField::GivesWay,
    GeneratorField::MusicianAccents,
    GeneratorField::MusicianNotes,
    GeneratorField::Range,
    GeneratorField::LineBars,
    GeneratorField::Breath,
    GeneratorField::RiseAndFall,
    GeneratorField::NoteJoin,
    GeneratorField::DensityStart,
    GeneratorField::DensityEnd,
    GeneratorField::DensityOver,
    GeneratorField::DensityThen,
    GeneratorField::SwellStart,
    GeneratorField::SwellEnd,
    GeneratorField::SwellOver,
    GeneratorField::SwellThen,
    GeneratorField::ArticulateStart,
    GeneratorField::ArticulateEnd,
    GeneratorField::ArticulateOver,
    GeneratorField::ArticulateThen,
    GeneratorField::SwellAccent,
    GeneratorField::RushStep,
    GeneratorField::RushAmount,
    GeneratorField::DragStep,
    GeneratorField::DragAmount,
    GeneratorField::ShortenStep,
    GeneratorField::ShortenAmount,
    GeneratorField::GlideStep,
    GeneratorField::GlideAmount,
];

/// The four parts of a shape, in the order a shape's fields run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ShapeEnd {
    Start,
    End,
    Over,
    Then,
}

impl ShapeEnd {
    fn word(self) -> &'static str {
        match self {
            ShapeEnd::Start => RampPartWords::START,
            ShapeEnd::End => RampPartWords::END,
            ShapeEnd::Over => RampPartWords::OVER,
            ShapeEnd::Then => ShapePartWords::THEN,
        }
    }
}

/// Each shape's fields, by shape, in the order of the shape's parts.
const SHAPE_FIELDS: [(&str, [GeneratorField; 4]); 3] = [
    (
        ShapeWords::DENSITY,
        [
            GeneratorField::DensityStart,
            GeneratorField::DensityEnd,
            GeneratorField::DensityOver,
            GeneratorField::DensityThen,
        ],
    ),
    (
        ShapeWords::SWELL,
        [
            GeneratorField::SwellStart,
            GeneratorField::SwellEnd,
            GeneratorField::SwellOver,
            GeneratorField::SwellThen,
        ],
    ),
    (
        ShapeWords::ARTICULATE,
        [
            GeneratorField::ArticulateStart,
            GeneratorField::ArticulateEnd,
            GeneratorField::ArticulateOver,
            GeneratorField::ArticulateThen,
        ],
    ),
];
const SHAPE_ENDS: [ShapeEnd; 4] = [ShapeEnd::Start, ShapeEnd::End, ShapeEnd::Over, ShapeEnd::Then];

impl GeneratorField {
    /// The field of one part of a shape, by the file's words for the shape and the part; None for words no shape has.
    pub fn shape(shape: &str, part: &str) -> Option<GeneratorField> {
        let (_, fields) = SHAPE_FIELDS.iter().find(|(named, _)| *named == shape)?;
        let end = SHAPE_ENDS.iter().position(|end| end.word() == part)?;
        Some(fields[end])
    }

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
            G::ArpStep | G::ArpOrder | G::OctaveRange | G::OctaveJump => tables::ARP_SETTINGS,
            G::ChordsMode | G::ChordsEvery | G::AutoChord | G::NoteOnTop | G::VoiceLeading => {
                tables::CHORDS_SETTINGS
            }
            G::VoicingLowestOctave | G::VoicingHighestOctave | G::RootInBass => {
                tables::CHORDS_SETTINGS
            }
            G::DriftEvery | G::StepsToB | G::DriftPath => tables::DRIFT_SETTINGS,
            G::HocketSource => tables::HOCKET_SETTINGS,
            G::Player | G::TuneFrom | G::Activity | G::Loudness | G::Looseness | G::GivesWay => {
                tables::MUSICIAN_SETTINGS
            }
            G::MusicianAccents | G::MusicianNotes | G::Range => tables::MUSICIAN_SETTINGS,
            G::LineBars | G::Breath | G::RiseAndFall | G::NoteJoin => tables::PHRASING_SETTINGS,
            G::RushStep | G::RushAmount | G::DragStep | G::DragAmount => tables::TIMING_SETTINGS,
            G::ShortenStep | G::ShortenAmount | G::GlideStep | G::GlideAmount => {
                tables::TIMING_SETTINGS
            }
            _ => tables::SHAPES_SETTINGS,
        })
    }

    /// The field's label on a generator's page; None for a field the page labels within a table of its own, a shape's
    /// part or the switch that turns the generator on.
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
            GeneratorField::ArpStep => arp::MSG_STEP_LABEL,
            GeneratorField::ArpOrder => arp::MSG_ORDER_LABEL,
            GeneratorField::OctaveRange => arp::MSG_OCTAVE_RANGE_LABEL,
            GeneratorField::OctaveJump => arp::MSG_OCTAVE_JUMP_LABEL,
            GeneratorField::ChordsEvery => chords::MSG_EVERY_LABEL,
            GeneratorField::AutoChord => chords::MSG_CHORD_LABEL,
            GeneratorField::NoteOnTop => chords::MSG_NOTE_ON_TOP_LABEL,
            GeneratorField::VoiceLeading => chords::MSG_VOICE_LEADING_LABEL,
            GeneratorField::VoicingLowestOctave => chords::MSG_LOWEST_OCTAVE_LABEL,
            GeneratorField::VoicingHighestOctave => chords::MSG_HIGHEST_OCTAVE_LABEL,
            GeneratorField::RootInBass => chords::MSG_KEEP_THE_ROOT_IN_THE_BASS_LABEL,
            GeneratorField::ChordsMode => chords::MSG_MODE_LABEL,
            GeneratorField::DriftEvery => drift::MSG_EVERY_LABEL,
            GeneratorField::StepsToB => drift::MSG_STEPS_TO_B_LABEL,
            GeneratorField::DriftPath => drift::MSG_DIRECTION_LABEL,
            GeneratorField::HocketSource => hocket::MSG_SOURCE_TRACK_LABEL,
            GeneratorField::Player => musician::MSG_INSTRUMENT_LABEL,
            GeneratorField::TuneFrom => musician::MSG_TUNE_FROM_LABEL,
            GeneratorField::Activity => musician::MSG_ACTIVITY_LABEL,
            GeneratorField::Loudness => musician::MSG_LOUDNESS_LABEL,
            GeneratorField::Looseness => musician::MSG_LOOSENESS_LABEL,
            GeneratorField::GivesWay => musician::MSG_GIVES_WAY_LABEL,
            GeneratorField::MusicianAccents => musician::MSG_ACCENTS_LABEL,
            GeneratorField::MusicianNotes => musician::MSG_NOTES_LABEL,
            GeneratorField::Range => musician::MSG_RANGE_LABEL,
            GeneratorField::LineBars => phrasing::MSG_LINE_LABEL,
            GeneratorField::Breath => phrasing::MSG_BREATH_LABEL,
            GeneratorField::RiseAndFall => phrasing::MSG_RISE_AND_FALL_LABEL,
            GeneratorField::NoteJoin => phrasing::MSG_NOTES_LABEL,
            GeneratorField::SwellAccent => shapes::MSG_SWELL_ACCENT_LABEL,
            GeneratorField::RushStep => timing::MSG_RUSH_STEP_LABEL,
            GeneratorField::RushAmount => timing::MSG_RUSH_AMOUNT_LABEL,
            GeneratorField::DragStep => timing::MSG_DRAG_STEP_LABEL,
            GeneratorField::DragAmount => timing::MSG_DRAG_AMOUNT_LABEL,
            GeneratorField::ShortenStep => timing::MSG_SHORTEN_STEP_LABEL,
            GeneratorField::ShortenAmount => timing::MSG_SHORTEN_AMOUNT_LABEL,
            GeneratorField::GlideStep => timing::MSG_GLIDE_STEP_LABEL,
            GeneratorField::GlideAmount => timing::MSG_GLIDE_AMOUNT_LABEL,
            _ => return None,
        })
    }

    /// The setting's value through the generator's own getters and setter.
    pub fn value(self) -> ValueAccess<GeneratorSettings> {
        if let Some((shape, end)) = self.shape_part() {
            return shape_value(shape, end);
        }
        if let Some(part) = self.timing_part() {
            return timing_value(self, part);
        }
        self.plain_value()
    }

    /// The shape and the part of a shape's field; None for any other field.
    fn shape_part(self) -> Option<(&'static str, ShapeEnd)> {
        SHAPE_FIELDS.iter().find_map(|(shape, fields)| {
            let end = fields.iter().position(|field| *field == self)?;
            Some((*shape, SHAPE_ENDS[end]))
        })
    }

    /// The Timing part of a Timing step's or amount's field; None for any other field.
    fn timing_part(self) -> Option<TimingPart> {
        match self {
            GeneratorField::RushStep | GeneratorField::RushAmount => Some(TimingPart::Rush),
            GeneratorField::DragStep | GeneratorField::DragAmount => Some(TimingPart::Drag),
            GeneratorField::ShortenStep | GeneratorField::ShortenAmount => {
                Some(TimingPart::Shorten)
            }
            GeneratorField::GlideStep | GeneratorField::GlideAmount => Some(TimingPart::Glide),
            _ => None,
        }
    }

    fn is_timing_step(self) -> bool {
        matches!(
            self,
            GeneratorField::RushStep
                | GeneratorField::DragStep
                | GeneratorField::ShortenStep
                | GeneratorField::GlideStep
        )
    }

    /// The value of a field that is neither a shape's part nor a Timing part's.
    fn plain_value(self) -> ValueAccess<GeneratorSettings> {
        type S = GeneratorSettings;
        match self {
            GeneratorField::SwitchedOn => ValueAccess::held(S::own_switched_on, S::set_switched_on),
            GeneratorField::Restart => ValueAccess::held(S::own_restart_word, S::set_restart_word),
            GeneratorField::ChordsFrom => ValueAccess::held(S::chords_from, S::set_chords_from),
            GeneratorField::HocketSource => ValueAccess::held(S::source, S::set_source),
            GeneratorField::SwellAccent => {
                ValueAccess::of(S::own_swell_accent, S::set_swell_accent, S::swell_accent)
            }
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

    /// The value of one of the Arp's, the Chords', the Drift's, the Musician's or the Phrasing's fields.
    fn other_value(self) -> ValueAccess<GeneratorSettings> {
        type S = GeneratorSettings;
        match self {
            GeneratorField::ArpStep => ValueAccess::held(S::own_step, S::set_step),
            GeneratorField::ArpOrder => ValueAccess::of(S::own_order, S::set_order, S::order),
            GeneratorField::OctaveRange => {
                ValueAccess::of(S::own_octave_range, S::set_octave_range, S::octave_range)
            }
            GeneratorField::OctaveJump => {
                ValueAccess::of(S::own_octave_jump, S::set_octave_jump, S::octave_jump)
            }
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
            GeneratorField::DriftEvery => {
                ValueAccess::held(DriftSettings::own_every, DriftSettings::set_every)
            }
            GeneratorField::StepsToB => ValueAccess::held(S::own_steps_to_b, S::set_steps_to_b),
            GeneratorField::DriftPath => ValueAccess::of(S::own_path, S::set_path, S::path),
            _ => self.player_value(),
        }
    }

    /// The value of one of the Musician's or the Phrasing's fields.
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
            GeneratorField::MusicianNotes => ValueAccess::held(S::own_notes, S::set_notes),
            GeneratorField::Range => ValueAccess::of(S::own_range, S::set_range, S::range),
            GeneratorField::LineBars => {
                ValueAccess::of(S::own_line_bars, S::set_line_bars, S::line_bars)
            }
            GeneratorField::Breath => ValueAccess::of(S::own_breath, S::set_breath, S::breath),
            GeneratorField::RiseAndFall => {
                ValueAccess::of(S::own_rise_and_fall, S::set_rise_and_fall, S::rise_and_fall)
            }
            _ => ValueAccess::of(S::own_note_join, S::set_note_join, S::note_join),
        }
    }

    /// The setting's name in the file.
    pub(super) fn file_name(self) -> String {
        if let Some((shape, end)) = self.shape_part() {
            return part_name(shape, end.word());
        }
        if let Some(part) = self.timing_part() {
            return match self.is_timing_step() {
                true => crate::objects::generators::constants::name_templates::timing_part_step(
                    part.word(),
                ),
                false => crate::objects::generators::constants::name_templates::timing_part_amount(
                    part.word(),
                ),
            };
        }
        self.plain_file_name().to_string()
    }

    /// The name in the file of a field that is neither a shape's part nor a Timing part's.
    fn plain_file_name(self) -> &'static str {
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

    /// The name in the file of one of the Arp's, the Chords', the Drift's, the Hocket's, the Musician's, the
    /// Phrasing's or the Shapes' fields.
    fn other_file_name(self) -> &'static str {
        match self {
            GeneratorField::ArpStep => generators::STEP,
            GeneratorField::ArpOrder => generators::ORDER,
            GeneratorField::OctaveRange => generators::OCTAVE_RANGE,
            GeneratorField::OctaveJump => generators::OCTAVE_JUMP,
            GeneratorField::ChordsMode => generators::MODE,
            GeneratorField::ChordsEvery | GeneratorField::DriftEvery => generators::EVERY,
            GeneratorField::AutoChord => PatternRowWords::CHORD,
            GeneratorField::NoteOnTop => generators::NOTE_ON_TOP,
            GeneratorField::VoiceLeading => generators::VOICE_LEADING,
            GeneratorField::VoicingLowestOctave => TrackWords::LOWEST_OCTAVE,
            GeneratorField::VoicingHighestOctave => TrackWords::HIGHEST_OCTAVE,
            GeneratorField::RootInBass => generators::ROOT_IN_BASS,
            GeneratorField::StepsToB => generators::STEPS_TO_B,
            GeneratorField::DriftPath => ClipSlotWords::DIRECTION,
            GeneratorField::HocketSource => generators::SOURCE,
            GeneratorField::Player => TrackWords::INSTRUMENT,
            GeneratorField::TuneFrom => generators::TUNE_FROM,
            GeneratorField::Activity => generators::ACTIVITY,
            GeneratorField::Loudness => generators::LOUDNESS,
            GeneratorField::Looseness => generators::LOOSENESS,
            GeneratorField::GivesWay => generators::GIVES_WAY,
            GeneratorField::MusicianAccents => AccompanimentWords::ACCENTS,
            GeneratorField::MusicianNotes | GeneratorField::NoteJoin => SetlistWords::NOTES,
            GeneratorField::Range => generators::RANGE,
            GeneratorField::LineBars => generators::LINE_BARS,
            GeneratorField::Breath => generators::BREATH,
            GeneratorField::RiseAndFall => generators::RISE_AND_FALL,
            _ => generators::SWELL_ACCENT,
        }
    }
}

/// The value of one part of a shape.
fn shape_value(shape: &'static str, end: ShapeEnd) -> ValueAccess<GeneratorSettings> {
    type S = GeneratorSettings;
    match end {
        ShapeEnd::Start => ValueAccess::held(
            move |settings: &S| settings.own_shape_start(shape),
            move |settings: &mut S, percent| settings.set_shape_start(shape, percent),
        ),
        ShapeEnd::End => ValueAccess::held(
            move |settings: &S| settings.own_shape_end(shape),
            move |settings: &mut S, percent| settings.set_shape_end(shape, percent),
        ),
        ShapeEnd::Over => ValueAccess::held(
            move |settings: &S| settings.own_shape_over(shape),
            move |settings: &mut S, length| settings.set_shape_over(shape, length),
        ),
        ShapeEnd::Then => ValueAccess::held(
            move |settings: &S| settings.shape_then(shape),
            move |settings: &mut S, then| settings.set_shape_then(shape, then),
        ),
    }
}

/// The value of a Timing part's step or amount; the Glide's amount is a length, the others' a percent.
fn timing_value(field: GeneratorField, part: TimingPart) -> ValueAccess<GeneratorSettings> {
    type S = GeneratorSettings;
    if field.is_timing_step() {
        return ValueAccess::held(
            move |settings: &S| settings.own_part_step(part),
            move |settings: &mut S, length| settings.set_part_step(part, length),
        );
    }
    if part == TimingPart::Glide {
        return ValueAccess::held(S::own_glide_amount, S::set_glide_amount);
    }
    ValueAccess::held(
        move |settings: &S| settings.own_part_percent(part),
        move |settings: &mut S, percent| settings.set_part_percent(part, percent),
    )
}
