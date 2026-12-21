// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What every filter type holds, read once for them all as the compile reads it: its Cutoff, Resonance, Env amount, Key
//! track and Drive, each type's object holding them by their shared keys, its Resonance and Drive as the type starts them.

use llamatron_core::units::share;

use super::{FilterObject, CUTOFF, ENV_AMOUNT, KEY_TRACK};

/// A filter's shared settings as the compile reads them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CompiledCommon {
    pub(crate) cutoff: f64,
    pub(crate) resonance: f64,
    pub(crate) amount: f64,
    pub(crate) key_track: f64,
    pub(crate) drive: f64,
}

impl CompiledCommon {
    /// A filter's shared settings, the cutoff in hertz and the rest as shares.
    pub(crate) fn of<O: FilterObject>(filter: &O) -> CompiledCommon {
        CompiledCommon {
            cutoff: filter.get(&CUTOFF) as f64,
            resonance: share(filter.get(&O::STARTS.resonance)),
            amount: share(filter.get(&ENV_AMOUNT)),
            key_track: share(filter.get(&KEY_TRACK)),
            drive: share(filter.get(&O::STARTS.drive)),
        }
    }
}
