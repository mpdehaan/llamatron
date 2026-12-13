// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Opens a set and runs the tracker until it quits.

use std::path::Path;

use llamatron_session::document::addresses::SceneRef;
use llamatron_session::document::{Document, LoadedDocument};
use llamatron_session::program_start::open_at_start;
use llamatron_strings::{errors, messages, shown};

use crate::keybindings::MainPage;
use crate::keys::shown::first_key;
use crate::main::launch::{LaunchProgress, StartupOptions};
use crate::main::take_routes::reroute_take;
use crate::main::terminal;
use crate::main::tracker::Tracker;
use crate::pages::arrange::arrange_page::play_through;
use crate::pages::set::open_page::warn_of_silent_instruments;
use crate::prelude::*;

pub(crate) const ARRANGE_PAGE: &str = "ArrangePage";

pub fn run(path: Option<&Path>, launch: &StartupOptions) -> Result<(), String> {
    let LoadedDocument { mut document, note } = open_at_start(path)?;
    if launch.for_recording && !launch.interactive {
        refuse_endless_song(&document)?;
    }
    reroute_take(&mut document, launch)?;
    let mut tracker = Tracker::new(document);
    tracker.app.session.find_fluidsynth();
    if let Some(note) = note {
        tracker.app.say(&note);
    }
    // A warning must not stop a launch that opens Arrange.
    if path.is_some() && !launch.opens_arrange() {
        warn_of_silent_instruments(&mut tracker.app);
    }
    terminal::start_terminal()?;
    tracker.app.view.recording = launch.for_recording;
    if !launch.for_recording && !launch.plays() && !terminal::show_start_screen()? {
        tracker.app.session.transport.close();
        tracker.app.session.preview.close();
        terminal::end_terminal();
        return Ok(());
    }
    if !launch.for_recording {
        start(&mut tracker, launch);
    }
    let mut progress = LaunchProgress::new(launch.clone());
    let finished = terminal::run_keys(&mut tracker, &mut progress, launch);
    tracker.app.session.transport.close();
    tracker.app.session.preview.close();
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
        .map(|(index, _)| SceneRef { index }.name_in(document.song()))
        .collect();
    if scenes.is_empty() {
        return Ok(());
    }
    let listed = scenes.join(messages::MSG_LIST_JOIN);
    Err(named(errors::ERR_RECORDING_SONG_LOOPS, &[(fill::SCENES, listed.as_str().into())]))
}

pub(crate) fn start(tracker: &mut Tracker, launch: &StartupOptions) {
    if !launch.opens_arrange() {
        return;
    }
    if tracker.top().name() != ARRANGE_PAGE {
        tracker.app.view.shows_arrange_details = launch.details;
        tracker.press(first_key(&MainPage::ARRANGE));
    }
    if launch.plays() && !tracker.app.session.transport.is_playing() {
        let first = 1;
        let scene = shown::scene_by_number(first);
        let message = named(messages::MSG_PLAYING_FROM, &[(fill::SCENE, scene.as_str().into())]);
        play_through(&mut tracker.app, &scene, &message, |app| {
            app.session.transport.play_scene(&app.session.document, 0)
        });
        tracker.process_requests();
    }
}
