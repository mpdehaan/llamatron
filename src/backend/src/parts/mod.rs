// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every built-in synth and effect part in one subtree a part: its description, its settings, each with its kind on the
//! instrument page, its default, its label and how its sound reads it, its layout, its own keys, limits and texts, and
//! its sound. The parts are registered in the lists of their kinds, which a reader sees whole; nothing is found by
//! searching folders, and no part is added from outside the program. The tracker builds the page, the defaults and the
//! spec from the descriptions, and the engine plays each part's sound.

pub mod effects;

/// A value a setting starts on, as a table of a part's defaults holds it: nothing, a switch, a whole number, a text, a
/// list or a mapping of names.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Preset {
    Null,
    Flag(bool),
    Whole(i64),
    Text(&'static str),
    List(&'static [Preset]),
    Map(&'static [(&'static str, Preset)]),
}

impl Preset {
    /// The value a mapping holds under a name, where it is a mapping that holds one.
    pub fn get(self, name: &str) -> Option<Preset> {
        match self {
            Preset::Map(pairs) => pairs
                .iter()
                .find(|(found, _)| *found == name)
                .map(|(_, item)| *item),
            _ => None,
        }
    }
}

/// What a setting is on the instrument page.
#[derive(Clone, Copy, Debug)]
pub enum Control {
    /// A whole number between its ends, typed or stepped.
    Number { lowest: i64, highest: i64 },
    /// A share from none to all, drawn as a gauge.
    Percent,
    /// A lift or a cut in decibels, up to a most either way, drawn as a gauge from its middle.
    Shelf { most: i64 },
    /// On or off.
    Toggle,
    /// One of a list of names, each shown by its table; the first where the one written is none of them.
    Named {
        choices: &'static [&'static str],
        shown: &'static [(&'static str, &'static str)],
    },
    /// One of a list of sample rates, the first of which leaves the rate as it is.
    SampleRate { rates: &'static [i64] },
    /// Drawn by its part's own layout, which the part's Layout names.
    ByLayout,
}

/// How the backend reads a setting: as it is written, or a percentage read as a fraction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Read {
    AsWritten,
    Fraction,
}

/// One setting of a part.
#[derive(Clone, Copy, Debug)]
pub struct Setting {
    /// Its key in the set file and the spec.
    pub key: &'static str,
    /// Its label, filled with the number of the slot it is in.
    pub label: &'static str,
    pub control: Control,
    pub default: Preset,
    pub read: Read,
}

/// How a part's settings are laid out on its tab: in order, or by a layout of its own, which the page draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    InOrder,
    MultiTap,
}

/// One part, such as an effect: its name in the set file, its settings, its layout, and the settings it starts on
/// where they differ from the same setting of the other parts of its kind.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub name: &'static str,
    pub settings: &'static [Setting],
    pub layout: Layout,
    pub starts_on: &'static [(&'static str, Preset)],
}

impl Part {
    /// The default of one of the part's settings: what it starts on, else the setting's own default.
    pub fn default_of(&self, key: &str) -> Option<Preset> {
        let own = self.starts_on.iter().find(|(name, _)| *name == key);
        own.map(|(_, preset)| *preset).or_else(|| {
            self.settings
                .iter()
                .find(|setting| setting.key == key)
                .map(|setting| setting.default)
        })
    }
}
