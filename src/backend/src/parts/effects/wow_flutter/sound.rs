// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound of Wow & Flutter: a tape transport moved by the settings.

use rmpv::Value;

use super::names;
use crate::dsp::resample::Sides;
use crate::dsp::tape_transport::{
    Movement, Sway, Transports, CASSETTE, HOME_REEL, PORTABLE, STUDIO_REEL,
};
use crate::protocol::values::{is_on, number, word};

const SETTING_TOP: f64 = 10.0;

pub struct WowFlutter {
    transports: Transports,
    sway: Sway,
}

impl WowFlutter {
    pub fn compiled(spec: &Value, rate: f64) -> WowFlutter {
        let share = |key: &str| (number(spec, key, 0.0) / SETTING_TOP).clamp(0.0, 1.0);
        let machine = match word(spec, names::MACHINE, names::CASSETTE) {
            names::STUDIO_REEL => &STUDIO_REEL,
            names::HOME_REEL => &HOME_REEL,
            names::PORTABLE => &PORTABLE,
            _ => &CASSETTE,
        };
        let movement = Movement {
            wow: share(names::WOW),
            flutter: share(names::FLUTTER),
            uneven: share(names::UNEVEN),
            drift: share(names::DRIFT),
            scrape: share(names::SCRAPE),
            catches: share(names::CATCHES),
        };
        WowFlutter {
            transports: Transports::new(machine, &movement, rate),
            sway: if is_on(spec, names::STEREO) {
                Sway::Apart
            } else {
                Sway::Alike
            },
        }
    }

    pub fn seed(&mut self, number: u64) {
        self.transports.seed(number, self.sway);
    }

    pub fn is_stereo(&self) -> bool {
        self.sway == Sway::Apart
    }

    pub fn reset(&mut self) {
        self.transports.reset();
    }

    #[inline]
    pub fn process(&mut self, input: f64) -> f64 {
        self.transports.process(input)
    }

    #[inline]
    pub fn process_sides(&mut self, input: Sides) -> Sides {
        self.transports.process_sides(input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::{sine, RATE, SECOND};

    const TONE_HERTZ: f64 = 1_000.0;
    const HEARD_SECONDS: usize = 6;

    /// The most the pitch is bent, as a share of it.
    fn bend(pairs: &[(&str, f64)], machine: &str) -> f64 {
        let mut spec = vec![(Value::from(names::MACHINE), Value::from(machine))];
        for (key, value) in pairs {
            spec.push(((*key).into(), (*value).into()));
        }
        let mut effect = WowFlutter::compiled(&Value::Map(spec), RATE);
        effect.seed(0);
        let samples: Vec<f64> = (0..HEARD_SECONDS * SECOND)
            .map(|place| effect.process(sine(TONE_HERTZ, 1.0, place)))
            .collect();
        let mut last: Option<f64> = None;
        let mut most: f64 = 0.0;
        let settled = &samples[SECOND..];
        for (place, pair) in settled.windows(llamatron_names::units::PAIR).enumerate() {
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
        let full = [(names::WOW, SETTING_TOP)];
        for machine in [
            names::STUDIO_REEL,
            names::HOME_REEL,
            names::CASSETTE,
            names::PORTABLE,
        ] {
            let bent = bend(&full, machine);
            let (least, most) = (0.018, 0.036);
            assert!((least..most).contains(&bent), "{machine}: {bent}");
        }
    }

    #[test]
    fn the_two_sides_of_a_stereo_tape_move_mostly_together() {
        let half = 5.0;
        let spec = vec![
            (Value::from(names::WOW), half.into()),
            (names::FLUTTER.into(), half.into()),
            (names::UNEVEN.into(), half.into()),
            (names::CATCHES.into(), half.into()),
            (names::STEREO.into(), true.into()),
        ];
        let mut effect = WowFlutter::compiled(&Value::Map(spec), RATE);
        effect.seed(0);
        let mut apart: f64 = 0.0;
        let mut delays: Vec<f64> = Vec::new();
        for place in 0..HEARD_SECONDS * SECOND {
            // A ramp reads back as the moment the head is at.
            let ramp = place as f64;
            let out = effect.process_sides(Sides {
                left: ramp,
                right: ramp,
            });
            if place > SECOND / llamatron_names::units::PAIR {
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
        assert!(bend(&[], names::CASSETTE) < still);
        let half = 5.0;
        let keys = [
            names::WOW,
            names::FLUTTER,
            names::DRIFT,
            names::SCRAPE,
            names::CATCHES,
        ];
        for key in keys {
            assert!(bend(&[(key, half)], names::CASSETTE) > still, "{key}");
        }
    }
}
