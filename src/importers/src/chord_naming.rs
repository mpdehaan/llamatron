// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Naming the chord some pitches sound, the readings tried in the order a
//! player names a chord, plainest first: a chord in root position or an inversion; that with one change, notes doubled an
//! octave away, chord tones left out of a four-note chord, or one tension added; that with two of those; and a slash chord.
//! Where two readings fit at one rank, a root in the key wins, then the chord of the step before.

use std::collections::HashMap;
use std::sync::OnceLock;

use llamatron_model::file::constants::file_format;
use llamatron_model::file::constants::file_format::{
    DOUBLINGS, INTERVAL_CHORDS, OMISSIONS, OMITTED_ROLES, TENSIONS,
};
use llamatron_model::fundamentals::role_of;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::utils::pairs::lookup;

const SLASH_GAP: i64 = 7;
/// The fewest notes a chord has; the notes of a triad, the one shape an omission is read from; the most inversions a
/// chord is read in, its third; and the notes a slash chord with its bass doubled an octave down has more than.
const FEWEST_NOTES: usize = 2;
const TRIAD: usize = 3;
const MOST_INVERSIONS: usize = 3;
const DOUBLED_BASS_OVER: usize = 3;
/// The notes under a slash chord's upper chord where its bass is doubled: the bass and its octave.
const DOUBLED_BASS: usize = 2;

fn omission_rank(omission: Option<&str>, with_tension: bool) -> i64 {
    let order: &[&str] = if with_tension {
        &[
            file_format::Omission::NO_ROOT_FIFTH,
            file_format::Omission::NO_ROOT,
            file_format::Omission::NO_FIFTH,
            file_format::Omission::NO_THIRD,
            file_format::Omission::NO_THIRD_FIFTH,
        ]
    } else {
        OMISSIONS
    };
    omission
        .and_then(|omission| order.iter().position(|found| *found == omission))
        .map(|place| place as i64 + 1)
        .unwrap_or(0)
}

fn tension_rank(tension: Option<&str>) -> i64 {
    let order = ["13", "9", "b9", "#11", "11", "#9", "b13"];
    tension
        .and_then(|tension| order.iter().position(|found| *found == tension))
        .map(|place| place as i64 + 1)
        .unwrap_or(0)
}

fn omitted_symbol_rank(symbol: &str) -> i64 {
    let order = [
        "dom7", "m7", "M7", "m7b5", "dim7", "7sus4", "mM7", "aug7", "augM7", "add9", "madd9", "M6",
        "m6",
    ];
    order.iter().position(|found| *found == symbol).map(|place| place as i64 + 1).unwrap_or(0)
}

/// A chord named: its symbol, None for a note doubled alone, its inversion, the MIDI number its degree is written from, its
/// Double and Omit, its Bass with whether the Bass Octave plays, and its one tension.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NamedChord {
    pub(crate) symbol: Option<&'static str>,
    pub(crate) inversion: i64,
    pub(crate) root: i64,
    pub(crate) doubling: Option<&'static str>,
    pub(crate) omission: Option<&'static str>,
    pub(crate) bass: Option<i64>,
    pub(crate) bass_octave: bool,
    pub(crate) tension: Option<&'static str>,
}

impl NamedChord {
    fn same_chord(&self, other: Option<&NamedChord>) -> bool {
        other.is_some_and(|other| {
            self.symbol == other.symbol
                && self.root.rem_euclid(HALF_STEPS_PER_OCTAVE)
                    == other.root.rem_euclid(HALF_STEPS_PER_OCTAVE)
        })
    }
}

/// What a chord is heard against: the key's pitch classes, or None where it isn't known, and the reading of the step before.
#[derive(Clone, Debug, Default)]
pub(crate) struct ChordNamingContext {
    pub(crate) in_key: Option<Vec<i64>>,
    pub(crate) before: Option<NamedChord>,
}

impl ChordNamingContext {
    fn ranked(&self, readings: Vec<NamedChord>) -> NamedChord {
        let mut readings = readings;
        readings.sort_by_key(|named| {
            (!self.has_root_in_key(named), !named.same_chord(self.before.as_ref()))
        });
        readings.remove(0)
    }

    fn has_root_in_key(&self, named: &NamedChord) -> bool {
        self.in_key
            .as_ref()
            .is_none_or(|key| key.contains(&named.root.rem_euclid(HALF_STEPS_PER_OCTAVE)))
    }

    pub(crate) fn after(&self, named: &NamedChord) -> ChordNamingContext {
        ChordNamingContext { in_key: self.in_key.clone(), before: Some(named.clone()) }
    }
}

#[derive(Clone, Copy, Debug)]
struct ChordReading {
    symbol: &'static str,
    omission: Option<&'static str>,
    tension: Option<&'static str>,
    inversion: i64,
    root: i64,
}

impl ChordReading {
    fn kind_rank(&self) -> (i64, i64) {
        (omission_rank(self.omission, self.tension.is_some()), tension_rank(self.tension))
    }

    fn rank(&self) -> (i64, i64, i64, i64) {
        let (omitted, tensioned) = self.kind_rank();
        if self.omission.is_some() {
            return (omitted, tensioned, omitted_symbol_rank(self.symbol), self.inversion);
        }
        (omitted, tensioned, self.inversion, 0)
    }
}

/// The notes a chord sounds as the Realizer voices it, its tension added and the tones it leaves out gone, or None.
fn sounding(shape: &[i64], omission: Option<&str>, tension: Option<&str>) -> Option<Vec<i64>> {
    let mut notes = vec![0];
    notes.extend(shape);
    let tension_steps = tension.and_then(|tension| lookup(TENSIONS, &tension)).copied();
    if tension_steps.is_some_and(|steps| notes.contains(&steps)) {
        return None;
    }
    if let Some(omission) = omission {
        let roles = lookup(OMITTED_ROLES, &omission).copied().unwrap_or(&[]);
        notes.retain(|note| role_of(*note).is_none_or(|role| !roles.contains(&role)));
    }
    if let Some(steps) = tension_steps {
        notes.push(steps);
    }
    if notes.len() < FEWEST_NOTES {
        return None;
    }
    notes.sort();
    Some(notes)
}

fn inverted(notes: &[i64], inversion: usize) -> Option<Vec<i64>> {
    if inversion > notes.len() - 1 {
        return None;
    }
    let mut voiced: Vec<i64> = notes[inversion..].to_vec();
    voiced.extend(notes[..inversion].iter().map(|note| note + HALF_STEPS_PER_OCTAVE));
    voiced.sort();
    Some(voiced)
}

/// Every shape a chord can sound, by its notes' half steps above its lowest, with each reading, in the order they were made.
fn voicings() -> &'static HashMap<Vec<i64>, Vec<ChordReading>> {
    static TABLE: OnceLock<HashMap<Vec<i64>, Vec<ChordReading>>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table: HashMap<Vec<i64>, Vec<ChordReading>> = HashMap::new();
        for omission in
            std::iter::once(None).chain(OMISSIONS.iter().map(|omission| Some(*omission)))
        {
            for tension in std::iter::once(None).chain(TENSIONS.iter().map(|(name, _)| Some(*name)))
            {
                for (symbol, shape) in crate_fixed_chords() {
                    let chord = ChordReading { symbol, omission, tension, inversion: 0, root: 0 };
                    add_inversions(&mut table, shape, chord);
                }
            }
        }
        table
    })
}

/// Add every inversion of a chord, from its shape with its omission and tension, to the table of shapes, where the
/// chord can take them: an omission only on a triad, and a tension never on an interval.
fn add_inversions(
    table: &mut HashMap<Vec<i64>, Vec<ChordReading>>,
    shape: &[i64],
    chord: ChordReading,
) {
    if chord.omission.is_some() && shape.len() != TRIAD {
        return;
    }
    if chord.tension.is_some() && INTERVAL_CHORDS.contains(&chord.symbol) {
        return;
    }
    let Some(notes) = sounding(shape, chord.omission, chord.tension) else {
        return;
    };
    for inversion in 0..=MOST_INVERSIONS {
        let Some(voiced) = inverted(&notes, inversion) else {
            continue;
        };
        let lowest = voiced[0];
        let key: Vec<i64> = voiced.iter().map(|note| note - lowest).collect();
        table.entry(key).or_default().push(ChordReading {
            inversion: inversion as i64,
            root: -lowest,
            ..chord
        });
    }
}

fn crate_fixed_chords() -> &'static [(&'static str, &'static [i64])] {
    llamatron_model::fundamentals::fixed_chords::FIXED_CHORDS
}

/// The changes a reading of a chord makes to its plain form: a note left out, a tension added, both or neither.
#[derive(Clone, Copy)]
struct ChordAlterations {
    omitted: bool,
    tensioned: bool,
}

impl ChordAlterations {
    const NONE: ChordAlterations = ChordAlterations { omitted: false, tensioned: false };
    const AN_OMISSION: ChordAlterations = ChordAlterations { omitted: true, tensioned: false };
    const A_TENSION: ChordAlterations = ChordAlterations { omitted: false, tensioned: true };
    const BOTH: ChordAlterations = ChordAlterations { omitted: true, tensioned: true };
}

fn voiced_chord(
    pitches: &[i64],
    hearing: &ChordNamingContext,
    changes: ChordAlterations,
) -> Option<NamedChord> {
    let ChordAlterations { omitted, tensioned } = changes;
    let mut unique = pitches.to_vec();
    unique.dedup();
    if pitches.len() < FEWEST_NOTES || unique.len() != pitches.len() {
        return None;
    }
    let lowest = pitches[0];
    let key: Vec<i64> = pitches.iter().map(|pitch| pitch - lowest).collect();
    let mut readings: Vec<ChordReading> = voicings()
        .get(&key)
        .map(|found| {
            found
                .iter()
                .filter(|reading| {
                    reading.omission.is_some() == omitted && reading.tension.is_some() == tensioned
                })
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    if readings.is_empty() {
        return None;
    }
    let soonest = readings.iter().map(ChordReading::kind_rank).min()?;
    readings.sort_by_key(ChordReading::rank);
    let named: Vec<NamedChord> = readings
        .iter()
        .filter(|reading| reading.kind_rank() == soonest)
        .map(|reading| NamedChord {
            symbol: Some(reading.symbol),
            inversion: reading.inversion,
            root: lowest + reading.root,
            doubling: None,
            omission: reading.omission,
            bass: None,
            bass_octave: false,
            tension: reading.tension,
        })
        .collect();
    Some(hearing.ranked(named))
}

fn doubled_notes(doubling: &str) -> (isize, Option<isize>, i64) {
    match doubling {
        file_format::DoublingWords::LOW_UP => (0, Some(1), 1),
        file_format::DoublingWords::ALL_UP => (0, None, 1),
        file_format::DoublingWords::ALL_DOWN => (0, None, -1),
        _ => (-1, None, -1),
    }
}

fn sliced(pitches: &[i64], first: isize, last: Option<isize>) -> Vec<i64> {
    let count = pitches.len() as isize;
    let place =
        |index: isize| (if index < 0 { (count + index).max(0) } else { index.min(count) }) as usize;
    let (start, end) = (place(first), last.map(place).unwrap_or(pitches.len()));
    if start < end {
        pitches[start..end].to_vec()
    } else {
        Vec::new()
    }
}

fn undoubled_pitches(pitches: &[i64], doubling: &str) -> Option<Vec<i64>> {
    let (first, last, octaves) = doubled_notes(doubling);
    let half_steps = octaves * HALF_STEPS_PER_OCTAVE;
    if last.is_some() || first != 0 {
        let copied = sliced(pitches, first, last).first()? + half_steps;
        if !pitches.contains(&copied) {
            return None;
        }
        return Some(pitches.iter().copied().filter(|pitch| *pitch != copied).collect());
    }
    let mut ordered = pitches.to_vec();
    ordered.sort();
    if half_steps < 0 {
        ordered.reverse();
    }
    let mut kept = Vec::new();
    let mut covered = Vec::new();
    for pitch in ordered {
        if !covered.contains(&pitch) {
            kept.push(pitch);
            covered.push(pitch + half_steps);
        }
    }
    kept.sort();
    Some(kept)
}

fn doubled_pitches(pitches: &[i64], doubling: &str) -> Vec<i64> {
    let (first, last, octaves) = doubled_notes(doubling);
    let mut all = pitches.to_vec();
    all.extend(
        sliced(pitches, first, last).iter().map(|pitch| pitch + octaves * HALF_STEPS_PER_OCTAVE),
    );
    all.sort();
    all.dedup();
    all
}

fn doubled_chord(
    pitches: &[i64],
    hearing: &ChordNamingContext,
    changes: ChordAlterations,
) -> Option<NamedChord> {
    let ChordAlterations { omitted, tensioned } = changes;
    for doubling in DOUBLINGS.iter().copied() {
        let Some(undoubled) = undoubled_pitches(pitches, doubling) else {
            continue;
        };
        if doubled_pitches(&undoubled, doubling) != pitches {
            continue;
        }
        if undoubled.len() == 1 && !omitted && !tensioned {
            return Some(NamedChord {
                symbol: None,
                inversion: 0,
                root: undoubled[0],
                doubling: Some(doubling),
                omission: None,
                bass: None,
                bass_octave: false,
                tension: None,
            });
        }
        if let Some(named) = voiced_chord(&undoubled, hearing, changes) {
            return Some(NamedChord { doubling: Some(doubling), ..named });
        }
    }
    None
}

fn plain_chord(pitches: &[i64], hearing: &ChordNamingContext) -> Option<NamedChord> {
    voiced_chord(pitches, hearing, ChordAlterations::NONE)
}

fn chord_with_one_change(pitches: &[i64], hearing: &ChordNamingContext) -> Option<NamedChord> {
    doubled_chord(pitches, hearing, ChordAlterations::NONE)
        .or_else(|| voiced_chord(pitches, hearing, ChordAlterations::AN_OMISSION))
        .or_else(|| voiced_chord(pitches, hearing, ChordAlterations::A_TENSION))
}

fn chord_with_two_changes(pitches: &[i64], hearing: &ChordNamingContext) -> Option<NamedChord> {
    doubled_chord(pitches, hearing, ChordAlterations::AN_OMISSION)
        .or_else(|| doubled_chord(pitches, hearing, ChordAlterations::A_TENSION))
        .or_else(|| voiced_chord(pitches, hearing, ChordAlterations::BOTH))
}

fn slash_chord(pitches: &[i64], hearing: &ChordNamingContext) -> Option<NamedChord> {
    let bass_octave =
        pitches.len() > DOUBLED_BASS_OVER && pitches[1] - pitches[0] == HALF_STEPS_PER_OCTAVE;
    let under = if bass_octave { DOUBLED_BASS } else { 1 };
    let (bass, rest) = (pitches[under - 1], &pitches[under..]);
    if rest.len() < FEWEST_NOTES
        || rest[0] - bass < SLASH_GAP
        || rest[0] - bass >= HALF_STEPS_PER_OCTAVE
    {
        return None;
    }
    for reading in [plain_chord, chord_with_one_change] {
        if let Some(named) = reading(rest, hearing) {
            if named.root.rem_euclid(HALF_STEPS_PER_OCTAVE)
                != bass.rem_euclid(HALF_STEPS_PER_OCTAVE)
            {
                return Some(NamedChord { bass: Some(bass), bass_octave, ..named });
            }
        }
    }
    None
}

/// The chord some pitches, lowest first, sound, or None for none a pattern's step can play.
pub(crate) fn chord_named(pitches: &[i64], hearing: &ChordNamingContext) -> Option<NamedChord> {
    for reading in [plain_chord, chord_with_one_change, chord_with_two_changes, slash_chord] {
        if let Some(named) = reading(pitches, hearing) {
            return Some(named);
        }
    }
    None
}
