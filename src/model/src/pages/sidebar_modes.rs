// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's modes, each declared once for every front end: its title, the list it shows and the group of the pages
//! its rows open.

use llamatron_strings::text::labels::PageName;

use crate::pages::lists::{self, ItemList};
use crate::pages::page::PageGroup;

/// A mode of the sidebar, by which every front end names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SidebarMode {
    Patterns,
    Scales,
    Mixers,
    Draws,
    Generators,
    Grooves,
}

/// What a mode is: its title, the list it shows, and the group of the pages its rows open.
struct ModeDeclaration {
    title: &'static str,
    list: &'static ItemList,
    group: PageGroup,
}

static PATTERNS_MODE: ModeDeclaration = ModeDeclaration {
    title: PageName::PATTERNS,
    list: &lists::PATTERNS,
    group: PageGroup::Patterns,
};
static SCALES_MODE: ModeDeclaration =
    ModeDeclaration { title: PageName::SCALES, list: &lists::SCALES, group: PageGroup::Scales };
static MIXERS_MODE: ModeDeclaration =
    ModeDeclaration { title: PageName::MIXERS, list: &lists::MIXERS, group: PageGroup::Mixers };
static DRAWS_MODE: ModeDeclaration =
    ModeDeclaration { title: PageName::DRAWS, list: &lists::DRAWS, group: PageGroup::Draws };
static GENERATORS_MODE: ModeDeclaration = ModeDeclaration {
    title: PageName::GENERATORS,
    list: &lists::GENERATORS,
    group: PageGroup::Generators,
};
static GROOVES_MODE: ModeDeclaration =
    ModeDeclaration { title: PageName::GROOVES, list: &lists::GROOVES, group: PageGroup::Grooves };

impl SidebarMode {
    /// What the mode is declared to be.
    fn declaration(self) -> &'static ModeDeclaration {
        match self {
            SidebarMode::Patterns => &PATTERNS_MODE,
            SidebarMode::Scales => &SCALES_MODE,
            SidebarMode::Mixers => &MIXERS_MODE,
            SidebarMode::Draws => &DRAWS_MODE,
            SidebarMode::Generators => &GENERATORS_MODE,
            SidebarMode::Grooves => &GROOVES_MODE,
        }
    }

    /// The mode's title.
    pub fn title(self) -> &'static str {
        self.declaration().title
    }

    /// The list the mode shows.
    pub fn list(self) -> &'static ItemList {
        self.declaration().list
    }

    /// The group of the pages the mode's rows open.
    pub fn group(self) -> PageGroup {
        self.declaration().group
    }
}
