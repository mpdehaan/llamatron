// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names the program makes from other names and numbers: export files, the settings a ramp or a shape keeps by its
//! part, the keys of a sound's numbered parts, and the seeds a random choice draws from. Each is a template, filled by
//! name where it is used.

pub(crate) const TAP_SETTING: &str = "tap{number}_{name}";
