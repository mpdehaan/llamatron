// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The generator plugins the model knows: each one's name, its section of a set, and where its built-in one runs.

use llamatron_names::{spec, words};

/// A generator plugin as the model knows it: its name, its section of a set, and where its built-in one runs, or None.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plugin {
    pub name: &'static str,
    pub section: &'static str,
    pub built_in_place: Option<i64>,
}

pub static PLUGINS: &[Plugin] = &[
    Plugin {
        name: words::ARP,
        section: words::ARPS,
        built_in_place: Some(20),
    },
    Plugin {
        name: words::CHORDS,
        section: words::CHORDS,
        built_in_place: Some(10),
    },
    Plugin {
        name: spec::DRIFT,
        section: words::DRIFTS,
        built_in_place: None,
    },
    Plugin {
        name: words::GUITARIFY,
        section: words::GUITARIFIES,
        built_in_place: Some(30),
    },
    Plugin {
        name: words::HOCKET,
        section: words::HOCKETS,
        built_in_place: None,
    },
    Plugin {
        name: words::MUSICIAN,
        section: words::MUSICIANS,
        built_in_place: None,
    },
    Plugin {
        name: words::PHRASING,
        section: words::PHRASINGS,
        built_in_place: Some(70),
    },
    Plugin {
        name: words::SHAPES,
        section: words::SHAPES,
        built_in_place: None,
    },
    Plugin {
        name: words::TIMING,
        section: words::TIMINGS,
        built_in_place: Some(60),
    },
];
