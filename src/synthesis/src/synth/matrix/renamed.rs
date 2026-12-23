// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The words older set files hold for what a Mod Matrix route moves, each with the word stored for it now, so that such
//! a route goes on and is saved with the new word.

use llamatron_core::data::Data;
use llamatron_strings::utils::pairs::lookup;

use crate::constants::spec;
use crate::synth::oscillators::drone::constants as drone;
use crate::synth::oscillators::growl::constants as growl;
use crate::synth::oscillators::organ::constants::{DRAWBARS, MOVED_DRAWBARS};

/// Each word stored before, the one its synth's setting is stored under, and the word stored now.
pub(crate) const RENAMED: [(&str, &str); 41] = [
    (drone::SHAPE1, spec::OSC1_SHAPE),
    (drone::SHAPE2, spec::OSC2_SHAPE),
    (drone::DETUNE, spec::OSC2_DETUNE),
    (drone::BALANCE, spec::BALANCE),
    (drone::TANGLE, spec::TANGLE),
    (drone::LEAN, spec::LEAN),
    (drone::RASP, spec::OSC_RASP),
    (drone::SPREAD, spec::SPREAD),
    (drone::PULL, spec::PULL),
    (drone::DIRT, spec::DIRT),
    (drone::FREQ, spec::FREQ),
    (drone::RESO, spec::RESO),
    (drone::HOWL, spec::HOWL),
    (drone::SPACING, spec::SPACING),
    (drone::ENV_AMOUNT, spec::ENV_AMOUNT),
    (drone::ENV_LEAN, spec::ENV_LEAN),
    (drone::SUB, spec::SUB),
    (drone::SWEEP, spec::SWEEP),
    (drone::SWEEP_SHAPE, spec::SWEEP_SHAPE),
    (drone::EVOLVE, spec::EVOLVE),
    (drone::DRIFT, spec::DRIFT),
    (drone::PULSE_AMOUNT, spec::PULSE_AMOUNT),
    (drone::SWELL, spec::SWELL),
    (drone::BITE, spec::BITE),
    (drone::TALK, spec::TALK),
    (growl::DETUNE, spec::OSC2_DETUNE),
    (growl::FM, spec::FM),
    (growl::LEVEL1, spec::OSC1_LEVEL),
    (growl::LEVEL2, spec::OSC2_LEVEL),
    (growl::NOISE, spec::NOISE),
    (growl::UNEVEN, spec::UNEVEN),
    (growl::DRIFT, spec::DRIFT),
    (DRAWBARS[0], MOVED_DRAWBARS[0]),
    (DRAWBARS[1], MOVED_DRAWBARS[1]),
    (DRAWBARS[2], MOVED_DRAWBARS[2]),
    (DRAWBARS[3], MOVED_DRAWBARS[3]),
    (DRAWBARS[4], MOVED_DRAWBARS[4]),
    (DRAWBARS[5], MOVED_DRAWBARS[5]),
    (DRAWBARS[6], MOVED_DRAWBARS[6]),
    (DRAWBARS[7], MOVED_DRAWBARS[7]),
    (DRAWBARS[8], MOVED_DRAWBARS[8]),
];

/// A Mod Matrix's routes as a sound's data writes them, what each moves under the word stored now.
pub(crate) fn with_moves_renamed(routes: &Data) -> Data {
    let Data::List(routes) = routes else {
        return routes.clone();
    };
    Data::List(routes.iter().map(with_move_renamed).collect())
}

fn with_move_renamed(route: &Data) -> Data {
    let mut renamed = route.clone();
    let moves = route.get(spec::DESTINATION).and_then(Data::as_str);
    if let Some(word) = moves.and_then(|old| lookup(&RENAMED, &old)) {
        renamed.set(spec::DESTINATION, Data::text(word));
    }
    renamed
}
