// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Playback's constants: the environment variables it reads, the names of the files it makes, the folder FluidSynth's
//! library is looked for in, the sound outputs' port names, and a sound's names as the backend reads them.

pub mod environment;
pub mod files;
pub(crate) mod playback;
pub mod ports;
pub mod spec;
