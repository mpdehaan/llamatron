// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The parts a voice is made of, by kind, each kind's types in a folder of its own, and what several kinds share: the
//! speeds an LFO's rate sweeps, which Asheville's oscillators run at too (`speeds`), the photoresistor cell of the
//! vactrol envelope (`photocell`), what a note carries to a voice beside its pitch and velocity (`note_details`), how
//! what a struck note changes moves from where the last note left it (`struck`), what a whole sound shares (`sound`),
//! and a synth's named sounds (`presets`).

pub mod amp;
pub(crate) mod circuit;
pub mod constants;
pub mod envelopes;
pub mod filters;
pub mod matrix;
pub mod modulators;
pub mod note_details;
pub mod oscillators;
pub(crate) mod photocell;
pub mod presets;
pub mod sound;
pub mod speeds;
pub mod struck;
#[cfg(test)]
pub(crate) mod testing;
pub mod text;
