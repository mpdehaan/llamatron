// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound each type of a voice's part is tried in, the settings of it tried, the company each sounds in, and the
//! sound with one of them moved to a value, as the Instrument page stores it; and each effect's settings likewise, in
//! the companies its settings of choices give it.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::{RowIndex, SavedObjectAccess, VisibleRow};
use llamatron_core::editing::plain::PlainValue;
use llamatron_model::file::constants::yaml_words;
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
use llamatron_synthesis::synth::oscillators::{plays, Polyphony, Suitability};
use llamatron_synthesis::synth::sound::{editor, offered_types, VOICE_PARTS};
use llamatron_tests::sounds::{list, modded_only, moved, shown_rows};

use crate::synths::testing::{instrument, route, sound, text, typed, whole, with_sound};

/// Drone's Tangle, up so that its oscillators bend each other, where Lean sets which is bent harder.
const DRONE_TANGLE: &str = "80";
/// Drone's Voices past its first pair, where Tuning places the further pairs and Spread sets them about their pitches.
const DRONE_SWARM_VOICES: &str = "4";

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

/// Every setting tried of every type of every part: its part, the part's type and the setting.
pub(crate) fn every_tried_setting() -> Vec<(&'static str, &'static str, &'static str)> {
    VOICE_PARTS
        .iter()
        .flat_map(|part| {
            offered_types(part, Suitability::Any)
                .into_iter()
                .map(move |(part_type, _)| (*part, part_type))
        })
        .flat_map(|(part, part_type)| {
            tried_settings(part, part_type)
                .into_iter()
                .map(move |setting| (part, part_type, setting))
        })
        .collect()
}

/// The sound a type of part is tried in: a synth whose other parts let the part be heard, such as a held envelope's
/// sustain or a filter at a cutoff Env2 moves.
pub(crate) fn tried_in(part: &str, part_type: &str) -> Data {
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

/// The settings a setting only sounds in company of, written first: the second oscillator Interval sets the pitch of,
/// the voice of the chip a shape or a noise belongs to, a sweep or a level that moves, an attack long enough to curve, a
/// sustain that holds into the release, a note soft enough not to accent, the gate's Lowpass mode or its ping, the
/// Organ's percussion switched on, Asheville's sub for its Sub level, Drone's Tangle for its Lean
/// and its further voices for its Tuning and Spread, Growl's triangle, the one wave Uneven bends, Speech's Toy chosen for its own settings,
/// and the Guitar's Bass mode for its own settings, Fretless switched on for Mwah.
fn company(part_type: &str, setting: &str) -> &'static [(&'static str, &'static str)] {
    match (part_type, setting) {
        (spec::SID, spec::INTERVAL) => &[(spec::RING_ON, yaml_words::TRUE)],
        (spec::POCKET, spec::WAVE_SHAPE) => &[(spec::CHIP_VOICE, spec::WAVE)],
        (spec::POCKET, spec::NOISE) => &[(spec::CHIP_VOICE, spec::NOISE)],
        (spec::POCKET, spec::SWEEP_STEP) | (spec::POCKET, spec::SWEEP_DIRECTION) => {
            &[(spec::SWEEP_PACE, "3")]
        }
        (spec::POWER_CART, spec::NOISE) => &[(spec::CHIP_VOICE, spec::NOISE)],
        (spec::POWER_CART, spec::SWEEP_STEP | spec::SWEEP_DIRECTION) => &[(spec::SWEEP_PACE, "3")],
        (spec::POWER_CART, spec::CHANNEL) => {
            &[(spec::SWEEP_PACE, "3"), (spec::SWEEP_DIRECTION, file_format::ChipDirection::UP)]
        }
        (spec::CHIP_FALL, spec::LOOP) => &[(spec::LEVEL_PACE, "1")],
        (spec::CHIP_STEPS, spec::LEVEL_DIRECTION) => {
            &[(spec::START_LEVEL, "8"), (spec::LEVEL_PACE, "3")]
        }
        (spec::ADSR, spec::ATTACK_CURVE)
        | (spec::AD, spec::ATTACK_CURVE)
        | (spec::AR, spec::ATTACK_CURVE) => &[(spec::ATTACK, "200")],
        (spec::ADSR, spec::RELEASE) => &[(spec::SUSTAIN, "80")],
        (spec::ACID_GATE, spec::SOFT_ATTACK) => {
            &[(part_values::CIRCUIT, part_values::MODDED), (spec::ACCENT_THRESHOLD, "127")]
        }
        (spec::ACID_GATE, part_values::CIRCUIT) => &[(spec::AMP_DECAY, "300")],
        (spec::DIODE, part_values::CIRCUIT) => &[(spec::FILTER_FM, "80")],
        (spec::ASHEVILLE, spec::OSC1_SHAPE)
        | (spec::ASHEVILLE, spec::OSC2_SHAPE)
        | (spec::ASHEVILLE, spec::OSC3_SHAPE) => &[(spec::MODEL, spec::CONTINUOUS)],
        (spec::ASHEVILLE, spec::FEEDBACK) => &[(spec::FEEDBACK_ON, yaml_words::TRUE)],
        (spec::ASHEVILLE, spec::OSC1_RATE) => &[(spec::OSC1_SPEED, spec::MEDIUM)],
        (spec::ASHEVILLE, spec::OSC2_RATE) => &[(spec::OSC2_SPEED, spec::MEDIUM)],
        (spec::ASHEVILLE, spec::OSC3_RATE) => &[(spec::OSC3_SPEED, spec::MEDIUM)],
        (spec::ASHEVILLE, spec::FEEDBACK_ON) => &[(spec::FEEDBACK, "80")],
        (spec::ASHEVILLE, spec::OSC1_SUB_LEVEL) => &[(spec::OSC1_SUB, "1")],
        (spec::ASHEVILLE, spec::OSC2_SUB_LEVEL) => &[(spec::OSC2_SUB, "1")],
        (spec::ASHEVILLE, spec::OSC3_SUB_LEVEL) => &[(spec::OSC3_SUB, "1")],
        (organ::NAME, organ::HARMONIC | organ::DECAY | organ::VOLUME) => {
            &[(organ::PERCUSSION, organ::ON)]
        }
        (drone::NAME, drone::LEAN) => &[(drone::TANGLE, DRONE_TANGLE)],
        (drone::NAME, drone::TUNING | drone::SPREAD) => &[(drone::VOICES, DRONE_SWARM_VOICES)],
        (growl::NAME, growl::UNEVEN) => &[(growl::OSC1_WAVE, growl::TRIANGLE)],
        (spec::SPEECH, spec::BUZZ | spec::SPEECH_GRAIN | spec::CLOCK) => &[(spec::MODE, spec::TOY)],
        (
            guitar::NAME,
            guitar::BASS_PLAYED_WITH
            | guitar::BASS_STRINGS
            | guitar::FRETLESS
            | guitar::BASS_TUNING,
        ) => &[(spec::MODE, guitar::BASS)],
        (guitar::NAME, guitar::MWAH) => {
            &[(spec::MODE, guitar::BASS), (guitar::FRETLESS, yaml_words::TRUE)]
        }
        _ => &[],
    }
}

/// A value as the trial writes it: a switch, a whole number where it reads as one, else text.
fn written(value: &str) -> Data {
    match value {
        yaml_words::TRUE => Data::Bool(true),
        yaml_words::FALSE => Data::Bool(false),
        _ => value.parse::<i128>().map_or_else(|_| Data::text(value), Data::Whole),
    }
}

/// The settings of a type tried: each its object writes, but a list it holds, and each a row of its page shows in the
/// sound it is tried in, such as the first of Basic's oscillators'. None for a type no object edits, nor for a kit's
/// oscillators, which show no row of their own: the kit's tests try its voices.
fn tried_settings(part: &str, part_type: &str) -> Vec<&'static str> {
    let Some(editor) = editor(part, part_type).filter(|_| plays(part_type) != Polyphony::Kit)
    else {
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

/// A setting of one type of part as it is tried: the instrument in the company it sounds in, its part's data, the row
/// its page shows for it and the part's object, which stores a value through the row.
pub(crate) struct TriedRow {
    pub(crate) base: Instrument,
    part: &'static str,
    held: Data,
    pub(crate) row: VisibleRow,
    editor: SavedObjectAccess,
}

impl TriedRow {
    /// A setting of a type of part, named by its part, type and setting, in the company it sounds in; an error naming
    /// it where its page shows no row for it there, and None for a type no object edits.
    pub(crate) fn of(
        part: &'static str,
        part_type: &str,
        setting: &str,
    ) -> Option<Result<TriedRow, String>> {
        let editor = editor(part, part_type)?;
        let mut base = instrument(tried_in(part, part_type));
        let modded = modded_only(&editor, part_type, setting)
            .then_some((part_values::CIRCUIT, part_values::MODDED));
        for (name, value) in company(part_type, setting).iter().chain(&modded) {
            base = with_sound(&base, &Sound::of(&base).with_part_value(part, name, written(value)));
        }
        let held = Sound::of(&base).part(part);
        let rows = shown_rows(&editor, &held);
        let Some(row) = rows.into_iter().find(|row| row.facts.setting == Some(setting)) else {
            return Some(Err(format!("{part} {part_type} {setting}: not shown")));
        };
        Some(Ok(TriedRow { base, part, held, row, editor }))
    }

    /// The values the row is moved to: each of its choices, the ends of its range, or a switch each way.
    pub(crate) fn values(&self) -> Vec<PlainValue> {
        moved(&self.row.facts)
    }

    /// The instrument with the setting at a value, as the page stores it; None where the part refuses the value.
    pub(crate) fn with_value(&self, value: &PlainValue) -> Option<Instrument> {
        let changed = (self.editor.store)(&self.held, &Data::Null, self.row.key, value).ok()?;
        let mut synth = Sound::of(&self.base).synth().clone();
        synth.set_part(self.part, changed);
        Some(with_sound(&self.base, &synth.to_data()))
    }
}

/// An effect's Mix at its fullest.
pub(crate) const FULL_MIX: i128 = 100;

/// An effect's block at a Mix in every company it is tried in: at its defaults, and at each choice of each of its
/// settings of choices, as the page stores it (an analog delay's start in the Analog mode).
pub(crate) fn companies(effect: &str, mix: i128) -> Vec<Data> {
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
pub(crate) fn stored(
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

/// A setting of an effect as it is tried: the effect's object, its block at full Mix in the first company the setting
/// shows in, and the setting's row there.
pub(crate) struct EffectRow {
    pub(crate) editor: SavedObjectAccess,
    pub(crate) block: Data,
    pub(crate) row: VisibleRow,
}

/// Every setting an effect's page shows, each once, in the first of its companies it shows in; none for an effect no
/// object edits.
pub(crate) fn effect_rows(effect: &str) -> Vec<EffectRow> {
    let Some(editor) = editor(spec::EFFECTS, effect) else {
        return Vec::new();
    };
    let mut rows: Vec<EffectRow> = Vec::new();
    for block in companies(effect, FULL_MIX) {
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
