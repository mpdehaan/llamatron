// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound inputs an open sender plays, one stream a slot, opened and closed as playback asks; and what became of each
//! since it opened, which the reporter's thread looks at to tell playback.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use llamatron_strings::text::fill;
use llamatron_strings::{midi_devices, named};

use crate::audio::clock;
use crate::audio::player::{AudioCommand, AudioStream};
use crate::input::stream::InputStream;
use crate::input::InputState;
use crate::protocol::answers::InputProblem;
use crate::protocol::live::PlayedInput;

/// How long an open input may bring complete silence, in seconds, before a person is told: a connected interface's own
/// noise is there from the first sample.
const COMPLETE_SILENCE_SECONDS: f64 = 3.0;

/// The streams of the inputs played, by their slots.
#[derive(Default)]
pub(super) struct InputStreams {
    streams: BTreeMap<usize, InputStream>,
    watched: WatchedInputs,
}

/// What the reporter looks at of each input since the sender opened.
pub(super) type WatchedInputs = Arc<Mutex<Vec<WatchedInput>>>;

/// An input opened since the sender opened: its device's name, what its callback tells, when it opened, and whether
/// playback has been told what is wrong with it.
pub(super) struct WatchedInput {
    device: String,
    state: Arc<InputState>,
    opened: f64,
    is_told: bool,
}

impl InputStreams {
    /// What the reporter's thread looks at.
    pub(super) fn watched(&self) -> WatchedInputs {
        self.watched.clone()
    }

    /// Play an input in a slot, or nothing; the stream there goes on where the same inputs are to be played at other
    /// levels. What is wrong, where the input cannot be opened.
    pub(super) fn play(
        &mut self,
        slot: usize,
        input: Option<&PlayedInput>,
        player: &mut AudioStream,
    ) -> Option<InputProblem> {
        let there = self.streams.get_mut(&slot);
        if input.zip(there).is_some_and(|(input, stream)| stream.take_levels(input)) {
            return None;
        }
        let was_open = self.streams.remove(&slot).is_some();
        let opened = input.map(|input| InputStream::start(input, player)).transpose();
        match opened {
            Ok(Some((stream, played))) => {
                player.send(AudioCommand::Input { slot, input: Some(Box::new(played)) });
                self.watch(&stream);
                self.streams.insert(slot, stream);
                None
            }
            Ok(None) => {
                if was_open {
                    player.send(AudioCommand::Input { slot, input: None });
                }
                None
            }
            Err(problem) => {
                log::warn!("{problem}");
                player.send(AudioCommand::Input { slot, input: None });
                Some(InputProblem::NotOpened(problem.to_string()))
            }
        }
    }

    fn watch(&self, stream: &InputStream) {
        let mut watched = self.watched.lock().unwrap_or_else(PoisonError::into_inner);
        watched.push(WatchedInput {
            device: stream.device_name().to_string(),
            state: stream.state().clone(),
            opened: clock::now(),
            is_told: false,
        });
    }
}

/// How many times sound of any input was lost since the sender opened.
pub(super) fn input_dropouts(watched: &WatchedInputs) -> u64 {
    let watched = watched.lock().unwrap_or_else(PoisonError::into_inner);
    watched.iter().map(|input| input.state.dropouts()).sum()
}

/// What is wrong with an input that playback has not been told: one that has gone, or that brings complete silence.
pub(super) fn take_problem(watched: &WatchedInputs) -> Option<InputProblem> {
    let mut watched = watched.lock().unwrap_or_else(PoisonError::into_inner);
    let mut untold = watched.iter_mut().filter(|input| !input.is_told);
    untold.find_map(|input| {
        let problem = input.problem()?;
        input.is_told = true;
        Some(problem)
    })
}

impl WatchedInput {
    fn problem(&self) -> Option<InputProblem> {
        if self.state.has_ended() {
            return Some(InputProblem::Lost(self.device.clone()));
        }
        // An input that playback closed is watched no more.
        let is_open = Arc::strong_count(&self.state) > 1;
        let is_silent = !self.state.has_sounded();
        if is_open && is_silent && clock::now() - self.opened > COMPLETE_SILENCE_SECONDS {
            let words = [(fill::DEVICE, self.device.as_str().into())];
            return Some(InputProblem::Silent(named(midi_devices::MSG_INPUT_IS_SILENT, &words)));
        }
        None
    }
}
