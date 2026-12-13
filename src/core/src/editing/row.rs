// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One setting of an object as a page shows it: the data first (its labels, its value through the object's getter and
//! setter, the values it allows), then the control as a hint, then when it shows.

use crate::editing::above::InheritedValue;
use crate::editing::allowed::AllowedValues;
use crate::editing::control::ControlKind;
use crate::editing::format::Format;
use crate::editing::plain::PlainValue;
use crate::editing::shown::{LeftOutText, LockRule, Visibility};
use crate::editing::value::ValueAccess;

/// How a row works out the measure its format shows beside its value, from its object where it stands.
pub(crate) type Readout<O, C> = fn(&O, &C) -> f64;

/// A line of cells a row is drawn in, beside the other rows of its line: the line's label and the shorter one its
/// column shows, each filled with the line's place among its kind's lines, counted from 1, and the width the row's
/// cell takes in the line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellLine {
    pub label: &'static str,
    pub short_label: &'static str,
    pub place: usize,
    pub width: usize,
}

/// One setting of an object, for an object of type O standing in a context of type C.
pub struct SettingRow<O, C> {
    /// Its full label, filled with `number` where the row is one item's of several, such as "Osc 1 Wave".
    pub label: &'static str,
    /// The shorter label its column shows beside the value, where it has one.
    pub(crate) short_label: Option<&'static str>,
    /// The file word of the setting the row holds, by which a write finds it, since rows of several items can share one
    /// label; None for a row a page finds only by its place.
    pub setting: Option<&'static str>,
    /// The line of cells the row is drawn in; None for a row drawn as a field of its own.
    pub(crate) line: Option<CellLine>,
    /// The number of the item the row is one of, counted from 1; None for a row of the object itself.
    pub(crate) number: Option<usize>,
    pub value: ValueAccess<O>,
    pub allowed: AllowedValues<O, C>,
    pub(crate) control: ControlKind,
    /// How a page shows the value where it is a whole number.
    pub(crate) format: Format,
    /// The measure the format's second field shows, worked out from the object where it stands, such as the hertz of an
    /// LFO's Rate.
    pub(crate) measured: Option<Readout<O, C>>,
    /// The title of the prompt a prompted row opens.
    pub(crate) prompt: Option<String>,
    pub shown: Visibility<O, C>,
    /// Where the row stands fixed showing a text in place of its value; None for a row always free.
    pub(crate) locked: Option<LockRule<O, C>>,
    /// The text the row shows in place of a value the object leaves out; None where it shows what it then plays.
    pub(crate) left_out_text: Option<LeftOutText<O, C>>,
    /// The names a name may not take where the object stands; None for a row that is no name.
    pub(crate) names_taken: Option<fn(&O, &C) -> Vec<String>>,
    /// The most characters a typed text takes; None for no limit of its own.
    pub(crate) longest: Option<usize>,
    /// The choices that cannot be taken where the object stands, such as an engine with no channel left; None where
    /// every choice can.
    pub(crate) unavailable: Option<fn(&O, &C) -> Vec<PlainValue>>,
    /// Whether Bksp puts the setting back to what it plays when left out; false for a row whose every value is a choice
    /// of its own, such as an instrument's Engine.
    pub(crate) can_clear: bool,
    /// Where the value comes from when the object leaves the setting out; None where it then plays its default.
    pub(crate) above: Option<InheritedValue<O, C>>,
    /// The value the object plays where it leaves the setting out, worked out from the object where it stands, such as a
    /// switch on in one mode alone; None where that is the setting's own.
    pub(crate) default_by: Option<fn(&O, &C) -> PlainValue>,
    /// What an optional setting shows and steps from while the object leaves it out; None where it names nothing.
    pub(crate) resting: Option<PlainValue>,
}
