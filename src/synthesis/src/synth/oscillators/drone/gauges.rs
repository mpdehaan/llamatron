// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drone's gauges as a sounding voice reads them: each at its setting, moved by the Mod Matrix and strayed by Drift.

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;

use super::drift::Drifted;
use super::settings::DroneOscillators;
use super::{
    BALANCE, BITE, DETUNE, DIRT, DRIFT, ENV_AMOUNT, ENV_LEAN, ENV_TIME, EVOLVE, FREQ, FREQ_HERTZ,
    GLIDE, HOWL, LEAN, MOST_DETUNE, MOST_SPREAD, PULL, PULSE_AMOUNT, RASP, RESO, SHAPE1, SHAPE2,
    SPACING, SPEED, SPREAD, SUB, SWEEP, SWEEP_SHAPE, SWELL, TALK, TANGLE,
};
use crate::dsp::{MILLISECONDS_A_SECOND, PERCENT, TWICE};
use crate::synth::oscillators::type_move;

/// Every gauge that something moves while a note sounds: first those the Mod Matrix moves, each at its place among a
/// type's moves (`OscillatorModulation::of_type`), then the times, which Drift alone moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DroneGauge {
    Shape1,
    Shape2,
    Detune,
    Balance,
    Tangle,
    Lean,
    Rasp,
    Spread,
    Pull,
    Dirt,
    Freq,
    Reso,
    Howl,
    Spacing,
    EnvAmount,
    EnvLean,
    Sub,
    Sweep,
    SweepShape,
    Evolve,
    PulseAmount,
    Swell,
    Bite,
    Talk,
    Drift,
    Glide,
    EnvTime,
    Speed,
}

/// How many gauges the Mod Matrix moves, and how many there are in all.
pub(crate) const MATRIX_GAUGES: usize = DroneGauge::Drift as usize + 1;
pub(super) const GAUGES: usize = DroneGauge::Speed as usize + 1;

/// Env time and Speed are set in tenths of a second.
const TENTHS_A_SECOND: f64 = 10.0;

/// Every gauge but Freq beside its setting and what divides the setting's number: a share's whole, or how many of a
/// time's units make a second.
static DIVIDED: [(DroneGauge, &Setting<WholeKind>, f64); GAUGES - 1] = [
    (DroneGauge::Shape1, &SHAPE1, PERCENT),
    (DroneGauge::Shape2, &SHAPE2, PERCENT),
    (DroneGauge::Detune, &DETUNE, MOST_DETUNE as f64),
    (DroneGauge::Balance, &BALANCE, PERCENT),
    (DroneGauge::Tangle, &TANGLE, PERCENT),
    (DroneGauge::Lean, &LEAN, PERCENT),
    (DroneGauge::Rasp, &RASP, PERCENT),
    (DroneGauge::Spread, &SPREAD, MOST_SPREAD as f64),
    (DroneGauge::Pull, &PULL, PERCENT),
    (DroneGauge::Dirt, &DIRT, PERCENT),
    (DroneGauge::Reso, &RESO, PERCENT),
    (DroneGauge::Howl, &HOWL, PERCENT),
    (DroneGauge::Spacing, &SPACING, PERCENT),
    (DroneGauge::EnvAmount, &ENV_AMOUNT, PERCENT),
    (DroneGauge::EnvLean, &ENV_LEAN, PERCENT),
    (DroneGauge::Sub, &SUB, PERCENT),
    (DroneGauge::Sweep, &SWEEP, PERCENT),
    (DroneGauge::SweepShape, &SWEEP_SHAPE, PERCENT),
    (DroneGauge::Evolve, &EVOLVE, PERCENT),
    (DroneGauge::PulseAmount, &PULSE_AMOUNT, PERCENT),
    (DroneGauge::Swell, &SWELL, PERCENT),
    (DroneGauge::Bite, &BITE, PERCENT),
    (DroneGauge::Talk, &TALK, PERCENT),
    (DroneGauge::Drift, &DRIFT, PERCENT),
    (DroneGauge::Glide, &GLIDE, MILLISECONDS_A_SECOND),
    (DroneGauge::EnvTime, &ENV_TIME, TENTHS_A_SECOND),
    (DroneGauge::Speed, &SPEED, TENTHS_A_SECOND),
];

/// How many octaves Freq's whole range spans.
pub(super) fn freq_range_octaves() -> f64 {
    (FREQ_HERTZ.1 as f64 / FREQ_HERTZ.0 as f64).log2()
}

/// Where the settings put every gauge: a share of its range from 0 to 1, or from -1 to 1 for one that goes either way,
/// Freq's of its octaves; and a time in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct GaugeValues([f64; GAUGES]);

impl GaugeValues {
    pub(super) fn new(settings: &DroneOscillators) -> GaugeValues {
        let mut values = [0.0; GAUGES];
        for (gauge, setting, divisor) in &DIVIDED {
            values[*gauge as usize] = settings.get(setting) as f64 / divisor;
        }
        let freq = settings.get(&FREQ) as f64 / FREQ_HERTZ.0 as f64;
        values[DroneGauge::Freq as usize] = freq.log2() / freq_range_octaves();
        GaugeValues(values)
    }
}

/// The gauges over a span: where the settings put them, the Mod Matrix's moves, each a share of a gauge's whole range,
/// and where Drift stands.
pub(super) struct DroneGauges<'a> {
    pub(super) values: &'a GaugeValues,
    pub(super) of_type: &'a [f64; type_move::COUNT],
    pub(super) drifted: Drifted,
}

impl DroneGauges<'_> {
    /// A share from 0 to 1.
    pub(super) fn share(&self, gauge: DroneGauge) -> f64 {
        self.moved(gauge, 1.0).clamp(0.0, 1.0)
    }

    /// A share either way, from -1 to 1, whose whole range runs from full one way to full the other.
    pub(super) fn signed_share(&self, gauge: DroneGauge) -> f64 {
        self.moved(gauge, TWICE).clamp(-1.0, 1.0)
    }

    /// Freq in octaves above its lowest, moved past either end of its range where the moves ask it, as the sweep moves
    /// it.
    pub(super) fn freq_octaves(&self) -> f64 {
        let place = DroneGauge::Freq as usize;
        let share = self.values.0[place] + self.of_type[place];
        (share + self.drifted.gauge(DroneGauge::Freq)) * freq_range_octaves()
    }

    /// A gauge moved over a range, never strayed by more than itself, so that a gauge at none stays at none and what it
    /// adds stays out of the sound.
    fn moved(&self, gauge: DroneGauge, range: f64) -> f64 {
        let moved = self.values.0[gauge as usize] + range * self.of_type[gauge as usize];
        moved + (range * self.drifted.gauge(gauge)).clamp(-moved.abs(), moved.abs())
    }

    /// A time in seconds strayed by its gauge's share of itself, as a timing part's tolerance moves it: a share of a
    /// time's whole range would move a short time by more than its length.
    pub(super) fn time(&self, gauge: DroneGauge) -> f64 {
        self.values.0[gauge as usize] * (1.0 + self.drifted.gauge(gauge))
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::editing::described::HasLayout;
    use llamatron_core::editing::settings::Settings;

    use super::super::drift::{DriftReach, DriftState, DriftUnit};
    use super::super::settings::DroneTuning;
    use super::super::swarm::{Swarm, FEWEST_VOICES};
    use super::*;

    const INSTRUMENT: u64 = 1;
    const NOTE_DRAW: f64 = 0.37;
    /// When the gauges are read, seconds into a note, and full Drift.
    const READ_AT: f64 = 7.3;
    const FULL_DRIFT: f64 = 1.0;
    /// A gauge half up, in percent and as a share.
    const HALF_PERCENT: i64 = 50;
    const HALF_SHARE: f64 = 0.5;

    /// Where Drift stands at a moment of a note.
    fn drifted(drift: f64) -> Drifted {
        let unit = DriftUnit::seeded(INSTRUMENT);
        let mut state = DriftState::default();
        state.begin(unit.note_seed(NOTE_DRAW));
        let swarm = Swarm::new(FEWEST_VOICES, DroneTuning::Unison, 0.0);
        state.drifted(READ_AT, DriftReach::new(drift, &swarm), &unit)
    }

    /// Drift moves a gauge that is up and leaves one at none where it is, so that a stage turned off stays out of the
    /// sound.
    #[test]
    fn drift_moves_a_gauge_that_is_up_and_leaves_one_at_none() {
        let mut settings = DroneOscillators::of(Settings::default());
        let bends = |settings: &DroneOscillators, drift: f64| {
            let (values, of_type) = (GaugeValues::new(settings), [0.0; type_move::COUNT]);
            let gauges =
                DroneGauges { values: &values, of_type: &of_type, drifted: drifted(drift) };
            gauges.share(DroneGauge::Tangle)
        };
        assert_eq!(bends(&settings, FULL_DRIFT), 0.0);
        assert!(settings.set(&TANGLE, Some(HALF_PERCENT)).is_ok());
        assert_eq!(bends(&settings, 0.0), HALF_SHARE);
        assert_ne!(bends(&settings, FULL_DRIFT), HALF_SHARE);
    }
}
