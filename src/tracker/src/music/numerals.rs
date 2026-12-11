// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Roman numerals: a triad's quality from its third and fifth, and the numeral of one of the song wizard's chords in
//! a key, the key's own chord on a degree or one borrowed from the minor key, flattened where its root is not the
//! key's, in lower case where it is minor or diminished.

use llamatron_engine::units::{
    AUGMENTED_FIFTH, DIMINISHED_FIFTH, MAJOR_THIRD, MINOR_THIRD, PERFECT_FIFTH,
};
use llamatron_model::file::constants::file_format::ChordQualityWords;
use llamatron_model::objects::choices::accidental_sign::AccidentalSign;
use llamatron_model::objects::choices::chord_quality::quality_mark;
use llamatron_model::objects::named_choice::NamedChoice;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_music_theory::numeral::{KeyScale, Numeral, ScaleOrigin};

use crate::pages::generators::progression_field::ROMAN_NUMERALS;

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
        return ChordQualityWords::MINOR;
    }
    if third == MINOR_THIRD && fifth == DIMINISHED_FIFTH {
        return ChordQualityWords::DIMINISHED;
    }
    if third == MAJOR_THIRD && fifth == AUGMENTED_FIFTH {
        return ChordQualityWords::AUGMENTED;
    }
    ChordQualityWords::MAJOR
}

/// One of the wizard's chords as a numeral in a key's scale: the chord built on its degree of the key's scale, or of
/// the minor scale where it is borrowed, with a flat where its root is not the key's own.
pub(crate) fn wizard_numeral(numeral: Numeral, key: &[i64]) -> String {
    let built_on = match numeral.side() {
        ScaleOrigin::Diatonic => key,
        ScaleOrigin::BorrowedFromMinor => KeyScale::Minor.shape(),
    };
    let place = (numeral.degree() - 1).rem_euclid(built_on.len() as i64);
    let third = half_steps_above(built_on, place, THIRD_STEPS);
    let fifth = half_steps_above(built_on, place, FIFTH_STEPS);
    let quality = triad_quality(third, fifth);
    let mut text = ROMAN_NUMERALS[place as usize].to_string();
    if quality == ChordQualityWords::MINOR || quality == ChordQualityWords::DIMINISHED {
        text = text.to_lowercase();
    }
    let root = built_on[place as usize];
    let flat = if key.contains(&root) { "" } else { AccidentalSign::Flat.shown_name() };
    let quality_mark = quality_mark(quality);
    format!("{flat}{text}{quality_mark}")
}

#[cfg(test)]
mod tests {
    use llamatron_model::objects::choices::chord_quality::ChordQuality;
    use llamatron_music_theory::numeral::{FLAT_III, FLAT_VII, II, III, IV, MINOR_IV, VII};

    use super::*;

    #[test]
    fn the_wizards_chords_are_named_as_numerals_in_a_major_key() {
        let major = KeyScale::Major.shape();
        let flat = AccidentalSign::Flat.shown_name();
        let diminished = ChordQuality::Diminished.shown_name();
        let roman = |degree: Numeral| ROMAN_NUMERALS[(degree.degree() - 1) as usize];
        assert_eq!(wizard_numeral(IV, major), roman(IV));
        assert_eq!(wizard_numeral(II, major), roman(II).to_lowercase());
        let seventh = format!("{}{diminished}", roman(VII).to_lowercase());
        assert_eq!(wizard_numeral(VII, major), seventh);
        assert_eq!(wizard_numeral(MINOR_IV, major), roman(IV).to_lowercase());
        assert_eq!(wizard_numeral(FLAT_VII, major), format!("{flat}{}", roman(VII)));
        assert_eq!(wizard_numeral(FLAT_III, major), format!("{flat}{}", roman(III)));
    }
}
