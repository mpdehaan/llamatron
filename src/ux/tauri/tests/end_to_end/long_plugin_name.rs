// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Instrument page of a track that plays through a plugin with a name longer than its block is wide, at the
//! pictures' size and at the window's least: the row stays inside the block, its triangle with it, and opens its menu.

use std::path::Path;

use llamatron_document::testing::found::track_named;
use llamatron_document::Document;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_playback::plugins::find_plugins_in;
use llamatron_strings::labels::MSG_PLUGIN_LABEL;
use llamatron_ux::testing::constants::{TEST_SET, TEST_TRACK};
use llamatron_ux::testing::window_on;
use llamatron_ux::window::UiWindow;
use serde_json::Value;

use crate::constants::ESCAPE;
use crate::edits::fields_shown;
use crate::instrument_tiles::wait_for_pictures;
use crate::midi_device::stop_at_each_size;
use crate::tour::UiTour;
use crate::{UiDoorStep, UiSubwindowShown};

/// A plugin that is not installed, by a name of more than 60 characters, and its class.
const LONG_NAME: &str = "Stereo Polyphonic Wavetable Synthesizer With Four Layered Oscillators";
const CLASS: &str = "00112233445566778899AABBCCDDEEFF";

/// The window on the tests' set with its test track played through the plugin, on a computer with no plugins.
pub(crate) fn window_with_a_long_plugin_name() -> UiWindow {
    find_plugins_in(Vec::new());
    let mut document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
    let song = document.current_song_name().to_string();
    document.change_set(|setlist| {
        let song = setlist.song_mut(&song).expect("the current song");
        let track = track_named(song, TEST_TRACK).expect("the test track");
        song.change_instrument(track, |instrument| instrument.use_plugin(LONG_NAME, CLASS))
            .expect("the track plays through the plugin");
    });
    window_on(document)
}

/// The Plugin row clicked, its menu then open under it, and closed again.
fn open_the_menu(tour: &mut UiTour) {
    let plugin = fields_shown(tour).into_iter().find(|field| field.label == MSG_PLUGIN_LABEL);
    let Some(plugin) = plugin else {
        tour.fault("the page shows no Plugin row");
        return;
    };
    let shown = plugin.value_text;
    tour.expect(shown.starts_with(LONG_NAME), format!("the Plugin row shows {shown}"));
    let _: Value = tour.ask(&UiDoorStep::ClickPlace { target: plugin.target, count: 1 });
    let menu: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
    tour.expect(menu.is_some_and(|menu| menu.is_in_place), "a click opens no menu at the row");
    tour.press(&[ESCAPE]);
}

/// The page at each size, every value and mark of a tile's rows inside the tile (layout rule 50), and its menu opened.
pub(crate) fn the_row_stays_in_its_block_and_opens_its_menu(tour: &mut UiTour) {
    tour.open_track_page(TEST_TRACK, TrackHalf::Instrument);
    wait_for_pictures(tour);
    stop_at_each_size(tour, "Plugin with a long name");
    open_the_menu(tour);
    tour.at_least_size(open_the_menu);
}
