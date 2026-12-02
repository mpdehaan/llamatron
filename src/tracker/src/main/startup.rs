// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Starting the tracker: the set opened, or a new one, its corrections offered, what the launch asks done, the start
//! screen shown unless the launch plays by itself, then the terminal run until the tracker quits.

use std::path::Path;

use llamatron_names::fill;
use llamatron_strings::{errors, messages, named, shown};

use crate::document::Document;
use crate::keybindings::MainPage;
use crate::keys::shown::first_key;
use crate::main::launch::{Launch, Running};
use crate::main::terminal;
use crate::main::tracker::Tracker;
use crate::pages::arrange::arrange_page::{play_through, scene_name};
use crate::pages::set::open_page::offer_corrected;
use crate::playback::silent_instruments::warn_of_silent_instruments;
use crate::preferences::track_instrument::for_new_track;
use crate::preferences::Preferences;

/// The Arrange page's name, which a launch opens.
pub(crate) const ARRANGE_PAGE: &str = "ArrangePage";

/// Open the tracker on a set's file, or on a new set where none is named, do what the launch asks, and run it until it
/// quits.
pub fn run(path: Option<&Path>, launch: &Launch) -> Result<(), String> {
    let preferences = Preferences::config_path()
        .map(|config| Preferences::read(&config))
        .unwrap_or_default();
    let fluidsynth_installed = crate::playback::wav::fluidsynth_installed();
    let instrument = |drum: bool| for_new_track(&preferences, fluidsynth_installed, drum);
    let (melodic, drum) = (false, true);
    let opened = match path {
        Some(path) => Some(
            Document::open_corrected(path)
                .map_err(|error| format!("{}: {error}", path.display()))?,
        ),
        None => None,
    };
    // A set whose file's values had to be corrected opens only once the Corrections dialog is answered YES, over a new set.
    let (document, offered, note) = match opened {
        Some(opened) if opened.corrections.is_empty() => (opened.document, None, opened.note),
        Some(opened) => (
            Document::new_set(instrument(melodic), instrument(drum))?,
            Some(opened),
            None,
        ),
        None => (
            Document::new_set(instrument(melodic), instrument(drum))?,
            None,
            None,
        ),
    };
    if launch.for_recording && !launch.interactive {
        refuse_endless(&document)?;
    }
    let mut tracker = Tracker::new(document);
    tracker.app.fluidsynth_installed = fluidsynth_installed;
    tracker.app.preferences = preferences;
    if let Some(note) = note {
        tracker.app.say(&note);
    }
    match offered {
        Some(opened) => offer_corrected(&mut tracker.app, opened),
        // A tracker playing on its own is never stopped by the warning's dialog.
        None if path.is_some() && !launch.opens_arrange() => {
            warn_of_silent_instruments(&mut tracker.app);
        }
        None => {}
    }
    terminal::start_terminal()?;
    tracker.app.session.recording = launch.for_recording;
    // The tracker started to be used opens on the start screen, the title until ENTER, as a game's start page does; a
    // launch that plays by itself never shows it.
    if !launch.for_recording && !launch.plays() && !terminal::show_start_screen()? {
        tracker.app.transport.close();
        tracker.app.preview.close();
        terminal::end_terminal();
        return Ok(());
    }
    // A recording opens on its title, and opens Arrange when the launch says to start; any other launch starts at once.
    if !launch.for_recording {
        start(&mut tracker, launch);
    }
    let mut running = Running::new(launch.clone());
    let finished = terminal::run_keys(&mut tracker, &mut running, launch);
    tracker.app.transport.close();
    tracker.app.preview.close();
    terminal::end_terminal();
    finished
}

/// Refuse a recording of a song with a scene whose every clip loops: the song would wait there forever, and so would the
/// recording.
fn refuse_endless(document: &Document) -> Result<(), String> {
    let scenes: Vec<String> = document
        .song()
        .scenes()
        .iter()
        .enumerate()
        .filter(|(_, scene)| scene.every_clip_loops())
        .map(|(index, scene)| scene_name(scene, index))
        .collect();
    if scenes.is_empty() {
        return Ok(());
    }
    let listed = scenes.join(messages::MSG_LIST_JOIN);
    Err(named(
        errors::ERR_RECORDING_SONG_LOOPS,
        &[(fill::SCENES, listed.as_str().into())],
    ))
}

/// Do what a launch asks once the tracker is open: open Arrange, with its details view or a visualizer mode showing,
/// then play the song from the top when the launch plays and nothing plays yet.
pub(crate) fn start(tracker: &mut Tracker, launch: &Launch) {
    if !launch.opens_arrange() {
        return;
    }
    if tracker.top().name() != ARRANGE_PAGE {
        tracker.app.session.shows_arrange_details = launch.details;
        tracker.press(first_key(&MainPage::ARRANGE));
        if let Some(mode) = &launch.visualizer {
            if let Some(page) = tracker.top_page().and_then(|page| page.animated()) {
                page.launch_visualizer(&tracker.app, mode);
            }
        }
    }
    if launch.plays() && !tracker.app.transport.is_playing() {
        let first = 1;
        let scene = shown::scene_by_number(first);
        let said = named(
            messages::MSG_PLAYING_FROM,
            &[(fill::SCENE, scene.as_str().into())],
        );
        play_through(&mut tracker.app, &scene, &said, |app| {
            app.transport.play_scene(&app.document, 0)
        });
        tracker.process_requests();
    }
}
