// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Converts between a pattern's notes and the piano roll's rows, and gives each row its label.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use llamatron_core::data::Data;
use llamatron_math::Rational;
use llamatron_midi::MAX_MIDI_NUMBER;
use llamatron_music_theory::constants::characters;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::{fill, labels, marks, named};

use crate::addresses::scope::ReadScope;
use crate::file::constants::file_format;
use crate::file::constants::file_format::PatternRowWords;
use crate::fundamentals::chord_text::ChordScale;
use crate::objects::instrument::listened_instrument::listened_instrument;
use crate::objects::pattern::chord_tones::{
    chord_tones, step_scale, tone_half_steps, SpelledDegreeTuple,
};
use crate::objects::pattern::notes::{
    self, covering_notes, letter_name, pattern_octave_range, pattern_scale, scale_half_steps,
    scale_root, value, StepNote,
};
use crate::objects::pattern::roll_notes::{RollNote, RollNotes};
use crate::objects::pattern::rows::MIN_DEGREE;
use crate::objects::pattern::Pattern;
use crate::objects::scale::NamedScale;
use crate::objects::setlist::shown::{drums_from, shown_note_name, shown_octave};
use crate::objects::setlist::Setlist;
use crate::values::note::{Expression, Note, Spelling, MAX_OCTAVE, MIN_OCTAVE};
use crate::values::scale::SPELLING_OCTAVE;
use crate::values::tables::note::ROOT_NAMES;

/// The notes of a scale of seven, the fewest degrees a pattern without a scale has rows for.
pub const DIATONIC_NOTES: usize = 7;
/// The letter a drum's step that grabs a note and names none is drawn on.
const GRABBED_LETTER: &str = "C";

/// What the roll's rows stand for, as the pattern's kind and scale say: a scale's notes in every octave, with the half
/// steps between them that the pattern plays; a melodic pattern's degrees, where it plays in no scale; or every half
/// step by its letter, as a drum voice's Note row writes it (3895 A).
#[derive(Clone, Debug, PartialEq, Eq)]
enum RollPitches {
    Scale(String),
    Degrees,
    HalfSteps,
}

/// A pattern as the piano roll shows it: its rows in every octave, the notes drawn on them, the step whose note is the
/// last to start by each step, and whether its notes sound for as long as they last.
pub struct Roll<'a> {
    pub setlist: &'a Setlist,
    pub pattern: &'a Pattern,
    pitches: RollPitches,
    size: i64,
    pub per_octave: i64,
    scale_steps: Vec<i64>,
    pub step_size: Rational,
    pub covering: BTreeMap<usize, usize>,
    drawn_notes: RollNotes,
    pub default_octave: i64,
    octaves: Option<(i64, i64)>,
    plays_lengths: bool,
}

/// Whether the instrument Listen plays a pattern through sounds a note of it for as long as the note lasts, so that the
/// roll offers its notes' lengths; a drum whose hit rings out on its own does not.
pub fn plays_lengths(scope: ReadScope<'_>, name: &str) -> bool {
    listened_instrument(scope, name, None).plays_lengths(scope.setlist())
}

impl<'a> Roll<'a> {
    /// The pattern of a name as the piano roll shows it, in the song of a scope.
    pub fn of(scope: ReadScope<'a>, name: &str) -> Roll<'a> {
        let setlist = scope.setlist();
        let song = scope.song();
        #[expect(
            clippy::expect_used,
            reason = "a front end closes a pattern's page when its pattern is gone, and follows its renames"
        )]
        let pattern = setlist.pattern(name).expect("the editor's pattern is in the set");
        let pitches = match pattern_scale(setlist, song, name) {
            _ if pattern.is_drum() => RollPitches::HalfSteps,
            Some(scale) => RollPitches::Scale(scale),
            None => RollPitches::Degrees,
        };
        let scale_steps = match &pitches {
            RollPitches::Scale(scale) => scale_half_steps(setlist, scale),
            RollPitches::HalfSteps => (0..HALF_STEPS_PER_OCTAVE).collect(),
            RollPitches::Degrees => {
                let size = notes::degree_limit(setlist, song, name).max(DIATONIC_NOTES);
                (0..size as i64).collect()
            }
        };
        let size = scale_steps.len() as i64;
        let per_octave = if pitches == RollPitches::Degrees { size } else { HALF_STEPS_PER_OCTAVE };
        let step_size = setlist.pattern_step_size(pattern);
        let plays_lengths = plays_lengths(scope, name);
        let covering = match plays_lengths {
            true => covering_notes(pattern, step_size),
            false => notes::note_steps(pattern).into_iter().map(|start| (start, start)).collect(),
        };
        let mut roll = Roll {
            setlist,
            pattern,
            pitches,
            size,
            per_octave,
            scale_steps,
            step_size,
            covering,
            drawn_notes: RollNotes::default(),
            default_octave: setlist.pattern_default_octave(pattern),
            octaves: pattern_octave_range(setlist, name),
            plays_lengths,
        };
        roll.drawn_notes = roll.notes_on_rows(|start| roll.steps_drawn(start));
        roll
    }

    /// The scale the pattern plays in, where its rows are a scale's.
    pub fn scale(&self) -> Option<&str> {
        match &self.pitches {
            RollPitches::Scale(scale) => Some(scale),
            RollPitches::Degrees | RollPitches::HalfSteps => None,
        }
    }

    /// Whether the pattern's notes are chords' roots, with a chord's other notes drawn as ghosts: a melodic pattern's
    /// are, a drum's never.
    pub fn has_chords(&self) -> bool {
        self.pitches != RollPitches::HalfSteps
    }

    /// Whether its notes sound for as long as they last, so that the roll offers their lengths; else each is drawn one
    /// step long.
    pub fn plays_lengths(&self) -> bool {
        self.plays_lengths
    }

    /// Whether a note's sharp or flat is marked on its first cell: where the rows are degrees, none of them a half step
    /// between two.
    pub fn is_accidental_marked(&self) -> bool {
        self.pitches == RollPitches::Degrees
    }

    /// The note drawn on a row in a step, a chord's other notes too: the one of the row's pitch that sounds then.
    pub fn note_on(&self, pitch: i64, step: usize) -> Option<&RollNote> {
        self.drawn_notes.on(pitch, step)
    }

    /// The steps the note or the chord that starts on a step can be made to last in: from that step to where its pitch
    /// starts again, the last of a chord's pitches to do so, else to the pattern's end.
    pub fn note_room(&self, start: usize) -> Range<usize> {
        let steps_left = self.pattern.step_count() as usize - start;
        let lasting = self.notes_on_rows(|step| match step == start {
            true => Rational::whole(steps_left as i128),
            false => self.steps_drawn(step),
        });
        let last_steps = lasting.starting_on(start).map(RollNote::last_step);
        start..last_steps.max().map_or(start, |last| last + 1)
    }

    /// How many steps the note that starts on a step is drawn over, where its pitch does not start again sooner: as many
    /// as its step says, or one where its length is not heard.
    fn steps_drawn(&self, start: usize) -> Rational {
        match self.plays_lengths {
            true => notes::note_length(self.pattern, start, self.step_size) / self.step_size,
            false => Rational::whole(1),
        }
    }

    /// The pattern's notes on their rows, each note of a chord lasting as many steps as its start is given.
    fn notes_on_rows(&self, steps_of: impl Fn(usize) -> Rational) -> RollNotes {
        let mut drawn = Vec::new();
        for start in notes::note_steps(self.pattern) {
            let steps = steps_of(start);
            let mut pitches = self.ghost_pitches(start);
            pitches.extend(self.pitch_of(start));
            drawn.extend(pitches.into_iter().map(|pitch| RollNote::new(pitch, start, steps)));
        }
        RollNotes::new(drawn)
    }

    /// The other notes of a step's chord.
    pub fn ghost_pitches(&self, start: usize) -> BTreeSet<i64> {
        let mut ghosts = BTreeSet::new();
        if self.grabs(start) || !self.has_chords() {
            return ghosts;
        }
        let scale = self.scale_of_step(self.pattern, start);
        let tones = chord_tones(self.pattern, start, self.step_octave(start), scale.as_ref());
        let pitches = tones.iter().map(|tone| self.tone_pitch(tone, scale.as_ref()));
        ghosts.extend(pitches.filter(|pitch| (0..=self.highest_pitch()).contains(pitch)));
        ghosts
    }

    /// The scale the notes of a step of the pattern, as it stands or stood, are of: the one it borrows, else the
    /// pattern's; none where the rows are no scale's.
    fn scale_of_step(&self, pattern: &Pattern, step: usize) -> Option<ChordScale> {
        let scale = self.scale().and_then(|name| self.setlist.named_scale(name));
        step_scale(pattern, step, scale.and_then(NamedScale::chord_scale).as_ref())
    }

    /// The row of a note spelled in its step's scale, or in degrees where the pattern plays in no scale.
    fn tone_pitch(&self, tone: &SpelledDegreeTuple, scale: Option<&ChordScale>) -> i64 {
        match scale {
            Some(scale) => tone_half_steps(tone, scale),
            None => tone.1 * self.per_octave + tone.0 - MIN_DEGREE,
        }
    }

    pub fn is_root_moved_or_omitted(&self, start: usize) -> bool {
        if value(self.pattern, PatternRowWords::CHORD, start).is_none() {
            return false;
        }
        if value(self.pattern, PatternRowWords::INVERSION, start)
            .and_then(Data::as_whole)
            .is_some_and(|inversion| inversion != 0)
        {
            return true;
        }
        let omit = value(self.pattern, PatternRowWords::OMIT, start).and_then(Data::as_str);
        file_format::OMITTED_ROLES.iter().any(|(name, roles)| {
            Some(*name) == omit && roles.contains(&file_format::ScaleWords::ROOT)
        })
    }

    /// The highest row: the top of the highest octave, or on a drum's the highest MIDI note, the highest its Note row
    /// writes.
    fn highest_pitch(&self) -> i64 {
        match self.pitches {
            RollPitches::HalfSteps => MAX_MIDI_NUMBER,
            RollPitches::Scale(_) | RollPitches::Degrees => (MAX_OCTAVE + 1) * self.per_octave - 1,
        }
    }

    pub fn clamp_pitch(&self, pitch: i64) -> i64 {
        pitch.clamp(0, self.highest_pitch())
    }

    pub fn accidental_symbol(&self, step: usize) -> Option<&'a str> {
        value(self.pattern, PatternRowWords::ACCIDENTAL, step)
            .and_then(Data::as_str)
            .filter(|symbol| *symbol == "#" || *symbol == file_format::Accidental::FLAT)
    }

    fn step_octave(&self, step: usize) -> i64 {
        value(self.pattern, PatternRowWords::OCTAVE, step)
            .and_then(Data::as_whole)
            .map_or(self.default_octave, |whole| whole as i64)
    }

    pub fn grabs(&self, step: usize) -> bool {
        value(self.pattern, PatternRowWords::GRAB, step).is_some_and(Data::is_true)
    }

    pub fn pitch_of(&self, step: usize) -> Option<i64> {
        if self.pitches == RollPitches::HalfSteps {
            return self.letter_pitch(step);
        }
        let degree =
            match value(self.pattern, PatternRowWords::DEGREE, step).and_then(Data::as_whole) {
                Some(degree) => degree as i64,
                None if self.grabs(step) => MIN_DEGREE,
                None => return None,
            };
        let accidental = self.accidental_symbol(step).map(str::to_string);
        let tone = (degree, self.step_octave(step), accidental);
        let scale = self.scale_of_step(self.pattern, step);
        Some(self.clamp_pitch(self.tone_pitch(&tone, scale.as_ref())))
    }

    /// The MIDI note a drum's step plays: its letter, its sign and its octave, as the step sounds it; a grab with no
    /// letter of its own on C.
    fn letter_pitch(&self, step: usize) -> Option<i64> {
        let letter = match value(self.pattern, PatternRowWords::DEGREE, step) {
            Some(letter) => letter.clone(),
            None if self.grabs(step) => Data::text(GRABBED_LETTER),
            None => return None,
        };
        let name = letter_name(&letter, self.accidental_symbol(step).unwrap_or(""));
        let spelling = Spelling { name: &name, octave: self.step_octave(step) };
        let note = Note::new(spelling, Expression::default()).ok()?;
        Some(self.clamp_pitch(note.midi_number()))
    }

    pub fn is_degree(&self, pitch: i64) -> bool {
        self.scale_steps.contains(&pitch.rem_euclid(self.per_octave))
    }

    /// The note drawn on a step of the pattern, as it stood before, to sound a row's pitch: a chord there goes on
    /// borrowing its scale, and any other note takes the pattern's.
    pub fn drawn_note(&self, before: &Pattern, step: usize, pitch: i64) -> StepNote {
        match notes::starts_chord(before, step) {
            true => self.moved_note(before, step, pitch),
            false => self.note_in(&self.scale_steps, pitch),
        }
    }

    /// The note of a step of the pattern, as it stood before, moved to sound a row's pitch: it goes on borrowing its
    /// scale.
    pub fn moved_note(&self, before: &Pattern, start: usize, pitch: i64) -> StepNote {
        let scale = self.scale_of_step(before, start);
        self.note_in(scale.as_ref().map_or(&self.scale_steps, |scale| &scale.shape), pitch)
    }

    /// The note that sounds a row's pitch in a scale of these steps above the root.
    fn note_in(&self, scale_steps: &[i64], pitch: i64) -> StepNote {
        let (degree, octave, accidental) = self.degree_at(scale_steps, pitch);
        let degree_note = StepNote { degree: Data::whole(degree), octave, accidental };
        match self.pitches {
            RollPitches::HalfSteps => StepNote::from_drum_key(pitch).unwrap_or(degree_note),
            RollPitches::Scale(_) | RollPitches::Degrees => degree_note,
        }
    }

    /// The degree a row's pitch is in a scale of these steps above the root, its octave, and the sign that raises or
    /// lowers the degree to it.
    fn degree_at(&self, scale_steps: &[i64], pitch: i64) -> (i64, i64, Option<&'static str>) {
        let (octave, within) =
            (pitch.div_euclid(self.per_octave), pitch.rem_euclid(self.per_octave));
        if let Some(place) = scale_steps.iter().position(|step| *step == within) {
            return (place as i64 + MIN_DEGREE, octave, None);
        }
        let below = scale_steps.iter().rposition(|step| *step < within).unwrap_or(0);
        let above = scale_steps.get(below + 1).copied().unwrap_or(self.per_octave);
        let flats = self
            .scale()
            .is_some_and(|scale| scale_root(self.setlist, scale).ends_with(characters::FLAT_MARK));
        if within - scale_steps[below] == 1 && !(flats && above - within == 1) {
            return (below as i64 + MIN_DEGREE, octave, Some("#"));
        }
        let length = scale_steps.len();
        (
            (below + 1) as i64 % length as i64 + MIN_DEGREE,
            octave + ((below + 1) / length) as i64,
            Some(file_format::Accidental::FLAT),
        )
    }

    /// The pitches of the roll's rows, highest first: those fixed while a note is dragged, where they are, else every
    /// row in every octave, and the pitches between them that the pattern has.
    pub fn rows(&self, fixed: Option<&[i64]>) -> Vec<i64> {
        if let Some(rows) = fixed {
            return rows.to_vec();
        }
        let mut pitches: BTreeSet<i64> = BTreeSet::new();
        for octave in 0..=MAX_OCTAVE {
            for step in &self.scale_steps {
                pitches.insert(octave * self.per_octave + step);
            }
        }
        pitches.retain(|pitch| *pitch <= self.highest_pitch());
        for start in notes::note_steps(self.pattern) {
            if let Some(pitch) = self.pitch_of(start) {
                pitches.insert(pitch);
            }
            pitches.extend(self.ghost_pitches(start));
        }
        pitches.into_iter().rev().collect()
    }

    /// The row the roll's cursor is on: the pitch it was put on, else the pattern's first note, else the default
    /// octave's first degree; held to the roll's range and snapped to a row of the rows given.
    pub fn cursor_pitch(&self, pitch: Option<i64>, rows: &[i64]) -> i64 {
        let pitch = pitch.unwrap_or_else(|| {
            notes::note_steps(self.pattern)
                .first()
                .and_then(|step| self.pitch_of(*step))
                .unwrap_or(self.default_octave * self.per_octave)
        });
        snap_to_row(self.clamp_pitch(pitch), rows)
    }

    /// The label of a row's pitch: its note's name, and its degree where the rows have degrees; its octave and its
    /// degree where the pattern plays in no scale.
    pub fn row_label(&self, pitch: i64) -> String {
        let (degree, octave, accidental) = self.degree_at(&self.scale_steps, pitch);
        let shown =
            |name: &str, octave: i64| shown_note_name(self.setlist, Spelling { name, octave });
        let label = |note: String, degree: String| {
            named(
                labels::MSG_ROLL_ROW_LABEL,
                &[(fill::NOTE, note.as_str().into()), (fill::DEGREE, degree.as_str().into())],
            )
        };
        let root = match &self.pitches {
            RollPitches::Scale(scale) => scale_root(self.setlist, scale),
            RollPitches::HalfSteps => {
                let note = self.note_in(&self.scale_steps, pitch);
                let name = letter_name(&note.degree, note.accidental.unwrap_or(""));
                return label(shown(&name, note.octave), String::new()).trim_end().to_string();
            }
            RollPitches::Degrees => return label(self.octave_label(octave), degree.to_string()),
        };
        let Ok(at) = Note::new(Spelling { name: &root, octave }, Expression::default()) else {
            return String::new();
        };
        if accidental.is_some() {
            let (name, sounding) = at.spelled_half_step(pitch.rem_euclid(self.per_octave));
            return label(shown(name, sounding), String::new()).trim_end().to_string();
        }
        let place = (degree - MIN_DEGREE) as usize;
        let Ok(spelling) =
            Note::new(Spelling { name: &root, octave: SPELLING_OCTAVE }, Expression::default())
        else {
            return String::new();
        };
        let sounding = octave
            + (spelling.midi_number() + self.scale_steps[place]).div_euclid(HALF_STEPS_PER_OCTAVE)
            - SPELLING_OCTAVE;
        let name =
            spelling.half_step(self.scale_steps[place]).map(|note| note.name()).unwrap_or("");
        label(shown(name, sounding), degree.to_string())
    }

    /// An octave as a row's label shows it where the pattern plays in no scale, and so names no note.
    fn octave_label(&self, octave: i64) -> String {
        let octave = shown_octave(self.setlist, octave);
        named(marks::MSG_ROLL_OCTAVE_ONLY, &[(fill::OCTAVE, octave.into())])
    }

    /// The labels of the rows whose labels are the widest a row of the pattern can have, which a front end measures
    /// to make room for any row's label.
    pub fn widest_row_labels(&self) -> Vec<String> {
        let width = |octave: &i64| self.octave_label(*octave).len();
        let octave = [MIN_OCTAVE, MAX_OCTAVE].into_iter().max_by_key(width).unwrap_or(MAX_OCTAVE);
        let mut notes = vec![self.octave_label(octave)];
        let named_notes = ROOT_NAMES.iter().map(|name| Spelling { name, octave });
        notes.extend(named_notes.map(|note| shown_note_name(self.setlist, note)));
        notes
            .iter()
            .map(|note| {
                named(
                    labels::MSG_ROLL_ROW_LABEL,
                    &[
                        (fill::NOTE, note.as_str().into()),
                        (fill::DEGREE, self.size.to_string().as_str().into()),
                    ],
                )
            })
            .collect()
    }

    /// The rows of the octave the set plays its drums in, on a drum voice's roll; none on a melodic pattern's.
    pub fn drum_octave(&self) -> Option<Range<i64>> {
        let lowest = drums_from(self.setlist);
        (self.pitches == RollPitches::HalfSteps).then(|| lowest..lowest + HALF_STEPS_PER_OCTAVE)
    }

    pub fn starts_an_octave(&self, pitch: i64) -> bool {
        pitch.rem_euclid(self.per_octave) == 0
    }

    pub fn in_range(&self, pitch: i64) -> bool {
        match self.octaves {
            None => true,
            Some((lowest, highest)) => {
                (lowest..=highest).contains(&pitch.div_euclid(self.per_octave))
            }
        }
    }

    /// Whether a step sounds and switches its instrument's keys.
    pub fn switches_keys(&self, step: usize) -> bool {
        let holds_slot = value(self.pattern, PatternRowWords::KEYSWITCH, step)
            .is_some_and(|slots| !matches!(slots, Data::List(items) if items.is_empty()));
        holds_slot && notes::has_sound(self.pattern, step)
    }
}

/// The first of the rows, highest first, at or below a pitch, else the lowest row.
fn snap_to_row(pitch: i64, rows: &[i64]) -> i64 {
    rows.iter()
        .find(|row| **row <= pitch)
        .copied()
        .or_else(|| rows.last().copied())
        .unwrap_or(pitch)
}
