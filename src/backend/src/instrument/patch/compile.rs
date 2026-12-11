// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The step that compiles a patch from the sound the tracker sends, on the reader thread.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::edited::SavedObject;
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec::{
    AMP, DISCONNECT_AMP, DISCONNECT_FILTER, EFFECTS, ENVELOPES, GLIDES, LFOS, MATRIX, OSCILLATORS,
    RESONANCE, VOICES, VOLUME,
};
use llamatron_synthesis::dsp::stereo_chorus::StereoChorus;
use llamatron_synthesis::dsp::{Random, MIDDLE_C, MOST_FRAMES};
use llamatron_synthesis::effects::chain::{ChainInput, EffectChain};
use llamatron_synthesis::effects::knobs::UNMOVED;
use llamatron_synthesis::synth::amp::AmpState;
use llamatron_synthesis::synth::envelopes::{
    self, CompiledEnvelope, EnvelopeMemory, ENV1_PLACE, ENV2_PLACE, ENV3_PLACE, ENVELOPE_COUNT,
};
use llamatron_synthesis::synth::filters::{CompiledFilter, FilterState};
use llamatron_synthesis::synth::low_pass_gate::CompiledGate;
use llamatron_synthesis::synth::matrix::{self, ModMatrix, Source};
use llamatron_synthesis::synth::modulators::snail::WEIGHTED_COUNT;
use llamatron_synthesis::synth::modulators::{LfoBank, LFO_COUNT};
use llamatron_synthesis::synth::oscillators::drum::DrumOscillators;
use llamatron_synthesis::synth::oscillators::drum_voice::KNOBS;
use llamatron_synthesis::synth::oscillators::CompiledOscillators;
use llamatron_synthesis::synth::{amp, oscillators};
use llamatron_synthesis::values::{as_number, field, is_not_off, is_on, list, number};

use crate::constants::spec;
use crate::instrument::patch::drum::Drum;
use crate::instrument::patch::glide::Glide;
use crate::instrument::patch::kit::Drums;
use crate::instrument::patch::modular::PartsVoice;
use crate::instrument::patch::right::RightChannel;
use crate::instrument::patch::voice::{FILTER_GATE, GATE_COUNT};
use crate::instrument::patch::voice_list::VoiceList;
use crate::instrument::patch::{
    BlockOutcome, CompiledSound, Patch, CONTROL_COUNT, MOST_VOICES_AN_INSTRUMENT,
};
use crate::mixers::{submixer_of, MixerSend, CENTER};

/// The level an instrument plays at where its spec names none.
const DEFAULT_VOLUME: f64 = 0.9;

const RANDOM_SEED: u64 = 101;

const CENTS_A_SEMITONE: f64 = 100.0;

/// How far a percussion instrument's notes are moved, so that its middle note plays the oscillator's own pitch.
fn percussion_cents(spec: &Data, oscillator: &CompiledOscillators) -> f64 {
    let tuned_from = field(spec, spec::TUNED_FROM).and_then(as_number);
    match (tuned_from, oscillator.percussion_pitch()) {
        (Some(tuned_from), Some(pitch)) => (pitch - tuned_from) * CENTS_A_SEMITONE,
        _ => 0.0,
    }
}

pub(super) fn modular(spec: &Data, oscillators: &Data, rate: f64) -> PartsVoice {
    let empty = Data::Null;
    let oscillator = oscillators::compiled(oscillators, rate);
    let tuning_cents = oscillators::tuning_cents(oscillators) + percussion_cents(spec, &oscillator);
    let filter_spec = field(spec, SoundWords::FILTER).unwrap_or(&empty);
    let resonance = number(filter_spec, RESONANCE, 0.0);
    let envelope_specs = list(spec, ENVELOPES);
    let envelope =
        |place: usize| envelopes::compiled(envelope_specs.get(place).unwrap_or(&empty), resonance);
    let filter = CompiledFilter::compiled(filter_spec, rate);
    let amp_spec = field(spec, AMP).unwrap_or(&empty);
    let gates = [CompiledGate::compiled(filter_spec, rate), CompiledGate::compiled(amp_spec, rate)];
    let gates_read = |place: usize| gates.iter().flatten().any(|gate| gate.reads_envelope(place));
    let matrix = ModMatrix::compiled(list(spec, MATRIX));
    let matrix_reads_env2 = matrix.uses(Source::Env2);
    let snail_reads = matrix.snail_outputs_read();
    let env2_to_filter = !is_on(spec, DISCONNECT_FILTER);
    let env1_to_amp = !is_on(spec, DISCONNECT_AMP);
    // Env2 sweeps the cutoff only through an Env amount or an accent's extra sweep; with neither, nothing hears it, and
    // its level is never worked out.
    let envelopes = [envelope(ENV1_PLACE), envelope(ENV2_PLACE), envelope(ENV3_PLACE)];
    let can_accent = envelopes.iter().any(CompiledEnvelope::accents);
    let env2_sweeps =
        env2_to_filter && filter.as_ref().is_some_and(|filter| filter.amount != 0.0 || can_accent);
    PartsVoice {
        oscillator,
        envelopes,
        memory: [EnvelopeMemory::default(); ENVELOPE_COUNT],
        own_filter: gates[FILTER_GATE].is_some() || is_not_off(spec, spec::FILTER_PER_NOTE),
        reads_env2: env2_sweeps || matrix_reads_env2 || gates_read(ENV2_PLACE),
        env2_to_filter,
        env1_to_amp,
        matrix_reads_env2,
        snail_reads,
        noted_weights: [[0.0; WEIGHTED_COUNT]; LFO_COUNT],
        noted_knobs: UNMOVED,
        reads_env3: matrix.uses(Source::Env3) || gates_read(ENV3_PLACE),
        tuning_cents,
        filter,
        gates,
        gate_memory: [EnvelopeMemory::default(); GATE_COUNT],
        amp: amp::compiled(amp_spec),
        amp_on_whole: false,
        whole_amp: AmpState::default(),
        right_whole_amp: AmpState::default(),
        shared: FilterState::default(),
        shared_octaves: vec![0.0; MOST_FRAMES],
        shared_resonance: vec![0.0; MOST_FRAMES],
        last_octaves: 0.0,
        last_resonance: 0.0,
        matrix,
        last_pitch: None,
        newest: u64::MAX,
        random: Random::new(RANDOM_SEED),
    }
}

/// What a drum's hits play through, after the hit stands in for the oscillators: a kit's through one filter and Amp
/// for the whole kit and no envelopes, a single drum's each through envelopes and a filter of its own.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum DrumPath {
    WholeKit,
    EachHit,
}

/// The voice of parts a drum's hits play through. Env 1 opens the Amp only where an envelope stands in its slot, so
/// that a hit with no envelope plays whole at its velocity, as it rings out on its own.
fn drum_voice(spec: &Data, oscillators: &Data, rate: f64, path: DrumPath) -> PartsVoice {
    let mut voice = modular(spec, oscillators, rate);
    if path == DrumPath::WholeKit {
        voice.envelopes = std::array::from_fn(|_| CompiledEnvelope::Off);
        voice.own_filter = false;
        voice.amp_on_whole = true;
    }
    voice.env1_to_amp =
        voice.env1_to_amp && !matches!(voice.envelopes[ENV1_PLACE], CompiledEnvelope::Off);
    voice
}

fn chain_input(sound: &CompiledSound) -> ChainInput {
    match sound {
        CompiledSound::Modular(modular) if modular.oscillator.is_stereo() => ChainInput::Stereo,
        CompiledSound::Drums(drums, _) if drums.is_stereo() => ChainInput::Stereo,
        CompiledSound::Modular(_) | CompiledSound::Drums(..) => ChainInput::Mono,
    }
}

fn right_channel(
    sound: &CompiledSound,
    effects: &EffectChain,
    rate: f64,
) -> Option<Box<RightChannel>> {
    if !effects.is_stereo() {
        return None;
    }
    let depth = match sound {
        CompiledSound::Modular(modular) => modular.oscillator.chorus(),
        CompiledSound::Drums(..) => None,
    };
    let chorus = depth.map(|depth| StereoChorus::new(depth, rate));
    Some(Box::new(RightChannel::new(chain_input(sound), chorus)))
}

impl Patch {
    /// The instrument a spec describes, as the tracker writes it (src/tracker/src/playback/sound_spec.rs).
    pub fn compiled(spec: &Data, rate: f64) -> Patch {
        let empty = Data::Null;
        let oscillators = field(spec, OSCILLATORS).unwrap_or(&empty);
        // A drum plays its hits in place of the oscillators, from a sound of its own (drums/).
        let plays = oscillators::plays_of(oscillators);
        let sound = match plays {
            oscillators::Polyphony::Hits => {
                let tuned_from = number(spec, spec::TUNED_FROM, MIDDLE_C);
                let drum = DrumOscillators::from_data(oscillators);
                // A drum track's hits play every knob, its own or its default.
                let knobs = drum.get(&KNOBS);
                CompiledSound::Drums(
                    Drums::One(Drum::compiled(&drum, knobs, tuned_from)),
                    Box::new(drum_voice(spec, oscillators, rate, DrumPath::EachHit)),
                )
            }
            oscillators::Polyphony::Kit => CompiledSound::Drums(
                Drums::kit(oscillators),
                Box::new(drum_voice(spec, oscillators, rate, DrumPath::WholeKit)),
            ),
            oscillators::Polyphony::Voices | oscillators::Polyphony::OneVoice => {
                CompiledSound::Modular(Box::new(modular(spec, oscillators, rate)))
            }
        };
        let voices = match plays {
            oscillators::Polyphony::OneVoice => 1,
            _ => (number(spec, VOICES, 1.0) as usize).max(1),
        };
        // Only the Snail outputs a voice's routes read, besides those the bank's own routes read, are worked out.
        let mut voices_read = sound.modular().snail_reads.clone();
        let knob_routes = matrix::knob_routes(list(spec, MATRIX));
        for knob in &knob_routes {
            voices_read.extend(knob.route().snail_outputs_read());
        }
        let effects = EffectChain::compiled(list(spec, EFFECTS), chain_input(&sound), rate);
        Patch {
            right: right_channel(&sound, &effects, rate),
            sound,
            placing: MixerSend {
                submixer: submixer_of(field(spec, spec::MIXER)),
                pan: number(spec, spec::PAN, CENTER),
                volume: number(spec, VOLUME, DEFAULT_VOLUME),
            },
            voices,
            glides: is_on(spec, GLIDES) && oscillators::offers_glide_of(oscillators),
            glide: Glide::compiled(spec, rate),
            effects,
            knob_routes,
            lfos: LfoBank::compiled(list(spec, LFOS), rate)
                .with_rate_routes(matrix::rate_routes(list(spec, MATRIX)))
                .with_weight_routes(matrix::weight_routes(list(spec, MATRIX)))
                .hearing_only(&voices_read),
            buffer: vec![0.0; MOST_FRAMES],
            set_aside: vec![0.0; MOST_FRAMES],
            used: false,
            tail_left: 0,
            controls: [0.0; CONTROL_COUNT],
            tempo_coarse: 0.0,
            playing: VoiceList::with_room(MOST_VOICES_AN_INSTRUMENT),
            spent: Vec::with_capacity(MOST_VOICES_AN_INSTRUMENT),
            worked: BlockOutcome::Silent,
            work_seconds: 0.0,
            rate,
        }
    }
}
