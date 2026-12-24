// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of a draw, each declared once, in the file's order: the order it takes its slots in, its slots, the
//! lowest and highest value a slot may hold, and whether a step's condition draws again.

use std::ops::RangeInclusive;

use llamatron_core::editing::described::{HasSettings as _, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kind::ValueKind as _;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::optional_list::OptionalListKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::value::ValueAccess;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::{errors, labels};

use crate::constants::tabs;
use crate::file::constants::file_format::{DrawDirectionWords, DrawWords, StepDirectionWords};
use crate::objects::choices::step_direction::StepDirection;
use crate::objects::song::Draw;

/// The lowest value a draw's slot holds.
const MIN_DRAW_VALUE: i64 = -99;
/// The highest value a draw's slot holds.
const MAX_DRAW_VALUE: i64 = 99;
/// The fewest slots a draw has.
pub const MIN_DRAW_SLOTS: i64 = 1;
/// The most slots a draw has.
pub const MAX_DRAW_SLOTS: i64 = 64;

/// The order a draw takes its slots in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawDirection {
    /// In the order a pattern's steps would play in that direction.
    Walk(StepDirection),
    /// Each filled slot once, in a random order, before any again.
    Serial,
    /// Any filled slot, each time.
    Any,
}

impl ClosedSet for DrawDirection {
    const ALL: &'static [DrawDirection] = &[
        DrawDirection::Walk(StepDirection::Forward),
        DrawDirection::Walk(StepDirection::ReverseA),
        DrawDirection::Walk(StepDirection::ReverseB),
        DrawDirection::Walk(StepDirection::Alternate),
        DrawDirection::Walk(StepDirection::Pendulum),
        DrawDirection::Walk(StepDirection::Random),
        DrawDirection::Walk(StepDirection::Brownian),
        DrawDirection::Walk(StepDirection::Eitherway),
        DrawDirection::Serial,
        DrawDirection::Any,
    ];
    const WORDS: &'static [&'static str] = &[
        StepDirectionWords::FORWARD,
        StepDirectionWords::REVERSE_A,
        StepDirectionWords::REVERSE_B,
        StepDirectionWords::ALTERNATE,
        StepDirectionWords::PENDULUM,
        StepDirectionWords::RANDOM,
        StepDirectionWords::BROWNIAN,
        StepDirectionWords::EITHERWAY,
        DrawDirectionWords::SERIAL,
        DrawDirectionWords::ANY,
    ];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// The order the draw takes its slots in, forward where it is left out.
pub static DIRECTION: Setting<ChoiceKind<DrawDirection>> =
    Setting::new(DrawWords::DIRECTION, labels::MSG_DRAW_DIRECTION_LABEL, ChoiceKind::as_written())
        .error_text(errors::ERR_BAD_DRAW_DIRECTION);
/// The draw's slots, each a value or blank. A draw that leaves them out holds none.
pub static SLOTS: Setting<OptionalListKind<WholeKind>> = Setting::optional(
    DrawWords::SLOTS,
    labels::MSG_DRAW_SLOTS_LABEL,
    OptionalListKind::counted(
        WholeKind::between(MIN_DRAW_VALUE, MAX_DRAW_VALUE),
        (MIN_DRAW_SLOTS as usize, MAX_DRAW_SLOTS as usize),
    ),
)
.error_text(errors::ERR_BAD_DRAW_SLOTS);
/// The lowest value a slot may hold.
pub static LOWEST: Setting<WholeKind> = Setting::new(
    DrawWords::VALUE_MIN,
    labels::MSG_DRAW_VALUE_MIN_LABEL,
    WholeKind::between(MIN_DRAW_VALUE, MAX_DRAW_VALUE),
)
.defaulting_to(MIN_DRAW_VALUE);
/// The highest value a slot may hold.
pub static HIGHEST: Setting<WholeKind> = Setting::new(
    DrawWords::VALUE_MAX,
    labels::MSG_DRAW_VALUE_MAX_LABEL,
    WholeKind::between(MIN_DRAW_VALUE, MAX_DRAW_VALUE),
)
.defaulting_to(MAX_DRAW_VALUE);
/// Whether a step's condition draws again.
pub static CONDITIONS_REDRAW: Setting<FlagKind> =
    Setting::new(DrawWords::CONDITIONS_REDRAW, labels::MSG_DRAW_CONDITIONS_REDRAW_LABEL, FlagKind)
        .error_text(errors::ERR_DRAW_CONDITIONS_REDRAW_NOT_TRUE_OR_FALSE);

/// How many blank slots a draw that holds none starts with.
pub(crate) const STARTING_SLOTS: usize = 8;

/// The slots shown as their count: the draw's own count, set by adding blank slots at the end or taking the last
/// away, and the count of the slots it starts with where it holds none.
fn slot_count() -> ValueAccess<Draw> {
    ValueAccess::of(
        |draw: &Draw| draw.own(&SLOTS).map(|slots| slots.len() as i64),
        Draw::set_slot_count,
        |draw: &Draw| draw.slots().len() as i64,
    )
}

/// The counts of slots a draw takes.
fn slot_counts(_draw: &Draw, _around: &()) -> RangeInclusive<i64> {
    MIN_DRAW_SLOTS..=MAX_DRAW_SLOTS
}

/// The slots' own values, each a number or blank, the blank slots a draw starts with where it has none of its own.
fn slot_values() -> ValueAccess<Draw> {
    let plain = |slots: Vec<Option<i64>>| SLOTS.kind().to_plain(&slots);
    ValueAccess::plain(
        move |draw: &Draw| draw.own(&SLOTS).map_or(PlainValue::Nothing, plain),
        |draw, values| draw.set(&SLOTS, SLOTS.kind().value_of(values)),
        move |draw| plain(draw.slots()),
    )
}

/// The setting of the slots' own values, which the editor of its slots on a draw's page changes, beside the setting
/// that shows their count.
pub fn slot_values_setting() -> SettingId {
    SLOTS.id().again()
}

/// A draw's settings in the file's order, which is the order its page's one tab shows them in, above the row of its
/// slots, whose values no field shows.
pub(crate) fn draw_layout() -> ObjectLayout<Draw> {
    let fields =
        vec![DIRECTION.id(), SLOTS.id(), LOWEST.id(), HIGHEST.id(), CONDITIONS_REDRAW.id()];
    let filed = vec![
        ObjectSetting::of(&DIRECTION),
        ObjectSetting::with_access(&SLOTS, slot_count).ranged(slot_counts),
        ObjectSetting::with_access(&SLOTS, slot_values).again(),
        ObjectSetting::of(&LOWEST),
        ObjectSetting::of(&HIGHEST),
        ObjectSetting::of(&CONDITIONS_REDRAW),
    ];
    ObjectLayout::filed(filed).tab(tabs::DRAW, vec![(labels::MSG_SLOTS_HEADING, fields)])
}
