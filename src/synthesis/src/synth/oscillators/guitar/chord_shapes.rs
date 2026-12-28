// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the fretting hand shapes a chord: on each string a fret within a few frets of its position, or none, the way
//! that plays the chord's pitch classes best, its root lowest, with the fewest strings left out.

use std::cell::RefCell;
use std::collections::HashMap;

use llamatron_midi::MAX_MIDI_NUMBER;
use llamatron_music_theory::constants::units::{HALF_STEPS_PER_OCTAVE, PERFECT_FIFTH};

use super::fingering::FrettingHand;
use crate::synth::note_details::LanePlace;

/// How many frets a chord shape spans, from the hand's position (from the open strings at position 0).
const SHAPE_FRETS: i64 = 4;
/// How poor a shape is for each fault: a pitch class it leaves out (the root and the fifth by their own amounts), a
/// lowest note other than the root, a string left out between two that sound, and each string left out at all.
const MISSING_NOTE_COST: i64 = 1000;
const MISSING_ROOT_COST: i64 = 1500;
const MISSING_FIFTH_COST: i64 = 600;
const WRONG_BASS_COST: i64 = 400;
const INSIDE_MUTE_COST: i64 = 300;
const MUTED_STRING_COST: i64 = 40;

/// A chord as a hand is asked to shape it: the hand, the strings it uses, the chord's pitch classes and its root.
type ChordToShape = (FrettingHand, usize, Vec<i64>, i64);

/// A way of shaping a chord, a fret or none for each string, with how poor it is.
type ScoredShape = ((i64, Vec<i64>), Vec<Option<i64>>);

/// One note of a chord shape: the string and fret it is played at, and the pitch it sounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShapedNote {
    pub place: LanePlace,
    pub pitch: i64,
}

thread_local! {
    /// The best shape of each chord, by the hand, its strings, the chord's pitch classes and its root, since every clip
    /// of a song plays the same few chords.
    static SHAPES: RefCell<HashMap<ChordToShape, Vec<ShapedNote>>> = RefCell::new(HashMap::new());
}

impl FrettingHand {
    /// The notes of the best shape of a chord on the highest strings of a count, the lowest string first, or none where
    /// no string can play any of it.
    pub fn shape_chord(&self, strings: usize, classes: &[i64], root: i64) -> Vec<ShapedNote> {
        let key = (*self, strings, classes.to_vec(), root);
        if let Some(found) = SHAPES.with(|shapes| shapes.borrow().get(&key).cloned()) {
            return found;
        }
        let all = self.open_strings();
        let lowest = all.len() - strings.min(all.len());
        let open = &all[lowest..];
        let shaped = match best_shape(open, self.position, classes, root) {
            None => Vec::new(),
            Some(frets) => open
                .iter()
                .zip(frets)
                .enumerate()
                .filter_map(|(string, (open, fret))| {
                    let fret = fret?;
                    let place = LanePlace::new(lowest + string, fret + self.capo);
                    Some(ShapedNote { place, pitch: open + fret })
                })
                .collect(),
        };
        SHAPES.with(|shapes| shapes.borrow_mut().insert(key, shaped.clone()));
        shaped
    }
}

/// The frets above the capo of the best way to shape a chord on strings, the lowest string first, or none where no
/// string can play any of it.
fn best_shape(
    strings: &[i64],
    position: i64,
    classes: &[i64],
    root: i64,
) -> Option<Vec<Option<i64>>> {
    let first = if position == 0 { 0 } else { position };
    let frets: Vec<i64> = (first..first + SHAPE_FRETS).collect();
    let choices: Vec<Vec<Option<i64>>> = strings
        .iter()
        .map(|open| {
            let in_chord = |fret: &&i64| {
                classes.contains(&(open + **fret).rem_euclid(HALF_STEPS_PER_OCTAVE))
                    && open + **fret <= MAX_MIDI_NUMBER
            };
            let mut options = vec![None];
            options.extend(frets.iter().filter(in_chord).map(|fret| Some(*fret)));
            options
        })
        .collect();
    let mut ways: Vec<Vec<Option<i64>>> = vec![Vec::new()];
    for options in &choices {
        ways = ways
            .iter()
            .flat_map(|way| options.iter().map(move |option| [way.clone(), vec![*option]].concat()))
            .collect();
    }
    let mut best: Option<ScoredShape> = None;
    for shape in ways {
        if shape.iter().all(Option::is_none) {
            continue;
        }
        let score = cost(strings, &shape, classes, root);
        if best.as_ref().is_none_or(|(found, _)| score < *found) {
            best = Some((score, shape));
        }
    }
    best.map(|(_, shape)| shape)
}

/// How poor a way of shaping a chord is, lower being better, with the way itself last so that two equal ways always
/// choose the same.
fn cost(strings: &[i64], shape: &[Option<i64>], classes: &[i64], root: i64) -> (i64, Vec<i64>) {
    let sounding: Vec<usize> = (0..shape.len()).filter(|place| shape[*place].is_some()).collect();
    let pitches: Vec<i64> =
        sounding.iter().map(|place| strings[*place] + shape[*place].unwrap_or(0)).collect();
    let played: Vec<i64> =
        pitches.iter().map(|pitch| pitch.rem_euclid(HALF_STEPS_PER_OCTAVE)).collect();
    let mut total: i64 = classes
        .iter()
        .filter(|class| !played.contains(class))
        .map(|missing| missing_cost(*missing, root))
        .sum();
    if pitches[0].rem_euclid(HALF_STEPS_PER_OCTAVE) != root {
        total += WRONG_BASS_COST;
    }
    total += INSIDE_MUTE_COST
        * (sounding[sounding.len() - 1] as i64 - sounding[0] as i64 + 1 - sounding.len() as i64);
    total += MUTED_STRING_COST * (shape.len() - sounding.len()) as i64;
    total += sounding.iter().map(|place| shape[*place].unwrap_or(0)).sum::<i64>();
    (total, shape.iter().map(|fret| fret.unwrap_or(-1)).collect())
}

/// How poor a shape is for leaving out one pitch class of a chord with a root.
fn missing_cost(missing: i64, root: i64) -> i64 {
    if missing == root {
        return MISSING_ROOT_COST;
    }
    if missing == (root + PERFECT_FIFTH).rem_euclid(HALF_STEPS_PER_OCTAVE) {
        return MISSING_FIFTH_COST;
    }
    MISSING_NOTE_COST
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::oscillators::guitar::fingering::{OpenTuning, MOST_STRINGS};
    use crate::synth::oscillators::guitar::TechniqueSlots;

    /// The pitch classes and roots of C major and D major.
    const C_MAJOR: [i64; 3] = [0, 4, 7];
    const C: i64 = 0;
    const D_MAJOR: [i64; 3] = [2, 6, 9];
    const D: i64 = 2;
    /// The open C shape: each string with its fret, the A string the lowest, and the pitches it sounds.
    const OPEN_C_SHAPE: [(usize, i64); 5] = [(1, 3), (2, 2), (3, 0), (4, 1), (5, 0)];
    const OPEN_C_PITCHES: [i64; 5] = [48, 52, 55, 60, 64];
    /// A position up the neck, a capo's fret, and a count of strings fewer than six.
    const THIRD_POSITION: i64 = 3;
    const CAPO: i64 = 2;
    const FOUR_STRINGS: usize = 4;

    fn hand(tuning: OpenTuning, capo: i64, position: i64) -> FrettingHand {
        FrettingHand {
            tuning,
            capo,
            position,
            techniques: TechniqueSlots::ELECTRIC,
            taps_all: false,
        }
    }

    #[test]
    fn a_c_major_chord_at_position_0_is_the_open_c_shape_on_five_strings() {
        let shape = hand(OpenTuning::Standard, 0, 0).shape_chord(MOST_STRINGS, &C_MAJOR, C);
        let places: Vec<(usize, i64)> =
            shape.iter().map(|note| (note.place.lane(), note.place.position())).collect();
        assert_eq!(places, OPEN_C_SHAPE);
        let pitches: Vec<i64> = shape.iter().map(|note| note.pitch).collect();
        assert_eq!(pitches, OPEN_C_PITCHES);
    }

    #[test]
    fn every_note_of_a_shape_is_on_a_string_of_its_own() {
        let shape =
            hand(OpenTuning::OpenG, 0, THIRD_POSITION).shape_chord(MOST_STRINGS, &C_MAJOR, C);
        let mut strings: Vec<usize> = shape.iter().map(|note| note.place.lane()).collect();
        strings.dedup();
        assert_eq!(strings.len(), shape.len(), "{shape:?}");
    }

    #[test]
    fn a_capo_counts_in_a_shapes_frets_and_raises_its_pitches() {
        let open = hand(OpenTuning::Standard, 0, 0).shape_chord(MOST_STRINGS, &C_MAJOR, C);
        let capoed = hand(OpenTuning::Standard, CAPO, 0).shape_chord(MOST_STRINGS, &D_MAJOR, D);
        assert_eq!(capoed.len(), open.len());
        for (open, capoed) in open.iter().zip(&capoed) {
            assert_eq!(capoed.place.lane(), open.place.lane());
            assert_eq!(capoed.place.position(), open.place.position() + CAPO);
            assert_eq!(capoed.pitch, open.pitch + CAPO);
        }
    }

    #[test]
    fn a_shape_on_fewer_strings_uses_the_highest() {
        let shape = hand(OpenTuning::Standard, 0, 0).shape_chord(FOUR_STRINGS, &C_MAJOR, C);
        let lowest = MOST_STRINGS - FOUR_STRINGS;
        assert!(shape.iter().all(|note| note.place.lane() >= lowest), "{shape:?}");
    }
}
