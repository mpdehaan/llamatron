// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Organ, played as playback writes its sound: every drawbar is a Mod Matrix destination that moves the sound.

use llamatron_synthesis::constants::spec;
use llamatron_synthesis::constants::spec::OSCILLATORS;
use llamatron_synthesis::synth::oscillators::organ::constants as organ;
use llamatron_tests_sound::sounds::list;
use llamatron_tests_sound::synth_playing::{differs, instrument, played, route, sound, typed};

/// An Organ whose Mod Matrix routes velocity to a destination by an amount in percent.
fn organ_moved(destination: &str, amount: i128) -> Vec<f32> {
    let velocity = llamatron_model::file::constants::file_format::TrackWords::VELOCITY;
    let routes = list(vec![route(velocity, destination, amount)]);
    played(&instrument(sound(&[(OSCILLATORS, typed(organ::NAME)), (spec::MATRIX, routes)])))
}

/// Every drawbar, routed from velocity in the Mod Matrix, changes the Organ's sound: pushed in where it starts out, and
/// pulled out where it starts in.
#[test]
fn every_drawbar_is_moved_by_the_matrix() {
    let full = 100;
    let still = organ_moved(organ::DRAWBARS[0], 0);
    for drawbar in organ::DRAWBARS {
        let (out, back) = (organ_moved(drawbar, full), organ_moved(drawbar, -full));
        assert!(differs(&still, &out) || differs(&still, &back), "{drawbar}");
    }
}
