// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Answers questions about a pattern's notes, scales and octaves, and makes the piano roll's edits.

use std::collections::BTreeMap;

use llamatron_engine::tables::gate_modifier;
use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::instrument_keys::instrument_label;
use llamatron_model::objects::instrument_previews;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::{ClipSlot, Song};
use llamatron_model::schema::tables::limits::{MAX_GATE, MAX_OCTAVE, MIN_OCTAVE};
use llamatron_model::schema::validation::written_length;
use llamatron_model::values::scale::ScaleType;
use llamatron_names::file_format::{Accidental, ClipSlotSetting, Row, Section, TrackSetting};
use llamatron_names::fill;
use llamatron_strings::named;

use crate::document::uses::clip_slots_naming;

pub fn value<'a>(pattern: &'a Pattern, row: &str, step: usize) -> Option<&'a Data> {
    pattern
        .row(row)
        .and_then(|values| values.get(step))
        .filter(|value| !value.is_null())
}

fn is_true(value: Option<&Data>) -> bool {
    value.is_some_and(Data::is_true)
}

pub fn has_sound(pattern: &Pattern, step: usize) -> bool {
    pattern.has_sound(step)
}

pub fn note_steps(pattern: &Pattern) -> Vec<usize> {
    (0..pattern.step_count() as usize)
        .filter(|step| has_sound(pattern, *step))
        .collect()
}

fn tied_end(pattern: &Pattern, step: usize) -> usize {
    let steps = pattern.step_count() as usize;
    let mut end = step + 1;
    while end < steps && is_true(value(pattern, Row::TIE, end)) {
        end += 1;
    }
    end
}

pub fn gate_length(pattern: &Pattern, step: usize) -> Option<Rational> {
    let gate = value(pattern, Row::GATE, step)?;
    let length = written_length(gate, Rational::whole(MAX_GATE as i128)).ok()?;
    match value(pattern, Row::DOT, step).and_then(Data::as_str) {
        None => Some(length),
        Some(modifier) => Some(length * gate_modifier(modifier).unwrap_or(Rational::whole(1))),
    }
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

pub fn note_span(pattern: &Pattern, step: usize, step_size: Rational) -> usize {
    let steps = pattern.step_count() as usize;
    let mut end = tied_end(pattern, step);
    if let Some(gate) = gate_length(pattern, step) {
        let reach = step + round_up_to_steps(gate, step_size).max(1);
        end = end.max(reach.min(steps));
        while end < steps && is_true(value(pattern, Row::TIE, end)) {
            end += 1;
        }
    }
    end - step
}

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

pub fn partial_cell(pattern: &Pattern, step: usize, step_size: Rational) -> Option<Rational> {
    let gate = gate_length(pattern, step)?;
    let steps = gate / step_size;
    let whole = steps.numerator().div_euclid(steps.denominator());
    if whole * steps.denominator() == steps.numerator()
        || whole as usize + 1 != note_span(pattern, step, step_size)
    {
        return None;
    }
    Some(Rational::new(
        steps.numerator() - whole * steps.denominator(),
        steps.denominator(),
    ))
}

fn clip_plays(clip: &ClipSlot, name: &str) -> bool {
    let own = clip.pattern_names().iter().any(|pattern| pattern == name);
    let morph_to = clip
        .stored_value(ClipSlotSetting::MORPH_TO)
        .and_then(Data::as_str)
        == Some(name);
    own || morph_to
}

fn scales_in_song(song: &Song, name: &str) -> Vec<String> {
    let mut names = Vec::new();
    for scene in song.scenes() {
        for (_, clip) in scene.clip_slots() {
            if !clip_plays(clip, name) {
                continue;
            }
            let from_song = || song.scale_name();
            let from_above = || scene.scale_name().or_else(from_song);
            names.extend(clip.scale_name().or_else(from_above));
        }
    }
    names
}

pub fn scales_for_pattern(setlist: &Setlist, name: &str) -> Vec<String> {
    let mut names = Vec::new();
    for song_name in setlist.song_names() {
        let Some(song) = setlist.song(song_name) else {
            continue;
        };
        names.extend(scales_in_song(song, name));
    }
    names
}

/// The scale an instrument's preview plays in: its own, or the hidden chromatic scale on C, or none for drums.
fn scales_of_preview(setlist: &Setlist, instrument: &str) -> Vec<String> {
    let held = setlist.instrument(instrument);
    let preview = held.and_then(Instrument::preview);
    if preview.is_some_and(Pattern::is_drum) {
        return Vec::new();
    }
    if held.and_then(Instrument::preview_scale).is_some() {
        return vec![instrument_previews::preview_scale_key(instrument)];
    }
    vec![instrument_previews::PREVIEW_SCALE_KEY.to_string()]
}

pub fn scales_of_pattern(setlist: &Setlist, song: &Song, name: &str) -> Vec<String> {
    if let Some(instrument) = instrument_previews::preview_instrument(name) {
        return scales_of_preview(setlist, instrument);
    }
    let names = if clip_slots_naming(setlist, Section::PATTERNS, name).is_empty() {
        song.scale_name().into_iter().collect()
    } else {
        scales_for_pattern(setlist, name)
    };
    let mut unique: Vec<String> = Vec::new();
    for scale in names {
        if !unique.contains(&scale) {
            unique.push(scale);
        }
    }
    unique
}

pub fn pattern_scale(setlist: &Setlist, song: &Song, name: &str) -> Option<String> {
    let scales = scales_of_pattern(setlist, song, name);
    (scales.len() == 1).then(|| scales[0].clone())
}

pub fn scale_half_steps(setlist: &Setlist, name: &str) -> Vec<i64> {
    match setlist.named_scale(name) {
        Some(scale) => scale
            .kind()
            .as_str()
            .and_then(ScaleType::named)
            .map_or(Vec::new(), |kind| kind.shape().to_vec()),
        _ => Vec::new(),
    }
}

pub fn scale_root(setlist: &Setlist, name: &str) -> String {
    match setlist.named_scale(name) {
        Some(scale) => scale.root().as_str().unwrap_or("").to_string(),
        _ => String::new(),
    }
}

pub fn degree_limit(setlist: &Setlist, song: &Song, name: &str) -> usize {
    let mut names: Vec<String> = song.scale_name().into_iter().collect();
    names.extend(scales_for_pattern(setlist, name));
    names
        .iter()
        .map(|scale| scale_half_steps(setlist, scale).len())
        .max()
        .unwrap_or(DEGREE_LIMIT_WITHOUT_A_SCALE)
}

pub const DEGREE_LIMIT_WITHOUT_A_SCALE: usize = 7;

pub fn pattern_octave_range(setlist: &Setlist, name: &str) -> Option<(i64, i64)> {
    let mut plays: Vec<(String, String)> = clip_slots_naming(setlist, Section::PATTERNS, name)
        .into_iter()
        .map(|(song, _, _, track)| (song, track))
        .collect();
    plays.sort();
    plays.dedup();
    if plays.len() != 1 {
        return None;
    }
    let (song, track) = &plays[0];
    let track = setlist.song(song)?.track(track)?;
    let octave = |setting: &str, default: i64| {
        track
            .stored_value(setting)
            .and_then(Data::as_i64)
            .unwrap_or(default)
    };
    Some((
        octave(TrackSetting::LOWEST_OCTAVE, MIN_OCTAVE),
        octave(TrackSetting::HIGHEST_OCTAVE, MAX_OCTAVE),
    ))
}

const SPLIT_ROWS: [&str; 5] = [
    Row::DEGREE,
    Row::ACCIDENTAL,
    Row::OCTAVE,
    Row::CHORD,
    Row::VELOCITY,
];
const ACCIDENTAL_CYCLE: [Option<&str>; 3] = [None, Some(Accidental::SHARP), Some(Accidental::FLAT)];

type EditResult = Result<(), String>;

fn set_step_value(
    pattern: &mut Pattern,
    row: &str,
    step: usize,
    value: Option<Data>,
) -> EditResult {
    pattern
        .set_value(row, step, value)
        .map_err(|problem| problem.message)
}

fn round_down_to_steps(length: Rational, step_size: Rational) -> usize {
    let steps = length / step_size;
    (steps.numerator().div_euclid(steps.denominator()) as usize).max(1)
}

pub fn tied_note_start(pattern: &Pattern, step: usize) -> Option<usize> {
    let mut step = step as i64;
    while value(pattern, Row::DEGREE, step as usize).is_none() {
        if !value(pattern, Row::TIE, step as usize).is_some_and(|tie| tie.is_true()) {
            return None;
        }
        step -= 1;
        if step < 0 {
            return None;
        }
    }
    Some(step as usize)
}

pub fn split_note(pattern: &mut Pattern, step: usize) -> Result<bool, String> {
    let Some(start) = tied_note_start(pattern, step).filter(|start| *start != step) else {
        return Ok(false);
    };
    for row in SPLIT_ROWS {
        let source_value = value(pattern, row, start).cloned();
        set_step_value(pattern, row, step, source_value)?;
    }
    set_step_value(pattern, Row::TIE, step, Some(Data::Bool(false)))?;
    Ok(true)
}

#[derive(Clone)]
pub struct StepNote {
    pub degree: Data,
    pub octave: i64,
    pub accidental: Option<&'static str>,
}

pub struct NoteSpan {
    pub step: usize,
    pub length: Rational,
    pub step_size: Rational,
}

struct Placement {
    step: usize,
    step_count: usize,
    gate: Option<String>,
}

fn place_note(pattern: &mut Pattern, note: StepNote, placement: Placement) -> EditResult {
    let Placement {
        step,
        step_count,
        gate,
    } = placement;
    let steps = pattern.step_count() as usize;
    let end = step + step_count;
    if end < steps && value(pattern, Row::TIE, end).is_some_and(|tie| tie.is_true()) {
        split_note(pattern, end)?;
    }
    pattern
        .clear_sound(step)
        .map_err(|problem| problem.message)?;
    set_step_value(pattern, Row::DEGREE, step, Some(note.degree))?;
    set_step_value(pattern, Row::OCTAVE, step, Some(Data::whole(note.octave)))?;
    set_step_value(pattern, Row::GATE, step, gate.map(|gate| Data::text(&gate)))?;
    set_step_value(
        pattern,
        Row::ACCIDENTAL,
        step,
        note.accidental.map(Data::text),
    )?;
    for later in step + 1..(step + step_count).min(steps) {
        pattern
            .clear_sound(later)
            .map_err(|problem| problem.message)?;
        set_step_value(pattern, Row::TIE, later, Some(Data::Bool(true)))?;
    }
    Ok(())
}

fn cut_gate_before(pattern: &mut Pattern, step: usize, step_size: Rational) -> EditResult {
    let Some(start) = covering_notes(pattern, step_size)
        .get(&step)
        .copied()
        .filter(|start| *start != step)
    else {
        return Ok(());
    };
    let Some(gate) = gate_length(pattern, start) else {
        return Ok(());
    };
    if start + round_up_to_steps(gate, step_size) <= step {
        return Ok(());
    }
    set_step_value(
        pattern,
        Row::GATE,
        start,
        Some(Data::text(
            &(step_size * Rational::whole((step - start) as i128)).to_string(),
        )),
    )?;
    set_step_value(pattern, Row::DOT, start, None)
}

pub fn draw_note(pattern: &mut Pattern, note: StepNote, span: &NoteSpan) -> EditResult {
    let NoteSpan {
        step,
        length,
        step_size,
    } = *span;
    let starts_chord =
        value(pattern, Row::DEGREE, step).is_some() && value(pattern, Row::CHORD, step).is_some();
    if starts_chord {
        set_step_value(pattern, Row::DEGREE, step, Some(note.degree))?;
        set_step_value(pattern, Row::OCTAVE, step, Some(Data::whole(note.octave)))?;
        return set_step_value(
            pattern,
            Row::ACCIDENTAL,
            step,
            note.accidental.map(Data::text),
        );
    }
    cut_gate_before(pattern, step, step_size)?;
    let placement = if length < step_size {
        Placement {
            step,
            step_count: 1,
            gate: Some(length.to_string()),
        }
    } else {
        Placement {
            step,
            step_count: round_down_to_steps(length, step_size),
            gate: None,
        }
    };
    place_note(pattern, note, placement)
}

pub fn lengthen_note(
    pattern: &mut Pattern,
    start: usize,
    step_size: Rational,
) -> Result<bool, String> {
    if gate_length(pattern, start).is_some_and(|gate| gate < step_size) {
        set_step_value(pattern, Row::GATE, start, None)?;
        set_step_value(pattern, Row::DOT, start, None)?;
        return Ok(true);
    }
    let end = start + note_span(pattern, start, step_size);
    if end >= pattern.step_count() as usize || has_sound(pattern, end) {
        return Ok(false);
    }
    set_step_value(pattern, Row::TIE, end, Some(Data::Bool(true)))?;
    Ok(true)
}

pub fn shorten_note(
    pattern: &mut Pattern,
    start: usize,
    step_size: Rational,
) -> Result<bool, String> {
    let last = start + note_span(pattern, start, step_size) - 1;
    if last > start && value(pattern, Row::TIE, last).is_some_and(|tie| tie.is_true()) {
        set_step_value(pattern, Row::TIE, last, Some(Data::Bool(false)))?;
        return Ok(true);
    }
    let Some(gate_text) = value(pattern, Row::GATE, start)
        .and_then(Data::as_str)
        .map(str::to_string)
    else {
        return Ok(false);
    };
    let Ok(gate) = written_length(&Data::text(&gate_text), Rational::whole(MAX_GATE as i128))
    else {
        return Ok(false);
    };
    if gate <= step_size {
        return Ok(false);
    }
    let shorter = gate - step_size;
    let gate = (shorter != step_size).then(|| Data::text(&shorter.to_string()));
    set_step_value(pattern, Row::GATE, start, gate)?;
    Ok(true)
}

pub fn cycle_accidental(pattern: &mut Pattern, start: usize) -> EditResult {
    let current = value(pattern, Row::ACCIDENTAL, start)
        .and_then(Data::as_str)
        .map(str::to_string);
    let index = ACCIDENTAL_CYCLE
        .iter()
        .position(|each| each.map(str::to_string) == current)
        .unwrap_or(0);
    let following = ACCIDENTAL_CYCLE[(index + 1) % ACCIDENTAL_CYCLE.len()];
    set_step_value(pattern, Row::ACCIDENTAL, start, following.map(Data::text))
}

pub fn shown_pattern_name(name: &str) -> String {
    match instrument_previews::preview_instrument(name) {
        Some(instrument) => named(
            llamatron_strings::names::MSG_INSTRUMENT_PREVIEW_NAME,
            &[(fill::INSTRUMENT, instrument_label(instrument).into())],
        ),
        None => name.to_string(),
    }
}

pub fn shown_scale_name(name: &str) -> String {
    if name == instrument_previews::PREVIEW_SCALE_KEY {
        return llamatron_strings::names::MSG_PREVIEW_SCALE_NAME.to_string();
    }
    name.to_string()
}
