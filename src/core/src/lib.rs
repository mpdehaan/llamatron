// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What several layers of llamatron must share and no layer below them can hold, kept small: the data of a set's file,
//! which the model reads and writes and each part of a sound reads and writes itself from, and how an object describes
//! what can be edited of it, which the model's objects give and the tracker draws.

pub mod data;
pub mod editing;
pub mod units;
