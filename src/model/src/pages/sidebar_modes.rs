// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's modes, each declared once for every front end, in the order of their icons: its icon, the list it
//! shows and the group of the pages its rows open; its title is the text of the command that shows it.

use llamatron_core::editing::icon::Icon;

use crate::addresses::scope::ReadScope;
use crate::commands::action::{CommandAction, Move};
use crate::commands::command::Command;
use crate::objects::naming::name_order;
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

/// What a mode is: its icon, the list it shows, and the group of the pages its rows open; the command that shows it,
/// whose text is its title, names it in the commands' table.
struct ModeDeclaration {
    icon: Icon,
    list: &'static ItemList,
    group: PageGroup,
}

static PATTERNS_MODE: ModeDeclaration =
    ModeDeclaration { icon: Icon::Table, list: &lists::PATTERNS, group: PageGroup::Patterns };
static SCALES_MODE: ModeDeclaration =
    ModeDeclaration { icon: Icon::Stairs, list: &lists::SCALES, group: PageGroup::Scales };
static MIXERS_MODE: ModeDeclaration =
    ModeDeclaration { icon: Icon::Sliders, list: &lists::MIXERS, group: PageGroup::Mixers };
static DRAWS_MODE: ModeDeclaration =
    ModeDeclaration { icon: Icon::Dice, list: &lists::DRAWS, group: PageGroup::Draws };
static GENERATORS_MODE: ModeDeclaration = ModeDeclaration {
    icon: Icon::Computer,
    list: &lists::GENERATORS,
    group: PageGroup::Generators,
};
static GROOVES_MODE: ModeDeclaration =
    ModeDeclaration { icon: Icon::Drum, list: &lists::GROOVES, group: PageGroup::Grooves };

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

/// A group of a mode's rows: its title where the mode has groups, its rows, and the groups its rows stand under, each
/// under its heading, where it shows them so.
pub struct ModeRows {
    pub title: Option<String>,
    pub rows: Vec<ListedRow>,
    pub headings: Vec<ListGroup>,
}

/// The groups the rows of every item stand under, each under its heading (LCD.8): the set's named groups in order, then
/// the group of the items in none where it holds any; none where another group is shown or the set has no named group.
fn headed_groups(groups: &[ListGroup], shown: &ListGroup) -> Vec<ListGroup> {
    if shown.kind != ListGroupKind::Every {
        return Vec::new();
    }
    let parts = groups.iter().filter(|group| group.kind != ListGroupKind::Every);
    let (ungrouped, named): (Vec<&ListGroup>, Vec<&ListGroup>) =
        parts.partition(|group| group.kind == ListGroupKind::Ungrouped);
    if named.is_empty() {
        return Vec::new();
    }
    let held = ungrouped.into_iter().filter(|group| !group.names.is_empty());
    named.into_iter().chain(held).cloned().collect()
}

/// The group at a place among groups, taken round; none where there are none.
pub fn group_at(groups: &[ListGroup], place: usize) -> Option<&ListGroup> {
    groups.get(place % groups.len().max(1))
}

impl SidebarMode {
    /// The groups of the mode's rows in the set, in order, as its list declares them; none in a mode of one group.
    pub fn groups(self, scope: ReadScope<'_>) -> Vec<ListGroup> {
        match self.list().rows {
            ListRows::Grouped { groups, .. } => groups(scope),
            ListRows::Every(_) => Vec::new(),
        }
    }

    /// The group of the mode's rows its list shows, its place among the mode's groups taken round, else the one group
    /// of every row; only that group's rows are built. The rows of a list a person adds to stand in the order of the
    /// names it shows, whatever their letters' case, the file's order left as it is.
    pub fn rows_of_group(self, scope: ReadScope<'_>, place: usize) -> ModeRows {
        let list = self.list();
        let mut group = match list.rows {
            ListRows::Every(rows) => {
                ModeRows { title: None, rows: rows(scope), headings: Vec::new() }
            }
            ListRows::Grouped { groups, rows } => {
                let groups = groups(scope);
                let shown = group_at(&groups, place);
                ModeRows {
                    title: shown.map(|shown| shown.title.clone()),
                    rows: shown.map_or_else(Vec::new, |shown| rows(scope, &shown.names)),
                    headings: shown.map_or_else(Vec::new, |shown| headed_groups(&groups, shown)),
                }
            }
        };
        if list.is_added_to {
            group.rows.sort_by_key(|row| name_order((list.label)(&row.name)));
        }
        group
    }
}
