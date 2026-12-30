// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound each type of a voice's part is tried in, the settings of it tried, the settings each needs to be heard,
//! and the sound with one of them moved to a value, as the Instrument page stores it; and each effect's settings
//! likewise, in the effect's block in each combination of its choices.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::{ObjectRow, RowIndex, SavedObjectAccess};
use llamatron_core::editing::plain::PlainValue;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec::{ENVELOPES, OSCILLATORS};
use llamatron_synthesis::constants::{file_format, spec};
use llamatron_synthesis::synth::constants::part_values;
use llamatron_synthesis::synth::oscillators::drone::constants as drone;
use llamatron_synthesis::synth::oscillators::growl::constants as growl;
use llamatron_synthesis::synth::oscillators::guitar::constants as guitar;
use llamatron_synthesis::synth::oscillators::organ::constants as organ;
use llamatron_synthesis::synth::oscillators::{plays, Polyphony};
use llamatron_synthesis::synth::sound::{editor, offered_types, VOICE_PARTS};

use crate::sounds::{list, modded_only, moved, shown_rows};
use crate::synth_playing::{instrument, route, sound, text, typed, whole, with_sound};

/// Drone's Tangle, up so that its oscillators bend each other, where Lean sets which is bent harder.
const DRONE_TANGLE: i128 = 80;
/// Drone's Voices past its first pair, where Tuning places the further pairs and Spread sets them about their pitches.
const DRONE_SWARM_VOICES: i128 = 4;
/// A chip's sweep and level paces that move, and the level a falling level starts at.
const TRIED_SWEEP_PACE: i128 = 3;
const TRIED_LEVEL_PACE: i128 = 3;
const TRIED_START_LEVEL: i128 = 8;
/// An attack long enough to curve, in milliseconds, and a sustain that holds into the release, in percent.
const CURVED_ATTACK_MS: i128 = 200;
const HELD_SUSTAIN_PERCENT: i128 = 80;
/// The acid gate's accent threshold above every note's velocity, and its amp's decay, in milliseconds.
const UNACCENTED_THRESHOLD: i128 = 127;
const ACID_AMP_DECAY_MS: i128 = 300;
/// The diode filter's FM, and Asheville's feedback, in percent.
const DIODE_FILTER_FM_PERCENT: i128 = 80;
const ASHEVILLE_FEEDBACK_PERCENT: i128 = 80;

/// The sound each part is tried in, where the part does not replace it: a saw through a Ladder at a cutoff Env2
/// moves, each envelope an ADSR held long enough to hear, and Env3 bending the pitch a little.
const TRIED_ATTACK_MS: i128 = 10;

const TRIED_DECAY_MS: i128 = 200;

const TRIED_SUSTAIN_PERCENT: i128 = 50;

const TRIED_RELEASE_MS: i128 = 200;

const TRIED_CUTOFF_HERTZ: i128 = 1500;

const TRIED_RESONANCE_PERCENT: i128 = 30;

const TRIED_ENV_AMOUNT_PERCENT: i128 = 50;

const TRIED_PITCH_AMOUNT_PERCENT: i128 = 20;

/// The basic oscillator's detune, in cents, so that its tried pulse beats.
const TRIED_DETUNE_CENTS: i128 = 7;

/// A type of a voice's part whose settings are tried.
pub struct TriedType {
    pub part: &'static str,
    pub part_type: &'static str,
}

impl TriedType {
    /// Every type of every part that has settings to try.
    pub fn every() -> Vec<TriedType> {
        let types_of = |part: &'static str| {
            offered_types(part).into_iter().map(move |(part_type, _)| TriedType { part, part_type })
        };
        VOICE_PARTS
            .into_iter()
            .flat_map(types_of)
            .filter(|tried| edited_type(tried.part, tried.part_type).is_some())
            .collect()
    }

    /// The part's name and the type's.
    pub fn name(&self) -> String {
        format!("{} {}", self.part, self.part_type)
    }

    /// The problems that a function finds with the type's settings, given the part, the type and each setting.
    pub fn problems(
        &self,
        problem_of: impl Fn(&'static str, &str, &str) -> Option<String>,
    ) -> Vec<String> {
        tried_settings(self.part, self.part_type)
            .into_iter()
            .filter_map(|setting| problem_of(self.part, self.part_type, setting))
            .collect()
    }
}

/// The sound a type of part is tried in: a synth whose other parts let the part be heard, such as a held envelope's
/// sustain or a filter at a cutoff Env2 moves.
pub fn tried_in(part: &str, part_type: &str) -> Data {
    let oscillators =
        if part == OSCILLATORS { oscillators_of(part_type) } else { one_saw_oscillator() };
    let filter = if part == SoundWords::FILTER {
        a_filter_env2_moves(part_type)
    } else {
        a_resonant_ladder()
    };
    let amp = if part == spec::AMP { typed(part_type) } else { typed(spec::CLEAN) };
    let envelopes =
        [spec::ENV1, spec::ENV2, spec::ENV3].map(|place| envelope_at(place, part, part_type));
    let pitch_route = route(spec::ENV3, spec::PITCH, TRIED_PITCH_AMOUNT_PERCENT);
    sound(&[
        (OSCILLATORS, oscillators),
        (ENVELOPES, list(envelopes.to_vec())),
        (SoundWords::FILTER, filter),
        (spec::AMP, amp),
        (spec::MATRIX, list(vec![pitch_route])),
    ])
}

/// The oscillators part of a type, as it is tried: Basic's one detuned pulse, the 1982 chip's pulse, or the type alone.
fn oscillators_of(part_type: &str) -> Data {
    match part_type {
        spec::BASIC => {
            sound(&[(spec::TYPE, text(spec::BASIC)), (OSCILLATORS, list(vec![a_detuned_pulse()]))])
        }
        spec::SID => sound(&[(spec::TYPE, text(spec::SID)), (spec::WAVE, text(spec::PULSE))]),
        other => typed(other),
    }
}

/// One of Basic's oscillators: a pulse, a little detuned.
fn a_detuned_pulse() -> Data {
    sound(&[(spec::WAVEFORM, text(spec::PULSE)), (spec::DETUNE, whole(TRIED_DETUNE_CENTS))])
}

/// Basic's oscillators: one saw.
fn one_saw_oscillator() -> Data {
    let saw = sound(&[(spec::WAVEFORM, text(spec::SAW))]);
    sound(&[(spec::TYPE, text(spec::BASIC)), (OSCILLATORS, list(vec![saw]))])
}

/// The envelope in a place: the part tried, where the part is that envelope, and a held envelope otherwise.
fn envelope_at(place: &str, part: &str, part_type: &str) -> Data {
    if part == place {
        typed(part_type)
    } else {
        a_held_envelope()
    }
}

/// An ADSR envelope whose sustain holds a note into its release.
fn a_held_envelope() -> Data {
    sound(&[
        (spec::TYPE, text(spec::ADSR)),
        (spec::ATTACK, whole(TRIED_ATTACK_MS)),
        (spec::DECAY, whole(TRIED_DECAY_MS)),
        (spec::SUSTAIN, whole(TRIED_SUSTAIN_PERCENT)),
        (spec::RELEASE, whole(TRIED_RELEASE_MS)),
    ])
}

/// A filter of a type whose cutoff Env2 moves, not following the key.
fn a_filter_env2_moves(part_type: &str) -> Data {
    sound(&[
        (spec::TYPE, text(part_type)),
        (spec::ENV_AMOUNT, whole(TRIED_ENV_AMOUNT_PERCENT)),
        (spec::KEY_TRACK, whole(0)),
    ])
}

/// The ladder filter at a middle cutoff, with some resonance, Env2 moving it.
fn a_resonant_ladder() -> Data {
    sound(&[
        (spec::TYPE, text(spec::LADDER)),
        (spec::CUTOFF, whole(TRIED_CUTOFF_HERTZ)),
        (spec::RESONANCE, whole(TRIED_RESONANCE_PERCENT)),
        (spec::ENV_AMOUNT, whole(TRIED_ENV_AMOUNT_PERCENT)),
    ])
}

/// The settings a setting needs to be heard, written first: the second oscillator Interval sets the pitch of, the
/// voice of the chip a shape or a noise belongs to, a sweep or a level that moves, an attack long enough to curve, a
/// sustain that holds into the release, a note soft enough not to accent, the gate's Lowpass mode or its ping, the
/// Organ's percussion switched on, Asheville's sub for its Sub level, Drone's Tangle for its Lean and its further
/// voices for its Tuning and Spread, Growl's triangle, the one wave Uneven bends, Speech's Toy chosen for its own
/// settings, and the Guitar's Bass mode for its own settings, Fretless switched on for Mwah.
fn settings_needed(part_type: &str, setting: &str) -> Vec<(&'static str, Data)> {
    match (part_type, setting) {
        (spec::SID, spec::INTERVAL) => vec![(spec::RING_ON, switched_on())],
        (spec::POCKET, spec::WAVE_SHAPE) => vec![(spec::CHIP_VOICE, text(spec::WAVE))],
        (spec::POCKET, spec::NOISE) => vec![(spec::CHIP_VOICE, text(spec::NOISE))],
        (spec::POCKET, spec::SWEEP_STEP) | (spec::POCKET, spec::SWEEP_DIRECTION) => {
            vec![(spec::SWEEP_PACE, whole(TRIED_SWEEP_PACE))]
        }
        (spec::POWER_CART, spec::NOISE) => vec![(spec::CHIP_VOICE, text(spec::NOISE))],
        (spec::POWER_CART, spec::SWEEP_STEP | spec::SWEEP_DIRECTION) => {
            vec![(spec::SWEEP_PACE, whole(TRIED_SWEEP_PACE))]
        }
        (spec::POWER_CART, spec::CHANNEL) => vec![
            (spec::SWEEP_PACE, whole(TRIED_SWEEP_PACE)),
            (spec::SWEEP_DIRECTION, text(file_format::ChipDirection::UP)),
        ],
        (spec::CHIP_FALL, spec::LOOP) => vec![(spec::LEVEL_PACE, whole(1))],
        (spec::CHIP_STEPS, spec::LEVEL_DIRECTION) => vec![
            (spec::START_LEVEL, whole(TRIED_START_LEVEL)),
            (spec::LEVEL_PACE, whole(TRIED_LEVEL_PACE)),
        ],
        (spec::ADSR, spec::ATTACK_CURVE)
        | (spec::AD, spec::ATTACK_CURVE)
        | (spec::AR, spec::ATTACK_CURVE) => vec![(spec::ATTACK, whole(CURVED_ATTACK_MS))],
        (spec::ADSR, spec::RELEASE) => vec![(spec::SUSTAIN, whole(HELD_SUSTAIN_PERCENT))],
        (spec::ACID_GATE, spec::SOFT_ATTACK) => vec![
            (part_values::CIRCUIT, text(part_values::MODDED)),
            (spec::ACCENT_THRESHOLD, whole(UNACCENTED_THRESHOLD)),
        ],
        (spec::ACID_GATE, part_values::CIRCUIT) => {
            vec![(spec::AMP_DECAY, whole(ACID_AMP_DECAY_MS))]
        }
        (spec::DIODE, part_values::CIRCUIT) => {
            vec![(spec::FILTER_FM, whole(DIODE_FILTER_FM_PERCENT))]
        }
        (spec::ASHEVILLE, spec::OSC1_SHAPE)
        | (spec::ASHEVILLE, spec::OSC2_SHAPE)
        | (spec::ASHEVILLE, spec::OSC3_SHAPE) => vec![(spec::MODEL, text(spec::CONTINUOUS))],
        (spec::ASHEVILLE, spec::FEEDBACK) => vec![(spec::FEEDBACK_ON, switched_on())],
        (spec::ASHEVILLE, spec::OSC1_RATE) => vec![(spec::OSC1_SPEED, text(spec::MEDIUM))],
        (spec::ASHEVILLE, spec::OSC2_RATE) => vec![(spec::OSC2_SPEED, text(spec::MEDIUM))],
        (spec::ASHEVILLE, spec::OSC3_RATE) => vec![(spec::OSC3_SPEED, text(spec::MEDIUM))],
        (spec::ASHEVILLE, spec::FEEDBACK_ON) => {
            vec![(spec::FEEDBACK, whole(ASHEVILLE_FEEDBACK_PERCENT))]
        }
        (spec::ASHEVILLE, spec::OSC1_SUB_LEVEL) => vec![(spec::OSC1_SUB, whole(1))],
        (spec::ASHEVILLE, spec::OSC2_SUB_LEVEL) => vec![(spec::OSC2_SUB, whole(1))],
        (spec::ASHEVILLE, spec::OSC3_SUB_LEVEL) => vec![(spec::OSC3_SUB, whole(1))],
        (organ::NAME, organ::HARMONIC | organ::DECAY | organ::VOLUME) => {
            vec![(organ::PERCUSSION, text(organ::ON))]
        }
        (drone::NAME, drone::LEAN) => vec![(drone::TANGLE, whole(DRONE_TANGLE))],
        (drone::NAME, drone::TUNING | drone::SPREAD) => {
            vec![(drone::VOICES, whole(DRONE_SWARM_VOICES))]
        }
        (growl::NAME, growl::UNEVEN) => vec![(growl::OSC1_WAVE, text(growl::TRIANGLE))],
        (spec::SPEECH, spec::BUZZ | spec::SPEECH_GRAIN | spec::CLOCK) => {
            vec![(spec::MODE, text(spec::TOY))]
        }
        (
            guitar::NAME,
            guitar::BASS_PLAYED_WITH
            | guitar::BASS_STRINGS
            | guitar::FRETLESS
            | guitar::BASS_TUNING,
        ) => vec![(spec::MODE, text(guitar::BASS))],
        (guitar::NAME, guitar::MWAH) => {
            vec![(spec::MODE, text(guitar::BASS)), (guitar::FRETLESS, switched_on())]
        }
        _ => Vec::new(),
    }
}

/// A setting switched on.
fn switched_on() -> Data {
    Data::Bool(true)
}

/// The object that edits a type whose settings are tried: none for a type no object edits, nor for a kit's oscillators,
/// which show no row of their own, since the kit's tests try its voices.
fn edited_type(part: &str, part_type: &str) -> Option<SavedObjectAccess> {
    editor(part, part_type).filter(|_| plays(part_type) != Polyphony::Kit)
}

/// The settings of a type tried: each its object writes, but a list it holds, and each a row of its page shows in the
/// sound it is tried in, such as the first of Basic's oscillators'.
pub fn tried_settings(part: &str, part_type: &str) -> Vec<&'static str> {
    let Some(editor) = edited_type(part, part_type) else {
        return Vec::new();
    };
    let held = Sound::of(&instrument(tried_in(part, part_type))).part(part);
    let is_list = |name: &&str| held.get(name).and_then(Data::as_list).is_some();
    let mut tried: Vec<&'static str> = (editor.names)();
    tried.retain(|name| !is_list(name));
    for name in shown_rows(&editor, &held).into_iter().filter_map(|row| row.facts.setting) {
        if !tried.contains(&name) {
            tried.push(name);
        }
    }
    tried
}

/// A setting of one type of part as it is tried: the instrument with the settings the setting needs to be heard, its
/// part's data, the row its page shows for it and the part's object, which stores a value through the row.
pub struct TriedRow {
    pub base: Instrument,
    part: &'static str,
    held: Data,
    pub row: ObjectRow,
    editor: SavedObjectAccess,
}

impl TriedRow {
    /// A setting of a type of part, named by its part, type and setting, with the settings it needs to be heard; an
    /// error naming it where its page shows no row for it there, and None for a type no object edits.
    pub fn of(
        part: &'static str,
        part_type: &str,
        setting: &str,
    ) -> Option<Result<TriedRow, String>> {
        let editor = editor(part, part_type)?;
        let mut base = instrument(tried_in(part, part_type));
        let modded = modded_only(&editor, part_type, setting)
            .then(|| (part_values::CIRCUIT, text(part_values::MODDED)));
        for (name, value) in settings_needed(part_type, setting).into_iter().chain(modded) {
            base = with_sound(&base, &Sound::of(&base).with_part_value(part, name, value));
        }
        let held = Sound::of(&base).part(part);
        let rows = shown_rows(&editor, &held);
        let Some(row) = rows.into_iter().find(|row| row.facts.setting == Some(setting)) else {
            return Some(Err(format!("{part} {part_type} {setting}: not shown")));
        };
        Some(Ok(TriedRow { base, part, held, row, editor }))
    }

    /// The values the row is moved to: each of its choices, the ends of its range, or a switch each way.
    pub fn values(&self) -> Vec<PlainValue> {
        moved(&self.row.facts)
    }

    /// The instrument with the setting at a value, as the page stores it; None where the part refuses the value.
    pub fn with_value(&self, value: &PlainValue) -> Option<Instrument> {
        let changed = (self.editor.store)(&self.held, &Data::Null, self.row.key, value).ok()?;
        let mut synth = Sound::of(&self.base).synth().clone();
        synth.set_part(self.part, changed);
        Some(with_sound(&self.base, &synth.to_data()))
    }
}

/// An effect's Mix at its fullest.
pub const FULL_MIX: i128 = 100;

/// An effect's block at a Mix in each combination of its choices it is tried in: at its defaults, and at each choice of
/// each of its settings of choices, as the page stores it (an analog delay's start in the Analog mode).
pub fn effect_variants(effect: &str, mix: i128) -> Vec<Data> {
    let plain = sound(&[(spec::EFFECT, text(effect)), (spec::MIX, whole(mix))]);
    let Some(editor) = editor(spec::EFFECTS, effect) else {
        return vec![plain];
    };
    let mut blocks = vec![plain.clone()];
    for row in shown_rows(&editor, &plain).iter().filter(|row| row.facts.choices.is_some()) {
        let values = moved(&row.facts);
        blocks.extend(values.iter().filter_map(|value| stored(&editor, &plain, row.key, value)));
    }
    blocks
}

/// An effect's block with one of its rows at a value, as the page stores it; None where the effect refuses the value.
pub fn stored(
    editor: &SavedObjectAccess,
    block: &Data,
    key: RowIndex,
    value: &PlainValue,
) -> Option<Data> {
    let changed = (editor.store)(block, &Data::Null, key, value).ok()?;
    let mut moved = block.clone();
    moved.set_all(&changed);
    Some(moved)
}

/// A setting of an effect as it is tried: the effect's object, its block at full Mix in the first combination of its
/// choices the setting shows in, and the setting's row there.
pub struct EffectRow {
    pub editor: SavedObjectAccess,
    pub block: Data,
    pub row: ObjectRow,
}

/// Every setting an effect's page shows, each once, in the first combination of the effect's choices it shows in; none
/// for an effect no object edits.
pub fn effect_rows(effect: &str) -> Vec<EffectRow> {
    let Some(editor) = editor(spec::EFFECTS, effect) else {
        return Vec::new();
    };
    let mut rows: Vec<EffectRow> = Vec::new();
    for block in effect_variants(effect, FULL_MIX) {
        for row in shown_rows(&editor, &block) {
            let Some(setting) = row.facts.setting else {
                continue;
            };
            if rows.iter().all(|tried| tried.row.facts.setting != Some(setting)) {
                rows.push(EffectRow { editor, block: block.clone(), row });
            }
        }
    }
    rows
}
