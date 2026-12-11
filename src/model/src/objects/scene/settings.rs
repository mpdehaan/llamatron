// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The scene's settings, each declared once as a key, and where they stand: in the file's order, and on the scene
//! page's Settings tab, with the choices the set offers and the scale the song gives where the scene leaves it out. A
//! clip holds the scene's loudness, shapes, chains and draws started again under the same words, through these.

use llamatron_core::editing::above::InheritedFrom;
use llamatron_core::editing::allowed::ShownChoice;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{
    HasLayout, HasSettings, ObjectLayout, ObjectSetting, SettingsTab,
};
use llamatron_core::editing::format::{Format, Zone};
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::one_of::WordListKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting_declaration::{SettingDeclaration, SettingId};
use llamatron_core::editing::settings::Settings;
use llamatron_math::constants::units::UNCHANGED_PERCENT;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, labels, marks, messages};

use super::Scene;
use crate::file::constants::file_format::{
    RampWayWords, SceneWords, TrackWords, VelocityWords, SECTION_KINDS,
};
use crate::kinds::checked::CheckedKind;
use crate::kinds::exact::ExactKind;
use crate::objects::choices::ramp::RampSettings;
use crate::objects::choices::shape::ShapeSettings;
use crate::objects::groove_choice::GrooveChoice;
use crate::objects::row_choices::{groove_choices, scale_choices};
use crate::objects::setlist::Setlist;
use crate::objects::song::{self, Song};
use crate::schema::tables::defaults::DEFAULT_REPEAT;
use crate::schema::tables::limits::{
    MAX_ARTICULATE, MAX_PERCENT, MAX_RAMP_BARS, MAX_SCENE_REPEAT, MAX_TEMPO_PERCENT,
    MAX_VELOCITY_PERCENT, MIN_ARTICULATE, MIN_RAMP_BARS, MIN_SCENE_REPEAT, MIN_TEMPO_PERCENT,
    MIN_VELOCITY_PERCENT,
};
use crate::schema::tables::settings::Check;

/// Where a scene stands: its set and its song.
pub struct SceneContext<'a> {
    pub set: &'a Setlist,
    pub song: &'a Song,
}

const TEMPO_PERCENT: ExactKind = ExactKind::between(MIN_TEMPO_PERCENT, MAX_TEMPO_PERCENT);
const RAMP_BARS: WholeKind = WholeKind::between(MIN_RAMP_BARS, MAX_RAMP_BARS);
const VELOCITY_PERCENT: WholeKind = WholeKind::between(MIN_VELOCITY_PERCENT, MAX_VELOCITY_PERCENT);
const PERCENT_SHOWN: Format = Format::filled(marks::MSG_PERCENT_SHOWN, fill::PERCENT);
/// A ramp of one bar is said in the singular.
static BARS_ZONES: [Zone; 2] = [
    Zone::from(MIN_RAMP_BARS, marks::MSG_RAMP_ONE_BAR_SHOWN),
    Zone::from(MIN_RAMP_BARS + 1, marks::MSG_RAMP_BARS_SHOWN),
];

pub static NAME: SettingDeclaration<TypedTextKind> =
    SettingDeclaration::optional(SceneWords::NAME, labels::MSG_NAME_LABEL, TypedTextKind)
        .refused_with(errors::ERR_SCENE_NAME_NOT_TEXT);
pub static SECTION: SettingDeclaration<WordListKind> = SettingDeclaration::optional(
    SceneWords::SECTION,
    labels::MSG_SCENE_SECTION_LABEL,
    WordListKind::as_written(SECTION_KINDS),
)
.refused_with(errors::ERR_BAD_SECTION);
pub static REPEAT: SettingDeclaration<WholeKind> = SettingDeclaration::new(
    SceneWords::REPEAT,
    labels::MSG_REPEAT_LABEL,
    WholeKind::between(MIN_SCENE_REPEAT, MAX_SCENE_REPEAT),
)
.defaulting_to(DEFAULT_REPEAT)
.refused_with(errors::ERR_BAD_REPEAT);
pub static LAUNCH_TOGETHER: SettingDeclaration<FlagKind> = SettingDeclaration::new(
    SceneWords::LAUNCH_TOGETHER,
    labels::MSG_LAUNCH_TOGETHER_LABEL,
    FlagKind,
)
.defaulting_to(true)
.refused_with(errors::ERR_LAUNCH_TOGETHER_NOT_TRUE_OR_FALSE);
pub static SCALE: SettingDeclaration<CheckedKind<String>> = SettingDeclaration::optional(
    SceneWords::SCALE,
    labels::MSG_SCALE_LABEL,
    CheckedKind::by(Check::SceneScaleName),
)
.drawn(ControlKind::Picked);
pub static GROOVE: SettingDeclaration<CheckedKind<GrooveChoice>> = SettingDeclaration::optional(
    SceneWords::GROOVE,
    labels::MSG_GROOVE_LABEL,
    CheckedKind::by(Check::GrooveChoice),
)
.drawn(ControlKind::Chosen);
pub static TEMPO: SettingDeclaration<ExactKind> =
    SettingDeclaration::optional(SceneWords::TEMPO, labels::MSG_TEMPO_LABEL, TEMPO_PERCENT)
        .refused_with(errors::ERR_BAD_TEMPO_PERCENT);
pub static TEMPO_IN: RampSettings<ExactKind> = RampSettings {
    start: tempo(SceneWords::TEMPO_IN_START, labels::MSG_TEMPO_IN_START_LABEL),
    end: tempo(SceneWords::TEMPO_IN_END, labels::MSG_TEMPO_IN_END_LABEL),
    over: bars(SceneWords::TEMPO_IN_OVER, labels::MSG_TEMPO_IN_OVER_LABEL),
};
pub static TEMPO_OUT: RampSettings<ExactKind> = RampSettings {
    start: tempo(SceneWords::TEMPO_OUT_START, labels::MSG_TEMPO_OUT_START_LABEL),
    end: tempo(SceneWords::TEMPO_OUT_END, labels::MSG_TEMPO_OUT_END_LABEL),
    over: bars(SceneWords::TEMPO_OUT_OVER, labels::MSG_TEMPO_OUT_OVER_LABEL),
};
pub static RESET_DRAWS: SettingDeclaration<CheckedKind<Vec<String>>> = SettingDeclaration::optional(
    SceneWords::RESET_DRAWS,
    labels::MSG_RESET_DRAWS_TAB,
    CheckedKind::by(Check::ResetDraws),
);
pub static CHAINS: SettingDeclaration<CheckedKind<Vec<String>>> = SettingDeclaration::optional(
    SceneWords::CHAINS,
    labels::MSG_GENERATORS_FIELD_LABEL,
    CheckedKind::by(Check::ChainNames),
);
pub static VELOCITY: SettingDeclaration<WholeKind> = SettingDeclaration::optional(
    TrackWords::VELOCITY,
    labels::MSG_VELOCITY_PERCENT_LABEL,
    VELOCITY_PERCENT,
)
.resting(UNCHANGED_PERCENT)
.shown_as(PERCENT_SHOWN);
pub static VELOCITY_IN: RampSettings<WholeKind> = RampSettings {
    start: velocity(VelocityWords::IN_START, labels::MSG_VELOCITY_IN_START_LABEL)
        .short(labels::MSG_START_RAMP_PART),
    end: velocity(VelocityWords::IN_END, labels::MSG_VELOCITY_IN_END_LABEL)
        .short(labels::MSG_END_RAMP_PART),
    over: bars(VelocityWords::IN_OVER, labels::MSG_VELOCITY_IN_OVER_LABEL),
};
pub static VELOCITY_OUT: RampSettings<WholeKind> = RampSettings {
    start: velocity(VelocityWords::OUT_START, labels::MSG_VELOCITY_OUT_START_LABEL)
        .short(labels::MSG_START_RAMP_PART),
    end: velocity(VelocityWords::OUT_END, labels::MSG_VELOCITY_OUT_END_LABEL)
        .short(labels::MSG_END_RAMP_PART),
    over: bars(VelocityWords::OUT_OVER, labels::MSG_VELOCITY_OUT_OVER_LABEL),
};
pub static DENSITY: ShapeSettings = ShapeSettings::of(
    [
        (SceneWords::DENSITY_START, labels::MSG_DENSITY_START_LABEL),
        (SceneWords::DENSITY_END, labels::MSG_DENSITY_END_LABEL),
        (SceneWords::DENSITY_OVER, labels::MSG_DENSITY_OVER_LABEL),
        (SceneWords::DENSITY_THEN, labels::MSG_DENSITY_THEN_LABEL),
    ],
    WholeKind::between(0, MAX_PERCENT),
);
pub static ARTICULATE: ShapeSettings = ShapeSettings::of(
    [
        (SceneWords::ARTICULATE_START, labels::MSG_ARTICULATE_START_LABEL),
        (SceneWords::ARTICULATE_END, labels::MSG_ARTICULATE_END_LABEL),
        (SceneWords::ARTICULATE_OVER, labels::MSG_ARTICULATE_OVER_LABEL),
        (SceneWords::ARTICULATE_THEN, labels::MSG_ARTICULATE_THEN_LABEL),
    ],
    WholeKind::between(MIN_ARTICULATE, MAX_ARTICULATE),
);

/// A part of a tempo ramp, as a percentage of the song's tempo.
const fn tempo(name: &'static str, label: &'static str) -> SettingDeclaration<ExactKind> {
    SettingDeclaration::optional(name, label, TEMPO_PERCENT)
        .refused_with(errors::ERR_BAD_TEMPO_PERCENT)
}

/// The bars a ramp takes.
const fn bars(name: &'static str, label: &'static str) -> SettingDeclaration<WholeKind> {
    SettingDeclaration::optional(name, label, RAMP_BARS)
        .refused_with(errors::ERR_BAD_RAMP_BARS)
        .short(labels::MSG_OVER_RAMP_PART)
        .shown_as(Format::zoned(&BARS_ZONES, fill::BARS))
}

/// A part of a velocity ramp, as a percentage of the scene's loudness, unchanged while it is left out.
const fn velocity(name: &'static str, label: &'static str) -> SettingDeclaration<WholeKind> {
    SettingDeclaration::optional(name, label, VELOCITY_PERCENT)
        .resting(UNCHANGED_PERCENT)
        .shown_as(PERCENT_SHOWN)
}

/// The loudness tab a scene and a clip share: the loudness above the ramps in and out.
pub fn velocity_tab() -> SettingsTab {
    let ramp = |heading: &'static str, ramp: &RampSettings<WholeKind>| (Some(heading), ramp.ids());
    SettingsTab {
        label: labels::MSG_VELOCITY_TAB,
        top: vec![VELOCITY.id()],
        columns: vec![
            ramp(labels::MSG_RAMP_IN_HEADING, &VELOCITY_IN),
            ramp(labels::MSG_RAMP_OUT_HEADING, &VELOCITY_OUT),
        ],
    }
}

impl HasSettings for Scene {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl<'a> HasLayout<SceneContext<'a>> for Scene {
    /// A scene of these settings and no clips, as a scene's settings alone are worked out on.
    fn of(settings: Settings) -> Scene {
        Scene { settings, clip_slots: None }
    }

    /// The scene's settings in the file's order, and its page's Settings tab.
    fn layout() -> ObjectLayout<Scene, SceneContext<'a>> {
        let mut entries = vec![
            ObjectSetting::of(&NAME).named_apart_from(other_scene_names),
            ObjectSetting::of(&SECTION),
            ObjectSetting::of(&REPEAT),
        ];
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
        ObjectLayout::filed(entries)
            .tab(
                labels::MSG_SETTINGS_TAB,
                vec![(Some(labels::MSG_PLAYING_HEADING), playing.to_vec())],
            )
            .with_tab(velocity_tab())
    }
}

/// The key of one part of the scene's tempo ramp in or out, by the file's way and part.
pub fn tempo_ramp_key(way: &str, part: &str) -> Option<SettingId> {
    match way {
        RampWayWords::IN => TEMPO_IN.id_of(part),
        RampWayWords::OUT => TEMPO_OUT.id_of(part),
        _ => None,
    }
}

/// The names of the song's other scenes, which a scene's name may not take.
fn other_scene_names(scene: &Scene, around: &SceneContext<'_>) -> Vec<String> {
    let own = scene.own(&NAME);
    let names = around.song.scenes().iter().filter_map(|other| other.own(&NAME));
    names.filter(|name| Some(name) != own.as_ref()).collect()
}

fn scales(_scene: &Scene, around: &SceneContext<'_>) -> Vec<ShownChoice> {
    scale_choices(around.set)
}

fn grooves(_scene: &Scene, around: &SceneContext<'_>) -> Vec<ShownChoice> {
    groove_choices(around.set)
}

/// The song's scale, else no scale.
fn song_scale(_scene: &Scene, around: &SceneContext<'_>) -> PlainValue {
    let scale = around.song.own(&song::SCALE);
    PlainValue::Text(scale.unwrap_or_else(|| messages::MSG_NO_SCALE.to_string()))
}
