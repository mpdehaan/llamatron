// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The one table of the cabinets, and a cabinet as it plays: its box, its cone, the other cones and the floor, and how
//! far its cone can move.
//!
//! That a cabinet can be a row of filters with the cone's limit before them, only in the lows, follows David Yeh, Balazs
//! Bank and Matti Karjalainen, "Nonlinear Modeling of a Guitar Amplifier Cabinet" (DAFx 2008). Our own implementation.

use super::power_stage::SpeakerLoad;
use super::{constants, text};
use crate::dsp::delay_line::DelayLine;
use crate::dsp::matched_low_pass::matched_low_pass;
use crate::dsp::{decibel_gain, Biquad, BUTTERWORTH_FOUR_Q, BUTTERWORTH_Q};

/// How far the top's corner comes down with the microphone at the cone's edge, as a share.
const TOP_FALL: f64 = 0.25;

/// The cabinets as the Cabinet setting names them, and none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SpeakerCabinet {
    ClosedVintage,
    Off,
}

/// Each cabinet's word in the set file, and its name shown.
pub(crate) const CABINET_WORDS: &[&str] = &[constants::CLOSED_VINTAGE, constants::OFF];
pub(crate) static CABINET_NAMES: &[(&str, &str)] =
    &[(constants::CLOSED_VINTAGE, text::MSG_CLOSED_VINTAGE), (constants::OFF, text::MSG_OFF)];

impl SpeakerCabinet {
    /// The values of the cabinet, where there is one.
    pub(crate) fn parts(self) -> Option<&'static CabinetParts> {
        match self {
            SpeakerCabinet::ClosedVintage => Some(&CLOSED_VINTAGE),
            SpeakerCabinet::Off => None,
        }
    }
}

/// A peak or a dip of a speaker.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SpeakerSection {
    hertz: f64,
    quality: f64,
    decibels: f64,
}

/// A sound that reaches the microphone on a longer way: how much later, and how loud.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LateCopy {
    seconds: f64,
    decibels: f64,
}

/// The values of a cabinet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CabinetParts {
    pub(crate) load: SpeakerLoad,
    box_hertz: f64,
    box_quality: f64,
    sections: &'static [SpeakerSection],
    /// Where the top falls from, and the quality of each of its sections, which each fall 12 dB an octave.
    top_hertz: f64,
    top_qualities: &'static [f64],
    /// The other cones, of which only what lies under a frequency goes sideways, and the floor.
    cones: &'static [LateCopy],
    cones_highest_hertz: f64,
    floor: LateCopy,
    /// Under what frequency the cone's travel is limited, and the level that it is limited toward.
    limited_under_hertz: f64,
    limited_to: f64,
}

/// The closed cabinet of four 12-inch speakers of the older kind, with a fuller low end than a guitar's cabinet has: it
/// falls from 45 Hz, where the real one falls from 115 Hz. Its first section gives back what the real box's corner
/// lifts over 200 Hz.
static CLOSED_VINTAGE: CabinetParts = CabinetParts {
    load: SpeakerLoad {
        resonance_hertz: 45.0,
        resonance_ohms: 2.5,
        resonance_q: 1.5,
        doubled_at_hertz: 3_500.0,
    },
    box_hertz: 45.0,
    box_quality: 0.7,
    sections: &[
        SpeakerSection { hertz: 165.0, quality: 1.2, decibels: 5.0 },
        SpeakerSection { hertz: 230.0, quality: 4.0, decibels: 1.5 },
        SpeakerSection { hertz: 400.0, quality: 1.5, decibels: -2.5 },
        SpeakerSection { hertz: 2_400.0, quality: 1.8, decibels: 6.0 },
        SpeakerSection { hertz: 3_600.0, quality: 5.0, decibels: -5.0 },
        SpeakerSection { hertz: 4_200.0, quality: 5.0, decibels: 3.0 },
    ],
    top_hertz: 4_600.0,
    top_qualities: &BUTTERWORTH_FOUR_Q,
    cones: &[
        LateCopy { seconds: 0.77e-3, decibels: -16.0 },
        LateCopy { seconds: 0.77e-3, decibels: -16.0 },
        LateCopy { seconds: 1.15e-3, decibels: -19.0 },
    ],
    cones_highest_hertz: 840.0,
    floor: LateCopy { seconds: 1.8e-3, decibels: -14.0 },
    limited_under_hertz: 150.0,
    limited_to: 1.0,
};

/// Where a late copy is read behind the newest sample, and its level.
#[derive(Clone, Copy, Debug)]
struct CopyReading {
    delay: usize,
    gain: f64,
}

impl CopyReading {
    fn new(copy: &LateCopy, rate: f64) -> CopyReading {
        let delay = (copy.seconds * rate).round() as usize;
        CopyReading { delay, gain: decibel_gain(copy.decibels) }
    }

    #[inline]
    fn read(&self, line: &DelayLine) -> f64 {
        line.at(self.delay) * self.gain
    }
}

/// A cabinet as it plays, at the sample rate.
pub(crate) struct PlayingCabinet {
    parts: &'static CabinetParts,
    rate: f64,
    lows: Biquad,
    /// What share of the lows the cone's limit gets: Bass drive's place from 0 to 1.
    bass_drive: f64,
    /// The box's low cut, and the speaker's peaks and dips, in a row.
    sections: Vec<Biquad>,
    top: Vec<Biquad>,
    line: DelayLine,
    cones: Vec<CopyReading>,
    cones_top: Biquad,
    floor: CopyReading,
}

impl PlayingCabinet {
    /// The cabinet of the parts at a rate, with the microphone at a place from the cone's middle, 0, to its edge, 1.
    pub(crate) fn new(
        parts: &'static CabinetParts,
        microphone_place: f64,
        rate: f64,
    ) -> PlayingCabinet {
        let peaks = parts
            .sections
            .iter()
            .map(|section| Biquad::peaking(section.hertz, section.quality, section.decibels, rate));
        let own_box = Biquad::high_pass(parts.box_hertz, parts.box_quality, rate);
        let cones: Vec<CopyReading> =
            parts.cones.iter().map(|copy| CopyReading::new(copy, rate)).collect();
        let floor = CopyReading::new(&parts.floor, rate);
        let longest = cones.iter().map(|copy| copy.delay).fold(floor.delay, usize::max);
        let mut cabinet = PlayingCabinet {
            parts,
            rate,
            lows: Biquad::first_order_low_pass(parts.limited_under_hertz, rate),
            bass_drive: 1.0,
            sections: std::iter::once(own_box).chain(peaks).collect(),
            top: vec![Biquad::default(); parts.top_qualities.len()],
            line: DelayLine::new(longest),
            cones,
            cones_top: Biquad::low_pass(parts.cones_highest_hertz, BUTTERWORTH_Q, rate),
            floor,
        };
        cabinet.set_microphone(microphone_place);
        cabinet
    }

    /// Moves Bass drive to a place from 0, where the lows go past the cone's limit, to 1.
    pub(crate) fn set_bass_drive(&mut self, drive: f64) {
        self.bass_drive = drive;
    }

    /// Moves the microphone: toward the cone's edge the top comes down.
    pub(crate) fn set_microphone(&mut self, place: f64) {
        let hertz = self.parts.top_hertz * (1.0 - TOP_FALL * place);
        for (section, quality) in self.top.iter_mut().zip(self.parts.top_qualities) {
            let mut moved = matched_low_pass(hertz, *quality, self.rate);
            moved.carry(section);
            *section = moved;
        }
    }

    /// A sample with its lows limited to what the cone can move.
    #[inline]
    fn limited(&mut self, level: f64) -> f64 {
        let low = self.lows.process(level) * self.bass_drive;
        let over = low / self.parts.limited_to;
        level - low + low / (1.0 + over * over).sqrt()
    }

    /// One sample of the level at the speaker to the sound in front of the cone.
    #[inline]
    pub(crate) fn process(&mut self, level: f64) -> f64 {
        let limited = self.limited(level);
        let rows = self.sections.iter_mut().chain(&mut self.top);
        let direct = rows.fold(limited, |sound, section| section.process(sound));
        self.line.push(direct);
        let cones = self.cones.iter().map(|copy| copy.read(&self.line)).sum();
        direct + self.cones_top.process(cones) + self.floor.read(&self.line)
    }

    /// Flushes states too small to hear, and clears each that is not a number.
    pub(crate) fn flush(&mut self) {
        self.lows.flush();
        self.cones_top.flush();
        self.sections.iter_mut().chain(&mut self.top).for_each(Biquad::flush);
    }

    /// Goes on from the states of the cabinet that an edit replaces, where it is the same one.
    pub(crate) fn carry(&mut self, from: &mut PlayingCabinet) {
        if self.parts != from.parts {
            return;
        }
        self.lows.carry(&from.lows);
        self.cones_top.carry(&from.cones_top);
        let old = from.sections.iter().chain(&from.top);
        for (own, old) in self.sections.iter_mut().chain(&mut self.top).zip(old) {
            own.carry(old);
        }
        self.line.carry(&mut from.line);
    }

    /// Back to rest.
    pub(crate) fn reset(&mut self) {
        self.lows.reset();
        self.cones_top.reset();
        self.sections.iter_mut().chain(&mut self.top).for_each(Biquad::reset);
        self.line.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::response::decibels_of;
    use crate::dsp::testing::{level_change, RATE};

    /// The cabinet's own response is the one worked out by the formulas of the analog filters from its values: its level
    /// at 13 frequencies against 1 kHz, each within a decibel, the microphone at the middle and the late copies left out.
    #[test]
    fn the_vintage_cabinet_has_the_worked_response() {
        let cabinet = PlayingCabinet::new(&CLOSED_VINTAGE, 0.0, RATE);
        let level = |hertz: f64| -> f64 {
            let rows = cabinet.sections.iter().chain(&cabinet.top);
            rows.map(|section| decibels_of(section.response(hertz, RATE))).sum()
        };
        let worked = [
            (41.0, -4.1),
            (60.0, -1.1),
            (82.0, 0.4),
            (110.0, 2.0),
            (200.0, 4.0),
            (400.0, -2.0),
            (800.0, -0.3),
            (1_500.0, 1.1),
            (2_500.0, 5.2),
            (3_500.0, -2.6),
            (5_000.0, -4.0),
            (7_000.0, -14.8),
            (10_000.0, -27.2),
        ];
        let against_hertz = 1_000.0;
        for (hertz, wanted) in worked {
            let found = level(hertz) - level(against_hertz);
            assert!((found - wanted).abs() < 1.0, "{hertz} Hz: {found:.1}, not {wanted}");
        }
    }

    /// The cone cannot move as far as a loud low note asks: with the power stage full, a low note is 1.4 dB under what a
    /// quiet one gets, as the limit's formula gives it, and a note over the lows is not limited.
    #[test]
    fn the_cone_limits_a_loud_low_note() {
        let (quiet, full, near) = (0.01, 1.0, 0.5);
        let cases = [(82.0, -1.4), (1_000.0, 0.0)];
        for (hertz, wanted) in cases {
            let [quiet, full] = [quiet, full].map(|level| {
                let mut cabinet = PlayingCabinet::new(&CLOSED_VINTAGE, 0.0, RATE);
                level_change(hertz, level, |sample| cabinet.process(sample))
            });
            assert!((full - quiet - wanted).abs() < near, "{hertz} Hz: {:.2} dB", full - quiet);
        }
    }
}
