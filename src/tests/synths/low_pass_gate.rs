// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The low-pass gate, played as the tracker writes its sound: it unhooks the envelopes it stands for.

use llamatron_synthesis::constants::spec;

use crate::synths::testing::{envelope_heard, routed, switched_off};

/// The low-pass gate on the Amp tab is the note's envelope: Env 1 opens no Amp after it and Env 2 sweeps no filter
/// before it, until To Amp and To Filter are switched back on; on the Filter tab it takes Env 2's sweep alone, and Env
/// 1 still opens the Amp after it.
#[test]
fn a_low_pass_gate_unhooks_the_envelopes_it_stands_for() {
    use llamatron_synthesis::synth::{amp, filters, low_pass_gate};
    let ladder = filters::ladder::LADDER.name;
    let clean = amp::clean::CLEAN.name;
    let in_amp = low_pass_gate::IN_AMP.name;
    let in_filter = low_pass_gate::IN_FILTER.name;
    let unhooked = routed(ladder, in_amp, &[]);
    assert!(!envelope_heard(&unhooked, spec::ENV1), "Env 1 opens no Amp after the LPG");
    assert!(!envelope_heard(&unhooked, spec::ENV2), "Env 2 sweeps no Ladder before it");
    let switched_back =
        [(spec::DISCONNECT_AMP, switched_off()), (spec::DISCONNECT_FILTER, switched_off())];
    let rewired = routed(ladder, in_amp, &switched_back);
    assert!(envelope_heard(&rewired, spec::ENV1), "To Amp on: Env 1 rides the Amp after the LPG");
    assert!(envelope_heard(&rewired, spec::ENV2), "To Filter on: Env 2 sweeps the Ladder");
    let gate_filter = routed(in_filter, clean, &[]);
    assert!(envelope_heard(&gate_filter, spec::ENV1), "Env 1 still opens the Amp");
    assert!(!envelope_heard(&gate_filter, spec::ENV2), "Env 2 sweeps no LPG");
}
