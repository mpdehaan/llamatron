// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of the four generators of the tab Timing, Rush, Drag, Shorten and Glide, each declared once and reached
//! through its declaration (`rush.get(&RUSH_AMOUNT)`): a row of steps lit or not, how long each step is, and how much a
//! lit step changes a note; and the one layout of the four.

use std::ops::RangeInclusive;

use llamatron_core::data::Data;
use llamatron_core::editing::column::{ColumnHeading, PlacedColumn};
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasSettings, ObjectLayout, ObjectSetting, SettingsTab};
use llamatron_core::editing::kinds::listed_rational::ListedRationalKind;
use llamatron_core::editing::kinds::time::{Time, TimeKind};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::value::ValueAccess;
use llamatron_core::editing::value_error::NearestValueError;
#[cfg(any(test, feature = "testing"))]
use llamatron_core::editing::value_error::ValueError;
use llamatron_math::Rational;
use llamatron_strings::{errors, labels, marks};

use crate::constants::tabs;
use crate::kinds::checked::CheckedDataKind;
use crate::objects::generators::constants::generators;
use crate::objects::generators::{
    enabled_entry, GeneratorSettings, GeneratorSettingsContext, ENABLED,
};
use crate::objects::step_count::resized;
use crate::schema::validation::{as_value_of, refused_unless, KnownNames};

/// The first step a timing generator's step rows name.
pub const MIN_STEP_ROW: i64 = 1;
/// The last step a timing generator's step rows name.
pub const MAX_STEP_ROW: i64 = 16;
/// The most a timing generator rushes or drags a step, as a percent.
const MAX_TIMING_AMOUNT: i64 = 50;
/// The least of a note's length a timing generator leaves, as a percent.
const MIN_SHORTEN: i64 = 10;
/// The most of a note's length a timing generator leaves, as a percent.
const MAX_SHORTEN: i64 = 95;

pub const MSG_TAB_LABEL: &str = "Timing";
pub const MSG_STEP_LENGTH_LABEL: &str = "Step length";
pub const MSG_AMOUNT_LABEL: &str = "Amount";
pub const MSG_RUSH_HEADING: &str = "Rush";
pub const MSG_RUSH_STEP_LABEL: &str = "Rush step length";
pub const MSG_RUSH_AMOUNT_LABEL: &str = "Rush amount";
pub const MSG_RUSH_STEPS_LABEL: &str = "Rush steps";
pub const MSG_DRAG_HEADING: &str = "Drag";
pub const MSG_DRAG_STEP_LABEL: &str = "Drag step length";
pub const MSG_DRAG_AMOUNT_LABEL: &str = "Drag amount";
pub const MSG_DRAG_STEPS_LABEL: &str = "Drag steps";
pub const MSG_SHORTEN_HEADING: &str = "Shorten";
pub const MSG_SHORTEN_STEP_LABEL: &str = "Shorten step length";
pub const MSG_SHORTEN_AMOUNT_LABEL: &str = "Shorten amount";
pub const MSG_SHORTEN_STEPS_LABEL: &str = "Shorten steps";
pub const MSG_GLIDE_HEADING: &str = "Glide";
pub const MSG_GLIDE_STEP_LABEL: &str = "Glide step length";
pub const MSG_GLIDE_AMOUNT_LABEL: &str = "Glide amount";
pub const MSG_GLIDE_STEPS_LABEL: &str = "Glide steps";

pub(crate) const NEW_ROW_STEPS: usize = 4;
/// A new step is off.
const NEW_STEP: bool = false;

/// How many percent of its step a lit Shorten, Rush or Drag step changes a note by where the Timing names none.
const DEFAULT_SHORTEN_PERCENT: i64 = 70;
const DEFAULT_RUSH_PERCENT: i64 = 15;
const DEFAULT_DRAG_PERCENT: i64 = 20;
/// A share's whole, in percent.
const PERCENT: i128 = 100;
/// How far a lit Glide step glides where the Timing names none, and the lengths a page offers it from.
const DEFAULT_GLIDE_AMOUNT: Rational = Rational::from_lowest_terms(1, 128);
const GLIDE_AMOUNTS: [Rational; 5] = [
    Rational::from_lowest_terms(1, 256),
    DEFAULT_GLIDE_AMOUNT,
    Rational::from_lowest_terms(1, 64),
    Rational::from_lowest_terms(1, 32),
    Rational::from_lowest_terms(1, 16),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TimingPart {
    Glide,
    Shorten,
    Rush,
    Drag,
}

/// `steps` is a flag a step, true where the step is lit, and with none written no step is lit. With no `step` written, a
/// step is as long as the pattern's. `percent` is None for the Glide, whose amount is a length.
pub struct TimingPartSettings {
    pub steps: &'static Setting<CheckedDataKind>,
    pub step: &'static Setting<TimeKind>,
    pub percent: Option<&'static Setting<WholeKind>>,
}

impl TimingPart {
    /// The word that a set's file writes the part's generator as.
    pub(crate) const fn word(self) -> &'static str {
        match self {
            TimingPart::Glide => generators::GLIDE,
            TimingPart::Shorten => generators::SHORTEN,
            TimingPart::Rush => generators::RUSH,
            TimingPart::Drag => generators::DRAG,
        }
    }

    pub fn settings(self) -> TimingPartSettings {
        let (steps, step, percent) = match self {
            TimingPart::Glide => (&GLIDE_STEPS, &GLIDE_STEP, None),
            TimingPart::Shorten => (&SHORTEN_STEPS, &SHORTEN_STEP, Some(&SHORTEN_AMOUNT)),
            TimingPart::Rush => (&RUSH_STEPS, &RUSH_STEP, Some(&RUSH_AMOUNT)),
            TimingPart::Drag => (&DRAG_STEPS, &DRAG_STEP, Some(&DRAG_AMOUNT)),
        };
        TimingPartSettings { steps, step, percent }
    }
}

/// A row of steps, each lit or not, held to the step row's check; left out, none lit.
const fn steps_of(name: &'static str, label: &'static str) -> Setting<CheckedDataKind> {
    Setting::optional(name, label, CheckedDataKind::by(check_step_row))
        .drawn(ControlKind::OwnEditor)
}

/// The count of a row's steps. A longer row has new steps at its end, off; a shorter one loses its last.
fn step_count(steps: &'static Setting<CheckedDataKind>) -> ValueAccess<GeneratorSettings> {
    let count = |steps: Vec<bool>| steps.len() as i64;
    ValueAccess::of(
        move |timing: &GeneratorSettings| {
            timing.own(steps).map(|own| count(shown_steps(Some(&own))))
        },
        move |timing, set: Option<i64>| {
            let shown = shown_steps(timing.own(steps).as_ref());
            let limits = (MIN_STEP_ROW, MAX_STEP_ROW);
            timing.set(steps, set.map(|set| steps_data(resized(shown, set, limits, NEW_STEP))))
        },
        move |timing| count(shown_steps(timing.own(steps).as_ref())),
    )
}

fn step_counts(_: &GeneratorSettings, _: &GeneratorSettingsContext) -> RangeInclusive<i64> {
    MIN_STEP_ROW..=MAX_STEP_ROW
}

/// A row of steps on or off, of a count within its bounds.
fn check_step_row(value: &Data, _names: Option<&dyn KnownNames>) -> Result<(), NearestValueError> {
    let counts = MIN_STEP_ROW as usize..=MAX_STEP_ROW as usize;
    let fits = value.as_list().is_some_and(|steps| {
        counts.contains(&steps.len()) && steps.iter().all(|step| matches!(step, Data::Bool(_)))
    });
    refused_unless(fits, errors::ERR_BAD_STEP_ROW, || as_value_of(value))
}

/// The length each step of a row lasts, such as 1/8, or a count of bars; left out, the pattern's step.
const fn step_of(name: &'static str, label: &'static str) -> Setting<TimeKind> {
    Setting::optional(name, label, TimeKind).short(MSG_STEP_LENGTH_LABEL)
}

/// How many percent of its step a lit step changes a note by, between its limits, drawn as a gauge.
const fn amount_of(
    name: &'static str,
    label: &'static str,
    limits: (i64, i64),
    default: i64,
) -> Setting<WholeKind> {
    Setting::new(name, label, WholeKind::between(limits.0, limits.1))
        .defaulting_to(default)
        .short(MSG_AMOUNT_LABEL)
        .drawn(ControlKind::GAUGE)
}

pub static RUSH_STEPS: Setting<CheckedDataKind> =
    steps_of(generators::RUSH_STEPS, MSG_RUSH_STEPS_LABEL);
pub static RUSH_STEP: Setting<TimeKind> = step_of(generators::RUSH_STEP, MSG_RUSH_STEP_LABEL);
pub(crate) static RUSH_AMOUNT: Setting<WholeKind> = amount_of(
    generators::RUSH_AMOUNT,
    MSG_RUSH_AMOUNT_LABEL,
    (0, MAX_TIMING_AMOUNT),
    DEFAULT_RUSH_PERCENT,
);
pub static DRAG_STEPS: Setting<CheckedDataKind> =
    steps_of(generators::DRAG_STEPS, MSG_DRAG_STEPS_LABEL);
pub static DRAG_STEP: Setting<TimeKind> = step_of(generators::DRAG_STEP, MSG_DRAG_STEP_LABEL);
pub(crate) static DRAG_AMOUNT: Setting<WholeKind> = amount_of(
    generators::DRAG_AMOUNT,
    MSG_DRAG_AMOUNT_LABEL,
    (0, MAX_TIMING_AMOUNT),
    DEFAULT_DRAG_PERCENT,
);
pub static SHORTEN_STEPS: Setting<CheckedDataKind> =
    steps_of(generators::SHORTEN_STEPS, MSG_SHORTEN_STEPS_LABEL);
pub static SHORTEN_STEP: Setting<TimeKind> =
    step_of(generators::SHORTEN_STEP, MSG_SHORTEN_STEP_LABEL);
pub(crate) static SHORTEN_AMOUNT: Setting<WholeKind> = amount_of(
    generators::SHORTEN_AMOUNT,
    MSG_SHORTEN_AMOUNT_LABEL,
    (MIN_SHORTEN, MAX_SHORTEN),
    DEFAULT_SHORTEN_PERCENT,
);
pub static GLIDE_STEPS: Setting<CheckedDataKind> =
    steps_of(generators::GLIDE_STEPS, MSG_GLIDE_STEPS_LABEL);
pub static GLIDE_STEP: Setting<TimeKind> = step_of(generators::GLIDE_STEP, MSG_GLIDE_STEP_LABEL);
/// How far a lit Glide step glides, a length of a whole note, such as 1/32; a hundred and twenty-eighth where left out.
pub(crate) static GLIDE_AMOUNT: Setting<ListedRationalKind> = Setting::new(
    generators::GLIDE_AMOUNT,
    MSG_GLIDE_AMOUNT_LABEL,
    ListedRationalKind::shown_by(glide_amounts, |length| length.to_string()),
)
.defaulting_to(DEFAULT_GLIDE_AMOUNT)
.short(MSG_AMOUNT_LABEL);

/// The lengths a Glide is chosen from.
fn glide_amounts() -> &'static [Rational] {
    &GLIDE_AMOUNTS
}

pub fn part_steps(timing: &GeneratorSettings, part: TimingPart) -> Option<Vec<bool>> {
    timing.own(part.settings().steps).as_ref().map(steps_in)
}

fn steps_in(row: &Data) -> Vec<bool> {
    row.items().iter().map(Data::is_true).collect()
}

/// The steps of a row as its data has them; where it has none, those of a new row.
pub(crate) fn shown_steps(row: Option<&Data>) -> Vec<bool> {
    row.map_or_else(|| vec![NEW_STEP; NEW_ROW_STEPS], steps_in)
}

/// A row's steps as its data has them.
pub(crate) fn steps_data(steps: Vec<bool>) -> Data {
    Data::List(steps.into_iter().map(Data::Bool).collect())
}

/// Stores a part's row of steps, or takes it out with None.
#[cfg(any(test, feature = "testing"))]
pub fn set_part_steps(
    timing: &mut GeneratorSettings,
    part: TimingPart,
    steps: Option<Vec<bool>>,
) -> Result<(), ValueError> {
    timing.set(part.settings().steps, steps.map(steps_data))
}

/// How long each step of a part's row is; None where the row plays its clip's pattern's step.
pub fn part_step(timing: &GeneratorSettings, part: TimingPart) -> Option<Time> {
    timing.own(part.settings().step)
}

/// How far a lit Glide step glides, a share of a whole note.
pub fn glide_amount(timing: &GeneratorSettings) -> Rational {
    timing.get(&GLIDE_AMOUNT)
}

/// How much of its step a lit Shorten, Rush or Drag step changes a note by, as a share; none for the Glide.
pub fn part_share(timing: &GeneratorSettings, part: TimingPart) -> Rational {
    let percent = part.settings().percent.map_or(0, |percent| timing.get(percent));
    Rational::new(i128::from(percent), PERCENT)
}

type TimingSetting = ObjectSetting<GeneratorSettings, GeneratorSettingsContext>;
type TimingLayout = ObjectLayout<GeneratorSettings, GeneratorSettingsContext>;

pub(crate) fn rush_layout() -> TimingLayout {
    let amount = ObjectSetting::of(&RUSH_AMOUNT);
    layout_of_part(MSG_RUSH_HEADING, &RUSH_STEPS, &RUSH_STEP, amount)
}

pub(crate) fn drag_layout() -> TimingLayout {
    let amount = ObjectSetting::of(&DRAG_AMOUNT);
    layout_of_part(MSG_DRAG_HEADING, &DRAG_STEPS, &DRAG_STEP, amount)
}

pub(crate) fn shorten_layout() -> TimingLayout {
    let amount = ObjectSetting::of(&SHORTEN_AMOUNT);
    layout_of_part(MSG_SHORTEN_HEADING, &SHORTEN_STEPS, &SHORTEN_STEP, amount)
}

pub(crate) fn glide_layout() -> TimingLayout {
    let amount = ObjectSetting::of(&GLIDE_AMOUNT);
    layout_of_part(MSG_GLIDE_HEADING, &GLIDE_STEPS, &GLIDE_STEP, amount)
}

/// A part's settings are in one box of the tab that the four parts share, with the switch of the part in its heading.
fn layout_of_part(
    heading: &str,
    steps: &'static Setting<CheckedDataKind>,
    step: &'static Setting<TimeKind>,
    amount: TimingSetting,
) -> TimingLayout {
    let count = ObjectSetting::with_access(steps, move || step_count(steps))
        .again()
        .labeled(labels::MSG_STEPS_SHORT_LABEL)
        .drawn(ControlKind::Stepped)
        .ranged(step_counts);
    let steps = ObjectSetting::of(steps);
    let step = ObjectSetting::of(step).none_labeled(marks::MSG_PATTERN_STEP_SHOWN);
    let placed = vec![step.id(), amount.id(), count.id(), steps.id()];
    let column = PlacedColumn::new(ColumnHeading::Own(heading.to_string()), placed);
    ObjectLayout::filed(vec![enabled_entry(), steps, count, step, amount]).with_tab(SettingsTab {
        column_groups: vec![vec![column.with_switch(&ENABLED)]],
        ..SettingsTab::new(tabs::TIMING, Vec::new())
    })
}
