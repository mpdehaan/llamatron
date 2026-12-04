// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The four circuits that Mode chooses from, each with where its Bias rests it.

use std::sync::OnceLock;

use super::names;
use crate::dsp::tube::current::{Fit, Tube};
use crate::dsp::tube::curve::{Circuit, Curve};
use crate::dsp::tube::stage::{Bias, Surroundings};

/// One tube and everything around it.
pub(super) struct Mode {
    circuit: Circuit,
    curve: OnceLock<Curve>,
    /// The volts that a sound at the matched level reaches the second stage's grid with: lower for a mode whose own
    /// character the second stage would cover.
    pub(super) second_stage_volts: f64,
    pub(super) around: Surroundings,
    starved: BiasPoint,
    middle: BiasPoint,
    overfed: BiasPoint,
}

struct BiasPoint {
    supply_volts: f64,
    grid_volts: f64,
}

const TRIODE_FIT: Fit = Fit {
    amplification: 95.0,
    exponent: 1.4,
    current_divisor: 1_050.0,
    cutoff: 550.0,
    plate: 300.0,
};
const PENTODE_FIT: Fit = Fit {
    amplification: 36.0,
    exponent: 1.35,
    current_divisor: 2_400.0,
    cutoff: 200.0,
    plate: 8.0,
};
const PENTODE: Tube = Tube::Pentode {
    fit: PENTODE_FIT,
    screen_share: 0.45,
};
const LOAD_OHMS: f64 = 100_000.0;
/// How many times the circuit's own movement the most Sag is.
const MOST_SAG: f64 = 4.0;

static TRIODE: Mode = Mode {
    circuit: Circuit {
        tube: Tube::Triode(TRIODE_FIT),
        load_ohms: LOAD_OHMS,
        feedback_ohms: 0.0,
        lowest_grid: -10.0,
        highest_grid: 6.0,
    },
    curve: OnceLock::new(),
    second_stage_volts: 4.0,
    around: Surroundings {
        source_ohms: 47_000.0,
        grid_hertz: 14_000.0,
        leak_ohms: 680_000.0,
        coupling_farads: 220e-9,
        cathode_ohms: 1_500.0,
        cathode_seconds: 0.03,
        supply_ohms: 15_000.0,
        screen_draw: 0.0,
        conduction_volts: 0.0,
        folding_ohms: 0.0,
        load_ohms: LOAD_OHMS,
    },
    starved: BiasPoint {
        supply_volts: 70.0,
        grid_volts: -0.8,
    },
    middle: BiasPoint {
        supply_volts: 260.0,
        grid_volts: -0.4,
    },
    overfed: BiasPoint {
        supply_volts: 380.0,
        grid_volts: 1.3,
    },
};

// A grid that hardly leaks and a source that hardly resists keep the two ends of its swing alike, for odd harmonics.
static FIVE: Mode = Mode {
    circuit: Circuit {
        tube: PENTODE,
        load_ohms: LOAD_OHMS,
        feedback_ohms: 1_500.0,
        lowest_grid: -14.0,
        highest_grid: 10.0,
    },
    curve: OnceLock::new(),
    second_stage_volts: 1.2,
    around: Surroundings {
        source_ohms: 22_000.0,
        grid_hertz: 18_000.0,
        leak_ohms: 47_000.0,
        coupling_farads: 220e-9,
        cathode_ohms: 400.0,
        cathode_seconds: 0.025,
        supply_ohms: 18_000.0,
        screen_draw: 0.0,
        conduction_volts: 3.0,
        folding_ohms: 0.0,
        load_ohms: LOAD_OHMS,
    },
    starved: BiasPoint {
        supply_volts: 60.0,
        grid_volts: -1.2,
    },
    middle: BiasPoint {
        supply_volts: 240.0,
        grid_volts: -0.1,
    },
    overfed: BiasPoint {
        supply_volts: 380.0,
        grid_volts: 2.2,
    },
};

// The unbypassed cathode keeps the stage clean until the grid conducts. The screen then pulls the supply down, so that a
// louder sound comes out smaller.
static BREAKAWAY: Mode = Mode {
    circuit: Circuit {
        tube: Tube::Triode(TRIODE_FIT),
        load_ohms: LOAD_OHMS,
        feedback_ohms: 6_000.0,
        lowest_grid: -14.0,
        highest_grid: 20.0,
    },
    curve: OnceLock::new(),
    second_stage_volts: 0.3,
    around: Surroundings {
        source_ohms: 4_700.0,
        grid_hertz: 25_000.0,
        leak_ohms: 220_000.0,
        coupling_farads: 100e-9,
        cathode_ohms: 1_000.0,
        cathode_seconds: 0.03,
        supply_ohms: 20_000.0,
        screen_draw: 60.0,
        conduction_volts: 5.0,
        folding_ohms: 2_500.0,
        load_ohms: LOAD_OHMS,
    },
    starved: BiasPoint {
        supply_volts: 90.0,
        grid_volts: -1.5,
    },
    middle: BiasPoint {
        supply_volts: 280.0,
        grid_volts: 1.5,
    },
    overfed: BiasPoint {
        supply_volts: 400.0,
        grid_volts: 5.0,
    },
};

// Starved, the plate rests near its bottom, so a falling grid lifts it; and a rising grid conducts through the cathode's
// resistor and lifts it too, so both halves of a wave come out as one.
static RECTIFIER: Mode = Mode {
    circuit: Circuit {
        tube: PENTODE,
        load_ohms: LOAD_OHMS,
        feedback_ohms: 0.0,
        lowest_grid: -14.0,
        highest_grid: 6.0,
    },
    curve: OnceLock::new(),
    second_stage_volts: 2.0,
    around: Surroundings {
        source_ohms: 8_000.0,
        grid_hertz: 20_000.0,
        leak_ohms: 15_000.0,
        coupling_farads: 2e-6,
        cathode_ohms: 600.0,
        cathode_seconds: 0.05,
        supply_ohms: 25_000.0,
        screen_draw: 0.0,
        conduction_volts: 0.0,
        folding_ohms: 500_000.0,
        load_ohms: LOAD_OHMS,
    },
    starved: BiasPoint {
        supply_volts: 45.0,
        grid_volts: 0.9,
    },
    middle: BiasPoint {
        supply_volts: 160.0,
        grid_volts: 0.3,
    },
    overfed: BiasPoint {
        supply_volts: 360.0,
        grid_volts: 0.5,
    },
};

// The stage every mode feeds. Its grid leak is high and its coupling capacitor small, so a loud note fills the capacitor
// and the stage sputters as it recovers.
static SECOND_STAGE: Mode = Mode {
    circuit: Circuit {
        tube: Tube::Triode(TRIODE_FIT),
        load_ohms: LOAD_OHMS,
        feedback_ohms: 0.0,
        lowest_grid: -10.0,
        highest_grid: 6.0,
    },
    curve: OnceLock::new(),
    second_stage_volts: 0.0,
    around: Surroundings {
        source_ohms: 33_000.0,
        grid_hertz: 11_000.0,
        leak_ohms: 1_000_000.0,
        coupling_farads: 22e-9,
        cathode_ohms: 1_500.0,
        cathode_seconds: 0.03,
        supply_ohms: 15_000.0,
        screen_draw: 0.0,
        conduction_volts: 0.0,
        folding_ohms: 0.0,
        load_ohms: LOAD_OHMS,
    },
    starved: BiasPoint {
        supply_volts: 260.0,
        grid_volts: -0.4,
    },
    middle: BiasPoint {
        supply_volts: 260.0,
        grid_volts: -0.4,
    },
    overfed: BiasPoint {
        supply_volts: 260.0,
        grid_volts: -0.4,
    },
};

impl Mode {
    /// The stage that every mode's stage feeds, which rests in the same place whatever the Bias.
    pub(super) fn second_stage() -> &'static Mode {
        &SECOND_STAGE
    }

    pub(super) fn named(name: &str) -> &'static Mode {
        match name {
            names::PENTODE => &FIVE,
            names::BREAKAWAY => &BREAKAWAY,
            names::RECTIFIER => &RECTIFIER,
            _ => &TRIODE,
        }
    }

    pub(super) fn curve(&'static self) -> &'static Curve {
        self.curve.get_or_init(|| Curve::solved(&self.circuit))
    }

    /// Whether its folds are so narrow that they need the fastest rate.
    pub(super) fn has_sharp_folds(&self) -> bool {
        self.around.folding_ohms > self.around.load_ohms
    }

    /// Where it rests, for a Bias of 0 (starved) to 1 (overfed) and a Sag of 0 to 1.
    pub(super) fn bias(&self, setting: f64, sag: f64) -> Bias {
        let halves = 2.0 * setting;
        let (from, to, share) = if halves < 1.0 {
            (&self.starved, &self.middle, halves)
        } else {
            (&self.middle, &self.overfed, halves - 1.0)
        };
        let between = |from: f64, to: f64| from + (to - from) * share;
        Bias {
            supply_volts: between(from.supply_volts, to.supply_volts),
            grid_volts: between(from.grid_volts, to.grid_volts),
            sag: MOST_SAG * sag,
        }
    }
}
