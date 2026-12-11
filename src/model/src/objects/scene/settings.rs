// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The scene's settings, each declared once as a key, and where they stand: in the file's order, and on the scene
//! page's Settings tab, with the choices the set offers and the scale the song gives where the scene leaves it out.

use llamatron_core::editing::above::InheritedFrom;
use llamatron_core::editing::allowed::ShownChoice;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasLayout, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::one_of::WordListKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting_declaration::{SettingDeclaration, SettingId};
use llamatron_core::editing::settings::Settings;
use llamatron_strings::{errors, labels, messages};

use super::Scene;
use crate::file::constants::file_format::{
    RampWay, SceneSetting, Section, Shape, TrackSetting, VelocitySetting, SECTION_KINDS,
    SHAPE_THENS,
};
use crate::kinds::checked::Checked;
use crate::kinds::exact::Exact;
use crate::objects::choices::ramp::RampKeys;
use crate::objects::choices::shape::ShapeKeys;
use crate::objects::groove_choice::GrooveChoice;
use crate::objects::row_choices::plain_choices;
use crate::objects::setlist::Setlist;
use crate::objects::song::Song;
use crate::schema::tables::defaults::DEFAULT_REPEAT;
use crate::schema::tables::limits::{
    MAX_ARTICULATE, MAX_PERCENT, MAX_RAMP_BARS, MAX_SCENE_REPEAT, MAX_TEMPO_PERCENT,
    MAX_VELOCITY_PERCENT, MIN_ARTICULATE, MIN_RAMP_BARS, MIN_SCENE_REPEAT, MIN_TEMPO_PERCENT,
    MIN_VELOCITY_PERCENT,
};
use crate::schema::tables::settings::Check;
use crate::values::tables::lists::FACTORY_GROOVE_NAMES;

/// Where a scene stands: its set and its song.
pub struct SceneSurroundings<'a> {
    pub set: &'a Setlist,
    pub song: &'a Song,
}

const TEMPO_PERCENT: Exact = Exact::between(MIN_TEMPO_PERCENT, MAX_TEMPO_PERCENT);
const RAMP_BARS: WholeKind = WholeKind::between(MIN_RAMP_BARS, MAX_RAMP_BARS);
const VELOCITY_PERCENT: WholeKind = WholeKind::between(MIN_VELOCITY_PERCENT, MAX_VELOCITY_PERCENT);

pub static NAME: SettingDeclaration<TypedTextKind> =
    SettingDeclaration::optional(SceneSetting::NAME, labels::MSG_NAME_LABEL, TypedTextKind)
        .refused_with(errors::ERR_SCENE_NAME_NOT_TEXT);
pub static SECTION: SettingDeclaration<WordListKind> = SettingDeclaration::optional(
    SceneSetting::SECTION,
    labels::MSG_SCENE_SECTION_LABEL,
    WordListKind::as_written(SECTION_KINDS),
)
.refused_with(errors::ERR_BAD_SECTION);
pub static REPEAT: SettingDeclaration<WholeKind> = SettingDeclaration::new(
    SceneSetting::REPEAT,
    labels::MSG_REPEAT_LABEL,
    WholeKind::between(MIN_SCENE_REPEAT, MAX_SCENE_REPEAT),
)
.defaulting_to(DEFAULT_REPEAT)
.refused_with(errors::ERR_BAD_REPEAT);
pub static LAUNCH_TOGETHER: SettingDeclaration<FlagKind> = SettingDeclaration::new(
    SceneSetting::LAUNCH_TOGETHER,
    labels::MSG_LAUNCH_TOGETHER_LABEL,
    FlagKind,
)
.defaulting_to(true)
.refused_with(errors::ERR_LAUNCH_TOGETHER_NOT_TRUE_OR_FALSE);
pub static SCALE: SettingDeclaration<Checked<String>> = SettingDeclaration::optional(
    SceneSetting::SCALE,
    labels::MSG_SCALE_LABEL,
    Checked::by(Check::SceneScaleName),
)
.drawn(ControlKind::Picked);
pub static GROOVE: SettingDeclaration<Checked<GrooveChoice>> = SettingDeclaration::optional(
    SceneSetting::GROOVE,
    labels::MSG_GROOVE_LABEL,
    Checked::by(Check::GrooveChoice),
)
.drawn(ControlKind::Chosen);
pub static TEMPO: SettingDeclaration<Exact> =
    SettingDeclaration::optional(SceneSetting::TEMPO, labels::MSG_TEMPO_LABEL, TEMPO_PERCENT)
        .refused_with(errors::ERR_BAD_TEMPO_PERCENT);
pub static TEMPO_IN: RampKeys<Exact> = RampKeys {
    start: tempo(SceneSetting::TEMPO_IN_START, labels::MSG_TEMPO_IN_START_LABEL),
    end: tempo(SceneSetting::TEMPO_IN_END, labels::MSG_TEMPO_IN_END_LABEL),
    over: bars(SceneSetting::TEMPO_IN_OVER, labels::MSG_TEMPO_IN_OVER_LABEL),
};
pub static TEMPO_OUT: RampKeys<Exact> = RampKeys {
    start: tempo(SceneSetting::TEMPO_OUT_START, labels::MSG_TEMPO_OUT_START_LABEL),
    end: tempo(SceneSetting::TEMPO_OUT_END, labels::MSG_TEMPO_OUT_END_LABEL),
    over: bars(SceneSetting::TEMPO_OUT_OVER, labels::MSG_TEMPO_OUT_OVER_LABEL),
};
pub static RESET_DRAWS: SettingDeclaration<Checked<Vec<String>>> = SettingDeclaration::optional(
    SceneSetting::RESET_DRAWS,
    labels::MSG_RESET_DRAWS_TAB,
    Checked::by(Check::ResetDraws),
);
pub static CHAINS: SettingDeclaration<Checked<Vec<String>>> = SettingDeclaration::optional(
    SceneSetting::CHAINS,
    labels::MSG_GENERATORS_FIELD_LABEL,
    Checked::by(Check::ChainNames),
);
pub static VELOCITY: SettingDeclaration<WholeKind> = SettingDeclaration::optional(
    TrackSetting::VELOCITY,
    labels::MSG_VELOCITY_PERCENT_LABEL,
    VELOCITY_PERCENT,
);
pub static VELOCITY_IN: RampKeys<WholeKind> = RampKeys {
    start: velocity(VelocitySetting::IN_START, labels::MSG_VELOCITY_IN_START_LABEL),
    end: velocity(VelocitySetting::IN_END, labels::MSG_VELOCITY_IN_END_LABEL),
    over: bars(VelocitySetting::IN_OVER, labels::MSG_VELOCITY_IN_OVER_LABEL),
};
pub static VELOCITY_OUT: RampKeys<WholeKind> = RampKeys {
    start: velocity(VelocitySetting::OUT_START, labels::MSG_VELOCITY_OUT_START_LABEL),
    end: velocity(VelocitySetting::OUT_END, labels::MSG_VELOCITY_OUT_END_LABEL),
    over: bars(VelocitySetting::OUT_OVER, labels::MSG_VELOCITY_OUT_OVER_LABEL),
};
pub static DENSITY: ShapeKeys = shape(
    [
        (SceneSetting::DENSITY_START, labels::MSG_DENSITY_START_LABEL),
        (SceneSetting::DENSITY_END, labels::MSG_DENSITY_END_LABEL),
        (SceneSetting::DENSITY_OVER, labels::MSG_DENSITY_OVER_LABEL),
        (SceneSetting::DENSITY_THEN, labels::MSG_DENSITY_THEN_LABEL),
    ],
    WholeKind::between(0, MAX_PERCENT),
);
pub static ARTICULATE: ShapeKeys = shape(
    [
        (SceneSetting::ARTICULATE_START, labels::MSG_ARTICULATE_START_LABEL),
        (SceneSetting::ARTICULATE_END, labels::MSG_ARTICULATE_END_LABEL),
        (SceneSetting::ARTICULATE_OVER, labels::MSG_ARTICULATE_OVER_LABEL),
        (SceneSetting::ARTICULATE_THEN, labels::MSG_ARTICULATE_THEN_LABEL),
    ],
    WholeKind::between(MIN_ARTICULATE, MAX_ARTICULATE),
);

/// A part of a tempo ramp, as a percentage of the song's tempo.
const fn tempo(name: &'static str, label: &'static str) -> SettingDeclaration<Exact> {
    SettingDeclaration::optional(name, label, TEMPO_PERCENT)
        .refused_with(errors::ERR_BAD_TEMPO_PERCENT)
}

/// The bars a ramp takes.
const fn bars(name: &'static str, label: &'static str) -> SettingDeclaration<WholeKind> {
    SettingDeclaration::optional(name, label, RAMP_BARS).refused_with(errors::ERR_BAD_RAMP_BARS)
}

/// A part of a velocity ramp, as a percentage of the scene's loudness.
const fn velocity(name: &'static str, label: &'static str) -> SettingDeclaration<WholeKind> {
    SettingDeclaration::optional(name, label, VELOCITY_PERCENT)
}

/// How many parts a shape is set by: its start, end, length and what it does after.
const PARTS_A_SHAPE: usize = 4;

/// A shape's keys, by its four file words and labels, its start and end held within a range of its own.
const fn shape(
    [start, end, over, then]: [(&'static str, &'static str); PARTS_A_SHAPE],
    percent: WholeKind,
) -> ShapeKeys {
    ShapeKeys {
        start: SettingDeclaration::optional(start.0, start.1, percent),
        end: SettingDeclaration::optional(end.0, end.1, percent),
        over: SettingDeclaration::optional(over.0, over.1, Checked::by(Check::TimeLength)),
        then: SettingDeclaration::optional(then.0, then.1, WordListKind::as_written(SHAPE_THENS)),
    }
}

impl<'a> HasLayout<SceneSurroundings<'a>> for Scene {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }

    /// A scene of these settings and no clips, as a scene's settings alone are worked out on.
    fn of(settings: Settings) -> Scene {
        Scene { settings, clip_slots: None }
    }

    /// The scene's settings in the file's order, and its page's Settings tab.
    fn layout() -> ObjectLayout<Scene, SceneSurroundings<'a>> {
        let mut entries =
            vec![ObjectSetting::of(&NAME), ObjectSetting::of(&SECTION), ObjectSetting::of(&REPEAT)];
        entries.push(
            ObjectSetting::of(&SCALE).offering(scales).from_above(InheritedFrom::Song, song_scale),
        );
        entries.push(ObjectSetting::of(&TEMPO));
        entries.extend(TEMPO_IN.entries());
        entries.extend(TEMPO_OUT.entries());
        entries.push(ObjectSetting::of(&RESET_DRAWS));
        entries.push(ObjectSetting::of(&GROOVE).offering(grooves));
        entries.push(ObjectSetting::of(&LAUNCH_TOGETHER));
        entries.push(ObjectSetting::of(&CHAINS));
        entries.push(ObjectSetting::of(&VELOCITY));
        entries.extend(VELOCITY_IN.entries());
        entries.extend(VELOCITY_OUT.entries());
        entries.extend(DENSITY.entries());
        entries.extend(ARTICULATE.entries());
        let playing =
            [SECTION.id(), REPEAT.id(), LAUNCH_TOGETHER.id(), SCALE.id(), GROOVE.id(), TEMPO.id()];
        ObjectLayout::filed(entries).tab(
            labels::MSG_SETTINGS_TAB,
            vec![(Some(labels::MSG_PLAYING_HEADING), playing.to_vec())],
        )
    }
}

/// The key of the scene's loudness level, or of one part of its ramp in or out, by the file's way and part.
pub fn loudness_key(ramp: Option<(&str, &str)>) -> Option<SettingId> {
    let Some((way, part)) = ramp else { return Some(VELOCITY.id()) };
    match way {
        RampWay::IN => VELOCITY_IN.id_of(part),
        RampWay::OUT => VELOCITY_OUT.id_of(part),
        _ => None,
    }
}

/// The key of one part of the scene's tempo ramp in or out, by the file's way and part.
pub fn tempo_ramp_key(way: &str, part: &str) -> Option<SettingId> {
    match way {
        RampWay::IN => TEMPO_IN.id_of(part),
        RampWay::OUT => TEMPO_OUT.id_of(part),
        _ => None,
    }
}

/// The key of one part of one of the scene's shapes, by the file's shape and part.
pub fn shape_key(shape: &str, part: &str) -> Option<SettingId> {
    match shape {
        Shape::DENSITY => DENSITY.id_of(part),
        Shape::ARTICULATE => ARTICULATE.id_of(part),
        _ => None,
    }
}

/// The set's scales, by name.
fn scales(_scene: &Scene, around: &SceneSurroundings<'_>) -> Vec<ShownChoice> {
    let names: Vec<String> =
        around.set.items(Section::SCALES).iter().map(|(name, _)| name.clone()).collect();
    plain_choices(&names)
}

/// The factory grooves, then the set's own.
fn grooves(_scene: &Scene, around: &SceneSurroundings<'_>) -> Vec<ShownChoice> {
    let mut names: Vec<String> = FACTORY_GROOVE_NAMES.iter().map(|name| name.to_string()).collect();
    names.extend(around.set.items(Section::GROOVES).iter().map(|(name, _)| name.clone()));
    plain_choices(&names)
}

/// The song's scale, else no scale.
fn song_scale(_scene: &Scene, around: &SceneSurroundings<'_>) -> PlainValue {
    let scale = around.song.scale_name();
    PlainValue::Text(scale.unwrap_or_else(|| messages::MSG_NO_SCALE.to_string()))
}
