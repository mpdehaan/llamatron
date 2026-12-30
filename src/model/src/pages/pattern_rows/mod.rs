// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of a pattern's steps, a row each, as the box of a section under the notes and the window of a note list
//! them: which rows a section has for the pattern, and what they read from it.

pub mod edits;
pub mod shown;

use std::cell::OnceCell;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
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
use crate::objects::pattern::rows::{Plain, RowDescription, ROW_DESCRIPTIONS};
use crate::objects::pattern::Pattern;
use crate::objects::setlist::Setlist;
use crate::objects::song::{self, Song};
use crate::pages::row_sections::RowSection;

/// The rows of the draws of a pattern's steps: a draw's note, its velocity and its reset, each by the draw's name.
const DRAW_ROWS: [&[(&str, &str)]; 3] = [DRAW_NOTE_ROWS, DRAW_VELOCITY_ROWS, DRAW_RESET_ROWS];

/// A pattern's rows read from the set: the pattern, the velocity a step without its own plays at, and the keyswitch
/// slots its instrument offers, with their names.
pub struct PatternRows<'a> {
    setlist: &'a Setlist,
    song: &'a Song,
    pattern: &'a Pattern,
    name: &'a str,
    default_velocity: i64,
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

/// Whether a row takes a value on a rest as well as on a note.
fn applies_to_rests(name: &str) -> bool {
    name == PatternRowWords::TIE
        || name == PatternRowWords::SLIDE
        || CC_ROWS.contains(&name)
        || DRAW_ROWS.iter().any(|by_draw| by_draw.iter().any(|(_, row)| *row == name))
}

impl<'a> PatternRows<'a> {
    /// A pattern's rows, read on a song of the set, as the pattern plays on the track its page was opened from, where
    /// it was; none where the set has no pattern of that name.
    pub fn new(
        scope: ReadScope<'a>,
        (name, opened_track): (&'a str, Option<TrackId>),
    ) -> Option<PatternRows<'a>> {
        let setlist = scope.setlist();
        let song = scope.song();
        let pattern = setlist.pattern(name)?;
        let instrument = keyswitch_instrument(scope, name, opened_track);
        let keyswitch_slots = slot_rows(scope, name, instrument.as_deref());
        let keyswitches = instrument_keyswitches(scope, instrument.as_deref());
        let slot_names = (0..keyswitches.len()).map(|slot| slot_name(&keyswitches, slot)).collect();
        Some(PatternRows {
            setlist,
            song,
            pattern,
            name,
            default_velocity: song.get(&song::DEFAULT_VELOCITY),
            keyswitch_slots,
            slot_names,
            players: OnceCell::new(),
        })
    }

    pub fn pattern(&self) -> &'a Pattern {
        self.pattern
    }

    /// The number a blank step of a number row plays at, which stepping or typing it starts from: the row's default; for
    /// the row whose blank plays its song's value, Velocity, the song's Default velocity; else 0.
    pub fn blank_number(&self, row: &str) -> i64 {
        let described = described(row);
        match described.default {
            Some(Plain::Whole(whole)) => whole,
            _ if described.inherited => self.default_velocity,
            _ => 0,
        }
    }

    /// Whether a step's cell on a row shows that it plays the value its song gives: a sounding step, or a rest on
    /// a row that applies to rests, with no value of its own on a row whose blank plays it.
    pub fn is_inherited(&self, name: &str, step: usize) -> bool {
        described(name).inherited
            && value(self.pattern, name, step).is_none()
            && (self.is_note(step) || applies_to_rests(name))
    }

    /// The rows of the draws that the song has filled in, each draw's note, then its velocity, then its reset.
    fn draw_rows(&self) -> Vec<&'static str> {
        let is_filled = |draw: &&str| {
            self.song.draws().iter().any(|(name, slots)| name == draw && slots.has_filled_slot())
        };
        let filled: Vec<&str> = DRAW_NAMES.iter().copied().filter(is_filled).collect();
        DRAW_ROWS
            .iter()
            .flat_map(|by_draw| filled.iter().filter_map(|draw| lookup(by_draw, draw).copied()))
            .collect()
    }

    /// The rows of a section's settings, by the row's word, that the pattern has.
    pub fn section_rows(&self, section: RowSection) -> Vec<&'static str> {
        let rows = match section {
            RowSection::Chord => vec![
                PatternRowWords::CHORD,
                PatternRowWords::INVERSION,
                PatternRowWords::DOUBLE,
                PatternRowWords::CHORD_SCALE,
                PatternRowWords::OMIT,
                PatternRowWords::BASS,
                PatternRowWords::BASS_OCTAVE,
                PatternRowWords::TENSION,
            ],
            RowSection::Velocity => vec![
                PatternRowWords::VELOCITY,
                PatternRowWords::ACCENT,
                PatternRowWords::PROBABILITY,
            ],
            RowSection::Timing => vec![
                PatternRowWords::DOT,
                PatternRowWords::TIE,
                PatternRowWords::GLIDE,
                PatternRowWords::RATCHET,
                PatternRowWords::RATCHET_OFFSET,
            ],
            RowSection::Keyswitch => {
                self.keyswitch_slots.iter().map(|slot| SLOT_ROWS[*slot]).collect()
            }
            RowSection::Ccs => CC_ROWS.iter().copied().chain([PatternRowWords::SLIDE]).collect(),
            RowSection::Draws => self.draw_rows(),
            RowSection::Grab => vec![PatternRowWords::GRAB],
        };
        let is_drum = self.pattern.is_drum();
        rows.into_iter().filter(|row| !is_drum || described(row).in_drum_patterns).collect()
    }

    /// The sections with a setting that a note of the pattern has, each with the rows of its settings, the slots of the
    /// keyswitches one row.
    pub(crate) fn note_sections(&self) -> Vec<(RowSection, Vec<&'static str>)> {
        let settings = |section: RowSection| {
            let mut rows: Vec<&'static str> =
                self.section_rows(section).into_iter().map(|row| described(row).name).collect();
            rows.dedup();
            (!rows.is_empty()).then_some((section, rows))
        };
        RowSection::ALL.into_iter().filter_map(settings).collect()
    }

    /// The sections that have a box under the notes, with a row for the pattern.
    pub fn boxed_sections(&self) -> Vec<RowSection> {
        let has_row = |section: &RowSection| !self.section_rows(*section).is_empty();
        RowSection::UNDER_NOTES.into_iter().filter(has_row).collect()
    }

    /// The row the cursor is on in a section's box, by its place among the box's rows, limited to the last, with that
    /// place; none for a section with no row.
    pub fn row_at(&self, section: RowSection, place: usize) -> Option<(usize, &'static str)> {
        let rows = self.section_rows(section);
        let place = place.min(rows.len().checked_sub(1)?);
        Some((place, rows[place]))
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
        if name == PatternRowWords::TIE {
            return self.is_note(step);
        }
        !(self.is_note(step) || applies_to_rests(name))
    }
}
