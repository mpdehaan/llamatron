// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What every filter type holds, written once for them all: its Cutoff, Resonance, Env amount, Key track and Drive,
//! each as its object holds it. Each type writes and shows them in its own description's order.

use llamatron_core::data::Data;
use llamatron_core::editing::refusal::Refusal;

use super::{CUTOFF, DRIVE, ENV_AMOUNT, KEY_TRACK, RESONANCE};
use crate::dsp::PERCENT;
use crate::settings::Whole;

/// The settings every filter type has, seen by the filter types' own files.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FilterCommon {
    pub(super) cutoff: Whole,
    pub(super) resonance: Whole,
    pub(super) env_amount: Whole,
    pub(super) key_track: Whole,
    pub(super) drive: Whole,
}

impl FilterCommon {
    /// The settings as the filter's data holds them.
    pub fn read(data: &Data) -> FilterCommon {
        FilterCommon {
            cutoff: Whole::read(&CUTOFF, data),
            resonance: Whole::read(&RESONANCE, data),
            env_amount: Whole::read(&ENV_AMOUNT, data),
            key_track: Whole::read(&KEY_TRACK, data),
            drive: Whole::read(&DRIVE, data),
        }
    }

    /// Its cutoff, in hertz.
    pub fn cutoff(&self) -> i64 {
        self.cutoff.played()
    }

    /// Its resonance, in percent.
    pub fn resonance(&self) -> i64 {
        self.resonance.played()
    }

    /// How far Env 2 moves its cutoff, in percent either way.
    pub fn env_amount(&self) -> i64 {
        self.env_amount.played()
    }

    /// How far its cutoff follows the note, in percent.
    pub fn key_track(&self) -> i64 {
        self.key_track.played()
    }

    /// How hard it is driven, in percent.
    pub fn drive(&self) -> i64 {
        self.drive.played()
    }

    pub fn set_cutoff(&mut self, hertz: Option<i64>) -> Result<(), Refusal> {
        self.cutoff.set(hertz)
    }

    pub fn set_resonance(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.resonance.set(percent)
    }

    pub fn set_env_amount(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.env_amount.set(percent)
    }

    pub fn set_key_track(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.key_track.set(percent)
    }

    pub fn set_drive(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.drive.set(percent)
    }

    /// Its settings as the compile reads them: the cutoff in hertz, the rest as shares.
    pub fn compiled(&self) -> CompiledCommon {
        CompiledCommon {
            cutoff: self.cutoff() as f64,
            resonance: share(self.resonance()),
            amount: share(self.env_amount()),
            key_track: share(self.key_track()),
            drive: share(self.drive()),
        }
    }
}

/// A filter's shared settings as the compile reads them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CompiledCommon {
    pub cutoff: f64,
    pub resonance: f64,
    pub amount: f64,
    pub key_track: f64,
    pub drive: f64,
}

/// A percentage as a share, from 0 to 1.
pub fn share(percent: i64) -> f64 {
    percent as f64 / PERCENT
}
