// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The real-time sender: playback's events, sent on time through MIDI ports, the built-in synths and FluidSynth, on a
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
use crate::engine::recording::RecordingTap;
use crate::protocol::answers::{ClosingReport, PortRecording};

/// How long before an event is due the immediate loop stops sleeping and spins, and how long it sleeps at a time until then.
const SPIN_SECONDS: f64 = 0.0015;
const SLEEP_SLICE_SECONDS: f64 = 0.0005;

/// What the reader asks of the sender's thread; a close gives every port's name, in the order of the ports, for the
/// report closing hands back.
pub enum SenderCommand {
    Start(Option<f64>),
    Add(Vec<TimedEvent>),
    Forget {
        tag: u32,
        after: f64,
    },
    StopTag(u32),
    /// Everything stopped but the notes of the tags kept.
    StopAll(Vec<u32>),
    Silence(Vec<(usize, u8)>),
    /// What a tap is on recorded from a moment on the timeline on, or nothing.
    Record {
        start: f64,
        tap: Option<Box<RecordingTap>>,
    },
    Close(Vec<String>, Sender<ClosingReport>),
}

/// What closing hands back: the moment the timeline was started at, and what each port was given, named in the order of
/// the ports; the sound card's timing is the daemon's to add.
fn closing_report(engine: &SenderLoop, started: Option<f64>, ports: Vec<String>) -> ClosingReport {
    let recordings = ports
        .into_iter()
        .zip(engine.recordings())
        .map(|(port, sent)| PortRecording { port, sent })
        .collect();
    ClosingReport { started, recordings, statistics: None }
}

/// Spin until the engine's clock reaches a time, for the last moments before an event is due, which a sleep would
/// overshoot.
#[inline]
fn spin_until(engine: &SenderLoop, due: f64) {
    while engine.elapsed() < due {
        std::hint::spin_loop();
    }
}

/// What the sender's loop does next: send the events now due, or wait for the reader's next command, at most a time in
/// seconds, or for as long as it takes where nothing is due.
enum SenderNextStep {
    Send,
    Wait(Option<f64>),
}

/// What the sender's loop does next; an immediate loop spins through the last moments before an event is due.
#[inline]
fn next_step(engine: &SenderLoop) -> SenderNextStep {
    let Some(due) = engine.next_action().filter(|_| engine.is_started()) else {
        return SenderNextStep::Wait(None);
    };
    let left = due - engine.elapsed();
    if !engine.spins() {
        return if left <= 0.0 { SenderNextStep::Send } else { SenderNextStep::Wait(Some(left)) };
    }
    if left > SPIN_SECONDS {
        return SenderNextStep::Wait(Some((left - SPIN_SECONDS).min(SLEEP_SLICE_SECONDS)));
    }
    spin_until(engine, due);
    SenderNextStep::Send
}

/// The sender's thread: send each event when its time comes, taking the reader's commands as they arrive, until told to
/// close or the reader goes, when every sounding note is stopped first, so that nothing is left stuck on a synthesizer.
pub fn run(mut engine: SenderLoop, commands: &Receiver<SenderCommand>, delay: f64) {
    let mut started = None;
    loop {
        let wait = match next_step(&engine) {
            SenderNextStep::Send => {
                engine.send_due();
                continue;
            }
            SenderNextStep::Wait(wait) => wait,
        };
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
            SenderCommand::StopAll(kept) => engine.stop_all(&kept),
            SenderCommand::Silence(channels) => engine.silence(&channels),
            SenderCommand::Record { start, tap } => engine.record(start, tap),
            SenderCommand::Close(ports, answer) => {
                engine.close();
                let _ = answer.send(closing_report(&engine, started, ports));
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use llamatron_midi::{CONTROL_CHANGE, ENDING_CONTROLS, NOTE_OFF, NOTE_ON};
    use llamatron_synthesis::synth::note_details::NoteDetails;
    use outputs::{PortOutput, RecordedPort};

    use super::*;
    use crate::protocol::live::SendTiming;

    /// The made-up note the tests send: its pitch and velocity.
    const PITCH: u8 = 60;
    const VELOCITY: u8 = 100;

    /// The made-up note's start or end at a moment.
    fn note_event(kind: u8, value: u8, seconds: f64) -> TimedEvent {
        let details = NoteDetails::default();
        TimedEvent { seconds, tag: 1, port: 0, channel: 0, kind, number: PITCH, value, details }
    }

    /// An engine with one port, which records, on an output that works its sound out a delay ahead.
    fn engine(timing: SendTiming, delay: f64) -> SenderLoop {
        let scheduled = timing != SendTiming::Immediate;
        let port = RecordedPort::new("a MIDI port", scheduled);
        SenderLoop::new(vec![PortOutput::Recording(port)], timing, delay)
    }

    /// An output that works its sound out long before it is heard is handed each event before that, so that no note is
    /// late.
    #[test]
    fn a_slow_outputs_events_are_handed_over_before_their_sound_is_worked_out() {
        let (delay, moment) = (0.25, 10.0);
        let mut engine = engine(SendTiming::Timestamped, delay);
        engine.add(vec![note_event(NOTE_ON, VELOCITY, moment)]);
        assert!(engine.next_action().is_some_and(|handed| handed < moment - delay));
    }

    #[test]
    fn a_stop_silences_a_sounding_note_and_forgets_what_is_still_to_come() {
        let mut engine = engine(SendTiming::Immediate, 0.0);
        engine.start(clock::now() - 1.0);
        let long_after = 50.0;
        engine.add(vec![note_event(NOTE_ON, VELOCITY, 0.0), note_event(NOTE_OFF, 0, long_after)]);
        engine.send_due();
        engine.stop_tag(1);
        let sent: Vec<Vec<u8>> = engine.recordings()[0].iter().map(|item| item.1.clone()).collect();
        assert_eq!(sent, vec![vec![NOTE_ON, PITCH, VELOCITY], vec![NOTE_OFF, PITCH, 0]]);
        assert_eq!(engine.next_action(), None);
    }

    /// The messages an engine sent for the note of the tests, in order.
    fn sent_notes(engine: &SenderLoop) -> Vec<Vec<u8>> {
        let recordings = engine.recordings();
        let sent = recordings[0].iter().map(|item| item.1.clone());
        sent.filter(|message| matches!(message[0], NOTE_ON | NOTE_OFF)).collect()
    }

    /// A note that two tracks play at once on one instrument ends with the last of them, whether each ends by itself or
    /// is stopped.
    #[test]
    fn a_note_that_two_tags_sound_ends_with_the_last_of_them() {
        let (first, second) = (1, 2);
        let mut engine = engine(SendTiming::Immediate, 0.0);
        engine.start(clock::now() - 1.0);
        let of = |tag: u32, kind: u8, value: u8| TimedEvent { tag, ..note_event(kind, value, 0.0) };
        let both = [of(first, NOTE_ON, VELOCITY), of(second, NOTE_ON, VELOCITY)];
        let (started, ended) = (vec![NOTE_ON, PITCH, VELOCITY], vec![NOTE_OFF, PITCH, 0]);
        engine.add(both.to_vec());
        engine.send_due();
        engine.stop_tag(first);
        assert_eq!(sent_notes(&engine), vec![started.clone(); both.len()], "still sounding");
        engine.stop_tag(second);
        let an_end_for_each = [vec![started; both.len()], vec![ended; both.len()]].concat();
        assert_eq!(sent_notes(&engine), an_end_for_each);
        engine.add(both.to_vec());
        engine.send_due();
        let before_ends = sent_notes(&engine).len();
        engine.add(vec![of(second, NOTE_OFF, 0)]);
        engine.send_due();
        assert_eq!(sent_notes(&engine).len(), before_ends, "still sounding");
        engine.add(vec![of(first, NOTE_OFF, 0)]);
        engine.send_due();
        assert_eq!(sent_notes(&engine), [&an_end_for_each[..], &an_end_for_each[..]].concat());
    }

    /// A note's end that waits while another track is to go on with it is sent where that track's note is taken back
    /// before its moment.
    #[test]
    fn a_note_whose_other_tag_is_forgotten_ends_with_its_own() {
        let (first, second) = (1, 2);
        let mut engine = engine(SendTiming::Timestamped, 0.0);
        engine.start(clock::now());
        let (start, middle, end) = (0.04, 0.05, 0.06);
        let of = |tag: u32, kind: u8, at: f64| TimedEvent { tag, ..note_event(kind, 0, at) };
        engine.add(vec![
            of(first, NOTE_ON, start),
            of(second, NOTE_ON, middle),
            of(first, NOTE_OFF, end),
        ]);
        engine.send_due();
        let kinds = |engine: &SenderLoop| -> Vec<u8> {
            sent_notes(engine).iter().map(|message| message[0]).collect()
        };
        assert_eq!(kinds(&engine), [NOTE_ON, NOTE_ON], "the second goes on");
        engine.forget(second, 0.0);
        assert_eq!(kinds(&engine), [NOTE_ON, NOTE_OFF]);
    }

    /// Stop ends the song's notes and sends all notes off and all sound off only on the channels where no key of a MIDI
    /// keyboard is down; a key's note, whose tag is kept, sounds on (4055 A).
    #[test]
    fn a_stop_leaves_a_keys_note_sounding_and_ends_the_channels_where_none_is_down() {
        let mut engine = engine(SendTiming::Immediate, 0.0);
        engine.start(clock::now() - 1.0);
        // The song's note is the tests' own, of tag 1 on the first channel.
        let (key_tag, key_channel) = (2, 3);
        let key_note =
            TimedEvent { tag: key_tag, channel: key_channel, ..note_event(NOTE_ON, VELOCITY, 0.0) };
        engine.add(vec![note_event(NOTE_ON, VELOCITY, 0.0), key_note]);
        engine.send_due();
        engine.stop_all(&[key_tag]);
        let sent: Vec<Vec<u8>> = engine.recordings()[0].iter().map(|item| item.1.clone()).collect();
        let song_end = vec![NOTE_OFF, PITCH, 0];
        assert!(sent.contains(&song_end), "the song's note ends: {sent:?}");
        let key_end = vec![NOTE_OFF | key_channel, PITCH, 0];
        assert!(!sent.contains(&key_end), "the key's note sounds on: {sent:?}");
        let is_ending_on = |channel: u8| {
            let ending = |message: &&Vec<u8>| message[0] == CONTROL_CHANGE | channel;
            sent.iter().filter(ending).count() == ENDING_CONTROLS.len()
        };
        assert!(is_ending_on(0), "the song's channel is ended: {sent:?}");
        assert!(!is_ending_on(key_channel), "the key's channel is not: {sent:?}");
    }
}
