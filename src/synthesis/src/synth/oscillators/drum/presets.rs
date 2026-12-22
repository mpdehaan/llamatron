// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The presets of MechaDrum as one drum, its plain sound first.

use super::text;
use crate::constants::spec;
use crate::synth::presets::{SoundPreset, CLEAN_AMP, NO_ENVELOPES, NO_FILTER};
use crate::PartConfig::{Map, Text, Whole, Wholes};

pub(crate) static PRESETS: &[SoundPreset] = &[
    SoundPreset::new(
        text::MSG_KICK_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::DRUM)), (spec::MACHINE, Text(spec::KICK))]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_KICK_PRESET),
    SoundPreset::new(
        text::MSG_HARD_KICK_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::KICK)),
                    (spec::KICK_MODEL, Text(spec::HARD)),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_KICK_PRESET),
    SoundPreset::new(
        text::MSG_LONG_KICK_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::KICK)),
                    (spec::KNOBS, Wholes(&[50, 110, 40, 64, 64])),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_KICK_PRESET),
    SoundPreset::new(
        text::MSG_SHORT_KICK_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::KICK)),
                    (spec::KNOBS, Wholes(&[64, 30, 80, 90, 64])),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_KICK_PRESET),
    SoundPreset::new(
        text::MSG_CLICK_KICK_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::KICK)),
                    (spec::KICK_MODEL, Text(spec::HARD)),
                    (spec::KNOBS, Wholes(&[64, 40, 110, 64, 64])),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_KICK_PRESET),
    SoundPreset::new(
        text::MSG_GATED_KICK_PRESET,
        Map(&[
            (spec::VOLUME, Whole(126)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::KICK)),
                    (spec::KICK_MODEL, Text(spec::HELD)),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_KICK_PRESET),
    SoundPreset::new(
        text::MSG_SWEEP_KICK_PRESET,
        Map(&[
            (spec::VOLUME, Whole(120)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::KICK)),
                    (spec::KICK_MODEL, Text(spec::MORPH)),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_KICK_PRESET),
    SoundPreset::new(
        text::MSG_DRIVEN_KICK_PRESET,
        Map(&[
            (spec::VOLUME, Whole(77)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::KICK)),
                    (spec::KICK_MODEL, Text(spec::MORPH)),
                    (spec::KNOBS, Wholes(&[64, 64, 100, 110, 64])),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_KICK_PRESET),
    SoundPreset::new(
        text::MSG_SNARE_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::DRUM)), (spec::MACHINE, Text(spec::SNARE))]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_SNARE_PRESET),
    SoundPreset::new(
        text::MSG_GATED_SNARE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(139)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::SNARE)),
                    (spec::SNARE_MODEL, Text(spec::GATED)),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_SNARE_PRESET),
    SoundPreset::new(
        text::MSG_TIGHT_SNARE_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::SNARE)),
                    (spec::KNOBS, Wholes(&[76, 30, 64, 64, 64])),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_SNARE_PRESET),
    SoundPreset::new(
        text::MSG_NOISE_SNARE_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::SNARE)),
                    (spec::KNOBS, Wholes(&[64, 80, 90, 110, 64])),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_SNARE_PRESET),
    SoundPreset::new(
        text::MSG_LOW_SNARE_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::SNARE)),
                    (spec::KNOBS, Wholes(&[50, 64, 64, 20, 64])),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_SNARE_PRESET),
    SoundPreset::new(
        text::MSG_LONG_GATED_SNARE_PRESET,
        Map(&[
            (spec::VOLUME, Whole(146)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::SNARE)),
                    (spec::SNARE_MODEL, Text(spec::GATED)),
                    (spec::KNOBS, Wholes(&[60, 100, 70, 64, 64])),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_SNARE_PRESET),
    SoundPreset::new(
        text::MSG_CLOSED_HAT_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::HATS)),
                    (spec::KNOBS, Wholes(&[84, 14, 72, 64, 64])),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_CLOSED_HAT_PRESET),
    SoundPreset::new(
        text::MSG_TICK_HAT_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::HATS)),
                    (spec::KNOBS, Wholes(&[96, 6, 40, 100, 64])),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_CLOSED_HAT_PRESET),
    SoundPreset::new(
        text::MSG_OPEN_HAT_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::HATS)),
                    (spec::KNOBS, Wholes(&[80, 84, 72, 64, 64])),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_OPEN_HAT_PRESET),
    SoundPreset::new(
        text::MSG_LONG_OPEN_HAT_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::HATS)),
                    (spec::KNOBS, Wholes(&[60, 120, 90, 64, 64])),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_OPEN_HAT_PRESET),
    SoundPreset::new(
        text::MSG_LOW_OPEN_HAT_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::HATS)),
                    (spec::KNOBS, Wholes(&[80, 84, 72, 64, 110])),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_OPEN_HAT_PRESET),
    SoundPreset::new(
        text::MSG_CLAP_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::DRUM)), (spec::MACHINE, Text(spec::CLAP))]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_CLAP_PRESET),
    SoundPreset::new(
        text::MSG_EVEN_CLAP_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::CLAP)),
                    (spec::CLAP_MODEL, Text(spec::EVEN)),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_CLAP_PRESET),
    SoundPreset::new(
        text::MSG_TIGHT_CLAP_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::CLAP)),
                    (spec::KNOBS, Wholes(&[64, 30, 100, 64, 64])),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_CLAP_PRESET),
    SoundPreset::new(
        text::MSG_LONG_CLAP_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::CLAP)),
                    (spec::KNOBS, Wholes(&[64, 100, 64, 100, 64])),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_CLAP_PRESET),
    SoundPreset::new(
        text::MSG_TOM_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::TOM)),
                    (spec::KNOBS, Wholes(&[60, 60, 40, 64, 40])),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_TOM_PRESET),
    SoundPreset::new(
        text::MSG_SYNTH_TOM_PRESET,
        Map(&[
            (spec::VOLUME, Whole(63)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::TOM)),
                    (spec::TOM_MODEL, Text(spec::TRIANGLE)),
                    (spec::KNOBS, Wholes(&[60, 60, 40, 64, 40])),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_TOM_PRESET),
    SoundPreset::new(
        text::MSG_HARD_TOM_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::TOM)),
                    (spec::KNOBS, Wholes(&[60, 60, 110, 100, 40])),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_TOM_PRESET),
    SoundPreset::new(
        text::MSG_RIM_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::DRUM)), (spec::MACHINE, Text(spec::RIM))]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_RIM_PRESET),
    SoundPreset::new(
        text::MSG_HARD_RIM_PRESET,
        Map(&[
            (spec::VOLUME, Whole(103)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::RIM)),
                    (spec::RIM_MODEL, Text(spec::CLIPPED)),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_RIM_PRESET),
    SoundPreset::new(
        text::MSG_LOW_RIM_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::RIM)),
                    (spec::KNOBS, Wholes(&[64, 64, 0, 64, 64])),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_RIM_PRESET),
    SoundPreset::new(
        text::MSG_HIGH_RIM_PRESET,
        Map(&[
            (spec::VOLUME, Whole(105)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::RIM)),
                    (spec::KNOBS, Wholes(&[64, 64, 127, 0, 64])),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_RIM_PRESET),
    SoundPreset::new(
        text::MSG_COWBELL_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::DRUM)), (spec::MACHINE, Text(spec::COWBELL))]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_COWBELL_PRESET),
    SoundPreset::new(
        text::MSG_SHORT_COWBELL_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::COWBELL)),
                    (spec::KNOBS, Wholes(&[64, 64, 64, 0, 64])),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_COWBELL_PRESET),
    SoundPreset::new(
        text::MSG_KARPLUS_PRESET,
        Map(&[
            (
                spec::OSCILLATORS,
                Map(&[(spec::TYPE, Text(spec::DRUM)), (spec::MACHINE, Text(spec::KARPLUS))]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_KARPLUS_PRESET),
    SoundPreset::new(
        text::MSG_KARPLUS_STRING_PRESET,
        Map(&[
            (spec::VOLUME, Whole(110)),
            (
                spec::OSCILLATORS,
                Map(&[
                    (spec::TYPE, Text(spec::DRUM)),
                    (spec::MACHINE, Text(spec::KARPLUS)),
                    (spec::KNOBS, Wholes(&[64, 64, 64, 0, 64])),
                ]),
            ),
            NO_ENVELOPES,
            NO_FILTER,
            CLEAN_AMP,
        ]),
    )
    .under(text::MSG_KARPLUS_PRESET),
];
