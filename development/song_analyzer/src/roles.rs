// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which part of a song is the tune and which the bass (WIZ-60.35). The set says where it can: the tune is the track
//! a Musician's Tune from names, the bass a track with a General MIDI bass sound. Elsewhere each is guessed from how
//! the parts sound, and marked as guessed: the bass the lowest part with a low middle note, the tune the part that is
//! not mostly chords with the most different pitches and lengths, earlier tracks a little favored.

use std::collections::BTreeSet;

use llamatron_importers::reading::{MidiPart, PartNote};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;
use llamatron_names::generator_names::{MUSICIAN, MUSICIANS, TUNE_FROM};

use crate::heard::Section;
use crate::names::{
    BASS_CEILING, FIRST_BASS_SOUND, LAST_BASS_SOUND, LATER_TRACK_COST, LINE_AT_ONCE,
};

/// A part found to play a role: its place in the song's parts, and whether it was guessed.
#[derive(Clone, Copy)]
pub(crate) struct Role {
    pub(crate) place: usize,
    pub(crate) guessed: bool,
}

/// The places in a song's parts of the tune and the bass, where it has them.
pub(crate) struct Roles {
    pub(crate) tune: Option<Role>,
    pub(crate) bass: Option<Role>,
}

impl Roles {
    pub(crate) fn of(parts: &[MidiPart], declared_tune: Option<&str>) -> Roles {
        let bass = sounding_bass(parts).or_else(|| guessed_bass(parts));
        let bass_place = bass.map(|role| role.place);
        let tune = declared_tune
            .and_then(|track| parts.iter().position(|part| part.name == track))
            .map(|place| Role {
                place,
                guessed: false,
            })
            .or_else(|| guessed_tune(parts, bass_place));
        Roles { tune, bass }
    }

    pub(crate) fn tune_place(&self) -> Option<usize> {
        self.tune.map(|role| role.place)
    }

    pub(crate) fn bass_place(&self) -> Option<usize> {
        self.bass.map(|role| role.place)
    }

    /// The tune's notes in a section, none where the song has no tune.
    pub(crate) fn tune_notes(&self, parts: &[MidiPart], section: &Section) -> Vec<PartNote> {
        self.tune_place()
            .map(|place| section.notes_of(&parts[place]))
            .unwrap_or_default()
    }

    /// The bass's notes in a section, none where the song has no bass.
    pub(crate) fn bass_notes(&self, parts: &[MidiPart], section: &Section) -> Vec<PartNote> {
        self.bass_place()
            .map(|place| section.notes_of(&parts[place]))
            .unwrap_or_default()
    }

    /// Whether a part accompanies: neither the tune, the bass nor a drum.
    pub(crate) fn is_accompanist(&self, place: usize, part: &MidiPart) -> bool {
        Some(place) != self.tune_place() && Some(place) != self.bass_place() && !part.is_drums()
    }
}

/// The track a Musician of the song's clips names as its tune, where one does.
pub(crate) fn declared_tune(set: &Setlist, song: &Song) -> Option<String> {
    chain_names_of(song)
        .iter()
        .filter_map(|chain| set.chain(chain))
        .flat_map(|chain| chain.steps())
        .find_map(|(kind, name)| tune_named_by(set, kind, name))
}

/// The chains every clip of the song plays through.
fn chain_names_of(song: &Song) -> Vec<String> {
    song.scenes()
        .iter()
        .flat_map(|scene| scene.clip_slots())
        .flat_map(|(_, slot)| slot.chain_names())
        .collect()
}

fn tune_named_by(set: &Setlist, kind: &str, name: &str) -> Option<String> {
    if kind != MUSICIAN {
        return None;
    }
    set.generator(MUSICIANS, name)?
        .stored_value(TUNE_FROM)
        .and_then(|value| value.as_text())
}

fn sounding_bass(parts: &[MidiPart]) -> Option<Role> {
    parts
        .iter()
        .position(|part| {
            part.program
                .is_some_and(|sound| (FIRST_BASS_SOUND..=LAST_BASS_SOUND).contains(&sound))
        })
        .map(|place| Role {
            place,
            guessed: false,
        })
}

fn guessed_bass(parts: &[MidiPart]) -> Option<Role> {
    parts
        .iter()
        .enumerate()
        .filter(|(_, part)| !part.is_drums() && middle_pitch(&part.notes) <= BASS_CEILING)
        .min_by_key(|(_, part)| middle_pitch(&part.notes))
        .map(|(place, _)| Role {
            place,
            guessed: true,
        })
}

fn guessed_tune(parts: &[MidiPart], bass: Option<usize>) -> Option<Role> {
    lines_of(parts, bass)
        .into_iter()
        .max_by(|(one_place, one), (other_place, other)| {
            variety(&one.notes, *one_place).total_cmp(&variety(&other.notes, *other_place))
        })
        .map(|(place, _)| Role {
            place,
            guessed: true,
        })
}

/// The parts, by their places, that play lines rather than chords, leaving out the bass and the drums.
fn lines_of(parts: &[MidiPart], bass: Option<usize>) -> Vec<(usize, &MidiPart)> {
    parts
        .iter()
        .enumerate()
        .filter(|(place, part)| Some(*place) != bass && !part.is_drums())
        .filter(|(_, part)| mean_at_once(&part.notes) <= LINE_AT_ONCE)
        .collect()
}

/// How varied a part is, its different pitches and different lengths, less a little for each place later it stands.
fn variety(notes: &[PartNote], place: usize) -> f64 {
    let pitches: BTreeSet<i64> = notes.iter().map(|note| note.pitch).collect();
    let lengths: BTreeSet<_> = notes.iter().map(|note| note.end - note.start).collect();
    (pitches.len() + lengths.len()) as f64 - place as f64 * LATER_TRACK_COST
}

/// The middle pitch of some notes, the lower of the two middle ones when their count is even.
pub(crate) fn middle_pitch(notes: &[PartNote]) -> i64 {
    let mut pitches: Vec<i64> = notes.iter().map(|note| note.pitch).collect();
    pitches.sort_unstable();
    pitches
        .get(pitches.len().saturating_sub(1) / 2)
        .copied()
        .unwrap_or(0)
}

/// How many notes sound at each note's start, on average.
fn mean_at_once(notes: &[PartNote]) -> f64 {
    if notes.is_empty() {
        return 0.0;
    }
    let together: usize = notes.iter().map(|note| sounding_at(notes, note)).sum();
    together as f64 / notes.len() as f64
}

/// How many of the notes sound at a note's start, the note itself included.
pub(crate) fn sounding_at(notes: &[PartNote], note: &PartNote) -> usize {
    notes
        .iter()
        .filter(|other| other.start <= note.start && note.start < other.end)
        .count()
}

pub(crate) fn overlaps(one: &PartNote, other: &PartNote) -> bool {
    one.start < other.end && other.start < one.end
}
