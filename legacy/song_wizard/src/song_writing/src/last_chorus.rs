// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a song dresses its last chorus (WIZ-59.49): in a style that changes key, about half the songs rise a whole step
//! for the last chorus and stay there through the ending; and the lead doubles the tune in the octave that fits its
//! instrument (below for a low instrument, above for a high one, else the other where the first leaves its range),
//! never past its highest note; a lead whose range is not known, or that neither octave fits, does not double.
//! A lead's own line is written so that its Musician's Range brings it into the instrument's range.

use std::ops::RangeInclusive;

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::constants::units::PAIR;
use llamatron_model::objects::instrument::sound_ranges::sound_range;
use llamatron_model::values::tables::note::{
    FLAT_NAMES, FLAT_SIGN, SEMITONES_ABOVE_C, SHARP_NAMES,
};
use llamatron_music_theory::numeral::DEGREES_IN_A_SCALE;
use llamatron_music_theory::tune::{midi_of, TuneNote};
use llamatron_strings::labels;
use llamatron_strings::utils::pairs::lookup;

use crate::band_choices::BandMember;
use crate::chart::{Section, SectionKind};
use crate::constants::draw_sources::DrawSource;
use crate::draws::SeededPicks;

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
        let rises = draws.from(DrawSource::KEY_CHANGE).random() < KEY_CHANGE_CHANCE;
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
pub(crate) fn moved_by_octaves(notes: &[TuneNote], octaves: i64) -> Vec<TuneNote> {
    notes
        .iter()
        .map(|note| TuneNote { step: note.step + octaves * DEGREES_IN_A_SCALE, ..*note })
        .collect()
}

/// The octaves a double is tried in, in order: one way, then the other.
type OctaveOrder = [i64; PAIR];
/// The octaves a double is tried in: a low instrument's below first, a high one's above first.
const BELOW_FIRST: OctaveOrder = [-1, 1];
const ABOVE_FIRST: OctaveOrder = [1, -1];
/// The lowest note, as a MIDI note number, of an instrument that counts as a high one: B flat 3, an oboe's lowest.
const HIGH_INSTRUMENT_LOWEST: i64 = 58;
/// The octaves a lead's own line is tried in: as written, then down, then up, then two down.
const FITTING_OCTAVES: [i64; 4] = [0, -1, 1, -2];

/// Whether a line moved by a number of octaves sounds inside an instrument's range.
fn fits_moved(
    (notes, octaves): (&[TuneNote], i64),
    range: &RangeInclusive<i64>,
    pitches: &Pitches,
) -> bool {
    moved_by_octaves(notes, octaves).iter().all(|note| range.contains(&pitches.midi_of(note.step)))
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

/// A line the lead plays alone, its solo or its answers, moved by the octaves that bring every note, as its Musician's
/// Range then moves it, inside the instrument's range: as written where that fits, else an octave down, else up, else
/// two down; as written where none fits or the lead's range is not known.
pub(crate) fn fitted_to_lead(
    notes: &[TuneNote],
    lead: &BandMember,
    pitches: &Pitches,
) -> Vec<TuneNote> {
    let Some(range) = sound_range(lead.sound) else {
        return notes.to_vec();
    };
    let is_heard_in_range =
        |octaves: &i64| fits_moved((notes, octaves + lead.range_octaves()), &range, pitches);
    let octaves = FITTING_OCTAVES.into_iter().find(is_heard_in_range);
    moved_by_octaves(notes, octaves.unwrap_or_default())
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
    const ORDER: PickerOrder = PickerOrder::ByName;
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

/// What the lead plays of its own in a section, in place of its part: its double of the tune, or its solo or answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LeadLine {
    Double(LeadDouble),
    Solo,
}

/// How the lead's instrument doubles a tune: in the octave it tries first (below for a low instrument, such as a tenor
/// saxophone, a guitar or an organ, above for a high one, such as a flute, an oboe or a harmonica) where every note
/// sounds inside the instrument's range, else the other; not at all where neither fits or the lead's range is not known.
pub fn fitting_double(notes: &[TuneNote], sound: i64, pitches: &Pitches) -> LeadDouble {
    let Some(range) = sound_range(sound) else {
        return LeadDouble::Off;
    };
    let is_high = *range.start() >= HIGH_INSTRUMENT_LOWEST;
    let order = if is_high { ABOVE_FIRST } else { BELOW_FIRST };
    order
        .into_iter()
        .find(|octaves| fits_moved((notes, *octaves), &range, pitches))
        .map_or(LeadDouble::Off, LeadDouble::of_octaves)
}
