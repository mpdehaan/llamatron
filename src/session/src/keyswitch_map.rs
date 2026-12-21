// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Keyswitch Map dialog, which edits an instrument's keyswitch map whole, as the text UI's did, for every front
//! end: its ten slots, each a name and a note, the cell or the answer button the cursor is on, a slot's name typed in its
//! box, the one-octave picker of a slot's note, and the map written to the instrument once answered OK.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_model::objects::instrument::named_keyswitch::{NamedKeyswitch, NAME, NOTE};
use llamatron_model::objects::instrument::owner::instrument_label;
use llamatron_model::objects::naming::MAX_NAME_LENGTH;
use llamatron_model::objects::pattern::keyswitches::{
    instrument_keyswitches, next_keyswitch_note, note_at_pitch_class, note_by_octaves,
    note_within_octave,
};
use llamatron_model::objects::setlist::Setlist;
use llamatron_strings::text::legends::{self, KeyName, LegendWord};
use llamatron_strings::{fill, messages, named};

use crate::input::key::Key;
use crate::keyswitch_dialog::KeyswitchSlots;
use crate::open_dialog::{AnswerButton, OpenDialog};
use crate::set_session::SetSession;

/// The key that renames the slot under the cursor, as N renames a list's row.
const RENAME_KEY: Key = Key::Character('n');
/// A step of the note picker up and down, by a semitone or an octave.
const UPWARD: i64 = 1;
const DOWNWARD: i64 = -1;
/// The note picker's keys as its legend shows them, in the text UI's order: each key's name and what it does.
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

/// Where the map's cursor stands: on a slot's cell, or on an answer button under the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapPlace {
    Cell(usize, MapColumn),
    Button(AnswerButton),
}

/// The Keyswitch Map dialog open on an instrument: its title, the instrument by its key, its slots as edited so far,
/// where the cursor stands, the name being typed in a slot's box, and the note the note picker stands on.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyswitchMap {
    title: String,
    instrument: String,
    keyswitches: Vec<NamedKeyswitch>,
    place: MapPlace,
    typed_name: Option<String>,
    picked_note: Option<i64>,
}

impl KeyswitchMap {
    /// The map of an instrument, by its key, as the set holds it, its cursor on the first slot's name.
    pub fn new(
        setlist: &Setlist,
        instrument: &str,
        keyswitches: Vec<NamedKeyswitch>,
    ) -> KeyswitchMap {
        let label = instrument_label(setlist, instrument);
        KeyswitchMap {
            title: named(messages::MSG_KEYSWITCH_MAP_TITLE, &[(fill::INSTRUMENT, label.into())]),
            instrument: instrument.to_string(),
            keyswitches,
            place: MapPlace::Cell(0, MapColumn::Name),
            typed_name: None,
            picked_note: None,
        }
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    /// The slots as edited so far, as every keyswitch dialog lists them.
    pub fn slots(&self, setlist: &Setlist) -> KeyswitchSlots {
        KeyswitchSlots::new(setlist, &self.keyswitches)
    }

    /// Where the cursor stands.
    pub fn place(&self) -> MapPlace {
        self.place
    }

    /// The name being typed in the box of the slot under the cursor, where it is being renamed.
    pub fn typed_name(&self) -> Option<&str> {
        self.typed_name.as_deref()
    }

    /// The note the note picker stands on, where it is open.
    pub fn picked_note(&self) -> Option<i64> {
        self.picked_note
    }

    /// The slot under the cursor and its name, where the cursor is on a slot.
    pub fn slot(&self) -> Option<(usize, Option<String>)> {
        let MapPlace::Cell(slot, _) = self.place else { return None };
        Some((slot, self.keyswitches.get(slot)?.own(&NAME)))
    }

    /// A key: on the note picker, Left and Right move its note a semitone and Up and Down an octave, ENTER taking it;
    /// while a name is typed, ENTER takes it; else Up and Down move between the slots and the answer buttons under them,
    /// Left and Right between a slot's name and note or between the buttons, ENTER opens the note picker on a slot and
    /// answers with the button the cursor is on, N types the slot's name and Bksp empties the slot.
    pub fn press(&mut self, key: Key) -> Option<AnswerButton> {
        if let Some(note) = self.picked_note {
            self.press_on_picker(note, key);
            return None;
        }
        if self.typed_name.is_some() {
            if key == Key::Enter {
                self.take_name();
            }
            return None;
        }
        let last = self.keyswitches.len().saturating_sub(1);
        self.place = match (self.place, key) {
            (MapPlace::Button(button), Key::Enter) => return Some(button),
            (MapPlace::Cell(..), Key::Enter) => {
                self.open_note_picker();
                return None;
            }
            (MapPlace::Cell(..), RENAME_KEY) => {
                self.start_rename();
                return None;
            }
            (MapPlace::Cell(slot, _), Key::Backspace) => {
                self.keyswitches[slot] = NamedKeyswitch::default();
                return None;
            }
            (MapPlace::Cell(slot, column), Key::Up) => {
                MapPlace::Cell(slot.saturating_sub(1), column)
            }
            (MapPlace::Cell(slot, _), Key::Down) if slot == last => {
                MapPlace::Button(AnswerButton::Yes)
            }
            (MapPlace::Cell(slot, column), Key::Down) => MapPlace::Cell(slot + 1, column),
            (MapPlace::Cell(slot, _), Key::Left) => MapPlace::Cell(slot, MapColumn::Name),
            (MapPlace::Cell(slot, _), Key::Right) => MapPlace::Cell(slot, MapColumn::Note),
            (MapPlace::Button(_), Key::Up) => MapPlace::Cell(last, MapColumn::Name),
            (MapPlace::Button(_), Key::Left) => MapPlace::Button(AnswerButton::Yes),
            (MapPlace::Button(_), Key::Right) => MapPlace::Button(AnswerButton::No),
            (place, _) => place,
        };
        None
    }

    /// The box of the slot under the cursor opened to type its name in, holding its name.
    fn start_rename(&mut self) {
        self.typed_name = Some(self.slot().and_then(|(_, name)| name).unwrap_or_default());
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
        let MapPlace::Cell(slot, _) = self.place else { return };
        let next = next_keyswitch_note(&self.keyswitches);
        self.picked_note = Some(self.keyswitches[slot].own(&NOTE).unwrap_or(next));
    }

    /// The note picked given to the slot under the cursor, the picker closing.
    fn take_note(&mut self, note: i64) {
        self.picked_note = None;
        if let MapPlace::Cell(slot, _) = self.place {
            // A note the picker reached stands among the MIDI notes, which the setting takes.
            let _ = self.keyswitches[slot].set(&NOTE, Some(note));
        }
    }

    /// The name typed given to the slot under the cursor, blank for none, the box closing.
    fn take_name(&mut self) {
        let typed = self.typed_name.take().unwrap_or_default();
        let name = Some(typed.trim().to_string()).filter(|name| !name.is_empty());
        if let MapPlace::Cell(slot, _) = self.place {
            // A name of a box cut to the longest name, which the setting takes.
            let _ = self.keyswitches[slot].set(&NAME, name);
        }
    }

    /// A text typed in the box of the slot being renamed, cut to the longest name; nothing where none is.
    pub fn type_name(&mut self, text: &str) {
        let longest = usize::try_from(MAX_NAME_LENGTH).unwrap_or_default();
        if let Some(typed) = self.typed_name.as_mut() {
            *typed = text.chars().take(longest).collect();
        }
    }

    /// ESC on the map: the note picker or the name's box closed, the slot as it was; false where neither is open.
    pub fn close_layer(&mut self) -> bool {
        self.picked_note.take().is_some() || self.typed_name.take().is_some()
    }

    /// Whether neither the note picker nor a name's box is open over the table.
    fn is_table_shown(&self) -> bool {
        self.picked_note.is_none() && self.typed_name.is_none()
    }

    /// A click on a slot's cell, the cursor put there.
    pub fn click_cell(&mut self, slot: usize, column: MapColumn) {
        if slot < self.keyswitches.len() && self.is_table_shown() {
            self.place = MapPlace::Cell(slot, column);
        }
    }

    /// A double click on a slot's cell opens what its first click put the cursor on: a name's box to type it in, a
    /// note's picker; elsewhere nothing.
    pub fn open_cell(&mut self, slot: usize, column: MapColumn) {
        if self.place != MapPlace::Cell(slot, column) || !self.is_table_shown() {
            return;
        }
        match column {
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

    /// The map answered: OK gives back the instrument and its slots to write; Cancel leaves the instrument as it was.
    pub fn answer(self, answer: AnswerButton) -> Option<(String, Vec<NamedKeyswitch>)> {
        (answer == AnswerButton::Yes).then_some((self.instrument, self.keyswitches))
    }
}

impl SetSession {
    /// Open the Keyswitch Map dialog on the instrument the Instrument page shown plays through, as K does there.
    pub fn open_keyswitch_map(&mut self) {
        let Some(instrument) = self.sounding_instrument() else { return };
        let keyswitches = instrument_keyswitches(self.document.scope(), Some(&instrument));
        let map = KeyswitchMap::new(self.document.setlist(), &instrument, keyswitches);
        self.open_dialog(OpenDialog::KeyswitchMap(Box::new(map)));
    }

    /// The Keyswitch Map's slots written to its instrument as one undo step; a refusal said, nothing changed.
    pub(crate) fn write_keyswitch_map(&mut self, instrument: &str, slots: Vec<NamedKeyswitch>) {
        let written = self.edit(|scope, _| {
            let changed =
                scope.setlist.change_instrument(instrument, |held| held.set_keyswitch_map(slots));
            changed.map_err(Refused::said)
        });
        if let Err(refused) = written {
            self.show_refusal(refused);
        }
    }
}
