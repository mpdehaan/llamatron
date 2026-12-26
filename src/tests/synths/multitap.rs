// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What MultiTap's echoes play in a song: how long after the last note they are still heard.

use llamatron_backend::constants::wire::event::NOTE_OFF;
use llamatron_backend::engine::EngineEvent;
use llamatron_core::data::Data;
use llamatron_math::Rational;
use llamatron_synthesis::constants::spec::{self, ANALOG, DIGITAL, EFFECT, MODE};
use llamatron_synthesis::dsp::testing::SECOND;
use llamatron_synthesis::effects::multitap::constants as multitap;

use crate::synths::drone_edits::played_through_edits;
use crate::synths::edited_effects::tempo_at;
use crate::synths::live_edits::ending_at_once_through;
use crate::synths::testing::{energy_of, sound, struck, text, whole, CHUNK, PITCH};
use crate::synths::tried::FULL_MIX;

/// One echo a half note after the sound, in a mode, with no feedback and no noise to ring on under it.
fn one_long_echo(mode: &str) -> Data {
    const HALF_NOTE: Rational = Rational::from_lowest_terms(1, 2);
    let (half_note, none) = (HALF_NOTE, 0);
    let off = || Data::Bool(false);
    sound(&[
        (EFFECT, text(multitap::NAME)),
        (MODE, text(mode)),
        (multitap::TAP1_DIVISION, Data::fraction(half_note)),
        (multitap::TAP2_ON, off()),
        (multitap::TAP3_ON, off()),
        (multitap::TAP4_ON, off()),
        (spec::FEEDBACK, whole(none)),
        (spec::NOISE, whole(none)),
        (spec::MIX, whole(FULL_MIX)),
    ])
}

/// In a slow song, an echo that comes long after the last note has ended is heard in both of MultiTap's modes.
#[test]
fn an_echo_long_after_the_last_note_is_heard_in_a_slow_song() {
    let (slow, half_note_seconds, sounding_chunks, silent) = (30, 4, 40, 1e-3);
    let (echo, note_ends) = (half_note_seconds * SECOND, sounding_chunks * CHUNK);
    for mode in [DIGITAL, ANALOG] {
        let mut events: Vec<EngineEvent> = tempo_at(0, slow).into();
        let release = EngineEvent { sample: note_ends as i64, kind: NOTE_OFF, ..struck(PITCH) };
        events.extend([struck(PITCH), release]);
        let echoing = ending_at_once_through(vec![one_long_echo(mode)]);
        let [left, _] = played_through_edits(events, &echoing, &[], echo + SECOND);
        let share = energy_of(&left[echo..]) / energy_of(&left[..echo]);
        assert!(share > silent, "{mode}: the echo has {share} of the energy of what came before");
    }
}
