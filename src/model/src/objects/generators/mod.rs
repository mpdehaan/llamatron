// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A generator's settings: the one checked form the Generators page, the song wizard, the set file and the engine all
//! use. Each kind is a file of its own, listing its declarations and its layout.

pub mod accompaniment;
pub mod arp;
pub mod chords;
pub mod constants;
pub mod drift;
pub mod hocket;
pub mod musician;
pub mod new_generator;
pub mod phrasing;
pub mod progression;
pub mod ready_bars;
pub mod ready_progressions;
pub mod registry;
pub mod shapes;
pub mod timing;

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::{NearestValueError, ValueError};
use llamatron_strings::text::fill;
use llamatron_strings::{errors, labels, marks, named};

use crate::file::constants::file_format::{
    GeneratorRestart, TimeLengthWords, GENERATOR_ENABLED, GENERATOR_RESTART,
};
use crate::kinds::checked::CheckedKind;
use crate::objects::choices::restart::GENERATOR_RESTART_NAMES;
use crate::objects::choices::time_lengths::bar_choices;
use crate::objects::generators::constants::generators;
use crate::objects::generators::registry::{GeneratorEntry, GENERATOR_REGISTRY};
use crate::objects::ids::TrackId;
use crate::objects::row_choices::{in_name_order, scale_choices};
use crate::objects::setlist::Setlist;
use crate::objects::song::Song;
use crate::schema::validation::{
    check_time_length, check_track_id, BarsOrLength, Blank, KnownNames,
};
use crate::values::written_length::WrittenLength;

/// Whether the generator plays: every generator of the set unless it is written off, a built-in one only where it is
/// written on; left out of the file unless set.
pub static ENABLED: Setting<FlagKind> =
    Setting::optional(GENERATOR_ENABLED, labels::MSG_ENABLED_LABEL, FlagKind);
/// When the generator starts its run over; every clip where left out.
pub static RESTART: Setting<ChoiceKind<GeneratorRestart>> = Setting::new(
    GENERATOR_RESTART,
    labels::MSG_RESTART_LABEL,
    ChoiceKind::named(GENERATOR_RESTART_NAMES),
);
/// How long one step of the generator lasts, a Drift's trigger or a chord of a Chords' progression: a whole count of
/// bars as a number, any other length as written; left out, a bar.
pub static EVERY: Setting<CheckedKind<WrittenLength>> = Setting::optional(
    generators::EVERY,
    labels::MSG_EVERY_LABEL,
    CheckedKind::by(check_time_length),
)
.drawn(ControlKind::Chosen);
/// The track whose chords the generator follows; left out, none.
pub static CHORDS_FROM: Setting<CheckedKind<TrackId>> =
    followed_track(generators::CHORDS_FROM, chords::MSG_CHORDS_FROM_LABEL);

/// A setting naming the track, by its id, that a generator follows, such as the one whose chords it plays; left out,
/// none.
pub(crate) const fn followed_track(
    key: &'static str,
    label: &'static str,
) -> Setting<CheckedKind<TrackId>> {
    Setting::optional(key, label, CheckedKind::by(check_followed_track)).drawn(ControlKind::Picked)
}

/// A track a generator follows: a track's id, of the song the generator plays in.
fn check_followed_track(
    value: &Data,
    names: Option<&dyn KnownNames>,
) -> Result<(), NearestValueError> {
    check_track_id(value, names, Blank::Refused, errors::ERR_NO_FOLLOWED_TRACK)
}

/// The entry of a setting naming a track a generator follows, offering the current song's tracks.
pub(crate) fn followed_track_entry(
    setting: &'static Setting<CheckedKind<TrackId>>,
) -> ObjectSetting<GeneratorSettings, GeneratorSettingsContext> {
    ObjectSetting::of(setting)
        .offering(|_, context: &GeneratorSettingsContext| context.tracks.clone())
        .in_offered_order()
        .none_labeled(marks::MSG_NONE_SHOWN)
}

/// How long one step of the generator lasts; None where it takes a bar.
pub fn every(generator: &GeneratorSettings) -> Option<BarsOrLength> {
    generator.own(&EVERY)?.length()
}

/// Where a generator stands: the set's own, or built into a track, a scene or a clip; and the set's scales, in name
/// order, which a drift's Scale names.
pub struct GeneratorSettingsContext {
    pub is_built_in: bool,
    pub scales: Vec<LabeledChoice>,
    pub tracks: Vec<LabeledChoice>,
}

impl GeneratorSettingsContext {
    /// A generator of a set, the set's own, played in a song whose tracks it may follow.
    pub fn new(set: &Setlist, song: Option<&Song>) -> GeneratorSettingsContext {
        GeneratorSettingsContext {
            is_built_in: false,
            scales: in_name_order(scale_choices(set)),
            tracks: song.map_or_else(Vec::new, |song| song.track_choices(|_| true)),
        }
    }
}

/// Its Enabled's entry: on where left out for a generator of the set, off for a built-in one.
pub(crate) fn enabled_entry() -> ObjectSetting<GeneratorSettings, GeneratorSettingsContext> {
    ObjectSetting::of(&ENABLED).defaulting_by(|_, context| PlainValue::Flag(!context.is_built_in))
}

/// Its Every's entry, offering the lengths in bars but the bar it takes where left out, and the length it holds.
pub(crate) fn every_entry() -> ObjectSetting<GeneratorSettings, GeneratorSettingsContext> {
    ObjectSetting::of(&EVERY)
        .offering(|generator: &GeneratorSettings, _: &GeneratorSettingsContext| {
            let held = generator.own(&EVERY);
            let mut choices = bar_choices(held.as_ref().map(WrittenLength::as_written));
            choices.retain(|choice| {
                choice.value.choice_text().as_deref() != Some(TimeLengthWords::ONE_BAR)
            });
            choices
        })
        .none_labeled(marks::MSG_ONE_BAR_SHOWN)
}

/// A generator's settings, held in its store by its kind's declarations.
#[derive(Clone, Debug, PartialEq)]
pub struct GeneratorSettings {
    kind: &'static str,
    settings: Settings,
}

fn registry_entry(kind: &str) -> Option<&'static GeneratorEntry> {
    GENERATOR_REGISTRY.iter().find(|entry| entry.name == kind)
}

/// A generator's settings as a file writes them, every name its kind lacks passed over; None for no kind of generator.
pub(crate) fn known_settings(kind: &str, data: &Data) -> Option<Data> {
    let names = (registry_entry(kind)?.layout)().names();
    let is_known = |name: &Data| names.iter().any(|known| name.as_str() == Some(*known));
    Some(match data {
        Data::Map(pairs) => {
            Data::Map(pairs.iter().filter(|(name, _)| is_known(name)).cloned().collect())
        }
        other => other.clone(),
    })
}

impl GeneratorSettings {
    /// A generator of a kind, every setting at its default, or None where no generator has the kind.
    pub fn of_kind(kind: &str) -> Option<GeneratorSettings> {
        Some(GeneratorSettings::of_checked(registry_entry(kind)?.name, &Data::Map(Vec::new())))
    }

    /// A generator of a kind read from a file's data, each value its kind does not take taken at its nearest or passed
    /// over; a kind no generator has passes over every setting.
    pub(crate) fn from_data(
        kind: &str,
        data: &Data,
    ) -> Result<GeneratorSettings, NearestValueError> {
        let data = if data.is_null() { Data::Map(Vec::new()) } else { data.clone() };
        if !matches!(data, Data::Map(_)) {
            return Err(NearestValueError::new(named(
                errors::ERR_NOT_SETTINGS,
                &[(fill::VALUE, (&data).into())],
            )));
        }
        let Some(entry) = registry_entry(kind) else {
            return Ok(GeneratorSettings::of_checked("", &Data::Map(Vec::new())));
        };
        let mut read = GeneratorSettings::of_checked(entry.name, &data);
        if kind == generators::CHORDS {
            chords::leave_out_crossed_voicing(&mut read);
        }
        Ok(read)
    }

    /// A generator of a kind from data its holder has read already, such as a built-in generator's, read through its
    /// kind's layout.
    pub(crate) fn of_checked(kind: &'static str, data: &Data) -> GeneratorSettings {
        let mut read = GeneratorSettings { kind, settings: Settings::default() };
        if let Some(layout) = read.layout() {
            read.settings = layout.settings_of(data);
        }
        read
    }

    /// The layout of its kind; None for no kind of generator.
    pub fn layout(&self) -> Option<ObjectLayout<GeneratorSettings, GeneratorSettingsContext>> {
        Some((registry_entry(self.kind)?.layout)())
    }

    /// Stores a plain value in a setting by the setting's id, nothing taking it out; refused for a setting the kind
    /// lacks and a value the setting does not take.
    pub fn store(&mut self, setting: SettingId, value: &PlainValue) -> Result<(), ValueError> {
        let row = self.layout().and_then(|layout| layout.into_setting(setting));
        row.ok_or_else(ValueError::wrong_kind)?.value().store(self, value)
    }

    /// Whether the generator is switched off: written off, where every generator is on unless it says so.
    pub fn is_switched_off(&self) -> bool {
        self.own(&ENABLED) == Some(false)
    }

    /// Whether the generator is switched on: written on, as a built-in generator plays only when it says so.
    pub fn is_switched_on(&self) -> bool {
        self.own(&ENABLED) == Some(true)
    }

    /// The settings as the file writes them, in its kind's file order, each written at the value it plays with nothing
    /// written left out.
    pub fn to_data(&self) -> Data {
        let written = self.layout().map(|layout| layout.written(&self.settings));
        Data::map_of(written.unwrap_or_default())
    }
}

impl HasSettings for GeneratorSettings {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}
