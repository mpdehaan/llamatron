// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One setting of an object as a page shows it: the data first (its labels, its value through the object's getter and
//! setter, the values it allows), then the control as a hint, then when it shows.

use crate::editing::above::Above;
use crate::editing::allowed::Allowed;
use crate::editing::control::Control;
use crate::editing::format::Format;
use crate::editing::shown::{Locked, Shown};
use crate::editing::value::Value;

/// How a row works out the measure its format shows beside its value, from its object.
pub type Measure<O> = Box<dyn Fn(&O) -> f64>;

/// One setting of an object, for an object of type O standing in a context of type C.
pub struct Row<O, C> {
    /// Its full label, filled with `number` where the row is one item's of several, such as "Osc 1 Wave".
    pub label: &'static str,
    /// The shorter label its column shows beside the value, where it has one.
    pub short_label: Option<&'static str>,
    /// The file key of the setting the row holds, by which a write finds it, since rows of several items can share one
    /// label; None for a row a page finds only by its place.
    pub setting: Option<&'static str>,
    /// The number of the item the row is one of, counted from 1; None for a row of the object itself.
    pub number: Option<usize>,
    pub value: Value<O>,
    pub allowed: Allowed<O, C>,
    pub control: Control,
    /// How a page shows the value where it is a whole number.
    pub format: Format,
    /// The measure the format's second field shows, worked out from the object, such as the hertz of an LFO's Rate.
    pub measured: Option<Measure<O>>,
    /// The title of the prompt a prompted row opens.
    pub prompt: Option<String>,
    pub shown: Shown<O>,
    /// Where the row stands fixed showing a text in place of its value; None for a row always free.
    pub locked: Option<Locked<O>>,
    /// Where the value comes from when the object leaves the setting out; None where it then plays its default.
    pub above: Option<Above<O, C>>,
}
