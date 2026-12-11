// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The real-time sender: the tracker's events, sent on time through MIDI ports, the built-in synths and FluidSynth, on a
//! thread of its own. The engine (engine.rs) holds the events and knows what sounds; the outputs (outputs.rs) are the
//! ports; this module is the thread's loop.

pub mod engine;
pub mod outputs;

#[cfg(target_os = "macos")]
pub mod coremidi;

use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

use engine::{SenderLoop, TimedEvent};

use crate::audio::clock;

/// How long before an event is due the immediate loop stops sleeping and spins, and how long it sleeps at a time until then.
const SPIN_SECONDS: f64 = 0.0015;
const SLEEP_SLICE_SECONDS: f64 = 0.0005;

/// What the reader asks of the sender's thread.
pub enum SenderCommand {
    Start(Option<f64>),
    Add(Vec<TimedEvent>),
    Forget { tag: u32, after: f64 },
    StopTag(u32),
    StopAll,
    Silence(Vec<(usize, u8)>),
    Close(Sender<Closed>),
}

/// What closing hands back: the moment the timeline was started at, and with recording what each port was given.
pub struct Closed {
    pub started: Option<f64>,
    pub recordings: Vec<Vec<(f64, Vec<u8>)>>,
}

/// Spin until the engine's clock reaches a time, for the last moments before an event is due, which a sleep would
/// overshoot.
#[inline]
fn spin_until(engine: &SenderLoop, due: f64) {
    while engine.elapsed() < due {
        std::hint::spin_loop();
    }
}

/// The sender's thread: send each event when its time comes, taking the reader's commands as they arrive, until told to
/// close or the reader goes, when every sounding note is stopped first, so that nothing is left stuck on a synthesizer.
pub fn run(mut engine: SenderLoop, commands: &Receiver<SenderCommand>, delay: f64) {
    let mut started = None;
    loop {
        let due = engine.next_action();
        let mut wait = None;
        if let (Some(due), true) = (due, engine.is_started()) {
            let left = due - engine.elapsed();
            if engine.spins() {
                if left <= SPIN_SECONDS {
                    spin_until(&engine, due);
                    engine.send_due();
                    continue;
                }
                wait = Some((left - SPIN_SECONDS).min(SLEEP_SLICE_SECONDS));
            } else {
                if left <= 0.0 {
                    engine.send_due();
                    continue;
                }
                wait = Some(left);
            }
        }
        let command = match wait {
            None => commands.recv().ok(),
            Some(seconds) => match commands.recv_timeout(Duration::from_secs_f64(seconds)) {
                Ok(command) => Some(command),
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => None,
            },
        };
        let Some(command) = command else {
            engine.close();
            return;
        };
        match command {
            SenderCommand::Start(at) => {
                let at = at.unwrap_or_else(clock::now);
                started = Some(at);
                // Every port's timeline starts the built-in synths' delay later, so that MIDI waits for built-in sound.
                engine.start(at + delay);
            }
            SenderCommand::Add(events) => engine.add(events),
            SenderCommand::Forget { tag, after } => engine.forget(tag, after),
            SenderCommand::StopTag(tag) => engine.stop_tag(tag),
            SenderCommand::StopAll => engine.stop_all(),
            SenderCommand::Silence(channels) => engine.silence(&channels),
            SenderCommand::Close(answer) => {
                engine.close();
                let _ = answer.send(Closed { started, recordings: engine.recordings() });
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use llamatron_midi::{NOTE_OFF, NOTE_ON};
    use outputs::PortOutput;

    use super::*;

    /// The made-up note the tests send: its pitch and velocity.
    const PITCH: u8 = 60;
    const VELOCITY: u8 = 100;

    #[test]
    fn a_stop_silences_a_sounding_note_and_forgets_what_is_still_to_come() {
        let mut engine = SenderLoop::new(
            vec![PortOutput::Recording { sent: Vec::new(), scheduled: false }],
            false,
        );
        engine.start(clock::now() - 1.0);
        engine.add(vec![TimedEvent {
            seconds: 0.0,
            tag: 1,
            port: 0,
            channel: 0,
            kind: NOTE_ON,
            number: PITCH,
            value: VELOCITY,
        }]);
        let long_after = 50.0;
        engine.add(vec![TimedEvent {
            seconds: long_after,
            tag: 1,
            port: 0,
            channel: 0,
            kind: NOTE_OFF,
            number: PITCH,
            value: 0,
        }]);
        engine.send_due();
        engine.stop_tag(1);
        let sent: Vec<Vec<u8>> = engine.recordings()[0].iter().map(|item| item.1.clone()).collect();
        assert_eq!(sent, vec![vec![NOTE_ON, PITCH, VELOCITY], vec![NOTE_OFF, PITCH, 0]]);
        assert_eq!(engine.next_action(), None);
    }
}
