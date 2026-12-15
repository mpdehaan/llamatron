// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The scene's settings, each declared once as a key, and where they stand: in the file's order, and on the scene
//! page's Settings tab, with the choices the set offers and the scale the song gives where the scene leaves it out. A
//! clip holds the scene's loudness, shapes, generators and draws started again under the same words, through these.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{
    HasLayout, HasSettings, ObjectLayout, ObjectSetting, SettingsTab,
};
use llamatron_core::editing::format::{Format, ReadoutKind, Zone};
use llamatron_core::editing::inherited::InheritedFrom;
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::picker::ResetChoice;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::constants::units::{PERCENT, UNCHANGED_PERCENT};
use llamatron_math::rational::Rational;
use llamatron_strings::shown::listed;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, labels, marks, messages, named, TemplateValue};

use super::Scene;
use crate::constants::problem_keys;
use crate::file::constants::file_format::{
    SceneWords, SetSectionWords, StatementPart, TrackWords, VelocityWords, DRAW_NAMES,
    PLACED_SHAPES,
};
use crate::kinds::checked::CheckedKind;
use crate::kinds::exact::ExactKind;
use crate::objects::choices::ramp::RampSettings;
use crate::objects::choices::scene_section::SceneSection;
use crate::objects::choices::shape::{Shape, ShapeSettings};
use crate::objects::generators::registry::listed_generators;
use crate::objects::generators::shapes::{shape_entries, shape_settings};
use crate::objects::groove::choice::GrooveChoice;
use crate::objects::naming::{name_refusal, MAX_NAME_LENGTH};
use crate::objects::row_choices::{groove_or_off_choices, scale_choices};
use crate::objects::setlist::Setlist;
use crate::objects::song::{self, Song};
use crate::schema::validation::{
    check_generator_names, check_groove_choice, names_in, refused_unless, Blank, KnownNames, Lookup,
};
use crate::values::note::{MAX_VELOCITY_PERCENT, MIN_VELOCITY_PERCENT};

/// How many times a scene plays where it names no repeat.
pub const DEFAULT_REPEAT: i64 = 1;
/// The fewest times a scene plays in a row.
const MIN_SCENE_REPEAT: i64 = 1;
/// The most times a scene plays in a row.
const MAX_SCENE_REPEAT: i64 = 999;
/// The fewest bars a ramp takes.
const MIN_RAMP_BARS: i64 = 1;
/// The most bars a ramp takes.
const MAX_RAMP_BARS: i64 = 9999;
/// The least a scene scales the song's tempo to, as a percent.
pub const MIN_TEMPO_PERCENT: i64 = 10;
/// The most a scene scales the song's tempo to, as a percent.
pub const MAX_TEMPO_PERCENT: i64 = 400;
/// The shortest a shape makes a note, as a percent of its length.
const MIN_ARTICULATE: i64 = 10;
/// The longest a shape makes a note, as a percent of its length.
const MAX_ARTICULATE: i64 = 200;

/// Where a scene stands: its set and its song.
pub struct SceneContext<'a> {
    pub set: &'a Setlist,
    pub song: &'a Song,
}

const TEMPO_PERCENT: ExactKind = ExactKind::between(MIN_TEMPO_PERCENT, MAX_TEMPO_PERCENT);
const RAMP_BARS: WholeKind = WholeKind::between(MIN_RAMP_BARS, MAX_RAMP_BARS);
const VELOCITY_PERCENT: WholeKind = WholeKind::between(MIN_VELOCITY_PERCENT, MAX_VELOCITY_PERCENT);
const PERCENT_SHOWN: Format = Format::filled(marks::MSG_PERCENT_SHOWN, fill::PERCENT);
const TEMPO_SHOWN: Format = Format::filled(marks::MSG_TEMPO_PERCENT_SHOWN, fill::PERCENT)
    .measured(fill::TEMPO, ReadoutKind::Exact);
/// A ramp of one bar is said in the singular.
static BARS_ZONES: [Zone; 2] = [
    Zone::from(MIN_RAMP_BARS, marks::MSG_RAMP_ONE_BAR_SHOWN),
    Zone::from(MIN_RAMP_BARS + 1, marks::MSG_RAMP_BARS_SHOWN),
];

pub static NAME: Setting<TypedTextKind> =
    Setting::optional(SceneWords::NAME, labels::MSG_NAME_LABEL, TypedTextKind)
        .error_text(errors::ERR_SCENE_NAME_NOT_TEXT);
pub static SECTION: Setting<ChoiceKind<SceneSection>> = Setting::optional(
    SceneWords::SECTION,
    labels::MSG_SCENE_SECTION_LABEL,
    ChoiceKind::as_written(),
)
.error_text(errors::ERR_BAD_SECTION);
pub static REPEAT: Setting<WholeKind> = Setting::new(
    SceneWords::REPEAT,
    labels::MSG_REPEAT_LABEL,
    WholeKind::between(MIN_SCENE_REPEAT, MAX_SCENE_REPEAT),
)
.defaulting_to(DEFAULT_REPEAT)
.error_text(errors::ERR_BAD_REPEAT);
pub static LAUNCH_TOGETHER: Setting<FlagKind> =
    Setting::new(SceneWords::LAUNCH_TOGETHER, labels::MSG_LAUNCH_TOGETHER_LABEL, FlagKind)
        .defaulting_to(true)
        .error_text(errors::ERR_LAUNCH_TOGETHER_NOT_TRUE_OR_FALSE);
pub static SCALE: Setting<CheckedKind<String>> =
    Setting::optional(SceneWords::SCALE, labels::MSG_SCALE_LABEL, CheckedKind::by(check_scale))
        .drawn(ControlKind::Picked);

/// A scene's scale: blank, or a scale the song has.
fn check_scale(value: &Data, names: Option<&dyn KnownNames>) -> Result<(), NearestValueError> {
    let lookup = Lookup {
        blank: Blank::Allowed,
        has: |song, name| song.has_scale(name),
        refusal: errors::ERR_SCENE_NO_SUCH_SCALE,
        fill: fill::SCALE,
    };
    lookup.check(value, names)
}
pub static GROOVE: Setting<CheckedKind<GrooveChoice>> = Setting::optional(
    SceneWords::GROOVE,
    labels::MSG_GROOVE_LABEL,
    CheckedKind::by(check_groove_choice),
)
.drawn(ControlKind::Chosen);
pub static TEMPO: Setting<ExactKind> = tempo(SceneWords::TEMPO, labels::MSG_TEMPO_LABEL);
pub static TEMPO_IN: RampSettings<ExactKind> = RampSettings {
    start: tempo(SceneWords::TEMPO_IN_START, labels::MSG_TEMPO_IN_START_LABEL)
        .short(labels::MSG_START_RAMP_PART),
    end: tempo(SceneWords::TEMPO_IN_END, labels::MSG_TEMPO_IN_END_LABEL)
        .short(labels::MSG_END_RAMP_PART),
    over: bars(SceneWords::TEMPO_IN_OVER, labels::MSG_TEMPO_IN_OVER_LABEL),
};
pub static TEMPO_OUT: RampSettings<ExactKind> = RampSettings {
    start: tempo(SceneWords::TEMPO_OUT_START, labels::MSG_TEMPO_OUT_START_LABEL)
        .short(labels::MSG_START_RAMP_PART),
    end: tempo(SceneWords::TEMPO_OUT_END, labels::MSG_TEMPO_OUT_END_LABEL)
        .short(labels::MSG_END_RAMP_PART),
    over: bars(SceneWords::TEMPO_OUT_OVER, labels::MSG_TEMPO_OUT_OVER_LABEL),
};
pub static RESET_DRAWS: Setting<CheckedKind<Vec<String>>> = Setting::optional(
    SceneWords::RESET_DRAWS,
    labels::MSG_RESET_DRAWS_TAB,
    CheckedKind::by(check_reset_draws),
)
.drawn(ControlKind::MultiPicker);

/// The draws a scene resets: names of draws.
fn check_reset_draws(
    value: &Data,
    _names: Option<&dyn KnownNames>,
) -> Result<(), NearestValueError> {
    let fits =
        names_in(value).is_some_and(|names| names.iter().all(|name| DRAW_NAMES.contains(name)));
    refused_unless(fits, errors::ERR_BAD_RESET_DRAWS, || {
        vec![
            (problem_keys::NAMES, listed(DRAW_NAMES).into()),
            (StatementPart::VALUE, TemplateValue::from(value)),
        ]
    })
}
pub static GENERATORS: Setting<CheckedKind<Vec<String>>> = Setting::optional(
    SceneWords::CHAINS,
    labels::MSG_GENERATORS_FIELD_LABEL,
    CheckedKind::by(check_generator_names),
)
.drawn(ControlKind::OwnEditor);
pub static VELOCITY: Setting<WholeKind> =
    Setting::optional(TrackWords::VELOCITY, labels::MSG_VELOCITY_PERCENT_LABEL, VELOCITY_PERCENT)
        .with_unset_value(UNCHANGED_PERCENT)
        .formatted_as(PERCENT_SHOWN);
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
    WholeKind::between(0, PERCENT),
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

/// A tempo as a percentage, the scene's of its song's and a ramp's of the scene's, unchanged while it is left out and
/// shown with the tempo it comes to.
const fn tempo(name: &'static str, label: &'static str) -> Setting<ExactKind> {
    Setting::optional(name, label, TEMPO_PERCENT)
        .error_text(errors::ERR_BAD_TEMPO_PERCENT)
        .with_unset_value(UNCHANGED_PERCENT)
        .formatted_as(TEMPO_SHOWN)
}

/// The bars a ramp takes.
const fn bars(name: &'static str, label: &'static str) -> Setting<WholeKind> {
    Setting::optional(name, label, RAMP_BARS)
        .error_text(errors::ERR_BAD_RAMP_BARS)
        .short(labels::MSG_OVER_RAMP_PART)
        .formatted_as(Format::zoned(&BARS_ZONES, fill::BARS))
}

/// A part of a velocity ramp, as a percentage of the scene's loudness, unchanged while it is left out.
const fn velocity(name: &'static str, label: &'static str) -> Setting<WholeKind> {
    Setting::optional(name, label, VELOCITY_PERCENT)
        .with_unset_value(UNCHANGED_PERCENT)
        .formatted_as(PERCENT_SHOWN)
}

/// The loudness tab a scene and a clip share: the loudness above the ramps in and out.
pub fn velocity_tab() -> SettingsTab {
    ramps_tab(labels::MSG_VELOCITY_TAB, vec![VELOCITY.id()], [&VELOCITY_IN, &VELOCITY_OUT])
}

/// The tab of the draws a scene and a clip start again.
pub fn reset_draws_tab() -> SettingsTab {
    SettingsTab {
        label: labels::MSG_RESET_DRAWS_TAB,
        top: Vec::new(),
        columns: vec![(None, vec![RESET_DRAWS.id()])],
    }
}

/// The tab of the generators a scene, a clip or a track lists beside those built into it; a track's list shares the
/// scene's word.
pub fn generators_tab() -> SettingsTab {
    SettingsTab {
        label: labels::MSG_USER_TAB,
        top: Vec::new(),
        columns: vec![(None, vec![GENERATORS.id()])],
    }
}

/// The draws a scene or a clip may start again, each under its switch's label.
pub(crate) fn resettable_draws<O, C>(_: &O, _: &C) -> Vec<LabeledChoice> {
    let choice = |name: &&str| {
        LabeledChoice::word(name, named(labels::MSG_RESET_LABEL, &[(fill::NAME, (*name).into())]))
    };
    DRAW_NAMES.iter().map(choice).collect()
}

/// The draws of a song that hold no values, which there is nothing to start again of.
pub(crate) fn draws_without_values(song: &Song) -> Vec<PlainValue> {
    let empty = DRAW_NAMES.iter().filter(|name| !has_values(song, name));
    empty.map(|name| PlainValue::Text(name.to_string())).collect()
}

/// What the draws a scene or a clip starts again show where no draw of the song holds values.
pub(crate) fn no_draws(song: &Song) -> Option<String> {
    let none = DRAW_NAMES.iter().all(|name| !has_values(song, name));
    none.then(|| labels::MSG_NO_DRAWS_CONFIGURED.to_string())
}

/// Whether the song's draw of a name holds values.
fn has_values(song: &Song, name: &str) -> bool {
    song.draws().iter().any(|(found, draw)| found == name && draw.has_filled_slot())
}

/// The shapes tab a scene and a clip share: a column of each shape they place, under its name.
pub fn shapes_tab() -> SettingsTab {
    let column = |word: &&str| {
        Some((Some(Shape::from_word(word)?.shown_name()), shape_settings(word)?.ids()))
    };
    SettingsTab {
        label: labels::MSG_SHAPES_TAB,
        top: Vec::new(),
        columns: PLACED_SHAPES.iter().filter_map(column).collect(),
    }
}

/// A tab of a ramp in and a ramp out, each a column under its heading, below the keys above them.
fn ramps_tab<K: ValueKind>(
    label: &'static str,
    top: Vec<SettingId>,
    [ramp_in, ramp_out]: [&RampSettings<K>; RAMPS_IN_A_TAB],
) -> SettingsTab {
    SettingsTab {
        label,
        top,
        columns: vec![
            (Some(labels::MSG_RAMP_IN_HEADING), ramp_in.ids()),
            (Some(labels::MSG_RAMP_OUT_HEADING), ramp_out.ids()),
        ],
    }
}

/// A tab's ramps: the ramp in and the ramp out.
const RAMPS_IN_A_TAB: usize = 2;
/// The tempo ramps in and out, by their place.
const TEMPO_RAMPS: [&RampSettings<ExactKind>; RAMPS_IN_A_TAB] = [&TEMPO_IN, &TEMPO_OUT];
const RAMP_IN: usize = 0;
const RAMP_OUT: usize = 1;

/// The entries of a tempo ramp of the scene, each end measured by the tempo it comes to.
fn tempo_ramp<'a, const RAMP: usize>() -> Vec<ObjectSetting<Scene, SceneContext<'a>>> {
    let ramp = TEMPO_RAMPS[RAMP];
    vec![
        ObjectSetting::of(&ramp.start).measured(|scene, around| {
            percent_tempo(played_tempo(scene, around), scene.own(&TEMPO_RAMPS[RAMP].start))
        }),
        ObjectSetting::of(&ramp.end).measured(|scene, around| {
            percent_tempo(played_tempo(scene, around), scene.own(&TEMPO_RAMPS[RAMP].end))
        }),
        ObjectSetting::of(&ramp.over),
    ]
}

/// The tempo the scene plays at: its song's at the scene's own percent of it.
fn played_tempo(scene: &Scene, around: &SceneContext<'_>) -> Rational {
    let song = around.song.get(&song::TEMPO);
    scene.own(&TEMPO).map_or(song, |percent| song.percent_of(percent))
}

/// The tempo a percent of a tempo comes to, as a page measures it: the tempo itself where the percent is left out.
fn percent_tempo(tempo: Rational, percent: Option<Rational>) -> f64 {
    percent.map_or(tempo, |percent| tempo.percent_of(percent)).to_float()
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
            ObjectSetting::of(&NAME)
                .named_apart_from(other_scene_names)
                .refusing(name_refused)
                .titled(messages::MSG_RENAME_SCENE_PROMPT.to_string()),
            ObjectSetting::of(&SECTION).none_labeled(marks::MSG_NONE_SHOWN),
            ObjectSetting::of(&REPEAT),
        ];
        entries.push(
            ObjectSetting::of(&SCALE)
                .offering(scales)
                .naming(SetSectionWords::SCALES)
                .inherited_from(InheritedFrom::Song, song_scale)
                .titled(messages::MSG_SCENE_SCALE_TITLE.to_string())
                .resetting(ResetChoice::labeled(labels::MSG_SONG_OPTION)),
        );
        entries.push(
            ObjectSetting::of(&TEMPO)
                .measured(|scene, around| played_tempo(scene, around).to_float()),
        );
        entries.extend(tempo_ramp::<RAMP_IN>());
        entries.extend(tempo_ramp::<RAMP_OUT>());
        entries.push(
            ObjectSetting::of(&RESET_DRAWS)
                .offering(resettable_draws)
                .unavailable(|_, around: &SceneContext<'_>| draws_without_values(around.song))
                .unset_label(|_, around: &SceneContext<'_>| no_draws(around.song)),
        );
        entries.push(
            ObjectSetting::of(&GROOVE)
                .offering(grooves)
                .naming(SetSectionWords::GROOVES)
                .inherited_from(InheritedFrom::Song, song_groove)
                .titled(messages::MSG_SCENE_GROOVE_TITLE.to_string())
                .resetting(ResetChoice::labeled(labels::MSG_SONG_OPTION)),
        );
        entries.push(ObjectSetting::of(&LAUNCH_TOGETHER));
        entries.push(ObjectSetting::of(&GENERATORS).shown_by(generators_shown));
        entries.push(ObjectSetting::of(&VELOCITY));
        entries.extend(VELOCITY_IN.entries());
        entries.extend(VELOCITY_OUT.entries());
        entries.extend(shape_entries::<_, _, { Shape::Density as usize }>());
        entries.extend(shape_entries::<_, _, { Shape::Articulate as usize }>());
        let playing =
            [SECTION.id(), REPEAT.id(), LAUNCH_TOGETHER.id(), SCALE.id(), GROOVE.id(), TEMPO.id()];
        ObjectLayout::filed(entries)
            .tab(
                labels::MSG_SETTINGS_TAB,
                vec![(Some(labels::MSG_PLAYING_HEADING), playing.to_vec())],
            )
            .with_tab(velocity_tab())
            .with_tab(ramps_tab(labels::MSG_TEMPO_RAMPS_TAB, Vec::new(), TEMPO_RAMPS))
            .with_tab(shapes_tab())
            .with_tab(reset_draws_tab())
    }
}

/// The names of the song's other scenes, which a scene's name may not take.
fn other_scene_names(scene: &Scene, around: &SceneContext<'_>) -> Vec<String> {
    let own = scene.own(&NAME);
    let names = around.song.scenes().iter().filter_map(|other| other.own(&NAME));
    names.filter(|name| Some(name) != own.as_ref()).collect()
}

/// Why a scene may not take a name typed: it is empty, too long or another scene's; none for a name it may take, or for
/// the name left out.
fn name_refused(scene: &Scene, around: &SceneContext<'_>, name: &PlainValue) -> Option<Refused> {
    let typed = name.choice_text()?;
    let most = usize::try_from(MAX_NAME_LENGTH).unwrap_or_default();
    name_refusal(&typed, most, &other_scene_names(scene, around)).map(Refused::said)
}

fn scales(_scene: &Scene, around: &SceneContext<'_>) -> Vec<LabeledChoice> {
    scale_choices(around.set)
}

fn grooves(_scene: &Scene, around: &SceneContext<'_>) -> Vec<LabeledChoice> {
    groove_or_off_choices(around.set)
}

/// The song's groove, which a scene plays where it chooses none.
fn song_groove(_scene: &Scene, around: &SceneContext<'_>) -> PlainValue {
    PlainValue::Text(around.song.get(&song::GROOVE))
}

/// The song's scale, else no scale.
fn song_scale(_scene: &Scene, around: &SceneContext<'_>) -> PlainValue {
    let scale = around.song.own(&song::SCALE);
    PlainValue::Text(scale.unwrap_or_else(|| messages::MSG_NO_SCALE.to_string()))
}

/// The generators it lists, each by its kind and name, else none.
fn generators_shown(scene: &Scene, around: &SceneContext<'_>) -> String {
    listed_generators(around.set, &scene.get(&GENERATORS))
}
