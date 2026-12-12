// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What every filter type holds, read once for them all as the compile reads it: its Cutoff, Resonance, Env amount, Key
//! track and Drive, each type's object holding them by their shared keys.

use llamatron_core::editing::described::HasSettings;
use llamatron_core::units::share;

use super::{CUTOFF, DRIVE, ENV_AMOUNT, KEY_TRACK, RESONANCE};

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
    pub(crate) fn of<O: HasSettings>(filter: &O) -> CompiledCommon {
        CompiledCommon {
            cutoff: filter.get(&CUTOFF) as f64,
            resonance: share(filter.get(&RESONANCE)),
            amount: share(filter.get(&ENV_AMOUNT)),
            key_track: share(filter.get(&KEY_TRACK)),
            drive: share(filter.get(&DRIVE)),
        }
    }
}
