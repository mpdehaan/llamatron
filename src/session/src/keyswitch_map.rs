// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Keyswitch Map, a window of settings that edits an instrument's keyswitch map, for every front end: its ten slots,
//! each a name and a note, the cell the cursor is on, a slot's name typed in its box, the one-octave picker of a slot's
//! note, and the map written to the instrument as each slot changes.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_model::objects::instrument::named_keyswitch::{NamedKeyswitch, NAME, NOTE};
use llamatron_model::objects::naming::NAME_LIMIT;
use llamatron_model::objects::pattern::keyswitches::{
    instrument_keyswitches, next_keyswitch_note, note_at_pitch_class, note_by_octaves,
    note_within_octave,
};
use llamatron_strings::text::legends::{self, KeyName, LegendWord};

use crate::input::key::Key;
use crate::keyswitch_slots::KeyswitchSlots;
use crate::open_dialog::OpenDialog;
use crate::set_session::SetSession;

/// The key that renames the slot under the cursor, as N renames a list's row.
const RENAME_KEY: Key = Key::Character('n');
/// A step of the note picker up and down, by a semitone or an octave.
const UPWARD: i64 = 1;
const DOWNWARD: i64 = -1;
/// The note picker's keys as its legend shows them: each key's name and what it does.
pub const NOTE_PICKER_LEGEND: [(&str, &str); 4] = [
    (KeyName::ESCAPE, LegendWord::CLOSE),
    (KeyName::LEFT_RIGHT, legends::MSG_PLACE_NOTE_WHAT),
    (KeyName::UP_DOWN, legends::MSG_KEYSWITCH_OCTAVE_WHAT),
    (KeyName::ENTER, LegendWord::CHOOSE),
];

/// A column of the map's table: a slot's name or its note.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapColumn {
    Name,
    Note,
}

/// A cell of the map's table: a slot, from 0, and one of its columns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapPlace {
    pub slot: usize,
    pub column: MapColumn,
}

/// The Keyswitch Map open on an instrument: the instrument by its key, its slots, the cell the cursor is on, the name
/// being typed in a slot's box, and the note the note picker is on.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyswitchMap {
    instrument: String,
    keyswitches: Vec<NamedKeyswitch>,
    place: MapPlace,
    typed_name: Option<String>,
    picked_note: Option<i64>,
}

impl KeyswitchMap {
    /// The map of an instrument, by its key, as the set has it, its cursor on the first slot's name; none where the set
    /// has no such instrument.
    pub fn of(document: &Document, instrument: &str) -> Option<KeyswitchMap> {
        document.setlist().instrument(instrument)?;
        Some(KeyswitchMap {
            instrument: instrument.to_string(),
            keyswitches: instrument_keyswitches(document.scope(), Some(instrument)),
            place: MapPlace { slot: 0, column: MapColumn::Name },
            typed_name: None,
            picked_note: None,
        })
    }

    /// The window read again from the set, its cursor where it is; none where its instrument is no longer in the set.
    pub(crate) fn reread(&self, document: &Document) -> Option<KeyswitchMap> {
        let read = KeyswitchMap::of(document, &self.instrument)?;
        Some(KeyswitchMap { place: self.place, ..read })
    }

    /// The instrument and its slots to write to it; none where the instrument has them already.
    pub(crate) fn unwritten(&self, document: &Document) -> Option<(String, Vec<NamedKeyswitch>)> {
        let written = instrument_keyswitches(document.scope(), Some(&self.instrument));
        (self.keyswitches != written).then(|| (self.instrument.clone(), self.keyswitches.clone()))
    }

    /// The slots, as every keyswitch dialog lists them.
    pub fn slots(&self) -> KeyswitchSlots {
        KeyswitchSlots::new(&self.keyswitches)
    }

    /// The cell the cursor is on.
    pub fn place(&self) -> MapPlace {
        self.place
    }

    /// The name being typed in the box of the slot under the cursor, where it is being renamed.
    pub fn typed_name(&self) -> Option<&str> {
        self.typed_name.as_deref()
    }

    /// The note the note picker is on, where it is open.
    pub fn picked_note(&self) -> Option<i64> {
        self.picked_note
    }

    /// The name of the slot under the cursor, where it has one.
    pub fn slot_name(&self) -> Option<String> {
        self.keyswitches.get(self.place.slot)?.own(&NAME)
    }

    /// A key: on the note picker, Left and Right move its note a semitone and Up and Down an octave, ENTER taking it;
    /// while a name is typed, ENTER takes it; else Up and Down move between the slots, stopping at either end, Left and
    /// Right between a slot's name and note, ENTER opens the note picker, N types the slot's name and Bksp empties the
    /// slot.
    pub fn press(&mut self, key: Key) {
        if let Some(note) = self.picked_note {
            return self.press_on_picker(note, key);
        }
        if self.typed_name.is_some() {
            if key == Key::Enter {
                self.take_name();
            }
            return;
        }
        let last = self.keyswitches.len().saturating_sub(1);
        match key {
            Key::Enter => self.open_note_picker(),
            RENAME_KEY => self.start_rename(),
            Key::Backspace => self.keyswitches[self.place.slot] = NamedKeyswitch::default(),
            Key::Up => self.place.slot = self.place.slot.saturating_sub(1),
            Key::Down => self.place.slot = (self.place.slot + 1).min(last),
            Key::Left => self.place.column = MapColumn::Name,
            Key::Right => self.place.column = MapColumn::Note,
            _ => {}
        }
    }

    /// The box of the slot under the cursor opened to type its name in, containing its name.
    fn start_rename(&mut self) {
        self.typed_name = Some(self.slot_name().unwrap_or_default());
    }

    /// A key on the note picker open on a note.
    fn press_on_picker(&mut self, note: i64, key: Key) {
        let moved = match key {
            Key::Left => note_within_octave(note, DOWNWARD),
            Key::Right => note_within_octave(note, UPWARD),
            Key::Up => note_by_octaves(note, UPWARD),
            Key::Down => note_by_octaves(note, DOWNWARD),
            Key::Enter => return self.take_note(note),
            _ => note,
        };
        self.picked_note = Some(moved);
    }

    /// Open the note picker on the note of the slot under the cursor, else on the note above the map's highest, else on
    /// the lowest MIDI note.
    fn open_note_picker(&mut self) {
        let next = next_keyswitch_note(&self.keyswitches);
        self.picked_note = Some(self.keyswitches[self.place.slot].own(&NOTE).unwrap_or(next));
    }

    /// The note picked given to the slot under the cursor, the picker closing.
    fn take_note(&mut self, note: i64) {
        self.picked_note = None;
        // A note the picker reached is one of the MIDI notes, which the setting takes.
        let _ = self.keyswitches[self.place.slot].set(&NOTE, Some(note));
    }

    /// The name typed given to the slot under the cursor, blank for none, the box closing; whether one was being typed.
    pub(crate) fn take_name(&mut self) -> bool {
        let Some(typed) = self.typed_name.take() else { return false };
        let name = Some(typed.trim().to_string()).filter(|name| !name.is_empty());
        // A name of a box cut to the longest name, which the setting takes.
        let _ = self.keyswitches[self.place.slot].set(&NAME, name);
        true
    }

    /// A text typed in the box of the slot being renamed, as a name is taken; nothing where none is.
    pub fn type_name(&mut self, text: &str) {
        if let Some(typed) = self.typed_name.as_mut() {
            *typed = NAME_LIMIT.fit(text);
        }
    }

    /// ESC on the map: the note picker closed, no note chosen, or the name's box, its name given to the slot; false where
    /// neither is open.
    pub fn close_layer(&mut self) -> bool {
        self.picked_note.take().is_some() || self.take_name()
    }

    /// Whether neither the note picker nor a name's box is open over the table.
    pub fn is_table_shown(&self) -> bool {
        self.picked_note.is_none() && self.typed_name.is_none()
    }

    /// A click on a slot's cell, the cursor put there.
    pub fn click_cell(&mut self, place: MapPlace) {
        if place.slot < self.keyswitches.len() && self.is_table_shown() {
            self.place = place;
        }
    }

    /// A double click on a slot's cell opens what its first click put the cursor on: a name's box to type it in, a
    /// note's picker; elsewhere nothing.
    pub fn open_cell(&mut self, place: MapPlace) {
        if self.place != place || !self.is_table_shown() {
            return;
        }
        match place.column {
            MapColumn::Name => self.start_rename(),
            MapColumn::Note => self.open_note_picker(),
        }
    }

    /// A click on a key of the note picker: the note of the key's pitch class in the picker's octave taken.
    pub fn click_note_key(&mut self, pitch_class: i64) {
        if let Some(note) = self.picked_note {
            self.take_note(note_at_pitch_class(note, pitch_class));
        }
    }
}

impl SetSession {
    /// Open the Keyswitch Map on the instrument the Instrument page shown plays through, or close it where it is open.
    pub fn open_or_close_keyswitch_map(&mut self) {
        if matches!(self.dialog(), Some(OpenDialog::KeyswitchMap(_))) {
            self.close_dialog();
            return;
        }
        let shown = self.sounding_instrument();
        let map = shown.and_then(|instrument| KeyswitchMap::of(&self.document, &instrument));
        if let Some(map) = map {
            self.open_dialog(OpenDialog::KeyswitchMap(Box::new(map)));
        }
    }

    /// The Keyswitch Map's slots written to its instrument as one undo step; a refusal said, nothing changed.
    pub(crate) fn write_keyswitch_map(&mut self, instrument: &str, slots: Vec<NamedKeyswitch>) {
        let written = self.edit(|scope, _| {
            Ok(scope.setlist.change_instrument(instrument, |held| held.set_keyswitch_map(slots))?)
        });
        if let Err(refused) = written {
            self.show_refusal(refused);
        }
    }
}
