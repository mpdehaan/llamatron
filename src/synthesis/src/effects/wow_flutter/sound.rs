// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of Wow & Flutter: a tape transport moved by the settings.

use llamatron_core::editing::described::HasSettings;

use super::settings::WowFlutterEffect;
use super::{MACHINE, STEREO};
use crate::dsp::resample::StereoPair;
use crate::dsp::tape_transport::{Passing, Sway, Transports};

pub(crate) struct WowFlutter {
    transports: Transports,
    sway: Sway,
}

impl WowFlutter {
    /// Wow & Flutter from its object, at a sample rate.
    pub(crate) fn compiled(effect: &WowFlutterEffect, rate: f64) -> WowFlutter {
        let machine = effect.get(&MACHINE).transport();
        WowFlutter {
            transports: Transports::new(machine, &effect.movement(), Passing::Never, rate),
            sway: if effect.get(&STEREO) { Sway::Apart } else { Sway::Alike },
        }
    }

    pub(crate) fn seed(&mut self, number: u64) {
        self.transports.seed(number, self.sway);
    }

    pub(crate) fn is_stereo(&self) -> bool {
        self.sway == Sway::Apart
    }

    pub(crate) fn reset(&mut self) {
        self.transports.reset();
    }

    /// Go on from the Wow & Flutter an edit replaces, its tape and its transport where they stood.
    pub(crate) fn carry(&mut self, from: &mut WowFlutter) {
        self.transports.carry(&mut from.transports);
    }

    /// Copy what another Wow & Flutter's transport holds.
    pub(crate) fn copy_lines(&mut self, from: &WowFlutter) {
        self.transports.copy_lines(&from.transports);
    }

    #[inline]
    pub(crate) fn process(&mut self, input: f64) -> f64 {
        self.transports.process(input)
    }

    #[inline]
    pub(crate) fn process_sides(&mut self, input: StereoPair) -> StereoPair {
        self.transports.process_sides(input)
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;
    use llamatron_core::editing::edited::SavedObject;
    use llamatron_math::constants::units;

    use super::*;
    use crate::dsp::testing::{sine, RATE, SECOND};
    use crate::effects::settings_given_else_zero;
    use crate::effects::wow_flutter::constants;

    const TONE_HERTZ: f64 = 1_000.0;
    const HEARD_SECONDS: usize = 6;
    /// Every movement, each still unless a test moves it.
    const MOVEMENTS: [&str; 6] = [
        constants::WOW,
        constants::FLUTTER,
        constants::UNEVEN,
        constants::DRIFT,
        constants::SCRAPE,
        constants::CATCHES,
    ];

    /// Wow & Flutter as a set holds it: every movement still but those given, in percent.
    fn effect_of(pairs: &[(&str, Data)]) -> WowFlutter {
        let spec = settings_given_else_zero(&MOVEMENTS, pairs);
        WowFlutter::compiled(&WowFlutterEffect::from_data(&spec), RATE)
    }

    /// The most the pitch is bent, as a share of it.
    fn bend(pairs: &[(&str, i64)], machine: &str) -> f64 {
        let mut given = vec![(constants::MACHINE, Data::text(machine))];
        given.extend(pairs.iter().map(|(key, percent)| (*key, Data::whole(*percent))));
        let mut effect = effect_of(&given);
        effect.seed(0);
        let samples: Vec<f64> = (0..HEARD_SECONDS * SECOND)
            .map(|place| effect.process(sine(TONE_HERTZ, 1.0, place)))
            .collect();
        let mut last: Option<f64> = None;
        let mut most: f64 = 0.0;
        let settled = &samples[SECOND..];
        for (place, pair) in settled.windows(units::PAIR).enumerate() {
            if pair[0] < 0.0 && pair[1] >= 0.0 {
                let exact = place as f64 + pair[0] / (pair[0] - pair[1]);
                if let Some(last) = last {
                    let hertz = RATE / (exact - last);
                    most = most.max((hertz / TONE_HERTZ - 1.0).abs());
                }
                last = Some(exact);
            }
        }
        most
    }

    #[test]
    fn wow_is_as_deep_on_every_machine() {
        let full = [(constants::WOW, 100)];
        for machine in
            [constants::STUDIO_REEL, constants::HOME_REEL, constants::CASSETTE, constants::PORTABLE]
        {
            let bent = bend(&full, machine);
            let (least, most) = (0.018, 0.036);
            assert!((least..most).contains(&bent), "{machine}: {bent}");
        }
    }

    #[test]
    fn the_two_sides_of_a_stereo_tape_move_mostly_together() {
        let half_percent = 50;
        let half = Data::whole(half_percent);
        let mut effect = effect_of(&[
            (constants::WOW, half.clone()),
            (constants::FLUTTER, half.clone()),
            (constants::UNEVEN, half.clone()),
            (constants::CATCHES, half),
            (constants::STEREO, Data::Bool(true)),
        ]);
        effect.seed(0);
        let mut apart: f64 = 0.0;
        let mut delays: Vec<f64> = Vec::new();
        for place in 0..HEARD_SECONDS * SECOND {
            // A ramp reads back as the moment the head is at.
            let ramp = place as f64;
            let out = effect.process_sides(StereoPair { left: ramp, right: ramp });
            if place > SECOND / units::PAIR {
                apart = apart.max((out.left - out.right).abs());
                delays.push(ramp - out.left);
            }
        }
        let middle = delays.iter().sum::<f64>() / delays.len() as f64;
        let furthest = |most: f64, delay: &f64| most.max((delay - middle).abs());
        let moved = delays.iter().fold(0.0, furthest);
        assert!(apart > 0.0);
        assert!(apart < moved / 2.0, "{apart} of {moved}");
    }

    #[test]
    fn nothing_moves_at_zero_and_every_amount_moves_the_pitch() {
        let still = 0.0005;
        assert!(bend(&[], constants::CASSETTE) < still);
        let half = 50;
        let keys = [
            constants::WOW,
            constants::FLUTTER,
            constants::DRIFT,
            constants::SCRAPE,
            constants::CATCHES,
        ];
        for key in keys {
            assert!(bend(&[(key, half)], constants::CASSETTE) > still, "{key}");
        }
    }
}
