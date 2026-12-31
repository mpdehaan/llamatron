// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Converts between a pattern's notes and the piano roll's rows, and gives each row its label.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_math::constants::units::PAIR;
use llamatron_math::Rational;
use llamatron_midi::MAX_MIDI_NUMBER;
use llamatron_music_theory::constants::characters;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::{fill, labels, marks, named};

use crate::addresses::scope::ReadScope;
use crate::file::constants::file_format;
use crate::file::constants::file_format::PatternRowWords;
use crate::fundamentals::chord_text::{key_degree, key_name, ChordScale};
use crate::objects::instrument::listened_instrument::{listened_among, listened_instrument};
use crate::objects::pattern::chord_spans::SoundingChord;
use crate::objects::pattern::chord_tones::{
    self, chord_tones, step_scale, tone_half_steps, SpelledDegreeTuple,
};
use crate::objects::pattern::notes::{
    self, covering_notes, letter_name, scale_half_steps, scale_root, value, StepNote,
};
use crate::objects::pattern::playing_clips::PlayingClips;
use crate::objects::pattern::roll_backdrop::{RollBackdrop, EMPTY_BACKDROP};
use crate::objects::pattern::roll_notes::{RollNote, RollNotes};
use crate::objects::pattern::rows::MIN_DEGREE;
use crate::objects::pattern::{Pattern, STEP_SIZE};
use crate::objects::scale::NamedScale;
use crate::objects::setlist::shown::{
    drum_key, drums_from, shown_key_name, shown_note_name, shown_octave,
};
use crate::objects::setlist::Setlist;
use crate::values::note::{Expression, Note, Spelling, MAX_OCTAVE, MIN_OCTAVE};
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

/// What a piano roll reads of the set around its pattern: what its rows stand for, how long a step is, and whether its
/// notes sound for as long as they last. A pattern draws the same notes wherever this is the same.
#[derive(Clone, PartialEq)]
pub struct RollContext {
    pitches: RollPitches,
    /// The scale of its rows, as chords are spelled in it, worked out once for every step.
    chord_scale: Option<ChordScale>,
    /// The MIDI number of the lowest row; none where the rows are degrees of no scale.
    lowest_key: Option<i64>,
    size: i64,
    pub per_octave: i64,
    scale_steps: Vec<i64>,
    pub step_size: Rational,
    pub default_octave: i64,
    plays_lengths: bool,
}

/// A pattern as the piano roll shows it: its rows in every octave, the notes drawn on them, the step whose note is the
/// last to start by each step, and what is behind the notes.
pub struct Roll<'a> {
    pub setlist: &'a Setlist,
    pub pattern: &'a Pattern,
    pub context: RollContext,
    pub covering: BTreeMap<usize, usize>,
    drawn_notes: RollNotes,
    backdrop: &'a RollBackdrop,
    fixed_rows: Option<&'a [i64]>,
}

/// Whether the instrument Listen plays a pattern through sounds a note of it for as long as the note lasts, so that the
/// roll offers its notes' lengths; a drum whose hit rings out on its own does not.
pub fn plays_lengths(scope: ReadScope<'_>, name: &str) -> bool {
    listened_instrument(scope, name, None).plays_lengths(scope.setlist())
}

impl RollContext {
    /// What the roll of a pattern reads around it in the song of a scope, the clips that play it given.
    pub fn of(scope: ReadScope<'_>, clips: &PlayingClips<'_>, pattern: &Pattern) -> RollContext {
        let setlist = scope.setlist();
        let song = scope.song();
        let pitches = match clips.scale(song) {
            _ if pattern.is_drum() => RollPitches::HalfSteps,
            Some(scale) => RollPitches::Scale(scale),
            None => RollPitches::Degrees,
        };
        let scale_steps = match &pitches {
            RollPitches::Scale(scale) => scale_half_steps(setlist, scale),
            RollPitches::HalfSteps => (0..HALF_STEPS_PER_OCTAVE).collect(),
            RollPitches::Degrees => {
                let size = clips.degree_limit(song).max(DIATONIC_NOTES);
                (0..size as i64).collect()
            }
        };
        let chord_scale = match &pitches {
            RollPitches::Scale(scale) => {
                setlist.named_scale(scale).and_then(NamedScale::chord_scale)
            }
            RollPitches::Degrees | RollPitches::HalfSteps => None,
        };
        let lowest_key = match &pitches {
            RollPitches::Scale(scale) => {
                let root = scale_root(setlist, scale);
                let lowest = Spelling { name: &root, octave: MIN_OCTAVE };
                Note::new(lowest, Expression::default()).ok().map(|note| note.midi_number())
            }
            RollPitches::HalfSteps => Some(0),
            RollPitches::Degrees => None,
        };
        let size = scale_steps.len() as i64;
        let per_octave = if pitches == RollPitches::Degrees { size } else { HALF_STEPS_PER_OCTAVE };
        RollContext {
            pitches,
            chord_scale,
            lowest_key,
            size,
            per_octave,
            scale_steps,
            step_size: pattern.get(&STEP_SIZE),
            default_octave: setlist.pattern_default_octave(pattern),
            plays_lengths: listened_among(scope, clips, None).plays_lengths(setlist),
        }
    }
}

impl<'a> Roll<'a> {
    /// The pattern of a name as the piano roll shows it, in the song of a scope.
    pub fn of(scope: ReadScope<'a>, name: &str) -> Roll<'a> {
        #[expect(
            clippy::expect_used,
            reason = "a front end closes a pattern's page when its pattern is gone, and follows its renames"
        )]
        let pattern = scope.setlist().pattern(name).expect("the editor's pattern is in the set");
        let clips = PlayingClips::of(scope.setlist(), name);
        Roll::within(scope.setlist(), pattern, RollContext::of(scope, &clips, pattern))
    }

    /// A pattern as the piano roll shows it within what the set around it gives.
    pub fn within(setlist: &'a Setlist, pattern: &'a Pattern, context: RollContext) -> Roll<'a> {
        let covering = match context.plays_lengths {
            true => covering_notes(pattern, context.step_size),
            false => notes::note_steps(pattern).into_iter().map(|start| (start, start)).collect(),
        };
        let mut roll = Roll {
            setlist,
            pattern,
            context,
            covering,
            drawn_notes: RollNotes::default(),
            backdrop: &EMPTY_BACKDROP,
            fixed_rows: None,
        };
        roll.drawn_notes = roll.notes_on_rows(|start| roll.steps_drawn(start));
        roll
    }

    /// The roll with chords and another pattern's notes behind its own.
    pub fn over(self, backdrop: &'a RollBackdrop) -> Roll<'a> {
        Roll { backdrop, ..self }
    }

    /// The roll with these rows, highest first, while a note is dragged, so that none comes or goes under the pointer.
    pub fn with_fixed_rows(self, fixed_rows: Option<&'a [i64]>) -> Roll<'a> {
        Roll { fixed_rows, ..self }
    }

    /// The chords under the pattern, in the order they sound.
    pub fn chords(&self) -> &'a [SoundingChord] {
        self.backdrop.chords()
    }

    /// The name of a chord under the pattern, as the scale of the rows spells it.
    pub fn chord_name(&self, chord: &SoundingChord) -> String {
        chord.name(self.context.chord_scale.as_ref())
    }

    /// The name of a chord's root, as the chord's name spells it.
    pub fn chord_root_name(&self, chord: &SoundingChord) -> String {
        chord.root_name(self.context.chord_scale.as_ref())
    }

    /// The names of a chord's notes, from its root up, as the scale of the rows spells them.
    pub fn chord_note_names(&self, chord: &SoundingChord) -> String {
        chord.note_names(self.context.chord_scale.as_ref())
    }

    /// The chord under a step whose notes a row's pitch is one of.
    pub fn chord_with(&self, pitch: i64, step: usize) -> Option<&'a SoundingChord> {
        let key = self.sounding_key(pitch)?;
        self.backdrop.chord_at(step).filter(|chord| chord.has_note(key))
    }

    /// The steps over which a row's pitch is a note of the chord under the pattern, each chord's by themselves.
    pub fn chord_steps(&self, pitch: i64) -> Vec<Range<usize>> {
        let Some(key) = self.sounding_key(pitch) else { return Vec::new() };
        let with_note = self.chords().iter().filter(|chord| chord.has_note(key));
        with_note.map(SoundingChord::steps).collect()
    }

    /// The parts of a row, in steps, that the notes of the pattern compared are seen on: where no note of the row's own
    /// covers them.
    pub fn compared_on(&self, pitch: i64) -> Vec<Range<Rational>> {
        let covering: Vec<&RollNote> = self.drawn_notes.on_row(pitch).collect();
        self.backdrop.uncovered(pitch, &covering)
    }

    /// The MIDI number a row's pitch sounds; none where the rows are degrees of no scale.
    pub(super) fn sounding_key(&self, pitch: i64) -> Option<i64> {
        Some(self.context.lowest_key? + pitch)
    }

    /// The row on which another roll's row sounds the same pitch, or is the same degree in the same octave where either
    /// has no scale; none off this roll's rows.
    pub(super) fn pitch_of_other(&self, other: &Roll<'_>, pitch: i64) -> Option<i64> {
        let same = match (self.context.lowest_key, other.sounding_key(pitch)) {
            (Some(lowest), Some(key)) => key - lowest,
            _ => {
                let (degree, octave, sign) = other.degree_at(&other.context.scale_steps, pitch);
                let tone = (degree, octave, sign.map(str::to_string));
                self.tone_pitch(&tone, self.context.chord_scale.as_ref())
            }
        };
        (0..=self.highest_pitch()).contains(&same).then_some(same)
    }

    /// The scale the pattern plays in, where its rows are a scale's.
    pub fn scale(&self) -> Option<&str> {
        match &self.context.pitches {
            RollPitches::Scale(scale) => Some(scale),
            RollPitches::Degrees | RollPitches::HalfSteps => None,
        }
    }

    /// Whether the pattern's notes are chords' roots, with a chord's other notes drawn as ghosts: a melodic pattern's
    /// are, a drum's never.
    pub fn has_chords(&self) -> bool {
        self.context.pitches != RollPitches::HalfSteps
    }

    /// Whether its notes sound for as long as they last, so that the roll offers their lengths; else each is drawn one
    /// step long.
    pub fn plays_lengths(&self) -> bool {
        self.context.plays_lengths
    }

    /// Whether a note's sharp or flat is marked on its first cell: where the rows are degrees, none of them a half step
    /// between two.
    pub fn is_accidental_marked(&self) -> bool {
        self.context.pitches == RollPitches::Degrees
    }

    /// Every note drawn, a chord's other notes too, row by row from the lowest, each row's in the order they start.
    pub fn notes(&self) -> impl Iterator<Item = &RollNote> {
        self.drawn_notes.iter()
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
        match self.context.plays_lengths {
            true => {
                notes::note_length(self.pattern, start, self.context.step_size)
                    / self.context.step_size
            }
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
        let tones = chord_tones(self.pattern, start, self.step_octave(start), scale.as_deref());
        let pitches = tones.iter().map(|tone| self.tone_pitch(tone, scale.as_deref()));
        ghosts.extend(pitches.filter(|pitch| (0..=self.highest_pitch()).contains(pitch)));
        ghosts
    }

    /// The scale the notes of a step of the pattern, as it stands or stood, are of: the one it borrows, else the
    /// pattern's; none where the rows are no scale's.
    fn scale_of_step(&self, pattern: &Pattern, step: usize) -> Option<Cow<'_, ChordScale>> {
        step_scale(pattern, step, self.context.chord_scale.as_ref())
    }

    /// The row of a note spelled in its step's scale, or in degrees where the pattern plays in no scale.
    fn tone_pitch(&self, tone: &SpelledDegreeTuple, scale: Option<&ChordScale>) -> i64 {
        match scale {
            Some(scale) => tone_half_steps(tone, scale),
            None => tone.1 * self.context.per_octave + tone.0 - MIN_DEGREE,
        }
    }

    pub fn is_root_moved_or_omitted(&self, start: usize) -> bool {
        chord_tones::is_root_moved_or_omitted(self.pattern, start)
    }

    /// The highest row: the top of the highest octave, or on a drum's the highest MIDI note, the highest its Note row
    /// writes.
    fn highest_pitch(&self) -> i64 {
        match self.context.pitches {
            RollPitches::HalfSteps => MAX_MIDI_NUMBER,
            RollPitches::Scale(_) | RollPitches::Degrees => {
                (MAX_OCTAVE + 1) * self.context.per_octave - 1
            }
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
            .map_or(self.context.default_octave, |whole| whole as i64)
    }

    pub fn grabs(&self, step: usize) -> bool {
        value(self.pattern, PatternRowWords::GRAB, step).is_some_and(Data::is_true)
    }

    pub fn pitch_of(&self, step: usize) -> Option<i64> {
        if self.context.pitches == RollPitches::HalfSteps {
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
        Some(self.clamp_pitch(self.tone_pitch(&tone, scale.as_deref())))
    }

    /// The pitch a key of a MIDI keyboard plays on the roll, as a note written from it is drawn; none for a key no
    /// degree is a half step from.
    pub fn key_pitch(&self, key: i64) -> Option<i64> {
        if self.context.pitches == RollPitches::HalfSteps {
            return Some(self.clamp_pitch(drum_key(self.setlist, key)));
        }
        let scale = self.context.chord_scale.as_ref();
        let (degree, octave, sign) = key_degree(scale, key)?;
        let tone = (degree, octave, sign.map(|sign| sign.word().to_string()));
        Some(self.clamp_pitch(self.tone_pitch(&tone, scale)))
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

    /// How many rows an octave has, none of a note outside the scale counted.
    pub fn rows_an_octave(&self) -> usize {
        self.context.scale_steps.len()
    }

    pub fn is_degree(&self, pitch: i64) -> bool {
        self.context.scale_steps.contains(&pitch.rem_euclid(self.context.per_octave))
    }

    /// The note drawn on a step of the pattern, as it stood before, to sound a row's pitch: a chord there goes on
    /// borrowing its scale, and any other note takes the pattern's.
    pub fn drawn_note(&self, before: &Pattern, step: usize, pitch: i64) -> StepNote {
        match notes::starts_chord(before, step) {
            true => self.moved_note(before, step, pitch),
            false => self.note_in(&self.context.scale_steps, pitch),
        }
    }

    /// The note of a step of the pattern, as it stood before, moved to sound a row's pitch: it goes on borrowing its
    /// scale.
    pub fn moved_note(&self, before: &Pattern, start: usize, pitch: i64) -> StepNote {
        let scale = self.scale_of_step(before, start);
        self.note_in(scale.as_ref().map_or(&self.context.scale_steps, |scale| &scale.shape), pitch)
    }

    /// The note that sounds a row's pitch in a scale of these steps above the root.
    fn note_in(&self, scale_steps: &[i64], pitch: i64) -> StepNote {
        let (degree, octave, accidental) = self.degree_at(scale_steps, pitch);
        let degree_note = StepNote { degree: Data::whole(degree), octave, accidental };
        match self.context.pitches {
            RollPitches::HalfSteps => StepNote::from_drum_key(pitch).unwrap_or(degree_note),
            RollPitches::Scale(_) | RollPitches::Degrees => degree_note,
        }
    }

    /// The degree a row's pitch is in a scale of these steps above the root, its octave, and the sign that raises or
    /// lowers the degree to it.
    fn degree_at(&self, scale_steps: &[i64], pitch: i64) -> (i64, i64, Option<&'static str>) {
        let (octave, within) =
            (pitch.div_euclid(self.context.per_octave), pitch.rem_euclid(self.context.per_octave));
        if let Some(place) = scale_steps.iter().position(|step| *step == within) {
            return (place as i64 + MIN_DEGREE, octave, None);
        }
        let below = scale_steps.iter().rposition(|step| *step < within).unwrap_or(0);
        let above = scale_steps.get(below + 1).copied().unwrap_or(self.context.per_octave);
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

    /// The pitches of the roll's rows, highest first: those fixed, where they are, else every row in every octave, and
    /// the pitches between them that the pattern, the chords under it and the pattern compared have.
    pub fn rows(&self) -> Vec<i64> {
        if let Some(rows) = self.fixed_rows {
            return rows.to_vec();
        }
        let mut pitches: BTreeSet<i64> = BTreeSet::new();
        for octave in 0..=MAX_OCTAVE {
            for step in &self.context.scale_steps {
                pitches.insert(octave * self.context.per_octave + step);
            }
        }
        pitches.retain(|pitch| *pitch <= self.highest_pitch());
        for start in notes::note_steps(self.pattern) {
            if let Some(pitch) = self.pitch_of(start) {
                pitches.insert(pitch);
            }
            pitches.extend(self.ghost_pitches(start));
        }
        pitches.extend(self.chord_pitches());
        pitches.extend(self.backdrop.compared_pitches());
        pitches.into_iter().rev().collect()
    }

    /// The pitches of the notes of the chords under the pattern, in every octave.
    fn chord_pitches(&self) -> impl Iterator<Item = i64> + '_ {
        let notes = self.backdrop.chord_notes();
        let is_chords = move |pitch: &i64| {
            let key = self.sounding_key(*pitch);
            key.is_some_and(|key| notes.contains(&key.rem_euclid(HALF_STEPS_PER_OCTAVE)))
        };
        (0..=self.highest_pitch()).filter(is_chords)
    }

    /// The row the roll's cursor is on: the pitch it was put on, else the pattern's first note, else the default
    /// octave's first degree; held to the roll's range and snapped to a row of the rows given.
    pub fn cursor_pitch(&self, pitch: Option<i64>, rows: &[i64]) -> i64 {
        let pitch = pitch.unwrap_or_else(|| {
            notes::note_steps(self.pattern)
                .first()
                .and_then(|step| self.pitch_of(*step))
                .unwrap_or(self.context.default_octave * self.context.per_octave)
        });
        snap_to_row(self.clamp_pitch(pitch), rows)
    }

    /// The label of a row's pitch: its note's name, and its degree where it is one of the scale's notes; its octave and
    /// its degree where the pattern plays in no scale.
    pub fn row_label(&self, pitch: i64) -> String {
        let (degree, octave, accidental) = self.degree_at(&self.context.scale_steps, pitch);
        let note = self.note_name(pitch).unwrap_or_else(|| self.octave_label(octave));
        let has_degree = self.has_chords() && accidental.is_none();
        let degree = if has_degree { degree.to_string() } else { String::new() };
        let label = named(
            labels::MSG_ROLL_ROW_LABEL,
            &[(fill::NOTE, note.as_str().into()), (fill::DEGREE, degree.as_str().into())],
        );
        label.trim_end().to_string()
    }

    /// The name and the octave of the note a row's pitch sounds, as they are shown: as the scale spells its own notes;
    /// for another, as the first chord under the pattern that has it spells it; none where the rows are degrees of no
    /// scale.
    pub(super) fn note_name(&self, pitch: i64) -> Option<String> {
        let key = self.sounding_key(pitch)?;
        let scale = self.context.chord_scale.as_ref();
        let of_chord = self.chords().iter().find_map(|chord| chord.note_name(key, scale));
        Some(shown_key_name(&of_chord.unwrap_or_else(|| key_name(scale, key)), key))
    }

    /// An octave as a row's label shows it where the pattern plays in no scale, and so names no note.
    fn octave_label(&self, octave: i64) -> String {
        named(marks::MSG_ROLL_OCTAVE_ONLY, &[(fill::OCTAVE, shown_octave(octave).into())])
    }

    /// The labels of the rows whose labels are the widest a row of the pattern can have, which a front end measures
    /// to make room for any row's label.
    pub fn widest_row_labels(&self) -> Vec<String> {
        let width = |octave: &i64| self.octave_label(*octave).len();
        let octave = [MIN_OCTAVE, MAX_OCTAVE].into_iter().max_by_key(width).unwrap_or(MAX_OCTAVE);
        let mut notes = vec![self.octave_label(octave)];
        let named_notes = ROOT_NAMES.iter().map(|name| Spelling { name, octave });
        notes.extend(named_notes.map(shown_note_name));
        notes
            .iter()
            .map(|note| {
                named(
                    labels::MSG_ROLL_ROW_LABEL,
                    &[
                        (fill::NOTE, note.as_str().into()),
                        (fill::DEGREE, self.context.size.to_string().as_str().into()),
                    ],
                )
            })
            .collect()
    }

    /// The rows of the octave the set plays its drums in, on a drum voice's roll; none on a melodic pattern's.
    pub fn drum_octave(&self) -> Option<Range<i64>> {
        let lowest = drums_from(self.setlist);
        (self.context.pitches == RollPitches::HalfSteps)
            .then(|| lowest..lowest + HALF_STEPS_PER_OCTAVE)
    }

    pub fn starts_an_octave(&self, pitch: i64) -> bool {
        pitch.rem_euclid(self.context.per_octave) == 0
    }

    /// Among some rows from the highest down, those that an octave from C ends under, by their places, named by that C:
    /// a scale that has no C still has the line. Rows that are degrees of no scale have the octave's number.
    pub fn octave_ends(&self, rows: &[i64]) -> Vec<(usize, String)> {
        let ends = (0..).zip(rows).filter_map(|(place, row)| {
            let below = rows.get(place + 1).copied().unwrap_or(row - 1);
            Some((place, self.octave_ended(*row, below)?))
        });
        ends.collect()
    }

    fn octave_ended(&self, row: i64, below: i64) -> Option<String> {
        let Some(key) = self.sounding_key(row) else {
            let octave = row.div_euclid(self.context.per_octave);
            return self.starts_an_octave(row).then(|| self.octave_label(octave));
        };
        let octave_of = |key: i64| key.div_euclid(HALF_STEPS_PER_OCTAVE);
        let lowest = octave_of(key) * HALF_STEPS_PER_OCTAVE;
        let is_ended = octave_of(self.sounding_key(below)?) < octave_of(key);
        is_ended.then(|| shown_key_name(&key_name(None, lowest), lowest))
    }

    pub fn has_note(&self, pitch: i64) -> bool {
        self.drawn_notes.on_row(pitch).next().is_some()
    }

    pub fn is_long_by_ties(&self, start: usize) -> bool {
        self.plays_lengths() && notes::is_tied(self.pattern, start)
    }

    /// The notes that glide into the next one, which is of another pitch and starts by the time they end, each pair as
    /// the steps they start on with the rows they are written on.
    pub fn glides(&self) -> Vec<[(usize, i64); PAIR]> {
        let written = |start: usize| Some((start, self.pitch_of(start)?));
        let starts: Vec<(usize, i64)> =
            notes::note_steps(self.pattern).into_iter().filter_map(written).collect();
        let glides = |start: usize| {
            value(self.pattern, PatternRowWords::GLIDE, start).is_some_and(Data::is_true)
        };
        starts
            .array_windows()
            .filter(|[from, to]| {
                glides(from.0) && from.1 != to.1 && self.sounds_to_step(from.0, to.0)
            })
            .copied()
            .collect()
    }

    fn sounds_to_step(&self, start: usize, step: usize) -> bool {
        let length = notes::note_length(self.pattern, start, self.context.step_size);
        length >= notes::length_of_steps(step - start, self.context.step_size)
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
