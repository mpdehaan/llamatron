// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The warning when a set opens whose tracks play through instruments that cannot sound on this computer: an instrument
//! playing through FluidSynth where FluidSynth is not installed, and one whose MIDI device this computer does not list,
//! such as a set saved on another computer. Each is told once, in one dialog, as the set opens. Only the instruments some
//! track of some song plays through count, and nothing about the set changes: it keeps every device, so that it plays
//! again where the device is, and the Instrument page can choose another.

use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::setlist::Setlist;
use llamatron_names::file_format::FLUIDSYNTH_DEVICE;
use llamatron_names::fill;
#[cfg(test)]
use llamatron_names::playback_names;
use llamatron_strings::{errors, named};

use crate::dialogs::MessageDialog;
use crate::page_core::app::App;
use crate::playback::realtime::backend::device_port_names;

/// The instruments some track of some song plays through, the set's in its order and then those tracks hold.
fn instruments_played(setlist: &Setlist) -> Vec<(&str, &Instrument)> {
    let mut played = Vec::new();
    for song in setlist.song_names() {
        let Some(song) = setlist.song(song) else {
            continue;
        };
        for track in song.track_names() {
            if let Some(name) = song.track(track).and_then(|track| track.instrument_name()) {
                played.push(name);
            }
        }
    }
    let mut instruments = setlist.sounding_instruments();
    instruments.retain(|(name, held)| {
        let is_the_sets = setlist
            .instrument(name)
            .is_some_and(|listed| std::ptr::eq(listed, *held));
        !is_the_sets || played.iter().any(|each| each == name)
    });
    instruments
}

/// What an instrument can sound through on this computer: FluidSynth where it is installed, and the ports connected.
pub struct Outputs {
    pub fluidsynth_installed: bool,
    pub connected: Vec<String>,
}

/// The dialog's lines: FluidSynth's once, where an instrument played through uses it and it is not installed, then each
/// instrument played through whose device is not connected.
pub fn silent_instrument_lines(setlist: &Setlist, outputs: &Outputs) -> Vec<String> {
    let mut lines = Vec::new();
    let played: Vec<(&str, &str)> = instruments_played(setlist)
        .into_iter()
        .filter_map(|(name, held)| Some((name, held.played_device()?)))
        .collect();
    if !outputs.fluidsynth_installed
        && played
            .iter()
            .any(|(_, device)| *device == FLUIDSYNTH_DEVICE)
    {
        lines.push(errors::ERR_FLUIDSYNTH_WILL_NOT_SOUND.to_string());
    }
    for (name, device) in &played {
        let is_connected = outputs.connected.iter().any(|port| port == device);
        if *device != FLUIDSYNTH_DEVICE && !is_connected {
            lines.push(named(
                errors::ERR_DEVICE_WILL_NOT_SOUND,
                &[
                    (fill::INSTRUMENT, (*name).into()),
                    (fill::DEVICE, (*device).into()),
                ],
            ));
        }
    }
    lines
}

/// Tell in a dialog which of the open set's instruments will not sound here, if any.
pub fn warn_of_silent_instruments(app: &mut App) {
    let outputs = Outputs {
        fluidsynth_installed: app.fluidsynth_installed,
        connected: device_port_names(),
    };
    let lines = silent_instrument_lines(app.document.setlist(), &outputs);
    if !lines.is_empty() {
        app.show_dialog(Box::new(MessageDialog::new(
            errors::ERR_SILENT_INSTRUMENTS_TITLE,
            lines,
        )));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::sets::read_set;

    /// A set's instruments are told where FluidSynth is missing and where a device is not connected, an instrument no
    /// track plays through and a connected device never.
    #[test]
    fn only_instruments_played_through_and_unheard_are_told() {
        let setlist = read_set("pages/silent_instruments.yml");
        let connected = vec!["a connected port".to_string()];
        let without_fluidsynth = Outputs {
            fluidsynth_installed: false,
            connected: connected.clone(),
        };
        let lines = silent_instrument_lines(&setlist, &without_fluidsynth);
        let missing = named(
            errors::ERR_DEVICE_WILL_NOT_SOUND,
            &[
                (fill::INSTRUMENT, playback_names::AWAY.into()),
                (fill::DEVICE, "another computer's port".into()),
            ],
        );
        assert_eq!(
            lines,
            vec![errors::ERR_FLUIDSYNTH_WILL_NOT_SOUND.to_string(), missing]
        );
        let with_fluidsynth = Outputs {
            fluidsynth_installed: true,
            connected,
        };
        let told = silent_instrument_lines(&setlist, &with_fluidsynth);
        assert_eq!(told.len(), 1);
    }
}
