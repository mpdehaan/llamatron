// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What moves on an instrument's page while Listen plays it: a point on each envelope, the filter's curve as it is now
//! and the bands of the Mod Matrix, none of which makes a picture again; and nothing once the sound has ended.

use std::time::{Duration, Instant};

use llamatron_drawing::part_picture::PartPictureMoment;
use llamatron_session::input::key::Key;
use llamatron_strings::synths::{MSG_FILTER_TAB, MSG_LFOS_TAB};

use crate::lights::UiLightReport;
use crate::testing::constants::{MATRIX_TRACK, TEST_TRACK};
use crate::testing::UiDescriptionReader;

const LISTEN_KEY: Key = Key::Character('l');
const AMP_ENVELOPE: &str = "Env 1 (amp)";
/// The longest a test waits for a sound to move or end, and how long between two frames.
const LONGEST_WAIT: Duration = Duration::from_secs(20);
const FRAME: Duration = Duration::from_millis(16);

/// The first of the frames that is as asked, or a failure that says what was waited for.
fn wait_for_frame(
    reader: &mut UiDescriptionReader,
    awaited: &str,
    is_awaited: impl Fn(&UiLightReport) -> bool,
) -> UiLightReport {
    let began = Instant::now();
    loop {
        let frame = reader.frame();
        if is_awaited(&frame) {
            return frame;
        }
        assert!(began.elapsed() < LONGEST_WAIT, "no frame shows {awaited}");
        std::thread::sleep(FRAME);
    }
}

/// The key of the part that a tile shows.
fn part_of(reader: &UiDescriptionReader, title: &str) -> String {
    let labels = reader.details().map(|page| page.tabs.labels.clone()).unwrap_or_default();
    let mut tiles = labels.into_iter().filter_map(|label| label.tile);
    let part = tiles.find(|tile| tile.title == title.to_uppercase()).and_then(|tile| tile.part);
    part.unwrap_or_else(|| panic!("{title} has a tile"))
}

/// Where a note is on the pictures of a part.
fn moments<'a>(frame: &'a UiLightReport, part: &str) -> &'a [PartPictureMoment] {
    let parts = frame.sounding.as_ref().map(|sounding| &sounding.parts);
    parts.and_then(|parts| parts.get(part)).map_or(&[], Vec::as_slice)
}

/// The first frame where a note is on the pictures of a part, and that it moves there in a later one.
fn first_moving(reader: &mut UiDescriptionReader, part: &str) -> UiLightReport {
    let first = wait_for_frame(reader, "a note", |frame| !moments(frame, part).is_empty());
    wait_for_frame(reader, "the note moved", |frame| {
        let after = moments(frame, part);
        !after.is_empty() && after != moments(&first, part)
    });
    first
}

/// A track's Instrument page with every picture arrived and nothing sounding.
fn on_instrument(track: &str) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.open_instrument(track));
    assert!(reader.wait_for_pictures());
    assert_eq!(reader.frame().sounding, None, "nothing sounds");
    reader
}

#[test]
fn a_point_on_the_envelope_and_the_filters_curve_move_with_listen_and_end_with_it() {
    let mut reader = on_instrument(TEST_TRACK);
    let (envelope, filter) = (part_of(&reader, AMP_ENVELOPE), part_of(&reader, MSG_FILTER_TAB));
    let pictures = reader.part_pictures().clone();

    reader.press(LISTEN_KEY);
    let first = first_moving(&mut reader, &envelope);
    assert!(moments(&first, &envelope).iter().all(|moment| moment.point.is_some()));
    assert!(!first.is_page_changed, "no picture is made or described again");
    let swept = first_moving(&mut reader, &filter);
    let on_filter = moments(&swept, &filter);
    let curve = on_filter.iter().find(|moment| !moment.curve.is_empty());
    let curve = curve.expect("the filter's curve is shown as it is now");
    assert!(curve.point.is_some() && curve.text.is_some(), "with its cutoff: {curve:?}");
    assert!(on_filter.iter().any(|moment| moment.row.is_some()), "and its row of the surface");

    reader.press(LISTEN_KEY);
    wait_for_frame(&mut reader, "the end of the note", |frame| frame.sounding.is_none());
    assert_eq!(reader.part_pictures(), &pictures, "the pictures stay as they were");
}

/// A modulator that no route reads moves as one that a route reads does, a point along its own curve.
#[test]
fn a_point_on_a_modulator_that_nothing_uses_moves_with_listen() {
    let mut reader = on_instrument(TEST_TRACK);
    let modulator = part_of(&reader, MSG_LFOS_TAB);
    reader.press(LISTEN_KEY);
    first_moving(&mut reader, &modulator);
}

#[test]
fn a_point_on_the_modulator_and_the_band_that_reads_it_move_with_listen() {
    let mut reader = on_instrument(MATRIX_TRACK);
    let modulator = part_of(&reader, MSG_LFOS_TAB);
    reader.press(LISTEN_KEY);
    first_moving(&mut reader, &modulator);
    let has_high_source = |frame: &UiLightReport| {
        let routes = frame.sounding.as_ref().map(|sounding| sounding.routes.as_slice());
        routes.is_some_and(|routes| routes.iter().any(|share| *share > 0))
    };
    wait_for_frame(&mut reader, "a band's source high", has_high_source);
}
