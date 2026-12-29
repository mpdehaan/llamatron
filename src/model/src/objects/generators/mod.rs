// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A generator's settings: the one checked form the Generators page, the song wizard, the set file and the engine all
//! use. Each kind is a file of its own, listing its declarations and its layout.

pub mod accompaniment;
pub mod arp;
pub mod chords;
pub mod constants;
pub mod guitar_presets;
pub(crate) mod hand_playing;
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

use std::rc::Rc;

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::settings_layout::SettingsLayout;
use llamatron_core::editing::value_error::{NearestValueError, ValueError};
use llamatron_strings::text::fill;
use llamatron_strings::{errors, labels, marks, named};
use llamatron_synthesis::synth::oscillators::NotePlacer;

use crate::file::constants::file_format::{GeneratorRestart, GENERATOR_ENABLED, GENERATOR_RESTART};
use crate::kinds::checked::CheckedKind;
use crate::objects::choices::restart::GENERATOR_RESTART_NAMES;
use crate::objects::generators::constants::generators;
use crate::objects::generators::registry::GeneratorEntry;
use crate::objects::ids::TrackId;
use crate::objects::song::Song;
use crate::objects::track_type::TrackType;
use crate::schema::validation::{check_track_id, Blank, KnownNames};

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
/// The track whose chords the generator follows; left out, none.
pub static CHORDS_FROM: Setting<CheckedKind<TrackId>> =
    followed_track(generators::CHORDS_FROM, chords::MSG_CHORDS_FROM_LABEL);

/// A setting naming the track, by its id, that a generator follows, such as the one whose chords it plays; left out,
/// none.
pub(crate) const fn followed_track(
    key: &'static str,
    label: &'static str,
) -> Setting<CheckedKind<TrackId>> {
    Setting::optional(key, label, CheckedKind::by(check_followed_track)).drawn(ControlKind::Chosen)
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
        .none_labeled(marks::MSG_NONE_SHOWN)
}

/// Where a generator is: the set's own, or built into a track, a scene or a clip; the kind of the track it is on, a
/// normal one for the set's own; the tracks it may follow; what places the notes of that track's instrument, where a
/// hand frets it; and whether it is always on, as the one built into such a track that plays its instrument.
pub struct GeneratorSettingsContext {
    pub is_built_in: bool,
    pub track_type: TrackType,
    pub tracks: Vec<LabeledChoice>,
    pub placer: Option<NotePlacer>,
    pub is_always_on: bool,
}

impl GeneratorSettingsContext {
    /// A generator of a set, the set's own, played in a song whose tracks it may follow.
    pub fn new(song: Option<&Song>) -> GeneratorSettingsContext {
        GeneratorSettingsContext {
            is_built_in: false,
            track_type: TrackType::Normal,
            tracks: song.map_or_else(Vec::new, |song| song.track_choices(|_| true)),
            placer: None,
            is_always_on: false,
        }
    }
}

/// Its Enabled's entry: on where left out for a generator of the set, off for a built-in one, and not shown for one that
/// is always on.
pub(crate) fn enabled_entry() -> ObjectSetting<GeneratorSettings, GeneratorSettingsContext> {
    ObjectSetting::of(&ENABLED)
        .when_in(|_, context: &GeneratorSettingsContext| !context.is_always_on)
        .defaulting_by(|_, context| PlainValue::Flag(!context.is_built_in))
}

/// Its Restart's entry, its picker saying beside each choice when the generator starts over.
pub(crate) fn restart_entry() -> ObjectSetting<GeneratorSettings, GeneratorSettingsContext> {
    ObjectSetting::of(&RESTART).described_by::<GeneratorRestart>()
}

/// A generator's settings, held in its store by its kind's declarations.
#[derive(Clone, Debug, PartialEq)]
pub struct GeneratorSettings {
    kind: &'static str,
    settings: Settings,
}

/// How the data of a generator of a kind saves its settings and where its page places them; None for no kind of
/// generator.
fn settings_layout(kind: &str) -> Option<Rc<SettingsLayout>> {
    Some(SettingsLayout::of(GeneratorEntry::of_kind(kind)?.layout))
}

/// A generator's settings as a file writes them, every name its kind lacks passed over; None for no kind of generator.
pub(crate) fn known_settings(kind: &str, data: &Data) -> Option<Data> {
    let layout = settings_layout(kind)?;
    let is_known = |name: &Data| name.as_str().is_some_and(|word| layout.saves_under(word));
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
        Some(GeneratorSettings::of_checked(
            GeneratorEntry::of_kind(kind)?.name,
            &Data::Map(Vec::new()),
        ))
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
        let Some(entry) = GeneratorEntry::of_kind(kind) else {
            return Ok(GeneratorSettings::of_checked("", &Data::Map(Vec::new())));
        };
        Ok(GeneratorSettings::of_checked(entry.name, &data))
    }

    /// A generator of a kind from data its holder has read already, such as a built-in generator's, read through its
    /// kind's layout; a Chords's lowest and highest octaves both left out where they cross.
    pub(crate) fn of_checked(kind: &'static str, data: &Data) -> GeneratorSettings {
        let settings = settings_layout(kind).map(|layout| layout.settings_of(data));
        let mut read = GeneratorSettings { kind, settings: settings.unwrap_or_default() };
        if kind == generators::CHORDS {
            chords::leave_out_crossed_voicing(&mut read);
        }
        read
    }

    /// The layout of its kind; None for no kind of generator.
    pub fn layout(&self) -> Option<ObjectLayout<GeneratorSettings, GeneratorSettingsContext>> {
        Some((GeneratorEntry::of_kind(self.kind)?.layout)())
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
        let written = settings_layout(self.kind).map(|layout| layout.written(&self.settings));
        Data::Map(written.unwrap_or_default())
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

#[cfg(test)]
mod tests {
    use llamatron_core::editing::kinds::time::{
        constants as unit_words, Time, TimeKind, UNIT_SUFFIX,
    };

    use super::*;

    /// A sixteenth note, in whole notes, and a count of bars.
    const SIXTEENTH: (i128, i128) = (1, 16);
    const TWO_BARS: i128 = 2;

    /// Every time setting, each with the kind of generator it is a setting of: the Arp's Step, the Timing's four
    /// steps and the Accompaniment's Bar.
    fn time_settings() -> Vec<(&'static str, &'static Setting<TimeKind>)> {
        vec![
            (generators::ARP, &arp::STEP),
            (generators::TIMING, &timing::RUSH_STEP),
            (generators::TIMING, &timing::DRAG_STEP),
            (generators::TIMING, &timing::SHORTEN_STEP),
            (generators::TIMING, &timing::GLIDE_STEP),
            (generators::ACCOMPANIMENT, &accompaniment::CELL),
        ]
    }

    /// Each time setting saves 2 bars and a sixteenth as its amount under its own word and its unit under the word with
    /// the unit's suffix, and reads each back as it was saved.
    #[test]
    fn a_time_setting_saves_its_amount_and_its_unit_and_reads_both_back() {
        let times = [
            (Time::bars(TWO_BARS), unit_words::BARS),
            (Time::whole_notes(SIXTEENTH.0, SIXTEENTH.1), unit_words::WHOLE_NOTES),
        ];
        for (kind, setting) in time_settings() {
            for (time, unit) in times {
                let mut generator = GeneratorSettings::of_kind(kind).expect("a generator");
                generator.set(setting, Some(time)).expect("the time");
                let saved = generator.to_data();
                let unit_word = format!("{}{UNIT_SUFFIX}", setting.name());
                assert_eq!(saved.get(setting.name()), Some(&Data::fraction(time.amount())));
                assert_eq!(saved.get(&unit_word), Some(&Data::text(unit)), "{unit_word}");
                let read = GeneratorSettings::from_data(kind, &saved).expect("read back");
                assert_eq!(read.get(setting), time, "{}", setting.name());
            }
        }
    }
}
