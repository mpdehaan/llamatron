// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's modes, each declared once for every front end: its title and the list it shows.

use llamatron_strings::text::labels::PageName;

use crate::pages::lists::{self, ItemList};

/// A mode of the sidebar: its title, and the list it shows.
pub struct SidebarMode {
    pub title: &'static str,
    pub list: &'static ItemList,
}

pub static PATTERNS_MODE: SidebarMode =
    SidebarMode { title: PageName::PATTERNS, list: &lists::PATTERNS };
pub static SCALES_MODE: SidebarMode = SidebarMode { title: PageName::SCALES, list: &lists::SCALES };
pub static MIXERS_MODE: SidebarMode = SidebarMode { title: PageName::MIXERS, list: &lists::MIXERS };
pub static DRAWS_MODE: SidebarMode = SidebarMode { title: PageName::DRAWS, list: &lists::DRAWS };
pub static GENERATORS_MODE: SidebarMode =
    SidebarMode { title: PageName::GENERATORS, list: &lists::GENERATORS };
pub static GROOVES_MODE: SidebarMode =
    SidebarMode { title: PageName::GROOVES, list: &lists::GROOVES };
