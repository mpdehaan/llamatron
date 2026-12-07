// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Roman numerals: a triad's quality from its third and fifth, and the numeral of one of the song wizard's chords in
//! a key, the key's own chord on a degree or one borrowed from the minor key, flattened where its root is not the
//! key's, in lower case where it is minor or diminished.

use llamatron_engine::units::{
    AUGMENTED_FIFTH, DIMINISHED_FIFTH, MAJOR_THIRD, MINOR_THIRD, PERFECT_FIFTH,
};
use llamatron_music_theory::numeral::{KeyScale, Numeral, Side};
use llamatron_names::file_format::{Accidental, Quality};
use llamatron_names::pairs::lookup;
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::marks;

use crate::document::settings::named_in;
use crate::pages::generators::generator_editor::ROMAN_NUMERALS;

/// The scale steps above a chord's root that its third and fifth stand on.
pub(crate) const THIRD_STEPS: i64 = 2;
pub(crate) const FIFTH_STEPS: i64 = 4;

/// The half steps a scale's degree a number of steps above a place stands over the place's.
pub(crate) fn half_steps_above(shape: &[i64], place: i64, steps: i64) -> i64 {
    let length = shape.len() as i64;
    let above = shape[((place + steps) % length) as usize];
    (above - shape[place as usize]).rem_euclid(HALF_STEPS_PER_OCTAVE)
}

/// A triad's quality from the half steps of its third and its fifth over its root.
pub(crate) fn triad_quality(third: i64, fifth: i64) -> &'static str {
    if third == MINOR_THIRD && fifth == PERFECT_FIFTH {
        return Quality::MINOR;
    }
    if third == MINOR_THIRD && fifth == DIMINISHED_FIFTH {
        return Quality::DIMINISHED;
    }
    if third == MAJOR_THIRD && fifth == AUGMENTED_FIFTH {
        return Quality::AUGMENTED;
    }
    Quality::MAJOR
}

/// One of the wizard's chords as a numeral in a key's scale: the chord built on its degree of the key's scale, or of
/// the minor scale where it is borrowed, with a flat where its root is not the key's own.
pub(crate) fn wizard_numeral(numeral: Numeral, key: &[i64]) -> String {
    let built_on = match numeral.side() {
        Side::Diatonic => key,
        Side::BorrowedFromMinor => KeyScale::Minor.shape(),
    };
    let place = (numeral.degree() - 1).rem_euclid(built_on.len() as i64);
    let third = half_steps_above(built_on, place, THIRD_STEPS);
    let fifth = half_steps_above(built_on, place, FIFTH_STEPS);
    let quality = triad_quality(third, fifth);
    let mut text = ROMAN_NUMERALS[place as usize].to_string();
    if quality == Quality::MINOR || quality == Quality::DIMINISHED {
        text = text.to_lowercase();
    }
    let root = built_on[place as usize];
    let flat = if key.contains(&root) {
        ""
    } else {
        lookup(marks::MSG_ACCIDENTAL_MARKS, &Accidental::FLAT)
            .copied()
            .unwrap_or("")
    };
    let quality_mark = named_in(marks::MSG_QUALITY_MARKS, quality);
    format!("{flat}{text}{quality_mark}")
}

#[cfg(test)]
mod tests {
    use llamatron_music_theory::numeral::{FLAT_III, FLAT_VII, II, III, IV, MINOR_IV, VII};

    use super::*;

    #[test]
    fn the_wizards_chords_are_named_as_numerals_in_a_major_key() {
        let major = KeyScale::Major.shape();
        let flat = lookup(marks::MSG_ACCIDENTAL_MARKS, &Accidental::FLAT)
            .copied()
            .unwrap_or("");
        let diminished = named_in(marks::MSG_QUALITY_MARKS, Quality::DIMINISHED);
        let roman = |degree: Numeral| ROMAN_NUMERALS[(degree.degree() - 1) as usize];
        assert_eq!(wizard_numeral(IV, major), roman(IV));
        assert_eq!(wizard_numeral(II, major), roman(II).to_lowercase());
        let seventh = format!("{}{diminished}", roman(VII).to_lowercase());
        assert_eq!(wizard_numeral(VII, major), seventh);
        assert_eq!(wizard_numeral(MINOR_IV, major), roman(IV).to_lowercase());
        assert_eq!(
            wizard_numeral(FLAT_VII, major),
            format!("{flat}{}", roman(VII))
        );
        assert_eq!(
            wizard_numeral(FLAT_III, major),
            format!("{flat}{}", roman(III))
        );
    }
}
