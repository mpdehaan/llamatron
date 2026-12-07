// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A whole song's measures: its key and roles, every section's measures, and its first verse against its first
//! chorus on the band's counts of WIZ-21.16.

use llamatron_importers::keys::{key_of_notes, MusicalKey};
use llamatron_importers::reading::PartNote;
use llamatron_names::file_format::SectionKind;

use crate::heard::HeardSong;
use crate::measures::distance::{distances_between, Distance};
use crate::measures::feel::Feel;
use crate::measures::hook::HookMeasure;
use crate::measures::section::SectionMeasure;
use crate::roles::Roles;

/// How many more semitones the chorus's band must span than the verse's (WIZ-21.16).
const WIDER_BY: i64 = 5;
/// How many times longer, or shorter, the chord players' notes must be in the chorus (WIZ-21.16).
const LENGTH_CHANGE: f64 = 2.0;

/// One song's measures.
pub(crate) struct SongMeasure {
    pub(crate) key: MusicalKey,
    pub(crate) roles: Roles,
    pub(crate) feel: Feel,
    pub(crate) sections: Vec<SectionMeasure>,
    pub(crate) hook: Option<HookMeasure>,
    /// Each section against the one before it, the first having none.
    pub(crate) distances: Vec<Option<Distance>>,
}

/// The first verse against the first chorus: whether the chorus has more players, a band 5 semitones wider, chord
/// notes twice or half as long, and more note starts.
pub(crate) struct Contrast {
    pub(crate) more_players: bool,
    pub(crate) wider_span: bool,
    pub(crate) chord_lengths_change: bool,
    pub(crate) busier: bool,
}

impl SongMeasure {
    pub(crate) fn of(song: &HeardSong) -> SongMeasure {
        let roles = Roles::of(&song.parts, song.declared_tune.as_deref());
        let pitched: Vec<PartNote> = song
            .parts
            .iter()
            .filter(|part| !part.is_drums())
            .flat_map(|part| part.notes.iter().copied())
            .collect();
        let key = key_of_notes(&pitched);
        let sections: Vec<SectionMeasure> = song
            .sections
            .iter()
            .map(|section| SectionMeasure::of(song, &roles, section, &key))
            .collect();
        let hook = HookMeasure::of(song, &roles, &key);
        let distances = distances_between(song, &roles, &key, &sections);
        SongMeasure {
            feel: Feel::of(song),
            key,
            roles,
            sections,
            hook,
            distances,
        }
    }

    /// The first verse against the first chorus, when the song has both.
    pub(crate) fn contrast(&self, song: &HeardSong) -> Option<Contrast> {
        let verse = self.first_of_kind(song, SectionKind::VERSE)?;
        let chorus = self.first_of_kind(song, SectionKind::CHORUS)?;
        let (verse_low, verse_high) = verse.span(song)?;
        let (chorus_low, chorus_high) = chorus.span(song)?;
        let length_ratio = self.chord_length(song, chorus)? / self.chord_length(song, verse)?;
        Some(Contrast {
            more_players: chorus.players > verse.players,
            wider_span: (chorus_high - chorus_low) - (verse_high - verse_low) >= WIDER_BY,
            chord_lengths_change: length_ratio >= LENGTH_CHANGE
                || length_ratio <= 1.0 / LENGTH_CHANGE,
            busier: chorus.starts_a_bar > verse.starts_a_bar,
        })
    }

    fn first_of_kind(&self, song: &HeardSong, kind: &str) -> Option<&SectionMeasure> {
        let place = song
            .sections
            .iter()
            .position(|section| section.is_kind(kind))?;
        self.sections.get(place)
    }

    /// The mean length in beats of the accompanists' notes in a section.
    fn chord_length(&self, song: &HeardSong, section: &SectionMeasure) -> Option<f64> {
        let lengths: Vec<f64> = section
            .parts
            .iter()
            .filter(|(place, _)| self.roles.is_accompanist(*place, &song.parts[*place]))
            .map(|(_, measure)| measure.beats_long)
            .collect();
        if lengths.is_empty() {
            return None;
        }
        Some(lengths.iter().sum::<f64>() / lengths.len() as f64)
    }
}
