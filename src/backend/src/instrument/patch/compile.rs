// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The step that compiles a patch from the sound playback sends, on the reader thread.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::edited::SavedObject;
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec::{
    AMP, EFFECTS, ENV1, ENV2, ENV3, LFOS, MATRIX, OSCILLATORS,
};
use llamatron_synthesis::dsp::smoother::EditGlide;
use llamatron_synthesis::dsp::stereo_chorus::StereoChorus;
use llamatron_synthesis::dsp::{
    PlaySeed, Random, CENTS_A_SEMITONE, MIDDLE_C, MOST_FRAMES, PERCENT,
};
use llamatron_synthesis::effects::chain::{ChainInput, EffectChain};
use llamatron_synthesis::effects::knobs::UNMOVED;
use llamatron_synthesis::instrument_spec::{InstrumentSpec, MIXER, PAN, TUNED_FROM, WORDS};
use llamatron_synthesis::mixers::FIRST_SUBMIXER;
use llamatron_synthesis::synth::amp::AmpState;
use llamatron_synthesis::synth::envelopes::{
    self, CompiledEnvelope, EnvelopeMemory, ENV1_PLACE, ENV2_PLACE, ENV3_PLACE, ENVELOPE_COUNT,
};
use llamatron_synthesis::synth::filters::CompiledFilter;
use llamatron_synthesis::synth::matrix::{self, Source};
use llamatron_synthesis::synth::modulators::controls::ControlBank;
use llamatron_synthesis::synth::modulators::snail::WEIGHTED_COUNT;
use llamatron_synthesis::synth::modulators::{LfoBank, LFO_COUNT};
use llamatron_synthesis::synth::oscillators::drum::DrumOscillators;
use llamatron_synthesis::synth::oscillators::drum_voice::KNOBS;
use llamatron_synthesis::synth::oscillators::CompiledOscillators;
use llamatron_synthesis::synth::sound::glide::Glide;
use llamatron_synthesis::synth::sound::settings::{
    FilterSharing, DISCONNECT_AMP, DISCONNECT_FILTER, FILTER_SHARING, GLIDES, VOICES, VOLUME,
};
use llamatron_synthesis::synth::sound::SynthSound;
use llamatron_synthesis::synth::struck::{StruckShare, StruckValue};
use llamatron_synthesis::synth::{amp, oscillators};

use crate::instrument::patch::drum::Drum;
use crate::instrument::patch::ending::PatchEnding;
use crate::instrument::patch::kit::Drums;
use crate::instrument::patch::modular::PartsVoice;
use crate::instrument::patch::note_modulators::NewestNote;
use crate::instrument::patch::pressed_keys::PressedKeys;
use crate::instrument::patch::right::RightChannel;
use crate::instrument::patch::shared_filter::SharedFilter;
use crate::instrument::patch::voice_list::VoiceList;
use crate::instrument::patch::{
    BlockOutcome, Chunk, CompiledSound, Patch, MOST_VOICES_AN_INSTRUMENT, NOTES_SEED,
};
use crate::mixers::{MixerSend, SideLevels};

/// The level every built-in instrument plays into its submixer at, against its own Volume: 14 dB down, so that a new
/// built-in synth sits at about the loudness of FluidSynth's General MIDI piano playing the same notes (the user's
/// level match, 2026-12-14), each engine's own gain bringing it the rest of the way (1495 B).
const BUILT_IN_LEVEL: f64 = 0.2;

/// How far a percussion instrument's notes are moved, so that its middle note plays the oscillator's own pitch.
fn percussion_cents(tuned_from: Option<f64>, oscillator: &CompiledOscillators) -> f64 {
    match (tuned_from, oscillator.percussion_pitch()) {
        (Some(tuned_from), Some(pitch)) => (pitch - tuned_from) * CENTS_A_SEMITONE,
        _ => 0.0,
    }
}

/// The voice of parts a sound plays through, its oscillators given the lines its notes can say, which only a speech
/// synth reads.
pub(super) fn modular(
    sound: &SynthSound,
    tuned_from: Option<f64>,
    words: &[String],
    rate: f64,
) -> PartsVoice {
    let mut oscillators = sound.part(OSCILLATORS);
    if !words.is_empty() {
        let key = llamatron_synthesis::constants::spec::WORDS;
        oscillators.set(key, Data::List(words.iter().map(|line| Data::text(line)).collect()));
    }
    let oscillator = oscillators::compiled(&oscillators, rate);
    let tuning_cents =
        oscillators::tuning_cents(&oscillators) + percussion_cents(tuned_from, &oscillator);
    let envelope = |part: &str| match sound.has_envelopes() {
        true => envelopes::compiled(&sound.part(part)),
        false => CompiledEnvelope::Off,
    };
    let filter = CompiledFilter::compiled(&sound.part(SoundWords::FILTER), rate);
    let matrix = sound.mod_matrix();
    let matrix_reads_env2 = matrix.uses(Source::Envelope(ENV2_PLACE));
    let snail_reads = matrix.snail_outputs_read();
    let env2_to_filter = !sound.get(&DISCONNECT_FILTER);
    // Env2 sweeps the cutoff only through an Env amount; without one, nothing hears it, and its level is never worked
    // out.
    let envelopes = [envelope(ENV1), envelope(ENV2), envelope(ENV3)];
    // Env 1 opens the Amp where To Amp is on and an envelope stands in its slot; with none, the note's gate opens it,
    // as a gate patched straight into an amp would, its edges rounded just enough never to click.
    let has_env1 = !matches!(envelopes[ENV1_PLACE], CompiledEnvelope::Off);
    let env1_to_amp = !sound.get(&DISCONNECT_AMP) && has_env1;
    let mut voice = PartsVoice {
        oscillator,
        envelopes,
        memory: [EnvelopeMemory::default(); ENVELOPE_COUNT],
        own_filter: sound.get(&FILTER_SHARING) == FilterSharing::PerNote,
        reads_env2: false,
        env2_to_filter,
        env1_to_amp,
        matrix_reads_env2,
        snail_reads,
        noted_weights: [[0.0; WEIGHTED_COUNT]; LFO_COUNT],
        noted_knobs: UNMOVED,
        reads_env3: matrix.uses(Source::Envelope(ENV3_PLACE)),
        tuning_cents,
        filter,
        amp: amp::compiled(&sound.part(AMP)),
        amp_on_whole: false,
        whole_amp: AmpState::default(),
        right_whole_amp: AmpState::default(),
        shared: SharedFilter::default(),
        shared_octaves: vec![0.0; MOST_FRAMES],
        shared_resonance: vec![0.0; MOST_FRAMES],
        octaves: StruckValue::default(),
        resonance: StruckValue::default(),
        struck: StruckShare::settled(rate),
        newest_note: NewestNote::default(),
        newest_bend: 0.0,
        matrix,
        last_pitch: None,
        newest: u64::MAX,
        random: Random::new(NOTES_SEED),
    };
    voice.reads_env2 = voice.env2_sweeps() || voice.matrix_reads_env2;
    voice
}

/// What a drum's hits play through, after the hit stands in for the oscillators: a kit's through one filter and Amp
/// for the whole kit, no envelopes, and no key for the filter to follow, a hit's note only choosing its drum; a single
/// drum's each through envelopes and a filter of its own.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum DrumPath {
    WholeKit,
    EachHit,
}

/// The voice of parts a drum's hits play through. Env 1 opens the Amp only where an envelope stands in its slot, as for
/// every voice, so that a hit with no envelope plays whole at its velocity, as it rings out on its own.
fn drum_voice(
    sound: &SynthSound,
    tuned_from: Option<f64>,
    rate: f64,
    path: DrumPath,
) -> PartsVoice {
    let mut voice = modular(sound, tuned_from, &[], rate);
    if path == DrumPath::WholeKit {
        voice.own_filter = false;
        voice.filter = voice.filter.map(CompiledFilter::without_key_track);
        voice.amp_on_whole = true;
    }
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
    /// The instrument a spec describes, as playback writes it (src/playback/src/sound_spec.rs): the sound as
    /// it plays, read by its declared settings, with the instrument's submixer, its pan from 0 to 100 and the note a
    /// drum is tuned from beside it.
    pub fn compiled(spec: &Data, rate: f64) -> Patch {
        let synth = SynthSound::from_data(spec);
        let beside = InstrumentSpec::from_data(spec);
        let tuned_from = beside.own(&TUNED_FROM).map(|note| note as f64);
        let oscillators = synth.part(OSCILLATORS);
        // A drum plays its hits in place of the oscillators, from a sound of its own (drums/).
        let plays = oscillators::plays_of(&oscillators);
        let sound = match plays {
            oscillators::Polyphony::Hits => {
                let drum = DrumOscillators::from_data(&oscillators);
                // A drum track's hits play every knob, its own or its default.
                let knobs = drum.get(&KNOBS);
                CompiledSound::Drums(
                    Drums::One(Drum::compiled(&drum, knobs, tuned_from.unwrap_or(MIDDLE_C))),
                    Box::new(drum_voice(&synth, tuned_from, rate, DrumPath::EachHit)),
                )
            }
            oscillators::Polyphony::Kit => CompiledSound::Drums(
                Drums::kit(&oscillators),
                Box::new(drum_voice(&synth, tuned_from, rate, DrumPath::WholeKit)),
            ),
            oscillators::Polyphony::Voices(_)
            | oscillators::Polyphony::OneVoice
            | oscillators::Polyphony::Keys
            | oscillators::Polyphony::Lanes(_) => CompiledSound::Modular(Box::new(modular(
                &synth,
                tuned_from,
                &beside.get(&WORDS),
                rate,
            ))),
        };
        // A type that plays every key held plays as many as the instrument has room for.
        let voices = match plays {
            oscillators::Polyphony::OneVoice => 1,
            oscillators::Polyphony::Keys => MOST_VOICES_AN_INSTRUMENT,
            oscillators::Polyphony::Lanes(lanes) => lanes.count as usize,
            _ => (synth.get(&VOICES) as usize).max(1),
        };
        // Only the Snail outputs a voice's routes read, besides those the bank's own routes read, are worked out.
        let mut voices_read = sound.modular().snail_reads.clone();
        let routes = synth.items(MATRIX);
        let knob_routes = matrix::knob_routes(&routes);
        for knob in &knob_routes {
            voices_read.extend(knob.route().snail_outputs_read());
        }
        let level_match = oscillators::gain_of(&oscillators);
        let effects = EffectChain::compiled(&synth.items(EFFECTS), chain_input(&sound), rate)
            .with_gain_after(level_match);
        let placing = MixerSend {
            submixer: (beside.get(&MIXER) - FIRST_SUBMIXER) as usize,
            pan: beside.get(&PAN) as f64 / PERCENT,
            volume: synth.get(&VOLUME) as f64 / PERCENT * BUILT_IN_LEVEL * level_match,
        };
        Patch {
            right: right_channel(&sound, &effects, rate),
            sound,
            side_levels: SideLevels::new(&placing, rate),
            placing,
            play: PlaySeed::default(),
            voices,
            glides: synth.get(&GLIDES) && oscillators::offers_glide_of(&oscillators),
            glide: Glide::compiled(&synth, rate),
            effects,
            knob_routes,
            lfos: LfoBank::compiled(&synth.items(LFOS), rate)
                .with_rate_routes(matrix::rate_routes(&routes))
                .with_weight_routes(matrix::weight_routes(&routes))
                .hearing_only(&voices_read),
            buffer: vec![0.0; MOST_FRAMES],
            set_aside: vec![0.0; MOST_FRAMES],
            used: false,
            tells_note: false,
            sounding: None,
            tail_left: 0,
            controls: ControlBank::compiled(&routes, rate),
            edit_glide: EditGlide::settled(rate),
            tempo_coarse: 0.0,
            tempo: None,
            playing: VoiceList::with_room(MOST_VOICES_AN_INSTRUMENT),
            pressed_keys: PressedKeys::default(),
            rested_at: None,
            spent: Vec::with_capacity(MOST_VOICES_AN_INSTRUMENT),
            worked: BlockOutcome::Silent,
            work_seconds: 0.0,
            ending: PatchEnding::default(),
            played: None,
            modulated: 0,
            chunk: Chunk::default(),
            rate,
        }
    }
}
