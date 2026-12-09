// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reading and writing a set file: its data as PyYAML loads it, and what each setting refuses.

pub mod constants;
pub mod corrections;
pub mod data;
pub mod layout;
pub mod migrations;
pub(crate) mod unknown_kinds;
pub mod writing;
