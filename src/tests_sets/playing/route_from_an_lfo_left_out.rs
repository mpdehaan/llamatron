// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A set with a Mod Matrix route from a modulator that it does not describe, as a person hears it in the export.

use llamatron_model::objects::setlist::Setlist;
use llamatron_tests_sets::exported_sound::exported_set;
use llamatron_tests_sets::{read_set, set_text, with_replaced};

const SCENARIO: &str = "playing/route_from_an_lfo_left_out.yml";
/// The synth's oscillators as the set writes them, and the same with an LFO written after them.
const OSCILLATORS: &str = "oscillators: { type: basic }";
const WITH_AN_LFO: &str = "oscillators: { type: basic }
            lfos: [~, { type: lfo, shape: sine, speed: medium, rate_percent: RATE }]";
/// The Rate of an LFO that nobody has set, and another.
const STARTING_RATE: i64 = 74;
const SLOWER_RATE: i64 = 40;

/// The set with its second LFO written in full, at a Rate.
fn with_an_lfo_at(rate: i64) -> Setlist {
    let written = WITH_AN_LFO.replace("RATE", &rate.to_string());
    let text = with_replaced(set_text(SCENARIO), &[(OSCILLATORS, &written)]);
    Setlist::read_text(&text).expect("the set is valid")
}

#[test]
fn a_route_from_an_lfo_that_its_set_leaves_out_plays_an_lfo_at_its_starting_settings() {
    let (_, played) = exported_set(&read_set(SCENARIO));
    assert_eq!(played, exported_set(&with_an_lfo_at(STARTING_RATE)).1);
    assert_ne!(played, exported_set(&with_an_lfo_at(SLOWER_RATE)).1, "its LFO is heard");
}
