// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


use llamatron_names::generator_names;

pub const MSG_LABEL: &str = "Hocket";
pub const MSG_KIND_WORD: &str = generator_names::HOCKET;
pub const MSG_CAPTION_WORD: &str = generator_names::HOCKET;
pub const MSG_CHANGED_WORD: &str = "Hocket";
pub const HELP_PAGE: &str = "\nSource track: the track of the current song whose notes the hocketing tracks take turns at. Renaming that track renames\nit here too. A track the song lacks hands out nothing.\nRestart: every clip starts the turns again with the first track at each clip the source plays; on new scene and whole\nsong carry them on.\nEach track still plays its own pattern's notes besides those it is handed.\n";
