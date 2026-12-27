// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A plugin effect's place in an effect chain: each chunk the chain plays through it crosses to the plugin's process
//! whole, as a span of its own, and the sound read back takes its place; live the span before's, one span later and
//! never waited for, offline the chunk's own, waited for; silent where the plugin has not finished it.

use std::path::Path;

use llamatron_plugin_host::shared_block::SharedBlock;
use llamatron_synthesis::dsp::{FIRST_TEMPO, MOST_FRAMES};
use llamatron_synthesis::effects::plugin::OutsideEffect;

use super::plugin_slot::{SpanCrossing, SpanRequest, SpanSound};

/// One plugin effect as a chain plays it: the crossing of its spans, the sample rate, the song's tempo, how many
/// samples it has been given, and what came in, copied, so that the chain's sides can take the sound read back.
pub(crate) struct PluginEffectSlot {
    crossing: SpanCrossing,
    rate: f64,
    tempo: f64,
    played: i64,
    input_left: Vec<f32>,
    input_right: Vec<f32>,
}

impl PluginEffectSlot {
    /// The effect of the block in a folder, made away from the audio thread; none where it cannot be opened.
    pub(crate) fn opened(folder: &str, rate: f64) -> Option<Box<dyn OutsideEffect>> {
        let block = SharedBlock::open(Path::new(folder))
            .inspect_err(|problem| {
                log::warn!("a plugin effect's block could not be opened: {problem}");
            })
            .ok()?;
        Some(Box::new(PluginEffectSlot {
            crossing: SpanCrossing::new(block),
            rate,
            tempo: FIRST_TEMPO,
            played: 0,
            input_left: vec![0.0; MOST_FRAMES],
            input_right: vec![0.0; MOST_FRAMES],
        }))
    }
}

impl OutsideEffect for PluginEffectSlot {
    fn shape(&mut self, left: &mut [f32], right: &mut [f32]) {
        let frames = left.len().min(right.len()).min(MOST_FRAMES);
        self.input_left[..frames].copy_from_slice(&left[..frames]);
        self.input_right[..frames].copy_from_slice(&right[..frames]);
        let request = SpanRequest {
            start: self.played,
            frames,
            tempo: self.tempo,
            rate: self.rate,
            rendering: self.crossing.rendering(),
        };
        let input = (&self.input_left[..frames], &self.input_right[..frames]);
        let output = (&mut left[..frames], &mut right[..frames]);
        self.crossing.cross(request, SpanSound { events: &[], input, output });
        self.played += frames as i64;
    }

    fn delay(&self) -> usize {
        self.crossing.delay()
    }

    fn set_tempo(&mut self, tempo: f64) {
        self.tempo = tempo;
    }
}

#[cfg(test)]
#[cfg(target_os = "macos")]
mod tests {
    use std::time::Duration;

    use llamatron_core::data::Data;
    use llamatron_plugin_host::commands::{
        PluginAnswer, PluginCommand, PluginRole, PluginState, ProcessingMode,
    };
    use llamatron_synthesis::constants::spec;
    use llamatron_synthesis::dsp::{MAX_VELOCITY, MIDDLE_C};
    use llamatron_synthesis::effects::chain::{ChainInput, EffectChain};
    use llamatron_synthesis::effects::plugin::shape_plugin_effects_with;
    use llamatron_synthesis::synth::note_details::NoteDetails;
    use llamatron_synthesis::FULL_PERCENT;
    use llamatron_test_plugins::{
        make_bundle, synth_state, test_folder, ModuleInfo, TestPluginKind, STARTING_LEVEL,
    };

    use super::*;
    use crate::constants::wire::event::NOTE_ON;
    use crate::engine::span::SPAN;
    use crate::engine::{AudioEngine, EngineEvent, InstrumentChange};
    use crate::export_progress::ExportProgress;
    use crate::instrument::patch::Patch;
    use crate::plugin_process::{PluginLoad, PluginProcess};

    const RATE: f64 = 48_000.0;
    const SPANS: usize = 8;
    const LEVEL_IN: f32 = 0.5;
    /// The delay that the test effect reports where it is to be late, in samples.
    const DELAY: usize = 200;
    const NEAR: f32 = 1e-6;
    /// The most of its level that a sound may fall by from one sample to the next as it fades within one span.
    const MOST_STEP: f32 = 0.03;
    /// The most of its level left at that span's end, where only the mix's own fading tail is heard.
    const MOST_LEFT: f32 = 0.2;
    /// How many samples a failed test prints of what was heard.
    const SHOWN: usize = 4;
    const ANSWER_DEADLINE: Duration = Duration::from_secs(10);
    /// How long a live test gives the plugin's process to finish each span before the next is asked for.
    const SPAN_WAIT: Duration = Duration::from_millis(20);

    /// The test effect's process, loaded as an effect in a mode from its own folder, by a name.
    fn test_effect_process(mode: ProcessingMode, name: &str) -> PluginProcess {
        effect_process_from(PluginState::default(), mode, name)
    }

    /// The test effect's live process, which reports DELAY, by a name.
    fn late_effect_process(name: &str) -> PluginProcess {
        let component = synth_state(DELAY as u32, STARTING_LEVEL);
        let state = PluginState { component, ..PluginState::default() };
        effect_process_from(state, ProcessingMode::Realtime, name)
    }

    /// The test effect's process, loaded from a state in a mode from its own folder, by a name.
    fn effect_process_from(state: PluginState, mode: ProcessingMode, name: &str) -> PluginProcess {
        let folder = test_folder().join(name);
        let bundle = make_bundle(&folder, TestPluginKind::Effect, ModuleInfo::Absent);
        let role = PluginRole::Effect;
        let load = PluginLoad { bundle, class: None, role, rate: RATE, mode, state };
        let process = PluginProcess::start(&load).unwrap();
        let answer = process.wait_for_answer(ANSWER_DEADLINE, &ExportProgress::default());
        assert!(matches!(answer, Some(PluginAnswer::Loaded { .. })), "{answer:?}");
        process
    }

    /// A chain of one Plugin (VST3) block crossing through a process's block, at a Mix.
    fn chain_through(process: &PluginProcess, mix: i64) -> EffectChain {
        chain_of(effect_block(process, mix))
    }

    /// A chain of one effect block.
    fn chain_of(block: Data) -> EffectChain {
        shape_plugin_effects_with(PluginEffectSlot::opened);
        EffectChain::compiled(&[block], ChainInput::Stereo, RATE)
    }

    /// A Plugin (VST3) block crossing through a process's block, at a Mix.
    fn effect_block(process: &PluginProcess, mix: i64) -> Data {
        Data::map_of(vec![
            (spec::EFFECT, Data::text(spec::PLUGIN_EFFECT)),
            (spec::MIX, Data::whole(mix)),
            (spec::PLUGIN_BLOCK, Data::text(&process.block().to_string_lossy())),
        ])
    }

    /// The same block, bypassed.
    fn bypassed_block(process: &PluginProcess) -> Data {
        let mut block = effect_block(process, FULL_PERCENT);
        block.set(spec::BYPASS, Data::Bool(true));
        block
    }

    /// The left side of a steady level played through a chain span by span: live, each span given time to be finished
    /// before the next is asked for, as the sound card gives it.
    fn played(chain: &mut EffectChain, mode: ProcessingMode) -> Vec<f32> {
        let mut heard = Vec::new();
        for _ in 0..SPANS {
            let (mut left, mut right) = ([LEVEL_IN; SPAN], [LEVEL_IN; SPAN]);
            chain.apply_stereo(&mut left, &mut right, ChainInput::Stereo);
            heard.extend(left);
            if mode == ProcessingMode::Realtime {
                std::thread::sleep(SPAN_WAIT);
            }
        }
        heard
    }

    /// Offline, a plugin effect shapes each span itself: the test effect turns it to its level from the first sample.
    #[test]
    fn a_plugin_effect_shapes_the_sound_offline_from_its_first_span() {
        let offline = ProcessingMode::Offline;
        let process = test_effect_process(offline, "effect offline");
        let heard = played(&mut chain_through(&process, FULL_PERCENT), offline);
        let expected = LEVEL_IN * STARTING_LEVEL;
        assert!(
            heard.iter().all(|sample| (sample - expected).abs() < NEAR),
            "{:?}",
            &heard[..SHOWN]
        );
    }

    /// Live, a plugin effect's sound comes one span later, since the chain reads the span the plugin finished before
    /// and never waits for it: the first span is silent, the next shaped.
    #[test]
    fn a_plugin_effects_sound_comes_one_span_later_live() {
        let live = ProcessingMode::Realtime;
        let process = test_effect_process(live, "effect live");
        let heard = played(&mut chain_through(&process, FULL_PERCENT), live);
        assert!(heard[..SPAN].iter().all(|sample| *sample == 0.0), "the first span is silent");
        let expected = LEVEL_IN * STARTING_LEVEL;
        assert!((heard[SPAN] - expected).abs() < NEAR, "{}", heard[SPAN]);
    }

    /// Live, a plugin effect that reports a delay is as late bypassed, or at a Mix under 100%, as it is heard whole: the
    /// dry sound comes with the plugin's, whose own delay and one span it waits for.
    #[test]
    fn a_plugin_effects_dry_sound_is_as_late_live_as_the_plugins() {
        let (half, wet) = (FULL_PERCENT / 2, LEVEL_IN * STARTING_LEVEL);
        for (mix, level) in [(FULL_PERCENT, wet), (half, (LEVEL_IN + wet) / 2.0), (0, LEVEL_IN)] {
            let what = format!("Mix {mix}");
            check_late(&what, &mut chain_through(&late_effect_process(&what), mix), level);
        }
        let what = "bypassed";
        check_late(what, &mut chain_of(bypassed_block(&late_effect_process(what))), LEVEL_IN);
    }

    /// Check that a steady level comes out of a chain with the test effect's delay and one span more, at a level.
    fn check_late(what: &str, chain: &mut EffectChain, level: f32) {
        let heard = played(chain, ProcessingMode::Realtime);
        let first = heard.iter().position(|sample| *sample != 0.0);
        assert_eq!(first, Some(DELAY + SPAN), "{what}");
        let near = heard[DELAY + SPAN..].iter().all(|sample| (sample - level).abs() < NEAR);
        assert!(near, "{what}: not {level} but {:?}", &heard[DELAY + SPAN..][..SHOWN]);
    }

    /// A plugin effect's Bypass turned off fades from the dry sound to the plugin's once that is heard, with no gap
    /// between them.
    #[test]
    fn a_plugin_effect_no_longer_bypassed_comes_in_with_no_gap() {
        let live = ProcessingMode::Realtime;
        let process = late_effect_process("bypass turned off");
        let mut bypassed = chain_of(bypassed_block(&process));
        played(&mut bypassed, live);
        let mut on = chain_through(&process, FULL_PERCENT);
        on.carry(&mut bypassed);
        let heard = played(&mut on, live);
        let wet = LEVEL_IN * STARTING_LEVEL;
        let quietest = heard.iter().copied().fold(LEVEL_IN, f32::min);
        assert!(quietest > wet - NEAR, "never quieter than the plugin's: {quietest}");
        assert!(heard.last().is_some_and(|last| (last - wet).abs() < NEAR), "{:?}", heard.last());
    }

    /// An instrument the song no longer plays, a note of it still sounding through a plugin effect, asks the plugin for
    /// no more spans from that moment on, and its sound falls to nothing within one span with no step in it.
    #[test]
    fn an_instrument_ended_through_a_plugin_effect_leaves_the_plugin_at_once_without_a_click() {
        let live = ProcessingMode::Realtime;
        let process = test_effect_process(live, "effect of an ended instrument");
        shape_plugin_effects_with(PluginEffectSlot::opened);
        let effect = Data::map_of(vec![
            (spec::EFFECT, Data::text(spec::PLUGIN_EFFECT)),
            (spec::PLUGIN_BLOCK, Data::text(&process.block().to_string_lossy())),
        ]);
        let sound = Data::map_of(vec![(spec::EFFECTS, Data::List(vec![effect]))]);
        let mut engine = AudioEngine::new(RATE, None);
        engine.set_instrument(0, Box::new(Patch::compiled(&sound, RATE)));
        engine.schedule(EngineEvent {
            sample: 0,
            order: 0,
            kind: NOTE_ON,
            instrument: 0,
            pitch: MIDDLE_C,
            velocity: MAX_VELOCITY,
            hit: None,
            details: NoteDetails::default(),
        });
        let mut played = |span: usize| {
            let (mut left, mut right) = ([0.0; SPAN], [0.0; SPAN]);
            engine.render((span * SPAN) as i64, &mut left, &mut right);
            std::thread::sleep(SPAN_WAIT);
            left
        };
        let last = (0..SPANS).map(&mut played).last().map_or(0.0, |span| span[SPAN - 1]);
        assert!(last != 0.0, "the note sounds");
        let block = SharedBlock::open(process.block()).expect("the block opens");
        let asked = block.last_finished();
        engine.change_instruments(vec![InstrumentChange { number: 0, patch: None }]);
        let (mut fading, mut right) = ([0.0; SPAN], [0.0; SPAN]);
        engine.render((SPANS * SPAN) as i64, &mut fading, &mut right);
        std::thread::sleep(SPAN_WAIT);
        assert_eq!(block.last_finished(), asked, "the plugin is asked for nothing more");
        let steps = std::iter::once(last).chain(fading).zip(fading);
        let largest = steps.map(|(from, to)| (from - to).abs()).fold(0.0, f32::max);
        assert!(largest <= last.abs() * MOST_STEP, "a step of {largest} from {last}");
        let left_over = fading[SPAN - 1].abs();
        assert!(left_over < last.abs() * MOST_LEFT, "{left_over} of {last} at the span's end");
    }

    /// The block's Mix at 0% leaves the sound as it came in.
    #[test]
    fn a_plugin_effect_at_no_mix_leaves_the_sound_dry() {
        let offline = ProcessingMode::Offline;
        let process = test_effect_process(offline, "effect dry");
        let heard = played(&mut chain_through(&process, 0), offline);
        assert!(heard.iter().all(|sample| (sample - LEVEL_IN).abs() < NEAR));
    }

    /// A plugin effect whose block cannot be opened, as before its plugin has loaded, passes the sound as it came.
    #[test]
    fn a_plugin_effect_with_no_block_passes_the_sound_as_it_came() {
        shape_plugin_effects_with(PluginEffectSlot::opened);
        let missing = test_folder().join("no block");
        let spec = Data::map_of(vec![
            (spec::EFFECT, Data::text(spec::PLUGIN_EFFECT)),
            (spec::PLUGIN_BLOCK, Data::text(&missing.to_string_lossy())),
        ]);
        let mut chain = EffectChain::compiled(&[spec], ChainInput::Stereo, RATE);
        let heard = played(&mut chain, ProcessingMode::Offline);
        assert!(heard.iter().all(|sample| *sample == LEVEL_IN));
    }

    /// A plugin effect whose process has ended, its block still there with no one to finish its spans, silences what
    /// passes through it (acceptance test 12).
    #[test]
    fn a_plugin_effect_whose_process_ended_is_silent() {
        let live = ProcessingMode::Realtime;
        let mut process = test_effect_process(live, "effect ended");
        let mut chain = chain_through(&process, FULL_PERCENT);
        process.send(&PluginCommand::End).unwrap();
        while !process.has_ended() {
            std::thread::sleep(SPAN_WAIT);
        }
        let heard = played(&mut chain, live);
        assert!(heard.iter().all(|sample| *sample == 0.0), "{:?}", &heard[..SHOWN]);
    }
}
