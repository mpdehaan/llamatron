// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The SID, played as playback writes its sound: a blank step of its Arpeggio is silent for its frame.

use llamatron_core::data::Data;
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec::{self, OSCILLATORS};
use llamatron_synthesis::synth::oscillators::sid::FRAMES_PER_SECOND;
use llamatron_tests::sounds::list;

use crate::synths::testing::{energy_of, instrument, played, sound, text, typed, whole, RATE};

/// The frame of the note the test listens to, from 0: past the note's attack, and one the arpeggio's second step
/// plays on.
const HEARD_FRAME: usize = 5;
/// The share of a frame's samples left out at each end, so that what is heard is the frame's own step.
const FRAME_EDGE: f64 = 0.1;
/// How much quieter than its sounding frame a silent frame is, at the least.
const SILENT_SHARE: f64 = 0.01;
/// How loud the step after a blank sounds beside the same step with no blank before it, at the least.
const SOUNDING_AGAIN_SHARE: f64 = 0.5;

/// The energy of a frame of one note of the SID through no filter, its Arpeggio the steps given.
fn frame_energy(steps: Vec<Data>, frame: usize) -> f64 {
    let oscillators = sound(&[(spec::TYPE, text(spec::SID)), (spec::ARPEGGIO, list(steps))]);
    let voice = sound(&[(OSCILLATORS, oscillators), (SoundWords::FILTER, typed(spec::NONE))]);
    let playing = played(&instrument(voice));
    let frame_samples = RATE / FRAMES_PER_SECOND;
    let start = (frame as f64 + FRAME_EDGE) * frame_samples;
    let end = (frame as f64 + 1.0 - FRAME_EDGE) * frame_samples;
    energy_of(&playing[start as usize..end as usize])
}

#[test]
fn a_blank_step_of_the_arpeggio_is_silent_for_its_frame() {
    let root = 0;
    let sounding = frame_energy(vec![whole(root), whole(root)], HEARD_FRAME);
    let blank = frame_energy(vec![whole(root), Data::Null], HEARD_FRAME);
    assert!(sounding > 0.0, "a step that is no blank sounds");
    assert!(
        blank < sounding * SILENT_SHARE,
        "the blank step's frame is silent: {blank} of {sounding}"
    );
    let next = HEARD_FRAME + 1;
    let after_the_blank = frame_energy(vec![whole(root), Data::Null], next);
    let unbroken = frame_energy(vec![whole(root), whole(root)], next);
    assert!(
        after_the_blank > unbroken * SOUNDING_AGAIN_SHARE,
        "the step after the blank sounds again"
    );
}
