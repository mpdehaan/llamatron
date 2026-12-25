// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The VST3 synths the Plugin field offers, listed by what the program's start gives, and the value the field shows.
//! None is listed until a lister is given, as in every test that gives none, so that no page depends on the computer.

use std::sync::OnceLock;

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::plain::PlainValue;
use llamatron_strings::text::fill;
use llamatron_strings::{labels, marks, named};

use crate::objects::instrument::settings::{InstrumentContext, PLUGIN};
use crate::objects::instrument::Instrument;

/// What lists the computer's VST3 synths by their names, in order by name; the first given stands.
static PLUGIN_LISTER: OnceLock<fn() -> Vec<String>> = OnceLock::new();

/// List the computer's VST3 synths with `lister` from now on, wherever the Plugin field offers them.
pub fn list_plugins_with(lister: fn() -> Vec<String>) {
    let _ = PLUGIN_LISTER.set(lister);
}

/// The computer's VST3 synths by their names, as they are now.
fn installed_plugins() -> Vec<String> {
    PLUGIN_LISTER.get().map_or_else(Vec::new, |lister| lister())
}

/// The Plugin field's choices: each of the computer's VST3 synths, by its name.
pub(crate) fn plugin_choices(_: &Instrument, _: &InstrumentContext<'_>) -> Vec<LabeledChoice> {
    let choice = |name: String| LabeledChoice::of(PlainValue::Text(name.clone()), name);
    installed_plugins().into_iter().map(choice).collect()
}

/// The Plugin field's value: the plugin's name; "(not installed)" after one the computer lacks; "(none)" left out.
pub(crate) fn shown_plugin(instrument: &Instrument, _: &InstrumentContext<'_>) -> String {
    match instrument.own(&PLUGIN) {
        None => marks::MSG_NONE_SHOWN.to_string(),
        Some(name) if !installed_plugins().contains(&name) => {
            named(labels::MSG_PLUGIN_NOT_INSTALLED, &[(fill::NAME, name.into())])
        }
        Some(name) => name,
    }
}
