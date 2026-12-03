// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Opens a set and runs the tracker until it quits.

use std::path::Path;

use llamatron_names::fill;
use llamatron_strings::{errors, messages, named, shown};

use crate::document::Document;
use crate::keybindings::MainPage;
use crate::keys::shown::first_key;
use crate::main::launch::{Launch, LaunchProgress};
use crate::main::terminal;
use crate::main::tracker::Tracker;
use crate::pages::arrange::arrange_page::{play_through, scene_name};
use crate::pages::set::open_page::offer_corrected;
use crate::playback::silent_instruments::warn_of_silent_instruments;
use crate::preferences::track_instrument::for_new_track;
use crate::preferences::Preferences;

pub(crate) const ARRANGE_PAGE: &str = "ArrangePage";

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
    // If the set had to be corrected, it opens only after someone agrees to the corrections. Until
    // then a new set is open.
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
        refuse_endless_song(&document)?;
    }
    let mut tracker = Tracker::new(document);
    tracker.app.fluidsynth_installed = fluidsynth_installed;
    tracker.app.preferences = preferences;
    if let Some(note) = note {
        tracker.app.say(&note);
    }
    match offered {
        Some(opened) => offer_corrected(&mut tracker.app, opened),
        // A warning must not stop a launch that opens Arrange.
        None if path.is_some() && !launch.opens_arrange() => {
            warn_of_silent_instruments(&mut tracker.app);
        }
        None => {}
    }
    terminal::start_terminal()?;
    tracker.app.session.recording = launch.for_recording;
    if !launch.for_recording && !launch.plays() && !terminal::show_start_screen()? {
        tracker.app.transport.close();
        tracker.app.preview.close();
        terminal::end_terminal();
        return Ok(());
    }
    if !launch.for_recording {
        start(&mut tracker, launch);
    }
    let mut progress = LaunchProgress::new(launch.clone());
    let finished = terminal::run_keys(&mut tracker, &mut progress, launch);
    tracker.app.transport.close();
    tracker.app.preview.close();
    terminal::end_terminal();
    finished
}

/// If every clip of a scene loops, the recording would never end.
fn refuse_endless_song(document: &Document) -> Result<(), String> {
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
        let message = named(
            messages::MSG_PLAYING_FROM,
            &[(fill::SCENE, scene.as_str().into())],
        );
        play_through(&mut tracker.app, &scene, &message, |app| {
            app.transport.play_scene(&app.document, 0)
        });
        tracker.process_requests();
    }
}
