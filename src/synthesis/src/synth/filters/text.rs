// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The texts several filters share: each setting's name, beside the Filter's own label; each type's own are in its
//! folder.

pub const MSG_CUTOFF: &str = "Cutoff";
pub(crate) const MSG_ENV_AMOUNT: &str = "Env amount";
/// The names of the outputs more than one type's Mode offers.
pub(crate) const MSG_LOW_PASS: &str = "Low-pass";
pub(crate) const MSG_BAND_PASS: &str = "Band-pass";
/// The filters' pictures: the heading of the wave through the filter, the names of the two responses, with Env 2 at
/// nothing and at its highest, and why the empty slot has no picture.
pub(crate) const MSG_SAW_PICTURE: &str = "Saw through filter";
pub(crate) const MSG_AT_REST: &str = "Env 2 at nothing";
pub(crate) const MSG_SWEPT: &str = "Env 2 at its highest";
pub(crate) const MSG_NO_FILTER_DRAWN: &str = "With no filter the sound passes as it is.";
/// What every filter offers the Mod Matrix, as its pickers name it.
pub(crate) const MSG_CUTOFF_OFFER: &str = "Filter / Cutoff";
pub(crate) const MSG_RESONANCE_OFFER: &str = "Filter / Resonance";
