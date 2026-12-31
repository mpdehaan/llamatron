// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Arp generator's settings, each declared once and reached through its declaration (`arp.get(&ORDER)`): the step
//! each note lasts, the order it plays a chord's notes in, how many octaves it climbs and when, and the offsets that
//! move each note along the scale; and its layout, in its file's order.

use std::ops::RangeInclusive;

use llamatron_core::editing::column::{ColumnHeading, PlacedColumn};
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{
    HasSettings as _, ObjectLayout, ObjectSetting, SettingsTab,
};
use llamatron_core::editing::kind::ValueKind as _;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::optional_list::OptionalListKind;
use llamatron_core::editing::kinds::time::TimeKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::value::ValueAccess;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::{errors, labels, marks};

use crate::constants::tabs;
use crate::file::constants::file_format::{StepOrderWords, StrumDirectionWords};
use crate::objects::generators::constants::generators;
use crate::objects::generators::{
    enabled_entry, GeneratorSettings, GeneratorSettingsContext, ENABLED,
};
use crate::objects::step_count::resized;

/// The most octaves an arpeggio climbs.
const MAX_OCTAVE_RANGE: i64 = 4;

pub const MSG_TAB_LABEL: &str = "Arp";
pub const MSG_STEP_LABEL: &str = "Step";
pub const MSG_ORDER_LABEL: &str = "Order";
pub const MSG_OCTAVE_RANGE_LABEL: &str = "Octave range";
pub const MSG_OCTAVE_JUMP_LABEL: &str = "Octave jump";
pub const MSG_OFFSETS_LABEL: &str = "Offsets";
pub const MSG_OFFSET_STEPS_LABEL: &str = "Offset steps";
pub const MSG_OFFSET_LABEL: &str = "Offset";
pub const MSG_AFTER_CHORD_NAME: &str = "after chord";
pub const MSG_AFTER_EACH_NOTE_NAME: &str = "after each note";

/// The order an Arp plays a chord's notes in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArpOrder {
    Up,
    Down,
    UpDown,
    DownUp,
    Random,
}

impl ClosedSet for ArpOrder {
    const ALL: &'static [ArpOrder] =
        &[ArpOrder::Up, ArpOrder::Down, ArpOrder::UpDown, ArpOrder::DownUp, ArpOrder::Random];
    const WORDS: &'static [&'static str] = &[
        generators::UP,
        generators::DOWN,
        generators::UP_DOWN,
        StrumDirectionWords::DOWN_UP,
        StepOrderWords::RANDOM,
    ];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// When an Arp climbs to its next octave: after the whole chord, or after each note.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OctaveJump {
    AfterChord,
    AfterEachNote,
}

impl ClosedSet for OctaveJump {
    const ALL: &'static [OctaveJump] = &[OctaveJump::AfterChord, OctaveJump::AfterEachNote];
    const WORDS: &'static [&'static str] = &[generators::AFTER_CHORD, generators::AFTER_EACH_NOTE];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// Each octave jump's word and the name a page shows it by.
static OCTAVE_JUMP_NAMES: &[(&str, &str)] = &[
    (generators::AFTER_CHORD, MSG_AFTER_CHORD_NAME),
    (generators::AFTER_EACH_NOTE, MSG_AFTER_EACH_NOTE_NAME),
];

/// How many octaves an Arp climbs where it names none.
const DEFAULT_OCTAVE_RANGE: i64 = 1;

/// The fewest and the most steps that offsets have, and how many they start with, every one 0.
pub(crate) const FEWEST_OFFSET_STEPS: usize = 1;
pub(crate) const MOST_OFFSET_STEPS: usize = 16;
const NEW_OFFSET_STEPS: usize = 8;
/// The most notes of the scale that an offset moves a note up or down.
pub const MOST_OFFSET: i64 = 24;

/// The step each note lasts, a length such as 1/16 or a count of bars; left out, the pattern's step.
pub static STEP: Setting<TimeKind> = Setting::optional(generators::STEP, MSG_STEP_LABEL, TimeKind);
/// The order it plays a chord's notes in, each shown as the file writes it; up where left out.
pub static ORDER: Setting<ChoiceKind<ArpOrder>> =
    Setting::new(generators::ORDER, MSG_ORDER_LABEL, ChoiceKind::named(&[]));
pub static OCTAVE_RANGE: Setting<WholeKind> = Setting::new(
    generators::OCTAVE_RANGE,
    MSG_OCTAVE_RANGE_LABEL,
    WholeKind::between(DEFAULT_OCTAVE_RANGE, MAX_OCTAVE_RANGE),
)
.defaulting_to(DEFAULT_OCTAVE_RANGE);
pub static OCTAVE_JUMP: Setting<ChoiceKind<OctaveJump>> = Setting::new(
    generators::OCTAVE_JUMP,
    MSG_OCTAVE_JUMP_LABEL,
    ChoiceKind::named(OCTAVE_JUMP_NAMES),
);
/// Whether the offsets move the notes.
pub static OFFSETS_ENABLED: Setting<FlagKind> =
    Setting::new(generators::OFFSETS_ENABLED, MSG_OFFSETS_LABEL, FlagKind);
/// How far each step's note is moved along the scale, one offset a step, a blank step silent.
pub static OFFSETS: Setting<OptionalListKind<WholeKind>> = Setting::optional(
    generators::OFFSETS,
    MSG_OFFSET_STEPS_LABEL,
    OptionalListKind::counted(
        WholeKind::between(-MOST_OFFSET, MOST_OFFSET),
        (FEWEST_OFFSET_STEPS, MOST_OFFSET_STEPS),
    ),
)
.error_text(errors::ERR_BAD_VALUE)
.drawn(ControlKind::OwnEditor);

type ArpSetting = ObjectSetting<GeneratorSettings, GeneratorSettingsContext>;

fn shown_offsets(arp: &GeneratorSettings) -> Vec<Option<i64>> {
    arp.own(&OFFSETS).unwrap_or_else(|| vec![Some(0); NEW_OFFSET_STEPS])
}

fn offset_steps() -> ValueAccess<GeneratorSettings> {
    let plain = |steps: Vec<Option<i64>>| OFFSETS.kind().to_plain(&steps);
    ValueAccess::plain(
        move |arp: &GeneratorSettings| arp.own(&OFFSETS).map_or(PlainValue::Nothing, plain),
        |arp, steps| arp.set(&OFFSETS, OFFSETS.kind().value_of(steps)),
        move |arp| plain(shown_offsets(arp)),
    )
}

/// The count of the offsets' steps. A longer row has new steps of 0 at its end; a shorter one loses its last.
fn offset_count() -> ValueAccess<GeneratorSettings> {
    ValueAccess::of(
        |arp: &GeneratorSettings| arp.own(&OFFSETS).map(|steps| steps.len() as i64),
        |arp, set: Option<i64>| {
            let limits = (FEWEST_OFFSET_STEPS as i64, MOST_OFFSET_STEPS as i64);
            let steps = set.map(|set| resized(shown_offsets(arp), set, limits, Some(0)));
            arp.set(&OFFSETS, steps)
        },
        |arp| shown_offsets(arp).len() as i64,
    )
}

fn offset_counts(_: &GeneratorSettings, _: &GeneratorSettingsContext) -> RangeInclusive<i64> {
    FEWEST_OFFSET_STEPS as i64..=MOST_OFFSET_STEPS as i64
}

pub(crate) fn layout() -> ObjectLayout<GeneratorSettings, GeneratorSettingsContext> {
    let notes: Vec<ArpSetting> = vec![
        ObjectSetting::of(&STEP).none_labeled(marks::MSG_PATTERN_STEP_SHOWN),
        ObjectSetting::of(&ORDER),
        ObjectSetting::of(&OCTAVE_RANGE),
        ObjectSetting::of(&OCTAVE_JUMP),
    ];
    let offsets: Vec<ArpSetting> = vec![
        ObjectSetting::with_access(&OFFSETS, offset_count)
            .again()
            .labeled(labels::MSG_STEPS_SHORT_LABEL)
            .drawn(ControlKind::Stepped)
            .ranged(offset_counts),
        ObjectSetting::with_access(&OFFSETS, offset_steps),
    ];
    let ids = |settings: &[ArpSetting]| settings.iter().map(ObjectSetting::id).collect();
    let heading = ColumnHeading::Own(MSG_OFFSETS_LABEL.to_string());
    let of_offsets = PlacedColumn::new(heading, ids(&offsets)).with_switch(&OFFSETS_ENABLED);
    let tab = SettingsTab {
        top: ids(&notes),
        column_groups: vec![vec![of_offsets]],
        ..SettingsTab::new(tabs::ARP, Vec::new())
    };
    let switch = ObjectSetting::of(&OFFSETS_ENABLED);
    let entries = std::iter::once(enabled_entry()).chain(notes).chain([switch]).chain(offsets);
    ObjectLayout::filed(entries.collect()).with_tab(tab.with_switch(&ENABLED))
}
