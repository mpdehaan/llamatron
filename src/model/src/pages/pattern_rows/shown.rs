// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts a pattern's rows show: each row's label, and the values of cells whose text needs no room measured.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_strings::{fill, labels, marks, named};

use super::{data_text, described, PatternRows};
use crate::file::constants::file_format::{DrawUse, SetSectionWords, CC_ROWS};
use crate::objects::ids::TrackId;
use crate::objects::pattern::keyswitches::slot_of_row;
use crate::objects::pattern::notes::value;
use crate::objects::pattern::rows::{plain_text, row_label, CellText};
use crate::objects::setlist::uses::clip_slots_naming;
use crate::objects::track;

fn toggle_text(is_on: bool) -> String {
    if is_on { marks::MSG_TOGGLE_ON } else { marks::MSG_TOGGLE_OFF }.to_string()
}

/// The text of a step's value on a row, as the cell shows it: the mark of a value its track gives, a number row's blank,
/// the unset mark, or the value.
fn value_text(name: &str, held: Option<&Data>) -> String {
    let description = described(name);
    match held {
        None if description.inherited => marks::MSG_INHERITED_CELL.to_string(),
        None if description.lowest.is_some() && !description.quiet => {
            description.default.as_ref().map_or_else(|| 0.to_string(), plain_text)
        }
        None => marks::MSG_UNSET_MARK.to_string(),
        Some(held) => data_text(held),
    }
}

/// The text of a step's use of a draw: adds, subtracts, or the toggle off.
fn draw_use_text(held: Option<&Data>) -> String {
    match held {
        Some(Data::Whole(use_of)) if *use_of == DrawUse::ADD as i128 => {
            marks::MSG_REGISTER_ADDS.to_string()
        }
        Some(Data::Bool(true)) => marks::MSG_REGISTER_ADDS.to_string(),
        Some(Data::Whole(use_of)) if *use_of == DrawUse::SUBTRACT as i128 => {
            marks::MSG_REGISTER_SUBTRACTS.to_string()
        }
        _ => marks::MSG_TOGGLE_OFF.to_string(),
    }
}

impl PatternRows<'_> {
    /// The text a cell of a row of choices shows for one of them, as its picker lists it: a draw's use, else the value,
    /// the unset mark for none.
    pub fn value_shown(name: &str, held: Option<&Data>) -> String {
        if described(name).cell == CellText::DrawUse {
            draw_use_text(held)
        } else {
            value_text(name, held)
        }
    }

    /// The value a step's cell on a row shows, whatever room the cell has: a keyswitch slot's toggle, the step's own
    /// value, a toggle, a draw's use; nothing on a rest of a row that takes no value on a rest.
    pub fn shown_value(&self, name: &str, step: usize) -> String {
        let shows_on_rest = self.is_note(step) || super::applies_to_rests(name);
        if let Some(slot) = slot_of_row(name) {
            return if shows_on_rest {
                toggle_text(self.slot_is_on(slot, step))
            } else {
                String::new()
            };
        }
        let held = value(self.pattern, name, step);
        let description = described(name);
        match description.cell {
            CellText::NoteValue if !self.is_note(step) => String::new(),
            CellText::NoteValue => held.map(data_text).unwrap_or_default(),
            CellText::DrawUse => draw_use_text(held),
            CellText::Value if !shows_on_rest => String::new(),
            CellText::Value if description.is_toggle() => {
                toggle_text(held.is_some_and(Data::is_true))
            }
            CellText::Value => value_text(name, held),
        }
    }

    /// A row's label: a keyswitch slot's name, a CC's with its number, or the row's own.
    pub fn label(&self, row: &str) -> String {
        if let Some(slot) = slot_of_row(row) {
            return self.slot_names.get(slot).cloned().unwrap_or_default();
        }
        if CC_ROWS.contains(&row) {
            return self.cc_label(row);
        }
        row_label(row).to_string()
    }

    /// The songs and tracks whose clips play the pattern, each once, found the first time a CC's label asks, as the
    /// labels of every CC ask on each drawing.
    fn players(&self) -> &[(String, TrackId)] {
        self.players.get_or_init(|| {
            let mut plays: Vec<(String, TrackId)> = Vec::new();
            let setlist = self.scope.setlist();
            for (song, _, track) in clip_slots_naming(setlist, SetSectionWords::PATTERNS, self.name)
            {
                if !plays.contains(&(song.clone(), track)) {
                    plays.push((song, track));
                }
            }
            plays
        })
    }

    /// A CC lane's label with the CC number the tracks playing the pattern give it: off, the number, or varies where they
    /// differ; the plain label where no track plays it.
    fn cc_label(&self, name: &str) -> String {
        let label = row_label(name).to_string();
        let lane = CC_ROWS.iter().position(|row| *row == name).unwrap_or(0);
        let mut numbers: Vec<Option<i64>> = Vec::new();
        for (song, track) in self.players() {
            let number = self
                .scope
                .setlist()
                .song(song)
                .and_then(|song| song.track(*track))
                .and_then(|held| held.get(&track::CC).get(lane).copied().flatten());
            if !numbers.contains(&number) {
                numbers.push(number);
            }
        }
        if numbers.is_empty() {
            return label;
        }
        let number = match numbers.as_slice() {
            [None] => marks::MSG_CC_LANE_OFF.to_string(),
            [Some(number)] => number.to_string(),
            _ => marks::MSG_CC_LANE_VARIES.to_string(),
        };
        named(
            labels::MSG_CC_ROW_LABEL,
            &[(fill::LABEL, label.as_str().into()), (fill::NUMBER, number.as_str().into())],
        )
    }
}
