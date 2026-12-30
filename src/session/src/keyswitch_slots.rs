// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's keyswitch slots as a list of texts, a name and a note a slot.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::instrument::named_keyswitch::{NamedKeyswitch, NAME, NOTE};
use llamatron_model::objects::pattern::keyswitches::note_text;

/// An instrument's keyswitch slots as the Keyswitch Map lists them: each slot's name and its note's text, where it has
/// them.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyswitchSlots {
    names: Vec<Option<String>>,
    notes: Vec<Option<String>>,
}

impl KeyswitchSlots {
    /// The slots of a keyswitch map, their notes named as every page names notes.
    pub fn new(keyswitches: &[NamedKeyswitch]) -> KeyswitchSlots {
        let names = keyswitches.iter().map(|keyswitch| keyswitch.own(&NAME));
        let notes = keyswitches.iter().map(|keyswitch| keyswitch.own(&NOTE).map(note_text));
        KeyswitchSlots { names: names.collect(), notes: notes.collect() }
    }

    /// How many slots there are.
    pub fn count(&self) -> usize {
        self.names.len()
    }

    /// A slot's name, where it has one.
    pub fn name(&self, slot: usize) -> Option<&str> {
        self.names[slot].as_deref()
    }

    /// A slot's note, where it has one.
    pub fn note(&self, slot: usize) -> Option<&str> {
        self.notes[slot].as_deref()
    }
}
