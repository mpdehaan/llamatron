// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The generator plugins the model knows: each one's name, its section of a set, and where its built-in one runs.

use llamatron_names::{generator_names, spec};

/// A generator plugin as the model knows it: its name, its section of a set, and where its built-in one runs, or None.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plugin {
    pub name: &'static str,
    pub section: &'static str,
    pub built_in_place: Option<i64>,
}

pub static PLUGINS: &[Plugin] = &[
    Plugin {
        name: generator_names::ARP,
        section: generator_names::ARPS,
        built_in_place: Some(20),
    },
    Plugin {
        name: generator_names::CHORDS,
        section: generator_names::CHORDS,
        built_in_place: Some(10),
    },
    Plugin {
        name: spec::DRIFT,
        section: generator_names::DRIFTS,
        built_in_place: None,
    },
    Plugin {
        name: generator_names::GUITARIFY,
        section: generator_names::GUITARIFIES,
        built_in_place: Some(30),
    },
    Plugin {
        name: generator_names::HOCKET,
        section: generator_names::HOCKETS,
        built_in_place: None,
    },
    Plugin {
        name: generator_names::MUSICIAN,
        section: generator_names::MUSICIANS,
        built_in_place: None,
    },
    Plugin {
        name: generator_names::PHRASING,
        section: generator_names::PHRASINGS,
        built_in_place: Some(70),
    },
    Plugin {
        name: generator_names::SHAPES,
        section: generator_names::SHAPES,
        built_in_place: None,
    },
    Plugin {
        name: generator_names::TIMING,
        section: generator_names::TIMINGS,
        built_in_place: Some(60),
    },
];
