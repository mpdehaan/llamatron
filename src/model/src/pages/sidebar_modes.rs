// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's modes, each declared once for every front end: its title, the list it shows and the group of the pages
//! its rows open.

use llamatron_strings::text::labels::PageName;

use crate::pages::lists::{self, ItemList};
use crate::pages::page::PageGroup;

/// A mode of the sidebar: its title, the list it shows, and the group of the pages its rows open.
pub struct SidebarMode {
    pub title: &'static str,
    pub list: &'static ItemList,
    pub group: PageGroup,
}

pub static PATTERNS_MODE: SidebarMode =
    SidebarMode { title: PageName::PATTERNS, list: &lists::PATTERNS, group: PageGroup::Patterns };
pub static SCALES_MODE: SidebarMode =
    SidebarMode { title: PageName::SCALES, list: &lists::SCALES, group: PageGroup::Scales };
pub static MIXERS_MODE: SidebarMode =
    SidebarMode { title: PageName::MIXERS, list: &lists::MIXERS, group: PageGroup::Mixers };
pub static DRAWS_MODE: SidebarMode =
    SidebarMode { title: PageName::DRAWS, list: &lists::DRAWS, group: PageGroup::Draws };
pub static GENERATORS_MODE: SidebarMode = SidebarMode {
    title: PageName::GENERATORS,
    list: &lists::GENERATORS,
    group: PageGroup::Generators,
};
pub static GROOVES_MODE: SidebarMode =
    SidebarMode { title: PageName::GROOVES, list: &lists::GROOVES, group: PageGroup::Grooves };
