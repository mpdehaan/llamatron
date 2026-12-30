// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Keyswitch window, a window of settings that picks the keyswitch slots a step of a pattern presses, shared by every
//! front end: the slots of the instrument playing the pattern, each with its name and note as every keyswitch dialog
//! lists them (`KeyswitchSlots`), those picked, and the cursor; the keys that move it and flip a slot, and the step
//! written as each slot flips.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::named_keyswitch::{NamedKeyswitch, NAME, NOTE};
use llamatron_model::objects::pattern::keyswitches::{
    instrument_keyswitches, keyswitch_instrument, note_text,
};
use llamatron_model::objects::pattern::notes::value;
use llamatron_model::objects::pattern::step_rows::{StepRows, StepWrite};

use crate::input::key::Key;
use crate::open_dialog::WindowAfterKey;

/// An instrument's keyswitch slots as a keyswitch dialog lists them: each slot's name and its note's text, where it has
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

/// The Keyswitch window open on a step of a pattern: the line naming the instrument, its slots, the slots picked, the
/// slot the cursor is on, and the pattern and step it writes to.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyswitchPicker {
    instrument_text: String,
    slots: KeyswitchSlots,
    picked: Vec<usize>,
    cursor: usize,
    pattern: String,
    step: usize,
}

impl KeyswitchPicker {
    /// The window on a step of a pattern: the slots of the instrument playing it, from the track it was opened from where
    /// it was; those the step presses picked. None where the set has no such pattern.
    pub fn of(
        document: &Document,
        pattern: &str,
        opened_track: Option<TrackId>,
        step: usize,
    ) -> Option<KeyswitchPicker> {
        let picked = pressed_slots(document, pattern, step)?;
        let (instrument, instrument_text) =
            keyswitch_instrument(document.scope(), pattern, opened_track);
        let keyswitches = instrument_keyswitches(document.scope(), instrument.as_deref());
        Some(KeyswitchPicker {
            instrument_text,
            slots: KeyswitchSlots::new(&keyswitches),
            picked,
            cursor: 0,
            pattern: pattern.to_string(),
            step,
        })
    }

    /// The window read again from the set, its cursor where it is; none where its pattern is no longer in the set.
    pub(crate) fn reread(
        &self,
        document: &Document,
        opened_track: Option<TrackId>,
    ) -> Option<KeyswitchPicker> {
        let read = KeyswitchPicker::of(document, &self.pattern, opened_track, self.step)?;
        Some(KeyswitchPicker { cursor: self.cursor, ..read })
    }

    /// A key: Up and Down move the cursor, Space flips its slot, a digit flips that slot; ENTER closes the window.
    pub fn press(&mut self, key: Key) -> WindowAfterKey {
        match key {
            Key::Up => self.move_cursor(-1),
            Key::Down => self.move_cursor(1),
            Key::Space => self.toggle_slot(self.cursor),
            Key::Enter => return WindowAfterKey::Closes,
            _ => {
                if let Some(slot) =
                    key.character().and_then(|digit| Rational::parse_whole(&digit.to_string()).ok())
                {
                    self.toggle_slot(slot);
                }
            }
        }
        WindowAfterKey::StaysOpen
    }

    /// The slots picked as they are written to the window's step; none where the step presses them already.
    pub(crate) fn unwritten(&self, document: &Document) -> Option<StepWrite> {
        let pressed = pressed_slots(document, &self.pattern, self.step)?;
        let rows = StepRows::from_slots(self.picked.clone());
        let is_written = rows == StepRows::from_slots(pressed);
        (!is_written).then(|| StepWrite { name: self.pattern.clone(), step: self.step, rows })
    }

    /// The line naming the instrument whose slots are offered, or saying why none is known.
    pub fn instrument_text(&self) -> &str {
        &self.instrument_text
    }

    pub fn slots(&self) -> &KeyswitchSlots {
        &self.slots
    }

    pub fn is_picked(&self, slot: usize) -> bool {
        self.picked.contains(&slot)
    }

    /// The slot the cursor is on.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Up and Down: the cursor moved by some slots, stopping at either end.
    fn move_cursor(&mut self, by: isize) {
        self.cursor =
            self.cursor.saturating_add_signed(by).min(self.slots.count().saturating_sub(1));
    }

    /// A slot picked, or no longer picked, the cursor put on it; nothing past the last slot.
    pub fn toggle_slot(&mut self, slot: usize) {
        if slot >= self.slots.count() {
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
}

/// The keyswitch slots a step of a pattern presses; none where the set has no such pattern.
fn pressed_slots(document: &Document, pattern: &str, step: usize) -> Option<Vec<usize>> {
    let pattern = document.setlist().pattern(pattern)?;
    let pressed = value(pattern, PatternRowWords::KEYSWITCH, step).and_then(Data::as_list);
    Some(pressed.map_or(Vec::new(), |slots| {
        slots.iter().filter_map(|slot| slot.as_whole().map(|slot| slot as usize)).collect()
    }))
}
