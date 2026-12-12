// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A set file read into its data (`llamatron_core::data::Data`) and written back out, as YAML or JSON.
//!
//! The file is read by yaml-rust2 for its structure, and each plain scalar's kind is decided by PyYAML's own rules, YAML
//! 1.1's, so that llamatron reads every set as llamatron reads it: `on`, `yes` and `True` are true, `010` is eight, `1:30`
//! is ninety, `1.5` and `1.0e+3` are floats, `1e3` and `1/4` are text, and `~`, `null` or nothing is nothing.

pub mod json;
pub mod loading;
pub(crate) mod written;

/// Why a file is not YAML, with where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct YamlError(pub String);
