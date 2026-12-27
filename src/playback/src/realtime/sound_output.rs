// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the run's sound goes: nowhere until the program's own start sends it to the computer's sound outputs; then to
//! the output that the start names, else to the one that the global settings choose, else to the computer's default,
//! which also plays while the output chosen is not connected.

use std::sync::{Mutex, MutexGuard, PoisonError};

use llamatron_backend::audio::player::output_devices;
use llamatron_backend::protocol::live::{PlayedOutput, SoundOutput};
use llamatron_model::objects::global::audio_output::{ChosenOutput, ConnectedOutput};
use llamatron_strings::{errors, fill, messages, named};

use crate::error::PlaybackError;

/// Where the run's sound goes: whether it reaches the computer's outputs, the device that the program's start names for
/// this run, and the output that the global settings choose.
struct RunOutput {
    is_silent: bool,
    named_at_start: Option<String>,
    saved: ChosenOutput,
}

impl RunOutput {
    /// The output the run plays through where it is connected: the first pair of the device named at the start, else the
    /// global settings' choice.
    fn chosen(&self) -> ChosenOutput {
        match &self.named_at_start {
            Some(device) => ChosenOutput::first_pair_of(Some(device.clone())),
            None => self.saved.clone(),
        }
    }
}

/// Where the run's sound goes; a run whose start never chooses, every test and tool among them, is silent.
static RUN_OUTPUT: Mutex<RunOutput> = Mutex::new(RunOutput {
    is_silent: true,
    named_at_start: None,
    saved: ChosenOutput::first_pair_of(None),
});

/// Where the run's sound goes, to read or to change.
fn run_output() -> MutexGuard<'static, RunOutput> {
    RUN_OUTPUT.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Send the run's sound and MIDI to the computer's outputs for the rest of the run: the sound to the output named, else
/// the one that the global settings choose. Only a program's own start calls it, so that tests and tools play silently.
pub fn choose_sound_output(name: Option<String>) {
    let mut run = run_output();
    run.is_silent = false;
    run.named_at_start = name;
}

/// Play through the output that the global settings choose from now on, where the start named none; whether that is
/// another output than before.
pub(crate) fn choose_saved_output(saved: ChosenOutput) -> bool {
    let mut run = run_output();
    let before = run.chosen();
    run.saved = saved;
    run.chosen() != before
}

/// Whether the run is silent, reaching none of the computer's sound and MIDI outputs.
pub(crate) fn is_silent() -> bool {
    run_output().is_silent
}

/// The computer's sound outputs, as they are now; while the sound is silent those a test connected, so that no test's
/// screen depends on the computer.
pub fn connected_outputs() -> Vec<ConnectedOutput> {
    if is_silent() {
        #[cfg(feature = "testing")]
        return TEST_OUTPUTS.lock().map(|outputs| outputs.clone()).unwrap_or_default();
        #[cfg(not(feature = "testing"))]
        return Vec::new();
    }
    let devices = output_devices().into_iter().map(|device| ConnectedOutput {
        name: device.name,
        outputs: device.channels,
        is_default: device.is_default,
    });
    devices.collect()
}

/// The sound outputs a test connected, which are listed in place of the computer's.
#[cfg(feature = "testing")]
static TEST_OUTPUTS: Mutex<Vec<ConnectedOutput>> = Mutex::new(Vec::new());

/// Connect these sound outputs alone for the rest of a test's run, each by its name and how many outputs it has, the
/// first the computer's default: what is played through them is heard by no one.
#[cfg(feature = "testing")]
pub fn connect_test_outputs(outputs: &[(&str, usize)]) {
    let connected = outputs.iter().enumerate().map(|(place, (name, outputs))| ConnectedOutput {
        name: name.to_string(),
        outputs: *outputs,
        is_default: place == 0,
    });
    if let Ok(mut test_outputs) = TEST_OUTPUTS.lock() {
        *test_outputs = connected.collect();
    }
}

/// Where a sender opened on an output sends its sound: nowhere in a silent run.
pub(crate) fn to_sound_output(played: PlayedOutput) -> SoundOutput {
    match is_silent() {
        true => SoundOutput::Silent,
        false => SoundOutput::Device(played),
    }
}

/// The output a play opens, and what the status says where it is not the one chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundOutput {
    pub played: PlayedOutput,
    pub missing_text: Option<String>,
}

/// The output a play opens now; refused where the device chosen does not have the outputs chosen.
pub(crate) fn find_sound_output() -> Result<FoundOutput, PlaybackError> {
    let chosen = run_output().chosen();
    find_output(&chosen, &connected_outputs())
}

/// The output that plays for the one chosen, among those connected: the one chosen, else the computer's default where
/// the device is not connected. A connected device without the outputs chosen is refused, so that nothing plays through
/// outputs no one chose.
fn find_output(
    chosen: &ChosenOutput,
    connected: &[ConnectedOutput],
) -> Result<FoundOutput, PlaybackError> {
    match (chosen.device_among(connected), &chosen.device) {
        (Some(device), _) if !device.has_pair(chosen.pair) => {
            let words = [
                (fill::NAME, chosen.pair_label(Some(device)).into()),
                (fill::DEVICE, device.name.as_str().into()),
            ];
            Err(PlaybackError::new(named(errors::ERR_OUTPUT_PAIR_MISSING, &words)))
        }
        (None, Some(name)) => {
            let words = [(fill::DEVICE, name.as_str().into())];
            let missing_text = Some(named(messages::MSG_AUDIO_OUTPUT_MISSING, &words));
            Ok(FoundOutput { played: PlayedOutput::default(), missing_text })
        }
        (_, device) => {
            let pair = usize::try_from(chosen.pair - 1).unwrap_or_default();
            let played = PlayedOutput { device: device.clone(), pair };
            Ok(FoundOutput { played, missing_text: None })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPEAKERS: (&str, usize) = ("Speakers", 2);
    const HEADPHONES: (&str, usize) = ("Headphones", 2);
    const INTERFACE: (&str, usize) = ("Interface", 4);
    /// What the status says while the headphones are not connected.
    const HEADPHONES_MISSING_TOLD: &str =
        "Audio output is not connected: Headphones. Playing through the system default.";

    /// The device that a play opens now, by its name; none for the computer's default.
    fn played_device() -> Option<String> {
        find_sound_output().expect("an output plays").played.device
    }

    /// The device named at the start plays in place of the global settings' choice, which a change of it leaves unheard;
    /// the computer's default plays while the device named is not connected, as the status says; and a run that names none
    /// plays the global settings' choice.
    #[test]
    fn the_device_named_at_the_start_wins_over_the_global_settings() {
        connect_test_outputs(&[SPEAKERS, HEADPHONES, INTERFACE]);
        run_output().named_at_start = Some(HEADPHONES.0.to_string());
        let saved = ChosenOutput::first_pair_of(Some(INTERFACE.0.to_string()));
        assert!(!choose_saved_output(saved), "what plays is not stopped");
        assert_eq!(played_device().as_deref(), Some(HEADPHONES.0));
        connect_test_outputs(&[SPEAKERS, INTERFACE]);
        let missing = find_sound_output().expect("the default plays");
        assert_eq!(missing.played, PlayedOutput::default());
        assert_eq!(missing.missing_text.as_deref(), Some(HEADPHONES_MISSING_TOLD));
        run_output().named_at_start = None;
        assert_eq!(played_device().as_deref(), Some(INTERFACE.0));
    }
}
