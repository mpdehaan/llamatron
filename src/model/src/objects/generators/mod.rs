// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Each generator kind's settings, as getters and setters on a generator's settings: the one checked form the
//! Generators page, the song wizard, the set file and the engine all use. Each kind is a file of its own.

pub mod accompaniment;
pub mod arp;
pub mod chords;
pub mod drift;
pub mod field;
pub mod hocket;
pub mod musician;
pub mod phrasing;
pub mod shapes;
pub mod timing;
