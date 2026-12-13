// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tracker's splash, drawn by its own title card frame by frame for as long as the window's boot shows it: its
//! letters' whole wave, from their first frame until they have settled, and its scanner's sweep under them, each cell
//! as brightly as the title card lights it.

use llamatron_core::units::seconds;
use llamatron_tracker::title_levels;
use llamatron_ux::description::boot::{
    UiSplashFrames, BOOT_TIMES, SPLASH_FRAME_TIME, SPLASH_LEVELS,
};

use crate::constants::SPLASH_SCREEN;

/// Every frame of the splash the boot shows, from its first to its last.
pub fn splash_frames() -> UiSplashFrames {
    let count = BOOT_TIMES.splash / SPLASH_FRAME_TIME + 1;
    UiSplashFrames {
        columns: u32::try_from(SPLASH_SCREEN.width).unwrap_or_default(),
        frame_time: SPLASH_FRAME_TIME,
        levels: SPLASH_LEVELS,
        frames: (0..count).map(|index| frame(index * SPLASH_FRAME_TIME)).collect(),
    }
}

/// The splash's cells at a time into it, in milliseconds, each as a step of brightness.
fn frame(time: u32) -> Vec<Vec<u8>> {
    let levels = title_levels(SPLASH_SCREEN.width, SPLASH_SCREEN.height, seconds(i64::from(time)));
    let step = |level: &f64| (level.clamp(0.0, 1.0) * f64::from(SPLASH_LEVELS)).round() as u8;
    levels.iter().map(|row| row.iter().map(step).collect()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Long after the title card's start: its letters long settled and its scanner gone.
    const LONG_AFTER: u32 = 10_000;
    /// A frame while the letters still wave: this share of the way into the splash, as a divisor.
    const WAVING_SHARE: u32 = 4;

    /// The rows a frame lights fully: the letters' rows.
    fn letter_rows(frame: &[Vec<u8>]) -> Vec<usize> {
        (0..frame.len()).filter(|&row| frame[row].contains(&SPLASH_LEVELS)).collect()
    }

    /// The boot shows the letters' whole wave: its last frame's letters stand where the title card's settled letters
    /// stand, and a frame halfway through its wave does not.
    #[test]
    fn the_splash_plays_until_its_letters_have_settled() {
        let settled = frame(LONG_AFTER);
        let splash = splash_frames();
        let last = splash.frames.last().expect("the splash has frames");
        assert!(!letter_rows(&settled).is_empty(), "the settled title shows its letters");
        for row in letter_rows(&settled) {
            assert_eq!(last[row], settled[row], "the letters have settled by the last frame");
        }
        let waving = frame(BOOT_TIMES.splash / WAVING_SHARE);
        assert_ne!(waving, settled, "the letters wave before they settle");
    }

    /// After the letters settle, the scanner sweeps under them: some frame lights a row the settled letters leave
    /// dark, partly, as the scanner's edge does.
    #[test]
    fn the_scanner_sweeps_under_the_settled_letters() {
        let settled = frame(LONG_AFTER);
        let letters = letter_rows(&settled);
        let below = letters.last().map_or(0, |row| row + 1);
        let splash = splash_frames();
        let is_lit_below = |frame: &Vec<Vec<u8>>| {
            frame[below..].iter().flatten().any(|&level| level > 0 && level < SPLASH_LEVELS)
        };
        assert!(splash.frames.iter().any(is_lit_below), "the scanner sweeps under the letters");
    }
}
