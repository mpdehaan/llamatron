// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The hook as it is heard: the tune's first two bars in the first chorus that has a tune, scored on the measures of
//! a hook the wizard chooses by (WIZ-28.25), with its syncopation, how far it stands over the accompaniment, and the
//! checks of WIZ-60.5.

use std::collections::BTreeSet;

use llamatron_importers::keys::MusicalKey;
use llamatron_importers::reading::PartNote;
use llamatron_math::rational::Rational;
use llamatron_music_theory::hook_measures::{
    compact_range, plain_contour, recovered_leap, short_into_long, single_peak_on_stress,
    stresses_agree,
};
use llamatron_music_theory::tune::TuneNote;
use llamatron_names::file_format::SectionKind;

use crate::grid::syncopation;
use crate::heard::{HeardSong, Section};
use crate::measures::band::accompaniment_of;
use crate::measures::part::mean;
use crate::names::HOOK_BARS;
use crate::pitch::scale_step;
use crate::roles::Roles;

/// The eighths of a whole note, the grid the hook measures read.
const EIGHTHS: i128 = 8;
/// The sixteenths of a whole note, the grid two rhythms are compared on.
const SIXTEENTHS: i128 = 16;
/// The measures of a hook the wizard scores by that read the notes alone (WIZ-28.25).
const HOOK_MEASURES: usize = 6;

/// The hook's measures.
pub(crate) struct HookMeasure {
    pub(crate) note_count: usize,
    pub(crate) pitch_count: usize,
    /// The measures of WIZ-28.25 the wizard scores by, each 0 to 1, in the hook table's order.
    pub(crate) scores: [f64; HOOK_MEASURES],
    pub(crate) syncopation: Option<f64>,
    pub(crate) over_accompaniment: f64,
    pub(crate) rhythm_unlike_verse: Option<bool>,
    pub(crate) peak_above_before: bool,
}

impl HookMeasure {
    pub(crate) fn of(song: &HeardSong, roles: &Roles, key: &MusicalKey) -> Option<HookMeasure> {
        let (window, notes) = hook_window(song, roles)?;
        let tune = tune_notes(&notes, &window, key);
        let pitches: BTreeSet<i64> = notes.iter().map(|note| note.pitch).collect();
        let measures: [fn(&[TuneNote]) -> f64; HOOK_MEASURES] = [
            short_into_long,
            recovered_leap,
            single_peak_on_stress,
            plain_contour,
            compact_range,
            stresses_agree,
        ];
        Some(HookMeasure {
            note_count: notes.len(),
            pitch_count: pitches.len(),
            scores: measures.map(|measure| measure(&tune)),
            syncopation: syncopation(&notes, window.start, song.bar, HOOK_BARS as usize),
            over_accompaniment: loudness_over(
                &notes,
                &accompaniment_of(&song.parts, roles, &window),
            ),
            rhythm_unlike_verse: rhythm_unlike_verse(song, roles, &notes, &window),
            peak_above_before: peak_above_before(song, roles, &notes, &window),
        })
    }
}

/// The first two bars of the first chorus with a tune, as a section of their own, and the tune's notes in them.
fn hook_window(song: &HeardSong, roles: &Roles) -> Option<(Section, Vec<PartNote>)> {
    chorus_openings(song)
        .into_iter()
        .map(|window| (roles.tune_notes(&song.parts, &window), window))
        .find(|(notes, _)| !notes.is_empty())
        .map(|(notes, window)| (window, notes))
}

/// The first two bars of every chorus.
fn chorus_openings(song: &HeardSong) -> Vec<Section> {
    song.sections
        .iter()
        .filter(|section| section.is_kind(SectionKind::CHORUS))
        .map(|section| two_bars_from(section, section.start, song.bar))
        .collect()
}

/// A section's two bars from a time.
fn two_bars_from(section: &Section, start: Rational, bar: Rational) -> Section {
    section.between(start, start + bar * Rational::whole(HOOK_BARS))
}

/// The notes as the hook measures read them: eighths from the window's start, and steps of the key's scale.
fn tune_notes(notes: &[PartNote], window: &Section, key: &MusicalKey) -> Vec<TuneNote> {
    notes
        .iter()
        .map(|note| TuneNote {
            start: in_grid(note.start - window.start, EIGHTHS),
            length: in_grid(note.end - note.start, EIGHTHS).max(1),
            step: scale_step(note.pitch, key),
        })
        .collect()
}

/// A length in whole notes as a count of a grid's places, rounded.
fn in_grid(length: Rational, places: i128) -> usize {
    (length * Rational::whole(places)).round().max(0) as usize
}

/// How much louder the hook's notes are than the accompaniment's under them, in velocity.
fn loudness_over(hook: &[PartNote], accompaniment: &[PartNote]) -> f64 {
    let hook_velocities: Vec<i64> = hook.iter().map(|note| note.velocity).collect();
    let under: Vec<i64> = accompaniment.iter().map(|note| note.velocity).collect();
    mean(&hook_velocities) - mean(&under)
}

/// The hook's onsets, as sixteenths from the window's start.
fn rhythm_of(notes: &[PartNote], start: Rational) -> BTreeSet<usize> {
    notes
        .iter()
        .map(|note| in_grid(note.start - start, SIXTEENTHS))
        .collect()
}

/// Whether no two-bar line of the first verse's tune starts its notes where the hook does; None without a verse.
fn rhythm_unlike_verse(
    song: &HeardSong,
    roles: &Roles,
    hook: &[PartNote],
    window: &Section,
) -> Option<bool> {
    let verse = song.first_of_kind(SectionKind::VERSE)?;
    let hook_rhythm = rhythm_of(hook, window.start);
    let line = song.bar * Rational::whole(HOOK_BARS);
    let lines = (verse.length() / line).floor().max(0);
    let shared = (0..lines)
        .map(|place| verse.start + line * Rational::whole(place))
        .any(|start| line_rhythm(song, roles, verse, start) == hook_rhythm);
    Some(!shared)
}

fn line_rhythm(
    song: &HeardSong,
    roles: &Roles,
    verse: &Section,
    start: Rational,
) -> BTreeSet<usize> {
    let line = two_bars_from(verse, start, song.bar);
    rhythm_of(&roles.tune_notes(&song.parts, &line), start)
}

/// Whether the hook's highest note is above every note the tune plays before it.
fn peak_above_before(song: &HeardSong, roles: &Roles, hook: &[PartNote], window: &Section) -> bool {
    let Some(peak) = hook.iter().map(|note| note.pitch).max() else {
        return false;
    };
    let before = window.between(Rational::ZERO, window.start);
    roles
        .tune_notes(&song.parts, &before)
        .iter()
        .all(|note| note.pitch < peak)
}
