// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A plugin's place in the engine: each span, the MIDI due in it is written to the memory shared with the plugin's
//! process and the process is woken; live, the sound read back is that of a span asked for before, one or more by how
//! many the sound card's chunks are long, never waited for, so that the audio callback waits for nothing and asks for no
//! memory; offline, the span itself, waited for.

use std::time::Duration;

use llamatron_midi::{CHANNELS, CONTROL_CHANGE, ENDING_CONTROLS};
use llamatron_plugin_host::commands::ProcessingMode;
use llamatron_plugin_host::shared_block::{
    SharedBlock, SpanEvent, SpanInput, SpanTiming, MIDI_BYTES, MOST_SPAN_EVENTS,
};
use llamatron_synthesis::dsp::{FIRST_TEMPO, MOST_FRAMES};

use super::late_endings::cut_to_endings;
use super::span::SPAN;
use super::Rendering;

/// How many plugins the engine plays at once, each in a slot of its own.
pub const MOST_PLUGINS: usize = 32;
/// How many spans later than it is asked for a plugin's sound is heard live until its engine says otherwise: one, since
/// the span read back is the one before (3981).
pub(crate) const SHORTEST_RESERVE: usize = 1;
/// How many spans more than its sound waits a plugin may be behind before it is asked for no more.
const MOST_BEHIND: usize = 3;
/// How long an export waits for a plugin to finish a span before the span is silent.
const OFFLINE_DEADLINE: Duration = Duration::from_secs(10);
const SECONDS_A_MINUTE: f64 = 60.0;
const PLAYING: u32 = 1;

/// One plugin synth as the engine plays it: the crossing of its spans, the MIDI gathered for the next, and the sound
/// of the span read back.
pub struct PluginSlot {
    crossing: SpanCrossing,
    events: Vec<SpanEvent>,
    left: Vec<f32>,
    right: Vec<f32>,
}

/// The spans of one plugin, a synth's or an effect's, crossing through its block, whose queue says which span is next,
/// and the song's place in quarter notes.
pub(crate) struct SpanCrossing {
    block: SharedBlock,
    quarter_notes: f64,
    /// How many spans later than it is asked for a span is read back live, and the last span read back.
    reserve: usize,
    last_read: u64,
}

/// What a span gives a plugin and takes back: its MIDI, the sound going in (none for a synth), and the room for the
/// sound read back, as long as the span.
pub(crate) struct SpanSound<'a> {
    pub(crate) events: &'a [SpanEvent],
    pub(crate) input: (&'a [f32], &'a [f32]),
    pub(crate) output: (&'a mut [f32], &'a mut [f32]),
}

impl SpanCrossing {
    pub(crate) fn new(block: SharedBlock) -> SpanCrossing {
        SpanCrossing { block, quarter_notes: 0.0, reserve: SHORTEST_RESERVE, last_read: 0 }
    }

    /// Read each span back so many spans later than it is asked for, live, from now on.
    pub(crate) fn set_reserve(&mut self, spans: usize) {
        self.reserve = spans;
    }

    /// Whether the plugin's process plays for the sound card or an export.
    pub(crate) fn rendering(&self) -> Rendering {
        match self.block.mode() {
            ProcessingMode::Realtime => Rendering::Live,
            ProcessingMode::Offline => Rendering::Offline,
        }
    }

    /// How many samples later than the span it is asked for a sound is read back: the plugin's own delay, and live the
    /// more that reading an earlier span adds.
    pub(crate) fn delay(&self) -> usize {
        let crossed = match self.rendering() {
            Rendering::Live => self.reserve * SPAN,
            Rendering::Offline => 0,
        };
        self.block.plugin_delay() + crossed
    }

    /// Ask the plugin for a span, and read its sound back: live that of the span asked for its reserve before, offline
    /// the span's own, waited for; silence where the plugin has not finished it, or where it was read back already, as
    /// after the reserve grew. Whether the plugin took the span: one too far behind takes none.
    pub(crate) fn cross(&mut self, request: SpanRequest, sound: SpanSound<'_>) -> bool {
        let SpanRequest { start, frames, tempo, rate, rendering } = request;
        let tempo = if tempo > 0.0 { tempo } else { FIRST_TEMPO };
        let timing = SpanTiming {
            tempo,
            quarter_notes: self.quarter_notes,
            sample: start,
            playing: PLAYING,
        };
        self.quarter_notes += frames as f64 / rate * tempo / SECONDS_A_MINUTE;
        let input = SpanInput { frames, timing, events: sound.events, sound: sound.input };
        let asked = self.block.ask(&input, self.reserve + MOST_BEHIND);
        let heard = match rendering {
            Rendering::Live => asked.map(|span| span.saturating_sub(self.reserve as u64)),
            Rendering::Offline => {
                asked.filter(|span| self.block.wait_for(*span, OFFLINE_DEADLINE).is_ok())
            }
        };
        let heard = heard.filter(|span| *span > self.last_read);
        let finished = heard.and_then(|span| Some((span, self.block.finished(span)?)));
        let (left, right) = sound.output;
        match finished.filter(|(_, (read, _))| read.len() == frames) {
            Some((span, (read_left, read_right))) => {
                self.last_read = span;
                left[..frames].copy_from_slice(read_left);
                right[..frames].copy_from_slice(read_right);
            }
            None => {
                left[..frames].fill(0.0);
                right[..frames].fill(0.0);
            }
        }
        asked.is_some()
    }
}

/// What a span asks of a plugin beside its MIDI: where it starts, how long it is, the tempo and the sample rate, and
/// whether it is worked out live or offline.
#[derive(Clone, Copy)]
pub(crate) struct SpanRequest {
    pub(crate) start: i64,
    pub(crate) frames: usize,
    pub(crate) tempo: f64,
    pub(crate) rate: f64,
    pub(crate) rendering: Rendering,
}

impl PluginSlot {
    /// A slot that plays through a plugin's block, made away from the audio thread.
    pub fn new(block: SharedBlock) -> PluginSlot {
        PluginSlot {
            crossing: SpanCrossing::new(block),
            events: Vec::with_capacity(MOST_SPAN_EVENTS),
            left: vec![0.0; MOST_FRAMES],
            right: vec![0.0; MOST_FRAMES],
        }
    }

    /// Hear each span so many spans later than it is asked for, live, from now on.
    pub(crate) fn set_reserve(&mut self, spans: usize) {
        self.crossing.set_reserve(spans);
    }

    /// Gather a MIDI message for the next span at its sample within it; one past the span's room is left out.
    pub(crate) fn take_event(&mut self, offset: usize, bytes: [u8; MIDI_BYTES]) {
        if self.events.len() < MOST_SPAN_EVENTS {
            self.events.push(SpanEvent { offset: offset as u32, bytes });
        }
    }

    /// Silence the plugin from the next span on: the MIDI gathered for it dropped but what ends notes, and all notes off
    /// and all sound off sent on every channel at the span's start, as the emergency stop silences a MIDI device.
    pub(crate) fn silence(&mut self) {
        cut_to_endings(&mut self.events);
        for channel in 0..CHANNELS as u8 {
            for number in ENDING_CONTROLS {
                self.take_event(0, [CONTROL_CHANGE | channel, number, 0]);
            }
        }
    }

    /// Ask the plugin for a span with the MIDI gathered for it, and read its sound back: live an earlier span's, offline
    /// the span's own, waited for; silence where the plugin has not finished it. What ends notes in a span the
    /// plugin is too far behind to take is sent with the next.
    pub(crate) fn work_out(&mut self, request: SpanRequest) {
        let output = (&mut self.left[..], &mut self.right[..]);
        let sound = SpanSound { events: &self.events, input: (&[], &[]), output };
        if self.crossing.cross(request, sound) {
            self.events.clear();
        } else {
            cut_to_endings(&mut self.events);
        }
    }

    /// The two sides of the span read back.
    pub(crate) fn sides_mut(&mut self, frames: usize) -> (&mut [f32], &mut [f32]) {
        (&mut self.left[..frames], &mut self.right[..frames])
    }
}

#[cfg(test)]
#[cfg(target_os = "macos")]
mod tests {
    use llamatron_midi::{
        ALL_NOTES_OFF, ALL_SOUND_OFF, CHANNELS, CONTROLLER_NUMBERS, DATA_TOP, NOTE_NUMBERS,
        NOTE_OFF, NOTE_ON, SOSTENUTO_PEDAL, SUSTAIN_PEDAL,
    };
    use llamatron_plugin_host::commands::{PluginState, ProcessingMode};
    use llamatron_plugin_host::shared_block::MOST_SENT_EVENTS;
    use llamatron_test_plugins::{test_folder, TestPluginKind};

    use super::*;
    use crate::engine::{AudioEngine, MidiEvent, MidiTarget};
    use crate::loaded_test_plugin::{loaded_test_plugin, RATE};
    use crate::plugin_process::PluginProcess;

    const SLOT: usize = 3;
    const SPANS: usize = 16;
    const NOTE_SAMPLE: i64 = 5 * SPAN as i64 + 17;
    /// Where a note that ends within the spans played ends, the spans after it left to fall silent.
    const NOTE_END_SAMPLE: i64 = 9 * SPAN as i64;
    const NO_VELOCITY: u8 = 0;
    /// Quieter than this share of what sounds on, a span's notes have ended; what is left of every note of a span at
    /// once is the mix's own tail, the same however hard they were struck.
    const FAR_QUIETER: f32 = 0.1;
    /// The softest velocity, so that every note sounding at once stays under the output's safety guard.
    const SOFT_VELOCITY: u8 = 1;
    /// Quieter than this share of a note's level, the note has ended and only the mix's own fading tail is left.
    const ENDED_SHARE: f32 = 0.01;
    const PITCH: u8 = 69;
    const VELOCITY: u8 = 100;
    /// How long a live test gives the plugin's process to finish each span before the next is asked for.
    const SPAN_WAIT: Duration = Duration::from_millis(20);

    /// The test synth's process, loaded in a mode, and an engine of the same kind playing it in a slot, a note sent
    /// to it at a sample.
    fn engine_playing_the_test_synth(mode: ProcessingMode) -> (AudioEngine, PluginProcess) {
        let process = test_synth_process(mode, &format!("{mode:?}"));
        let mut engine = engine_playing(&process, mode);
        send_note(&mut engine);
        (engine, process)
    }

    /// The test synth's process, loaded in a mode from its own folder, by a name.
    fn test_synth_process(mode: ProcessingMode, name: &str) -> PluginProcess {
        loaded_test_plugin(TestPluginKind::Synth, PluginState::default(), mode, name)
    }

    /// An engine of a mode's kind given a plugin's process in a slot of its own, as an engine that starts playing a
    /// plugin is given it.
    fn engine_playing(process: &PluginProcess, mode: ProcessingMode) -> AudioEngine {
        let mut engine = match mode {
            ProcessingMode::Realtime => AudioEngine::new(RATE, None),
            ProcessingMode::Offline => AudioEngine::offline(RATE),
        };
        let block = SharedBlock::open(process.block()).unwrap();
        engine.set_plugin(SLOT, Some(Box::new(PluginSlot::new(block))));
        engine
    }

    /// The note sent to the plugin's slot at its sample.
    fn send_note(engine: &mut AudioEngine) {
        send_message(engine, NOTE_SAMPLE, (NOTE_ON, VELOCITY));
    }

    /// A message of the note's to the plugin's slot at a sample: its status and its velocity.
    fn send_message(engine: &mut AudioEngine, sample: i64, (status, second): (u8, u8)) {
        send_bytes(engine, sample, [status, PITCH, second]);
    }

    /// A slot that asks a plugin for spans, and the plugin's side of its block, which the test plays, in a folder by a
    /// name.
    fn slot_and_process(name: &str) -> (PluginSlot, SharedBlock) {
        let folder = test_folder().join(name);
        let block = SharedBlock::create(&folder, ProcessingMode::Realtime).unwrap();
        (PluginSlot::new(block), SharedBlock::open(&folder).unwrap())
    }

    /// The slot asked for one live span.
    fn ask_span(slot: &mut PluginSlot) {
        let (tempo, rendering) = (FIRST_TEMPO, Rendering::Live);
        slot.work_out(SpanRequest { start: 0, frames: SPAN, tempo, rate: RATE, rendering });
    }

    /// The process plays every span asked of it; the MIDI it received in them, in order.
    fn play_every_span(process: &SharedBlock) -> Vec<SpanEvent> {
        let mut received = Vec::new();
        while let Some(span) = process.next_asked() {
            received.extend_from_slice(process.play(span).0.events);
            process.finish(span);
        }
        received
    }

    /// The slot asked for more spans than its process, which plays none, can be behind; the process has played the
    /// ones it was asked for by the time a later span is.
    fn ask_spans_until_late(slot: &mut PluginSlot) {
        for _ in 0..SPANS {
            ask_span(slot);
        }
    }

    /// A MIDI message of the second channel.
    fn message([kind, first, second]: [u8; MIDI_BYTES]) -> [u8; MIDI_BYTES] {
        [kind | 1, first, second]
    }

    /// Whatever ends notes in a span the plugin is too far behind to take reaches it at the start of the first span it
    /// takes again, once however often it was sent, and before that span's own notes.
    #[test]
    fn a_plugin_that_falls_behind_gets_each_ending_of_a_note_in_the_next_span_it_takes() {
        let endings = [
            [NOTE_OFF, PITCH, NO_VELOCITY],
            [NOTE_ON, PITCH, NO_VELOCITY],
            [CONTROL_CHANGE, ALL_NOTES_OFF, 0],
            [CONTROL_CHANGE, ALL_SOUND_OFF, 0],
            [CONTROL_CHANGE, SUSTAIN_PEDAL, 0],
            [CONTROL_CHANGE, SOSTENUTO_PEDAL, 0],
        ];
        let later = NOTE_SAMPLE as usize % SPAN;
        for ending in endings.map(message) {
            let (mut slot, process) = slot_and_process(&format!("{ending:?}"));
            ask_spans_until_late(&mut slot);
            for _ in 0..SPANS {
                slot.take_event(later, ending);
                ask_span(&mut slot);
            }
            assert_eq!(play_every_span(&process), [], "{ending:?} is in no span it took");
            let note = message([NOTE_ON, PITCH, VELOCITY]);
            slot.take_event(later, note);
            ask_span(&mut slot);
            let (at_start, at_note) = (0, later as u32);
            let expected = [(at_start, ending), (at_note, note)];
            let expected = expected.map(|(offset, bytes)| SpanEvent { offset, bytes });
            assert_eq!(play_every_span(&process), expected, "{ending:?}");
        }
    }

    /// What starts notes in a span the plugin is too far behind to take, a note on or a pedal pressed, is not played
    /// late.
    #[test]
    fn a_note_that_starts_while_a_plugin_is_behind_is_not_played_late() {
        for start in
            [[NOTE_ON, PITCH, VELOCITY], [CONTROL_CHANGE, SUSTAIN_PEDAL, DATA_TOP]].map(message)
        {
            let (mut slot, process) = slot_and_process(&format!("{start:?}"));
            ask_spans_until_late(&mut slot);
            slot.take_event(0, start);
            ask_span(&mut slot);
            play_every_span(&process);
            ask_span(&mut slot);
            assert_eq!(play_every_span(&process), [], "{start:?}");
        }
    }

    /// The emergency stop ends a plugin's note that no note off will end: offline, the spans after the one it is sent
    /// in are silent.
    #[test]
    fn the_emergency_stop_ends_a_plugins_note_that_sounds_on() {
        let offline = ProcessingMode::Offline;
        let (mut engine, _process) = engine_playing_the_test_synth(offline);
        let note_level = loudest(&left_side(&mut engine, offline, 0));
        engine.silence();
        let after = left_side(&mut engine, offline, SPAN * SPANS);
        let spans_after: Vec<f32> = after[SPAN..].chunks(SPAN).map(loudest).collect();
        let sounding = spans_after.iter().filter(|level| **level >= note_level * ENDED_SHARE);
        assert_eq!(sounding.count(), 0, "the note has ended: {spans_after:?} after {note_level}");
    }

    /// A live plugin given from one engine to another again and again, as it moves between the song's and Listen's,
    /// plays each engine's note at its sample: each engine's spans are the plugin's next, after those the last engine
    /// asked for.
    #[test]
    fn a_plugin_moved_to_another_engine_plays_its_notes_each_time() {
        let live = ProcessingMode::Realtime;
        let folder = "moved";
        let process = test_synth_process(live, folder);
        let mut silent_engine = engine_playing(&process, live);
        assert_eq!(first_heard(&mut silent_engine, live), None, "no note is sent to it");
        let moves = 3;
        let span_after_the_note = NOTE_SAMPLE + SPAN as i64..NOTE_SAMPLE + 2 * SPAN as i64;
        for _ in 0..moves {
            let mut engine = engine_playing(&process, live);
            send_note(&mut engine);
            send_message(&mut engine, NOTE_END_SAMPLE, (NOTE_OFF, NO_VELOCITY));
            let heard = first_heard(&mut engine, live).expect("the note is heard");
            assert!(span_after_the_note.contains(&(heard as i64)), "{heard}");
        }
    }

    /// The first sample of the engine's left side that is heard, over some spans played one by one: live, each span
    /// given time to be finished before the next is asked for, as the sound card gives it.
    fn first_heard(engine: &mut AudioEngine, mode: ProcessingMode) -> Option<usize> {
        left_side(engine, mode, 0).iter().position(|sample| *sample != 0.0)
    }

    /// The engine's left side over some spans played one by one from a sample: live, each span given time to be
    /// finished before the next is asked for, as the sound card gives it.
    fn left_side(engine: &mut AudioEngine, mode: ProcessingMode, from: usize) -> Vec<f32> {
        let mut left = vec![0.0; SPAN * SPANS];
        let mut right = vec![0.0; SPAN * SPANS];
        for span in 0..SPANS {
            let place = span * SPAN;
            let at = (from + place) as i64;
            engine.render(at, &mut left[place..place + SPAN], &mut right[place..place + SPAN]);
            if mode == ProcessingMode::Realtime {
                std::thread::sleep(SPAN_WAIT);
            }
        }
        left
    }

    /// The test synth's note is heard through the engine's mix: offline on its own span, waited for; live one span
    /// later, since the audio callback reads the span the plugin finished before and never waits for it.
    #[test]
    fn a_plugins_note_is_heard_live_one_span_after_it_is_heard_offline() {
        let (offline, live) = (ProcessingMode::Offline, ProcessingMode::Realtime);
        let (mut offline_engine, _offline_process) = engine_playing_the_test_synth(offline);
        let offline_heard = first_heard(&mut offline_engine, offline).expect("heard offline");
        let note_span = NOTE_SAMPLE..NOTE_SAMPLE + SPAN as i64;
        assert!(note_span.contains(&(offline_heard as i64)), "{offline_heard}");
        let (mut live_engine, _live_process) = engine_playing_the_test_synth(live);
        let live_heard = first_heard(&mut live_engine, live).expect("heard live");
        assert_eq!(live_heard, offline_heard + SPAN);
    }

    /// A slot emptied plays nothing more: the note sent before is not heard.
    #[test]
    fn an_emptied_slot_is_silent() {
        let offline = ProcessingMode::Offline;
        let (mut engine, _process) = engine_playing_the_test_synth(offline);
        engine.set_plugin(SLOT, None);
        assert_eq!(first_heard(&mut engine, offline), None);
    }

    /// One span filled with as many messages as one track can send in it, every note number's note on and then its
    /// note off on every channel among one change of every controller and a stop's controllers on every channel,
    /// reaches the plugin whole: its notes are heard, and every note off ends its note, the last span played far
    /// quieter than where the same notes are sent with no note off.
    #[test]
    fn a_span_as_full_as_a_track_can_send_reaches_the_plugin_whole() {
        let offline = ProcessingMode::Offline;
        let (folder, unended_folder) = ("full", "unended");
        let process = test_synth_process(offline, folder);
        let mut ended = engine_playing(&process, offline);
        let sent = send_every_note_on(&mut ended) + send_every_note_off(&mut ended);
        assert_eq!(sent, MOST_SENT_EVENTS, "a track can send no more");
        let played = left_side(&mut ended, offline, 0);
        assert!(loudest(&played[..SPAN]) > 0.0, "the notes are heard");
        let unended_process = test_synth_process(offline, unended_folder);
        let mut unended = engine_playing(&unended_process, offline);
        send_every_note_on(&mut unended);
        let sounding_on = left_side(&mut unended, offline, 0);
        let last_span = SPAN * (SPANS - 1)..;
        let (left_ended, left_sounding) =
            (loudest(&played[last_span.clone()]), loudest(&sounding_on[last_span]));
        assert!(left_ended < left_sounding * FAR_QUIETER, "{left_ended} after {left_sounding}");
    }

    /// Send at the start of the first span every note number's note on, softly, on every channel, with as many
    /// controller changes as a span has room for beside every note on and note off; how many messages were sent.
    fn send_every_note_on(engine: &mut AudioEngine) -> usize {
        let start = 0;
        let unmapped_controller = 1;
        let mut sent = 0;
        for channel in 0..CHANNELS as u8 {
            for pitch in 0..NOTE_NUMBERS as u8 {
                send_bytes(engine, start, [NOTE_ON | channel, pitch, SOFT_VELOCITY]);
                sent += 1;
            }
            for _ in ENDING_CONTROLS {
                send_bytes(engine, start, [CONTROL_CHANGE | channel, unmapped_controller, 0]);
                sent += 1;
            }
        }
        for _ in 0..CONTROLLER_NUMBERS {
            send_bytes(engine, start, [CONTROL_CHANGE, unmapped_controller, 0]);
            sent += 1;
        }
        sent
    }

    /// Send halfway through the first span every note number's note off on every channel; how many were sent.
    fn send_every_note_off(engine: &mut AudioEngine) -> usize {
        let halfway = SPAN as i64 / 2;
        let mut sent = 0;
        for channel in 0..CHANNELS as u8 {
            for pitch in 0..NOTE_NUMBERS as u8 {
                send_bytes(engine, halfway, [NOTE_OFF | channel, pitch, NO_VELOCITY]);
                sent += 1;
            }
        }
        sent
    }

    /// A MIDI message to the plugin's slot at a sample.
    fn send_bytes(
        engine: &mut AudioEngine,
        sample: i64,
        [status, first, second]: [u8; MIDI_BYTES],
    ) {
        let target = MidiTarget::Plugin(SLOT);
        engine.schedule_midi(MidiEvent { sample, order: 0, target, status, first, second });
    }

    /// The loudest of some samples, by their size.
    fn loudest(samples: &[f32]) -> f32 {
        samples.iter().fold(0.0, |most, each| most.max(each.abs()))
    }
}
