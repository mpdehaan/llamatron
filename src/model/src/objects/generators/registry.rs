// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The generator kinds the model knows: each one's name, its settings and where it runs among the others.
use llamatron_core::editing::described::ObjectLayout;

use crate::objects::generators::constants::generators;
use crate::objects::generators::hand_playing::HandPlaying;
use crate::objects::generators::{
    accompaniment, arp, chords, phrasing, timing, GeneratorSettings, GeneratorSettingsContext,
};

/// A generator kind as the model knows it: its name, its place in the order the kinds run in, and its layout.
#[derive(Clone, Copy, Debug)]
pub struct GeneratorEntry {
    pub name: &'static str,
    pub built_in_place: i64,
    /// Its settings in its file's order and where its page places them.
    pub(crate) layout: fn() -> ObjectLayout<GeneratorSettings, GeneratorSettingsContext>,
    /// How it plays through an instrument that a hand frets; None for a kind that plays there as through any other.
    pub(crate) hand_playing: Option<HandPlaying>,
}

pub static GENERATOR_REGISTRY: &[GeneratorEntry] = &[
    GeneratorEntry {
        name: generators::ARP,
        built_in_place: 20,
        layout: arp::layout,
        hand_playing: None,
    },
    GeneratorEntry {
        name: generators::CHORDS,
        built_in_place: 10,
        layout: chords::layout,
        hand_playing: None,
    },
    GeneratorEntry {
        name: generators::ACCOMPANIMENT,
        built_in_place: 30,
        layout: accompaniment::layout,
        hand_playing: Some(accompaniment::HAND_PLAYING),
    },
    GeneratorEntry {
        name: generators::PHRASING,
        built_in_place: 70,
        layout: phrasing::layout,
        hand_playing: None,
    },
    GeneratorEntry {
        name: generators::TIMING,
        built_in_place: 60,
        layout: timing::layout,
        hand_playing: None,
    },
];

impl GeneratorEntry {
    /// The entry of a kind of generator, by its name; None for no kind.
    pub fn of_kind(kind: &str) -> Option<&'static GeneratorEntry> {
        GENERATOR_REGISTRY.iter().find(|entry| entry.name == kind)
    }
}
