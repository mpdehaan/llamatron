// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Builds the fields of a sound's parts, such as its oscillators, filter and envelopes.

use llamatron_core::editing::control::{Growth, Strides};
use llamatron_core::editing::described::HasSettings as _;
use llamatron_strings::synths;
use llamatron_synthesis::constants::file_format::{FILTER_SHARINGS, GLIDE_SHAPES};
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::constants::spec::{FILTER_SHARING, GLIDE, GLIDE_SHAPE, VOICES};
use llamatron_synthesis::synth::oscillators as oscillator_types;
use llamatron_synthesis::synth::sound::settings::{self, MAX_GLIDE_MS, MAX_VOICES};
use llamatron_synthesis::synth::text::{MSG_FILTER_SHARING_NAMES, MSG_GLIDE_SHAPE_NAMES};

use super::values::{chosen, glides_on, names_in, part_label, sound_types, type_choice};
use super::wiring::{Wiring, Write};
use super::InstrumentEditor;
use crate::fields::field::{Field, NumberField};
use crate::fields::gauges::strided_gauge;
use crate::playback::instrument_sound::Sound;
use crate::widgets::controls::horizontal_gauge::HorizontalGauge;

/// Whether the synth plays one note at a time: a one-voice type, or a type of voices set to one.
fn plays_one_note(sound: &Sound) -> bool {
    let voices = sound.synth().get(&settings::VOICES);
    match oscillator_types::plays(&sound.part_type(spec::OSCILLATORS)) {
        oscillator_types::Polyphony::OneVoice => true,
        oscillator_types::Polyphony::Voices => voices <= 1,
        oscillator_types::Polyphony::Hits | oscillator_types::Polyphony::Kit => false,
    }
}

/// Whether the synth plays voices, more than one at a time.
fn plays_chords(sound: &Sound) -> bool {
    let kind = sound.part_type(spec::OSCILLATORS);
    oscillator_types::plays(&kind).has_voices() && !plays_one_note(sound)
}

impl InstrumentEditor {
    pub(super) fn type_field(sound: &Sound, part: &'static str, wiring: &mut Wiring) -> Field {
        let label = part_label(part, synths::MSG_PART_TYPE_LABEL);
        let field = type_choice(&label, sound_types(sound, part), &sound.part_type(part));
        wiring.connected(
            Write::PartType(part),
            field.with_label_override(synths::MSG_PART_TYPE_LABEL),
        )
    }

    fn glide_shape_field(sound: &Sound) -> Field {
        chosen(
            synths::MSG_GLIDE_SHAPE_LABEL,
            GLIDE_SHAPES,
            &names_in(MSG_GLIDE_SHAPE_NAMES, GLIDE_SHAPES),
            sound.synth().get(&settings::GLIDE_SHAPE),
        )
    }

    /// The Filter setting, which chooses whether the notes share one filter, when more than one note sounds at a time.
    pub(super) fn filter_sharing_field(sound: &Sound, wiring: &mut Wiring) -> Option<Field> {
        if !plays_chords(sound) {
            return None;
        }
        let sharing = sound.synth().get(&settings::FILTER_SHARING);
        Some(wiring.connected(
            Write::Sound(FILTER_SHARING),
            chosen(
                synths::MSG_FILTER_SHARING_LABEL,
                FILTER_SHARINGS,
                &names_in(MSG_FILTER_SHARING_NAMES, FILTER_SHARINGS),
                sharing,
            ),
        ))
    }

    /// Glide, Glide time and Glide shape, when the synth's type offers Glide and it plays one note at a time, the only
    /// time a note slides.
    pub(super) fn glide_fields(sound: &Sound, wiring: &mut Wiring) -> Vec<Field> {
        let offered = oscillator_types::offers_glide(&sound.part_type(spec::OSCILLATORS));
        if !offered || !plays_one_note(sound) {
            return Vec::new();
        }
        let glide_time = HorizontalGauge {
            number: sound.synth().get(&settings::GLIDE),
            lowest: 0,
            highest: MAX_GLIDE_MS,
            unit: synths::MSG_MILLISECONDS_SHOWN,
            growth: Growth::Logarithmic,
            divisor: 1,
        };
        vec![
            wiring.connected(
                Write::Sound(spec::GLIDES),
                Field::toggle(synths::MSG_GLIDE_LABEL, glides_on(sound)),
            ),
            wiring.connected(
                Write::Sound(GLIDE),
                strided_gauge(synths::MSG_GLIDE_TIME_LABEL, &glide_time, Strides::TIME),
            ),
            wiring.connected(Write::Sound(GLIDE_SHAPE), Self::glide_shape_field(sound)),
        ]
    }

    pub(super) fn voices_field(sound: &Sound, wiring: &mut Wiring) -> Option<Field> {
        let kind = sound.part_type(spec::OSCILLATORS);
        if oscillator_types::plays(&kind) != oscillator_types::Polyphony::Voices {
            return None;
        }
        Some(wiring.connected(
            Write::Sound(VOICES),
            Field::number(NumberField {
                label: synths::MSG_VOICES_LABEL,
                number: Some(sound.synth().get(&settings::VOICES)),
                lowest: Some(1),
                highest: Some(MAX_VOICES),
                start: 1,
                ..NumberField::default()
            }),
        ))
    }
}
