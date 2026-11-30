// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A part's notes split into voices, since a pattern's step holds one note or one chord and
//! a step's note lasts until it ends, so that nothing is ever cut or left out: drums by sound; a part playing both hands into
//! its treble and its bass; notes together in a chord's shape one chord; and whatever still overlaps into voices by rank at
//! each moment, so that a melody keeps to its voice as long as it can.

use std::collections::BTreeMap;

use llamatron_math::Rational;
use llamatron_model::schema::tables::limits::CC_LANES;
use llamatron_model::schema::tables::limits::MAX_GATE;
use llamatron_names::fill;
use llamatron_names::midi::MIDDLE_C;
use llamatron_strings::named;
use llamatron_strings::texts::importing;

use crate::chord_naming::{chord_named, Hearing};
use crate::reading::{HeardControl, MidiPart, PartNote};

/// The first and last letters that tell a part's unnamed voices apart.
const FIRST_LETTER: char = 'a';
const LAST_LETTER: char = 'z';

const HAND_REACH: i64 = 16;
const HAND_SHARE: f64 = 0.1;
const MONOPHONIC_SOUNDS: [(i64, i64); 4] = [(33, 45), (53, 56), (57, 62), (65, 89)];
const CC_PRIORITY: [i64; 3] = [1, 7, 64];
const FIRST_CHANNEL_MODE: i64 = 120;
/// An overlap is a slur under half the earlier note; the note after the next, two on; and the CC lanes a pattern has.
const LEGATO_SHARE: i128 = 2;
const NEXT_BUT_ONE: usize = 2;

/// One thing a voice plays: when it starts and ends, its pitches lowest first, its velocity, and as a chord its symbol, its
/// inversion and its root, with its Double, Omit, Bass and Tension; whether it glides into the next, and whether it rings on
/// under what follows.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Played {
    pub start: Rational,
    pub end: Rational,
    pub pitches: Vec<i64>,
    pub velocity: i64,
    pub chord: Option<&'static str>,
    pub inversion: i64,
    pub root: Option<i64>,
    pub glide: bool,
    pub doubling: Option<&'static str>,
    pub omission: Option<&'static str>,
    pub bass: Option<i64>,
    pub bass_octave: bool,
    pub tension: Option<&'static str>,
    pub rings: bool,
}

impl Played {
    fn single(note: &PartNote) -> Played {
        Played {
            start: note.start,
            end: note.end,
            pitches: vec![note.pitch],
            velocity: note.velocity,
            chord: None,
            inversion: 0,
            root: None,
            glide: false,
            doubling: None,
            omission: None,
            bass: None,
            bass_octave: false,
            tension: None,
            rings: false,
        }
    }

    /// The pitch its step's degree is written from: a chord's root, else its note.
    pub fn written_pitch(&self) -> i64 {
        self.root.unwrap_or(self.pitches[0])
    }
}

#[derive(Clone, Debug)]
pub struct Voice {
    pub name: String,
    pub drum: bool,
    pub played: Vec<Played>,
    pub lanes: Vec<i64>,
    pub controls: Vec<HeardControl>,
    pub sound: Option<i64>,
}

impl Voice {
    /// What the voice plays that is still sounding at a time, started before it.
    pub fn carried_into(&self, time: Rational) -> Option<&Played> {
        let place = self.played.partition_point(|played| played.start < time);
        (place > 0 && self.played[place - 1].end > time).then(|| &self.played[place - 1])
    }

    /// What the voice plays that starts from begin to before end.
    pub fn played_between(&self, begin: Rational, end: Rational) -> &[Played] {
        let first = self.played.partition_point(|played| played.start < begin);
        let last = self.played.partition_point(|played| played.start < end);
        &self.played[first..last.max(first)]
    }
}

/// A part's voices; with controls, the first voice takes the part's CC messages of the numbers the import brings in.
pub fn voices_of(
    part: &MidiPart,
    chords: bool,
    controls: bool,
    in_key: Option<&[i64]>,
) -> Vec<Voice> {
    let mut voices = if part.is_drums() {
        drum_voices(part)
    } else {
        let mut voices = Vec::new();
        for hand in hands(part) {
            let units = if chords {
                chord_units(&hand.notes, in_key.map(<[i64]>::to_vec))
            } else {
                hand.notes.iter().map(Played::single).collect()
            };
            let monophonic = plays_one_note_at_a_time(part);
            let units = legato_line(units, monophonic);
            let ringing_on = if monophonic {
                RingingOn::NotAllowed
            } else {
                RingingOn::Allowed
            };
            let lines = lines_of(&units, hand.ranked, ringing_on);
            voices.extend(named_voices(&hand.name, false, lines));
        }
        let sound = part.program.map(|program| program + 1).unwrap_or(1);
        for voice in &mut voices {
            voice.sound = Some(sound);
        }
        voices
    };
    let lanes = if controls {
        control_lanes(part)
    } else {
        Vec::new()
    };
    if !lanes.is_empty() {
        voices[0].controls = part
            .controls
            .iter()
            .filter(|control| lanes.contains(&control.number))
            .copied()
            .collect();
        voices[0].lanes = lanes;
    }
    voices
}

fn plays_one_note_at_a_time(part: &MidiPart) -> bool {
    part.program.is_some_and(|program| {
        MONOPHONIC_SOUNDS
            .iter()
            .any(|(low, high)| (*low..*high).contains(&(program + 1)))
    })
}

fn is_legato(earlier: &Played, later: &Played) -> bool {
    earlier.start < later.start
        && later.start < earlier.end
        && earlier.end - later.start
            < Rational::new(1, LEGATO_SHARE) * (earlier.end - earlier.start)
}

/// A line slurred where its notes overlap as a horn or a voice slurs, each slurred note ending where the next starts, with
/// Glide; anything else as it was.
fn legato_line(units: Vec<Played>, monophonic: bool) -> Vec<Played> {
    let mut ordered = units.clone();
    ordered.sort_by_key(|unit| unit.start);
    let pairs: Vec<(&Played, &Played)> = ordered.iter().zip(ordered.iter().skip(1)).collect();
    if ordered.iter().any(|unit| unit.pitches.len() > 1)
        || pairs
            .iter()
            .any(|(earlier, later)| later.start == earlier.start)
    {
        return units;
    }
    if !pairs
        .iter()
        .any(|(earlier, later)| earlier.end > later.start)
    {
        return units;
    }
    if !monophonic {
        let short = pairs.iter().enumerate().all(|(place, (earlier, later))| {
            let after = ordered.get(place + NEXT_BUT_ONE);
            earlier.end <= later.start
                || (is_legato(earlier, later)
                    && after.is_none_or(|after| earlier.end <= after.start))
        });
        if !short {
            return units;
        }
    }
    let mut joined = Vec::new();
    for (place, earlier) in ordered.iter().enumerate() {
        match ordered.get(place + 1) {
            Some(later) if earlier.end > later.start => joined.push(Played {
                end: later.start,
                glide: true,
                ..earlier.clone()
            }),
            _ => joined.push(earlier.clone()),
        }
    }
    joined
}

fn control_lanes(part: &MidiPart) -> Vec<i64> {
    let mut sent: Vec<(i64, usize)> = Vec::new();
    for control in part
        .controls
        .iter()
        .filter(|control| control.number < FIRST_CHANNEL_MODE)
    {
        match sent
            .iter_mut()
            .find(|(number, _)| *number == control.number)
        {
            Some((_, count)) => *count += 1,
            None => sent.push((control.number, 1)),
        }
    }
    let mut lanes: Vec<i64> = CC_PRIORITY
        .iter()
        .copied()
        .filter(|number| sent.iter().any(|(found, _)| found == number))
        .collect();
    let mut others: Vec<(i64, usize)> = sent
        .iter()
        .copied()
        .filter(|(number, _)| !CC_PRIORITY.contains(number))
        .collect();
    others.sort_by_key(|(number, count)| (std::cmp::Reverse(*count), *number));
    lanes.extend(others.iter().map(|(number, _)| *number));
    lanes.truncate(CC_LANES);
    lanes
}

fn drum_voices(part: &MidiPart) -> Vec<Voice> {
    let mut pitches: Vec<i64> = part.notes.iter().map(|note| note.pitch).collect();
    pitches.sort();
    pitches.dedup();
    let mut voices = Vec::new();
    let mut unnamed = 1;
    for pitch in pitches {
        let name = match importing::MSG_DRUM_NAMES
            .iter()
            .find(|(found, _)| *found == pitch)
        {
            Some((_, name)) => name.to_string(),
            None => {
                let name = named(
                    importing::MSG_IMPORTED_PERCUSSION_NAME,
                    &[(fill::NUMBER, (unnamed).to_string().into())],
                );
                unnamed += 1;
                name
            }
        };
        let units: Vec<Played> = part
            .notes
            .iter()
            .filter(|note| note.pitch == pitch)
            .map(Played::single)
            .collect();
        let lines = lines_of(&units, Ranked::FromTop, RingingOn::NotAllowed);
        voices.extend(named_voices(&name, true, lines));
    }
    voices
}

/// A part's hands: its treble and its bass where it plays notes together on both sides of middle C often enough, else the
/// part whole.
fn hands(part: &MidiPart) -> Vec<Hand> {
    let below: Vec<PartNote> = part
        .notes
        .iter()
        .copied()
        .filter(|note| note.pitch < MIDDLE_C)
        .collect();
    let above: Vec<PartNote> = part
        .notes
        .iter()
        .copied()
        .filter(|note| note.pitch >= MIDDLE_C)
        .collect();
    if !below.is_empty()
        && !above.is_empty()
        && (beyond_one_hand(&part.notes) as f64) >= HAND_SHARE * part.notes.len() as f64
    {
        let treble = named(
            importing::MSG_IMPORTED_TREBLE_NAME,
            &[(fill::NAME, part.name.as_str().into())],
        );
        let bass = named(
            importing::MSG_IMPORTED_BASS_NAME,
            &[(fill::NAME, part.name.as_str().into())],
        );
        return vec![
            Hand {
                name: treble,
                notes: above,
                ranked: Ranked::FromTop,
            },
            Hand {
                name: bass,
                notes: below,
                ranked: Ranked::FromBottom,
            },
        ];
    }
    vec![Hand {
        name: part.name.clone(),
        notes: part.notes.clone(),
        ranked: Ranked::FromTop,
    }]
}

/// A hand of a part: its name, its notes, and the way notes starting together are shared among its voices.
struct Hand {
    name: String,
    notes: Vec<PartNote>,
    ranked: Ranked,
}

fn beyond_one_hand(notes: &[PartNote]) -> usize {
    let mut far: Vec<usize> = Vec::new();
    let mut sounding: Vec<(usize, PartNote)> = Vec::new();
    for (place, note) in notes.iter().enumerate() {
        sounding.retain(|(_, before)| before.end > note.start);
        let out_of_reach = sounding
            .iter()
            .filter(|(_, before)| (before.pitch - note.pitch).abs() > HAND_REACH);
        for (other, _) in out_of_reach {
            for index in [*other, place] {
                if !far.contains(&index) {
                    far.push(index);
                }
            }
        }
        sounding.push((place, *note));
    }
    far.len()
}

fn chord_units(notes: &[PartNote], in_key: Option<Vec<i64>>) -> Vec<Played> {
    let mut together: Vec<((Rational, Rational, i64), Vec<i64>)> = Vec::new();
    for note in notes {
        let key = (note.start, note.end, note.velocity);
        match together.iter_mut().find(|(found, _)| *found == key) {
            Some((_, pitches)) => pitches.push(note.pitch),
            None => together.push((key, vec![note.pitch])),
        }
    }
    together.sort_by_key(|(key, _)| *key);
    let mut units = Vec::new();
    let mut hearing = Hearing {
        in_key,
        before: None,
    };
    for ((start, end, velocity), mut pitches) in together {
        pitches.sort();
        let Some(named) = chord_named(&pitches, &hearing) else {
            units.extend(pitches.iter().map(|pitch| {
                Played::single(&PartNote {
                    start,
                    end,
                    pitch: *pitch,
                    velocity,
                })
            }));
            continue;
        };
        hearing = hearing.after(&named);
        units.push(Played {
            start,
            end,
            pitches,
            velocity,
            chord: named.symbol,
            inversion: named.inversion,
            root: Some(named.root),
            glide: false,
            doubling: named.doubling,
            omission: named.omission,
            bass: named.bass,
            bass_octave: named.bass_octave,
            tension: named.tension,
            rings: false,
        });
    }
    units.sort();
    units
}

/// Which of the units starting together goes into the first voice free: the highest first, or the lowest.
#[derive(Clone, Copy)]
enum Ranked {
    FromTop,
    FromBottom,
}

/// Whether a voice may take a unit while what it plays rings on under the unit.
#[derive(Clone, Copy, PartialEq)]
enum RingingOn {
    Allowed,
    NotAllowed,
}

/// The units in voices: each at its start into the first voice free then, ranked from the top or the bottom, more voices
/// made as they are needed; where ringing on is allowed, a voice is free too while what it plays rings on under the
/// unit, which is marked.
fn lines_of(units: &[Played], ranked: Ranked, ringing_on: RingingOn) -> Vec<Vec<Played>> {
    let mut voices = Voices {
        units,
        ringing_on,
        lines: Vec::new(),
        sounding: Vec::new(),
        ringing: Vec::new(),
    };
    for (start, starting) in by_start(units) {
        voices.take(start, ranked_places(units, starting, ranked));
    }
    voices.marked_lines()
}

/// The places of the units, by the time they start, earliest first, each time's in the units' order.
fn by_start(units: &[Played]) -> BTreeMap<Rational, Vec<usize>> {
    let mut starting: BTreeMap<Rational, Vec<usize>> = BTreeMap::new();
    for (place, unit) in units.iter().enumerate() {
        starting.entry(unit.start).or_default().push(place);
    }
    starting
}

/// The places of units starting together, in the order they take voices: by their top notes, highest first, or by
/// their bottom notes, lowest first.
fn ranked_places(units: &[Played], mut places: Vec<usize>, ranked: Ranked) -> Vec<usize> {
    match ranked {
        Ranked::FromTop => {
            places.sort_by(|first, second| top_of(&units[*second]).cmp(&top_of(&units[*first])));
        }
        Ranked::FromBottom => places.sort_by_key(|place| units[*place].pitches[0]),
    }
    places
}

/// A unit's highest note.
fn top_of(unit: &Played) -> i64 {
    unit.pitches[unit.pitches.len() - 1]
}

/// The units shared out into voices as they go: each voice's units by their places, the units each voice still sounds,
/// and the units left ringing under another.
struct Voices<'u> {
    units: &'u [Played],
    ringing_on: RingingOn,
    lines: Vec<Vec<usize>>,
    sounding: Vec<Vec<usize>>,
    ringing: Vec<usize>,
}

impl Voices<'_> {
    /// The units starting at a time, in their order, each put into the first voice free then, or a new one.
    fn take(&mut self, start: Rational, ranked: Vec<usize>) {
        let units = self.units;
        for held in &mut self.sounding {
            held.retain(|place| units[*place].end > start);
        }
        let mut taken: Vec<usize> = Vec::new();
        for unit in ranked {
            let free = (0..self.sounding.len())
                .find(|voice| !taken.contains(voice) && self.can_take(*voice, unit));
            let voice = free.unwrap_or_else(|| self.new_voice());
            taken.push(voice);
            self.ringing.extend(self.sounding[voice].iter().copied());
            self.lines[voice].push(unit);
            self.sounding[voice].push(unit);
        }
    }

    /// Whether a voice can take a unit: it sounds nothing, or what it sounds may ring on under the unit.
    fn can_take(&self, voice: usize, unit: usize) -> bool {
        let held = &self.sounding[voice];
        let rings_on = self.ringing_on == RingingOn::Allowed
            && held
                .iter()
                .all(|place| can_ring(&self.units[*place], &self.units[unit]));
        held.is_empty() || rings_on
    }

    /// A new voice, empty, and its place.
    fn new_voice(&mut self) -> usize {
        self.lines.push(Vec::new());
        self.sounding.push(Vec::new());
        self.lines.len() - 1
    }

    /// Each voice's units, those left ringing under another marked as ringing.
    fn marked_lines(&self) -> Vec<Vec<Played>> {
        self.lines
            .iter()
            .map(|line| self.marked_line(line))
            .collect()
    }

    /// One voice's units, those left ringing under another marked as ringing.
    fn marked_line(&self, line: &[usize]) -> Vec<Played> {
        let marked = |place: &usize| Played {
            rings: self.units[*place].rings || self.ringing.contains(place),
            ..self.units[*place].clone()
        };
        line.iter().map(marked).collect()
    }
}

fn can_ring(held: &Played, under: &Played) -> bool {
    held.end - held.start <= Rational::whole(i128::from(MAX_GATE))
        && !held
            .pitches
            .iter()
            .any(|pitch| under.pitches.contains(pitch))
}

fn voice_letter(place: usize) -> String {
    let letters: Vec<char> = (FIRST_LETTER..=LAST_LETTER).collect();
    if place < letters.len() {
        return letters[place].to_string();
    }
    format!(
        "{}{}",
        voice_letter(place / letters.len() - 1),
        letters[place % letters.len()]
    )
}

fn named_voices(name: &str, drum: bool, lines: Vec<Vec<Played>>) -> Vec<Voice> {
    let voice = |name: String, played: Vec<Played>| Voice {
        name,
        drum,
        played,
        lanes: Vec::new(),
        controls: Vec::new(),
        sound: None,
    };
    if lines.len() == 1 {
        return vec![voice(
            name.to_string(),
            lines.into_iter().next().unwrap_or_default(),
        )];
    }
    lines
        .into_iter()
        .enumerate()
        .map(|(place, line)| voice(format!("{name} {}", voice_letter(place)), line))
        .collect()
}
