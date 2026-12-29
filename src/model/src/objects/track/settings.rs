// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The track's settings, each declared once, and where they are: in the file's order, and on the tabs of the track's
//! page.

use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{
    HasLayout, HasSettings, ObjectLayout, ObjectSetting, SettingsTab,
};
use llamatron_core::editing::format::Format;
use llamatron_core::editing::inherited::InheritedFrom;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::optional_list::OptionalListKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::picker::ResetChoice;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_math::constants::units::UNCHANGED_PERCENT;
use llamatron_midi::{MAX_CC_NUMBER, MAX_VELOCITY, MIN_CC_NUMBER};
use llamatron_strings::text::fill;
use llamatron_strings::{errors, labels, marks, messages};

use super::Track;
use crate::constants::tabs;
use crate::file::constants::file_format::{SetSectionWords, TrackWords};
use crate::kinds::checked::{CheckedDataKind, CheckedKind};
use crate::objects::fluidsynth_tracks::fluidsynth_limit;
use crate::objects::generators::registry::listed_generators;
use crate::objects::groove::choice::GrooveChoice;
use crate::objects::ids::TrackId;
use crate::objects::instrument::Instrument;
use crate::objects::naming::comment_name_refused;
use crate::objects::row_choices::groove_or_off_choices;
use crate::objects::scene;
use crate::objects::setlist::Setlist;
use crate::objects::song::{self, Song};
use crate::objects::track_type::{type_lock, TRACK_TYPE};
use crate::schema::validation::{check_generator_names, check_groove_choice, check_settings_map};
use crate::values::note::{MAX_VELOCITY_PERCENT, MIN_VELOCITY_PERCENT};

/// How many controller lanes a track has.
pub const CC_LANES: usize = 4;

/// Where a track stands: its set, whose grooves it may choose, and its song, which holds the instrument it may play
/// through from another track and the grooves its scenes choose.
pub struct TrackContext<'a> {
    pub set: &'a Setlist,
    pub song: &'a Song,
}

/// Why a track cannot be unmuted: FluidSynth has no channel left for it.
fn unmute_refusal(track: &Track, around: &TrackContext<'_>, muted: &PlainValue) -> Option<Refused> {
    let is_unmuted = *muted != PlainValue::Flag(true);
    (is_unmuted && !around.song.can_unmute(track)).then(fluidsynth_limit)
}

/// The track's name, which is only a comment: another track may have the same one.
pub static NAME: Setting<TypedTextKind> =
    Setting::optional(TrackWords::NAME, labels::MSG_NAME_LABEL, TypedTextKind)
        .error_text(errors::ERR_NAME_NOT_TEXT);
pub static MUTE: Setting<FlagKind> =
    Setting::new(TrackWords::MUTE, labels::MSG_MUTE_LABEL, FlagKind)
        .defaulting_to(false)
        .error_text(errors::ERR_TRACK_NOT_TRUE_OR_FALSE);
pub static SOLO: Setting<FlagKind> =
    Setting::new(TrackWords::SOLO, labels::MSG_SOLO_LABEL, FlagKind)
        .defaulting_to(false)
        .error_text(errors::ERR_TRACK_NOT_TRUE_OR_FALSE);
/// The CC number each of the pattern editor's CC rows sends on it, blank where a row sends none; left out where no row
/// sends one.
pub static CC: Setting<OptionalListKind<WholeKind>> = Setting::new(
    TrackWords::CC,
    labels::MSG_CC_LANES_TAB,
    OptionalListKind::counted(
        WholeKind::between(MIN_CC_NUMBER, MAX_CC_NUMBER),
        (CC_LANES, CC_LANES),
    ),
)
.error_text(errors::ERR_BAD_VALUE);
/// The groove it plays with; its scene's or its song's where it is left out.
pub static GROOVE: Setting<CheckedKind<GrooveChoice>> = Setting::optional(
    TrackWords::GROOVE,
    labels::MSG_GROOVE_LABEL,
    CheckedKind::by(check_groove_choice),
)
.drawn(ControlKind::Chosen);
const DEFAULT_TRACK_ACCENT: i64 = 15;
/// What an accented step adds.
pub static ACCENT: Setting<WholeKind> =
    Setting::new(TrackWords::ACCENT, labels::MSG_ACCENT_LABEL, WholeKind::between(0, MAX_VELOCITY))
        .defaulting_to(DEFAULT_TRACK_ACCENT)
        .error_text(errors::ERR_BAD_ACCENT)
        .drawn(ControlKind::GAUGE)
        .formatted_as(Format::filled(marks::MSG_ACCENT_SHOWN, fill::ACCENT));
/// How loud it plays, a percentage of its clips' loudness.
pub static VELOCITY: Setting<WholeKind> = Setting::new(
    TrackWords::VELOCITY,
    labels::MSG_VELOCITY_PERCENT_LABEL,
    WholeKind::between(MIN_VELOCITY_PERCENT, MAX_VELOCITY_PERCENT),
)
.defaulting_to(UNCHANGED_PERCENT)
.formatted_as(Format::filled(marks::MSG_PERCENT_SHOWN, fill::PERCENT));
/// The generators it runs, by their names.
pub static GENERATORS: Setting<CheckedKind<Vec<String>>> = Setting::optional(
    TrackWords::CHAINS,
    labels::MSG_GENERATORS_FIELD_LABEL,
    CheckedKind::by(check_generator_names),
)
.drawn(ControlKind::OwnEditor);
/// The settings of the generators built into it, by kind, kept as their data.
pub static BUILT_IN: Setting<CheckedDataKind> = Setting::optional(
    TrackWords::BUILT_IN,
    labels::MSG_BUILT_INS_LABEL,
    CheckedDataKind::by(check_settings_map),
);

impl HasSettings for Track {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl<'a> HasLayout<TrackContext<'a>> for Track {
    /// A track of these settings and no instrument, as a track's settings alone are worked out on.
    fn of(settings: Settings) -> Track {
        Track { id: TrackId::default(), settings, instrument: Instrument::off() }
    }

    /// The track's settings in the file's order, and its page's Settings tab.
    fn layout() -> ObjectLayout<Track, TrackContext<'a>> {
        let routing = vec![TRACK_TYPE.id(), MUTE.id(), GROOVE.id()];
        let notes = vec![ACCENT.id(), VELOCITY.id()];
        let lanes: Vec<_> = (0..CC_LANES).map(cc_lane).collect();
        let lane_ids = lanes.iter().map(ObjectSetting::id).collect();
        let mut entries = vec![
            ObjectSetting::of(&NAME).refusing(|_, _, name| comment_name_refused(name)),
            ObjectSetting::of(&TRACK_TYPE).locked(type_lock),
            ObjectSetting::of(&MUTE).refusing(unmute_refusal),
            ObjectSetting::of(&SOLO),
        ];
        entries.extend(lanes);
        entries.extend([
            ObjectSetting::of(&GROOVE)
                .offering(|_, around: &TrackContext<'_>| groove_or_off_choices(around.set))
                .naming(SetSectionWords::GROOVES)
                .inherited_from(InheritedFrom::Song, song_groove)
                .unset_label(scene_or_song_groove)
                .titled(messages::MSG_TRACK_GROOVE_TITLE.to_string())
                .resetting(ResetChoice::labeled(marks::MSG_SCENE_OR_SONG_GROOVE_SHOWN)),
            ObjectSetting::of(&ACCENT),
            ObjectSetting::of(&VELOCITY),
            ObjectSetting::of(&GENERATORS).shown_by(generators_shown),
            ObjectSetting::of(&BUILT_IN),
        ]);
        let cc_lanes =
            SettingsTab::new(tabs::CC_LANES, vec![(labels::MSG_LANES_HEADING, lane_ids)]);
        ObjectLayout::filed(entries)
            .tab(
                tabs::TRACK_SETTINGS,
                vec![(labels::MSG_ROUTING_HEADING, routing), (labels::MSG_NOTES_HEADING, notes)],
            )
            .with_tab(cc_lanes.with_info(labels::MSG_TRACK_CC_LANES_INFO))
    }
}

/// One of the track's CC lanes, counted from 0: the CC number it sends, or none.
fn cc_lane<'a>(lane: usize) -> ObjectSetting<Track, TrackContext<'a>> {
    ObjectSetting::index(&CC, lane)
        .labeled(labels::MSG_CC_LABEL)
        .numbered(lane + 1)
        .unset_label(no_cc_number)
}

/// The song's groove, which a track plays where neither it nor its scene chooses one.
fn song_groove(_track: &Track, around: &TrackContext<'_>) -> PlainValue {
    PlainValue::Text(around.song.get(&song::GROOVE))
}

/// What a track's Groove shows while it chooses none and some scene of its song chooses one: that the scene's or the
/// song's plays.
fn scene_or_song_groove(_track: &Track, around: &TrackContext<'_>) -> Option<String> {
    let scenes_choose =
        around.song.scenes().iter().any(|scene| scene.own(&scene::GROOVE).is_some());
    scenes_choose.then(|| marks::MSG_SCENE_OR_SONG_GROOVE_SHOWN.to_string())
}

/// What a CC lane that sends no number shows.
fn no_cc_number(_track: &Track, _around: &TrackContext<'_>) -> Option<String> {
    Some(marks::MSG_NONE_SHOWN.to_string())
}

/// The generators it lists, each by its kind and name, else none.
fn generators_shown(track: &Track, around: &TrackContext<'_>) -> String {
    listed_generators(around.set, &track.get(&GENERATORS))
}
