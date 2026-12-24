// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Timing generator's settings, each declared once and reached through its declaration (`timing.get(&RUSH_AMOUNT)`):
//! four parts, Rush, Drag, Shorten and Glide, each a row of steps lit or not, how long each step is, and how much a lit
//! step changes a note; and its layout, in its file's order, its page showing each part under its heading.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasSettings, ObjectLayout, ObjectSetting, SettingsTab};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::value_error::{NearestValueError, ValueError};
use llamatron_math::Rational;
use llamatron_strings::{errors, marks};

use crate::constants::tabs;
use crate::kinds::checked::{CheckedDataKind, CheckedKind};
use crate::objects::choices::time_lengths::time_choices;
use crate::objects::generators::constants::generators;
use crate::objects::generators::{
    enabled_entry, restart_entry, GeneratorSettings, GeneratorSettingsContext, RESTART,
};
use crate::schema::validation::{
    as_value_of, check_number, check_time_length, number, refused_unless, time_length,
    BarsOrLength, KnownNames,
};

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

pub const MSG_LABEL: &str = "Timing";
pub const MSG_CAPTION_WORD: &str = "timing";
pub const MSG_CHANGED_WORD: &str = "Timing";
pub const MSG_INFO: &str = "Plays chosen steps early, late, short or sliding.";
pub const MSG_TAB_LABEL: &str = "Timing";
pub const MSG_RUSH_HEADING: &str = "Rush";
pub const MSG_RUSH_STEP_LABEL: &str = "Rush step";
pub const MSG_RUSH_AMOUNT_LABEL: &str = "Rush amount";
pub const MSG_RUSH_STEPS_LABEL: &str = "Rush steps";
pub const MSG_RUSH_ROW_NAME: &str = "Rush";
pub const MSG_A_NOTE_STARTING_ON_A_STEP_THAT_IS_ON_PLAYS_EARLY_NOTE: &str =
    "a note starting on a step that is on plays early";
pub const MSG_DRAG_HEADING: &str = "Drag";
pub const MSG_DRAG_STEP_LABEL: &str = "Drag step";
pub const MSG_DRAG_AMOUNT_LABEL: &str = "Drag amount";
pub const MSG_DRAG_STEPS_LABEL: &str = "Drag steps";
pub const MSG_DRAG_ROW_NAME: &str = "Drag";
pub const MSG_A_NOTE_STARTING_ON_A_STEP_THAT_IS_ON_PLAYS_LATE_NOTE: &str =
    "a note starting on a step that is on plays late";
pub const MSG_SHORTEN_HEADING: &str = "Shorten";
pub const MSG_SHORTEN_STEP_LABEL: &str = "Shorten step";
pub const MSG_SHORTEN_AMOUNT_LABEL: &str = "Shorten amount";
pub const MSG_SHORTEN_STEPS_LABEL: &str = "Shorten steps";
pub const MSG_SHORTEN_ROW_NAME: &str = "Shorten";
pub const MSG_A_NOTE_STARTING_ON_A_STEP_THAT_IS_ON_PLAYS_SHORT_NOTE: &str =
    "a note starting on a step that is on plays short";
pub const MSG_GLIDE_HEADING: &str = "Glide";
pub const MSG_GLIDE_STEP_LABEL: &str = "Glide step";
pub const MSG_GLIDE_AMOUNT_LABEL: &str = "Glide amount";
pub const MSG_GLIDE_STEPS_LABEL: &str = "Glide steps";
pub const MSG_GLIDE_ROW_NAME: &str = "Glide";
pub const MSG_A_NOTE_STARTING_ON_A_STEP_THAT_IS_ON_GLIDES_INTO_THE_NEXT_NOTE_NOTE: &str =
    "a note starting on a step that is on glides into the next note";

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

/// A Timing part's settings: its row of steps, one flag a step, a lit step true (left out, none lit); how long each
/// step is, as written (left out, the pattern's step); and how many percent of its step a lit step changes a note by,
/// None for the Glide, whose amount is a length.
pub struct TimingPartSettings {
    pub steps: &'static Setting<CheckedDataKind>,
    pub step: &'static Setting<CheckedKind<String>>,
    pub percent: Option<&'static Setting<WholeKind>>,
}

impl TimingPart {
    /// The part's settings.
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

/// A part's row of steps as its row shows it: the word that its editor opens on ENTER.
fn steps_shown(_: &GeneratorSettings, _: &GeneratorSettingsContext) -> String {
    marks::MSG_CONFIGURE_STEPS.to_string()
}

/// A row of steps on or off, of a count within its bounds.
fn check_step_row(value: &Data, _names: Option<&dyn KnownNames>) -> Result<(), NearestValueError> {
    let counts = MIN_STEP_ROW as usize..=MAX_STEP_ROW as usize;
    let fits = value.as_list().is_some_and(|steps| {
        counts.contains(&steps.len()) && steps.iter().all(|step| matches!(step, Data::Bool(_)))
    });
    refused_unless(fits, errors::ERR_BAD_STEP_ROW, || as_value_of(value))
}

/// The length each step of a row lasts, as the file writes a length, such as 1/8; left out, the pattern's step.
const fn step_of(name: &'static str, label: &'static str) -> Setting<CheckedKind<String>> {
    Setting::optional(name, label, CheckedKind::by(check_time_length))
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
        .drawn(ControlKind::GAUGE)
}

pub static RUSH_STEPS: Setting<CheckedDataKind> =
    steps_of(generators::RUSH_STEPS, MSG_RUSH_STEPS_LABEL);
pub static RUSH_STEP: Setting<CheckedKind<String>> =
    step_of(generators::RUSH_STEP, MSG_RUSH_STEP_LABEL);
pub(crate) static RUSH_AMOUNT: Setting<WholeKind> = amount_of(
    generators::RUSH_AMOUNT,
    MSG_RUSH_AMOUNT_LABEL,
    (0, MAX_TIMING_AMOUNT),
    DEFAULT_RUSH_PERCENT,
);
pub static DRAG_STEPS: Setting<CheckedDataKind> =
    steps_of(generators::DRAG_STEPS, MSG_DRAG_STEPS_LABEL);
pub static DRAG_STEP: Setting<CheckedKind<String>> =
    step_of(generators::DRAG_STEP, MSG_DRAG_STEP_LABEL);
pub(crate) static DRAG_AMOUNT: Setting<WholeKind> = amount_of(
    generators::DRAG_AMOUNT,
    MSG_DRAG_AMOUNT_LABEL,
    (0, MAX_TIMING_AMOUNT),
    DEFAULT_DRAG_PERCENT,
);
pub static SHORTEN_STEPS: Setting<CheckedDataKind> =
    steps_of(generators::SHORTEN_STEPS, MSG_SHORTEN_STEPS_LABEL);
pub static SHORTEN_STEP: Setting<CheckedKind<String>> =
    step_of(generators::SHORTEN_STEP, MSG_SHORTEN_STEP_LABEL);
pub(crate) static SHORTEN_AMOUNT: Setting<WholeKind> = amount_of(
    generators::SHORTEN_AMOUNT,
    MSG_SHORTEN_AMOUNT_LABEL,
    (MIN_SHORTEN, MAX_SHORTEN),
    DEFAULT_SHORTEN_PERCENT,
);
pub static GLIDE_STEPS: Setting<CheckedDataKind> =
    steps_of(generators::GLIDE_STEPS, MSG_GLIDE_STEPS_LABEL);
pub static GLIDE_STEP: Setting<CheckedKind<String>> =
    step_of(generators::GLIDE_STEP, MSG_GLIDE_STEP_LABEL);
/// How far a lit Glide step glides, a length of a whole note, such as 1/32; a hundred and twenty-eighth where left out.
pub(crate) static GLIDE_AMOUNT: Setting<CheckedKind<String>> =
    Setting::new(generators::GLIDE_AMOUNT, MSG_GLIDE_AMOUNT_LABEL, CheckedKind::by(check_number))
        .defaulting_to(default_glide_amount);

fn default_glide_amount() -> String {
    DEFAULT_GLIDE_AMOUNT.to_string()
}

/// A part's row of steps, each lit or not; None where the Timing writes none.
pub fn part_steps(timing: &GeneratorSettings, part: TimingPart) -> Option<Vec<bool>> {
    let steps = timing.own(part.settings().steps)?;
    Some(steps.as_list()?.iter().map(Data::is_true).collect())
}

/// Stores a part's row of steps, or takes it out with None.
pub fn set_part_steps(
    timing: &mut GeneratorSettings,
    part: TimingPart,
    steps: Option<Vec<bool>>,
) -> Result<(), ValueError> {
    let listed = steps.map(|steps| Data::List(steps.into_iter().map(Data::Bool).collect()));
    timing.set(part.settings().steps, listed)
}

/// How long each step of a part's row is; None where the row plays its clip's pattern's step.
pub fn part_step(timing: &GeneratorSettings, part: TimingPart) -> Option<BarsOrLength> {
    time_length(&Data::text(&timing.own(part.settings().step)?)).ok()
}

/// How far a lit Glide step glides, a share of a whole note.
pub fn glide_amount(timing: &GeneratorSettings) -> Rational {
    let glided = |length: &str| number(&Data::text(length)).ok();
    glided(&timing.get(&GLIDE_AMOUNT)).or_else(|| glided(DEFAULT_GLIDE_AMOUNT)).unwrap_or_default()
}

/// How much of its step a lit Shorten, Rush or Drag step changes a note by, as a share; none for the Glide.
pub fn part_share(timing: &GeneratorSettings, part: TimingPart) -> Rational {
    let percent = part.settings().percent.map_or(0, |percent| timing.get(percent));
    Rational::new(i128::from(percent), PERCENT)
}

/// The lengths a part's step is chosen from, the one its row holds among them.
fn step_choices(timing: &GeneratorSettings, part: TimingPart) -> Vec<LabeledChoice> {
    time_choices(timing.own(part.settings().step).as_deref())
}

/// The lengths a Glide is chosen from.
fn glide_choices(_: &GeneratorSettings, _: &GeneratorSettingsContext) -> Vec<LabeledChoice> {
    let choice = |length: &&str| LabeledChoice::word(length, length.to_string());
    GLIDE_AMOUNTS.iter().map(choice).collect()
}

/// A Timing's settings in its file's order, each part's row, step and amount; its page showing its Restart over the
/// columns, and in them each part under its heading, its step and amount above its row.
pub(crate) fn layout() -> ObjectLayout<GeneratorSettings, GeneratorSettingsContext> {
    let parts = [
        (
            MSG_RUSH_HEADING,
            ObjectSetting::of(&RUSH_STEPS).shown_by(steps_shown),
            ObjectSetting::of(&RUSH_STEP)
                .offering(|timing, _| step_choices(timing, TimingPart::Rush))
                .none_labeled(marks::MSG_PATTERN_STEP_SHOWN),
            ObjectSetting::of(&RUSH_AMOUNT),
        ),
        (
            MSG_DRAG_HEADING,
            ObjectSetting::of(&DRAG_STEPS).shown_by(steps_shown),
            ObjectSetting::of(&DRAG_STEP)
                .offering(|timing, _| step_choices(timing, TimingPart::Drag))
                .none_labeled(marks::MSG_PATTERN_STEP_SHOWN),
            ObjectSetting::of(&DRAG_AMOUNT),
        ),
        (
            MSG_SHORTEN_HEADING,
            ObjectSetting::of(&SHORTEN_STEPS).shown_by(steps_shown),
            ObjectSetting::of(&SHORTEN_STEP)
                .offering(|timing, _| step_choices(timing, TimingPart::Shorten))
                .none_labeled(marks::MSG_PATTERN_STEP_SHOWN),
            ObjectSetting::of(&SHORTEN_AMOUNT),
        ),
        (
            MSG_GLIDE_HEADING,
            ObjectSetting::of(&GLIDE_STEPS).shown_by(steps_shown),
            ObjectSetting::of(&GLIDE_STEP)
                .offering(|timing, _| step_choices(timing, TimingPart::Glide))
                .none_labeled(marks::MSG_PATTERN_STEP_SHOWN),
            ObjectSetting::of(&GLIDE_AMOUNT).offering(glide_choices),
        ),
    ];
    let mut entries = vec![enabled_entry()];
    let mut columns = Vec::new();
    for (heading, steps, step, amount) in parts {
        columns.push((heading, vec![step.id(), amount.id(), steps.id()]));
        entries.extend([steps, step, amount]);
    }
    entries.push(restart_entry());
    let shown = SettingsTab { top: vec![RESTART.id()], ..SettingsTab::new(tabs::TIMING, columns) };
    ObjectLayout::filed(entries).with_tab(shown)
}
