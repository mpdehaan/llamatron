// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron's exact arithmetic and random sources, the bottom layer every other crate stands on: rationals for lengths
//! and times, mixed numbers, and the random numbers the generators draw.
// Every item another module uses says what its name and signature cannot (.claude/rules/RUST.md).
#![warn(missing_docs)]

pub mod mersenne_twister;
pub mod number;
pub mod rational;
pub mod sha512;

pub use mersenne_twister::{MersenneTwister, Seed};
pub use number::Number;
pub use rational::Rational;
