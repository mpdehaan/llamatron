// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the band shares space in a section (WIZ-60.8): notes under MIDI 48 (llamatron's C4) from anyone but the bass,
//! accompanists in the tune's register while it sounds, and the bass's notes that land with the kick.

use llamatron_importers::reading::{MidiPart, PartNote};
use llamatron_names::file_format::GmDrum;

use crate::heard::Section;
use crate::measures::part::sounds_with;
use crate::names::BASS_FLOOR;
use crate::roles::Roles;

/// The band's measures in one section.
pub(crate) struct BandMeasure {
    pub(crate) low_notes: usize,
    pub(crate) crowding: Option<f64>,
    pub(crate) bass_with_kick: Option<f64>,
}

impl BandMeasure {
    pub(crate) fn of(parts: &[MidiPart], roles: &Roles, section: &Section) -> BandMeasure {
        let tune = roles.tune_notes(parts, section);
        let accompaniment = accompaniment_of(parts, roles, section);
        BandMeasure {
            low_notes: count_below_floor(&accompaniment) + count_below_floor(&tune),
            crowding: crowding(&accompaniment, &tune),
            bass_with_kick: bass_with_kick(
                &roles.bass_notes(parts, section),
                &kicks(parts, section),
            ),
        }
    }
}

/// The notes of every accompanist in a section.
pub(crate) fn accompaniment_of(
    parts: &[MidiPart],
    roles: &Roles,
    section: &Section,
) -> Vec<PartNote> {
    parts
        .iter()
        .enumerate()
        .filter(|(place, part)| roles.is_accompanist(*place, part))
        .flat_map(|(_, part)| section.notes_of(part))
        .collect()
}

fn count_below_floor(notes: &[PartNote]) -> usize {
    notes.iter().filter(|note| note.pitch < BASS_FLOOR).count()
}

/// The share of accompanying notes inside the tune's range of the section that sound with a tune note.
fn crowding(accompaniment: &[PartNote], tune: &[PartNote]) -> Option<f64> {
    let lowest = tune.iter().map(|note| note.pitch).min()?;
    let highest = tune.iter().map(|note| note.pitch).max()?;
    if accompaniment.is_empty() {
        return Some(0.0);
    }
    let crowded = accompaniment
        .iter()
        .filter(|note| (lowest..=highest).contains(&note.pitch) && sounds_with(note, tune))
        .count();
    Some(crowded as f64 / accompaniment.len() as f64)
}

fn kicks(parts: &[MidiPart], section: &Section) -> Vec<PartNote> {
    parts
        .iter()
        .filter(|part| part.is_drums())
        .flat_map(|part| section.notes_of(part))
        .filter(|note| note.pitch == GmDrum::KICK || note.pitch == GmDrum::KICK_2)
        .collect()
}

/// The share of the bass's notes that start with a kick.
fn bass_with_kick(bass: &[PartNote], kicks: &[PartNote]) -> Option<f64> {
    if bass.is_empty() || kicks.is_empty() {
        return None;
    }
    let together = bass
        .iter()
        .filter(|note| kicks.iter().any(|kick| kick.start == note.start))
        .count();
    Some(together as f64 / bass.len() as f64)
}
