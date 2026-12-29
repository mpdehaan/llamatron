// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The power stage: the phase splitter, the two sides of the output, the feedback around them and the speaker's load.
//!
//! The splitter gives each side of the output the sound, one of them upside down. Each side's current follows Child's
//! law, so that the two together are nearly clean while both conduct. A side whose grid conducts charges the capacitor
//! before it and rests nearer to shut for a while. The output is a source of current whose volts follow the speaker's
//! impedance, and the feedback takes a part of those volts from the input within the same sample: one equation with one
//! unknown, which rises everywhere, solved by Newton's method in two passes. The circuit's parts and the need to solve
//! the feedback within its sample follow Jaromir Macak's thesis "Real-Time Digital Simulation of Guitar Amplifiers as
//! Audio Effects" (Brno University of Technology, 2012). Our own implementation.

use std::f64::consts::TAU;

use crate::dsp::averaged_table::{AveragedTable, TableSpan};
use crate::dsp::bass_drive::{LimitedGain, LowsAround, LowsReturn};
use crate::dsp::one_pole::OnePoleHighpass;
use crate::dsp::passive_network::{
    flushed_finite, NetworkPart, PassiveNetwork, FIRST_INNER_NODE, GROUND, INPUT, OUTPUT,
};
use crate::dsp::triode::{plate_current, ConductingGrid, GridVolts, LoadLine};
use crate::dsp::tube_stage::ChargeSteps;
use crate::dsp::{decibel_gain, Biquad, HALF, TWICE};

/// The two sides of the output.
const SIDES: usize = 2;
/// How far the splitter's table goes either way, in volts between its two grids, and its points: past its ends one of
/// its tubes is shut.
const SPLITTER_REACH: f64 = 8.0;
const SPLITTER_POINTS: usize = 129;
/// The steps by which the splitter's cathodes are solved for each point, and the first step's length in volts.
const SPLITTER_STEPS: usize = 6;
const FIRST_STEP: f64 = 0.01;
/// The exponent of Child's law is 3/2: a side's current is its volts times their root, and its slope 3/2 of the root.
const CHILD_SLOPE: f64 = 1.5;
/// How round the corner is where the plate reaches its bottom, as a share of the current there.
const PLATE_CORNER: f64 = 0.3;
/// The passes of Newton's method in a sample.
const PASSES: usize = 2;
/// The parts of the network with a speaker.
const SPEAKER_PARTS: usize = 6;
/// The nodes of the speaker's network: after its wire's resistance, and after its coil.
const AFTER_WIRE: usize = FIRST_INNER_NODE;
const AFTER_COIL: usize = FIRST_INNER_NODE + 1;

/// The values of a power stage's parts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PowerParts {
    /// The splitter's supply, the resistor at each of its plates, at its cathodes, and the one that both share.
    pub(crate) splitter_volts: f64,
    pub(crate) splitter_plate_ohms: f64,
    pub(crate) splitter_cathode_ohms: f64,
    pub(crate) splitter_tail_ohms: f64,
    /// The capacitor before each output grid, the resistor that it leaks through and the one at the grid itself.
    pub(crate) coupling_farads: f64,
    pub(crate) leak_ohms: f64,
    pub(crate) grid_ohms: f64,
    /// How far under conducting the output grids rest, in volts, and the share of that way that both sides conduct on.
    pub(crate) bias_volts: f64,
    pub(crate) both_conduct: f64,
    /// The stage's own resistance, as a multiple of the speaker's nominal one.
    pub(crate) own_ohms: f64,
    pub(crate) feedback_decibels: f64,
    /// The feedback's lower resistor and the capacitor by which Presence takes its highs away.
    pub(crate) presence_ohms: f64,
    pub(crate) presence_farads: f64,
    /// The band of the output transformer, in hertz.
    pub(crate) lowest_hertz: f64,
    pub(crate) highest_hertz: f64,
    /// The peak of a low tone at the stage's input at which the output is limited, in volts.
    pub(crate) limited_at_volts: f64,
}

/// A speaker as a load, its resistances as multiples of its nominal one: the resonance in its box, how high the
/// impedance is there and how narrow, and where its coil doubles the impedance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SpeakerLoad {
    pub(crate) resonance_hertz: f64,
    pub(crate) resonance_ohms: f64,
    pub(crate) resonance_q: f64,
    pub(crate) doubled_at_hertz: f64,
}

/// The network of the stage's own resistance with a speaker behind it, or with a plain resistor.
fn load_network(own_ohms: f64, speaker: Option<&SpeakerLoad>, rate: f64) -> PassiveNetwork {
    let Some(speaker) = speaker else {
        let own = NetworkPart::resistor(own_ohms, [INPUT, OUTPUT]);
        return PassiveNetwork::new(&[own, NetworkPart::resistor(1.0, [OUTPUT, GROUND])], rate);
    };
    PassiveNetwork::new(&speaker_parts(own_ohms, speaker), rate)
}

/// The parts of the network with a speaker behind the stage's own resistance.
fn speaker_parts(own_ohms: f64, speaker: &SpeakerLoad) -> [NetworkPart; SPEAKER_PARTS] {
    let own = NetworkPart::resistor(own_ohms, [INPUT, OUTPUT]);
    let turn = TAU * speaker.resonance_hertz;
    let (ohms, quality) = (speaker.resonance_ohms - 1.0, speaker.resonance_q);
    // A resistor of 1 and a coil are 2 together where the coil's square is 2 squared less 1.
    let coil = (TWICE * TWICE - 1.0).sqrt() / (TAU * speaker.doubled_at_hertz);
    [
        own,
        NetworkPart::resistor(1.0, [OUTPUT, AFTER_WIRE]),
        NetworkPart::inductor(coil, [AFTER_WIRE, AFTER_COIL]),
        NetworkPart::resistor(ohms, [AFTER_COIL, GROUND]),
        NetworkPart::capacitor(quality / (ohms * turn), [AFTER_COIL, GROUND]),
        NetworkPart::inductor(ohms / (quality * turn), [AFTER_COIL, GROUND]),
    ]
}

/// The splitter: two equal tubes that share the resistors under their cathodes, its volts measured from the ground.
struct Splitter {
    /// The volts of its grids and of its cathodes at rest.
    grid_volts: f64,
    cathode_volts: f64,
    /// What both cathodes' current goes through, and what each plate works into for the sound: its own resistor beside
    /// the next grid's.
    shared_ohms: f64,
    load_ohms: f64,
    /// Where the plates' line for the sound begins, and each tube's current at rest.
    line_volts: f64,
    rest_current: f64,
    output_ohms: f64,
}

impl Splitter {
    fn new(parts: &PowerParts) -> Splitter {
        let plate = parts.splitter_plate_ohms;
        let (cathodes, tail) = (parts.splitter_cathode_ohms, parts.splitter_tail_ohms);
        // Each of the two tubes sees the resistors that they share doubled.
        let rest = LoadLine {
            supply_volts: parts.splitter_volts,
            plate_ohms: plate + TWICE * tail,
            cathode_ohms: TWICE * cathodes,
        };
        let current = rest.current(0.0, 0.0);
        let shared_ohms = cathodes + tail;
        let (cathode_volts, grid_volts) = (TWICE * current * shared_ohms, TWICE * current * tail);
        let load_ohms = (plate.recip() + parts.leak_ohms.recip()).recip();
        let plate_volts = parts.splitter_volts - current * plate;
        let near = plate_current(grid_volts - cathode_volts, plate_volts - cathode_volts);
        Splitter {
            grid_volts,
            cathode_volts,
            shared_ohms,
            load_ohms,
            line_volts: plate_volts + current * load_ohms,
            rest_current: current,
            // The other tube's cathode is in the way of each plate, which doubles the tube's own resistance.
            output_ohms: (plate.recip() + near.by_plate * HALF).recip(),
        }
    }

    /// Both tubes' currents with one grid moved up and the other down by some volts and the cathodes at others.
    fn currents(&self, input: f64, cathode: f64, guesses: [f64; SIDES]) -> [f64; SIDES] {
        let line = LoadLine {
            supply_volts: self.line_volts - cathode,
            plate_ohms: self.load_ohms,
            cathode_ohms: 0.0,
        };
        let grid = self.grid_volts - cathode;
        [line.current(grid + input, guesses[0]), line.current(grid - input, guesses[1])]
    }

    /// Both tubes' currents once the cathodes have settled for some volts at the grids, from a neighbour's result: the
    /// secant method on the cathodes' volts, which are moved to where they settle.
    fn settled(&self, input: f64, cathode: &mut f64, guesses: [f64; SIDES]) -> [f64; SIDES] {
        let over = |currents: [f64; SIDES], cathode: f64| {
            currents[0] + currents[1] - cathode / self.shared_ohms
        };
        let mut currents = self.currents(input, *cathode, guesses);
        let (mut last, mut last_over) = (*cathode, over(currents, *cathode));
        *cathode += FIRST_STEP;
        for _ in 0..SPLITTER_STEPS {
            currents = self.currents(input, *cathode, currents);
            let next_over = over(currents, *cathode);
            if next_over == last_over {
                break;
            }
            let steep = (next_over - last_over) / (*cathode - last);
            (last, last_over) = (*cathode, next_over);
            *cathode -= next_over / steep;
        }
        currents
    }

    /// The volts that the splitter sends each output grid, one of them upside down, by the volts between its own two.
    fn table(&self) -> AveragedTable {
        let span =
            TableSpan { lowest: -SPLITTER_REACH, highest: SPLITTER_REACH, points: SPLITTER_POINTS };
        let mut values = vec![0.0; SPLITTER_POINTS];
        let (mut cathode, mut currents) = (self.cathode_volts, [self.rest_current; SIDES]);
        for point in SPLITTER_POINTS / 2 + 1..SPLITTER_POINTS {
            currents = self.settled(span.input(point) * HALF, &mut cathode, currents);
            values[point] = (currents[0] - currents[1]) * self.load_ohms * HALF;
            values[SPLITTER_POINTS - 1 - point] = -values[point];
        }
        AveragedTable::new(span, &values)
    }
}

/// What the output gives for the volts at the splitter: its current as a share of the most, how steep that is, both
/// sides' currents together, and each side's grid.
#[derive(Clone, Copy)]
struct OutputCurrent {
    share: f64,
    slope: f64,
    drawn: f64,
    grids: [GridVolts; SIDES],
}

/// What the output would make of the volts at its input if nothing in it bent, with the same speaker and the same
/// feedback, so that the lows that go around the tubes meet what came through them in phase.
struct UnbentOutput {
    /// What the volts at the output's input are multiplied by before the load.
    slope: f64,
    feedback: f64,
    load: PassiveNetwork,
    /// How much of the volts and how much of what the load stores is the level within its own sample.
    from_volts: f64,
    from_stored: f64,
}

impl UnbentOutput {
    fn new(slope: f64, feedback: f64, load: PassiveNetwork) -> UnbentOutput {
        let direct = load.direct_share() * slope;
        let from_stored = (1.0 + direct * feedback).recip();
        UnbentOutput { slope, feedback, load, from_volts: direct * from_stored, from_stored }
    }

    /// One sample in volts to the level at the speaker.
    #[inline]
    fn process(&mut self, volts: f64) -> f64 {
        let level = self.from_volts * volts + self.from_stored * self.load.stored_output();
        self.load.store(self.slope * (volts - self.feedback * level));
        level
    }
}

/// The power stage as it plays, at the fast rate.
pub(crate) struct PowerStage {
    /// Bass drive's way around the tubes, and what the lows meet there.
    lows: LowsAround,
    unbent: UnbentOutput,
    lows_return: LowsReturn,
    splitter: AveragedTable,
    /// The splitter's value at rest, which its table gives to within its rounding.
    splitter_rest: f64,
    grid: ConductingGrid,
    /// How far over shut a side rests, in volts, and what a side's volts to the 3/2 are multiplied by.
    shut_volts: f64,
    current_scale: f64,
    charge_steps: ChargeSteps,
    /// How far each side's rest has moved, in volts.
    charges: [f64; SIDES],
    load: PassiveNetwork,
    /// What the output's share is multiplied by before the load, so that the middle of the band has a level of 1.
    load_scale: f64,
    feedback: f64,
    presence: f64,
    presence_filter: PassiveNetwork,
    low_cut: OnePoleHighpass,
    high_cut: Biquad,
    last_input: f64,
    drawn: f64,
    drawn_at_rest: f64,
}

impl PowerStage {
    /// The stage of the parts with a speaker, or with a plain resistor, at a rate and at rest.
    pub(crate) fn new(
        parts: &PowerParts,
        speaker: Option<&SpeakerLoad>,
        presence: f64,
        rate: f64,
    ) -> PowerStage {
        let splitter = Splitter::new(parts);
        let table = splitter.table();
        let source = splitter.output_ohms;
        let shut_volts = parts.both_conduct * parts.bias_volts;
        let most_volts = parts.bias_volts + shut_volts;
        let through = parts.leak_ohms / (source + parts.leak_ohms);
        let each_second = parts.coupling_farads * rate;
        let load_scale = 1.0 + parts.own_ohms;
        let mut stage = PowerStage {
            lows: LowsAround::new(
                &LimitedGain { gain: 1.0, limited_at: parts.limited_at_volts },
                rate,
            ),
            unbent: UnbentOutput::new(0.0, 0.0, load_network(parts.own_ohms, speaker, rate)),
            lows_return: LowsReturn::default(),
            splitter_rest: table.value(0.0),
            splitter: table,
            grid: ConductingGrid::new(parts.bias_volts, source * through + parts.grid_ohms),
            shut_volts,
            current_scale: (most_volts * most_volts.sqrt()).recip(),
            charge_steps: ChargeSteps {
                volts_an_ampere: through * through / each_second,
                leak: ((source + parts.leak_ohms) * each_second).recip(),
            },
            charges: [0.0; SIDES],
            load: load_network(parts.own_ohms, speaker, rate),
            load_scale,
            feedback: 0.0,
            presence,
            presence_filter: PassiveNetwork::new(
                &[
                    NetworkPart::capacitor(parts.presence_farads, [INPUT, OUTPUT]),
                    NetworkPart::resistor(parts.presence_ohms, [OUTPUT, GROUND]),
                ],
                rate,
            ),
            low_cut: OnePoleHighpass::new(parts.lowest_hertz, rate),
            high_cut: Biquad::first_order_low_pass(parts.highest_hertz, rate),
            last_input: 0.0,
            drawn: 0.0,
            drawn_at_rest: 0.0,
        };
        let rest = stage.output(0.0, 1.0);
        stage.drawn_at_rest = rest.drawn;
        stage.feedback = decibel_gain(parts.feedback_decibels) / (rest.slope * load_scale);
        stage.unbent = UnbentOutput::new(rest.slope * load_scale, stage.feedback, stage.load);
        stage
    }

    /// Sets how much of the feedback's highs is taken away, from 0 to 1.
    pub(crate) fn set_presence(&mut self, presence: f64) {
        self.presence = presence;
    }

    /// Moves Bass drive to a place from 0 to 1, where all of the lows go through the tubes.
    pub(crate) fn set_bass_drive(&mut self, drive: f64) {
        self.lows.set_drive(drive);
    }

    /// The output's current for the volts at the splitter, its plates' bottom at a share of where it is at rest.
    #[inline]
    fn output(&self, input: f64, bottom: f64) -> OutputCurrent {
        let (volts, steep) = self.splitter.value_and_slope(input);
        let volts = volts - self.splitter_rest;
        let [first, second] = [volts - self.charges[0], -volts - self.charges[1]];
        let grids = [self.grid.driven(first), self.grid.driven(second)];
        let [(up, up_slope), (down, down_slope)] = grids.map(|grid| {
            let over = (grid.volts + self.shut_volts).max(0.0);
            let root = over.sqrt() * self.current_scale;
            (over * root, CHILD_SLOPE * root * grid.slope)
        });
        let current = up - down;
        let corner = PLATE_CORNER * bottom;
        let above = rounded_distance(current + bottom, corner);
        let below = rounded_distance(current - bottom, corner);
        let slope = HALF * ((current + bottom) / above - (current - bottom) / below);
        OutputCurrent {
            share: HALF * (above - below),
            slope: slope * steep * (up_slope + down_slope),
            drawn: up + down,
            grids,
        }
    }

    /// One sample: the volts of the sound at the stage's input to the level at the speaker, 1 where the stage is full.
    #[inline]
    pub(crate) fn process(&mut self, volts: f64, bottom: f64) -> f64 {
        let mut split = self.lows.process(volts);
        split.around = self.unbent.process(split.around);
        let volts = split.through;
        // The level follows from the output's current by `direct` and what the load stores, and the feedback from the
        // level by `returned` and what Presence's filter stores.
        let direct = self.load.direct_share() * self.load_scale;
        let stored = self.load.stored_output();
        let returned = self.feedback * (1.0 - self.presence * self.presence_filter.direct_share());
        let taken = self.feedback * self.presence * self.presence_filter.stored_output();
        let steady = volts - returned * stored + taken;
        let loop_gain = returned * direct;
        let mut input = self.last_input;
        let mut current = self.output(input, bottom);
        for pass in 0..PASSES {
            let over = input + loop_gain * current.share - steady;
            let step = over / (1.0 + loop_gain * current.slope);
            input = (input - step).clamp(steady - loop_gain * bottom, steady + loop_gain * bottom);
            if pass + 1 < PASSES {
                current = self.output(input, bottom);
            } else {
                current.share -= current.slope * step;
            }
        }
        let share = current.share.clamp(-bottom, bottom);
        let level = direct * share + stored;
        self.last_input = input;
        self.load.store(share * self.load_scale);
        self.presence_filter.store(level);
        self.charge(&current.grids);
        self.drawn += current.drawn;
        let whole = self.lows_return.process(level, &split);
        self.high_cut.process(self.low_cut.process(whole))
    }

    /// Takes the grids' currents into the capacitors before them.
    #[inline]
    fn charge(&mut self, grids: &[GridVolts; SIDES]) {
        for (charge, grid) in self.charges.iter_mut().zip(grids) {
            *charge +=
                grid.amperes * self.charge_steps.volts_an_ampere - *charge * self.charge_steps.leak;
        }
    }

    /// How much more current than at rest the stage has drawn over some samples, on the mean, as a share of the most:
    /// read once after them, since it starts the next mean.
    pub(crate) fn take_drawn(&mut self, samples: usize) -> f64 {
        let mean = self.drawn / samples as f64;
        self.drawn = 0.0;
        (mean - self.drawn_at_rest) / (1.0 - self.drawn_at_rest)
    }

    /// Flushes states too small to hear, and clears each that is not a number.
    pub(crate) fn flush(&mut self) {
        self.charges = self.charges.map(flushed_finite);
        self.load.flush();
        self.unbent.load.flush();
        self.lows_return.flush();
        self.presence_filter.flush();
        self.high_cut.flush();
        self.last_input = flushed_finite(self.last_input);
        self.drawn = flushed_finite(self.drawn);
    }

    /// Goes on from the states of the stage that an edit replaces.
    pub(crate) fn carry(&mut self, from: &PowerStage) {
        self.charges = from.charges;
        self.load.carry(&from.load);
        self.lows.carry(&from.lows);
        self.unbent.load.carry(&from.unbent.load);
        self.lows_return.carry(&from.lows_return);
        self.presence_filter.carry(&from.presence_filter);
        self.low_cut.carry(&from.low_cut);
        self.high_cut.carry(&from.high_cut);
        self.last_input = from.last_input;
    }

    /// Back to rest.
    pub(crate) fn reset(&mut self) {
        self.charges = [0.0; SIDES];
        self.load.reset();
        self.lows.reset();
        self.unbent.load.reset();
        self.lows_return.reset();
        self.presence_filter.reset();
        self.low_cut.reset();
        self.high_cut.reset();
        self.last_input = 0.0;
        self.drawn = 0.0;
    }
}

/// How far a value is from 0 with the corner there rounded.
#[inline]
fn rounded_distance(value: f64, corner: f64) -> f64 {
    (value * value + corner * corner).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{level_change, sine, RATE, SECOND, TENTH_SECOND};
    use crate::effects::amplifier::breakup::harmonics_share;
    use crate::effects::amplifier::models::BRITISH;

    /// A level at the stage's input far under what bends it, in volts.
    const QUIET: f64 = 0.01;

    /// The speaker that the worked numbers are for: four older 12-inch speakers in a closed box.
    const WORKED_LOAD: SpeakerLoad = SpeakerLoad {
        resonance_hertz: 115.0,
        resonance_ohms: 5.0,
        resonance_q: 4.0,
        doubled_at_hertz: 3_500.0,
    };

    fn stage(presence: f64) -> PowerStage {
        PowerStage::new(&BRITISH.power, Some(&WORKED_LOAD), presence, RATE)
    }

    /// The level that the stage gives a quiet tone, in decibels, without the transformer's low cut.
    fn level(hertz: f64, presence: f64) -> f64 {
        let mut stage = stage(presence);
        let cut_hertz = 0.01;
        stage.low_cut = OnePoleHighpass::new(cut_hertz, RATE);
        level_change(hertz, QUIET, |volts| stage.process(volts, 1.0))
    }

    /// The speaker's impedance lifts the box's resonance by 6.0 dB and 3.5 kHz by 3.3 dB (C.3's worked numbers for 6 dB
    /// of feedback) over 500 Hz, where the impedance is lowest, each within a decibel.
    #[test]
    fn the_speaker_lifts_its_resonance_and_the_highs() {
        let (lifts, lowest_hertz) = ([(115.0, 6.0), (3_500.0, 3.3)], 500.0);
        for (hertz, wanted) in lifts {
            let found = level(hertz, 0.0) - level(lowest_hertz, 0.0);
            assert!((found - wanted).abs() < 1.0, "{hertz} Hz: {found:.2} dB, not {wanted}");
        }
    }

    /// Presence raises the highs and leaves the lows.
    #[test]
    fn presence_raises_the_highs() {
        let raised = |hertz: f64| level(hertz, 1.0) - level(hertz, 0.0);
        let ((high, least), (low, most)) = ((4_000.0, 2.0), (60.0, 0.5));
        assert!(raised(high) > least, "{} dB", raised(high));
        assert!(raised(low).abs() < most, "{} dB", raised(low));
    }

    /// The tone that the stage is played with, in hertz.
    const TONE: f64 = 200.0;

    /// The last tenth of a second of what a stage makes of the tone at some volts.
    fn played(stage: &mut PowerStage, volts: f64, samples: usize) -> Vec<f64> {
        let whole: Vec<f64> =
            (0..samples).map(|place| stage.process(sine(TONE, volts, place), 1.0)).collect();
        whole[samples - TENTH_SECOND..].to_vec()
    }

    /// Far under its limit the stage is clean, and far over it the wave is cut.
    #[test]
    fn the_stage_is_clean_under_its_limit_and_cuts_over_it() {
        let harmonics =
            |volts: f64| harmonics_share(&played(&mut stage(0.0), volts, SECOND), TONE, RATE);
        let ((quiet, clean), (loud, cut)) = ((0.5, 0.01), (50.0, 0.2));
        assert!(harmonics(quiet) < clean, "{}", harmonics(quiet));
        assert!(harmonics(loud) > cut, "{}", harmonics(loud));
    }

    /// A long loud tone charges the capacitors before the output's grids, and a tenth of a second later the charge has
    /// gone away.
    #[test]
    fn a_loud_tone_moves_the_grids_rest_which_returns() {
        let mut stage = stage(0.0);
        let ((loud, least_moved), (quiet, most_left)) = ((60.0, 5.0), (0.5, 0.01));
        played(&mut stage, loud, SECOND);
        let moved = stage.charges;
        assert!(moved.iter().all(|volts| *volts > least_moved), "{moved:?}");
        played(&mut stage, quiet, TENTH_SECOND);
        assert!(stage.charges.iter().all(|volts| *volts < most_left), "{:?}", stage.charges);
    }

    /// At rest the stage gives exactly nothing.
    #[test]
    fn the_stage_at_rest_is_silent() {
        let presence = 0.5;
        let mut stage = stage(presence);
        assert!((0..SECOND).all(|_| stage.process(0.0, 1.0) == 0.0));
    }
}
