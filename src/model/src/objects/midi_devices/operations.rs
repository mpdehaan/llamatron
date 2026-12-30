// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the buttons on the Instrument page of a track that plays a MIDI device do: a new device started, the track's
//! saved among the computer's, and the track's deleted.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_strings::text::window::ActionTitle;
use llamatron_strings::{fill, messages, midi_devices, named};

use super::settings::NAME;
use super::MidiDevice;
use crate::addresses::scope::{EditScope, ReadScope};
use crate::commands::dialog::Dialog;
use crate::commands::operation::{Change, Operation, Request, Target};
use crate::commands::outcome::Outcome;
use crate::objects::instrument::DEVICE;
use crate::objects::naming::same_name;
use crate::objects::setlist::Setlist;

/// Starts a new device on the instrument: none is chosen, and nothing of one is set. It is the computer's once saved.
pub static START_DEVICE: Operation = Operation::immediate(
    ActionTitle::NEW_DEVICE,
    Change::Edit(|edited, request, _| {
        on_instrument(edited, request, |edited, instrument| choose_device(edited, instrument, None))
    }),
);

/// Saves the instrument's device as its track plays it, a new one where the track gave it another name or names none.
pub static SAVE_DEVICE: Operation = Operation::immediate(
    ActionTitle::SAVE,
    Change::Edit(|edited, request, _| on_instrument(edited, request, save_device)),
);

/// Deletes the instrument's device, asked first, every track of the set that names it left with none.
pub static DELETE_DEVICE: Operation = Operation::asks_once(
    ActionTitle::DELETE,
    delete_device_question,
    Change::Edit(|edited, request, _| on_instrument(edited, request, delete_device)),
);

/// Whether to delete the device that an instrument names; nothing asked where it names none.
fn delete_device_question(
    scope: ReadScope<'_>,
    target: &Target,
) -> Result<Option<Dialog>, Refused> {
    let Target::Instrument(instrument) = target else { return Ok(None) };
    let question = |name: String| {
        let what = named(midi_devices::MSG_DEVICE_WHAT, &[(fill::NAME, name.into())]);
        Dialog::deletion(messages::MSG_DELETE_DEVICE_TITLE, &what, Vec::new())
    };
    Ok(device_name(scope.setlist(), instrument).map(question))
}

/// A change made for the instrument that a request is of, by its key; nothing for any other target.
fn on_instrument(
    edited: &mut EditScope<'_>,
    request: &Request,
    change: fn(&mut EditScope<'_>, &str) -> Result<(), Refused>,
) -> Result<Outcome, Refused> {
    if let Target::Instrument(instrument) = &request.target {
        change(edited, instrument)?;
    }
    Ok(Outcome::default())
}

/// The name of the device that an instrument names; none where it names none.
fn device_name(setlist: &Setlist, instrument: &str) -> Option<String> {
    setlist.instrument(instrument)?.own(&DEVICE)
}

/// An instrument's device chosen by its name, or none, with nothing of a device set by the track.
fn choose_device(
    edited: &mut EditScope<'_>,
    instrument: &str,
    name: Option<String>,
) -> Result<(), Refused> {
    edited.setlist.change_instrument(instrument, |instrument| {
        instrument.choose_device(name);
        Ok(())
    })?;
    Ok(())
}

/// The device of an instrument saved as its track plays it. Under the name of the device that the track names, in any
/// capitals, it is that device, and every track that names it follows it. Under another name it is a new device, which
/// this track alone then names, and the one that the track named stays as it was saved.
fn save_device(edited: &mut EditScope<'_>, instrument: &str) -> Result<(), Refused> {
    let devices = edited.global.midi_devices_mut();
    let Some(playing) = edited.setlist.instrument(instrument) else { return Ok(()) };
    let saved = playing.midi_device(devices).into_owned();
    let is_saved_name = |name: &String| same_name(name, &saved.get(&NAME));
    let Some(name) = playing.own(&DEVICE).filter(is_saved_name) else {
        let name = saved.own(&NAME);
        devices.save(None, saved)?;
        return choose_device(edited, instrument, name);
    };
    let before = devices.device_or_blank(Some(name.clone())).into_owned();
    let replaced = devices.device(&name).map(|_| name.as_str());
    devices.save(replaced, saved.clone())?;
    let instrument = instrument.to_string();
    edited.follow_saved_device(SavedDevice { instrument, before, saved });
    Ok(())
}

/// The device of an instrument taken out of the computer's, and out of every track that names it.
fn delete_device(edited: &mut EditScope<'_>, instrument: &str) -> Result<(), Refused> {
    let Some(name) = device_name(edited.setlist, instrument) else { return Ok(()) };
    edited.global.midi_devices_mut().delete(&name)?;
    edited.setlist.change_midi_device(&name, |_, instrument| instrument.choose_device(None));
    Ok(())
}

/// A MIDI device saved from an instrument's page: the instrument, by its key, the device as it was saved before and as
/// it is saved now.
#[derive(Clone, Debug, PartialEq)]
pub struct SavedDevice {
    instrument: String,
    before: MidiDevice,
    saved: MidiDevice,
}

impl SavedDevice {
    /// Every track of a set that names the device follows it as it is saved: the track that saved it plays what it
    /// played in that set, so that a step of the undo history gives its settings back as changes of the track.
    pub fn follow_in(&self, setlist: &mut Setlist) {
        setlist.change_midi_device(&self.before.get(&NAME), |key, instrument| {
            let before = if key == self.instrument { &self.before } else { &self.saved };
            instrument.follow_saved_device(before, &self.saved);
        });
    }
}
