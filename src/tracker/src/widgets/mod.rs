// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The standard widgets every page and dialog is built from, and the low layer under them: the geometry of the
//! screen in cells, and the one viewport every scrolled thing follows its cursor by.

pub mod boxes;
pub mod frame;
pub mod geometry;
pub mod viewport;
