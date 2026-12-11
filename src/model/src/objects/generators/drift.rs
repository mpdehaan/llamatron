// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Drift generator's settings, each declared once and reached through its declaration (`drift.get(&STEPS_TO_B)`):
//! how long each trigger lasts, how many triggers it takes from version A to version B, the path it takes between them,
//! and each drifting value's two versions; and its layout, in its file's order.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::{SettingDeclaration, SettingId};
use llamatron_core::editing::word::ClosedSet;
use llamatron_midi::MAX_VELOCITY;
use llamatron_strings::generator_texts::drift;
use llamatron_strings::labels;

use crate::file::constants::file_format::{ClipSlotWords, DriftDirection};
use crate::kinds::checked::CheckedKind;
use crate::kinds::written_length::WrittenLengthKind;
use crate::objects::choices::drifted_value::DriftedValue;
use crate::objects::generators::constants::generators;
use crate::objects::generators::{GeneratorSettings, ENABLED, RESTART};
use crate::schema::tables::limits::{
    MAX_DRIFT_DEGREE, MAX_DRIFT_STEPS, MAX_PERCENT, MAX_PROBABILITY, MIN_PROBABILITY,
};
use crate::schema::tables::settings::Check;
use crate::schema::validation::BarsOrLength;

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
pub const VERSIONS: usize = 2;

/// A drifting value's two versions, A's and B's, each left out where the drift does not write it.
pub struct DriftVersions<K: ValueKind> {
    pub a: SettingDeclaration<K>,
    pub b: SettingDeclaration<K>,
}

impl<K: ValueKind> DriftVersions<K> {
    /// The two versions, by their words in the file and the drifting value's label.
    const fn of(
        [a, b]: [&'static str; VERSIONS],
        label: &'static str,
        kind: K,
    ) -> DriftVersions<K> {
        DriftVersions {
            a: SettingDeclaration::optional(a, label, kind),
            b: SettingDeclaration::optional(b, label, kind),
        }
    }

    /// The versions' keys, A's and B's.
    pub fn ids(&self) -> [SettingId; VERSIONS] {
        [self.a.id(), self.b.id()]
    }

    /// The versions' entries, A's and B's.
    fn entries<O: HasSettings, C>(&'static self) -> [ObjectSetting<O, C>; VERSIONS] {
        [ObjectSetting::of(&self.a), ObjectSetting::of(&self.b)]
    }
}

/// How long one trigger lasts, a whole count of bars as a number, any other length as written; left out, a bar.
pub static EVERY: SettingDeclaration<CheckedKind<WrittenLengthKind>> = SettingDeclaration::optional(
    generators::EVERY,
    drift::MSG_EVERY_LABEL,
    CheckedKind::by(Check::TimeLength),
);
/// How many triggers it takes from A to B.
pub static STEPS_TO_B: SettingDeclaration<WholeKind> = SettingDeclaration::new(
    generators::STEPS_TO_B,
    drift::MSG_STEPS_TO_B_LABEL,
    WholeKind::between(1, MAX_DRIFT_STEPS),
)
.defaulting_to(DEFAULT_STEPS_TO_B);
/// The path it takes between A and B, each shown as the file writes it; forward where left out.
pub static PATH: SettingDeclaration<ChoiceKind<DriftPath>> = SettingDeclaration::new(
    ClipSlotWords::DIRECTION,
    drift::MSG_DIRECTION_LABEL,
    ChoiceKind::named(&[]),
);
pub static VELOCITY: DriftVersions<WholeKind> = DriftVersions::of(
    [generators::A_VELOCITY, generators::B_VELOCITY],
    labels::MSG_DRIFT_VELOCITY_LABEL,
    WholeKind::between(-MAX_VELOCITY, MAX_VELOCITY),
);
pub static PROBABILITY: DriftVersions<WholeKind> = DriftVersions::of(
    [generators::A_PROBABILITY, generators::B_PROBABILITY],
    labels::MSG_DRIFT_PROBABILITY_LABEL,
    WholeKind::between(-MAX_PERCENT, MAX_PERCENT),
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
    CheckedKind::by(Check::DriftScaleName),
);
pub static SCALE_PROBABILITY: DriftVersions<WholeKind> = DriftVersions::of(
    [generators::A_SCALE_PROBABILITY, generators::B_SCALE_PROBABILITY],
    labels::MSG_DRIFT_SCALE_PROBABILITY_LABEL,
    WholeKind::between(MIN_PROBABILITY, MAX_PROBABILITY),
);
pub static ROOT: DriftVersions<CheckedKind<String>> = DriftVersions::of(
    [generators::A_ROOT, generators::B_ROOT],
    labels::MSG_DRIFT_ROOT_LABEL,
    CheckedKind::by(Check::DriftRoot),
);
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

/// How long one trigger lasts; None where the drift takes a bar.
pub fn every(drift: &GeneratorSettings) -> Option<BarsOrLength> {
    drift.own(&EVERY)?.length()
}

/// A drift with every setting at its default, for a drift a clip hears that the set does not hold.
pub fn drift_at_defaults() -> GeneratorSettings {
    GeneratorSettings::of_checked(generators::DRIFT, &Data::Map(Vec::new()))
}

/// A Drift's settings in its file's order, each value's A version and then each one's B; its page showing its Every,
/// Steps to B, Direction and Restart, then a row of each value's two versions, standing at its A version.
pub fn layout() -> ObjectLayout<GeneratorSettings> {
    let versions = [
        VELOCITY.entries(),
        PROBABILITY.entries(),
        DEGREE.entries(),
        DEGREE_RANDOM.entries(),
        SCALE.entries(),
        SCALE_PROBABILITY.entries(),
        ROOT.entries(),
        ROOT_PROBABILITY.entries(),
    ];
    let (a, b): (Vec<_>, Vec<_>) = versions.into_iter().map(|[a, b]| (a, b)).unzip();
    let mut shown = vec![EVERY.id(), STEPS_TO_B.id(), PATH.id(), RESTART.id()];
    shown.extend(a.iter().map(ObjectSetting::id));
    let mut entries = vec![
        ObjectSetting::of(&ENABLED),
        ObjectSetting::of(&EVERY),
        ObjectSetting::of(&STEPS_TO_B),
        ObjectSetting::of(&PATH),
    ];
    entries.extend(a.into_iter().chain(b));
    entries.push(ObjectSetting::of(&RESTART));
    ObjectLayout::filed(entries).tab(drift::MSG_LABEL, vec![(None, shown)])
}
