// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The program llamatron-plugin-host as the backend uses it: a plugin loaded in a process of its own, its spans
//! played through the shared block, its state saved and restored, its delay reported, a plugin of another role
//! refused, and an effect's sound shaped.
#![cfg(all(test, target_os = "macos"))]

use std::io::{BufReader, BufWriter};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::time::Duration;

use llamatron_midi::{CONTROL_CHANGE, NOTE_OFF, NOTE_ON};
use llamatron_plugin_host::commands::{
    LoadRequest, PluginAnswer, PluginCommand, PluginRole, PluginState, ProcessingMode,
};
use llamatron_plugin_host::shared_block::{SharedBlock, SpanEvent, SpanInput, SpanTiming};
use llamatron_test_plugins::{
    make_bundle, synth_state, test_folder, ModuleInfo, TestPluginKind, LEVEL_CONTROLLER,
    STARTING_DELAY, STARTING_LEVEL,
};

const SAMPLE_RATE: f64 = 44_100.0;
const FRAMES: usize = 128;
const DEADLINE: Duration = Duration::from_secs(5);

/// A plugin's process started as the backend starts one, and the block it plays from.
#[cfg(test)]
struct TestHost {
    process: Child,
    input: BufWriter<ChildStdin>,
    output: BufReader<ChildStdout>,
    block: SharedBlock,
}

#[cfg(test)]
impl TestHost {
    /// Start the program, a block made for it in a test's folder, and load one of the test plugins' plugins.
    fn load(kind: TestPluginKind, mode: ProcessingMode) -> (TestHost, PluginAnswer) {
        TestHost::load_in(kind, PluginRole::Synth, mode)
    }

    /// Start the program and load one of the test plugins' plugins in a role.
    fn load_in(
        kind: TestPluginKind,
        role: PluginRole,
        mode: ProcessingMode,
    ) -> (TestHost, PluginAnswer) {
        let folder = test_folder();
        let bundle = make_bundle(&folder, kind, ModuleInfo::Absent);
        TestHost::load_bundle(&folder, &bundle, (role, mode))
    }

    /// Start the program, a block made for it in a test's folder, and load a plugin's bundle in a role and a mode.
    fn load_bundle(
        folder: &Path,
        bundle: &Path,
        (role, mode): (PluginRole, ProcessingMode),
    ) -> (TestHost, PluginAnswer) {
        let block = "block";
        let block_folder = folder.join(block);
        let block = SharedBlock::create(&block_folder, mode).unwrap();
        let mut process = Command::new(env!("CARGO_BIN_EXE_llamatron-plugin-host"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let input = BufWriter::new(process.stdin.take().unwrap());
        let output = BufReader::new(process.stdout.take().unwrap());
        let mut host = TestHost { process, input, output, block };
        host.send(&PluginCommand::Load(load_request(bundle, &block_folder, (role, mode))));
        let answer = host.answer();
        (host, answer)
    }

    fn send(&mut self, command: &PluginCommand) {
        command.write_to(&mut self.input).unwrap();
    }

    fn answer(&mut self) -> PluginAnswer {
        PluginAnswer::read_from(&mut self.output).unwrap()
    }

    /// Play one span with some events, waiting for it as an export does; its left channel.
    fn play(&mut self, events: &[SpanEvent]) -> Vec<f32> {
        self.play_sound(events, (&[], &[]))
    }

    /// Play one span with some events and a sound going in, waiting for it as an export does; its left channel.
    fn play_sound(&mut self, events: &[SpanEvent], sound: (&[f32], &[f32])) -> Vec<f32> {
        let input = SpanInput { frames: FRAMES, timing: SpanTiming::default(), events, sound };
        let span = self.block.ask(&input).expect("a slot is free");
        self.block.wait_for(span, DEADLINE).unwrap();
        self.block.finished(span).unwrap().0.to_vec()
    }

    /// Play spans with no events, the left channels of each joined.
    fn play_silent_spans(&mut self, count: usize) -> Vec<f32> {
        (0..count).flat_map(|_| self.play(&[])).collect()
    }

    fn end(mut self) {
        self.send(&PluginCommand::End);
        let status = self.process.wait().unwrap();
        assert!(status.success());
    }
}

fn load_request(
    bundle: &Path,
    block: &Path,
    (role, mode): (PluginRole, ProcessingMode),
) -> LoadRequest {
    LoadRequest {
        bundle: PathBuf::from(bundle),
        class: None,
        role,
        block: PathBuf::from(block),
        sample_rate: SAMPLE_RATE,
        mode,
        state: PluginState::default(),
    }
}

fn note_on(offset: u32, pitch: u8) -> SpanEvent {
    let velocity = 127;
    SpanEvent { offset, bytes: [NOTE_ON, pitch, velocity] }
}

fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |peak, sample| peak.max(sample.abs()))
}

/// The first sample that sounds.
fn first_sound(samples: &[f32]) -> Option<usize> {
    samples.iter().position(|sample| *sample != 0.0)
}

#[test]
fn the_test_synth_loads_as_a_synth_and_reports_its_delay() {
    let (host, answer) = TestHost::load(TestPluginKind::Synth, ProcessingMode::Offline);
    assert!(matches!(answer, PluginAnswer::Loaded { delay: STARTING_DELAY, .. }));
    host.end();
}

#[test]
fn a_bundle_whose_every_class_is_an_effect_is_answered_as_an_effect() {
    let (mut host, answer) = TestHost::load(TestPluginKind::Effect, ProcessingMode::Offline);
    assert_eq!(answer, PluginAnswer::IsEffect);
    assert!(host.process.wait().unwrap().success());
}

#[test]
fn a_bundle_whose_every_class_is_a_synth_is_answered_as_a_synth_when_an_effect_is_asked_for() {
    let (role, mode) = (PluginRole::Effect, ProcessingMode::Offline);
    let (mut host, answer) = TestHost::load_in(TestPluginKind::Synth, role, mode);
    assert_eq!(answer, PluginAnswer::IsSynth);
    assert!(host.process.wait().unwrap().success());
}

#[test]
fn the_test_effect_loaded_as_an_effect_shapes_the_sound_going_in() {
    let (role, mode) = (PluginRole::Effect, ProcessingMode::Offline);
    let (mut host, answer) = TestHost::load_in(TestPluginKind::Effect, role, mode);
    assert!(matches!(answer, PluginAnswer::Loaded { .. }), "{answer:?}");
    let level_in = 0.5;
    let near = 1e-6;
    let (left, right) = (vec![level_in; FRAMES], vec![-level_in; FRAMES]);
    let sound = host.play_sound(&[], (&left, &right));
    assert!((peak(&sound) - level_in * STARTING_LEVEL).abs() < near, "{}", peak(&sound));
    host.end();
}

#[test]
fn a_note_played_in_a_span_comes_back_as_the_synths_sound_at_its_sample() {
    let (mut host, _) = TestHost::load(TestPluginKind::Synth, ProcessingMode::Offline);
    let offset = 32;
    let pitch = 69;
    let nearly_whole = 0.9;
    let sound = host.play(&[note_on(offset, pitch)]);
    assert_eq!(first_sound(&sound), Some(offset as usize + 1));
    assert!(peak(&sound) > STARTING_LEVEL * nearly_whole);
    let stopped = [SpanEvent { offset: 0, bytes: [NOTE_OFF, pitch, 0] }];
    host.play(&stopped);
    assert_eq!(peak(&host.play(&[])), 0.0);
    host.end();
}

#[test]
fn a_span_with_no_notes_is_silent() {
    let (mut host, _) = TestHost::load(TestPluginKind::Synth, ProcessingMode::Realtime);
    let spans = 4;
    assert_eq!(peak(&host.play_silent_spans(spans)), 0.0);
    host.end();
}

#[test]
fn a_saved_state_given_back_sounds_as_it_did_when_saved() {
    let (mut host, _) = TestHost::load(TestPluginKind::Synth, ProcessingMode::Offline);
    let delay = 0;
    let level = 0.25;
    let changed = PluginState { component: synth_state(delay, level), controller: Vec::new() };
    host.send(&PluginCommand::RestoreState(changed.clone()));
    host.send(&PluginCommand::SaveState);
    assert_eq!(host.answer(), PluginAnswer::State(changed));
    let pitch = 69;
    let near = 0.01;
    let sound = host.play(&[note_on(0, pitch)]);
    assert!((peak(&sound) - level).abs() < near);
    host.end();
}

#[test]
fn a_new_delay_is_reported_and_the_sound_comes_that_much_later() {
    let (mut host, _) = TestHost::load(TestPluginKind::Synth, ProcessingMode::Offline);
    let delay = 512;
    host.send(&PluginCommand::RestoreState(PluginState {
        component: synth_state(delay, STARTING_LEVEL),
        controller: Vec::new(),
    }));
    assert_eq!(host.answer(), PluginAnswer::DelayChanged { delay });
    let pitch = 69;
    let mut sound = host.play(&[note_on(0, pitch)]);
    let spans = 5;
    sound.extend(host.play_silent_spans(spans));
    assert_eq!(first_sound(&sound), Some(delay as usize + 1));
    host.end();
}

#[test]
fn the_channel_volume_moves_the_synths_level_through_its_midi_mapping() {
    let (mut host, _) = TestHost::load(TestPluginKind::Synth, ProcessingMode::Offline);
    let quiet = 32;
    let volume = SpanEvent { offset: 0, bytes: [CONTROL_CHANGE, LEVEL_CONTROLLER, quiet] };
    let pitch = 69;
    let (loudest, near) = (127.0, 0.01);
    let sound = host.play(&[volume, note_on(0, pitch)]);
    let expected = f32::from(quiet) / loudest;
    assert!((peak(&sound) - expected).abs() < near);
    host.end();
}

#[test]
fn a_backend_that_goes_away_ends_the_plugins_process() {
    let (host, _) = TestHost::load(TestPluginKind::Synth, ProcessingMode::Realtime);
    let TestHost { mut process, input, .. } = host;
    drop(input);
    assert!(process.wait().unwrap().success());
}

/// The test synth shows no window, but edits its level as it is asked for one, as a person would in a window.
#[test]
fn opening_the_window_of_a_plugin_with_no_window_is_answered_as_closed_and_its_edit_as_edited() {
    let (mut host, _) = TestHost::load(TestPluginKind::Synth, ProcessingMode::Realtime);
    host.send(&PluginCommand::OpenWindow { title: String::from("bass: Test Synth") });
    assert_eq!(host.answer(), PluginAnswer::WindowClosed);
    assert_eq!(host.answer(), PluginAnswer::Edited);
    host.end();
}

/// The VST3 folder the installed synth and effect of the person's tests are in.
const INSTALLED: &str = "/Library/Audio/Plug-Ins/VST3";

#[test]
#[ignore = "a person's: loads the Surge XT synth installed on this computer; run with cargo test -- --ignored"]
fn the_installed_surge_xt_loads_as_a_synth_and_plays_a_note() {
    let folder = test_folder();
    let bundle = Path::new(INSTALLED).join("Surge XT.vst3");
    let as_synth = (PluginRole::Synth, ProcessingMode::Offline);
    let (mut host, answer) = TestHost::load_bundle(&folder, &bundle, as_synth);
    assert!(matches!(answer, PluginAnswer::Loaded { .. }), "{answer:?}");
    let pitch = 60;
    let spans = 100;
    let heard = 0.01;
    let mut sound = host.play(&[note_on(0, pitch)]);
    sound.extend(host.play_silent_spans(spans));
    assert!(peak(&sound) > heard);
    host.send(&PluginCommand::SaveState);
    assert!(matches!(host.answer(), PluginAnswer::State(state) if !state.component.is_empty()));
    host.end();
}

#[test]
#[ignore = "a person's: loads the Surge XT Effects installed on this computer; run with cargo test -- --ignored"]
fn the_installed_surge_xt_effects_is_answered_as_an_effect_and_loads_as_one() {
    let folder = test_folder();
    let bundle = Path::new(INSTALLED).join("Surge XT Effects.vst3");
    let as_synth = (PluginRole::Synth, ProcessingMode::Offline);
    let (_host, answer) = TestHost::load_bundle(&folder, &bundle, as_synth);
    assert_eq!(answer, PluginAnswer::IsEffect);
    let as_effect = (PluginRole::Effect, ProcessingMode::Offline);
    let (host, answer) = TestHost::load_bundle(&test_folder(), &bundle, as_effect);
    assert!(matches!(answer, PluginAnswer::Loaded { .. }), "{answer:?}");
    host.end();
}

#[test]
#[ignore = "a person's: plays a sound through the Surge XT Effects installed on this computer; run with cargo test -- --ignored"]
fn a_sound_played_through_the_installed_surge_xt_effects_is_heard() {
    let bundle = Path::new(INSTALLED).join("Surge XT Effects.vst3");
    let as_effect = (PluginRole::Effect, ProcessingMode::Offline);
    let (mut host, answer) = TestHost::load_bundle(&test_folder(), &bundle, as_effect);
    assert!(matches!(answer, PluginAnswer::Loaded { .. }), "{answer:?}");
    let (spans, heard) = (200, 0.01);
    let mut sound = Vec::new();
    for span in 0..spans {
        let side = sine_span(span);
        sound.extend(host.play_sound(&[], (&side, &side)));
    }
    assert!(peak(&sound) > heard, "{}", peak(&sound));
    host.end();
}

/// One side of one span of a sine at A 440 at half the loudest level, the span counted from the first.
fn sine_span(span: usize) -> Vec<f32> {
    let (pitch, level) = (440.0, 0.5);
    (0..FRAMES)
        .map(|index| {
            let sample = (span * FRAMES + index) as f64;
            (level * (std::f64::consts::TAU * pitch * sample / SAMPLE_RATE).sin()) as f32
        })
        .collect()
}
