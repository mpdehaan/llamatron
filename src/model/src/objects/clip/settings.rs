// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The clip's settings, each declared once, and where they stand: in the file's order, with the choices the set and the
//! song offer, and the name, direction, follow action and scale a clip takes from above where it leaves them out. A
//! clip's loudness, its shapes, its generators and the draws it starts again are the scene's settings, written under the
//! same words.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{
    HasLayout, HasSettings, ObjectLayout, ObjectSetting, SettingsTab,
};
use llamatron_core::editing::inherited::InheritedFrom;
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::picker::{EmptyPicker, ResetChoice};
use llamatron_core::editing::plain::{AsPlain, PlainValue};
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, labels, legends, marks, messages, named, TemplateValue};

use super::ClipSlot;
use crate::constants::tabs;
use crate::file::constants::file_format::{ClipSlotWords, FileLayout, SetSectionWords};
use crate::kinds::checked::{CheckedDataKind, CheckedKind};
use crate::objects::choices::follow_action::{FollowAction, FOLLOW_ACTION_NAMES};
use crate::objects::choices::morph_style::MorphStyle;
use crate::objects::choices::pattern_order::{PatternOrder, PATTERN_ORDER_NAMES};
use crate::objects::choices::ramp::RampSettings;
use crate::objects::choices::shape::Shape;
use crate::objects::choices::step_direction::{StepDirection, STEP_DIRECTION_NAMES};
use crate::objects::generators::registry::listed_generators;
use crate::objects::generators::shapes::shape_entries;
use crate::objects::ids::TrackId;
use crate::objects::naming::rename_prompt;
use crate::objects::pattern::DIRECTION as PATTERN_DIRECTION;
use crate::objects::row_choices::{plain_choices, scale_choices};
use crate::objects::scene::{self, draws_without_values, no_draws, resettable_draws};
pub use crate::objects::scene::{
    ARTICULATE, DENSITY, GENERATORS, RESET_DRAWS, VELOCITY, VELOCITY_IN, VELOCITY_OUT,
};
use crate::objects::setlist::{self, Setlist};
use crate::objects::song::Song;
use crate::objects::track_type::TrackType;
use crate::schema::validation::{
    as_value_of, check_settings_map, check_track_id, refused, refused_unless, Blank, KnownNames,
    Lookup,
};

/// How many times a clip plays where it names no repeat.
pub const DEFAULT_REPEAT: i64 = 1;
/// The most times a clip plays in a row.
pub const MAX_CLIP_REPEAT: i64 = 9999;

/// Where a clip stands: its set, its song, its scene's place in the song and its track.
pub struct ClipContext<'a> {
    pub set: &'a Setlist,
    pub song: &'a Song,
    pub scene: usize,
    pub track: TrackId,
}

/// Its own name; its first pattern's where it is left out.
pub static NAME: Setting<CheckedKind<String>> =
    Setting::optional(ClipSlotWords::NAME, labels::MSG_NAME_LABEL, CheckedKind::by(check_name));
/// The patterns it plays, in order, all of one kind; never none.
pub static PATTERNS: Setting<CheckedKind<Vec<String>>> = Setting::optional(
    ClipSlotWords::PATTERNS,
    labels::MSG_PATTERNS_LABEL,
    CheckedKind::by(check_patterns),
);
pub static LOOP: Setting<FlagKind> =
    Setting::new(ClipSlotWords::LOOP, labels::MSG_LOOP_LABEL, FlagKind)
        .defaulting_to(false)
        .error_text(errors::ERR_LOOP_NOT_TRUE_OR_FALSE);
/// The order it plays its patterns in; forward where it is left out.
pub static PATTERN_ORDER: Setting<ChoiceKind<PatternOrder>> = Setting::new(
    ClipSlotWords::PATTERN_ORDER,
    labels::MSG_PATTERN_ORDER_LABEL,
    ChoiceKind::named(PATTERN_ORDER_NAMES),
)
.defaulting_to(PatternOrder::Forward)
.error_text(errors::ERR_BAD_PATTERN_ORDER);
pub static REPEAT: Setting<WholeKind> = Setting::new(
    ClipSlotWords::REPEAT,
    labels::MSG_REPEAT_LABEL,
    WholeKind::between(1, MAX_CLIP_REPEAT),
)
.defaulting_to(DEFAULT_REPEAT)
.error_text(errors::ERR_BAD_REPEAT);
/// The order its patterns play their steps in; each pattern's own where it is left out.
pub static DIRECTION: Setting<ChoiceKind<StepDirection>> = Setting::optional(
    ClipSlotWords::DIRECTION,
    labels::MSG_DIRECTION_LABEL,
    ChoiceKind::named(STEP_DIRECTION_NAMES),
)
.error_text(errors::ERR_BAD_DIRECTION);
/// The pattern it morphs into across its repeats; none where it does not morph.
pub static MORPH_TO: Setting<CheckedKind<String>> = Setting::optional(
    ClipSlotWords::MORPH_TO,
    labels::MSG_MORPH_TO_LABEL,
    CheckedKind::by(check_morph_to),
)
.drawn(ControlKind::Chosen);
/// Where its morph sweeps in from; from the left where it is left out, and set only while it morphs.
pub static MORPH_STYLE: Setting<ChoiceKind<MorphStyle>> = Setting::new(
    ClipSlotWords::MORPH_STYLE,
    labels::MSG_MORPH_DIRECTION_LABEL,
    ChoiceKind::as_written(),
)
.error_text(errors::ERR_BAD_MORPH_STYLE);
/// The track whose last note its Grab steps play; none of its own.
pub static GRAB_TRACK: Setting<CheckedKind<TrackId>> = Setting::optional(
    ClipSlotWords::GRAB_TRACK,
    labels::MSG_GRAB_TRACK_LABEL,
    CheckedKind::by(check_grab_track),
)
.drawn(ControlKind::Chosen);
/// What it does when it ends; the set's where it is left out.
pub static FOLLOW_ACTION: Setting<ChoiceKind<FollowAction>> = Setting::optional(
    ClipSlotWords::FOLLOW_ACTION,
    labels::MSG_FOLLOW_ACTION_LABEL,
    ChoiceKind::named(FOLLOW_ACTION_NAMES),
)
.error_text(errors::ERR_BAD_FOLLOW_ACTION);
/// The scale it plays in; its scene's, else its song's, where it is left out.
pub static SCALE: Setting<CheckedKind<String>> =
    Setting::optional(ClipSlotWords::SCALE, labels::MSG_SCALE_LABEL, CheckedKind::by(check_scale))
        .drawn(ControlKind::Chosen);
/// The settings of the generators built into it, by kind, kept as their data.
pub static BUILT_IN: Setting<CheckedDataKind> = Setting::optional(
    ClipSlotWords::BUILT_IN,
    labels::MSG_BUILT_INS_LABEL,
    CheckedDataKind::by(check_settings_map),
);

impl HasSettings for ClipSlot {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

/// The first choice of a clip's Name, which gives the clip back its pattern's name: no word of its own.
const PATTERNS_NAME: &str = "";
/// The first choice of a clip's Direction, which gives the clip back its pattern's direction.
const PATTERNS_DIRECTION: ResetChoice = ResetChoice {
    label: labels::MSG_PATTERN_DIRECTION_OPTION,
    description: legends::MSG_PATTERN_DIRECTION_WHAT,
};
/// The first choice of a clip's Morph and Grab track, which takes the clip's away.
const TO_NONE: ResetChoice = ResetChoice::labeled(marks::MSG_NONE_SHOWN);
const NO_OTHER_PATTERNS: EmptyPicker = EmptyPicker {
    title: errors::ERR_NO_OTHER_PATTERNS_TITLE,
    line: errors::ERR_ADD_ANOTHER_PATTERN,
};
const NO_OTHER_TRACKS: EmptyPicker =
    EmptyPicker { title: errors::ERR_NO_OTHER_TRACKS_TITLE, line: errors::ERR_ADD_ANOTHER_TRACK };

impl<'a> HasLayout<ClipContext<'a>> for ClipSlot {
    fn of(settings: Settings) -> ClipSlot {
        ClipSlot { settings }
    }

    /// The clip's settings in the file's order, and its page's tabs, its name at the top of the first, which its page
    /// shows in place of a name above its tabs.
    fn layout() -> ObjectLayout<ClipSlot, ClipContext<'a>> {
        let mut entries = vec![
            ObjectSetting::of(&NAME)
                .inherited_from(InheritedFrom::FirstPattern, first_pattern)
                .titled_by(rename_title)
                .resetting(ResetChoice::labeled(PATTERNS_NAME)),
            ObjectSetting::through(&PATTERNS, ClipSlot::set_patterns),
            ObjectSetting::of(&GENERATORS).shown_by(generators_shown),
            ObjectSetting::of(&LOOP),
            ObjectSetting::of(&PATTERN_ORDER),
            ObjectSetting::through(&REPEAT, ClipSlot::set_repeat),
            ObjectSetting::of(&DIRECTION)
                .inherited_from(InheritedFrom::Pattern, pattern_direction)
                .unset_label(several_directions)
                .titled(messages::MSG_PLAY_DIRECTION_TITLE.to_string())
                .described_by::<StepDirection>()
                .resetting(PATTERNS_DIRECTION),
            ObjectSetting::through(&MORPH_TO, ClipSlot::set_morph_to)
                .offering(morph_targets)
                .in_name_order()
                .resetting(TO_NONE)
                .when_empty(NO_OTHER_PATTERNS)
                .when_in(can_morph),
            ObjectSetting::through(&MORPH_STYLE, ClipSlot::set_morph_style)
                .when_in(|clip, around| can_morph(clip, around) && clip.own(&MORPH_TO).is_some()),
            ObjectSetting::of(&GRAB_TRACK)
                .when_in(plays_pitches)
                .refusing(circle_refusal)
                .offering(other_tracks)
                .resetting(TO_NONE)
                .when_empty(NO_OTHER_TRACKS),
            ObjectSetting::of(&FOLLOW_ACTION).inherited_from(InheritedFrom::Set, set_follow_action),
            ObjectSetting::of(&SCALE)
                .when_in(plays_pitches)
                .titled(messages::MSG_CLIP_SCALE_TITLE.to_string())
                .resetting(ResetChoice::labeled(labels::MSG_SCENE_OPTION))
                .offering(scales)
                .in_name_order()
                .naming(SetSectionWords::SCALES)
                .inherited_from(InheritedFrom::Scene, scale_above),
            ObjectSetting::of(&VELOCITY),
        ];
        entries.extend(ramp_from_scene::<RAMP_IN>());
        entries.extend(ramp_from_scene::<RAMP_OUT>());
        entries.extend(shape_entries::<_, _, { Shape::Density as usize }>());
        entries.extend(shape_entries::<_, _, { Shape::Articulate as usize }>());
        entries.push(ObjectSetting::of(&BUILT_IN));
        entries.push(
            ObjectSetting::of(&RESET_DRAWS)
                .offering(resettable_draws)
                .unavailable(|_, around: &ClipContext<'_>| draws_without_values(around.song))
                .unset_label(|_, around: &ClipContext<'_>| no_draws(around.song)),
        );
        let order = vec![
            PATTERN_ORDER.id(),
            DIRECTION.id(),
            REPEAT.id(),
            LOOP.id(),
            MORPH_TO.id(),
            MORPH_STYLE.id(),
            FOLLOW_ACTION.id(),
        ];
        let settings = SettingsTab {
            top: vec![NAME.id()],
            ..SettingsTab::new(
                tabs::SETTINGS,
                vec![
                    (labels::MSG_ORDER_HEADING, order),
                    (labels::MSG_PLAYING_HEADING, vec![SCALE.id(), GRAB_TRACK.id(), VELOCITY.id()]),
                ],
            )
        };
        ObjectLayout::filed(entries)
            .with_tab(settings)
            .with_tab(scene::velocity_ramps_tab().with_info(labels::MSG_CLIP_VELOCITY_RAMPS_INFO))
            .with_tab(scene::shapes_tab().with_info(labels::MSG_CLIP_SHAPES_INFO))
            .with_tab(scene::reset_draws_tab().with_info(labels::MSG_CLIP_RESET_DRAWS_INFO))
    }
}

/// Whether the clip on its track may morph: it repeats, and on a kit, whose voices have no pitch to morph, never.
fn can_morph(clip: &ClipSlot, around: &ClipContext<'_>) -> bool {
    clip.get(&REPEAT) > 1 && plays_pitches(clip, around)
}

/// Whether the clip's track plays pitches, which a kit's patterns do not: no scale, and no step that grabs a note.
fn plays_pitches(_: &ClipSlot, around: &ClipContext<'_>) -> bool {
    around.song.track_type(around.track) != TrackType::Kit
}

/// The clip's loudness ramps in and out, by their place.
const VELOCITY_RAMPS: [&RampSettings<WholeKind>; 2] = [&VELOCITY_IN, &VELOCITY_OUT];
const RAMP_IN: usize = 0;
const RAMP_OUT: usize = 1;
/// A ramp's ends, by their place in the file's order.
const START_PART: usize = 0;
const END_PART: usize = 1;

/// The entries of a loudness ramp of the clip, each part playing the scene's where the clip leaves it out.
fn ramp_from_scene<'a, const RAMP: usize>() -> Vec<ObjectSetting<ClipSlot, ClipContext<'a>>> {
    let ramp = VELOCITY_RAMPS[RAMP];
    let from_scene = InheritedFrom::Scene;
    vec![
        ObjectSetting::of(&ramp.start)
            .inherited_from(from_scene, scene_ramp_part::<RAMP, START_PART>),
        ObjectSetting::of(&ramp.end).inherited_from(from_scene, scene_ramp_part::<RAMP, END_PART>),
        ramp.over_entry().inherited_from(from_scene, scene_ramp_over::<RAMP>),
    ]
}

/// The scene's own value of an end of one of its loudness ramps, by its place; nothing where it has none.
fn scene_ramp_part<const RAMP: usize, const PART: usize>(
    _clip: &ClipSlot,
    around: &ClipContext<'_>,
) -> PlainValue {
    let ramp = VELOCITY_RAMPS[RAMP];
    scene_own(around, [&ramp.start, &ramp.end][PART])
}

/// The scene's own length of one of its loudness ramps; nothing where it has none.
fn scene_ramp_over<const RAMP: usize>(_clip: &ClipSlot, around: &ClipContext<'_>) -> PlainValue {
    scene_own(around, &VELOCITY_RAMPS[RAMP].over)
}

/// The clip's scene's own value of a setting; nothing where it has none.
fn scene_own<K: ValueKind>(around: &ClipContext<'_>, setting: &'static Setting<K>) -> PlainValue {
    let scene = around.song.scene(around.scene);
    let own = scene.and_then(|scene| scene.own(setting));
    own.map_or(PlainValue::Nothing, |value| setting.kind().to_plain(&value))
}

/// The patterns of the set of the same kind as the clip's first pattern that the clip does not play, in the set's
/// order.
fn morph_targets(clip: &ClipSlot, around: &ClipContext<'_>) -> Vec<LabeledChoice> {
    let own = clip.get(&PATTERNS);
    let kind = own.first().and_then(|name| around.set.pattern_type(name));
    let kind = kind.unwrap_or(TrackType::Normal);
    let mut names = Vec::new();
    for (name, _) in around.set.items(SetSectionWords::PATTERNS) {
        if around.set.pattern_type(name) == Some(kind) && !own.contains(name) {
            names.push(name.clone());
        }
    }
    plain_choices(&names)
}

fn scales(_clip: &ClipSlot, around: &ClipContext<'_>) -> Vec<LabeledChoice> {
    scale_choices(around.set)
}

/// The song's tracks but the clip's own, in the song's order.
fn other_tracks(_clip: &ClipSlot, around: &ClipContext<'_>) -> Vec<LabeledChoice> {
    around.song.track_choices(|track| track.id() != around.track)
}

/// The title of the box that the clip is renamed in, by the name it is shown by.
fn rename_title(clip: &ClipSlot, _around: &ClipContext<'_>) -> String {
    rename_prompt(messages::MSG_RENAME_CLIP_PROMPT, &clip.display_name())
}

fn first_pattern(clip: &ClipSlot, _around: &ClipContext<'_>) -> PlainValue {
    PlainValue::Text(clip.first_pattern_name())
}

/// The first pattern's direction, forward where it names none.
fn pattern_direction(clip: &ClipSlot, around: &ClipContext<'_>) -> PlainValue {
    let pattern = around.set.pattern(&clip.first_pattern_name());
    let direction = pattern
        .map_or(PATTERN_DIRECTION.default_value(), |pattern| pattern.get(&PATTERN_DIRECTION));
    PlainValue::Text(direction.word().into())
}

/// What a clip of several patterns shows of a direction it leaves out: each pattern plays its own.
fn several_directions(clip: &ClipSlot, _around: &ClipContext<'_>) -> Option<String> {
    let is_several = clip.get(&PATTERNS).len() > 1;
    is_several.then(|| marks::MSG_EACH_PATTERN_DIRECTION_SHOWN.to_string())
}

fn set_follow_action(_clip: &ClipSlot, around: &ClipContext<'_>) -> PlainValue {
    PlainValue::Text(around.set.get(&setlist::DEFAULT_FOLLOW_ACTION).word().to_string())
}

/// The scene's scale, else the song's, else no scale.
fn scale_above(_clip: &ClipSlot, around: &ClipContext<'_>) -> PlainValue {
    let scene = around.song.scene(around.scene);
    let scale = scene.and_then(|scene| scene.scale_in(around.song));
    PlainValue::Text(scale.unwrap_or_else(|| messages::MSG_NO_SCALE.to_string()))
}

/// A clip's own name: blank, or text.
fn check_name(value: &Data, _names: Option<&dyn KnownNames>) -> Result<(), NearestValueError> {
    refused_unless(value.is_null() || value.as_str().is_some(), errors::ERR_INVALID_NAME, || {
        vec![(FileLayout::NAME, TemplateValue::from(value))]
    })
}

/// A clip's patterns: names, at least one, each a pattern the song has, all of one kind.
fn check_patterns(value: &Data, names: Option<&dyn KnownNames>) -> Result<(), NearestValueError> {
    // Read without collecting the names, as every clip's patterns are checked each time a pattern's clips are found.
    let is_names =
        |items: &&[Data]| !items.is_empty() && items.iter().all(|item| item.as_str().is_some());
    let Some(items) = value.as_list().filter(is_names) else {
        return refused(errors::ERR_NOT_PATTERN_NAMES, &as_value_of(value));
    };
    let Some(song) = names else { return Ok(()) };
    let mut patterns = items.iter().filter_map(Data::as_str);
    if let Some(missing) = patterns.clone().find(|name| !song.has_pattern(name)) {
        return refused(
            errors::ERR_CLIP_SLOT_NO_SUCH_PATTERN,
            &[(FileLayout::NAME, missing.into())],
        );
    }
    let first_kind = patterns.clone().next().and_then(|name| song.pattern_kind(name));
    if patterns.any(|name| song.pattern_kind(name) != first_kind) {
        return refused(errors::ERR_PATTERNS_DRUMS_AND_NOTES, &[]);
    }
    Ok(())
}

/// The pattern a clip morphs into: a pattern the song has.
fn check_morph_to(value: &Data, names: Option<&dyn KnownNames>) -> Result<(), NearestValueError> {
    let lookup = Lookup {
        blank: Blank::Refused,
        has: |song, name| song.has_pattern(name),
        refusal: errors::ERR_CLIP_SLOT_NO_SUCH_PATTERN,
        fill: fill::NAME,
    };
    lookup.check(value, names)
}

/// A clip's grab track: a track the song has.
fn check_grab_track(value: &Data, names: Option<&dyn KnownNames>) -> Result<(), NearestValueError> {
    check_track_id(value, names, Blank::Refused, errors::ERR_NO_GRAB_TRACK)
}

/// A clip's scale: a scale the song has.
fn check_scale(value: &Data, names: Option<&dyn KnownNames>) -> Result<(), NearestValueError> {
    let lookup = Lookup {
        blank: Blank::Refused,
        has: |song, name| song.has_scale(name),
        refusal: errors::ERR_SCENE_NO_SUCH_SCALE,
        fill: fill::SCALE,
    };
    lookup.check(value, names)
}

/// Why a clip cannot grab a track's notes: the grab would close a circle of grabs, each track waiting on the next.
fn circle_refusal(
    _clip: &ClipSlot,
    around: &ClipContext<'_>,
    chosen: &PlainValue,
) -> Option<Refused> {
    let other = <TrackId as AsPlain>::from_plain(chosen)?;
    let circle = around.song.grab_circle(around.scene, around.track, other)?;
    let names: Vec<String> =
        circle.into_iter().map(|track| around.song.track_name(track)).collect();
    let shown = names.join(marks::MSG_CIRCLE_ARROW);
    let lines = vec![
        named(errors::ERR_GRAB_CIRCLE, &[(fill::CIRCLE, shown.as_str().into())]),
        errors::ERR_REMOVE_OTHER_GRAB.to_string(),
    ];
    Some(Refused::shown(errors::ERR_CIRCULAR_GRAB_TITLE, lines))
}

/// The generators it lists, each by its kind and name, else none.
fn generators_shown(clip: &ClipSlot, around: &ClipContext<'_>) -> String {
    listed_generators(around.set, &clip.get(&GENERATORS))
}
