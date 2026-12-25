// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A plugin's place in the engine: each span, the MIDI due in it is written to the memory shared with the plugin's
//! process and the process is woken; live, the sound read back is the span before's, never waited for, so that the
//! audio callback waits for nothing and asks for no memory; offline, the span itself, waited for.

use std::time::Duration;

use llamatron_plugin_host::shared_block::{
    SharedBlock, SpanEvent, SpanInput, SpanTiming, MIDI_BYTES, MOST_SPAN_EVENTS,
};
use llamatron_synthesis::dsp::{FIRST_TEMPO, MOST_FRAMES};

use super::Rendering;

/// How many plugins the engine plays at once, each in a slot of its own.
pub const MOST_PLUGINS: usize = 32;
/// How many samples later than its MIDI a plugin's sound is heard live, beside the plugin's own delay: one span, since
/// the span read back is the one before (3981).
pub const LIVE_DELAY_SAMPLES: usize = super::span::SPAN;
/// How long an export waits for a plugin to finish a span before the span is silent.
const OFFLINE_DEADLINE: Duration = Duration::from_secs(10);
const SECONDS_A_MINUTE: f64 = 60.0;
const PLAYING: u32 = 1;

/// One plugin as the engine plays it: the block it crosses through, the last span asked for, the MIDI gathered for the
/// next, the sound of the span read back, and the song's place in quarter notes.
pub struct PluginSlot {
    block: SharedBlock,
    asked: u64,
    events: Vec<SpanEvent>,
    left: Vec<f32>,
    right: Vec<f32>,
    quarter_notes: f64,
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
            block,
            asked: 0,
            events: Vec::with_capacity(MOST_SPAN_EVENTS),
            left: vec![0.0; MOST_FRAMES],
            right: vec![0.0; MOST_FRAMES],
            quarter_notes: 0.0,
        }
    }

    /// Gather a MIDI message for the next span at its sample within it; one past the span's room is left out.
    pub(crate) fn take_event(&mut self, offset: usize, bytes: [u8; MIDI_BYTES]) {
        if self.events.len() < MOST_SPAN_EVENTS {
            self.events.push(SpanEvent { offset: offset as u32, bytes });
        }
    }

    /// Ask the plugin for a span with the MIDI gathered for it, and read its sound back: live the span before's,
    /// offline the span's own, waited for; silence where the plugin has not finished it.
    pub(crate) fn work_out(&mut self, request: SpanRequest) {
        let SpanRequest { start, frames, tempo, rate, rendering } = request;
        let tempo = if tempo > 0.0 { tempo } else { FIRST_TEMPO };
        let timing = SpanTiming {
            tempo,
            quarter_notes: self.quarter_notes,
            sample: start,
            playing: PLAYING,
        };
        self.quarter_notes += frames as f64 / rate * tempo / SECONDS_A_MINUTE;
        self.asked += 1;
        let input = SpanInput { frames, timing, events: &self.events };
        let is_asked = self.block.ask(self.asked, &input);
        self.events.clear();
        let heard = match rendering {
            Rendering::Live => self.asked - 1,
            Rendering::Offline if is_asked => {
                let _ = self.block.wait_for(self.asked, OFFLINE_DEADLINE);
                self.asked
            }
            Rendering::Offline => 0,
        };
        let finished = self.block.finished(heard).filter(|(left, _)| left.len() == frames);
        match finished.filter(|_| heard > 0) {
            Some((left, right)) => {
                self.left[..frames].copy_from_slice(left);
                self.right[..frames].copy_from_slice(right);
            }
            None => {
                self.left[..frames].fill(0.0);
                self.right[..frames].fill(0.0);
            }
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
    use llamatron_midi::NOTE_ON;
    use llamatron_plugin_host::commands::{PluginAnswer, PluginState, ProcessingMode};
    use llamatron_test_plugins::{make_bundle, test_folder, ModuleInfo, TestPluginKind};

    use super::*;
    use crate::engine::span::SPAN;
    use crate::engine::{AudioEngine, MidiEvent, MidiTarget};
    use crate::plugin_process::{PluginLoad, PluginProcess};

    const RATE: f64 = 48_000.0;
    const SLOT: usize = 3;
    const SPANS: usize = 16;
    const NOTE_SAMPLE: i64 = 5 * SPAN as i64 + 17;
    const PITCH: u8 = 69;
    const VELOCITY: u8 = 100;
    const ANSWER_DEADLINE: Duration = Duration::from_secs(10);
    /// How long a live test gives the plugin's process to finish each span before the next is asked for.
    const SPAN_WAIT: Duration = Duration::from_millis(20);

    /// The test synth's process, loaded in a mode, and an engine of the same kind playing it in a slot, a note sent
    /// to it at a sample.
    fn engine_playing_the_test_synth(mode: ProcessingMode) -> (AudioEngine, PluginProcess) {
        let folder = test_folder().join(format!("{mode:?}"));
        let bundle = make_bundle(&folder, TestPluginKind::Synth, ModuleInfo::Absent);
        let state = PluginState::default();
        let load = PluginLoad { bundle, class: None, rate: RATE, mode, state };
        let process = PluginProcess::start(&load).unwrap();
        let answer = process.wait_for_answer(ANSWER_DEADLINE);
        assert!(matches!(answer, Some(PluginAnswer::Loaded { .. })), "{answer:?}");
        let mut engine = match mode {
            ProcessingMode::Realtime => AudioEngine::new(RATE, None),
            ProcessingMode::Offline => AudioEngine::offline(RATE),
        };
        let block = SharedBlock::open(process.block()).unwrap();
        engine.set_plugin(SLOT, Some(Box::new(PluginSlot::new(block))));
        let target = MidiTarget::Plugin(SLOT);
        let (status, first, second) = (NOTE_ON, PITCH, VELOCITY);
        engine.schedule_midi(MidiEvent {
            sample: NOTE_SAMPLE,
            order: 0,
            target,
            status,
            first,
            second,
        });
        (engine, process)
    }

    /// The first sample of the engine's left side that is heard, over some spans played one by one: live, each span
    /// given time to be finished before the next is asked for, as the sound card gives it.
    fn first_heard(engine: &mut AudioEngine, mode: ProcessingMode) -> Option<usize> {
        let mut left = vec![0.0; SPAN * SPANS];
        let mut right = vec![0.0; SPAN * SPANS];
        for span in 0..SPANS {
            let place = span * SPAN;
            engine.render(
                place as i64,
                &mut left[place..place + SPAN],
                &mut right[place..place + SPAN],
            );
            if mode == ProcessingMode::Realtime {
                std::thread::sleep(SPAN_WAIT);
            }
        }
        left.iter().position(|sample| *sample != 0.0)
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
}
