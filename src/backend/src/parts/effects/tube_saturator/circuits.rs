// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tube stages of Tube Saturator, each biased to stay clean until it is pushed.

use std::sync::OnceLock;

use crate::dsp::tube::current::{Fit, Tube};
use crate::dsp::tube::curve::{Circuit, Curve};
use crate::dsp::tube::stage::{Bias, Stage, Surroundings};

pub(super) struct StageCircuit {
    circuit: Circuit,
    curve: OnceLock<Curve>,
    around: Surroundings,
    bias: Bias,
}

const LOAD_OHMS: f64 = 100_000.0;
/// How many times the circuit's own movement of its bias the pentode and the triode get, which compresses loud passages
/// for a tenth of a second or so: the glue.
const GLUE: f64 = 3.0;
/// Hi-fi stages are fed from low impedances, so their grids' capacitance rounds only above the band.
const HI_FI_GRID_HERTZ: f64 = 45_000.0;
const SMALL_PENTODE: Fit = Fit {
    amplification: 36.0,
    exponent: 1.35,
    current_divisor: 2_400.0,
    cutoff: 200.0,
    plate: 8.0,
};
const HIGH_TRIODE: Fit = Fit {
    amplification: 95.0,
    exponent: 1.4,
    current_divisor: 1_050.0,
    cutoff: 550.0,
    plate: 300.0,
};
const MIDDLE_TRIODE: Fit = Fit {
    amplification: 22.0,
    exponent: 1.3,
    current_divisor: 1_150.0,
    cutoff: 90.0,
    plate: 300.0,
};

pub(super) static PENTODE: StageCircuit = StageCircuit {
    circuit: Circuit {
        tube: Tube::Pentode {
            fit: SMALL_PENTODE,
            screen_share: 0.45,
        },
        load_ohms: LOAD_OHMS,
        feedback_ohms: 1_500.0,
        lowest_grid: -14.0,
        highest_grid: 10.0,
    },
    curve: OnceLock::new(),
    around: Surroundings {
        source_ohms: 22_000.0,
        grid_hertz: HI_FI_GRID_HERTZ,
        leak_ohms: 100_000.0,
        coupling_farads: 470e-9,
        cathode_ohms: 400.0,
        cathode_seconds: 0.03,
        supply_ohms: 10_000.0,
        screen_draw: 0.0,
        conduction_volts: 3.0,
        folding_ohms: 0.0,
        load_ohms: LOAD_OHMS,
    },
    bias: Bias {
        supply_volts: 250.0,
        grid_volts: -0.1,
        sag: GLUE,
    },
};

pub(super) static TRIODE: StageCircuit = StageCircuit {
    circuit: Circuit {
        tube: Tube::Triode(MIDDLE_TRIODE),
        load_ohms: LOAD_OHMS,
        feedback_ohms: 0.0,
        lowest_grid: -26.0,
        highest_grid: 8.0,
    },
    curve: OnceLock::new(),
    around: Surroundings {
        source_ohms: 47_000.0,
        grid_hertz: HI_FI_GRID_HERTZ,
        leak_ohms: 470_000.0,
        coupling_farads: 220e-9,
        cathode_ohms: 2_700.0,
        cathode_seconds: 0.1,
        supply_ohms: 10_000.0,
        screen_draw: 0.0,
        conduction_volts: 0.0,
        folding_ohms: 0.0,
        load_ohms: LOAD_OHMS,
    },
    bias: Bias {
        supply_volts: 280.0,
        grid_volts: -3.0,
        sag: GLUE,
    },
};

pub(super) static PARALLEL: StageCircuit = StageCircuit {
    circuit: Circuit {
        tube: Tube::Triode(HIGH_TRIODE),
        load_ohms: LOAD_OHMS,
        feedback_ohms: 0.0,
        lowest_grid: -10.0,
        highest_grid: 6.0,
    },
    curve: OnceLock::new(),
    around: Surroundings {
        source_ohms: 33_000.0,
        grid_hertz: HI_FI_GRID_HERTZ,
        leak_ohms: 220_000.0,
        coupling_farads: 220e-9,
        cathode_ohms: 1_500.0,
        cathode_seconds: 0.03,
        supply_ohms: 10_000.0,
        screen_draw: 0.0,
        conduction_volts: 0.0,
        folding_ohms: 0.0,
        load_ohms: LOAD_OHMS,
    },
    bias: Bias {
        supply_volts: 250.0,
        grid_volts: -0.2,
        sag: 1.0,
    },
};

// Fed less and biased higher, so that both ends of the wave are cut sooner.
pub(super) static ALTERNATE: StageCircuit = StageCircuit {
    circuit: Circuit {
        tube: Tube::Pentode {
            fit: SMALL_PENTODE,
            screen_share: 0.35,
        },
        load_ohms: LOAD_OHMS,
        feedback_ohms: 0.0,
        lowest_grid: -14.0,
        highest_grid: 6.0,
    },
    curve: OnceLock::new(),
    around: Surroundings {
        source_ohms: 15_000.0,
        grid_hertz: HI_FI_GRID_HERTZ,
        leak_ohms: 220_000.0,
        coupling_farads: 220e-9,
        cathode_ohms: 1_500.0,
        cathode_seconds: 0.03,
        supply_ohms: 15_000.0,
        screen_draw: 0.0,
        conduction_volts: 0.0,
        folding_ohms: 0.0,
        load_ohms: LOAD_OHMS,
    },
    bias: Bias {
        supply_volts: 160.0,
        grid_volts: 0.3,
        sag: 1.0,
    },
};

impl StageCircuit {
    pub(super) fn stage(&'static self, rate: f64) -> Stage {
        let curve = self.curve.get_or_init(|| Curve::solved(&self.circuit));
        Stage::new(curve, &self.around, self.bias, rate)
    }
}
