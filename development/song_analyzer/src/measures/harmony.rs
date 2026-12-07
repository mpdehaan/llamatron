// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The chords a section is heard to play (WIZ-60.3): the accompaniment read a quarter into each beat, how often the
//! chord changes, and how many of the chords heard carry a seventh.

use std::collections::BTreeSet;

use llamatron_importers::chord_naming::{chord_named, Hearing, NamedChord};
use llamatron_importers::keys::MusicalKey;
use llamatron_importers::reading::{MidiPart, PartNote};
use llamatron_math::rational::Rational;
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;

use crate::heard::{HeardSong, Section};
use crate::measures::band::accompaniment_of;
use crate::measures::part::share;
use crate::names::{CHORD_NOTES, MAJOR_SEVENTH, MINOR_SEVENTH};
use crate::roles::Roles;

/// How far into each beat the chord is read, as a share of the beat: a quarter, so that a chord struck a little late
/// by the Timing generator is heard on its beat.
const READ_INTO_BEAT: i128 = 4;

/// The chords heard in one section.
pub(crate) struct HarmonyMeasure {
    pub(crate) changes_a_bar: f64,
    pub(crate) seventh_share: f64,
    /// The root of the chord heard on each bar's first beat, as a pitch class, where one is heard.
    pub(crate) bar_roots: Vec<Option<i64>>,
}

impl HarmonyMeasure {
    pub(crate) fn of(
        song: &HeardSong,
        roles: &Roles,
        section: &Section,
        key: &MusicalKey,
    ) -> HarmonyMeasure {
        let beats = heard_beats(song, roles, section, key);
        let chords: Vec<&HeardBeat> = beats.iter().filter(|beat| beat.chord.is_some()).collect();
        let sevenths = chords.iter().filter(|beat| beat.has_seventh()).count();
        let changes = chords.iter().filter(|beat| beat.is_change()).count();
        HarmonyMeasure {
            changes_a_bar: changes as f64 / song.bars_in(section),
            seventh_share: share(sevenths, chords.len()),
            bar_roots: beats
                .iter()
                .filter(|beat| beat.starts_bar)
                .map(HeardBeat::root)
                .collect(),
        }
    }
}

/// What is heard on one beat: the pitches sounding, the chord they make where they make one, the chord heard last
/// before it, and whether the beat starts a bar.
struct HeardBeat {
    pitches: Vec<i64>,
    chord: Option<NamedChord>,
    before: Option<NamedChord>,
    starts_bar: bool,
}

impl HeardBeat {
    fn has_seventh(&self) -> bool {
        self.chord
            .as_ref()
            .is_some_and(|chord| has_seventh(&self.pitches, chord.root))
    }

    fn is_change(&self) -> bool {
        self.chord
            .as_ref()
            .is_some_and(|chord| is_change(self.before.as_ref(), chord))
    }

    /// The chord's root as a pitch class, or none.
    fn root(&self) -> Option<i64> {
        self.chord
            .as_ref()
            .map(|chord| chord.root.rem_euclid(HALF_STEPS_PER_OCTAVE))
    }
}

/// Every beat of a section as heard, each read a quarter into the beat.
fn heard_beats(
    song: &HeardSong,
    roles: &Roles,
    section: &Section,
    key: &MusicalKey,
) -> Vec<HeardBeat> {
    let notes = chord_notes(&song.parts, roles, section);
    let mut hearing = Hearing {
        in_key: Some(key.places()),
        before: None,
    };
    let reading_late = song.beat / Rational::whole(READ_INTO_BEAT);
    let mut beats = Vec::new();
    for time in beats_of(section, song.beat) {
        let pitches = sounding_at(&notes, time + reading_late);
        let chord = heard_chord(&pitches, &hearing);
        let before = hearing.before.clone();
        hearing.before = chord.clone().or(hearing.before);
        beats.push(HeardBeat {
            pitches,
            chord,
            before,
            starts_bar: song.starts_bar(time),
        });
    }
    beats
}

/// The notes the chords are read from: the accompaniment's, or the bass's too when no accompanist plays, since a
/// bass's passing notes would otherwise be read as part of the chord.
fn chord_notes(parts: &[MidiPart], roles: &Roles, section: &Section) -> Vec<PartNote> {
    let mut notes = accompaniment_of(parts, roles, section);
    if notes.is_empty() {
        notes.extend(roles.bass_notes(parts, section));
    }
    notes
}

fn beats_of(section: &Section, beat: Rational) -> Vec<Rational> {
    let count = (section.length() / beat).floor().max(0);
    (0..count)
        .map(|place| section.start + beat * Rational::whole(place))
        .collect()
}

fn sounding_at(notes: &[PartNote], time: Rational) -> Vec<i64> {
    notes
        .iter()
        .filter(|note| note.start <= time && time < note.end)
        .map(|note| note.pitch)
        .collect()
}

/// The chord some pitches are heard as, when they hold enough pitch classes to be one.
fn heard_chord(pitches: &[i64], hearing: &Hearing) -> Option<NamedChord> {
    let classes: BTreeSet<i64> = pitches
        .iter()
        .map(|pitch| pitch.rem_euclid(HALF_STEPS_PER_OCTAVE))
        .collect();
    if classes.len() < CHORD_NOTES {
        return None;
    }
    let lowest_first: Vec<i64> = pitches
        .iter()
        .copied()
        .collect::<BTreeSet<i64>>()
        .into_iter()
        .collect();
    chord_named(&lowest_first, hearing)
}

fn has_seventh(pitches: &[i64], root: i64) -> bool {
    pitches.iter().any(|pitch| is_seventh_above(*pitch, root))
}

fn is_seventh_above(pitch: i64, root: i64) -> bool {
    let above = (pitch - root).rem_euclid(HALF_STEPS_PER_OCTAVE);
    above == MINOR_SEVENTH || above == MAJOR_SEVENTH
}

fn is_change(before: Option<&NamedChord>, chord: &NamedChord) -> bool {
    before.is_none_or(|earlier| !is_same_chord(earlier, chord))
}

fn is_same_chord(one: &NamedChord, other: &NamedChord) -> bool {
    one.root.rem_euclid(HALF_STEPS_PER_OCTAVE) == other.root.rem_euclid(HALF_STEPS_PER_OCTAVE)
        && one.symbol == other.symbol
}
