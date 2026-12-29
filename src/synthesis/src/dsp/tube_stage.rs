// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One stage of a triode as it plays: its grid, the capacitor before the grid, the capacitor at its cathode and the
//! table of its plate's current.
//!
//! The states are what the stage remembers of how hard it was played. A grid that conducts charges the capacitor before
//! it, which moves the grid's rest down until the charge has leaked away; the cathode's capacitor follows the tube's
//! current, so that the lows get less gain than the highs. The plate's current is solved for the whole table when the
//! stage is built and only read while it plays.

use super::averaged_table::{AveragedTable, ReachedInput, TableSpan};
use super::passive_network::flushed_finite;
use super::triode::{plate_current, ConductingGrid, LoadLine, AMPLIFICATION};

/// The table's points along the grid's volts.
const GRID_POINTS: usize = 384;
/// What a volt at the plate is at the grid: the inverse of the tube's amplification.
const GRID_VOLTS_A_PLATE_VOLT: f64 = 1.0 / AMPLIFICATION;
/// How far under rest the grid's volts go in the table, as a share of the supply: the tube is shut well before. And how
/// far over where the grid conducts, in volts: the grid's own current lets it go no further.
const LOWEST_GRID_SHARE: f64 = 0.02;
const OVER_CONDUCTING: f64 = 4.0;
/// The tube's small capacitances in farads: its grid to all but its plate, and its grid to its plate, which counts once
/// more for each volt that the plate moves the other way.
const GRID_FARADS: f64 = 1.6e-12;
const GRID_TO_PLATE_FARADS: f64 = 1.6e-12;
/// Under this share of its current at rest a tube is as good as shut.
#[cfg(test)]
const SHUT_SHARE: f64 = 0.02;

/// A stage's parts: the resistors at its plate and at its cathode, the capacitor beside the cathode's where it has one,
/// and its supply at rest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct StageParts {
    pub(crate) plate_ohms: f64,
    pub(crate) cathode_ohms: f64,
    pub(crate) cathode_farads: Option<f64>,
    pub(crate) supply_volts: f64,
}

/// The capacitor that a sound comes to a grid through: its farads, the ohms that it leaks away through, and the share of
/// its volts that reaches the grid.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Coupling {
    pub(crate) farads: f64,
    pub(crate) ohms: f64,
    pub(crate) share: f64,
}

/// What drives a grid: a resistance in ohms, and the capacitor on the way, if there is one.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GridSource {
    pub(crate) ohms: f64,
    pub(crate) coupling: Option<Coupling>,
}

/// How a stage is at rest, worked out from its parts.
#[derive(Clone, Copy, Debug)]
struct RestingPoint {
    /// The cathode's volts, for a cathode whose capacitor stores them; 0 where the table includes the cathode.
    cathode_volts: f64,
    /// How far over its rest the grid conducts, in volts.
    conducts_over: f64,
    gain: f64,
    output_ohms: f64,
}

impl StageParts {
    /// The line that the tube works along once its cathode's volts are taken away: the cathode's resistor is on it only
    /// where no capacitor stores its volts.
    fn line(&self, supply_volts: f64) -> LoadLine {
        let cathode_ohms = if self.cathode_farads.is_some() { 0.0 } else { self.cathode_ohms };
        LoadLine { supply_volts, plate_ohms: self.plate_ohms, cathode_ohms }
    }

    fn resting_point(&self) -> RestingPoint {
        let whole = LoadLine { cathode_ohms: self.cathode_ohms, ..self.line(self.supply_volts) };
        let current = whole.current(0.0, 0.0);
        let cathode = current * self.cathode_ohms;
        let has_capacitor = self.cathode_farads.is_some();
        let plate = self.supply_volts - current * self.plate_ohms - cathode;
        let near = plate_current(-cathode, plate);
        let line = self.line(self.supply_volts);
        let steep = 1.0
            + near.by_grid * line.cathode_ohms
            + near.by_plate * (line.plate_ohms + line.cathode_ohms);
        // With the grid at the cathode's volts the cathode's resistor is one more on the plate's side.
        let ohms = self.plate_ohms + self.cathode_ohms;
        let at_cathode = LoadLine { plate_ohms: ohms, cathode_ohms: 0.0, ..whole };
        let conducting = at_cathode.current(0.0, current) * self.cathode_ohms;
        RestingPoint {
            cathode_volts: if has_capacitor { cathode } else { 0.0 },
            conducts_over: if has_capacitor { cathode } else { conducting },
            gain: self.plate_ohms * near.by_grid / steep,
            output_ohms: self.plate_ohms * (1.0 - self.plate_ohms * near.by_plate / steep),
        }
    }
}

/// A stage's plate current by the grid's volts from the cathode, solved for the supply at rest. A volt less of supply is
/// for the tube what a hundredth of a volt less is at its grid, the inverse of its amplification, since its current
/// follows the sum of the two: so the supply moves the place that is read, and needs no axis of its own.
#[derive(Clone, Debug)]
struct PlateTable {
    curve: AveragedTable,
    rest_supply: f64,
}

impl PlateTable {
    /// The table of a stage's parts, each point solved from its neighbour's result.
    fn new(parts: &StageParts, rest: &RestingPoint) -> PlateTable {
        let supply = parts.supply_volts - rest.cathode_volts;
        let grid = TableSpan {
            lowest: -LOWEST_GRID_SHARE * parts.supply_volts,
            highest: rest.conducts_over - rest.cathode_volts + OVER_CONDUCTING,
            points: GRID_POINTS,
        };
        let line = parts.line(supply);
        let mut current = 0.0;
        let mut before = 0.0;
        let mut values = Vec::with_capacity(GRID_POINTS);
        for point in 0..GRID_POINTS {
            let guess = current + (current - before);
            before = current;
            current = line.current(grid.input(point), guess);
            values.push(current);
        }
        PlateTable { curve: AveragedTable::new(grid, &values), rest_supply: supply }
    }

    /// The current's average over the grid's way from where it was last to some volts, at the supply's volts.
    #[inline]
    fn average_to(&self, last: &mut ReachedInput, grid: f64, supply: f64) -> f64 {
        let moved = (supply - self.rest_supply) * GRID_VOLTS_A_PLATE_VOLT;
        self.curve.average_to(last, grid + moved)
    }
}

/// How fast the capacitor before a grid charges with the grid's current, and what of that leaks each sample.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ChargeSteps {
    pub(crate) volts_an_ampere: f64,
    pub(crate) leak: f64,
}

/// How fast the cathode's volts follow the tube's current, and what of them leaks each sample.
#[derive(Clone, Copy, Debug, Default)]
struct CathodeSteps {
    volts_an_ampere: f64,
    leak: f64,
}

/// Where a tube is on its way: working, its grid conducting, or shut.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StageState {
    Working,
    Conducting,
    Shut,
}

/// A stage as it plays at a rate.
#[derive(Clone, Debug)]
pub(crate) struct TubeStage {
    parts: StageParts,
    rest: RestingPoint,
    rate: f64,
    table: PlateTable,
    grid: ConductingGrid,
    charge_steps: ChargeSteps,
    cathode_steps: CathodeSteps,
    /// The table's input and the plate's current at rest.
    rest_input: f64,
    rest_current: f64,
    /// How far the charge before the grid has moved the grid's rest down, and the cathode's volts over their rest.
    charge: f64,
    cathode_rise: f64,
    /// Where the table was read up to at the last sample.
    last: ReachedInput,
}

impl TubeStage {
    /// The stage of the parts, driven by a source, at a rate and at rest.
    pub(crate) fn new(parts: &StageParts, source: &GridSource, rate: f64) -> TubeStage {
        let rest = parts.resting_point();
        let cathode_steps = parts.cathode_farads.map(|farads| CathodeSteps {
            volts_an_ampere: (farads * rate).recip(),
            leak: (farads * parts.cathode_ohms * rate).recip(),
        });
        let table = PlateTable::new(parts, &rest);
        let mut stage = TubeStage {
            parts: *parts,
            rest,
            rate,
            last: table.curve.reached(0.0),
            table,
            grid: ConductingGrid::default(),
            charge_steps: ChargeSteps::default(),
            cathode_steps: cathode_steps.unwrap_or_default(),
            rest_input: 0.0,
            rest_current: 0.0,
            charge: 0.0,
            cathode_rise: 0.0,
        };
        stage.set_source(source);
        stage.reset();
        stage
    }

    /// The capacitance that the stage's grid shows to what drives it.
    pub(crate) fn grid_farads(&self) -> f64 {
        GRID_FARADS + GRID_TO_PLATE_FARADS * (1.0 + self.rest.gain)
    }

    /// The resistance that the stage's plate shows to what it drives.
    pub(crate) fn output_ohms(&self) -> f64 {
        self.rest.output_ohms
    }

    /// Sets what drives the grid. The grid's rest and the current there follow, and the states stay.
    pub(crate) fn set_source(&mut self, source: &GridSource) {
        self.grid = ConductingGrid::new(self.rest.conducts_over, source.ohms);
        self.charge_steps = source.coupling.map_or_else(ChargeSteps::default, |coupling| {
            let each_second = coupling.farads * self.rate;
            ChargeSteps {
                volts_an_ampere: coupling.share * coupling.share / each_second,
                leak: (coupling.ohms * each_second).recip(),
            }
        });
        self.rest_input = self.grid.driven(0.0).volts - self.rest.cathode_volts;
        self.rest_current = self.table.curve.value(self.rest_input);
    }

    /// The plate's volts over their rest, for the volts that drive the grid and the supply's share of its volts at rest.
    #[inline]
    pub(crate) fn process(&mut self, volts: f64, supply_share: f64) -> f64 {
        let supply = self.parts.supply_volts * supply_share;
        let grid = self.grid.driven(volts - self.charge);
        self.charge +=
            grid.amperes * self.charge_steps.volts_an_ampere - self.charge * self.charge_steps.leak;
        let cathode = self.rest.cathode_volts + self.cathode_rise;
        let current = self.table.average_to(&mut self.last, grid.volts - cathode, supply - cathode);
        let over_rest = current - self.rest_current;
        self.cathode_rise += over_rest * self.cathode_steps.volts_an_ampere
            - self.cathode_rise * self.cathode_steps.leak;
        supply - self.parts.supply_volts - over_rest * self.parts.plate_ohms
    }

    /// Flushes states too small to hear, and clears one that is not a number.
    pub(crate) fn flush(&mut self) {
        self.charge = flushed_finite(self.charge);
        self.cathode_rise = flushed_finite(self.cathode_rise);
        if !self.last.is_finite() {
            self.last = self.table.curve.reached(self.rest_input);
        }
    }

    /// Goes on from the states of the stage that an edit replaces.
    pub(crate) fn carry(&mut self, from: &TubeStage) {
        self.charge = from.charge;
        self.cathode_rise = from.cathode_rise;
        self.last = from.last;
    }

    /// Back to rest.
    pub(crate) fn reset(&mut self) {
        self.charge = 0.0;
        self.cathode_rise = 0.0;
        self.last = self.table.curve.reached(self.rest_input);
    }

    /// Where the tube was at the last sample.
    #[cfg(test)]
    pub(crate) fn state(&self) -> StageState {
        let current = self.table.curve.value(self.last.input);
        let grid = self.last.input + self.rest.cathode_volts;
        if current < SHUT_SHARE * self.rest_current {
            StageState::Shut
        } else if grid > self.rest.conducts_over {
            StageState::Conducting
        } else {
            StageState::Working
        }
    }

    /// How far the grid's rest has moved, in volts.
    #[cfg(test)]
    pub(crate) fn rest_moved(&self) -> f64 {
        -self.charge
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{decibels, sine, RATE, SECOND, TENTH_SECOND};

    /// A source without resistance or capacitor.
    const DIRECT: GridSource = GridSource { ohms: 1.0, coupling: None };

    /// The three stages of the design's table: one with a capacitor beside its cathode's 2.7 kilohms, one of 820 ohms
    /// and one of 10 kilohms with none.
    const FULL_STAGE: StageParts = StageParts {
        plate_ohms: 100_000.0,
        cathode_ohms: 2_700.0,
        cathode_farads: Some(0.68e-6),
        supply_volts: 300.0,
    };
    const HOT_STAGE: StageParts =
        StageParts { cathode_ohms: 820.0, cathode_farads: None, ..FULL_STAGE };
    const COLD_STAGE: StageParts =
        StageParts { cathode_ohms: 10_000.0, cathode_farads: None, ..FULL_STAGE };

    /// What the design works out of a stage: the current and the plate's volts at rest, the gain, the volts over rest at
    /// which the grid conducts, and how far the plate can fall and rise.
    struct WorkedStage {
        parts: StageParts,
        current: f64,
        plate_volts: f64,
        gain: f64,
        conducts: f64,
        falls: f64,
        rises: f64,
    }
    const WORKED_STAGES: [WorkedStage; 3] = [
        WorkedStage {
            parts: FULL_STAGE,
            current: 0.71e-3,
            plate_volts: 229.0,
            gain: 55.0,
            conducts: 1.91,
            falls: 125.0,
            rises: 71.0,
        },
        WorkedStage {
            parts: HOT_STAGE,
            current: 1.25e-3,
            plate_volts: 175.0,
            gain: 43.0,
            conducts: 1.61,
            falls: 71.0,
            rises: 125.0,
        },
        WorkedStage {
            parts: COLD_STAGE,
            current: 0.28e-3,
            plate_volts: 272.0,
            gain: 7.8,
            conducts: 18.4,
            falls: 156.0,
            rises: 28.0,
        },
    ];

    /// Each stage with the ohms that are before its grid in the amplifier, and the peaks in volts that it is played at.
    const PLAYED_STAGES: [(StageParts, f64, [f64; 3]); 3] = [
        (FULL_STAGE, 64_000.0, [0.1, 0.6, 2.0]),
        (COLD_STAGE, 320_000.0, [0.3, 3.0, 15.0]),
        (HOT_STAGE, 235_000.0, [0.3, 2.0, 12.0]),
    ];
    /// A grid behind a capacitor of 22 nanofarads that leaks through 1 megohm, and the time that this takes.
    const COUPLED: GridSource = GridSource {
        ohms: 68_000.0,
        coupling: Some(Coupling { farads: 22e-9, ohms: 1e6, share: 1.0 }),
    };
    const LEAK_SECONDS: f64 = 0.022;

    /// A stage of the parts whose capacitors stay at rest, so that it is a plain curve.
    fn stage_at_rest(parts: &StageParts, source: &GridSource) -> TubeStage {
        let mut stage = TubeStage::new(parts, source, RATE);
        stage.charge_steps.volts_an_ampere = 0.0;
        stage.cathode_steps.volts_an_ampere = 0.0;
        stage
    }

    /// The design's worked table of stages at 300 volts (B.2), each value within 2%, and where the table gives fewer
    /// digits than that, within one of its last digit.
    #[test]
    fn each_stage_rests_and_amplifies_as_worked() {
        let (near, far_under_rest) = (0.02, -20.0);
        let (ampere_digit, gain_digit, grid_digit, fall_digit) = (0.01e-3, 0.1, 0.01, 2.0);
        let is_near = |found: f64, expected: f64, digit: f64| {
            (found - expected).abs() <= (near * expected).max(digit)
        };
        for worked in &WORKED_STAGES {
            let mut played = stage_at_rest(&worked.parts, &DIRECT);
            let (current, resting) = (played.rest_current, played.rest);
            let rest = worked.parts.supply_volts - current * worked.parts.plate_ohms;
            assert!(is_near(current, worked.current, ampere_digit), "{current}");
            assert!(is_near(rest, worked.plate_volts, 1.0), "{rest} V");
            assert!(is_near(resting.gain, worked.gain, gain_digit), "{resting:?}");
            assert!(is_near(resting.conducts_over, worked.conducts, grid_digit), "{resting:?}");
            let mut settled = |volts: f64| {
                played.process(volts, 1.0);
                played.process(volts, 1.0)
            };
            let (low, high) = (settled(worked.conducts), settled(far_under_rest));
            assert!(is_near(-low, worked.falls, fall_digit), "falls {low} V, not {}", worked.falls);
            assert!(is_near(high, worked.rises, 1.0), "rises {high} V, not {}", worked.rises);
        }
    }

    /// A capacitor beside the cathode gives the highs a stage's whole gain and the lows less (B.2: 55 and 22).
    #[test]
    fn a_cathodes_capacitor_leaves_the_lows_less_gain() {
        let (quiet, near) = (0.001, 0.05);
        let gains = [(5.0, 22.0), (3_000.0, 55.0)];
        for (hertz, gain) in gains {
            let mut played = TubeStage::new(&FULL_STAGE, &DIRECT, RATE);
            let out = (0..SECOND).map(|place| played.process(sine(hertz, quiet, place), 1.0));
            let largest = out.skip(SECOND / 2).fold(0.0_f64, |most, volts| most.max(volts.abs()));
            assert!((largest / quiet / gain - 1.0).abs() < near, "{hertz} Hz: {}", largest / quiet);
        }
    }

    /// A loud burst moves the grid's rest down, and it returns in the time of the capacitor and its leak: 22 nanofarads
    /// through 1 megohm are 22 milliseconds, after which 37% is left.
    #[test]
    fn a_loud_burst_moves_the_rest_which_returns_in_its_own_time() {
        let (hertz, loud, near) = (220.0, 10.0, 0.01);
        let mut stage = TubeStage::new(&HOT_STAGE, &COUPLED, RATE);
        for place in 0..TENTH_SECOND {
            stage.process(sine(hertz, loud, place), 1.0);
        }
        let moved = stage.rest_moved();
        assert!(moved < -1.0, "{moved} V");
        for _ in 0..(LEAK_SECONDS * RATE) as usize {
            stage.process(0.0, 1.0);
        }
        let left = stage.rest_moved() / moved;
        assert!((left - (-1.0_f64).exp()).abs() < near, "{left}");
    }

    /// At rest a stage gives exactly nothing.
    #[test]
    fn a_stage_at_rest_is_silent() {
        let mut stage = TubeStage::new(&FULL_STAGE, &DIRECT, RATE);
        assert!((0..SECOND).all(|_| stage.process(0.0, 1.0) == 0.0));
        assert_eq!(stage.state(), StageState::Working);
    }

    /// With its supply fallen by the most that it does, 6%, a stage is as loud as the tube's equation makes it there,
    /// within a fifth of a decibel, played softly, up to its limits and as far over them as it is in the amplifier, and
    /// through the ohms that are before its grid there.
    #[test]
    fn a_fallen_supply_plays_as_the_equation_does() {
        let (hertz, share, most) = (100.0, 0.94, 0.2);
        let loudness = |wave: &[f64]| {
            let mean = wave.iter().sum::<f64>() / wave.len() as f64;
            let square: f64 = wave.iter().map(|volts| (volts - mean) * (volts - mean)).sum();
            decibels((square / wave.len() as f64).sqrt())
        };
        for (stage, ohms, peaks) in PLAYED_STAGES {
            let mut played = stage_at_rest(&stage, &GridSource { ohms, coupling: None });
            let cathode = played.rest.cathode_volts;
            let line = stage.line(stage.supply_volts * share - cathode);
            for peak in peaks {
                let tone = |place: usize| sine(hertz, peak, place);
                let found: Vec<f64> =
                    (0..TENTH_SECOND).map(|place| played.process(tone(place), share)).collect();
                let solved: Vec<f64> = (0..TENTH_SECOND)
                    .map(|place| played.grid.driven(tone(place)).volts - cathode)
                    .map(|grid| -line.current(grid, played.rest_current) * stage.plate_ohms)
                    .collect();
                let apart = loudness(&found) - loudness(&solved);
                println!("{} ohms, {peak} V: {apart:.3} dB", stage.cathode_ohms);
                assert!(apart.abs() < most, "{} ohms, {peak} V: {apart:.2} dB", stage.cathode_ohms);
            }
        }
    }
}
