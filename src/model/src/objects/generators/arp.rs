// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Arp generator's settings, each declared once and reached through its declaration (`arp.get(&ORDER)`): the step
//! each note lasts, the order it plays a chord's notes in, how many octaves it climbs and when, and the offsets that
//! move each note along the scale; and its layout, in its file's order.

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::optional_list::OptionalListKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::{errors, marks};

use crate::constants::tabs;
use crate::file::constants::file_format::{StepDirectionWords, StrumDirectionWords};
use crate::kinds::checked::CheckedKind;
use crate::objects::choices::time_lengths::time_choices;
use crate::objects::generators::constants::generators;
use crate::objects::generators::{
    enabled_entry, GeneratorSettings, GeneratorSettingsContext, RESTART,
};
use crate::schema::validation::check_time_length;

/// The most octaves an arpeggio climbs.
const MAX_OCTAVE_RANGE: i64 = 4;

pub const MSG_LABEL: &str = "Arpeggiator";
pub const MSG_CAPTION_WORD: &str = "arpeggiator";
pub const MSG_CHANGED_WORD: &str = "arp";
pub const MSG_INFO: &str = "Plays chords one note at a time.";
pub const MSG_NOTES_HEADING: &str = "Notes";
pub const MSG_TAB_LABEL: &str = "Arp";
pub const MSG_STEP_LABEL: &str = "Step";
pub const MSG_ORDER_LABEL: &str = "Order";
pub const MSG_OCTAVE_RANGE_LABEL: &str = "Octave range";
pub const MSG_OCTAVE_JUMP_LABEL: &str = "Octave jump";
pub const MSG_OFFSETS_LABEL: &str = "Offsets";
pub const MSG_OFFSET_ROW_NAME: &str = "Offset";
pub const MSG_STEPS_START_AGAIN_WITH_EACH_CHORD_AND_A_BLANK_STEP_IS_SILENT_NOTE: &str =
    "steps start again with each chord, and a blank step is silent";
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
        StepDirectionWords::RANDOM,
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

/// The most steps an Arp's offsets hold, and the furthest a step's offset moves its note along the scale either way.
pub const MOST_OFFSET_STEPS: usize = 16;
pub const MOST_OFFSET: i64 = 24;

/// The step each note lasts, written as the file writes a length, such as 1/16; left out, the pattern's step.
pub static STEP: Setting<CheckedKind<String>> =
    Setting::optional(generators::STEP, MSG_STEP_LABEL, CheckedKind::by(check_time_length));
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
/// The offsets that move each note along the scale, one a step, a blank step silent; left out, none.
pub static OFFSETS: Setting<OptionalListKind<WholeKind>> = Setting::optional(
    generators::OFFSETS,
    MSG_OFFSETS_LABEL,
    OptionalListKind::counted(
        WholeKind::between(-MOST_OFFSET, MOST_OFFSET),
        (1, MOST_OFFSET_STEPS),
    ),
)
.error_text(errors::ERR_BAD_VALUE)
.drawn(ControlKind::OwnEditor);

/// The lengths a step is chosen from, the one the Arp holds among them.
fn step_choices(arp: &GeneratorSettings, _: &GeneratorSettingsContext) -> Vec<LabeledChoice> {
    time_choices(arp.own(&STEP).as_deref())
}

/// An Arp's settings in its file's order, its page showing all but Enabled under its notes' heading.
pub(crate) fn layout() -> ObjectLayout<GeneratorSettings, GeneratorSettingsContext> {
    let notes = vec![
        ObjectSetting::of(&STEP).offering(step_choices).none_labeled(marks::MSG_PATTERN_STEP_SHOWN),
        ObjectSetting::of(&ORDER),
        ObjectSetting::of(&OCTAVE_RANGE),
        ObjectSetting::of(&OCTAVE_JUMP),
        ObjectSetting::of(&OFFSETS),
        ObjectSetting::of(&RESTART),
    ];
    let placed = notes.iter().map(ObjectSetting::id).collect();
    let mut entries = vec![enabled_entry()];
    entries.extend(notes);
    ObjectLayout::filed(entries).tab(tabs::ARP, vec![(MSG_NOTES_HEADING, placed)])
}
