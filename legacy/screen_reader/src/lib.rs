// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reads a drawn screen and moves its cursor by what is drawn, as a person does. The tracker's tests, the tests of
//! llamatron as a whole and the screenshot tool all read the screen through this one reader.

pub mod interface;
pub mod reader;
