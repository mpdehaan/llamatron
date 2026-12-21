// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's modes, each declared once for every front end, in the order of their icons: its icon, the list it
//! shows, the group of the pages its rows open and its picture; its title is the text of the command that shows it.

use llamatron_core::editing::icon::Icon;

use crate::addresses::scope::ReadScope;
use crate::commands::action::{CommandAction, Move};
use crate::commands::command::Command;
use crate::pages::artwork::Artwork;
use crate::pages::lists::{self, ItemList, ListGroup, ListGroupKind, ListRows, ListedRow};
use crate::pages::page::PageGroup;

/// A mode of the sidebar, by which every front end names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "typescript", derive(serde::Serialize, serde::Deserialize, ts_rs::TS))]
pub enum SidebarMode {
    Patterns,
    Scales,
    Mixers,
    Draws,
    Generators,
    Grooves,
}

/// What a mode is: its icon, the list it shows, the group of the pages its rows open, and the picture printed under
/// the sidebar's glass while it is shown; the command that shows it, whose text is its title, names it in the
/// commands' table.
struct ModeDeclaration {
    icon: Icon,
    list: &'static ItemList,
    group: PageGroup,
    artwork: Artwork,
}

static PATTERNS_MODE: ModeDeclaration = ModeDeclaration {
    icon: Icon::Table,
    list: &lists::PATTERNS,
    group: PageGroup::Patterns,
    artwork: Artwork::SquareOfRectangles,
};
static SCALES_MODE: ModeDeclaration = ModeDeclaration {
    icon: Icon::Stairs,
    list: &lists::SCALES,
    group: PageGroup::Scales,
    artwork: Artwork::Fishbowl,
};
static MIXERS_MODE: ModeDeclaration = ModeDeclaration {
    icon: Icon::Sliders,
    list: &lists::MIXERS,
    group: PageGroup::Mixers,
    artwork: Artwork::Cabinet,
};
static DRAWS_MODE: ModeDeclaration = ModeDeclaration {
    icon: Icon::Dice,
    list: &lists::DRAWS,
    group: PageGroup::Draws,
    artwork: Artwork::Spade,
};
static GENERATORS_MODE: ModeDeclaration = ModeDeclaration {
    icon: Icon::Computer,
    list: &lists::GENERATORS,
    group: PageGroup::Generators,
    artwork: Artwork::Sierpinski,
};
static GROOVES_MODE: ModeDeclaration = ModeDeclaration {
    icon: Icon::Drum,
    list: &lists::GROOVES,
    group: PageGroup::Grooves,
    artwork: Artwork::Record,
};

impl SidebarMode {
    /// Every mode, in the order of their icons, the patterns, the most used, first (the user, 2026-12-14).
    pub const ALL: [SidebarMode; 6] = [
        SidebarMode::Patterns,
        SidebarMode::Scales,
        SidebarMode::Mixers,
        SidebarMode::Draws,
        SidebarMode::Generators,
        SidebarMode::Grooves,
    ];

    /// The mode's icon.
    pub fn icon(self) -> Icon {
        self.declaration().icon
    }

    /// The picture printed under the sidebar's glass while the mode is shown.
    pub fn artwork(self) -> Artwork {
        self.declaration().artwork
    }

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

    /// The command that shows the mode, as the commands' table names it.
    pub fn command(self) -> Option<Command> {
        let shows = |command: &Command| matches!(command.action(), Some(CommandAction::Navigate(Move::Mode(mode))) if *mode == self);
        Command::in_key_order().find(shows)
    }

    /// The mode's title: its command's text.
    pub fn title(self) -> &'static str {
        let definition = self.command().and_then(Command::definition);
        definition.map_or("", |definition| definition.text)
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

/// A mode's rows, and the groups they stand under, each under its heading, where it shows them so.
pub struct ModeRows {
    pub rows: Vec<ListedRow>,
    pub headings: Vec<ListGroup>,
}

/// The groups the rows stand under, each under its heading (LCD.8): the set's named groups in order, then the group of
/// the items in none where it holds any; none where the set has no named group.
fn headed_groups(groups: Vec<ListGroup>) -> Vec<ListGroup> {
    let (ungrouped, named): (Vec<ListGroup>, Vec<ListGroup>) =
        groups.into_iter().partition(|group| group.kind == ListGroupKind::Ungrouped);
    if named.is_empty() {
        return Vec::new();
    }
    let held = ungrouped.into_iter().filter(|group| !group.names.is_empty());
    named.into_iter().chain(held).collect()
}

impl SidebarMode {
    /// The mode's rows, under their groups' headings where its list has groups. The rows of a list a person adds to
    /// stand in the places the list gives them, a row it puts first ahead of the rest in the order of the names it
    /// shows, whatever their letters' case, the file's order left as it is.
    pub fn rows(self, scope: ReadScope<'_>) -> ModeRows {
        let list = self.list();
        let mut shown = match list.rows {
            ListRows::Every(rows) => ModeRows { rows: rows(scope), headings: Vec::new() },
            ListRows::Grouped { groups, rows } => {
                let groups = groups(scope);
                let names: Vec<String> =
                    groups.iter().flat_map(|group| group.names.clone()).collect();
                ModeRows { rows: rows(scope, &names), headings: headed_groups(groups) }
            }
        };
        if list.is_added_to {
            shown.rows.sort_by_key(|row| (list.place)(&row.name));
        }
        shown
    }
}
