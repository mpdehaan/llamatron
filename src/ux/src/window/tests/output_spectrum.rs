// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The spectrum on the Output tile of an instrument's page, as a person sees it: nothing before the instrument has
//! played, bars that move while Listen plays it, what it last played after that, and none for another page or for an
//! instrument that has not played.

use std::time::{Duration, Instant};

use llamatron_session::input::key::Key;

use crate::lights::UiOutputReading;
use crate::testing::constants::{KIT_TRACK, TEST_TRACK};
use crate::testing::UiDescriptionReader;
use crate::window::tests::ARRANGE_KEY;

const LISTEN_KEY: Key = Key::Character('l');
/// The longest a test waits for the output to change, and how long between two frames.
const LONGEST_WAIT: Duration = Duration::from_secs(20);
const FRAME: Duration = Duration::from_millis(16);

/// The first of the frames' readings that is as asked, or a failure that says what was waited for.
pub(super) fn wait_for_reading(
    reader: &mut UiDescriptionReader,
    awaited: &str,
    is_awaited: impl Fn(&UiOutputReading) -> bool,
) -> UiOutputReading {
    let began = Instant::now();
    loop {
        if let Some(reading) = reader.frame().output.filter(&is_awaited) {
            return reading;
        }
        assert!(began.elapsed() < LONGEST_WAIT, "no frame shows {awaited}");
        std::thread::sleep(FRAME);
    }
}

/// Whether any of the places from the top of the drawing is over its foot.
pub(super) fn is_any_over_foot(places: &[u16]) -> bool {
    places.iter().min() != places.iter().max()
}

#[test]
fn the_output_is_empty_then_moves_with_listen_then_shows_what_was_played_last() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.open_instrument(TEST_TRACK));
    assert_eq!(reader.frame().output, None, "nothing has played");

    reader.press(LISTEN_KEY);
    let first = wait_for_reading(&mut reader, "a sound", |reading| {
        reading.is_sounding && is_any_over_foot(&reading.levels)
    });
    wait_for_reading(&mut reader, "bars that moved", |reading| reading.levels != first.levels);

    reader.press(LISTEN_KEY);
    let last =
        wait_for_reading(&mut reader, "the end of the sound", |reading| !reading.is_sounding);
    assert!(is_any_over_foot(&last.peaks), "what it last played: {last:?}");
    assert!(!is_any_over_foot(&last.levels), "no bar once it is silent: {last:?}");

    reader.press(ARRANGE_KEY);
    assert_eq!(reader.frame().output, None, "Arrange shows no output");
    assert!(reader.open_instrument(KIT_TRACK));
    assert_eq!(reader.frame().output, None, "another instrument has not played");
    reader.press(ARRANGE_KEY);
    assert!(reader.open_instrument(TEST_TRACK));
    assert_eq!(reader.frame().output, Some(last), "the page opened again shows it still");
}
