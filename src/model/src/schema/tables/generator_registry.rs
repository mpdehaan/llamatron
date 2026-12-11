// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The generator kinds the model knows: each one's name, its section of a set, and where its built-in one runs.
use llamatron_core::editing::described::ObjectLayout;
use llamatron_strings::generator_texts::{
    accompaniment, arp, chords, drift, hocket, musician, phrasing, shapes, timing,
};

use crate::objects::generators::constants::generators;
use crate::objects::generators::{
    arp as arp_settings, chords as chords_settings, drift as drift_settings,
    hocket as hocket_settings, musician as musician_settings, phrasing as phrasing_settings,
    shapes as shapes_settings, timing as timing_settings, GeneratorSettings,
};

/// A generator kind as the model knows it: its name, its section of a set, where its built-in one runs, or None, and its
/// layout where its settings are declared.
#[derive(Clone, Copy, Debug)]
pub struct GeneratorEntry {
    pub name: &'static str,
    pub section: &'static str,
    pub built_in_place: Option<i64>,
    /// The word an undo's message names one of the kind by.
    pub changed_word: &'static str,
    /// Its settings in its file's order and where its page places them; None for a kind its table still describes.
    pub layout: Option<fn() -> ObjectLayout<GeneratorSettings>>,
}

pub static GENERATOR_REGISTRY: &[GeneratorEntry] = &[
    GeneratorEntry {
        name: generators::ARP,
        section: generators::ARPS,
        built_in_place: Some(20),
        changed_word: arp::MSG_CHANGED_WORD,
        layout: Some(arp_settings::layout),
    },
    GeneratorEntry {
        name: generators::CHORDS,
        section: generators::CHORDS,
        built_in_place: Some(10),
        changed_word: chords::MSG_CHANGED_WORD,
        layout: Some(chords_settings::layout),
    },
    GeneratorEntry {
        name: generators::DRIFT,
        section: generators::DRIFTS,
        built_in_place: None,
        changed_word: drift::MSG_CHANGED_WORD,
        layout: Some(drift_settings::layout),
    },
    GeneratorEntry {
        name: generators::ACCOMPANIMENT,
        section: generators::ACCOMPANIMENTS,
        built_in_place: Some(30),
        changed_word: accompaniment::MSG_CHANGED_WORD,
        layout: None,
    },
    GeneratorEntry {
        name: generators::HOCKET,
        section: generators::HOCKETS,
        built_in_place: None,
        changed_word: hocket::MSG_CHANGED_WORD,
        layout: Some(hocket_settings::layout),
    },
    GeneratorEntry {
        name: generators::MUSICIAN,
        section: generators::MUSICIANS,
        built_in_place: Some(40),
        changed_word: musician::MSG_CHANGED_WORD,
        layout: Some(musician_settings::layout),
    },
    GeneratorEntry {
        name: generators::PHRASING,
        section: generators::PHRASINGS,
        built_in_place: Some(70),
        changed_word: phrasing::MSG_CHANGED_WORD,
        layout: Some(phrasing_settings::layout),
    },
    GeneratorEntry {
        name: generators::SHAPES,
        section: generators::SHAPES,
        built_in_place: None,
        changed_word: shapes::MSG_CHANGED_WORD,
        layout: Some(shapes_settings::layout),
    },
    GeneratorEntry {
        name: generators::TIMING,
        section: generators::TIMINGS,
        built_in_place: Some(60),
        changed_word: timing::MSG_CHANGED_WORD,
        layout: Some(timing_settings::layout),
    },
];
