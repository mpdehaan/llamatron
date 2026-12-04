// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Program EQ's passive network as a wave digital filter: one loop from the input through the high boost's
//! divider, the high cut's divider beside the low cut and the load, and the low boost in the ground return, the output
//! taken across the load's lower resistor and the low boost.
//!
//! The loop, from the input, as the tree of joins under it:
//!
//! ```text
//! loop       = series(upper, low boost)
//! upper      = series(high boost, middle)
//! high boost = series(boost top, parallel(tank, boost bottom))
//! tank       = series(series(tank capacitor, tank inductor), bandwidth)
//! middle     = parallel(high cut, low cut and load)
//! high cut   = series(cut top, parallel(cut bottom, series(shelf capacitor, shelf resistor)))
//! low cut and load = series(parallel(low cut capacitor, low cut), series(load top, load bottom))
//! low boost  = parallel(low boost resistor, low boost capacitor)
//! ```
//!
//! The circuit, its values and its tree follow EQP-WDF-1A by Alberto Barrera (GPL-3.0).
// The circuit, its component values and its tree follow EQP-WDF-1A by Alberto Barrera (GPL-3.0), its 91 ohm shelf
// resistor connected as that project's prototype has it; our own implementation.

use super::adaptors::{Parallel, Reactance, Series};

/// The load the network drives, in ohms: its upper and lower resistors, the output across the lower.
pub(super) const LOAD_TOP_OHMS: f64 = 1_000.0;
pub(super) const LOAD_BOTTOM_OHMS: f64 = 10_000.0;
/// The resistor in series with the shelf's capacitor, in ohms.
const SHELF_SERIES_OHMS: f64 = 91.0;

/// The network's parts that the knobs and the frequency steps set: resistances in ohms, capacitances in farads and the
/// inductance in henries.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Circuit {
    pub(super) boost_top: f64,
    pub(super) boost_bottom: f64,
    pub(super) bandwidth: f64,
    pub(super) tank_capacitor: f64,
    pub(super) tank_inductor: f64,
    pub(super) cut_top: f64,
    pub(super) cut_bottom: f64,
    pub(super) shelf_capacitor: f64,
    pub(super) low_cut: f64,
    pub(super) low_cut_capacitor: f64,
    pub(super) low_boost: f64,
    pub(super) low_boost_capacitor: f64,
}

/// The network's joins and its five reactive parts.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Network {
    tank_pair: Series,
    tank: Series,
    boost_shunt: Parallel,
    high_boost: Series,
    shelf: Series,
    cut_shunt: Parallel,
    high_cut: Series,
    low_cut: Parallel,
    load: Series,
    low_cut_and_load: Series,
    middle: Parallel,
    upper: Series,
    low_boost: Parallel,
    whole: Series,
    tank_capacitor: Reactance,
    tank_inductor: Reactance,
    shelf_capacitor: Reactance,
    low_cut_capacitor: Reactance,
    low_boost_capacitor: Reactance,
}

/// The waves each join sent up in a sample, which its down pass reads again.
struct Sent {
    tank_capacitor: f64,
    tank_inductor: f64,
    tank_pair: f64,
    tank: f64,
    boost_shunt: f64,
    high_boost: f64,
    shelf_capacitor: f64,
    shelf: f64,
    cut_shunt: f64,
    high_cut: f64,
    low_cut_capacitor: f64,
    low_cut: f64,
    low_cut_and_load: f64,
    middle: f64,
    upper: f64,
    low_boost_capacitor: f64,
    low_boost: f64,
}

impl Network {
    /// Set every join for the circuit's parts, at a sample rate, from the leaves up.
    pub(super) fn set(&mut self, circuit: &Circuit, rate: f64) {
        let tank_pair = self.tank_pair.set(
            Reactance::capacitor_resistance(circuit.tank_capacitor, rate),
            Reactance::inductor_resistance(circuit.tank_inductor, rate),
        );
        let tank = self.tank.set(tank_pair, circuit.bandwidth);
        let boost_shunt = self.boost_shunt.set(tank, circuit.boost_bottom);
        let high_boost = self.high_boost.set(circuit.boost_top, boost_shunt);
        let shelf = self.shelf.set(
            Reactance::capacitor_resistance(circuit.shelf_capacitor, rate),
            SHELF_SERIES_OHMS,
        );
        let cut_shunt = self.cut_shunt.set(circuit.cut_bottom, shelf);
        let high_cut = self.high_cut.set(circuit.cut_top, cut_shunt);
        let low_cut = self.low_cut.set(
            Reactance::capacitor_resistance(circuit.low_cut_capacitor, rate),
            circuit.low_cut,
        );
        let load = self.load.set(LOAD_TOP_OHMS, LOAD_BOTTOM_OHMS);
        let low_cut_and_load = self.low_cut_and_load.set(low_cut, load);
        let middle = self.middle.set(high_cut, low_cut_and_load);
        let upper = self.upper.set(high_boost, middle);
        let low_boost = self.low_boost.set(
            circuit.low_boost,
            Reactance::capacitor_resistance(circuit.low_boost_capacitor, rate),
        );
        self.whole.set(upper, low_boost);
    }

    /// One sample of the input's voltage through the network, giving the voltage at its output.
    #[inline]
    pub(super) fn process(&mut self, input: f64) -> f64 {
        let sent = self.send_up();
        let into_whole = 2.0 * input - Series::up(sent.upper, sent.low_boost);
        let whole = self.whole.down(into_whole, sent.upper, sent.low_boost);
        let low_boost_voltage = (whole.second + sent.low_boost) / 2.0;
        let low_boost = Parallel::down(whole.second, sent.low_boost, 0.0, sent.low_boost_capacitor);
        self.low_boost_capacitor.take(low_boost.second);
        let upper = self.upper.down(whole.first, sent.high_boost, sent.middle);
        let middle = Parallel::down(
            upper.second,
            sent.middle,
            sent.high_cut,
            sent.low_cut_and_load,
        );
        let load_bottom_voltage = self.send_down_low_side(middle.second, &sent);
        self.send_down_high_cut(middle.first, &sent);
        self.send_down_high_boost(upper.first, &sent);
        load_bottom_voltage - low_boost_voltage
    }

    /// Every join's wave up, from the reactive parts' memories.
    #[inline]
    fn send_up(&self) -> Sent {
        let tank_capacitor = self.tank_capacitor.capacitor_wave();
        let tank_inductor = self.tank_inductor.inductor_wave();
        let tank_pair = Series::up(tank_capacitor, tank_inductor);
        let tank = Series::up(tank_pair, 0.0);
        let boost_shunt = self.boost_shunt.up(tank, 0.0);
        let high_boost = Series::up(0.0, boost_shunt);
        let shelf_capacitor = self.shelf_capacitor.capacitor_wave();
        let shelf = Series::up(shelf_capacitor, 0.0);
        let cut_shunt = self.cut_shunt.up(0.0, shelf);
        let high_cut = Series::up(0.0, cut_shunt);
        let low_cut_capacitor = self.low_cut_capacitor.capacitor_wave();
        let low_cut = self.low_cut.up(low_cut_capacitor, 0.0);
        let low_cut_and_load = Series::up(low_cut, 0.0);
        let middle = self.middle.up(high_cut, low_cut_and_load);
        let upper = Series::up(high_boost, middle);
        let low_boost_capacitor = self.low_boost_capacitor.capacitor_wave();
        let low_boost = self.low_boost.up(0.0, low_boost_capacitor);
        Sent {
            tank_capacitor,
            tank_inductor,
            tank_pair,
            tank,
            boost_shunt,
            high_boost,
            shelf_capacitor,
            shelf,
            cut_shunt,
            high_cut,
            low_cut_capacitor,
            low_cut,
            low_cut_and_load,
            middle,
            upper,
            low_boost_capacitor,
            low_boost,
        }
    }

    /// The waves down through the low cut and the load, giving the voltage across the load's lower resistor.
    #[inline]
    fn send_down_low_side(&mut self, wave: f64, sent: &Sent) -> f64 {
        let low_cut_and_load = self.low_cut_and_load.down(wave, sent.low_cut, 0.0);
        let low_cut = Parallel::down(
            low_cut_and_load.first,
            sent.low_cut,
            sent.low_cut_capacitor,
            0.0,
        );
        self.low_cut_capacitor.take(low_cut.first);
        let load = self.load.down(low_cut_and_load.second, 0.0, 0.0);
        load.second / 2.0
    }

    /// The waves down through the high cut's divider to the shelf's capacitor.
    #[inline]
    fn send_down_high_cut(&mut self, wave: f64, sent: &Sent) {
        let high_cut = self.high_cut.down(wave, 0.0, sent.cut_shunt);
        let cut_shunt = Parallel::down(high_cut.second, sent.cut_shunt, 0.0, sent.shelf);
        let shelf = self.shelf.down(cut_shunt.second, sent.shelf_capacitor, 0.0);
        self.shelf_capacitor.take(shelf.first);
    }

    /// The waves down through the high boost's divider to the tank's capacitor and inductor.
    #[inline]
    fn send_down_high_boost(&mut self, wave: f64, sent: &Sent) {
        let high_boost = self.high_boost.down(wave, 0.0, sent.boost_shunt);
        let boost_shunt = Parallel::down(high_boost.second, sent.boost_shunt, sent.tank, 0.0);
        let tank = self.tank.down(boost_shunt.first, sent.tank_pair, 0.0);
        let tank_pair = self
            .tank_pair
            .down(tank.first, sent.tank_capacitor, sent.tank_inductor);
        self.tank_capacitor.take(tank_pair.first);
        self.tank_inductor.take(tank_pair.second);
    }

    /// Back to rest.
    pub(super) fn reset(&mut self) {
        self.tank_capacitor.reset();
        self.tank_inductor.reset();
        self.shelf_capacitor.reset();
        self.low_cut_capacitor.reset();
        self.low_boost_capacitor.reset();
    }
}
