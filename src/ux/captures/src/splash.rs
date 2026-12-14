// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tracker's splash, drawn by its own title card frame by frame for as long as the window's boot shows it: its
//! letters already settled, as the llama comes up, and its scanner's one sweep under them, side to side, each cell as
//! brightly as the title card lights it.

use llamatron_core::units::seconds;
use llamatron_math::constants::units::MILLISECONDS_A_SECOND;
use llamatron_tracker::{title_levels, title_sweep_span};
use llamatron_ux::description::boot::{
    UiSplashFrames, BOOT_TIMES, SPLASH_FRAME_TIME, SPLASH_LEVELS,
};

use crate::constants::SPLASH_SCREEN;

/// Every frame of the splash the boot shows, from its first to its last: the title card's letters as they stand once
/// settled, held still while they fade in with the llama, then the card from there through its scanner's sweep.
pub fn splash_frames() -> UiSplashFrames {
    let count = BOOT_TIMES.splash / SPLASH_FRAME_TIME + 1;
    let settled = settled_time();
    let at =
        |index: u32| settled + (index * SPLASH_FRAME_TIME).saturating_sub(BOOT_TIMES.splash_fade);
    UiSplashFrames {
        columns: u32::try_from(SPLASH_SCREEN.width).unwrap_or_default(),
        frame_time: SPLASH_FRAME_TIME,
        levels: SPLASH_LEVELS,
        frames: (0..count).map(|index| frame(at(index))).collect(),
    }
}

/// When the title card's letters have settled, in milliseconds into it.
fn settled_time() -> u32 {
    let (settled, _) = title_sweep_span();
    (settled * MILLISECONDS_A_SECOND as f64).round() as u32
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

    /// The rows a frame lights fully: the letters' rows.
    fn letter_rows(frame: &[Vec<u8>]) -> Vec<usize> {
        (0..frame.len()).filter(|&row| frame[row].contains(&SPLASH_LEVELS)).collect()
    }

    /// The boot shows the letters already settled: every frame's letters stand where the title card's settled letters
    /// stand, from the first frame to the last.
    #[test]
    fn the_splash_shows_its_letters_settled_from_its_first_frame() {
        let settled = frame(LONG_AFTER);
        let splash = splash_frames();
        assert!(!letter_rows(&settled).is_empty(), "the settled title shows its letters");
        for shown in &splash.frames {
            for row in letter_rows(&settled) {
                assert_eq!(shown[row], settled[row], "the letters stand still");
            }
        }
    }

    /// The splash holds its letters while they fade in, then lasts as long as the scanner's sweep from where they
    /// settle.
    #[test]
    fn the_splash_lasts_through_its_fade_and_the_scanners_sweep() {
        let (settled, swept) = title_sweep_span();
        let sweep = ((swept - settled) * MILLISECONDS_A_SECOND as f64).round() as u32;
        assert_eq!(BOOT_TIMES.splash, BOOT_TIMES.splash_fade + sweep);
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
