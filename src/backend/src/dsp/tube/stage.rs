// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One tube stage: the signal through a capacitor to the grid, the tube against its load, and the three things that move
//! its bias as it gets loud, which are the capacitor's charge, the cathode's voltage and the supply.

use std::f64::consts::TAU;

use super::curve::Curve;
use crate::dsp::{flushed, HALF};

/// What surrounds the tube's grid, its cathode and its supply.
pub struct Surroundings {
    /// What the signal comes through on its way to the grid.
    pub source_ohms: f64,
    /// Where the grid's capacitance, against the source, rounds the top of what reaches it.
    pub grid_hertz: f64,
    pub leak_ohms: f64,
    pub coupling_farads: f64,
    pub cathode_ohms: f64,
    pub cathode_seconds: f64,
    pub supply_ohms: f64,
    /// How many times the grid's current the screen pulls from the supply as the grid conducts.
    pub screen_draw: f64,
    /// How far above the cathode's resting voltage the grid rises before it conducts.
    pub conduction_volts: f64,
    /// How strongly the grid's current lifts the plate, as the volts an ampere of it is against the load's own.
    pub folding_ohms: f64,
    pub load_ohms: f64,
}

/// Where a stage rests.
#[derive(Clone, Copy)]
pub struct Bias {
    pub supply_volts: f64,
    pub grid_volts: f64,
    /// How far loud passages move it: none at 0, as the parts of the circuit say at 1.
    pub sag: f64,
}

/// A grid's resistance once it conducts, and how round the corner is where it begins.
const GRID_OHMS: f64 = 2_000.0;
const GRID_CORNER_VOLTS: f64 = 0.15;
const SUPPLY_SECONDS: f64 = 0.1;
/// Steps toward the resting point, each half of the way.
const RESTING_STEPS: usize = 60;
const GAIN_VOLTS: f64 = 1e-2;
/// The share of its supply that a stage keeps however far it sags, and the volts under which a drop counts as none.
const LEAST_SUPPLY: f64 = 0.25;
const LEAST_DROP: f64 = 1e-9;
/// How closely an edge is averaged.
const ONE_POINT_VOLTS: f64 = 0.5;
const POINTS_A_VOLT: f64 = 1.0;
const MOST_POINTS: usize = 32;
const WORKING_VOLTS: f64 = 16.0;

pub struct Stage {
    curve: &'static Curve,
    bias: Bias,
    grid: Grid,
    /// What a sample's grid current adds to the capacitor's charge, and what of the charge leaks away.
    charge_an_ampere: f64,
    charge_leak: f64,
    cathode_ohms: f64,
    cathode_share: f64,
    supply_ohms: f64,
    screen_draw: f64,
    supply_share: f64,
    load_ohms: f64,
    folding_ohms: f64,
    rest: Rest,
    charge: f64,
    /// How far above their resting currents the cathode and the supply are loaded.
    cathode_rise: f64,
    supply_drop: f64,
    last_volts: f64,
    /// What of a sample's change reaches the grid through its capacitance, and the volts there.
    grid_share: f64,
    grid_volts: f64,
}

/// The plate's and the grid's currents, and the volts that the load drops.
#[derive(Clone, Copy, Default)]
struct Drawn {
    current: f64,
    conducted: f64,
    dropped: f64,
}

impl Drawn {
    #[inline]
    fn add(&mut self, other: &Drawn, weight: f64) {
        self.current += other.current * weight;
        self.conducted += other.conducted * weight;
        self.dropped += other.dropped * weight;
    }

    #[inline]
    fn over(&self, weight: f64) -> Drawn {
        Drawn {
            current: self.current / weight,
            conducted: self.conducted / weight,
            dropped: self.dropped / weight,
        }
    }
}

/// The volts a sample's grid moves through from the last one's, the lower first.
struct Edge {
    low: f64,
    high: f64,
}

impl Edge {
    #[inline]
    fn between(first: f64, second: f64) -> Edge {
        Edge {
            low: first.min(second),
            high: first.max(second),
        }
    }

    #[inline]
    fn span(&self) -> f64 {
        self.high - self.low
    }

    #[inline]
    fn middle(&self) -> f64 {
        0.5 * (self.low + self.high)
    }
}

#[derive(Clone, Copy, Default)]
struct Rest {
    drawn: Drawn,
    cathode_volts: f64,
    supply_volts: f64,
}

/// The grid and the source that drives it, solved in closed form: the grid's current is half of the voltage and its
/// rounded magnitude over the grid's resistance, which leaves a quadratic.
struct Grid {
    conduction_volts: f64,
    /// The source's resistance over twice the grid's.
    load: f64,
    corner: f64,
}

struct GridState {
    volts: f64,
    /// Its current, as it rounds its corner.
    rounded: f64,
    /// Its current without the corner's, which is what charges the capacitor, so that a resting stage does not drift.
    conducted: f64,
}

impl Grid {
    #[inline]
    fn driven(&self, volts: f64) -> GridState {
        let whole = 1.0 + 2.0 * self.load;
        let open = volts - self.conduction_volts;
        let root = (open * open + whole * self.corner).sqrt();
        let above = (open * (1.0 + self.load) - self.load * root) / whole;
        let magnitude = (above * above + self.corner).sqrt();
        GridState {
            volts: above + self.conduction_volts,
            rounded: 0.5 * (above + magnitude) / GRID_OHMS,
            conducted: above.max(0.0) / GRID_OHMS,
        }
    }
}

impl Stage {
    pub fn new(curve: &'static Curve, around: &Surroundings, bias: Bias, rate: f64) -> Stage {
        let mut stage = Stage {
            curve,
            bias,
            grid: Grid {
                conduction_volts: around.conduction_volts,
                load: around.source_ohms / (2.0 * GRID_OHMS),
                corner: GRID_CORNER_VOLTS * GRID_CORNER_VOLTS,
            },
            charge_an_ampere: 1.0 / (around.coupling_farads * rate),
            charge_leak: 1.0 / (around.leak_ohms * around.coupling_farads * rate),
            cathode_ohms: around.cathode_ohms,
            cathode_share: 1.0 / (around.cathode_seconds * rate),
            supply_ohms: around.supply_ohms,
            screen_draw: around.screen_draw,
            supply_share: 1.0 / (SUPPLY_SECONDS * rate),
            load_ohms: around.load_ohms,
            folding_ohms: around.folding_ohms,
            rest: Rest::default(),
            charge: 0.0,
            cathode_rise: 0.0,
            supply_drop: 0.0,
            last_volts: 0.0,
            grid_share: 1.0 - (-TAU * around.grid_hertz / rate).exp(),
            grid_volts: 0.0,
        };
        stage.rest = stage.resting();
        stage.reset();
        stage
    }

    /// Where the cathode and the current settle in silence. The grid's offset is put on once the cathode has settled
    /// without it, so that the cathode does not undo it.
    fn resting(&self) -> Rest {
        let supply_volts = self.bias.supply_volts;
        let mut cathode_volts = 0.0;
        for _ in 0..RESTING_STEPS {
            let grid = self.grid.driven(-cathode_volts).volts;
            let settled = self.curve.current(grid, supply_volts) * self.cathode_ohms;
            cathode_volts = 0.5 * (cathode_volts + settled);
        }
        Rest {
            drawn: self.drawn_at(self.bias.grid_volts - cathode_volts, supply_volts),
            cathode_volts,
            supply_volts,
        }
    }

    pub fn reset(&mut self) {
        self.charge = 0.0;
        self.cathode_rise = 0.0;
        self.supply_drop = 0.0;
        self.last_volts = 0.0;
        self.grid_volts = 0.0;
    }

    /// How many volts come out for a small volt in, at rest.
    pub fn small_gain(&self) -> f64 {
        let rest = self.bias.grid_volts - self.rest.cathode_volts;
        let dropped = |volts: f64| self.drawn_at(rest + volts, self.rest.supply_volts).dropped;
        (dropped(GAIN_VOLTS) - dropped(-GAIN_VOLTS)) / (2.0 * GAIN_VOLTS)
    }

    /// The plate's movement for the source's volts, turned the same way up as the source.
    // The capacitors move over milliseconds and a sample is microseconds, so their voltages are the last sample's. A fast
    // edge is averaged over its span, as an antiderivative would average it, so that it does not alias.
    #[inline]
    pub fn process(&mut self, volts: f64) -> f64 {
        let source = if volts.is_finite() { volts } else { 0.0 };
        self.grid_volts = flushed(self.grid_volts + (source - self.grid_volts) * self.grid_share);
        let volts = self.grid_volts;
        let sag = self.bias.sag;
        let risen = self.cathode_rise * self.cathode_ohms * sag;
        let sunk = self.supply_drop * self.supply_ohms * sag;
        let offset = self.bias.grid_volts - self.rest.cathode_volts - risen - self.charge * sag;
        let resting = self.rest.supply_volts;
        let supply = (resting - sunk - risen).max(resting * LEAST_SUPPLY);
        let edge = Edge::between(self.last_volts + offset, volts + offset);
        self.last_volts = volts;
        let drawn = if edge.span() < ONE_POINT_VOLTS {
            self.drawn_at(edge.middle(), supply)
        } else {
            self.averaged(&edge, supply)
        };
        let current = drawn.current - self.rest.drawn.current;
        self.move_bias(current, drawn.conducted - self.rest.drawn.conducted);
        drawn.dropped - self.rest.drawn.dropped
    }

    /// What an edge draws on average. Away from the volts where the tube works its curves are straight lines, so one point
    /// stands for what is past them on each side.
    fn averaged(&self, edge: &Edge, supply: f64) -> Drawn {
        let lowest = (-WORKING_VOLTS).clamp(edge.low, edge.high);
        let highest = WORKING_VOLTS.clamp(edge.low, edge.high);
        let below = Edge::between(edge.low, lowest);
        let working = Edge::between(lowest, highest);
        let above = Edge::between(highest, edge.high);
        let mut drawn = Drawn::default();
        drawn.add(&self.drawn_at(below.middle(), supply), below.span());
        drawn.add(&self.drawn_at(above.middle(), supply), above.span());
        let points = 1 + ((working.span() * POINTS_A_VOLT) as usize).min(MOST_POINTS - 1);
        let step = working.span() / points as f64;
        let first = working.low + step * HALF;
        for point in 0..points {
            let between = first + step * point as f64;
            drawn.add(&self.drawn_at(between, supply), step);
        }
        drawn.over(edge.span())
    }

    /// What a voltage on the source draws. Past conduction the grid's current lifts the plate back toward the supply,
    /// and never past it.
    #[inline]
    fn drawn_at(&self, volts: f64, supply: f64) -> Drawn {
        let grid = self.grid.driven(volts);
        let current = self.curve.current(grid.volts, supply);
        let dropped = current * self.load_ohms;
        let folded = grid.rounded * self.folding_ohms;
        Drawn {
            current,
            conducted: grid.conducted,
            dropped: dropped * dropped / (dropped + folded + LEAST_DROP),
        }
    }

    /// The bias after a sample whose currents were this far above the resting ones.
    #[inline]
    fn move_bias(&mut self, current: f64, conducted: f64) {
        let filling = conducted * self.charge_an_ampere;
        self.charge = flushed(self.charge + filling - self.charge * self.charge_leak);
        self.cathode_rise =
            flushed(self.cathode_rise + (current - self.cathode_rise) * self.cathode_share);
        let pulled = current + conducted * self.screen_draw;
        self.supply_drop =
            flushed(self.supply_drop + (pulled - self.supply_drop) * self.supply_share);
    }
}
