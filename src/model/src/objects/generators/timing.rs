// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Timing generator's settings, each declared once and reached through its declaration (`timing.get(&RUSH_AMOUNT)`):
//! four parts, Rush, Drag, Shorten and Glide, each a row of steps lit or not, how long each step is, and how much a lit
//! step changes a note; and its layout, in its file's order, its page showing each part under its heading.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::ShownChoice;
use llamatron_core::editing::described::{HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_math::Rational;
use llamatron_strings::generator_texts::timing;

use crate::kinds::checked::{CheckedDataKind, CheckedKind};
use crate::objects::choices::time_lengths::time_choices;
use crate::objects::generators::constants::generators;
use crate::objects::generators::{GeneratorSettings, ENABLED, RESTART};
use crate::schema::tables::limits::{MAX_SHORTEN, MAX_TIMING_AMOUNT, MIN_SHORTEN};
use crate::schema::tables::settings::Check;
use crate::schema::validation::{number, time_length, BarsOrLength};

/// How many percent of its step a lit Shorten, Rush or Drag step changes a note by where the Timing names none.
const DEFAULT_SHORTEN_PERCENT: i64 = 70;
const DEFAULT_RUSH_PERCENT: i64 = 15;
const DEFAULT_DRAG_PERCENT: i64 = 20;
/// A share's whole, in percent.
const PERCENT: i128 = 100;
/// How far a lit Glide step glides where the Timing names none, and the lengths a page offers it from.
const DEFAULT_GLIDE_AMOUNT: &str = "1/128";
const GLIDE_AMOUNTS: [&str; 5] = ["1/256", DEFAULT_GLIDE_AMOUNT, "1/64", "1/32", "1/16"];

/// One of a Timing's four parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimingPart {
    Glide,
    Shorten,
    Rush,
    Drag,
}

impl TimingPart {
    /// The part's row of steps, one flag a step, a lit step true; left out, none lit.
    pub fn steps(self) -> &'static SettingDeclaration<CheckedDataKind> {
        match self {
            TimingPart::Glide => &GLIDE_STEPS,
            TimingPart::Shorten => &SHORTEN_STEPS,
            TimingPart::Rush => &RUSH_STEPS,
            TimingPart::Drag => &DRAG_STEPS,
        }
    }

    /// How long each step of the part's row is, as written; left out, the pattern's step.
    pub fn step(self) -> &'static SettingDeclaration<CheckedKind<String>> {
        match self {
            TimingPart::Glide => &GLIDE_STEP,
            TimingPart::Shorten => &SHORTEN_STEP,
            TimingPart::Rush => &RUSH_STEP,
            TimingPart::Drag => &DRAG_STEP,
        }
    }

    /// How many percent of its step a lit step changes a note by; None for the Glide, whose amount is a length.
    pub fn percent(self) -> Option<&'static SettingDeclaration<WholeKind>> {
        match self {
            TimingPart::Glide => None,
            TimingPart::Shorten => Some(&SHORTEN_AMOUNT),
            TimingPart::Rush => Some(&RUSH_AMOUNT),
            TimingPart::Drag => Some(&DRAG_AMOUNT),
        }
    }
}

/// A row of steps, each lit or not, held to the step row's check; left out, none lit.
const fn steps_of(name: &'static str, label: &'static str) -> SettingDeclaration<CheckedDataKind> {
    SettingDeclaration::optional(name, label, CheckedDataKind::by(Check::StepRow))
}

/// The length each step of a row lasts, as the file writes a length, such as 1/8; left out, the pattern's step.
const fn step_of(
    name: &'static str,
    label: &'static str,
) -> SettingDeclaration<CheckedKind<String>> {
    SettingDeclaration::optional(name, label, CheckedKind::by(Check::TimeLength))
}

/// How many percent of its step a lit step changes a note by, between its limits.
const fn amount_of(
    name: &'static str,
    label: &'static str,
    limits: (i64, i64),
    default: i64,
) -> SettingDeclaration<WholeKind> {
    SettingDeclaration::new(name, label, WholeKind::between(limits.0, limits.1))
        .defaulting_to(default)
}

pub static RUSH_STEPS: SettingDeclaration<CheckedDataKind> =
    steps_of(generators::RUSH_STEPS, timing::MSG_RUSH_STEPS_LABEL);
pub static RUSH_STEP: SettingDeclaration<CheckedKind<String>> =
    step_of(generators::RUSH_STEP, timing::MSG_RUSH_STEP_LABEL);
pub static RUSH_AMOUNT: SettingDeclaration<WholeKind> = amount_of(
    generators::RUSH_AMOUNT,
    timing::MSG_RUSH_AMOUNT_LABEL,
    (0, MAX_TIMING_AMOUNT),
    DEFAULT_RUSH_PERCENT,
);
pub static DRAG_STEPS: SettingDeclaration<CheckedDataKind> =
    steps_of(generators::DRAG_STEPS, timing::MSG_DRAG_STEPS_LABEL);
pub static DRAG_STEP: SettingDeclaration<CheckedKind<String>> =
    step_of(generators::DRAG_STEP, timing::MSG_DRAG_STEP_LABEL);
pub static DRAG_AMOUNT: SettingDeclaration<WholeKind> = amount_of(
    generators::DRAG_AMOUNT,
    timing::MSG_DRAG_AMOUNT_LABEL,
    (0, MAX_TIMING_AMOUNT),
    DEFAULT_DRAG_PERCENT,
);
pub static SHORTEN_STEPS: SettingDeclaration<CheckedDataKind> =
    steps_of(generators::SHORTEN_STEPS, timing::MSG_SHORTEN_STEPS_LABEL);
pub static SHORTEN_STEP: SettingDeclaration<CheckedKind<String>> =
    step_of(generators::SHORTEN_STEP, timing::MSG_SHORTEN_STEP_LABEL);
pub static SHORTEN_AMOUNT: SettingDeclaration<WholeKind> = amount_of(
    generators::SHORTEN_AMOUNT,
    timing::MSG_SHORTEN_AMOUNT_LABEL,
    (MIN_SHORTEN, MAX_SHORTEN),
    DEFAULT_SHORTEN_PERCENT,
);
pub static GLIDE_STEPS: SettingDeclaration<CheckedDataKind> =
    steps_of(generators::GLIDE_STEPS, timing::MSG_GLIDE_STEPS_LABEL);
pub static GLIDE_STEP: SettingDeclaration<CheckedKind<String>> =
    step_of(generators::GLIDE_STEP, timing::MSG_GLIDE_STEP_LABEL);
/// How far a lit Glide step glides, a length of a whole note, such as 1/32; a hundred and twenty-eighth where left out.
pub static GLIDE_AMOUNT: SettingDeclaration<CheckedKind<String>> = SettingDeclaration::new(
    generators::GLIDE_AMOUNT,
    timing::MSG_GLIDE_AMOUNT_LABEL,
    CheckedKind::by(Check::Glide),
)
.defaulting_to(default_glide_amount);

fn default_glide_amount() -> String {
    DEFAULT_GLIDE_AMOUNT.to_string()
}

/// A part's row of steps, each lit or not; None where the Timing writes none.
pub fn part_steps(timing: &GeneratorSettings, part: TimingPart) -> Option<Vec<bool>> {
    let steps = timing.own(part.steps())?;
    Some(steps.as_list()?.iter().map(Data::is_true).collect())
}

/// Stores a part's row of steps, or takes it out with None.
pub fn set_part_steps(
    timing: &mut GeneratorSettings,
    part: TimingPart,
    steps: Option<Vec<bool>>,
) -> Result<(), Refusal> {
    let listed = steps.map(|steps| Data::List(steps.into_iter().map(Data::Bool).collect()));
    timing.set(part.steps(), listed)
}

/// How long each step of a part's row is; None where the row plays its clip's pattern's step.
pub fn part_step(timing: &GeneratorSettings, part: TimingPart) -> Option<BarsOrLength> {
    time_length(&Data::text(&timing.own(part.step())?)).ok()
}

/// How far a lit Glide step glides, a share of a whole note.
pub fn glide_amount(timing: &GeneratorSettings) -> Rational {
    let glided = |length: &str| number(&Data::text(length)).ok();
    glided(&timing.get(&GLIDE_AMOUNT)).or_else(|| glided(DEFAULT_GLIDE_AMOUNT)).unwrap_or_default()
}

/// How much of its step a lit Shorten, Rush or Drag step changes a note by, as a share; none for the Glide.
pub fn part_share(timing: &GeneratorSettings, part: TimingPart) -> Rational {
    let percent = part.percent().map_or(0, |percent| timing.get(percent));
    Rational::new(i128::from(percent), PERCENT)
}

/// The lengths a part's step is chosen from, the one its row holds among them.
fn step_choices(timing: &GeneratorSettings, part: TimingPart) -> Vec<ShownChoice> {
    time_choices(timing.own(part.step()).as_deref())
}

/// The lengths a Glide is chosen from.
fn glide_choices(_: &GeneratorSettings, _: &()) -> Vec<ShownChoice> {
    let choice = |length: &&str| ShownChoice {
        value: PlainValue::Text(length.to_string()),
        shown: length.to_string(),
    };
    GLIDE_AMOUNTS.iter().map(choice).collect()
}

/// A Timing's settings in its file's order, each part's row, step and amount; its page showing its Restart, then each
/// part under its heading, its step and amount above its row.
pub fn layout() -> ObjectLayout<GeneratorSettings> {
    let parts = [
        (
            timing::MSG_RUSH_HEADING,
            ObjectSetting::of(&RUSH_STEPS),
            ObjectSetting::of(&RUSH_STEP).offering(|timing: &GeneratorSettings, _: &()| {
                step_choices(timing, TimingPart::Rush)
            }),
            ObjectSetting::of(&RUSH_AMOUNT),
        ),
        (
            timing::MSG_DRAG_HEADING,
            ObjectSetting::of(&DRAG_STEPS),
            ObjectSetting::of(&DRAG_STEP).offering(|timing: &GeneratorSettings, _: &()| {
                step_choices(timing, TimingPart::Drag)
            }),
            ObjectSetting::of(&DRAG_AMOUNT),
        ),
        (
            timing::MSG_SHORTEN_HEADING,
            ObjectSetting::of(&SHORTEN_STEPS),
            ObjectSetting::of(&SHORTEN_STEP).offering(|timing: &GeneratorSettings, _: &()| {
                step_choices(timing, TimingPart::Shorten)
            }),
            ObjectSetting::of(&SHORTEN_AMOUNT),
        ),
        (
            timing::MSG_GLIDE_HEADING,
            ObjectSetting::of(&GLIDE_STEPS),
            ObjectSetting::of(&GLIDE_STEP).offering(|timing: &GeneratorSettings, _: &()| {
                step_choices(timing, TimingPart::Glide)
            }),
            ObjectSetting::of(&GLIDE_AMOUNT).offering(glide_choices),
        ),
    ];
    let mut entries = vec![ObjectSetting::of(&ENABLED)];
    let mut columns = vec![(None, vec![RESTART.id()])];
    for (heading, steps, step, amount) in parts {
        columns.push((Some(heading), vec![step.id(), amount.id(), steps.id()]));
        entries.extend([steps, step, amount]);
    }
    entries.push(ObjectSetting::of(&RESTART));
    ObjectLayout::filed(entries).tab(timing::MSG_TAB_LABEL, columns)
}
