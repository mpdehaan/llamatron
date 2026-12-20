// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Growl, played as playback writes its sound: a note sounds through it, apart from the same note through every other
//! filter.

use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::synth::filters::growl::constants::NAME;
use llamatron_synthesis::synth::filters::{self, NO_FILTER};

use crate::synths::testing::{differs, energy_of, instrument, played, sound, typed};

/// A note of the basic engine through a filter of a type at its defaults.
fn through(kind: &str) -> Vec<f32> {
    played(&instrument(sound(&[(SoundWords::FILTER, typed(kind))])))
}

/// A note sounds through Growl, and differs from the same note through each other filter.
#[test]
fn a_note_through_growl_sounds_apart_from_every_other_filter() {
    let growl = through(NAME);
    assert!(energy_of(&growl) > 0.0, "a note sounds through Growl");
    let others =
        filters::REGISTRY.iter().filter(|entry| entry.name != NAME && entry.name != NO_FILTER);
    for entry in others {
        assert!(differs(&growl, &through(entry.name)), "Growl against {}", entry.name);
    }
}
