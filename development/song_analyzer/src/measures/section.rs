// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a whole section does: its weight (WIZ-60.9: note starts, their loudness and how many play), the band's
//! sharing of space, its chords, and the tune's peak and blue notes.

use llamatron_importers::keys::MusicalKey;
use llamatron_importers::reading::PartNote;
use llamatron_names::file_format::Quality;
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;

use crate::heard::{HeardSong, Section};
use crate::measures::band::BandMeasure;
use crate::measures::harmony::HarmonyMeasure;
use crate::measures::part::{mean, PartMeasure};
use crate::names::{FLAT_FIFTH, FLAT_THIRD, MINOR_SEVENTH};
use crate::roles::Roles;

/// One section's measures, with each part's.
pub(crate) struct SectionMeasure {
    pub(crate) starts_a_bar: f64,
    pub(crate) mean_velocity: f64,
    pub(crate) players: usize,
    pub(crate) band: BandMeasure,
    pub(crate) harmony: HarmonyMeasure,
    pub(crate) tune_peak: Option<i64>,
    pub(crate) blue_share: Option<f64>,
    /// Each part's measures, by its place in the song's parts, for the parts that play in the section.
    pub(crate) parts: Vec<(usize, PartMeasure)>,
}

impl SectionMeasure {
    pub(crate) fn of(
        song: &HeardSong,
        roles: &Roles,
        section: &Section,
        key: &MusicalKey,
    ) -> SectionMeasure {
        let parts = part_measures(song, section);
        let all_notes: Vec<PartNote> = song
            .parts
            .iter()
            .flat_map(|part| section.notes_of(part))
            .collect();
        let velocities: Vec<i64> = all_notes.iter().map(|note| note.velocity).collect();
        let tune = roles.tune_notes(&song.parts, section);
        SectionMeasure {
            starts_a_bar: all_notes.len() as f64 / song.bars_in(section),
            mean_velocity: mean(&velocities),
            players: parts.len(),
            band: BandMeasure::of(&song.parts, roles, section),
            harmony: HarmonyMeasure::of(song, roles, section, key),
            tune_peak: tune.iter().map(|note| note.pitch).max(),
            blue_share: blue_share(&tune, key),
            parts,
        }
    }

    /// The lowest and highest notes any part but the drums plays in the section.
    pub(crate) fn span(&self, song: &HeardSong) -> Option<(i64, i64)> {
        let pitched: Vec<&PartMeasure> = self
            .parts
            .iter()
            .filter(|(place, _)| !song.parts[*place].is_drums())
            .map(|(_, measure)| measure)
            .collect();
        let lowest = pitched.iter().map(|measure| measure.lowest).min()?;
        let highest = pitched.iter().map(|measure| measure.highest).max()?;
        Some((lowest, highest))
    }
}

/// The measures of each part that plays in a section, by its place in the song's parts.
fn part_measures(song: &HeardSong, section: &Section) -> Vec<(usize, PartMeasure)> {
    let mut measures = Vec::new();
    for (place, part) in song.parts.iter().enumerate() {
        if let Some(measure) = PartMeasure::of(&section.notes_of(part), section, song) {
            measures.push((place, measure));
        }
    }
    measures
}

/// The share of the tune's notes that are blue notes: the flat fifth, and in a major key the flat third and seventh.
fn blue_share(tune: &[PartNote], key: &MusicalKey) -> Option<f64> {
    if tune.is_empty() {
        return None;
    }
    let blue = tune.iter().filter(|note| is_blue(note.pitch, key)).count();
    Some(blue as f64 / tune.len() as f64)
}

fn is_blue(pitch: i64, key: &MusicalKey) -> bool {
    let above = (pitch - key.root_place()).rem_euclid(HALF_STEPS_PER_OCTAVE);
    let is_major = key.kind == Quality::MAJOR;
    above == FLAT_FIFTH || (is_major && (above == FLAT_THIRD || above == MINOR_SEVENTH))
}
