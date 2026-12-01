// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set's named things other than patterns and instruments: scales, grooves and chains.

pub struct ScaleSetting;

impl ScaleSetting {
    pub const ROOT: &'static str = "root";
    pub const TYPE: &'static str = "type";
}

pub struct GrooveSetting;

impl GrooveSetting {
    pub const CELLS: &'static str = "cells";
    pub const CELL_LENGTH: &'static str = "cell_length";
    /// The groove a set, song or scene names to play straight, with no groove.
    pub const NO_GROOVE: &'static str = "none";
}

pub struct ChainSetting;

impl ChainSetting {
    pub const STEPS: &'static str = "steps";
}

pub const CHAIN_KIND: &str = "chain";

pub struct ScaleKind;

impl ScaleKind {
    pub const MAJOR: &'static str = "major";
    pub const IONIAN: &'static str = "ionian";
    pub const DORIAN: &'static str = "dorian";
    pub const PHRYGIAN: &'static str = "phrygian";
    pub const LYDIAN: &'static str = "lydian";
    pub const MIXOLYDIAN: &'static str = "mixolydian";
    pub const MINOR: &'static str = "minor";
    pub const AEOLIAN: &'static str = "aeolian";
    pub const NATURAL_MINOR: &'static str = "natural_minor";
    pub const LOCRIAN: &'static str = "locrian";
    pub const HARMONIC_MINOR: &'static str = "harmonic_minor";
    pub const MELODIC_MINOR: &'static str = "melodic_minor";
    pub const HARMONIC_MAJOR: &'static str = "harmonic_major";
    pub const MAJOR_PENTATONIC: &'static str = "major_pentatonic";
    pub const MINOR_PENTATONIC: &'static str = "minor_pentatonic";
    pub const BLUES: &'static str = "blues";
    pub const MAJOR_BLUES: &'static str = "major_blues";
    pub const CHROMATIC: &'static str = "chromatic";
    pub const WHOLE_TONE: &'static str = "whole_tone";
    pub const WHOLE_HALF_DIMINISHED: &'static str = "whole_half_diminished";
    pub const HALF_WHOLE_DIMINISHED: &'static str = "half_whole_diminished";
    pub const AUGMENTED: &'static str = "augmented";
    pub const DORIAN_FLAT2: &'static str = "dorian_flat2";
    pub const LYDIAN_AUGMENTED: &'static str = "lydian_augmented";
    pub const LYDIAN_DOMINANT: &'static str = "lydian_dominant";
    pub const MIXOLYDIAN_FLAT6: &'static str = "mixolydian_flat6";
    pub const LOCRIAN_NATURAL2: &'static str = "locrian_natural2";
    pub const ALTERED: &'static str = "altered";
    pub const BEBOP_DOMINANT: &'static str = "bebop_dominant";
    pub const BEBOP_MAJOR: &'static str = "bebop_major";
    pub const PROMETHEUS: &'static str = "prometheus";
    pub const PHRYGIAN_DOMINANT: &'static str = "phrygian_dominant";
    pub const DOUBLE_HARMONIC: &'static str = "double_harmonic";
    pub const HUNGARIAN_MINOR: &'static str = "hungarian_minor";
    pub const HUNGARIAN_MAJOR: &'static str = "hungarian_major";
    pub const UKRAINIAN_DORIAN: &'static str = "ukrainian_dorian";
    pub const PERSIAN: &'static str = "persian";
    pub const NEAPOLITAN_MINOR: &'static str = "neapolitan_minor";
    pub const NEAPOLITAN_MAJOR: &'static str = "neapolitan_major";
    pub const ENIGMATIC: &'static str = "enigmatic";
    pub const EGYPTIAN: &'static str = "egyptian";
    pub const HIRAJOSHI: &'static str = "hirajoshi";
    pub const IN_SEN: &'static str = "in_sen";
    pub const IWATO: &'static str = "iwato";
    pub const KUMOI: &'static str = "kumoi";
    pub const YO: &'static str = "yo";
    pub const RYUKYU: &'static str = "ryukyu";
    pub const TODI: &'static str = "todi";
    pub const MARWA: &'static str = "marwa";
    pub const PURVI: &'static str = "purvi";
}
