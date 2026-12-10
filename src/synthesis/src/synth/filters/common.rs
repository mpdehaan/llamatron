// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What every filter type holds, read once for them all as the compile reads it: its Cutoff, Resonance, Env amount, Key
//! track and Drive, each type's object holding them by their shared keys.

use llamatron_core::editing::described::Described;

use super::{CUTOFF, DRIVE, ENV_AMOUNT, KEY_TRACK, RESONANCE};
use crate::dsp::PERCENT;

/// A filter's shared settings as the compile reads them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CompiledCommon {
    pub cutoff: f64,
    pub resonance: f64,
    pub amount: f64,
    pub key_track: f64,
    pub drive: f64,
}

impl CompiledCommon {
    /// A filter's shared settings, the cutoff in hertz and the rest as shares.
    pub fn of<O: Described>(filter: &O) -> CompiledCommon {
        CompiledCommon {
            cutoff: filter.get(&CUTOFF) as f64,
            resonance: share(filter.get(&RESONANCE)),
            amount: share(filter.get(&ENV_AMOUNT)),
            key_track: share(filter.get(&KEY_TRACK)),
            drive: share(filter.get(&DRIVE)),
        }
    }
}

/// A percentage as a share, from 0 to 1.
pub fn share(percent: i64) -> f64 {
    percent as f64 / PERCENT
}
