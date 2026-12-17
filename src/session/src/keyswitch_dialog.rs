// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Keyswitch dialog, which picks the keyswitch slots a step of a pattern presses, shared by every front end: the
//! slots of the instrument playing the pattern, each with its name and note as every keyswitch dialog lists them
//! (`KeyswitchSlots`), those picked, and the cursor; the keys that move it and flip a slot, and the step it writes once
//! answered YES.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::named_keyswitch::{NamedKeyswitch, NAME, NOTE};
use llamatron_model::objects::pattern::keyswitches::{
    instrument_keyswitches, keyswitch_instrument, note_text,
};
use llamatron_model::objects::pattern::notes::value;
use llamatron_model::objects::pattern::step_rows::{StepRows, StepWrite};
use llamatron_model::objects::setlist::Setlist;
use llamatron_strings::{fill, marks, messages, named};

use crate::input::key::Key;
use crate::open_dialog::AnswerButton;

/// An instrument's keyswitch slots as a keyswitch dialog lists them: each slot's name, the mark for none where it has
/// none, and its note's text, empty where it has none.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyswitchSlots {
    names: Vec<String>,
    notes: Vec<String>,
}

impl KeyswitchSlots {
    /// The slots of a keyswitch map, their notes named as the set names notes.
    pub fn new(setlist: &Setlist, keyswitches: &[NamedKeyswitch]) -> KeyswitchSlots {
        let none = || marks::MSG_NONE_SHOWN.to_string();
        let names = keyswitches.iter().map(|keyswitch| keyswitch.own(&NAME).unwrap_or_else(none));
        let notes = keyswitches.iter().map(|keyswitch| {
            keyswitch.own(&NOTE).map_or(String::new(), |note| note_text(setlist, note))
        });
        KeyswitchSlots { names: names.collect(), notes: notes.collect() }
    }

    /// How many slots there are.
    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn name(&self, slot: usize) -> &str {
        &self.names[slot]
    }

    /// A slot's note, empty where the slot has none.
    pub fn note(&self, slot: usize) -> &str {
        &self.notes[slot]
    }
}

/// The Keyswitch dialog open on a step of a pattern: its title, the line naming the instrument, its slots, the slots
/// picked, the slot the cursor is on, and the pattern and step it writes to.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyswitchPicker {
    title: String,
    instrument_text: String,
    slots: KeyswitchSlots,
    picked: Vec<usize>,
    cursor: usize,
    pattern: String,
    step: usize,
}

impl KeyswitchPicker {
    /// The slots picked as written to a step's Keyswitch row, in order, none written where none is picked.
    fn step_rows(&self) -> StepRows {
        let slots = self.picked();
        let written = (!slots.is_empty())
            .then(|| Data::List(slots.into_iter().map(|slot| Data::Whole(slot as i128)).collect()));
        StepRows::write(PatternRowWords::KEYSWITCH, written)
    }

    /// A key: Up and Down move the cursor, Space flips its slot, a digit flips that slot; YES for ENTER.
    pub fn press(&mut self, key: Key) -> Option<AnswerButton> {
        match key {
            Key::Up => self.move_cursor(-1),
            Key::Down => self.move_cursor(1),
            Key::Space => self.toggle_slot(self.cursor),
            Key::Enter => return Some(AnswerButton::Yes),
            _ => {
                if let Some(slot) =
                    key.character().and_then(|digit| digit.to_string().parse::<usize>().ok())
                {
                    self.toggle_slot(slot);
                }
            }
        }
        None
    }

    /// The dialog answered: YES gives back the slots picked as written to its step; NO leaves the step as it was.
    pub fn answer(&self, answer: AnswerButton) -> Option<StepWrite> {
        (answer == AnswerButton::Yes).then(|| StepWrite {
            name: self.pattern.clone(),
            step: self.step,
            rows: self.step_rows(),
        })
    }

    pub fn title(&self) -> &str {
        &self.title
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

    /// The slots picked, in their order.
    fn picked(&self) -> Vec<usize> {
        let mut picked = self.picked.clone();
        picked.sort_unstable();
        picked
    }
}

/// The Keyswitch dialog on a step of a pattern: the slots of the instrument playing it, from the track it was
/// opened from where it was; those the step presses picked.
pub fn step_keyswitch_dialog(
    document: &Document,
    pattern: &str,
    opened_track: Option<TrackId>,
    step: usize,
) -> KeyswitchPicker {
    let (instrument, instrument_text) =
        keyswitch_instrument(document.scope(), pattern, opened_track);
    let keyswitches = instrument_keyswitches(document.scope(), instrument.as_deref());
    let written = document
        .setlist()
        .pattern(pattern)
        .and_then(|held| value(held, PatternRowWords::KEYSWITCH, step).and_then(Data::as_list));
    let picked = written.map_or(Vec::new(), |slots| {
        slots.iter().filter_map(|slot| slot.as_whole().map(|slot| slot as usize)).collect()
    });
    KeyswitchPicker {
        title: named(messages::MSG_KEYSWITCH_DIALOG_TITLE, &[(fill::STEP, (step + 1).into())]),
        instrument_text,
        slots: KeyswitchSlots::new(document.setlist(), &keyswitches),
        picked,
        cursor: 0,
        pattern: pattern.to_string(),
        step,
    }
}
