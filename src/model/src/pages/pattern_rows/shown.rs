// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts a pattern's rows show: each row's label, the Degree gauge's names, and the values of cells whose text needs
//! no room measured.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_strings::{fill, labels, marks, named};

use super::cell_marks::MSG_CELL_MARKS;
use super::{data_text, described, plain_text, PatternRows, RowName};
use crate::file::constants::file_format::{
    DrawUse, PatternRowWords, SetSectionWords, CC_ROWS, DRAW_NOTE_ROWS, DRAW_RESET_ROWS,
    DRAW_VELOCITY_ROWS,
};
use crate::objects::ids::TrackId;
use crate::objects::pattern::keyswitches::slot_of_row;
use crate::objects::pattern::notes::{self, value};
use crate::objects::pattern::rows::{row_label, MIN_DEGREE};
use crate::objects::scale::KIND;
use crate::objects::setlist::shown::shown_octave;
use crate::objects::setlist::uses::clip_slots_naming;
use crate::objects::track;
use crate::pages::row_sections::RowSection;
use crate::values::scale::scale_notes;

/// The rows whose cell shows the value as held, and only on a note.
const NOTE_ROWS: [&str; 4] = [
    PatternRowWords::ACCIDENTAL,
    PatternRowWords::GATE,
    PatternRowWords::DOT,
    PatternRowWords::INVERSION,
];
/// The rows whose cell is a toggle, besides the draws' Reset rows.
const TOGGLE_ROWS: [&str; 6] = [
    PatternRowWords::ACCENT,
    PatternRowWords::GLIDE,
    PatternRowWords::TIE,
    PatternRowWords::GRAB,
    PatternRowWords::SLIDE,
    PatternRowWords::BASS_OCTAVE,
];

fn toggle_text(is_on: bool) -> String {
    if is_on { marks::MSG_TOGGLE_ON } else { marks::MSG_TOGGLE_OFF }.to_string()
}

fn is_toggle_row(name: &str) -> bool {
    TOGGLE_ROWS.contains(&name) || DRAW_RESET_ROWS.iter().any(|(_, row)| *row == name)
}

fn is_draw_use_row(name: &str) -> bool {
    DRAW_NOTE_ROWS.iter().chain(DRAW_VELOCITY_ROWS).any(|(_, row)| *row == name)
}

/// A section's heading, or its word for a section the view does not know.
fn section_name(section: &str) -> &str {
    RowSection::named(section).map_or(section, |known| known.shown_name())
}

/// The text of a step's value on a row, as the cell shows it: the mark of a value its track gives, a number row's blank,
/// the unset mark, a value's own mark, or the value.
fn value_text(name: &str, held: Option<&Data>) -> String {
    let description = described(name);
    match held {
        None if description.inherited => marks::MSG_INHERITED_CELL.to_string(),
        None if description.lowest.is_some() && !description.quiet => {
            description.default.as_ref().map_or("0".to_string(), plain_text)
        }
        None => marks::MSG_UNSET_MARK.to_string(),
        Some(held) => {
            let text = data_text(held);
            MSG_CELL_MARKS
                .iter()
                .find(|(row, _)| *row == name)
                .and_then(|(_, marks)| marks.iter().find(|(found, _)| *found == text))
                .map_or(text.clone(), |(_, mark)| mark.to_string())
        }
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
    /// The text a cell of a row of choices shows for one of them, as its picker lists it: a draw's use, else the
    /// value's mark or the value, the unset mark for none.
    pub fn value_shown(name: &str, held: Option<&Data>) -> String {
        if is_draw_use_row(name) {
            draw_use_text(held)
        } else {
            value_text(name, held)
        }
    }

    /// The value a step's cell on a row shows, whatever room the cell has: a keyswitch slot's toggle, a statement's part,
    /// the Degree on the gauge, the Octave played, a value held, a toggle, a draw's use; nothing on a rest of a row that
    /// takes no value on a rest.
    pub fn shown_value(&self, name: &str, step: usize) -> String {
        let note = self.is_note(step);
        let shows_on_rest = note || super::applies_to_rests(name);
        if let Some(slot) = slot_of_row(name) {
            return if shows_on_rest {
                toggle_text(self.slot_is_on(slot, step))
            } else {
                String::new()
            };
        }
        if let Some((kind, place)) = Self::statement_place(name) {
            return match self.statement(kind, step) {
                None => marks::MSG_UNSET_MARK.to_string(),
                Some(parts) => parts[place].map(data_text).unwrap_or_default(),
            };
        }
        let held = value(self.pattern, name, step);
        match name {
            _ if name == PatternRowWords::DEGREE => self.degree_text(step),
            _ if !note && (name == PatternRowWords::OCTAVE || NOTE_ROWS.contains(&name)) => {
                String::new()
            }
            _ if name == PatternRowWords::OCTAVE => self.octave_text(held, step),
            _ if NOTE_ROWS.contains(&name) => held.map(data_text).unwrap_or_default(),
            _ if is_draw_use_row(name) => draw_use_text(held),
            _ if !shows_on_rest => String::new(),
            _ if is_toggle_row(name) => toggle_text(held.is_some_and(Data::is_true)),
            _ => value_text(name, held),
        }
    }

    /// The Octave a note plays in, as the set's octave labels number it: its own, else the pattern's, raised by the
    /// octaves its Degree climbs past the scale's top.
    fn octave_text(&self, held: Option<&Data>, step: usize) -> String {
        let octave =
            held.and_then(Data::as_whole).map_or(self.default_octave, |whole| whole as i64);
        shown_octave(self.setlist, octave + self.octave_shift(step)).to_string()
    }

    /// A row's label: a section's heading with its open or closed mark, the Degree row's, a keyswitch slot's name, a CC
    /// lane's with its number, or the row's own.
    pub fn label(&self, row: &RowName) -> String {
        match row {
            RowName::Section(section) => {
                let mark = if self.is_open(section) {
                    marks::MSG_SECTION_OPEN_MARK
                } else {
                    marks::MSG_SECTION_CLOSED_MARK
                };
                named(
                    labels::MSG_SECTION_LABEL,
                    &[(fill::MARK, mark.into()), (fill::NAME, section_name(section).into())],
                )
            }
            RowName::Row(name) if *name == PatternRowWords::DEGREE && self.is_drum() => {
                marks::MSG_DRUM_LETTER_ROW.to_string()
            }
            RowName::Row(name) if slot_of_row(name).is_some() => {
                let slot = slot_of_row(name).unwrap_or(0);
                self.slot_names.get(slot).cloned().unwrap_or_default()
            }
            RowName::Row(name) if CC_ROWS.contains(name) => self.cc_label(name),
            RowName::Row(name) => row_label(name).to_string(),
        }
    }

    /// The names of the Degree gauge's rows, from the lowest: the scale's notes, else the degrees.
    pub fn degree_names(&self) -> Vec<String> {
        match &self.scale {
            None => {
                (MIN_DEGREE..=self.gauge_rows() as i64).map(|degree| degree.to_string()).collect()
            }
            Some(scale) => {
                let root = notes::scale_root(self.setlist, scale);
                let kind = self.setlist.named_scale(scale).map(|scale| scale.get(&KIND));
                scale_notes(&root, &kind.unwrap_or_default())
                    .split(' ')
                    .map(str::to_string)
                    .collect()
            }
        }
    }

    /// A CC lane's label with the CC number the tracks playing the pattern give it: off, the number, or varies where they
    /// differ; the plain label where no track plays it.
    fn cc_label(&self, name: &str) -> String {
        let label = row_label(name).to_string();
        let lane = CC_ROWS.iter().position(|row| *row == name).unwrap_or(0);
        let mut plays: Vec<(String, TrackId)> = Vec::new();
        for (song, _, _, track) in
            clip_slots_naming(self.setlist, SetSectionWords::PATTERNS, self.name)
        {
            if !plays.contains(&(song.clone(), track)) {
                plays.push((song, track));
            }
        }
        let mut numbers: Vec<Option<i64>> = Vec::new();
        for (song, track) in plays {
            let number = self
                .setlist
                .song(&song)
                .and_then(|song| song.track(track))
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

    /// The Degree cell's text: a drum's letter as held; else the degree on the gauge, marked where it stands above the
    /// gauge's top.
    fn degree_text(&self, step: usize) -> String {
        if !self.has_gauge() {
            let held = value(self.pattern, PatternRowWords::DEGREE, step);
            return held.map(data_text).unwrap_or_default();
        }
        let Some(degree) = self.shown_degree(step) else {
            return String::new();
        };
        let over =
            if degree > self.gauge_rows() as i64 { marks::MSG_OVER_THE_TOP_MARK } else { "" };
        format!("{degree}{over}")
    }
}
