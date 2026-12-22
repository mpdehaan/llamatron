// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A MIDI destination opened through CoreMIDI, macOS's MIDI system, which takes each event ahead of time stamped with the
//! moment it should sound and delivers it then, however late the sender wakes. The stamps are host time, the very ticks
//! the daemon's clock reads (audio/clock.rs), so a moment needs only converting from seconds. What the port holds is
//! taken back by giving the port up and opening another, which drops everything it had scheduled.

use std::sync::Arc;

use coremidi::{Client, Destination, Destinations, OutputPort, PacketBuffer};

use crate::audio::clock;
use crate::constants::wire;
use crate::protocol::answers::{BackendError, BackendErrorKind};

const NOW: u64 = 0;

/// Why a destination could not be opened.
#[derive(Debug, thiserror::Error)]
pub(crate) enum PortOpenError {
    #[error("CoreMIDI would not make its client: status {0}")]
    Client(i32),
    #[error("no MIDI destination is called {0}")]
    NoDestination(String),
    #[error("CoreMIDI would not open a port to {name}: status {status}")]
    Port { name: String, status: i32 },
}

impl From<PortOpenError> for BackendError {
    /// A MIDI port that did not open, saying why.
    fn from(problem: PortOpenError) -> BackendError {
        BackendError { kind: BackendErrorKind::Port, reason: problem.to_string() }
    }
}

/// The process's one CoreMIDI client.
pub(crate) fn client() -> Result<Arc<Client>, PortOpenError> {
    Client::new(wire::LLAMATRON).map(Arc::new).map_err(PortOpenError::Client)
}

/// Every MIDI destination that has a name, with its shown name.
fn destinations() -> impl Iterator<Item = (Destination, String)> {
    (0..Destinations::count()).filter_map(Destination::from_index).filter_map(|destination| {
        let name = destination.display_name().or_else(|| destination.name())?;
        Some((destination, name))
    })
}

/// The destination of a name among destinations by their shown names, one whose name only starts with it passed over.
fn find_named<Found>(
    mut destinations: impl Iterator<Item = (Found, String)>,
    name: &str,
) -> Option<Found> {
    destinations.find(|(_, shown)| shown == name).map(|(destination, _)| destination)
}

/// Every MIDI destination's shown name, as playback lists the computer's ports.
pub fn destination_names() -> Vec<String> {
    destinations().map(|(_, name)| name).collect()
}

pub struct CoreMidiOutput {
    client: Arc<Client>,
    name: String,
    port: Option<OutputPort>,
    destination: Destination,
}

impl CoreMidiOutput {
    /// Open the destination a name picks as playback lists it.
    pub(crate) fn open(client: Arc<Client>, name: &str) -> Result<CoreMidiOutput, PortOpenError> {
        let destination = find_named(destinations(), name)
            .ok_or_else(|| PortOpenError::NoDestination(name.to_string()))?;
        let port = client
            .output_port(name)
            .map_err(|status| PortOpenError::Port { name: name.to_string(), status })?;
        Ok(CoreMidiOutput { client, name: name.to_string(), port: Some(port), destination })
    }

    pub(crate) fn send_now(&mut self, data: &[u8]) {
        self.send_stamped(data, NOW);
    }

    /// Hand an event to CoreMIDI now, to be delivered at a reading of the clock, at once when that moment has passed.
    pub(crate) fn send_at(&mut self, data: &[u8], at: f64) {
        let stamp = if at <= clock::now() { NOW } else { clock::host_ticks(at) };
        self.send_stamped(data, stamp);
    }

    /// Take back every event held for a moment not yet come, by giving the port up and opening another.
    pub(crate) fn flush(&mut self) {
        self.port = None;
        match self.client.output_port(&self.name) {
            Ok(port) => self.port = Some(port),
            Err(status) => log::error!(
                "CoreMIDI would not open a port to {} again: status {status}",
                self.name
            ),
        }
    }

    fn send_stamped(&mut self, data: &[u8], stamp: u64) {
        let Some(port) = &self.port else { return };
        let packets = PacketBuffer::new(stamp, data);
        if let Err(status) = port.send(&self.destination, &packets) {
            log::warn!("CoreMIDI would not send to {}: status {status}", self.name);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::find_named;

    /// A track set to one of two devices plays through it though one listed before it has a longer name that starts the
    /// same.
    #[test]
    fn a_device_is_found_by_its_whole_name() {
        let (longer, asked_for) = ("Bus 10", "Bus 1");
        let listed = || [longer, asked_for].map(|name| (name, name.to_string())).into_iter();
        assert_eq!(find_named(listed(), asked_for), Some(asked_for));
        assert_eq!(find_named(listed(), "Bus"), None);
    }
}
