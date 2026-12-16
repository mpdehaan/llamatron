// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Drift generator's settings, each declared once and reached through its declaration (`drift.get(&STEPS_TO_B)`):
//! how long each trigger lasts, how many triggers it takes from version A to version B, the path it takes between them,
//! and each drifting value's two versions; and its layout, in its file's order.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::described::{HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::value_error::NearestValueError;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::constants::units::PERCENT;
use llamatron_midi::MAX_VELOCITY;
use llamatron_strings::shown::listed;
use llamatron_strings::{errors, labels, TemplateValue};

use crate::constants::tabs;
use crate::file::constants::file_format::{ClipSlotWords, DriftDirection, StatementPart};
use crate::kinds::checked::CheckedKind;
use crate::objects::choices::drifted_value::DriftedValue;
use crate::objects::generators::constants::generators;
use crate::objects::generators::{
    enabled_entry, every_entry, GeneratorSettings, GeneratorSettingsContext, EVERY, RESTART,
};
use crate::objects::pattern::rows::{MAX_PROBABILITY, MIN_PROBABILITY};
use crate::objects::song::constants::genres;
use crate::schema::validation::{as_value_of, refused_unless, KnownNames};
use crate::values::tables::note::ROOT_NAMES;

/// The most scale degrees a drift moves a note, either way.
const MAX_DRIFT_DEGREE: i64 = 7;
/// The most steps a drift takes from its A to its B.
const MAX_DRIFT_STEPS: i64 = 999;

pub const MSG_LABEL: &str = "Drift";
pub const MSG_CAPTION_WORD: &str = "drift";
pub const MSG_CHANGED_WORD: &str = "drift";
pub const MSG_STEPS_TO_B_LABEL: &str = "Steps to B";
pub const MSG_DIRECTION_LABEL: &str = "Direction";

/// How many triggers a drift takes from A to B where it names none.
const DEFAULT_STEPS_TO_B: i64 = 16;

/// The path a drift takes between its versions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriftPath {
    Forward,
    Loop,
    Pendulum,
    Brownian,
}

impl ClosedSet for DriftPath {
    const ALL: &'static [DriftPath] =
        &[DriftPath::Forward, DriftPath::Loop, DriftPath::Pendulum, DriftPath::Brownian];
    const WORDS: &'static [&'static str] = &[
        DriftDirection::FORWARD,
        DriftDirection::LOOP,
        DriftDirection::PENDULUM,
        DriftDirection::BROWNIAN,
    ];
}

/// How many versions a drifting value has: A and B.
pub(crate) const VERSIONS: usize = 2;

/// A drifting value's two versions, A's and B's, each left out where the drift does not write it.
pub struct DriftVersions<K: ValueKind> {
    pub a: Setting<K>,
    pub b: Setting<K>,
}

impl<K: ValueKind> DriftVersions<K> {
    /// The two versions, by their words in the file and the drifting value's label.
    const fn of(
        [a, b]: [&'static str; VERSIONS],
        label: &'static str,
        kind: K,
    ) -> DriftVersions<K> {
        DriftVersions { a: Setting::optional(a, label, kind), b: Setting::optional(b, label, kind) }
    }

    /// The versions' keys, A's and B's.
    pub(crate) fn ids(&self) -> [SettingId; VERSIONS] {
        [self.a.id(), self.b.id()]
    }

    /// The versions' entries, A's and B's.
    fn entries<O: HasSettings, C>(&'static self) -> [ObjectSetting<O, C>; VERSIONS] {
        [ObjectSetting::of(&self.a), ObjectSetting::of(&self.b)]
    }
}

/// How many triggers it takes from A to B.
pub static STEPS_TO_B: Setting<WholeKind> = Setting::new(
    generators::STEPS_TO_B,
    MSG_STEPS_TO_B_LABEL,
    WholeKind::between(1, MAX_DRIFT_STEPS),
)
.defaulting_to(DEFAULT_STEPS_TO_B);
/// The path it takes between A and B, each shown as the file writes it; forward where left out.
pub static PATH: Setting<ChoiceKind<DriftPath>> =
    Setting::new(ClipSlotWords::DIRECTION, MSG_DIRECTION_LABEL, ChoiceKind::named(&[]));
pub static VELOCITY: DriftVersions<WholeKind> = DriftVersions::of(
    [generators::A_VELOCITY, generators::B_VELOCITY],
    labels::MSG_DRIFT_VELOCITY_LABEL,
    WholeKind::between(-MAX_VELOCITY, MAX_VELOCITY),
);
pub static PROBABILITY: DriftVersions<WholeKind> = DriftVersions::of(
    [generators::A_PROBABILITY, generators::B_PROBABILITY],
    labels::MSG_DRIFT_PROBABILITY_LABEL,
    WholeKind::between(-PERCENT, PERCENT),
);
pub static DEGREE: DriftVersions<WholeKind> = DriftVersions::of(
    [generators::A_DEGREE, generators::B_DEGREE],
    labels::MSG_DRIFT_DEGREE_LABEL,
    WholeKind::between(-MAX_DRIFT_DEGREE, MAX_DRIFT_DEGREE),
);
pub static DEGREE_RANDOM: DriftVersions<WholeKind> = DriftVersions::of(
    [generators::A_DEGREE_RANDOM, generators::B_DEGREE_RANDOM],
    labels::MSG_DRIFT_DEGREE_RANDOM_LABEL,
    WholeKind::between(0, MAX_DRIFT_DEGREE),
);
pub static SCALE: DriftVersions<CheckedKind<String>> = DriftVersions::of(
    [generators::A_SCALE, generators::B_SCALE],
    labels::MSG_DRIFT_SCALE_LABEL,
    CheckedKind::by(check_scale),
);

/// A scale drifted to: the name of one of the set's scales, where the set is known, else any name not blank.
fn check_scale(value: &Data, names: Option<&dyn KnownNames>) -> Result<(), NearestValueError> {
    let is_scale = |name: &str| names.is_none_or(|names| names.has_scale(name));
    let fits = value.as_str().is_some_and(|name| !name.is_empty() && is_scale(name));
    refused_unless(fits, errors::ERR_DRIFT_BAD_SCALE, || as_value_of(value))
}
pub static SCALE_PROBABILITY: DriftVersions<WholeKind> = DriftVersions::of(
    [generators::A_SCALE_PROBABILITY, generators::B_SCALE_PROBABILITY],
    labels::MSG_DRIFT_SCALE_PROBABILITY_LABEL,
    WholeKind::between(MIN_PROBABILITY, MAX_PROBABILITY),
);
pub static ROOT: DriftVersions<CheckedKind<String>> = DriftVersions::of(
    [generators::A_ROOT, generators::B_ROOT],
    labels::MSG_DRIFT_ROOT_LABEL,
    CheckedKind::by(check_root).listing(ROOT_NAMES),
);

/// A root drifted to: a note's name.
fn check_root(value: &Data, _names: Option<&dyn KnownNames>) -> Result<(), NearestValueError> {
    let fits = value.as_str().is_some_and(|name| ROOT_NAMES.contains(&name));
    refused_unless(fits, errors::ERR_DRIFT_BAD_ROOT, || {
        vec![
            (genres::ROOTS, listed(ROOT_NAMES).into()),
            (StatementPart::VALUE, TemplateValue::from(value)),
        ]
    })
}
pub static ROOT_PROBABILITY: DriftVersions<WholeKind> = DriftVersions::of(
    [generators::A_ROOT_PROBABILITY, generators::B_ROOT_PROBABILITY],
    labels::MSG_DRIFT_ROOT_PROBABILITY_LABEL,
    WholeKind::between(MIN_PROBABILITY, MAX_PROBABILITY),
);

/// A drifting value's versions' keys, A's and B's.
pub fn versions_of(value: DriftedValue) -> [SettingId; VERSIONS] {
    match value {
        DriftedValue::Velocity => VELOCITY.ids(),
        DriftedValue::Probability => PROBABILITY.ids(),
        DriftedValue::Degree => DEGREE.ids(),
        DriftedValue::DegreeRandom => DEGREE_RANDOM.ids(),
        DriftedValue::Scale => SCALE.ids(),
        DriftedValue::ScaleProbability => SCALE_PROBABILITY.ids(),
        DriftedValue::Root => ROOT.ids(),
        DriftedValue::RootProbability => ROOT_PROBABILITY.ids(),
    }
}

/// A drift with every setting at its default, for a drift a clip hears that the set does not hold.
pub fn drift_at_defaults() -> GeneratorSettings {
    GeneratorSettings::of_checked(generators::DRIFT, &Data::Map(Vec::new()))
}

/// The set's scales, which a drift's Scale names.
fn scales_of_the_set(
    _: &GeneratorSettings,
    context: &GeneratorSettingsContext,
) -> Vec<LabeledChoice> {
    context.scales.clone()
}

/// A Drift's settings in its file's order, each value's A version and then each one's B; its page showing its Every,
/// Steps to B, Direction and Restart, then a row of each value's two versions, standing at its A version.
pub(crate) fn layout() -> ObjectLayout<GeneratorSettings, GeneratorSettingsContext> {
    let versions = [
        VELOCITY.entries(),
        PROBABILITY.entries(),
        DEGREE.entries(),
        DEGREE_RANDOM.entries(),
        SCALE.entries().map(|entry| entry.offering(scales_of_the_set)),
        SCALE_PROBABILITY.entries(),
        ROOT.entries(),
        ROOT_PROBABILITY.entries(),
    ];
    let (a, b): (Vec<_>, Vec<_>) = versions.into_iter().map(|[a, b]| (a, b)).unzip();
    let mut shown = vec![EVERY.id(), STEPS_TO_B.id(), PATH.id(), RESTART.id()];
    shown.extend(a.iter().map(ObjectSetting::id));
    let mut entries = vec![
        enabled_entry(),
        every_entry(),
        ObjectSetting::of(&STEPS_TO_B),
        ObjectSetting::of(&PATH),
    ];
    entries.extend(a.into_iter().chain(b));
    entries.push(ObjectSetting::of(&RESTART));
    ObjectLayout::filed(entries).tab(tabs::DRIFT, vec![(None, shown)])
}
