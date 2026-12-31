// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Volumes that the program itself sets: in every demo of `examples/`, the Volume of each instrument's sound is 100
//! at the most, the rest of its range left to a person.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_model::objects::instrument::settings::SOUND;
use llamatron_model::objects::setlist::Setlist;
use llamatron_synthesis::dsp::threads::map_on_threads;
use llamatron_synthesis::synth::sound::settings::{FULL_VOLUME, VOLUME};
use llamatron_tests_sets::sets::every_demo;

/// The Volume of each instrument of a set that is over the most, with the set's name and the track.
fn over_the_most(name: &str, set: &Setlist) -> Vec<String> {
    let mut over = Vec::new();
    for (track, instrument) in set.sounding_instruments() {
        let volume = instrument.get(&SOUND).get(&VOLUME);
        if volume > FULL_VOLUME {
            over.push(format!("{name}, {track:?}: {volume}"));
        }
    }
    over
}

#[test]
fn no_demo_sets_a_volume_over_100() {
    let demos = every_demo();
    let over = map_on_threads(&demos, |path| {
        let opened = Document::open_with_note(path).expect("the demo opens");
        over_the_most(&path.display().to_string(), opened.document.setlist())
    });
    assert!(!demos.is_empty(), "the demos are found");
    assert_eq!(over.concat(), Vec::<String>::new());
}
