// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests of `listening`.

use llamatron_model::objects::setlist::Setlist;
use llamatron_names::{generator_names, label_keys};

use super::*;
use crate::document::Document;

/// A song of a drum track and a notes track, neither with an instrument, and a drum track with one.
const TRACKS_SET: &str = include_str!("../../../../../src/tracker/tests/data/tracks_set.yml");

/// Listen on a drum track with no instrument plays FluidSynth's drum kit without asking, where FluidSynth is installed;
/// a notes track, a drum track with an instrument of its own, or no FluidSynth, still go the usual way.
#[test]
fn a_drum_track_with_no_instrument_listens_through_the_drum_kit() {
    let setlist = Setlist::read_text(TRACKS_SET).expect("the scenario's set is valid");
    let mut app = App::new(Document::new(setlist, None));
    app.fluidsynth_installed = true;
    assert!(listens_through_drum_kit(&app, spec::DRUMS));
    assert!(!listens_through_drum_kit(&app, label_keys::LEAD));
    assert!(!listens_through_drum_kit(&app, generator_names::PLAYED));
    app.fluidsynth_installed = false;
    assert!(!listens_through_drum_kit(&app, spec::DRUMS));
}
