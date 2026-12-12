// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


pub static MAJOR: &[i64] = &[0, 2, 4, 5, 7, 9, 11];
pub(crate) static IONIAN: &[i64] = &[0, 2, 4, 5, 7, 9, 11];
pub(crate) static DORIAN: &[i64] = &[0, 2, 3, 5, 7, 9, 10];
pub(crate) static PHRYGIAN: &[i64] = &[0, 1, 3, 5, 7, 8, 10];
pub(crate) static LYDIAN: &[i64] = &[0, 2, 4, 6, 7, 9, 11];
pub(crate) static MIXOLYDIAN: &[i64] = &[0, 2, 4, 5, 7, 9, 10];
pub(crate) static MINOR: &[i64] = &[0, 2, 3, 5, 7, 8, 10];
pub(crate) static AEOLIAN: &[i64] = &[0, 2, 3, 5, 7, 8, 10];
pub(crate) static NATURAL_MINOR: &[i64] = &[0, 2, 3, 5, 7, 8, 10];
pub(crate) static LOCRIAN: &[i64] = &[0, 1, 3, 5, 6, 8, 10];
pub(crate) static HARMONIC_MINOR: &[i64] = &[0, 2, 3, 5, 7, 8, 11];
pub(crate) static MELODIC_MINOR: &[i64] = &[0, 2, 3, 5, 7, 9, 11];
pub(crate) static HARMONIC_MAJOR: &[i64] = &[0, 2, 4, 5, 7, 8, 11];
pub(crate) static MAJOR_PENTATONIC: &[i64] = &[0, 2, 4, 7, 9];
pub(crate) static MINOR_PENTATONIC: &[i64] = &[0, 3, 5, 7, 10];
pub(crate) static BLUES: &[i64] = &[0, 3, 5, 6, 7, 10];
pub(crate) static MAJOR_BLUES: &[i64] = &[0, 2, 3, 4, 7, 9];
pub(crate) static CHROMATIC: &[i64] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
pub(crate) static WHOLE_TONE: &[i64] = &[0, 2, 4, 6, 8, 10];
pub(crate) static WHOLE_HALF_DIMINISHED: &[i64] = &[0, 2, 3, 5, 6, 8, 9, 11];
pub(crate) static HALF_WHOLE_DIMINISHED: &[i64] = &[0, 1, 3, 4, 6, 7, 9, 10];
pub(crate) static AUGMENTED: &[i64] = &[0, 3, 4, 7, 8, 11];
pub(crate) static DORIAN_FLAT2: &[i64] = &[0, 1, 3, 5, 7, 9, 10];
pub(crate) static LYDIAN_AUGMENTED: &[i64] = &[0, 2, 4, 6, 8, 9, 11];
pub(crate) static LYDIAN_DOMINANT: &[i64] = &[0, 2, 4, 6, 7, 9, 10];
pub(crate) static MIXOLYDIAN_FLAT6: &[i64] = &[0, 2, 4, 5, 7, 8, 10];
pub(crate) static LOCRIAN_NATURAL2: &[i64] = &[0, 2, 3, 5, 6, 8, 10];
pub(crate) static ALTERED: &[i64] = &[0, 1, 3, 4, 6, 8, 10];
pub(crate) static BEBOP_DOMINANT: &[i64] = &[0, 2, 4, 5, 7, 9, 10, 11];
pub(crate) static BEBOP_MAJOR: &[i64] = &[0, 2, 4, 5, 7, 8, 9, 11];
pub(crate) static PROMETHEUS: &[i64] = &[0, 2, 4, 6, 9, 10];
pub(crate) static PHRYGIAN_DOMINANT: &[i64] = &[0, 1, 4, 5, 7, 8, 10];
pub(crate) static DOUBLE_HARMONIC: &[i64] = &[0, 1, 4, 5, 7, 8, 11];
pub(crate) static HUNGARIAN_MINOR: &[i64] = &[0, 2, 3, 6, 7, 8, 11];
pub(crate) static HUNGARIAN_MAJOR: &[i64] = &[0, 3, 4, 6, 7, 9, 10];
pub(crate) static UKRAINIAN_DORIAN: &[i64] = &[0, 2, 3, 6, 7, 9, 10];
pub(crate) static PERSIAN: &[i64] = &[0, 1, 4, 5, 6, 8, 11];
pub(crate) static NEAPOLITAN_MINOR: &[i64] = &[0, 1, 3, 5, 7, 8, 11];
pub(crate) static NEAPOLITAN_MAJOR: &[i64] = &[0, 1, 3, 5, 7, 9, 11];
pub(crate) static ENIGMATIC: &[i64] = &[0, 1, 4, 6, 8, 10, 11];
pub(crate) static EGYPTIAN: &[i64] = &[0, 2, 5, 7, 10];
pub(crate) static HIRAJOSHI: &[i64] = &[0, 2, 3, 7, 8];
pub(crate) static IN_SEN: &[i64] = &[0, 1, 5, 7, 10];
pub(crate) static IWATO: &[i64] = &[0, 1, 5, 6, 10];
pub(crate) static KUMOI: &[i64] = &[0, 2, 3, 7, 9];
pub(crate) static YO: &[i64] = &[0, 2, 5, 7, 9];
pub(crate) static RYUKYU: &[i64] = &[0, 4, 5, 7, 11];
pub(crate) static TODI: &[i64] = &[0, 1, 3, 6, 7, 8, 11];
pub(crate) static MARWA: &[i64] = &[0, 1, 4, 6, 7, 9, 11];
pub(crate) static PURVI: &[i64] = &[0, 1, 4, 6, 7, 8, 11];
