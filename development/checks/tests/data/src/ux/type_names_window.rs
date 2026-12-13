// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The type-names check's sample of a window file, under a `src/ux/` folder: each type and alias without the prefix
//! `Ui` carries the mark `flagged`.

/// A window type with the prefix, which may share the rest of its name with another crate's type.
pub struct UiAlone;

/// A window type without the prefix.
pub struct Plain; // flagged

/// An alias without the prefix, which the window's rule counts.
type Bare = UiAlone; // flagged

/// An alias with the prefix.
type UiCovered = UiAlone;
