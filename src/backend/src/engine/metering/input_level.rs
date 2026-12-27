// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The level of each side of an audio input, as a meter shows it: it rises at once and falls at an even speed.

use llamatron_synthesis::dsp::DECIBELS_A_DECADE;

use super::spectrum::{FALL_A_SECOND, FLOOR_DECIBELS};
use crate::constants::audio::STEREO;

/// The level of an audio input's left and right sides now, in decibels under full level, before its device's Gain; the
/// meter's floor where a side is silent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InputLevels {
    pub decibels: [f64; STEREO],
}

impl InputLevels {
    /// The levels of an input that has not been heard.
    pub const SILENT: InputLevels = InputLevels { decibels: [FLOOR_DECIBELS; STEREO] };

    /// The levels once the loudest samples of some blocks have come, some seconds after these.
    pub(crate) fn after(
        self,
        peaks: impl Iterator<Item = [f32; STEREO]>,
        seconds: f64,
    ) -> InputLevels {
        let fall = -FLOOR_DECIBELS * FALL_A_SECOND * seconds;
        let fallen = self.decibels.map(|level| level - fall);
        let decibels = peaks.fold(fallen, |levels, peaks| {
            std::array::from_fn(|side| {
                let heard = DECIBELS_A_DECADE * f64::from(peaks[side]).log10();
                levels[side].max(heard)
            })
        });
        InputLevels { decibels: decibels.map(|level| level.max(FLOOR_DECIBELS)) }
    }

    /// The higher level of each side of two inputs.
    pub fn louder(self, other: InputLevels) -> InputLevels {
        let louder = |side: usize| self.decibels[side].max(other.decibels[side]);
        InputLevels { decibels: std::array::from_fn(louder) }
    }

    /// Each side's level once turned by a gain, from 0 at the meter's floor to 1 at full level.
    pub fn shares(&self, gain_decibels: f64) -> [f64; STEREO] {
        self.decibels.map(|level| {
            let is_silent = level <= FLOOR_DECIBELS;
            let turned = if is_silent { level } else { level + gain_decibels };
            (1.0 - turned / FLOOR_DECIBELS).clamp(0.0, 1.0)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOOK: f64 = 0.016;
    const HALF: f32 = 0.5;
    /// How far from what it is a level may be read, as a share of the whole height.
    const NEAR: f64 = 0.01;
    /// A Gain that turns an input up, in decibels.
    const LOUDER: f64 = 6.0;

    /// A side at full level reaches the top, the other its own level, and a Gain moves both but not a silent side.
    #[test]
    fn each_side_has_its_own_level_at_the_gain() {
        let heard = InputLevels::SILENT.after([[1.0, HALF]].into_iter(), LOOK);
        let half = 1.0 - DECIBELS_A_DECADE * f64::from(HALF).log10() / FLOOR_DECIBELS;
        assert_eq!(heard.shares(0.0)[0], 1.0);
        assert!((heard.shares(0.0)[1] - half).abs() < NEAR, "{heard:?}");
        assert!(heard.shares(-LOUDER)[0] < 1.0 && heard.shares(LOUDER)[1] > half, "{heard:?}");
        let left_only = InputLevels::SILENT.after([[1.0, 0.0]].into_iter(), LOOK);
        assert_eq!(left_only.shares(LOUDER)[1], 0.0, "a silent side stays at nothing");
    }

    /// A level rises at once, falls at an even speed once nothing comes, and ends at nothing.
    #[test]
    fn a_level_falls_evenly_to_nothing() {
        let loud = InputLevels::SILENT.after([[1.0, 1.0]].into_iter(), LOOK);
        let share = |levels: &InputLevels| levels.shares(0.0)[0];
        let first = loud.after(std::iter::empty(), LOOK);
        let second = first.after(std::iter::empty(), LOOK);
        let falls = (share(&loud) - share(&first), share(&first) - share(&second));
        assert!(falls.0 > 0.0 && (falls.0 - falls.1).abs() < NEAR, "{falls:?}");
        let silent = loud.after(std::iter::empty(), 1.0);
        assert_eq!(silent, InputLevels::SILENT);
    }
}
