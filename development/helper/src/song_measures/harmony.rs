// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The measures of a song's chords and of the tune's notes over them.

use std::collections::{BTreeMap, BTreeSet};

use llamatron_music_theory::tune::TuneNote;
use llamatron_song_writing::chart::SectionKind;

use super::heard::{
    share_where, HeardSection, HeardSong, StyleSongs, TrackRole, BEAT_TICKS, OCTAVE, STRONG_BARS,
};
use super::hook::even_number;
use super::measure::NumberFormat::{Amount, InAHundred};
use super::measure::{Goal, Measure, MeasureGroup};

/// The notes of a chord with a seventh: four at least.
const NOTES_WITH_A_SEVENTH: usize = 4;
/// The bars a loop of chords is compared over.
const LOOP_BARS: usize = 4;
/// The most steps by which a note that leans on a chord moves on to a note of it.
const LEANS_BY: i64 = 1;

pub(super) static HARMONY: MeasureGroup = MeasureGroup {
    heading: "The chords",
    measures: &[
        Measure::of_each_song(
            "Chords with a seventh or more",
            "The chords on the CHORDS track that have four different notes or more.",
            (InAHundred, Goal::Unset),
            chords_with_a_seventh,
        ),
        Measure::of_each_song(
            "Home on strong bars",
            "The home chords that fall on the first or third bar of each four.",
            (InAHundred, Goal::Unset),
            home_on_strong_bars,
        ),
        Measure::of_all_songs(
            "Verse loops in even use",
            "How many verse loops of four chords would give the same variety if each were used as often as the others.",
            (Amount, Goal::AtLeast(6.0)),
            verse_loops,
        ),
        Measure::of_each_song(
            "Long notes of the tune on their chord",
            "The tune's notes of a beat or longer that are notes of the chord they start over.",
            (InAHundred, Goal::Unset),
            |song| {
                let long: Vec<bool> = song
                    .sections
                    .iter()
                    .flat_map(|section| {
                        let long = section.tune.iter().filter(|note| note.length >= BEAT_TICKS);
                        long.map(|note| section.is_on_its_chord(note))
                    })
                    .collect();
                share_where(&long, |is_on| *is_on)
            },
        ),
    ],
};

fn chords_with_a_seventh(song: &HeardSong) -> Option<f64> {
    let guides = song
        .sections
        .iter()
        .filter_map(|section| section.clip_of(TrackRole::Guide));
    let chords: Vec<_> = guides.flat_map(|clip| clip.strikes()).collect();
    share_where(&chords, |(_, struck)| {
        let notes: BTreeSet<i64> = struck
            .iter()
            .map(|note| note.pitch.rem_euclid(OCTAVE))
            .collect();
        notes.len() >= NOTES_WITH_A_SEVENTH
    })
}

fn home_on_strong_bars(song: &HeardSong) -> Option<f64> {
    let homes: Vec<usize> = song
        .sections
        .iter()
        .flat_map(|section| (0..section.chords.len()).filter(|bar| section.chords[*bar].is_home()))
        .collect();
    share_where(&homes, |bar| bar % STRONG_BARS == 0)
}

fn verse_loops(style: &StyleSongs) -> Option<f64> {
    let mut counts = BTreeMap::new();
    for song in &style.songs {
        if let Some(verse) = song.sections_of(SectionKind::Verse).first() {
            let chords: Vec<_> = verse
                .chords
                .iter()
                .take(LOOP_BARS)
                .map(|chord| (chord.degree(), chord.chord_scale()))
                .collect();
            *counts.entry(chords).or_insert(0usize) += 1;
        }
    }
    even_number(counts.into_values())
}

/// Whether a section has a long note off its chord that does not move on by step to a note of the chord.
pub(super) fn has_an_unresolved_note(section: &HeardSection) -> bool {
    let is_off = |note: &TuneNote| {
        note.length >= BEAT_TICKS
            && note.start.is_multiple_of(BEAT_TICKS * 2)
            && !section.is_on_its_chord(note)
    };
    section
        .tune
        .iter()
        .enumerate()
        .filter(|(_, note)| is_off(note))
        .any(|(place, note)| {
            let next = section.tune.get(place + 1);
            next.is_none_or(|next| {
                (next.step - note.step).abs() > LEANS_BY || !section.is_on_its_chord(next)
            })
        })
}
