// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Answers questions about a pattern's notes, scales and octaves, and makes the piano roll's edits.

use std::collections::BTreeMap;
use std::ops::Range;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::Rational;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;

use crate::file::constants::file_format::{PatternRowWords, PATTERN_ROWS};
use crate::fundamentals::chord_text::{key_letter, ChordScale};
use crate::kinds::step_length::SHORTEST_LENGTH;
use crate::objects::choices::step_dot::StepDot;
use crate::objects::clip::ClipSlot;
use crate::objects::ids::ClipId;
use crate::objects::instrument::previews;
use crate::objects::pattern::gate_dots::{dotted_gate, gate_lasting};
use crate::objects::pattern::playing_clips::{clip_scale, PlayingClips};
use crate::objects::pattern::rows::MAX_GATE;
use crate::objects::pattern::Pattern;
use crate::objects::scale::{KIND, ROOT};
use crate::objects::setlist::Setlist;
use crate::objects::song::{self, Song};
use crate::values::note::semitones_above_c;
use crate::values::scale::ScaleType;

pub fn value<'a>(pattern: &'a Pattern, row: &str, step: usize) -> Option<&'a Data> {
    pattern.row(row).and_then(|values| values.get(step)).filter(|value| !value.is_null())
}

fn is_true(value: Option<&Data>) -> bool {
    value.is_some_and(Data::is_true)
}

/// The value that turns a row of switches on at a step where it is off, or off where it is on.
pub(crate) fn toggled(pattern: &Pattern, row: &str, step: usize) -> Data {
    Data::Bool(!is_true(value(pattern, row, step)))
}

pub fn has_sound(pattern: &Pattern, step: usize) -> bool {
    pattern.has_sound(step)
}

pub fn note_steps(pattern: &Pattern) -> Vec<usize> {
    (0..pattern.step_count() as usize).filter(|step| has_sound(pattern, *step)).collect()
}

fn tied_end(pattern: &Pattern, step: usize) -> usize {
    let steps = pattern.step_count() as usize;
    let mut end = step + 1;
    while end < steps && is_true(value(pattern, PatternRowWords::TIE, end)) {
        end += 1;
    }
    end
}

/// Whether ties make the note of a step longer than a step.
pub(super) fn is_tied(pattern: &Pattern, step: usize) -> bool {
    tied_end(pattern, step) > step + 1
}

/// So many steps as a length.
pub(super) fn length_of_steps(steps: usize, step_size: Rational) -> Rational {
    step_size * Rational::whole(steps as i128)
}

/// How long the note of a step sounds: as long as its ties hold it, else as its gate and its dot say, never past the
/// pattern's end.
pub(super) fn note_length(pattern: &Pattern, step: usize, step_size: Rational) -> Rational {
    if is_tied(pattern, step) {
        return length_of_steps(tied_end(pattern, step) - step, step_size);
    }
    let dot = value(pattern, PatternRowWords::DOT, step).and_then(Data::as_str);
    let gate = value(pattern, PatternRowWords::GATE, step);
    let steps_left = (pattern.step_count() as usize).saturating_sub(step);
    dotted_gate(gate, dot.and_then(StepDot::from_word), step_size)
        .min(length_of_steps(steps_left, step_size))
}

/// Make a note that no tie holds last a length, written as its gate and its dot, both left out where the note lasts one
/// step.
fn set_note_length(
    pattern: &mut Pattern,
    step: usize,
    length: Rational,
    step_size: Rational,
) -> EditResult {
    let written = (length != step_size).then(|| gate_lasting(length));
    let gate = written.map(|(gate, _)| Data::fraction(gate));
    let dot = written.and_then(|(_, dot)| dot).map(|dot| Data::text(dot.word()));
    set_step_value(pattern, PatternRowWords::GATE, step, gate)?;
    set_step_value(pattern, PatternRowWords::DOT, step, dot)
}

fn round_up_to_steps(length: Rational, step_size: Rational) -> usize {
    let steps = length / step_size;
    let whole = steps.numerator().div_euclid(steps.denominator());
    if whole * steps.denominator() == steps.numerator() {
        whole as usize
    } else {
        whole as usize + 1
    }
}

/// How many steps the note of a step sounds in, the last one perhaps only in part.
pub fn note_span(pattern: &Pattern, step: usize, step_size: Rational) -> usize {
    round_up_to_steps(note_length(pattern, step, step_size), step_size).max(1)
}

/// The step on which the note of each step that sounds starts, by the step alone: of notes that overlap, the last to start.
pub fn covering_notes(pattern: &Pattern, step_size: Rational) -> BTreeMap<usize, usize> {
    let steps = pattern.step_count() as usize;
    let mut covering = BTreeMap::new();
    for start in note_steps(pattern) {
        for step in start..(start + note_span(pattern, start, step_size)).min(steps) {
            if step != start && has_sound(pattern, step) {
                break;
            }
            covering.insert(step, start);
        }
    }
    covering
}

fn clip_plays(clip: &ClipSlot, name: &str) -> bool {
    clip.plays_pattern(name)
}

/// The scales each clip of a song that plays a pattern plays it in, in Arrange's order.
fn scales_in_song(song: &Song, name: &str) -> Vec<String> {
    let mut names = Vec::new();
    for scene in song.scenes() {
        for (_, clip) in scene.clip_slots() {
            if clip_plays(clip, name) {
                names.extend(clip_scale(song, scene, clip));
            }
        }
    }
    names
}

/// The scale a clip of a song plays a pattern in; none where the song has no such clip or it does not play the pattern.
fn opened_clip_scale(song: &Song, name: &str, opened: ClipId) -> Option<String> {
    let scene = song.scenes().get(song.scene_index(opened.scene)?)?;
    let clip = scene.clip_slot(opened.track).filter(|clip| clip_plays(clip, name))?;
    clip_scale(song, scene, clip)
}

/// The scales a pattern plays in, each once.
pub fn scales_of_pattern(setlist: &Setlist, song: &Song, name: &str) -> Vec<String> {
    PlayingClips::of(setlist, name).unique_scales(song)
}

/// The scale a pattern's chords are spelled in: the first it plays in; None where it plays in none.
pub fn pattern_chord_scale(setlist: &Setlist, song: &Song, name: &str) -> Option<ChordScale> {
    let first = scales_of_pattern(setlist, song, name).into_iter().next()?;
    setlist.named_scale(&first)?.chord_scale()
}

/// The name of the scale that a pattern's page plays it in, by Listen and by a key: that of the clip the page was opened
/// from, where it still plays the pattern, else of the song's first clip that plays it, in Arrange's order, else the
/// song's.
pub fn played_scale_name(song: &Song, name: &str, opened: Option<ClipId>) -> Option<String> {
    opened
        .and_then(|clip| opened_clip_scale(song, name, clip))
        .or_else(|| scales_in_song(song, name).into_iter().next())
        .or_else(|| song.own(&song::SCALE))
}

/// The scale a pattern's page writes a played key in; none where the pattern plays in none, as C major spells it.
pub fn played_scale(
    setlist: &Setlist,
    song: &Song,
    name: &str,
    opened: Option<ClipId>,
) -> Option<ChordScale> {
    setlist.named_scale(&played_scale_name(song, name, opened)?)?.chord_scale()
}

pub fn scale_half_steps(setlist: &Setlist, name: &str) -> Vec<i64> {
    match setlist.named_scale(name) {
        Some(scale) => {
            ScaleType::named(&scale.get(&KIND)).map_or(Vec::new(), |kind| kind.shape().to_vec())
        }
        _ => Vec::new(),
    }
}

/// A scale's notes as MIDI numbers, each once on the way up from its root in the octave a melody's preview plays in to
/// the root an octave above, as its Listen plays them (1485 B); none for a scale the set does not hold.
pub fn scale_run(setlist: &Setlist, name: &str) -> Vec<i64> {
    let Some(root) = semitones_above_c(&scale_root(setlist, name)) else {
        return Vec::new();
    };
    let octave = i64::try_from(previews::PREVIEW_OCTAVE).unwrap_or_default();
    let start = octave * HALF_STEPS_PER_OCTAVE + root;
    let steps = scale_half_steps(setlist, name);
    let mut run: Vec<i64> = steps.iter().map(|step| start + step).collect();
    if !run.is_empty() {
        run.push(start + HALF_STEPS_PER_OCTAVE);
    }
    run
}

pub fn scale_root(setlist: &Setlist, name: &str) -> String {
    match setlist.named_scale(name) {
        Some(scale) => scale.get(&ROOT),
        _ => String::new(),
    }
}

pub(crate) const DEGREE_LIMIT_WITHOUT_A_SCALE: usize = 7;

/// The rows a placed note's pitch is written to.
const PLACED_ROWS: [&str; 3] =
    [PatternRowWords::DEGREE, PatternRowWords::OCTAVE, PatternRowWords::ACCIDENTAL];

type EditResult = Result<(), Refused>;

fn set_step_value(
    pattern: &mut Pattern,
    row: &str,
    step: usize,
    value: Option<Data>,
) -> EditResult {
    Ok(pattern.set_value(row, step, value)?)
}

pub(crate) fn round_down_to_steps(length: Rational, step_size: Rational) -> usize {
    let steps = length / step_size;
    (steps.numerator().div_euclid(steps.denominator()) as usize).max(1)
}

/// Split the note that starts on a step in two at a later one it sounds in, whether ties or its Gate make it long: the
/// second starts there with every value of the first but its length, and lasts what is left of it. Whether it was split,
/// which it is not where another note starts on the later step.
pub fn split_note(
    pattern: &mut Pattern,
    start: usize,
    step: usize,
    step_size: Rational,
) -> Result<bool, Refused> {
    if has_sound(pattern, step) {
        return Ok(false);
    }
    let left = note_length(pattern, start, step_size) - length_of_steps(step - start, step_size);
    let is_tied = is_tied(pattern, start);
    end_note_before(pattern, start, step, step_size)?;
    pattern.copy_note_without_length(start, step);
    if !is_tied {
        set_note_length(pattern, step, left, step_size)?;
    }
    Ok(true)
}

/// The step the note sounding on a step starts on, where it starts before it.
fn start_before(pattern: &Pattern, step: usize, step_size: Rational) -> Option<usize> {
    covering_notes(pattern, step_size).get(&step).copied().filter(|start| *start != step)
}

#[derive(Clone, Debug, PartialEq)]
pub struct StepNote {
    pub degree: Data,
    pub octave: i64,
    pub accidental: Option<&'static str>,
}

impl StepNote {
    /// The note a drum's step holds to sound a MIDI note number: its letter in the Note row, its sign and its octave
    /// (3478); none for a number no letter is a half step from.
    pub fn from_drum_key(key: i64) -> Option<StepNote> {
        let (letter, octave, sign) = key_letter(key)?;
        let degree = Data::text(&letter.to_string());
        Some(StepNote { degree, octave, accidental: sign.map(ClosedSet::word) })
    }
}

/// The name of the note a drum's step writes, its octave left out, such as C#: its letter and its sign, empty for none.
pub fn letter_name(letter: &Data, sign: &str) -> String {
    format!("{}{sign}", letter.as_written())
}

/// Where a new note starts, how long it lasts, and the velocity that its step stores.
pub struct NewNote {
    pub step: usize,
    pub length: Rational,
    pub step_size: Rational,
    pub velocity: Option<Data>,
}

#[derive(Clone, Copy)]
struct StepPlacement {
    step: usize,
    step_count: usize,
    step_size: Rational,
    gate: Option<Rational>,
}

fn place_note(pattern: &mut Pattern, note: StepNote, placement: StepPlacement) -> EditResult {
    let StepPlacement { step, step_count, step_size, gate } = placement;
    let steps = pattern.step_count() as usize;
    let end = step + step_count;
    if end < steps && value(pattern, PatternRowWords::TIE, end).is_some_and(|tie| tie.is_true()) {
        if let Some(start) = start_before(pattern, end, step_size) {
            split_note(pattern, start, end, step_size)?;
        }
    }
    pattern.clear_sound(step)?;
    set_step_value(pattern, PatternRowWords::DEGREE, step, Some(note.degree))?;
    set_step_value(pattern, PatternRowWords::OCTAVE, step, Some(Data::whole(note.octave)))?;
    set_step_value(pattern, PatternRowWords::GATE, step, gate.map(Data::fraction))?;
    set_step_value(pattern, PatternRowWords::ACCIDENTAL, step, note.accidental.map(Data::text))?;
    for later in step + 1..(step + step_count).min(steps) {
        pattern.clear_sound(later)?;
        set_step_value(pattern, PatternRowWords::TIE, later, Some(Data::Bool(true)))?;
    }
    Ok(())
}

/// Make the note sounding on a step end there, where one that starts before it does.
fn cut_note_before(pattern: &mut Pattern, step: usize, step_size: Rational) -> EditResult {
    match start_before(pattern, step, step_size) {
        Some(start) => end_note_before(pattern, start, step, step_size),
        None => Ok(()),
    }
}

/// Make the note that starts on a step end before a later one, for another to start there in place of the tie it may
/// hold; ties left before the later step set the note's length still.
fn end_note_before(
    pattern: &mut Pattern,
    start: usize,
    step: usize,
    step_size: Rational,
) -> EditResult {
    if tied_end(pattern, start).min(step) > start + 1 {
        return Ok(());
    }
    set_note_length(pattern, start, length_of_steps(step - start, step_size), step_size)
}

/// Whether a chord starts on a step, which takes the pitch of a note drawn there and leaves the rest of the step as it
/// was.
pub(crate) fn starts_chord(pattern: &Pattern, step: usize) -> bool {
    value(pattern, PatternRowWords::DEGREE, step).is_some()
        && value(pattern, PatternRowWords::CHORD, step).is_some()
}

pub fn draw_note(pattern: &mut Pattern, note: StepNote, new: NewNote) -> EditResult {
    let NewNote { step, length, step_size, velocity } = new;
    if starts_chord(pattern, step) {
        set_step_value(pattern, PatternRowWords::DEGREE, step, Some(note.degree))?;
        set_step_value(pattern, PatternRowWords::OCTAVE, step, Some(Data::whole(note.octave)))?;
        return set_step_value(
            pattern,
            PatternRowWords::ACCIDENTAL,
            step,
            note.accidental.map(Data::text),
        );
    }
    cut_note_before(pattern, step, step_size)?;
    let placement = if length < step_size {
        StepPlacement { step, step_count: 1, step_size, gate: Some(length) }
    } else {
        let step_count = round_down_to_steps(length, step_size);
        StepPlacement { step, step_count, step_size, gate: None }
    };
    place_note(pattern, note, placement)?;
    set_step_value(pattern, PatternRowWords::VELOCITY, step, velocity)
}

/// The parts of a step a note inside one step can last, shortest first.
const STEP_PARTS: [Rational; 3] =
    [Rational::from_lowest_terms(1, 4), Rational::from_lowest_terms(1, 2), Rational::whole(1)];

/// The lengths a note inside one step steps through, shortest first: the parts of the step that are not shorter than the
/// shortest length a page offers, and the whole step, however short it is.
fn lengths_in_step(step_size: Rational) -> impl DoubleEndedIterator<Item = Rational> {
    let lengths = STEP_PARTS.map(|part| step_size * part);
    let is_long_enough = move |length: &Rational| *length >= SHORTEST_LENGTH.min(step_size);
    lengths.into_iter().filter(is_long_enough)
}

/// Make a note a step longer, or one shorter than a step the next longer part of the step: by a tie into a rest, or by
/// its gate where the gate or its dot made it long or another note starts on the step it goes on into. Whether it had
/// room in the steps it can last in, and the gate could store its length.
pub fn lengthen_note(
    pattern: &mut Pattern,
    room: &Range<usize>,
    step_size: Rational,
) -> Result<bool, Refused> {
    let start = room.start;
    let length = note_length(pattern, start, step_size);
    if let Some(longer) = lengths_in_step(step_size).find(|part| *part > length) {
        set_note_length(pattern, start, longer, step_size)?;
        return Ok(true);
    }
    let end = start + note_span(pattern, start, step_size);
    if end >= room.end {
        return Ok(false);
    }
    let is_long_by_gate = length != step_size && !is_tied(pattern, start);
    if !is_long_by_gate && !has_sound(pattern, end) {
        set_step_value(pattern, PatternRowWords::TIE, end, Some(Data::Bool(true)))?;
        return Ok(true);
    }
    let longer = length + step_size;
    if longer > Rational::whole(i128::from(MAX_GATE)) {
        return Ok(false);
    }
    remove_ties(pattern, start)?;
    set_note_length(pattern, start, longer, step_size)?;
    Ok(true)
}

/// Take away the ties that hold a note.
fn remove_ties(pattern: &mut Pattern, start: usize) -> EditResult {
    for tied in start + 1..tied_end(pattern, start) {
        set_step_value(pattern, PatternRowWords::TIE, tied, Some(Data::Bool(false)))?;
    }
    Ok(())
}

/// Make a note a step shorter, by its last tie or by its gate, or one of a step or less the next shorter part of the
/// step; whether it was longer than the shortest.
pub fn shorten_note(
    pattern: &mut Pattern,
    start: usize,
    step_size: Rational,
) -> Result<bool, Refused> {
    let length = note_length(pattern, start, step_size);
    if length <= step_size {
        let shorter = lengths_in_step(step_size).rfind(|part| *part < length);
        if let Some(shorter) = shorter {
            set_note_length(pattern, start, shorter, step_size)?;
        }
        return Ok(shorter.is_some());
    }
    if is_tied(pattern, start) {
        let last = tied_end(pattern, start) - 1;
        set_step_value(pattern, PatternRowWords::TIE, last, Some(Data::Bool(false)))?;
        if is_tied(pattern, start) {
            return Ok(true);
        }
    }
    let shortest = lengths_in_step(step_size).next().unwrap_or(step_size);
    set_note_length(pattern, start, (length - step_size).max(shortest), step_size)?;
    Ok(true)
}

/// A note moved: the step it starts on, and the step and pitch it starts on after.
#[derive(Clone, Debug, PartialEq)]
pub struct NoteMove {
    pub start: usize,
    pub to: usize,
    pub note: StepNote,
}

/// Move a note, with everything its step holds that a rest does not and its ties, so that it starts on another step at
/// another pitch, in place of what sounded there; the step it left holds what a rest holds.
pub fn move_note(pattern: &mut Pattern, moved: &NoteMove, step_size: Rational) -> EditResult {
    let NoteMove { start, to, .. } = *moved;
    let held: Vec<(&str, Data)> = PATTERN_ROWS
        .iter()
        .filter_map(|row| Some((*row, value(pattern, row, start)?.clone())))
        .collect();
    let steps_held = tied_end(pattern, start) - start;
    pattern.clear_sound(start)?;
    // What clearing the step changed is the note's own; the rest stays on the step.
    let own: Vec<(&str, Data)> =
        held.into_iter().filter(|(row, data)| value(pattern, row, start) != Some(data)).collect();
    cut_note_before(pattern, to, step_size)?;
    let placement = StepPlacement { step: to, step_count: steps_held, step_size, gate: None };
    place_note(pattern, moved.note.clone(), placement)?;
    for (row, data) in own.into_iter().filter(|(row, _)| !PLACED_ROWS.contains(row)) {
        set_step_value(pattern, row, to, Some(data))?;
    }
    Ok(())
}

/// Where a note is dragged to end: a step, and how far across it, from 0 at its start to 1 at its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoteEnd {
    pub step: usize,
    pub across: Rational,
}

/// The parts of a step that a dragged note can end at, up to the whole step.
const QUARTERS: i128 = 4;

impl NoteEnd {
    /// How many steps the end is after the start of a step, less than 0 where it is before it.
    pub fn steps_after(&self, start: usize) -> Rational {
        Rational::whole(self.step as i128 - start as i128) + self.across
    }

    /// The length of a note that starts on a step and ends here, to the nearest quarter of a step and never shorter than
    /// the shortest note.
    pub(super) fn length_from(&self, start: usize, step_size: Rational) -> Rational {
        let quarter = step_size / Rational::whole(QUARTERS);
        let shortest = (SHORTEST_LENGTH.min(step_size) / quarter).ceil();
        let quarters = (self.steps_after(start) * Rational::whole(QUARTERS)).round();
        quarter * Rational::whole(quarters.max(shortest))
    }
}

/// Make a note end where it is dragged, or as near to it as it can in the steps it can last in: by ties where it ends
/// with a step and no other note starts inside it, else by its gate.
pub fn stretch_note(
    pattern: &mut Pattern,
    room: &Range<usize>,
    end: NoteEnd,
    step_size: Rational,
) -> EditResult {
    let start = room.start;
    let most = length_of_steps(room.end - start, step_size);
    let length = end.length_from(start, step_size).min(most);
    let longest_gate = longest_gate_of(pattern, start, step_size);
    let steps = (length / step_size).round() as usize;
    let is_whole = length == length_of_steps(steps, step_size);
    let tied_end = tied_end(pattern, start);
    let is_free = !(tied_end..start + steps).any(|step| has_sound(pattern, step));
    remove_ties(pattern, start)?;
    if is_free && (is_whole || length > longest_gate) {
        return tie_steps(pattern, start..start + steps, step_size);
    }
    set_note_length(pattern, start, length.min(longest_gate), step_size)
}

/// The longest that the gate of a note can make it as it is dragged, in quarters of a step: four whole notes, or as long
/// as its gate and its dot make it now.
fn longest_gate_of(pattern: &Pattern, start: usize, step_size: Rational) -> Rational {
    let quarter = step_size / Rational::whole(QUARTERS);
    let quarters = (Rational::whole(i128::from(MAX_GATE)) / quarter).floor();
    let longest = quarter * Rational::whole(quarters);
    if is_tied(pattern, start) {
        return longest;
    }
    longest.max(note_length(pattern, start, step_size))
}

/// Make the note on the first of some steps last them all by ties, and end with the last of them.
fn tie_steps(pattern: &mut Pattern, steps: Range<usize>, step_size: Rational) -> EditResult {
    set_note_length(pattern, steps.start, step_size, step_size)?;
    for tied in steps.start + 1..steps.end {
        set_step_value(pattern, PatternRowWords::TIE, tied, Some(Data::Bool(true)))?;
    }
    if is_true(value(pattern, PatternRowWords::TIE, steps.end)) {
        set_step_value(pattern, PatternRowWords::TIE, steps.end, Some(Data::Bool(false)))?;
    }
    Ok(())
}

pub fn toggle_accidental(pattern: &mut Pattern, start: usize, accidental: &str) -> EditResult {
    let current = value(pattern, PatternRowWords::ACCIDENTAL, start).and_then(Data::as_str);
    let toggled = (current != Some(accidental)).then(|| Data::text(accidental));
    set_step_value(pattern, PatternRowWords::ACCIDENTAL, start, toggled)
}
