// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Keyswitch dialog, which picks the keyswitch slots a step of a pattern presses, shared by every front end: the
//! slots of the instrument playing the pattern, each with its name and note, those picked, and the cursor.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_drawing::toggle_mark;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::named_keyswitch::{NAME, NOTE};
use llamatron_model::objects::pattern::keyswitches::{
    instrument_keyswitches, keyswitch_instrument, note_text,
};
use llamatron_model::objects::pattern::notes::value;
use llamatron_strings::{marks, messages};

use crate::document::Document;
use crate::prelude::*;

/// The Keyswitch dialog open on a step: its title, the line naming the instrument, each slot's name and note, the
/// slots picked and the slot the cursor is on.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyswitchPicker {
    title: String,
    instrument_text: String,
    names: Vec<String>,
    notes: Vec<String>,
    picked: Vec<usize>,
    cursor: usize,
}

impl KeyswitchPicker {
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The line naming the instrument whose slots are offered, or saying why none is known.
    pub fn instrument_text(&self) -> &str {
        &self.instrument_text
    }

    /// How many slots there are.
    pub fn slot_count(&self) -> usize {
        self.names.len()
    }

    pub fn name(&self, slot: usize) -> &str {
        &self.names[slot]
    }

    /// A slot's note, empty where the slot has none.
    pub fn note(&self, slot: usize) -> &str {
        &self.notes[slot]
    }

    pub fn is_picked(&self, slot: usize) -> bool {
        self.picked.contains(&slot)
    }

    /// The slot the cursor is on.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// The cells a slot's row begins with: its number and whether it is picked.
    pub fn slot_lead(&self, slot: usize) -> String {
        let toggle = toggle_mark(self.is_picked(slot));
        named(
            marks::MSG_KEYSWITCH_SLOT_ROW,
            &[(fill::SLOT, slot.into()), (fill::TOGGLE, toggle.into())],
        )
    }

    /// Up and Down: the cursor moved by some slots, stopping at either end.
    pub fn move_cursor(&mut self, by: isize) {
        self.cursor =
            self.cursor.saturating_add_signed(by).min(self.slot_count().saturating_sub(1));
    }

    /// A slot picked, or no longer picked, the cursor put on it; nothing past the last slot.
    pub fn toggle_slot(&mut self, slot: usize) {
        if slot >= self.slot_count() {
            return;
        }
        self.cursor = slot;
        match self.picked.iter().position(|each| *each == slot) {
            Some(place) => {
                self.picked.remove(place);
            }
            None => self.picked.push(slot),
        }
    }

    /// The slots picked, in their order.
    pub fn picked(&self) -> Vec<usize> {
        let mut picked = self.picked.clone();
        picked.sort_unstable();
        picked
    }
}

impl Document {
    /// The Keyswitch dialog on a step of a pattern: the slots of the instrument playing it, from the track it was
    /// opened from where it was; those the step presses picked.
    pub fn step_keyswitch_dialog(
        &self,
        pattern: &str,
        opened_track: Option<TrackId>,
        step: usize,
    ) -> KeyswitchPicker {
        let (instrument, instrument_text) =
            keyswitch_instrument(self.scope(), pattern, opened_track);
        let keyswitches = instrument_keyswitches(self.scope(), instrument.as_deref());
        let none = || marks::MSG_NONE_SHOWN.to_string();
        let names = keyswitches.iter().map(|keyswitch| keyswitch.own(&NAME).unwrap_or_else(none));
        let notes = keyswitches.iter().map(|keyswitch| {
            keyswitch.own(&NOTE).map_or(String::new(), |note| note_text(self.setlist(), note))
        });
        let written = self
            .setlist()
            .pattern(pattern)
            .and_then(|held| value(held, PatternRowWords::KEYSWITCH, step).and_then(Data::as_list));
        let picked = written.map_or(Vec::new(), |slots| {
            slots.iter().filter_map(|slot| slot.as_whole().map(|slot| slot as usize)).collect()
        });
        KeyswitchPicker {
            title: named(messages::MSG_KEYSWITCH_DIALOG_TITLE, &[(fill::STEP, (step + 1).into())]),
            instrument_text,
            names: names.collect(),
            notes: notes.collect(),
            picked,
            cursor: 0,
        }
    }

    /// The slots a step of a pattern presses written, none written where none is picked.
    pub fn write_step_keyswitches(
        &mut self,
        pattern: &str,
        step: usize,
        slots: Vec<usize>,
    ) -> Result<(), Refused> {
        let written = (!slots.is_empty())
            .then(|| Data::List(slots.into_iter().map(|slot| Data::Whole(slot as i128)).collect()));
        self.change_pattern(pattern, |held| {
            let stored = held.set_value(PatternRowWords::KEYSWITCH, step, written);
            stored.map_err(Refused::from)
        })
    }
}
