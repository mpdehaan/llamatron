// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of a pattern's steps, a row each, as the box of a section under the notes lists them: which rows a
//! section has for the pattern, and what they read from it.

pub mod edits;
pub mod shown;

use std::cell::OnceCell;

use llamatron_core::data::Data;
use llamatron_strings::reprs;
use llamatron_strings::utils::pairs::lookup;

use crate::addresses::scope::ReadScope;
use crate::file::constants::file_format::{
    PatternRowWords, CC_ROWS, DRAW_NAMES, DRAW_NOTE_ROWS, DRAW_RESET_ROWS, DRAW_VELOCITY_ROWS,
};
use crate::objects::ids::TrackId;
use crate::objects::pattern::keyswitches::{
    instrument_keyswitches, keyswitch_instrument, slot_name, slot_of_row, slot_rows, SLOT_ROWS,
};
use crate::objects::pattern::notes::{self, value};
use crate::objects::pattern::rows::{
    copied_value, plain_data, Plain, RowDescription, ROW_DESCRIPTIONS,
};
use crate::objects::pattern::Pattern;
use crate::pages::opened_from::OpenedFrom;
use crate::pages::row_sections::RowSection;

/// The rows of the draws of a pattern's steps: a draw's note, its velocity and its reset, each by the draw's name.
const DRAW_ROWS: [&[(&str, &str)]; 3] = [DRAW_NOTE_ROWS, DRAW_VELOCITY_ROWS, DRAW_RESET_ROWS];

/// The settings of a pattern's steps, with the keyswitch slots of the pattern's instrument with their names.
pub struct PatternRows<'a> {
    scope: ReadScope<'a>,
    pattern: &'a Pattern,
    name: &'a str,
    keyswitch_slots: Vec<usize>,
    slot_names: Vec<String>,
    players: OnceCell<Vec<(String, TrackId)>>,
}

#[expect(
    clippy::expect_used,
    reason = "a section has only rows that the schema describes, every one reached by the key tour's sweep"
)]
pub fn described(row: &str) -> &'static RowDescription {
    let row = if slot_of_row(row).is_some() { PatternRowWords::KEYSWITCH } else { row };
    ROW_DESCRIPTIONS.iter().find(|found| found.name == row).expect("every row is described")
}

/// The number a blank step of a number row plays at, which stepping or typing it starts from: the row's default, else 0.
fn blank_number(row: &str) -> i64 {
    match described(row).default {
        Some(Plain::Whole(whole)) => whole,
        _ => 0,
    }
}

pub fn data_text(value: &Data) -> String {
    match value {
        Data::Text(text) => text.clone(),
        Data::Whole(whole) => whole.to_string(),
        Data::Bool(flag) => if *flag { "True" } else { "False" }.to_string(),
        Data::List(items) => format!(
            "[{}]",
            items.iter().map(data_text).collect::<Vec<_>>().join(reprs::REPR_ITEMS_JOIN)
        ),
        _ => String::new(),
    }
}

fn applies_to_rests(name: &str) -> bool {
    name == PatternRowWords::GRAB
        || name == PatternRowWords::SLIDE
        || CC_ROWS.contains(&name)
        || DRAW_ROWS.iter().any(|by_draw| by_draw.iter().any(|(_, row)| *row == name))
}

impl<'a> PatternRows<'a> {
    /// None where the set has no pattern of that name.
    pub fn new(
        scope: ReadScope<'a>,
        (name, opened_from): (&'a str, OpenedFrom),
    ) -> Option<PatternRows<'a>> {
        let pattern = scope.setlist().pattern(name)?;
        let instrument = keyswitch_instrument(scope, name, opened_from.track());
        let keyswitch_slots = slot_rows(scope, name, instrument.as_deref());
        let keyswitches = instrument_keyswitches(scope, instrument.as_deref());
        let slot_names = (0..keyswitches.len()).map(|slot| slot_name(&keyswitches, slot)).collect();
        Some(PatternRows {
            scope,
            pattern,
            name,
            keyswitch_slots,
            slot_names,
            players: OnceCell::new(),
        })
    }

    pub fn pattern(&self) -> &'a Pattern {
        self.pattern
    }

    /// The value that `Bksp` gives a step of a row: the song's that a new note copies, or none.
    fn cleared_value(&self, row: &str) -> Option<Data> {
        copied_value(row, self.scope.song())
    }

    /// The rows of the draws that the song has filled in, each draw's note, then its velocity, then its reset.
    fn draw_rows(&self) -> Vec<&'static str> {
        let draws = self.scope.song().draws();
        let is_filled =
            |draw: &&str| draws.iter().any(|(name, slots)| name == draw && slots.has_filled_slot());
        let filled: Vec<&str> = DRAW_NAMES.iter().copied().filter(is_filled).collect();
        DRAW_ROWS
            .iter()
            .flat_map(|by_draw| filled.iter().filter_map(|draw| lookup(by_draw, draw).copied()))
            .collect()
    }

    /// The rows of a section's settings, by the row's word, that the pattern has.
    pub fn section_rows(&self, section: RowSection) -> Vec<&'static str> {
        let rows = match section {
            RowSection::Velocity => vec![PatternRowWords::VELOCITY, PatternRowWords::ACCENT],
            RowSection::Timing => vec![
                PatternRowWords::DOT,
                PatternRowWords::GLIDE,
                PatternRowWords::RATCHET,
                PatternRowWords::RATCHET_OFFSET,
            ],
            RowSection::Keyswitch => {
                self.keyswitch_slots.iter().map(|slot| SLOT_ROWS[*slot]).collect()
            }
            RowSection::Ccs => CC_ROWS.iter().copied().chain([PatternRowWords::SLIDE]).collect(),
            RowSection::Draws => self.draw_rows(),
            RowSection::Advanced => vec![PatternRowWords::PROBABILITY, PatternRowWords::GRAB],
        };
        let is_drum = self.pattern.is_drum();
        rows.into_iter().filter(|row| !is_drum || described(row).in_drum_patterns).collect()
    }

    /// The row at a place among a section's rows, the last where there are fewer; none where the section has none.
    pub fn row_at(&self, section: RowSection, place: usize) -> Option<&'static str> {
        let rows = self.section_rows(section);
        rows.get(place).or(rows.last()).copied()
    }

    /// The sections with a row that the pattern has, each of which has a box under the notes.
    pub fn boxed_sections(&self) -> Vec<RowSection> {
        let has_row = |section: &RowSection| !self.section_rows(*section).is_empty();
        RowSection::ALL.into_iter().filter(has_row).collect()
    }

    /// Whether any step has a value of its own in a section: one that differs from what a new note gets there.
    pub fn has_settings(&self, section: RowSection) -> bool {
        self.section_rows(section).into_iter().any(|row| self.has_own_value(row))
    }

    fn has_own_value(&self, row: &str) -> bool {
        let steps = self.pattern.step_count() as usize;
        if let Some(slot) = slot_of_row(row) {
            return (0..steps).any(|step| self.slot_is_on(slot, step) && !self.blocked(row, step));
        }
        let description = described(row);
        let default = description.default.unwrap_or(description.blank);
        let default = self.cleared_value(row).unwrap_or_else(|| plain_data(&default));
        let differs =
            |step| value(self.pattern, row, step).is_some_and(|stored| *stored != default);
        (0..steps).any(|step| differs(step) && !self.blocked(row, step))
    }

    pub fn slot_is_on(&self, slot: usize, step: usize) -> bool {
        value(self.pattern, PatternRowWords::KEYSWITCH, step)
            .and_then(Data::as_list)
            .is_some_and(|slots| slots.iter().any(|each| each.as_whole() == Some(slot as i128)))
    }

    pub fn is_note(&self, step: usize) -> bool {
        notes::has_sound(self.pattern, step)
    }

    pub fn blocked(&self, name: &str, step: usize) -> bool {
        !(self.is_note(step) || applies_to_rests(name))
    }
}
