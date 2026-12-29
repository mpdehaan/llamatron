// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The physics of a guitar's six strings: each string's gauge, tension, mass and stiffness, and the loss law that gives
//! each of its partials its decay.
//!
//! The stiff string's partials (N. H. Fletcher and T. D. Rossing, "The Physics of Musical Instruments", 1998):
//! `f_n = n f_1 sqrt(1 + B n^2)` with `B = pi^2 E I / (T L^2)`.
//!
//! The loss law: C. Valette, "The mechanics of vibrating strings" (1995), in the form and with the constants of A.
//! Pate, J.-L. Le Carrou and B. Fabre, "Predicting the decay time of solid body electric guitar tones", J. Acoust.
//! Soc. Am. 135(5), 2014, eqs. (9) to (12): air friction, visco- and thermo-elastic loss, and a constant dislocation
//! loss (Q = 5500, fitted on a plain G string). The wound string's term is a starting value tuned by ear (4152).
//!
//! The loss at a string's end, at a fret and in the body, takes the same each second from every partial, since an end
//! that gives a little takes its share each time a wave reaches it, whatever the partial (Fletcher and Rossing, as
//! above; J. Woodhouse, "On the synthesis of guitar plucks", Acta Acustica united with Acustica 90, 2004). How large it
//! is, at a fret and in each body, is still a starting value.
//!
//! A bass's wound strings (the notes' FRETLESS_BASS.md, section 1): the mass of a round-wound string from its outer
//! diameter at 6,550 kg/m^3, measured on a bass's highest string by C. Issanchou, V. Acary, F. Pérignon, C. Touzé and
//! J.-L. Le Carrou, J. Acoust. Soc. Am. 143(5), 2018, which also gives its elastic loss, ten times a plain guitar
//! string's; the winding adding half as much again to the core's bending stiffness; a flat winding 12% heavier and 30%
//! stiffer (approximate); the tension following from the mass, the scale and the open note.

use std::f64::consts::PI;

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;

use super::constants as words;
use super::fingering::{OpenTuning, STANDARD_STRINGS};
use crate::dsp::{OCTAVE, SEMITONES_AN_OCTAVE};
use crate::synth::oscillators::frequency_of;

/// The guitar's scale length, from the nut to the bridge, in meters: 25.5 inches.
pub(crate) const SCALE: f64 = 0.648;
/// A wound bass string's density over its whole cross-section, in kilograms a cubic meter, the share its winding adds
/// to its core's bending stiffness, and its elastic loss as a multiple of a plain string's.
const BASS_DENSITY: f64 = 6550.0;
const WINDING_STIFFNESS: f64 = 1.5;
const BASS_ELASTIC_FACTOR: f64 = 10.0;
/// The share of a wound bass string's core stretch stiffness that raises its pitch as it swings: the tension law with
/// a bass's pull sharpens a hard note 11 to 24 cents, so the rise is scaled down to a few cents (4405 A).
const BASS_STRETCH_SHARE: f64 = 0.15;
/// How much heavier and stiffer a flat winding makes a bass string.
const FLAT_MASS_FACTOR: f64 = 1.12;
const FLAT_STIFFNESS_FACTOR: f64 = 1.3;
/// Steel's Young's modulus, in pascals.
const STEEL_YOUNG: f64 = 2.0e11;
/// Air's viscosity, in pascal seconds, and its density, in kilograms a cubic meter.
const AIR_VISCOSITY: f64 = 1.8e-5;
const AIR_DENSITY: f64 = 1.2;
/// Steel's visco- and thermo-elastic loss angle, and the dislocation loss's Q (Pate and others).
const ELASTIC_LOSS: f64 = 1.0e-3;
const DISLOCATION_Q: f64 = 5500.0;
/// The loss of a wound string's windings, round and flat, and how much more elastic loss a flat winding has.
const ROUND_WOUND_LOSS: f64 = 1.0e-4;
const FLAT_WOUND_LOSS: f64 = 2.5e-3;
const FLAT_ELASTIC_FACTOR: f64 = 4.0;
/// The loss at the end a fret makes, which an open string's nut does not have, as an inverse Q of the first partial.
const FRETTED_END_LOSS: f64 = 3.0e-4;
/// Newtons in a pound of force, and meters in an inch.
const POUND_FORCE: f64 = 4.448;
const INCH: f64 = 0.0254;
/// The open strings' notes the gauges' tensions are given at: standard tuning.
const GAUGED_AT: &[i64] = STANDARD_STRINGS;
/// How many strings a guitar's set has gauges for.
const GAUGED: usize = STANDARD_STRINGS.len();
/// A round string's second moment of area is `pi d^4 / 64`, and its area `pi d^2 / 4`.
const DIAMETER_POWER: i32 = 4;
const SECOND_MOMENT_DIVISOR: f64 = 64.0;
const AREA_DIVISOR: f64 = 4.0;
/// The loss in a solid, a semi-hollow and a hollow body, as an inverse Q of the first partial.
const SOLID_LOSS: f64 = 1.0e-4;
const SEMI_HOLLOW_LOSS: f64 = 4.0e-4;
const HOLLOW_LOSS: f64 = 1.0e-3;
/// The elastic loss is `4 pi^2 E I delta f^2 / (T c^2)` (Valette).
const ELASTIC_FACTOR: f64 = 4.0;

/// The set of strings on the instrument: a guitar's four, or a bass's round or flat winding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StringSet {
    Light,
    Regular,
    Heavy,
    FlatWound,
    RoundWound,
}

impl ClosedSet for StringSet {
    const ALL: &'static [StringSet] = &[
        StringSet::Light,
        StringSet::Regular,
        StringSet::Heavy,
        StringSet::FlatWound,
        StringSet::RoundWound,
    ];
    const WORDS: &'static [&'static str] =
        &[words::LIGHT, words::REGULAR, words::HEAVY, words::FLAT_WOUND, words::ROUND_WOUND];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// A bass string's gauge: its outer and its core diameter, in meters.
pub(crate) struct WoundGauge {
    pub(crate) outer: f64,
    pub(crate) core: f64,
}

/// The guitar's body, which takes energy from the strings the more it is hollow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GuitarBody {
    Solid,
    SemiHollow,
    Hollow,
}

impl ClosedSet for GuitarBody {
    const ALL: &'static [GuitarBody] =
        &[GuitarBody::Solid, GuitarBody::SemiHollow, GuitarBody::Hollow];
    const WORDS: &'static [&'static str] = &[words::SOLID, words::SEMI_HOLLOW, words::HOLLOW];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

impl GuitarBody {
    /// The loss in the body, as an inverse Q of the first partial.
    fn loss(self) -> f64 {
        match self {
            GuitarBody::Solid => SOLID_LOSS,
            GuitarBody::SemiHollow => SEMI_HOLLOW_LOSS,
            GuitarBody::Hollow => HOLLOW_LOSS,
        }
    }
}

/// One string's gauge: its outer and core diameters in inches, its tension in pounds at standard tuning, and whether
/// it is wound.
struct StringGauge {
    outer: f64,
    core: f64,
    pounds: f64,
    is_wound: bool,
}

const fn plain(outer: f64, pounds: f64) -> StringGauge {
    StringGauge { outer, core: outer, pounds, is_wound: false }
}

const fn wound(outer: f64, core: f64, pounds: f64) -> StringGauge {
    StringGauge { outer, core, pounds, is_wound: true }
}

/// The usual gauges of each set, the low E first; their tensions and cores approximate.
const LIGHT_GAUGES: [StringGauge; GAUGED] = [
    wound(0.042, 0.017, 15.2),
    wound(0.032, 0.015, 15.8),
    wound(0.024, 0.012, 15.8),
    plain(0.016, 14.7),
    plain(0.011, 11.0),
    plain(0.009, 13.1),
];
const REGULAR_GAUGES: [StringGauge; GAUGED] = [
    wound(0.046, 0.0175, 17.5),
    wound(0.036, 0.0155, 19.5),
    wound(0.026, 0.013, 18.4),
    plain(0.017, 16.6),
    plain(0.013, 15.4),
    plain(0.010, 16.2),
];
const HEAVY_GAUGES: [StringGauge; GAUGED] = [
    wound(0.049, 0.018, 19.5),
    wound(0.038, 0.016, 21.2),
    wound(0.028, 0.0135, 21.6),
    plain(0.018, 18.6),
    plain(0.014, 17.8),
    plain(0.011, 19.6),
];
const FLAT_WOUND_GAUGES: [StringGauge; GAUGED] = [
    wound(0.050, 0.018, 21.0),
    wound(0.039, 0.016, 21.0),
    wound(0.030, 0.0135, 21.0),
    wound(0.022, 0.011, 18.0),
    plain(0.014, 17.8),
    plain(0.011, 19.6),
];

/// The gauges of a set, the low E first.
fn gauges(set: StringSet) -> &'static [StringGauge; GAUGED] {
    match set {
        StringSet::Light => &LIGHT_GAUGES,
        StringSet::Regular => &REGULAR_GAUGES,
        StringSet::Heavy => &HEAVY_GAUGES,
        StringSet::FlatWound => &FLAT_WOUND_GAUGES,
        StringSet::RoundWound => &REGULAR_GAUGES,
    }
}

/// One string's fixed physics: its scale length, its open note, its tension in newtons, its mass a meter, its outer
/// diameter, its bending stiffness `E I`, its core's area, the share of the core's stretch stiffness that raises its
/// pitch as it swings, how much more than its set's lowest string a hand on it slows it, how loud the pickups hear it,
/// a share, and what its losses are made of.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct StringPhysics {
    pub(crate) scale: f64,
    pub(crate) open_pitch: f64,
    pub(crate) tension: f64,
    pub(crate) mass: f64,
    outer_diameter: f64,
    pub(crate) bending_stiffness: f64,
    pub(crate) core_area: f64,
    stretch_share: f64,
    pub(crate) touch_share: f64,
    pub(crate) level: f64,
    wound_loss: f64,
    elastic_factor: f64,
    body_loss: f64,
}

/// How rough a string is to a pick's edge, as a share of a round winding's: a flat winding and a plain string.
const FLAT_ROUGHNESS: f64 = 0.5;
const PLAIN_ROUGHNESS: f64 = 0.24;
/// The wave impedance of the open low E string of the Regular set, in kilograms a second, whose scrape every other
/// string's is a share of.
const SCRAPE_IMPEDANCE: f64 = 0.728;

/// A set's strings, the lowest first, each told how much more than the lowest a hand on it slows it: the skin it meets
/// for its mass, its outer diameter over its mass a meter.
fn with_touch_shares(mut strings: Vec<StringPhysics>) -> Vec<StringPhysics> {
    let slowed = |string: &StringPhysics| string.outer_diameter / string.mass;
    let lowest = strings.first().map_or(1.0, slowed);
    for string in &mut strings {
        string.touch_share = slowed(string) / lowest;
    }
    strings
}

/// How loud the pickups hear the string at a place of an instrument whose strings have some notes in standard tuning, a
/// share: the pickup hears a string's speed, which grows with its pitch where every string is pulled as far, so a set-up
/// raises the poles under the low strings and lowers those under the high ones until all are even. The mean of the notes
/// is at 1, and the poles do not move when a string is tuned down.
fn pole_level(standard: &[i64], place: usize) -> f64 {
    let mean = standard.iter().sum::<i64>() as f64 / standard.len() as f64;
    frequency_of(mean) / frequency_of(standard[place] as f64)
}

/// The six strings of a guitar's set on a body, tuned to a tuning, each tensioned to its open note.
pub(crate) fn strung(set: StringSet, body: GuitarBody, tuning: OpenTuning) -> Vec<StringPhysics> {
    let all = gauges(set);
    let open = tuning.open_strings();
    let strings = (0..open.len().min(GAUGED))
        .map(|index| {
            let gauge = &all[index];
            let retuned = (open[index] - GAUGED_AT[index]) as f64 / SEMITONES_AN_OCTAVE;
            let tension = gauge.pounds * POUND_FORCE * OCTAVE.powf(2.0 * retuned);
            let wave_speed = 2.0 * SCALE * frequency_of(open[index] as f64);
            let core = gauge.core * INCH;
            let is_flat = set == StringSet::FlatWound && gauge.is_wound;
            let wound_loss = match (gauge.is_wound, is_flat) {
                (true, true) => FLAT_WOUND_LOSS,
                (true, false) => ROUND_WOUND_LOSS,
                (false, _) => 0.0,
            };
            StringPhysics {
                scale: SCALE,
                open_pitch: open[index] as f64,
                tension,
                mass: tension / (wave_speed * wave_speed),
                outer_diameter: gauge.outer * INCH,
                bending_stiffness: STEEL_YOUNG * PI * core.powi(DIAMETER_POWER)
                    / SECOND_MOMENT_DIVISOR,
                core_area: PI * core * core / AREA_DIVISOR,
                stretch_share: 1.0,
                touch_share: 1.0,
                level: pole_level(tuning.standard_strings(), index),
                wound_loss,
                elastic_factor: if is_flat { FLAT_ELASTIC_FACTOR } else { 1.0 },
                body_loss: body.loss(),
            }
        })
        .collect();
    with_touch_shares(strings)
}

/// A bass's wound strings of a set, of a scale, tuned to a tuning, its gauges given from the highest string down so
/// that a tuning of more strings adds the thicker ones: each string's mass from its outer diameter, its tension from
/// its mass, the scale and its open note.
pub(crate) fn wound_strung(
    set: StringSet,
    tuning: OpenTuning,
    gauges: &[WoundGauge],
    scale: f64,
) -> Vec<StringPhysics> {
    let open = tuning.open_strings();
    let is_flat = set == StringSet::FlatWound;
    let (mass_factor, stiffness_factor, wound_loss, flat_factor) = if is_flat {
        (FLAT_MASS_FACTOR, FLAT_STIFFNESS_FACTOR, FLAT_WOUND_LOSS, FLAT_ELASTIC_FACTOR)
    } else {
        (1.0, 1.0, ROUND_WOUND_LOSS, 1.0)
    };
    let from_highest = open.len().min(gauges.len());
    let strings = (0..from_highest)
        .map(|index| {
            let gauge = &gauges[from_highest - 1 - index];
            let wave_speed = 2.0 * scale * frequency_of(open[index] as f64);
            let mass = BASS_DENSITY * PI * gauge.outer * gauge.outer / AREA_DIVISOR * mass_factor;
            let core_stiffness =
                STEEL_YOUNG * PI * gauge.core.powi(DIAMETER_POWER) / SECOND_MOMENT_DIVISOR;
            StringPhysics {
                scale,
                open_pitch: open[index] as f64,
                tension: mass * wave_speed * wave_speed,
                mass,
                outer_diameter: gauge.outer,
                bending_stiffness: WINDING_STIFFNESS * core_stiffness * stiffness_factor,
                core_area: PI * gauge.core * gauge.core / AREA_DIVISOR,
                stretch_share: BASS_STRETCH_SHARE,
                touch_share: 1.0,
                level: pole_level(tuning.standard_strings(), index),
                wound_loss,
                elastic_factor: BASS_ELASTIC_FACTOR * flat_factor,
                body_loss: SOLID_LOSS,
            }
        })
        .collect();
    with_touch_shares(strings)
}

impl StringPhysics {
    /// The string tuned a number of half steps from its open note: its tension with it, its mass and its core as they are.
    pub(crate) fn tuned_by(self, half_steps: i64) -> StringPhysics {
        if half_steps == 0 {
            return self;
        }
        let retuned = half_steps as f64 / SEMITONES_AN_OCTAVE;
        StringPhysics {
            open_pitch: self.open_pitch + half_steps as f64,
            tension: self.tension * OCTAVE.powf(2.0 * retuned),
            ..self
        }
    }

    /// The length of the string stopped at a fret, its open length at fret 0.
    pub(crate) fn length_at(&self, fret: i64) -> f64 {
        self.scale * OCTAVE.powf(-fret as f64 / SEMITONES_AN_OCTAVE)
    }

    /// Whether it is wound, and whether its winding is ground flat.
    fn is_wound(&self) -> bool {
        self.wound_loss > 0.0
    }

    fn is_flat_wound(&self) -> bool {
        self.wound_loss == FLAT_WOUND_LOSS
    }

    /// Its wave impedance, in kilograms a second: the force that moves it at a speed, over that speed.
    pub(crate) fn impedance(&self) -> f64 {
        (self.tension * self.mass).sqrt()
    }

    /// How hard a pick's edge pushes it as it rubs, as a share of its push on a round-wound low E string: the edge is far
    /// heavier than the string and moves it by its own roughness whatever the string is, which takes more force on a
    /// heavy string.
    pub(crate) fn scrape_share(&self) -> f64 {
        let roughness = match (self.is_wound(), self.is_flat_wound()) {
            (false, _) => PLAIN_ROUGHNESS,
            (true, true) => FLAT_ROUGHNESS,
            (true, false) => 1.0,
        };
        roughness * self.impedance() / SCRAPE_IMPEDANCE
    }

    /// The inharmonicity `B` of a vibrating length (Fletcher and Rossing).
    pub(crate) fn inharmonicity(&self, length: f64) -> f64 {
        PI * PI * self.bending_stiffness / (self.tension * length * length)
    }

    /// Its stiffness to stretching that raises its pitch as it swings, `E A` of its core in newtons, times its share.
    pub(crate) fn stretch_stiffness(&self) -> f64 {
        STEEL_YOUNG * self.core_area * self.stretch_share
    }

    /// The decay rate of a partial at a frequency, in nepers a second (its amplitude falls as `e^(-rate t)`): `pi f /
    /// Q` by Valette's law, and the loss in the body and, on a fretted string, at the fret, the same for every partial
    /// of a string whose first partial is at `first`.
    pub(crate) fn natural_decay(&self, frequency: f64, first: f64, is_fretted: bool) -> f64 {
        let wave_speed_squared = self.tension / self.mass;
        let resistance = 2.0 * PI * AIR_VISCOSITY
            + 2.0
                * PI
                * self.outer_diameter
                * (PI * AIR_VISCOSITY * AIR_DENSITY * frequency).sqrt();
        let friction = resistance / (2.0 * PI * self.mass * frequency);
        let elastic = ELASTIC_FACTOR
            * PI
            * PI
            * self.bending_stiffness
            * ELASTIC_LOSS
            * self.elastic_factor
            * frequency
            * frequency
            / (self.tension * wave_speed_squared);
        let end = if is_fretted { FRETTED_END_LOSS } else { 0.0 };
        PI * frequency * (friction + elastic + 1.0 / DISLOCATION_Q + self.wound_loss)
            + PI * first * (end + self.body_loss)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const G_STRING: usize = 3;
    /// The open G string's first partial and a high partial, in hertz.
    const FIRST: f64 = 196.0;
    const HIGH: f64 = 5_000.0;
    /// How near a decay is to the one written, in nepers a second.
    const NEAR: f64 = 0.001;

    /// The G string of the regular set: the body it is on, and whether it is stopped at a fret.
    #[derive(Clone, Copy, Debug)]
    struct StoppedString {
        body: GuitarBody,
        is_fretted: bool,
    }

    const OPEN: StoppedString = StoppedString { body: GuitarBody::Solid, is_fretted: false };
    const FRETTED: StoppedString = StoppedString { is_fretted: true, ..OPEN };
    const ON_HOLLOW: StoppedString = StoppedString { body: GuitarBody::Hollow, ..OPEN };

    /// How fast the first partial falls, open and fretted, and how much more than an open string's on a solid body
    /// every partial falls, at a fret and on a hollow body, in nepers a second.
    const FIRST_PARTIAL_DECAYS: [(StoppedString, f64); 2] = [(OPEN, 0.3597), (FRETTED, 0.5445)];
    const TAKEN: [(StoppedString, f64); 2] = [(FRETTED, 0.1847), (ON_HOLLOW, 0.5542)];

    impl StoppedString {
        /// The decay of its partial at a frequency, in nepers a second.
        fn decay(self, frequency: f64) -> f64 {
            let strings = strung(StringSet::Regular, self.body, OpenTuning::Standard);
            strings[G_STRING].natural_decay(frequency, FIRST, self.is_fretted)
        }
    }

    /// How much more a hand slows each string of the regular set than the lowest, and how near a share is to the one
    /// written.
    const TOUCH_SHARES: [(usize, f64); 3] = [(0, 1.0), (G_STRING, 2.2), (GAUGED - 1, 3.7)];
    const SHARE_NEAR: f64 = 0.1;

    /// How much louder the pickups hear the low E than the high E, two octaves over it, and how near that is.
    const LOW_OVER_HIGH: f64 = 4.0;
    const LEVEL_NEAR: f64 = 0.04;
    const PRODUCT_NEAR: f64 = 1e-9;

    #[test]
    fn the_poles_even_the_strings_out_around_their_mean() {
        let levels: Vec<f64> =
            (0..GAUGED).map(|place| pole_level(STANDARD_STRINGS, place)).collect();
        let product: f64 = levels.iter().product();
        assert!((product - 1.0).abs() < PRODUCT_NEAR, "{levels:?} multiply to {product}");
        let low_over_high = levels[0] / levels[GAUGED - 1];
        assert!((low_over_high - LOW_OVER_HIGH).abs() < LEVEL_NEAR, "{low_over_high}");
    }

    #[test]
    fn a_string_tuned_down_is_as_slack_as_one_strung_to_that_note() {
        const DROPPED: i64 = -2;
        let low_e = |tuning| strung(StringSet::Regular, GuitarBody::Solid, tuning)[0];
        let (tuned, dropped) =
            (low_e(OpenTuning::Standard).tuned_by(DROPPED), low_e(OpenTuning::DropD));
        assert_eq!(tuned.open_pitch, dropped.open_pitch);
        assert!((tuned.tension / dropped.tension - 1.0).abs() < PRODUCT_NEAR, "{tuned:?}");
        assert!((tuned.mass / dropped.mass - 1.0).abs() < PRODUCT_NEAR, "{tuned:?}");
    }

    #[test]
    fn a_hand_slows_a_light_string_more_than_a_heavy_one() {
        let strings = strung(StringSet::Regular, GuitarBody::Solid, OpenTuning::Standard);
        for (string, share) in TOUCH_SHARES {
            let read = strings[string].touch_share;
            assert!((read - share).abs() < SHARE_NEAR, "string {string}: {read}");
        }
    }

    #[test]
    fn a_strings_first_partial_falls_faster_at_a_fret_than_open() {
        for (string, decay) in FIRST_PARTIAL_DECAYS {
            let read = string.decay(FIRST);
            assert!((read - decay).abs() < NEAR, "{string:?}: {read} nepers a second");
        }
    }

    #[test]
    fn a_fret_and_a_body_take_the_same_each_second_from_every_partial() {
        for (string, taken) in TAKEN {
            for frequency in [FIRST, HIGH] {
                let read = string.decay(frequency) - OPEN.decay(frequency);
                assert!((read - taken).abs() < NEAR, "{string:?}, {frequency} Hz: {read} more");
            }
        }
    }
}
