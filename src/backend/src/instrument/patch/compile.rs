// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The step that compiles a patch from the sound the tracker sends, on the reader thread.

use llamatron_names::spec;
use rmpv::Value;

use crate::dsp::stereo_chorus::StereoChorus;
use crate::dsp::{Random, MIDDLE_C, TENTHS_A_CENT};
use crate::engine::MOST_FRAMES;
use crate::instrument::patch::drum::Drum;
use crate::instrument::patch::modular::Modular;
use crate::instrument::patch::right::RightChannel;
use crate::instrument::patch::voice::{FILTER_GATE, GATE_COUNT};
use crate::instrument::patch::{Patch, Sound, Worked, CONTROL_COUNT, MOST_VOICES_AN_INSTRUMENT};
use crate::parts::effects::chain::{ChainInput, EffectChain};
use crate::parts::synth::envelopes::{
    self, EnvelopeMemory, EnvelopePart, ENV1_PLACE, ENV2_PLACE, ENV3_PLACE, ENVELOPE_COUNT,
};
use crate::parts::synth::filters::{FilterPart, FilterState};
use crate::parts::synth::low_pass_gate::GatePart;
use crate::parts::synth::matrix::{self, Destination, ModMatrix, Source, SPEED_COUNT};
use crate::parts::synth::modulators::snail::WEIGHTED_COUNT;
use crate::parts::synth::modulators::{self, LfoBank, LFO_COUNT};
use crate::parts::synth::oscillators::OscillatorPart;
use crate::parts::synth::{amp, oscillators};
use crate::protocol::values::{as_number, field, is_not_off, is_on, list, number, word};

/// The level an instrument plays at where its spec names none.
const DEFAULT_VOLUME: f64 = 0.9;

/// The rate from which an LFO is heard as a tone, and moves a cutoff at audio rate.
const AUDIO_RATE_HERTZ: f64 = 20.0;

const RANDOM_SEED: u64 = 101;

const CENTS_A_SEMITONE: f64 = 100.0;

/// How far a percussion instrument's notes are moved, so that its middle note plays the oscillator's own pitch.
fn percussion_cents(spec: &Value, oscillator: &OscillatorPart) -> f64 {
    let tuned_from = field(spec, spec::TUNED_FROM).and_then(as_number);
    match (tuned_from, oscillator.percussion_pitch()) {
        (Some(tuned_from), Some(pitch)) => (pitch - tuned_from) * CENTS_A_SEMITONE,
        _ => 0.0,
    }
}

pub(super) fn modular(spec: &Value, oscillators: &Value, rate: f64) -> Modular {
    let empty = Value::Nil;
    let oscillator = oscillators::compiled(oscillators, rate);
    // An engine of one oscillator, such as the SID's, is tuned by its Detune in cents and its Fine in tenths of one;
    // the engines of several tune each oscillator their own way and have neither.
    let tuning_cents = number(oscillators, spec::DETUNE, 0.0)
        + number(oscillators, spec::FINE, 0.0) / TENTHS_A_CENT
        + percussion_cents(spec, &oscillator);
    let filter_spec = field(spec, spec::FILTER).unwrap_or(&empty);
    let resonance = number(filter_spec, spec::RESONANCE, 0.0);
    let envelope_specs = list(spec, spec::ENVELOPES);
    let envelope =
        |place: usize| envelopes::compiled(envelope_specs.get(place).unwrap_or(&empty), resonance);
    let mut filter = FilterPart::compiled(filter_spec, rate);
    let amp_spec = field(spec, spec::AMP).unwrap_or(&empty);
    let gates = [
        GatePart::compiled(filter_spec, rate),
        GatePart::compiled(amp_spec, rate),
    ];
    let gates_read = |place: usize| {
        gates
            .iter()
            .flatten()
            .any(|gate| gate.reads_envelope(place))
    };
    let matrix = ModMatrix::compiled(list(spec, spec::MATRIX));
    // A cutoff moved at audio rate, by an oscillator or an LFO past hearing's bottom, is worked out every sample, so that
    // filter FM is smooth rather than stepped.
    let lfo_rates: Vec<f64> = list(spec, spec::LFOS)
        .iter()
        .map(modulators::hertz_of)
        .collect();
    let audio_rate = |source: Source| match source {
        Source::Oscillator | Source::Osc(_) => true,
        Source::Lfo(place) => lfo_rates
            .get(place)
            .is_some_and(|hertz| *hertz >= AUDIO_RATE_HERTZ),
        _ => false,
    };
    if let Some(filter) = filter.as_mut() {
        filter.every_sample = matrix.routes.iter().any(|route| {
            route.destination == Destination::Cutoff
                && (audio_rate(route.source) || route.via.is_some_and(audio_rate))
        });
    }
    let matrix_reads_env2 = matrix.uses(Source::Env2);
    let snail_reads = matrix.snail_outputs_read();
    let env2_to_filter = !is_on(spec, spec::DISCONNECT_FILTER);
    let env1_to_amp = !is_on(spec, spec::DISCONNECT_AMP);
    // Env2 sweeps the cutoff only through an Env amount or an accent's extra sweep; with neither, nothing hears it, and
    // its level is never worked out.
    let envelopes = [
        envelope(ENV1_PLACE),
        envelope(ENV2_PLACE),
        envelope(ENV3_PLACE),
    ];
    let can_accent = envelopes.iter().any(EnvelopePart::accents);
    let env2_sweeps = env2_to_filter
        && filter
            .as_ref()
            .is_some_and(|filter| filter.amount != 0.0 || can_accent);
    Modular {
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
        noted_speeds: [0.0; SPEED_COUNT],
        reads_env3: matrix.uses(Source::Env3) || gates_read(ENV3_PLACE),
        tuning_cents,
        filter,
        gates,
        gate_memory: [EnvelopeMemory::default(); GATE_COUNT],
        amp: amp::compiled(amp_spec),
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

fn chain_input(sound: &Sound) -> ChainInput {
    match sound {
        Sound::Modular(modular) if modular.oscillator.is_stereo() => ChainInput::Stereo,
        Sound::Modular(_) | Sound::Drum(_) => ChainInput::Mono,
    }
}

fn right_channel(sound: &Sound, effects: &EffectChain, rate: f64) -> Option<Box<RightChannel>> {
    if !effects.is_stereo() {
        return None;
    }
    let depth = match sound {
        Sound::Modular(modular) => modular.oscillator.chorus(),
        Sound::Drum(_) => None,
    };
    let chorus = depth.map(|depth| StereoChorus::new(depth, rate));
    Some(Box::new(RightChannel::new(chain_input(sound), chorus)))
}

impl Patch {
    /// The instrument a spec describes, as the tracker writes it (src/tracker/src/playback/sound_spec.rs).
    pub fn compiled(spec: &Value, rate: f64) -> Patch {
        let empty = Value::Nil;
        let oscillators = field(spec, spec::OSCILLATORS).unwrap_or(&empty);
        // A drum plays its hits in place of the oscillators, from a sound of its own (drums/).
        let sound = if oscillators::plays_of(oscillators) == oscillators::Plays::Hits {
            // A Choke of 0 chokes nothing; any other group is choked by the drums of its own number.
            let choke = field(oscillators, spec::CHOKE)
                .and_then(as_number)
                .map(|group| group as i64)
                .filter(|group| *group != 0);
            Sound::Drum(Drum {
                machine: word(oscillators, spec::MACHINE, spec::KICK).to_string(),
                knobs: crate::protocol::values::numbers(oscillators, spec::KNOBS),
                choke,
                overlap: is_on(oscillators, spec::OVERLAP),
                tuned_from: number(spec, spec::TUNED_FROM, MIDDLE_C),
            })
        } else {
            Sound::Modular(Box::new(modular(spec, oscillators, rate)))
        };
        // Only the Snail outputs a voice's routes read, besides those the bank's own routes read, are worked out.
        let mut voices_read = match &sound {
            Sound::Modular(modular) => modular.snail_reads.clone(),
            Sound::Drum(_) => Vec::new(),
        };
        let speed_routes = matrix::speed_routes(list(spec, spec::MATRIX));
        for speed in &speed_routes {
            voices_read.extend(speed.route.snail_outputs_read());
        }
        let effects = EffectChain::compiled(list(spec, spec::EFFECTS), chain_input(&sound), rate);
        Patch {
            right: right_channel(&sound, &effects, rate),
            sound,
            volume: number(spec, spec::VOLUME, DEFAULT_VOLUME),
            voices: (number(spec, spec::VOICES, 1.0) as usize).max(1),
            glides: is_not_off(spec, spec::GLIDES),
            glide: number(spec, spec::GLIDE, 0.0),
            effects,
            speed_routes,
            lfos: LfoBank::compiled(list(spec, spec::LFOS), rate)
                .with_rate_routes(matrix::rate_routes(list(spec, spec::MATRIX)))
                .with_weight_routes(matrix::weight_routes(list(spec, spec::MATRIX)))
                .hearing_only(&voices_read),
            buffer: vec![0.0; MOST_FRAMES],
            set_aside: vec![0.0; MOST_FRAMES],
            used: false,
            tail_left: 0,
            controls: [0.0; CONTROL_COUNT],
            tempo_coarse: 0.0,
            playing: Vec::with_capacity(MOST_VOICES_AN_INSTRUMENT),
            spent: Vec::with_capacity(MOST_VOICES_AN_INSTRUMENT),
            worked: Worked::Silent,
            work_seconds: 0.0,
            rate,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::testing::RATE;

    /// The filter's coefficients are worked out every sample where the Mod Matrix moves its cutoff at audio rate, by the
    /// oscillator or an LFO past hearing's bottom, and every few samples where only a slow source moves it.
    #[test]
    fn an_audio_rate_route_to_the_cutoff_works_the_filter_out_every_sample() {
        let half_amount = 0.5;
        let every_sample = |source: &str, lfo_hertz: f64| {
            let route = Value::Map(vec![
                (spec::SOURCE.into(), source.into()),
                (spec::DESTINATION.into(), spec::CUTOFF.into()),
                (spec::AMOUNT.into(), half_amount.into()),
            ]);
            let (speed, percent) = crate::parts::synth::speeds::rate_at(lfo_hertz);
            let lfo = Value::Map(vec![
                (spec::SPEED.into(), speed.into()),
                (spec::RATE_PERCENT.into(), percent.into()),
            ]);
            let spec = Value::Map(vec![
                (
                    spec::FILTER.into(),
                    Value::Map(vec![(spec::TYPE.into(), spec::LADDER.into())]),
                ),
                (spec::MATRIX.into(), Value::Array(vec![route])),
                (spec::LFOS.into(), Value::Array(vec![lfo])),
            ]);
            let Sound::Modular(modular) = Patch::compiled(&spec, RATE).sound else {
                panic!("a modular sound")
            };
            modular.filter.expect("a filter").every_sample
        };
        let (slow, audio) = (5.0, 440.0);
        assert!(every_sample(spec::OSC, slow));
        assert!(every_sample(spec::LFO1, audio));
        assert!(!every_sample(spec::LFO1, slow));
        assert!(!every_sample(spec::VELOCITY, slow));
    }
}
