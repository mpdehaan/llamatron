// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern's rows as the pattern editor's rows view lists them: which rows it has under which sections, and what they
//! read from the pattern.

mod cell_marks;
pub mod edits;
pub mod shown;
pub mod statements;

use std::cell::OnceCell;
use std::collections::BTreeSet;

use llamatron_core::data::Data;
use llamatron_strings::reprs;
use llamatron_synthesis::constants::file_format::LfoWords;

use crate::addresses::scope::ReadScope;
use crate::constants::row_sections::{DRAW_APPLY, KEYSWITCH_SECTION};
use crate::file::constants::file_format::{
    PatternRowWords, StepStatement, TrackWords, CC_ROWS, DRAW_NAMES, DRAW_NOTE_ROWS,
    DRAW_RESET_ROWS, DRAW_VELOCITY_ROWS, STATEMENT_ROWS,
};
use crate::objects::ids::TrackId;
use crate::objects::pattern::keyswitches::{
    instrument_keyswitches, keyswitch_instrument, slot_name, slot_of_row, slot_rows, SLOT_ROWS,
};
use crate::objects::pattern::notes::{self, pattern_scale, value};
use crate::objects::pattern::rows::{Plain, RowDescription, MIN_DEGREE, ROW_DESCRIPTIONS};
use crate::objects::pattern::Pattern;
use crate::objects::setlist::Setlist;
use crate::objects::song::Song;
use crate::pages::row_sections::RowSection;

/// The Degree gauge's rows where the pattern plays in no scale: the seven degrees of a diatonic scale.
const GAUGE_ROWS_WITHOUT_SCALE: usize = 7;

/// The rows above the sections, Degree and Octave, which never scroll.
pub const PINNED_ROWS: usize = 2;

/// A row of the rows view: a row of the pattern's steps by its word, or a section's heading by the section's word.
#[derive(Clone, Debug, PartialEq)]
pub enum RowName {
    Row(&'static str),
    Section(&'static str),
}

/// A pattern's rows read from the set, with the sections open: the pattern, the scale it plays in, the octave and
/// velocity a step without its own plays at, and the keyswitch slots its instrument offers, with their names and the
/// hint shown while the cursor is on them.
pub struct PatternRows<'a> {
    setlist: &'a Setlist,
    song: &'a Song,
    pattern: &'a Pattern,
    name: &'a str,
    scale: Option<String>,
    open: &'a BTreeSet<RowSection>,
    default_octave: i64,
    default_velocity: i64,
    keyswitch_slots: Vec<usize>,
    slot_names: Vec<String>,
    players: OnceCell<Vec<(String, TrackId)>>,
}

#[expect(
    clippy::expect_used,
    reason = "the rows view's sections hold only rows the schema describes, every one reached by the key tour's sweep"
)]
pub fn described(row: &str) -> &'static RowDescription {
    let row = if slot_of_row(row).is_some() { PatternRowWords::KEYSWITCH } else { row };
    ROW_DESCRIPTIONS.iter().find(|found| found.name == row).expect("every row is described")
}

pub fn plain_text(value: &Plain) -> String {
    match value {
        Plain::Text(text) => text.to_string(),
        Plain::Whole(whole) => whole.to_string(),
        Plain::Flag(flag) => if *flag { "True" } else { "False" }.to_string(),
        _ => String::new(),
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

/// Whether a row takes a value on a rest as well as on a note.
fn applies_to_rests(name: &str) -> bool {
    name == PatternRowWords::DEGREE
        || name == PatternRowWords::TIE
        || name == PatternRowWords::GRAB
        || name == PatternRowWords::SLIDE
        || CC_ROWS.contains(&name)
        || DRAW_NOTE_ROWS
            .iter()
            .chain(DRAW_VELOCITY_ROWS)
            .chain(DRAW_RESET_ROWS)
            .any(|(_, row)| *row == name)
        || STATEMENT_ROWS.iter().any(|(_, rows)| rows.contains(&name))
}

fn section_rows_of(section: &str) -> Vec<&'static str> {
    let Some(section) = RowSection::named(section) else {
        return Vec::new();
    };
    let draw_rows = || {
        DRAW_NOTE_ROWS
            .iter()
            .chain(DRAW_VELOCITY_ROWS)
            .chain(DRAW_RESET_ROWS)
            .map(|(_, row)| *row)
            .collect()
    };
    let statements = |kind: &str| {
        STATEMENT_ROWS
            .iter()
            .find(|(found, _)| *found == kind)
            .map_or(Vec::new(), |(_, rows)| rows.to_vec())
    };
    match section {
        RowSection::Basics => {
            vec![PatternRowWords::ACCIDENTAL, PatternRowWords::VELOCITY, PatternRowWords::ACCENT]
        }
        RowSection::Chord => vec![
            PatternRowWords::CHORD,
            PatternRowWords::TENSION,
            PatternRowWords::CHORD_SCALE,
            PatternRowWords::INVERSION,
            PatternRowWords::DOUBLE,
            PatternRowWords::OMIT,
            PatternRowWords::BASS,
            PatternRowWords::BASS_OCTAVE,
        ],
        RowSection::Timing => vec![
            PatternRowWords::TIE,
            PatternRowWords::GATE,
            PatternRowWords::DOT,
            PatternRowWords::GLIDE,
        ],
        RowSection::Keyswitch => vec![PatternRowWords::KEYSWITCH],
        RowSection::Advanced => {
            vec![
                PatternRowWords::PROBABILITY,
                PatternRowWords::RATCHET,
                PatternRowWords::RATCHET_OFFSET,
                PatternRowWords::GRAB,
            ]
        }
        RowSection::Ccs => {
            let mut rows = CC_ROWS.to_vec();
            rows.push(PatternRowWords::SLIDE);
            rows
        }
        RowSection::UseDraws => draw_rows(),
        RowSection::StopWhen => statements(StepStatement::STOP),
        RowSection::RestartWhen => statements(LfoWords::RESTART),
        RowSection::MuteWhen => statements(TrackWords::MUTE),
    }
}

/// A degree by its place in the scale, from 1, and the octaves it climbs past the scale's top.
struct DegreeInScale {
    degree: i64,
    octaves: i64,
}

impl<'a> PatternRows<'a> {
    /// A pattern's rows, read on a song of the set, as the pattern plays on the track its page was opened from, where
    /// it was, with the sections open; none where the set has no pattern of that name.
    pub fn new(
        scope: ReadScope<'a>,
        (name, opened_track): (&'a str, Option<TrackId>),
        open: &'a BTreeSet<RowSection>,
    ) -> Option<PatternRows<'a>> {
        let setlist = scope.setlist();
        let song = scope.song();
        let pattern = setlist.pattern(name)?;
        let (instrument, _) = keyswitch_instrument(scope, name, opened_track);
        let keyswitch_slots = slot_rows(scope, name, instrument.as_deref());
        let keyswitches = instrument_keyswitches(scope, instrument.as_deref());
        let slot_names = (0..keyswitches.len()).map(|slot| slot_name(&keyswitches, slot)).collect();
        Some(PatternRows {
            setlist,
            song,
            pattern,
            name,
            scale: pattern_scale(setlist, song, name),
            open,
            default_octave: setlist.pattern_default_octave(pattern),
            default_velocity: song.default_velocity_of(opened_track),
            keyswitch_slots,
            slot_names,
            players: OnceCell::new(),
        })
    }

    pub fn setlist(&self) -> &'a Setlist {
        self.setlist
    }

    pub fn pattern(&self) -> &'a Pattern {
        self.pattern
    }

    /// The scale the pattern plays in where it has one.
    pub fn scale(&self) -> Option<&str> {
        self.scale.as_deref()
    }

    /// The number a blank step of a number row plays at, which stepping or typing it starts from: the row's default; for
    /// the row whose blank plays its track's value, Velocity, the Default velocity of the track the page was opened
    /// from, else the song's; else 0.
    pub fn blank_number(&self, row: &str) -> i64 {
        let described = described(row);
        match described.default {
            Some(Plain::Whole(whole)) => whole,
            _ if described.inherited => self.default_velocity,
            _ => 0,
        }
    }

    /// Whether a step's cell on a row shows that it plays the value its track or song gives: a sounding step, or a rest
    /// on a row that applies to rests, with no value of its own on a row whose blank plays it.
    pub fn is_inherited(&self, name: &str, step: usize) -> bool {
        described(name).inherited
            && value(self.pattern, name, step).is_none()
            && (self.is_note(step) || applies_to_rests(name))
    }

    pub fn is_drum(&self) -> bool {
        self.pattern.is_drum()
    }

    pub fn scale_size(&self) -> Option<usize> {
        self.scale.as_ref().map(|scale| notes::scale_half_steps(self.setlist, scale).len())
    }

    fn section_rows(&self, section: &str) -> Vec<&'static str> {
        if section == KEYSWITCH_SECTION {
            if self.is_drum() && !described(PatternRowWords::KEYSWITCH).in_drum_patterns {
                return Vec::new();
            }
            return self.keyswitch_slots.iter().map(|slot| SLOT_ROWS[*slot]).collect();
        }
        let mut names = section_rows_of(section);
        if section == DRAW_APPLY {
            let filled: Vec<&str> = DRAW_NAMES
                .iter()
                .filter(|draw| {
                    self.song
                        .draws()
                        .iter()
                        .any(|(name, held)| name == *draw && held.has_filled_slot())
                })
                .copied()
                .collect();
            names = [DRAW_NOTE_ROWS, DRAW_VELOCITY_ROWS, DRAW_RESET_ROWS]
                .iter()
                .flat_map(|by_draw| {
                    filled.iter().filter_map(|draw| {
                        by_draw.iter().find(|(name, _)| name == draw).map(|(_, row)| *row)
                    })
                })
                .collect();
        }
        if self.is_drum() {
            names.retain(|row| described(row).in_drum_patterns);
        }
        names
    }

    /// The words of the sections the view shows: those with a row for the pattern.
    pub fn shown_sections(&self) -> Vec<&'static str> {
        RowSection::ALL
            .into_iter()
            .map(RowSection::word)
            .filter(|section| !self.section_rows(section).is_empty())
            .collect()
    }

    pub fn is_open(&self, section: &str) -> bool {
        RowSection::named(section).is_some_and(|section| self.open.contains(&section))
    }

    pub fn reachable_rows(&self) -> Vec<RowName> {
        let mut names =
            vec![RowName::Row(PatternRowWords::DEGREE), RowName::Row(PatternRowWords::OCTAVE)];
        for section in self.shown_sections() {
            names.push(RowName::Section(section));
            if self.is_open(section) {
                names.extend(self.section_rows(section).into_iter().map(RowName::Row));
            }
        }
        names
    }

    /// The row the cursor reaches at a place among the reachable rows, held to the last, with its place.
    pub fn reachable_row(&self, place: usize) -> (usize, RowName) {
        let mut rows = self.reachable_rows();
        let place = place.min(rows.len() - 1);
        (place, rows.swap_remove(place))
    }

    pub fn every_row(&self) -> Vec<RowName> {
        let mut names =
            vec![RowName::Row(PatternRowWords::DEGREE), RowName::Row(PatternRowWords::OCTAVE)];
        for section in self.shown_sections() {
            names.push(RowName::Section(section));
            names.extend(self.section_rows(section).into_iter().map(RowName::Row));
        }
        names
    }

    /// Whether the Degree row is a gauge of the scale's degrees: on every pattern but a drum's, whose Degree row holds
    /// letters.
    pub fn has_gauge(&self) -> bool {
        !self.is_drum()
    }

    /// The rows of the Degree gauge: the scale's notes, else the degrees of a diatonic scale.
    pub fn gauge_rows(&self) -> usize {
        self.scale_size().unwrap_or(GAUGE_ROWS_WITHOUT_SCALE)
    }

    /// The degree a step holds as its place in the scale, and the octaves it climbs past the scale's top; the degree as
    /// it is held where the pattern plays in no one scale. None on a rest and on a drum's letter.
    fn degree_in_scale(&self, step: usize) -> Option<DegreeInScale> {
        let held = value(self.pattern, PatternRowWords::DEGREE, step)?.as_i64()?;
        let Some(size) = self.scale_size().filter(|_| self.has_gauge()) else {
            return Some(DegreeInScale { degree: held, octaves: 0 });
        };
        let (from_root, size) = (held - MIN_DEGREE, size as i64);
        let degree = from_root.rem_euclid(size) + MIN_DEGREE;
        Some(DegreeInScale { degree, octaves: from_root.div_euclid(size) })
    }

    /// The Degree a step's cell shows.
    pub fn shown_degree(&self, step: usize) -> Option<i64> {
        self.degree_in_scale(step).map(|placed| placed.degree)
    }

    /// The octaves a step's degree climbs past the scale's top.
    fn octaves_climbed(&self, step: usize) -> i64 {
        self.degree_in_scale(step).map_or(0, |placed| placed.octaves)
    }

    /// The octave a step plays in, as the pattern stores octaves: its own, else the pattern's, raised by the octaves
    /// its degree climbs past the scale's top.
    fn played_octave(&self, step: usize) -> i64 {
        let own = value(self.pattern, PatternRowWords::OCTAVE, step).and_then(Data::as_i64);
        own.unwrap_or(self.default_octave) + self.octaves_climbed(step)
    }

    pub fn degree_limit(&self) -> usize {
        self.scale_size().unwrap_or_else(|| notes::degree_limit(self.setlist, self.song, self.name))
    }

    pub fn slot_is_on(&self, slot: usize, step: usize) -> bool {
        value(self.pattern, PatternRowWords::KEYSWITCH, step)
            .and_then(Data::as_list)
            .is_some_and(|slots| slots.iter().any(|each| each.as_whole() == Some(slot as i128)))
    }

    pub fn is_note(&self, step: usize) -> bool {
        notes::has_sound(self.pattern, step)
    }

    pub fn statement_place(name: &str) -> Option<(&'static str, usize)> {
        STATEMENT_ROWS.iter().find_map(|(kind, rows)| {
            rows.iter().position(|row| *row == name).map(|place| (*kind, place))
        })
    }

    /// The parts of a step's statement, or None if the step has no statement of this kind.
    pub fn statement(&self, kind: &str, step: usize) -> Option<Vec<Option<&'a Data>>> {
        let rows = STATEMENT_ROWS.iter().find(|(found, _)| *found == kind)?.1;
        let parts: Vec<Option<&Data>> =
            rows.iter().map(|row| value(self.pattern, row, step)).collect();
        parts[0]?;
        Some(parts)
    }

    pub fn blocked(&self, name: &str, step: usize) -> bool {
        if name == PatternRowWords::TIE {
            return self.is_note(step);
        }
        if name == PatternRowWords::TENSION
            || name == PatternRowWords::INVERSION
            || name == PatternRowWords::CHORD_SCALE
        {
            let chorded = name == PatternRowWords::CHORD_SCALE
                || value(self.pattern, PatternRowWords::CHORD, step).is_some();
            return !self.is_note(step) || !chorded;
        }
        if let Some((kind, place)) = Self::statement_place(name) {
            if kind == LfoWords::RESTART && step == 0 {
                return true;
            }
            if place == 0 {
                return false;
            }
            return self.statement(kind, step).is_none_or(|parts| parts[place].is_none());
        }
        !(self.is_note(step) || applies_to_rests(name))
    }
}
