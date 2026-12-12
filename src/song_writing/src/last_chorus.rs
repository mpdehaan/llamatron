// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a song dresses its last chorus (WIZ-59.49): in a style that changes key, about half the songs rise a whole step
//! for the last chorus and stay there through the ending; and the lead doubles the tune in the octave that fits its
//! instrument (below for a low instrument, above for a high one, else the other where the first leaves its range),
//! never past its highest note; a lead whose range is not known, or that neither octave fits, does not double.

use llamatron_core::editing::word::ClosedSet;
use llamatron_math::constants::units::PAIR;
use llamatron_model::values::tables::note::{
    FLAT_NAMES, FLAT_SIGN, SEMITONES_ABOVE_C, SHARP_NAMES,
};
use llamatron_music_theory::numeral::DEGREES_IN_A_SCALE;
use llamatron_music_theory::tune::{midi_of, TuneNote};
use llamatron_strings::labels;
use llamatron_strings::utils::pairs::lookup;

use crate::chart::{Section, SectionKind};
use crate::draws::{DrawSource, SeededPicks};

/// Whether a style's songs may change key for the last chorus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LiftAllowed {
    Never,
    HalfTheSongs,
}

/// The chance a song of a style that changes key does so.
const KEY_CHANGE_CHANCE: f64 = 0.5;
/// The half steps the key rises: a whole step.
const WHOLE_STEP: i64 = 2;
const HALF_STEPS_IN_AN_OCTAVE: i64 = 12;

impl LiftAllowed {
    /// The key the last chorus rises to from a song's key, drawn, or None where the song keeps its key.
    pub(crate) fn drawn(self, key: &'static str, draws: &SeededPicks) -> Option<&'static str> {
        if self == LiftAllowed::Never {
            return None;
        }
        let rises = draws.from(DrawSource::KeyChange).random() < KEY_CHANGE_CHANCE;
        rises.then(|| whole_step_above(key)).flatten()
    }
}

/// The key a whole step above another, spelled with flats where the key is, else with sharps.
pub(crate) fn whole_step_above(key: &'static str) -> Option<&'static str> {
    let above_c = *lookup(SEMITONES_ABOVE_C, &key)?;
    let raised = (above_c + WHOLE_STEP).rem_euclid(HALF_STEPS_IN_AN_OCTAVE) as usize;
    let names = if key.ends_with(FLAT_SIGN) { FLAT_NAMES } else { SHARP_NAMES };
    names.get(raised).copied()
}

/// The place of a song's last chorus among its sections, where it has two choruses or more, a chorus that returns.
pub(crate) fn last_chorus_place(sections: &[Section]) -> Option<usize> {
    let choruses = sections.iter().filter(|section| section.part == SectionKind::Chorus).count();
    let returns = choruses > 1;
    let place = sections.iter().rposition(|section| section.part == SectionKind::Chorus);
    place.filter(|_| returns)
}

/// A tune moved by a number of octaves.
fn moved_by_octaves(notes: &[TuneNote], octaves: i64) -> Vec<TuneNote> {
    notes
        .iter()
        .map(|note| TuneNote { step: note.step + octaves * DEGREES_IN_A_SCALE, ..*note })
        .collect()
}

/// The General MIDI programs the leads play, and each one's lowest and highest notes as MIDI note numbers (judgment,
/// from the instruments' usual ranges): a tenor saxophone from A flat 2 to E flat 5, an overdriven or distorted guitar
/// from E2 to D6, a harmonica and a flute from C4 to C7, an oboe from B flat 3 to G6, an organ from C2 to C7.
const HARMONICA: i64 = 23;
const OVERDRIVEN_GUITAR: i64 = 30;
const DISTORTED_GUITAR: i64 = 31;
const TENOR_SAXOPHONE: i64 = 67;
const OBOE: i64 = 69;
const FLUTE: i64 = 74;
const ORGAN: i64 = 17;
const ROCK_ORGAN: i64 = 19;
const SAXOPHONE_RANGE: LeadRange = LeadRange::below(44, 75);
const GUITAR_RANGE: LeadRange = LeadRange::below(40, 86);
const HIGH_WIND_RANGE: LeadRange = LeadRange::above(60, 96);
const OBOE_RANGE: LeadRange = LeadRange::above(58, 91);
const ORGAN_RANGE: LeadRange = LeadRange::below(36, 96);
const LEAD_RANGES: [(i64, LeadRange); 8] = [
    (HARMONICA, HIGH_WIND_RANGE),
    (OVERDRIVEN_GUITAR, GUITAR_RANGE),
    (DISTORTED_GUITAR, GUITAR_RANGE),
    (TENOR_SAXOPHONE, SAXOPHONE_RANGE),
    (OBOE, OBOE_RANGE),
    (FLUTE, HIGH_WIND_RANGE),
    (ORGAN, ORGAN_RANGE),
    (ROCK_ORGAN, ORGAN_RANGE),
];
/// The octaves a double is tried in: a low instrument's below first, a high one's above first.
const BELOW_FIRST: OctaveOrder = [-1, 1];
const ABOVE_FIRST: OctaveOrder = [1, -1];
/// The octaves a lead's own line is tried in: as written, then down, then up.
const FITTING_OCTAVES: [i64; 3] = [0, -1, 1];
/// The octaves a double is tried in, in order: one way, then the other.
type OctaveOrder = [i64; PAIR];

/// A lead instrument's lowest and highest notes, as MIDI note numbers, and the octaves its double is tried in.
#[derive(Clone, Copy)]
struct LeadRange {
    lowest: i64,
    highest: i64,
    octaves: OctaveOrder,
}

impl LeadRange {
    /// A low instrument's range, which doubles a tune below first.
    const fn below(lowest: i64, highest: i64) -> LeadRange {
        LeadRange { lowest, highest, octaves: BELOW_FIRST }
    }

    /// A high instrument's range, which doubles a tune above first.
    const fn above(lowest: i64, highest: i64) -> LeadRange {
        LeadRange { lowest, highest, octaves: ABOVE_FIRST }
    }

    fn holds(&self, midi: i64) -> bool {
        (self.lowest..=self.highest).contains(&midi)
    }
}

/// How a song's steps sound: its key's tonic over C and its scale's half steps on each degree.
pub struct Pitches {
    pub tonic: i64,
    pub shape: &'static [i64],
}

impl Pitches {
    /// The pitches of a key in a scale.
    pub fn of(key: &str, shape: &'static [i64]) -> Pitches {
        Pitches { tonic: lookup(SEMITONES_ABOVE_C, &key).copied().unwrap_or(0), shape }
    }

    /// The MIDI note a scale step sounds.
    pub fn midi_of(&self, step: i64) -> i64 {
        midi_of(step, self.tonic, self.shape)
    }
}

/// A line the lead plays alone, its solo or its answers, moved by the octaves that keep every note inside the
/// instrument's range: as written where it fits, else an octave down, else up; as written where none fits or the
/// lead's range is not known.
pub(crate) fn fitted_to_lead(notes: &[TuneNote], sound: i64, pitches: &Pitches) -> Vec<TuneNote> {
    let Some(range) = lookup(&LEAD_RANGES, &sound) else {
        return notes.to_vec();
    };
    FITTING_OCTAVES
        .iter()
        .map(|octaves| moved_by_octaves(notes, *octaves))
        .find(|line| line.iter().all(|note| range.holds(pitches.midi_of(note.step))))
        .unwrap_or_else(|| notes.to_vec())
}

/// How the lead doubles the last chorus's tune: an octave below, an octave above, or not at all, playing its own part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeadDouble {
    Below,
    Above,
    Off,
}

/// Every way of doubling, in the order a person picks among them, each by the name a person sees.
impl ClosedSet for LeadDouble {
    const ALL: &'static [LeadDouble] = &[LeadDouble::Below, LeadDouble::Above, LeadDouble::Off];
    const WORDS: &'static [&'static str] = &[
        labels::MSG_WIZARD_DOUBLE_BELOW,
        labels::MSG_WIZARD_DOUBLE_ABOVE,
        labels::MSG_WIZARD_DOUBLE_OFF,
    ];
}

impl LeadDouble {
    /// The octaves the double moves the tune by; None where the lead does not double it.
    fn octaves(self) -> Option<i64> {
        match self {
            LeadDouble::Below => Some(-1),
            LeadDouble::Above => Some(1),
            LeadDouble::Off => None,
        }
    }

    /// The doubled tune; None where the lead does not double it.
    pub fn line(self, notes: &[TuneNote]) -> Option<Vec<TuneNote>> {
        self.octaves().map(|octaves| moved_by_octaves(notes, octaves))
    }

    fn of_octaves(octaves: i64) -> LeadDouble {
        if octaves < 0 {
            LeadDouble::Below
        } else {
            LeadDouble::Above
        }
    }
}

/// How the lead's instrument doubles a tune: in the octave it tries first (below for a tenor saxophone, a guitar or an
/// organ, above for a flute, an oboe or a harmonica) where every note sounds inside the instrument's range, else the
/// other; not at all where neither fits or the lead's range is not known.
pub fn fitting_double(notes: &[TuneNote], sound: i64, pitches: &Pitches) -> LeadDouble {
    let Some(range) = lookup(&LEAD_RANGES, &sound) else {
        return LeadDouble::Off;
    };
    let fits = |octaves: &&i64| {
        moved_by_octaves(notes, **octaves)
            .iter()
            .all(|note| range.holds(pitches.midi_of(note.step)))
    };
    range
        .octaves
        .iter()
        .find(fits)
        .map_or(LeadDouble::Off, |octaves| LeadDouble::of_octaves(*octaves))
}
