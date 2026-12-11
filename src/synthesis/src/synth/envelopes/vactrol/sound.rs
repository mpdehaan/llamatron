// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The vactrol: one photoresistor cell (`photocell.rs`), struck by a flash or lit while the key is held.

use crate::synth::envelopes::CompiledEnvelope;
use crate::synth::photocell::{self, CellLighting, Photocell, PhotocellSettings};

/// The vactrol's cell as the sound reads it: its Response, Age, Stability and Memory as shares, how it is lit, and a
/// flash's length in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VactrolCell {
    pub response: f64,
    pub age: f64,
    pub stability: f64,
    pub memory: f64,
    pub lit: CellLighting,
    pub flash: f64,
}

/// The vactrol: one photoresistor cell, its Response its rise and fall, struck by a flash as long as its Trigger time,
/// or lit while the key is held on a Trigger of Gate.
pub fn vactrol(cell: VactrolCell) -> CompiledEnvelope {
    let (rise, fall) = photocell::rested_times(cell.response);
    CompiledEnvelope::Photocell(Photocell::of(&PhotocellSettings {
        rise,
        fall,
        age: cell.age,
        stability: cell.stability,
        memory: cell.memory,
        lit: cell.lit,
        flash: cell.flash,
    }))
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;

    use crate::constants::spec;
    use crate::dsp::PERCENT;
    use crate::synth::envelopes::testing::spec;
    use crate::synth::envelopes::{compiled, EnvelopeMemory, EnvelopeState, NoteTime};
    use crate::synth::photocell;

    /// A struck cell peaks near full, then falls to a tenth of its peak by its Fall time, whatever its Trigger time: a
    /// short strike that lights the cell only a little still falls at the speed its heard level gives, as a pluck does.
    #[test]
    fn a_struck_vactrol_peaks_and_falls_to_a_tenth_by_its_fall_time() {
        let slow_cell = (photocell::SLOW_RESPONSE * PERCENT).round() as i64;
        let (_, fall) = photocell::rested_times(photocell::SLOW_RESPONSE);
        let tenths_a_second =
            crate::Read::SecondsFromTenths.divisor().expect("tenths read as seconds");
        let at_fall = |strike_tenths: i64| {
            let part = compiled(
                &spec(&[
                    (spec::TYPE, Data::text(spec::VACTROL)),
                    (spec::RESPONSE, Data::whole(slow_cell)),
                    (spec::TRIGGER_TIME, Data::whole(strike_tenths)),
                    (spec::MEMORY, Data::whole(0)),
                ]),
                0.0,
            );
            let strike = strike_tenths as f64 / tenths_a_second;
            let mut memory = EnvelopeMemory::default();
            let (mut state, _, _) = part.start(&mut memory, 1.0, 0.0);
            let level_at = |state: &mut EnvelopeState, age: f64| {
                part.level(state, NoteTime { age, released: None }, None)
            };
            let peak = level_at(&mut state, strike);
            (peak, level_at(&mut state, strike + fall) / peak)
        };
        // A tenth by the hyperbola, a little under it by the slow leak beneath its tail.
        let (short_strike, long_strike) = (20, 200);
        for strike in [short_strike, long_strike] {
            let (_, share) = at_fall(strike);
            let (least, most) = (0.07, 0.11);
            assert!(share > least && share < most, "{strike}: {share}");
        }
        let (peak, _) = at_fall(short_strike);
        let near_full = 0.05;
        assert!((peak - 1.0).abs() < near_full, "a full strike peaks near full: {peak}");
    }

    /// A cell played hard tires: after a run of held notes it rises more slowly than when rested, and a minute and more of
    /// rest brings it back.
    #[test]
    fn a_vactrol_played_hard_rises_more_slowly_and_recovers_at_rest() {
        let part = compiled(
            &spec(&[
                (spec::TYPE, Data::text(spec::VACTROL)),
                (spec::TRIGGER, Data::text(spec::GATE)),
                (spec::MEMORY, Data::whole(0)),
            ]),
            0.0,
        );
        let mut memory = EnvelopeMemory::default();
        let (rested, _, _) = part.start(&mut memory, 1.0, 0.0);
        let (held, apart) = (1.0, 1.5);
        let notes = 8;
        memory.note_released(0.0, held);
        let mut tired = rested;
        for note in 1..=notes {
            let began = note as f64 * apart;
            tired = part.start(&mut memory, 1.0, began).0;
            memory.note_released(began, began + held);
        }
        let (slower, as_fast) = (1.5, 1.05);
        assert!(tired.rise > rested.rise * slower, "a tired cell rises more slowly");
        let long_rest = 600.0;
        let (recovered, _, _) =
            part.start(&mut memory, 1.0, notes as f64 * apart + held + long_rest);
        assert!(recovered.rise < rested.rise * as_fast, "a rested cell rises as fast as before");
    }
}
