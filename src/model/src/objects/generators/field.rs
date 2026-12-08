// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A generator's setting that a page shows as one field, named for what it is: its value through the generator's own
//! getters and setters, and its description in the generator's table.

use llamatron_description::value::Value;
use llamatron_names::file_format::{
    AccompanimentSetting, ClipSlotSetting, MatrixSetting, PartSetting, RampPart, Row,
    SetlistSetting, Shape, ShapePart, TrackSetting, GENERATOR_ENABLED, GENERATOR_RESTART,
};
use llamatron_names::{generator_names, name_templates, spec};

use crate::objects::generators::accompaniment::AccompanimentSettings;
use crate::objects::generators::arp::ArpSettings;
use crate::objects::generators::chords::ChordsSettings;
use crate::objects::generators::drift::DriftSettings;
use crate::objects::generators::hocket::HocketSettings;
use crate::objects::generators::musician::MusicianSettings;
use crate::objects::generators::phrasing::PhrasingSettings;
use crate::objects::generators::shapes::{part_name, ShapesSettings};
use crate::objects::generators::timing::{TimingPart, TimingSettings};
use crate::objects::generators::GeneratorSettings;
use crate::schema::tables::settings::{Described, Setting};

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
            ShapeEnd::Start => RampPart::START,
            ShapeEnd::End => RampPart::END,
            ShapeEnd::Over => RampPart::OVER,
            ShapeEnd::Then => ShapePart::THEN,
        }
    }
}

/// Each shape's fields, by shape, in the order of the shape's parts.
const SHAPE_FIELDS: [(&str, [GeneratorField; 4]); 3] = [
    (
        Shape::DENSITY,
        [
            GeneratorField::DensityStart,
            GeneratorField::DensityEnd,
            GeneratorField::DensityOver,
            GeneratorField::DensityThen,
        ],
    ),
    (
        Shape::SWELL,
        [
            GeneratorField::SwellStart,
            GeneratorField::SwellEnd,
            GeneratorField::SwellOver,
            GeneratorField::SwellThen,
        ],
    ),
    (
        Shape::ARTICULATE,
        [
            GeneratorField::ArticulateStart,
            GeneratorField::ArticulateEnd,
            GeneratorField::ArticulateOver,
            GeneratorField::ArticulateThen,
        ],
    ),
];
const SHAPE_ENDS: [ShapeEnd; 4] = [
    ShapeEnd::Start,
    ShapeEnd::End,
    ShapeEnd::Over,
    ShapeEnd::Then,
];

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

    /// The setting's value through the generator's own getters and setter.
    pub fn value(self) -> Value<GeneratorSettings> {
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
    fn plain_value(self) -> Value<GeneratorSettings> {
        type S = GeneratorSettings;
        match self {
            GeneratorField::SwitchedOn => Value::held(S::own_switched_on, S::set_switched_on),
            GeneratorField::Restart => Value::held(S::own_restart_word, S::set_restart_word),
            GeneratorField::ChordsFrom => Value::held(S::chords_from, S::set_chords_from),
            GeneratorField::HocketSource => Value::held(S::source, S::set_source),
            GeneratorField::SwellAccent => {
                Value::of(S::own_swell_accent, S::set_swell_accent, S::swell_accent)
            }
            _ => self
                .accompaniment_value()
                .unwrap_or_else(|| self.other_value()),
        }
    }

    /// The value of one of the Accompaniment's fields; None for another kind's.
    fn accompaniment_value(self) -> Option<Value<GeneratorSettings>> {
        type S = GeneratorSettings;
        Some(match self {
            GeneratorField::AccompanimentMode => Value::of(
                S::own_mode,
                AccompanimentSettings::set_mode,
                |settings: &S| AccompanimentSettings::mode(settings),
            ),
            GeneratorField::Style => Value::held(S::style_word, S::set_style_word),
            GeneratorField::StrumDirection => Value::of(
                S::own_strum_direction,
                S::set_strum_direction,
                S::strum_direction,
            ),
            GeneratorField::HoldsShape => {
                Value::of(S::own_holds_shape, S::set_holds_shape, S::holds_shape)
            }
            GeneratorField::Tuning => Value::of(S::own_tuning, S::set_tuning, S::tuning),
            GeneratorField::Position => Value::of(S::own_position, S::set_position, S::position),
            GeneratorField::Capo => Value::of(S::own_capo, S::set_capo, S::capo),
            GeneratorField::Strings => Value::of(S::own_strings, S::set_strings, S::strings),
            GeneratorField::SingleNotes => {
                Value::of(S::own_single_notes, S::set_single_notes, S::single_notes)
            }
            GeneratorField::Color => Value::of(S::own_color, S::set_color, S::color),
            GeneratorField::Strikes => Value::of(S::own_strikes, S::set_strikes, S::strikes),
            GeneratorField::Cell => Value::held(S::own_cell, S::set_cell),
            GeneratorField::LetsRing => Value::of(S::own_lets_ring, S::set_lets_ring, S::lets_ring),
            GeneratorField::Spread => Value::of(S::own_spread, S::set_spread, S::spread),
            GeneratorField::Fade => Value::of(S::own_fade, S::set_fade, S::fade),
            GeneratorField::LooseTiming => {
                Value::of(S::own_loose_timing, S::set_loose_timing, S::loose_timing)
            }
            GeneratorField::Upstroke => Value::of(S::own_upstroke, S::set_upstroke, S::upstroke),
            GeneratorField::Approach => Value::of(S::own_approach, S::set_approach, S::approach),
            _ => return None,
        })
    }

    /// The value of one of the Arp's, the Chords', the Drift's, the Musician's or the Phrasing's fields.
    fn other_value(self) -> Value<GeneratorSettings> {
        type S = GeneratorSettings;
        match self {
            GeneratorField::ArpStep => Value::held(S::own_step, S::set_step),
            GeneratorField::ArpOrder => Value::of(S::own_order, S::set_order, S::order),
            GeneratorField::OctaveRange => {
                Value::of(S::own_octave_range, S::set_octave_range, S::octave_range)
            }
            GeneratorField::OctaveJump => {
                Value::of(S::own_octave_jump, S::set_octave_jump, S::octave_jump)
            }
            GeneratorField::ChordsMode => {
                Value::of(S::own_mode_word, S::set_mode_word, S::mode_word)
            }
            GeneratorField::ChordsEvery => {
                Value::held(ChordsSettings::own_every, ChordsSettings::set_every)
            }
            GeneratorField::AutoChord => {
                Value::of(S::own_auto_chord, S::set_auto_chord, S::auto_chord)
            }
            GeneratorField::NoteOnTop => {
                Value::of(S::own_note_on_top, S::set_note_on_top, S::note_on_top)
            }
            GeneratorField::VoiceLeading => Value::held(S::voice_leading, S::set_voice_leading),
            GeneratorField::VoicingLowestOctave => Value::of(
                S::own_voicing_lowest_octave,
                S::set_voicing_lowest_octave,
                S::voicing_lowest_octave,
            ),
            GeneratorField::VoicingHighestOctave => Value::of(
                S::own_voicing_highest_octave,
                S::set_voicing_highest_octave,
                S::voicing_highest_octave,
            ),
            GeneratorField::RootInBass => {
                Value::of(S::own_root_in_bass, S::set_root_in_bass, S::root_in_bass)
            }
            GeneratorField::DriftEvery => {
                Value::held(DriftSettings::own_every, DriftSettings::set_every)
            }
            GeneratorField::StepsToB => Value::held(S::own_steps_to_b, S::set_steps_to_b),
            GeneratorField::DriftPath => Value::of(S::own_path, S::set_path, S::path),
            _ => self.player_value(),
        }
    }

    /// The value of one of the Musician's or the Phrasing's fields.
    fn player_value(self) -> Value<GeneratorSettings> {
        type S = GeneratorSettings;
        match self {
            GeneratorField::Player => {
                Value::of(S::own_player_name, S::set_player_name, S::player_name)
            }
            GeneratorField::TuneFrom => Value::held(S::tune_from, S::set_tune_from),
            GeneratorField::Activity => Value::of(S::own_activity, S::set_activity, S::activity),
            GeneratorField::Loudness => Value::of(S::own_loudness, S::set_loudness, S::loudness),
            GeneratorField::Looseness => {
                Value::of(S::own_looseness, S::set_looseness, S::looseness)
            }
            GeneratorField::GivesWay => Value::held(S::own_gives_way, S::set_gives_way),
            GeneratorField::MusicianAccents => Value::of(
                MusicianSettings::own_accents,
                MusicianSettings::set_accents,
                MusicianSettings::accents,
            ),
            GeneratorField::MusicianNotes => Value::held(S::own_notes, S::set_notes),
            GeneratorField::Range => Value::of(S::own_range, S::set_range, S::range),
            GeneratorField::LineBars => Value::of(S::own_line_bars, S::set_line_bars, S::line_bars),
            GeneratorField::Breath => Value::of(S::own_breath, S::set_breath, S::breath),
            GeneratorField::RiseAndFall => {
                Value::of(S::own_rise_and_fall, S::set_rise_and_fall, S::rise_and_fall)
            }
            _ => Value::of(S::own_note_join, S::set_note_join, S::note_join),
        }
    }

    /// The setting's name in the file.
    fn file_name(self) -> String {
        if let Some((shape, end)) = self.shape_part() {
            return part_name(shape, end.word());
        }
        if let Some(part) = self.timing_part() {
            return match self.is_timing_step() {
                true => name_templates::timing_part_step(part.word()),
                false => name_templates::timing_part_amount(part.word()),
            };
        }
        self.plain_file_name().to_string()
    }

    /// The name in the file of a field that is neither a shape's part nor a Timing part's.
    fn plain_file_name(self) -> &'static str {
        match self {
            GeneratorField::SwitchedOn => GENERATOR_ENABLED,
            GeneratorField::Restart => GENERATOR_RESTART,
            GeneratorField::ChordsFrom => generator_names::CHORDS_FROM,
            GeneratorField::AccompanimentMode => AccompanimentSetting::MODE,
            GeneratorField::Style => AccompanimentSetting::STYLE,
            GeneratorField::StrumDirection => AccompanimentSetting::DIRECTION,
            GeneratorField::HoldsShape => AccompanimentSetting::SHAPE,
            GeneratorField::Tuning => AccompanimentSetting::TUNING,
            GeneratorField::Position => AccompanimentSetting::POSITION,
            GeneratorField::Capo => AccompanimentSetting::CAPO,
            GeneratorField::Strings => AccompanimentSetting::STRINGS,
            GeneratorField::SingleNotes => AccompanimentSetting::SINGLE_NOTES,
            GeneratorField::Color => AccompanimentSetting::COLOR,
            GeneratorField::Strikes => AccompanimentSetting::STROKES,
            GeneratorField::Cell => AccompanimentSetting::CELL,
            GeneratorField::LetsRing => AccompanimentSetting::LET_RING,
            GeneratorField::Spread => AccompanimentSetting::SPREAD,
            GeneratorField::Fade => AccompanimentSetting::FADE,
            GeneratorField::LooseTiming => AccompanimentSetting::LOOSE_TIMING,
            GeneratorField::Upstroke => AccompanimentSetting::UPSTROKE,
            GeneratorField::Approach => AccompanimentSetting::APPROACH,
            _ => self.other_file_name(),
        }
    }

    /// The name in the file of one of the Arp's, the Chords', the Drift's, the Hocket's, the Musician's, the
    /// Phrasing's or the Shapes' fields.
    fn other_file_name(self) -> &'static str {
        match self {
            GeneratorField::ArpStep => generator_names::STEP,
            GeneratorField::ArpOrder => generator_names::ORDER,
            GeneratorField::OctaveRange => generator_names::OCTAVE_RANGE,
            GeneratorField::OctaveJump => generator_names::OCTAVE_JUMP,
            GeneratorField::ChordsMode => PartSetting::MODE,
            GeneratorField::ChordsEvery | GeneratorField::DriftEvery => generator_names::EVERY,
            GeneratorField::AutoChord => Row::CHORD,
            GeneratorField::NoteOnTop => generator_names::NOTE_ON_TOP,
            GeneratorField::VoiceLeading => generator_names::VOICE_LEADING,
            GeneratorField::VoicingLowestOctave => TrackSetting::LOWEST_OCTAVE,
            GeneratorField::VoicingHighestOctave => TrackSetting::HIGHEST_OCTAVE,
            GeneratorField::RootInBass => generator_names::ROOT_IN_BASS,
            GeneratorField::StepsToB => generator_names::STEPS_TO_B,
            GeneratorField::DriftPath => ClipSlotSetting::DIRECTION,
            GeneratorField::HocketSource => MatrixSetting::SOURCE,
            GeneratorField::Player => TrackSetting::INSTRUMENT,
            GeneratorField::TuneFrom => generator_names::TUNE_FROM,
            GeneratorField::Activity => generator_names::ACTIVITY,
            GeneratorField::Loudness => generator_names::LOUDNESS,
            GeneratorField::Looseness => generator_names::LOOSENESS,
            GeneratorField::GivesWay => generator_names::GIVES_WAY,
            GeneratorField::MusicianAccents => AccompanimentSetting::ACCENTS,
            GeneratorField::MusicianNotes | GeneratorField::NoteJoin => SetlistSetting::NOTES,
            GeneratorField::Range => spec::RANGE,
            GeneratorField::LineBars => generator_names::LINE_BARS,
            GeneratorField::Breath => generator_names::BREATH,
            GeneratorField::RiseAndFall => generator_names::RISE_AND_FALL,
            _ => generator_names::SWELL_ACCENT,
        }
    }
}

/// The value of one part of a shape.
fn shape_value(shape: &'static str, end: ShapeEnd) -> Value<GeneratorSettings> {
    type S = GeneratorSettings;
    match end {
        ShapeEnd::Start => Value::held(
            move |settings: &S| settings.own_shape_start(shape),
            move |settings: &mut S, percent| settings.set_shape_start(shape, percent),
        ),
        ShapeEnd::End => Value::held(
            move |settings: &S| settings.own_shape_end(shape),
            move |settings: &mut S, percent| settings.set_shape_end(shape, percent),
        ),
        ShapeEnd::Over => Value::held(
            move |settings: &S| settings.own_shape_over(shape),
            move |settings: &mut S, length| settings.set_shape_over(shape, length),
        ),
        ShapeEnd::Then => Value::held(
            move |settings: &S| settings.shape_then(shape),
            move |settings: &mut S, then| settings.set_shape_then(shape, then),
        ),
    }
}

/// The value of a Timing part's step or amount; the Glide's amount is a length, the others' a percent.
fn timing_value(field: GeneratorField, part: TimingPart) -> Value<GeneratorSettings> {
    type S = GeneratorSettings;
    if field.is_timing_step() {
        return Value::held(
            move |settings: &S| settings.own_part_step(part),
            move |settings: &mut S, length| settings.set_part_step(part, length),
        );
    }
    if part == TimingPart::Glide {
        return Value::held(S::own_glide_amount, S::set_glide_amount);
    }
    Value::held(
        move |settings: &S| settings.own_part_percent(part),
        move |settings: &mut S, percent| settings.set_part_percent(part, percent),
    )
}
