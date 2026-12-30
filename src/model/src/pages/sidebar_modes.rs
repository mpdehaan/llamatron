// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's modes, each declared once for every front end, in the order of their buttons: the command that shows it,
//! whose text is its title, the kind of thing it lists, the list it shows and its picture.

use llamatron_core::editing::icon::Icon;

use crate::addresses::scope::ReadScope;
use crate::commands::command::Command;
use crate::pages::artwork::Artwork;
use crate::pages::lists::{self, ItemList, ListGroup, ListGroupKind, ListRows, ListedRow};
use crate::pages::page_kind::{self, PageKind};

/// A mode of the sidebar, by which every front end names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SidebarMode {
    Patterns,
    Scales,
    Mixers,
    Draws,
    Grooves,
}

/// What a mode is: the command that shows it, whose text is its title; the kind of thing it lists, whose icon is its
/// own; the list it shows; and the picture printed behind the list.
struct ModeDeclaration {
    command: Command,
    kind: &'static PageKind,
    list: &'static ItemList,
    artwork: Artwork,
}

static PATTERNS_MODE: ModeDeclaration = ModeDeclaration {
    command: Command::PatternsMode,
    kind: &page_kind::PATTERN,
    list: &lists::PATTERNS,
    artwork: Artwork::SquareOfRectangles,
};
static SCALES_MODE: ModeDeclaration = ModeDeclaration {
    command: Command::ScalesMode,
    kind: &page_kind::SCALE,
    list: &lists::SCALES,
    artwork: Artwork::Fishbowl,
};
static MIXERS_MODE: ModeDeclaration = ModeDeclaration {
    command: Command::MixersMode,
    kind: &page_kind::MIXER,
    list: &lists::MIXERS,
    artwork: Artwork::Cabinet,
};
static DRAWS_MODE: ModeDeclaration = ModeDeclaration {
    command: Command::DrawsMode,
    kind: &page_kind::DRAW,
    list: &lists::DRAWS,
    artwork: Artwork::Spade,
};
static GROOVES_MODE: ModeDeclaration = ModeDeclaration {
    command: Command::GroovesMode,
    kind: &page_kind::GROOVE,
    list: &lists::GROOVES,
    artwork: Artwork::Record,
};

impl SidebarMode {
    /// Every mode, in the order of their icons, the patterns, the most used, first (the user, 2026-12-14).
    pub const ALL: [SidebarMode; 5] = [
        SidebarMode::Patterns,
        SidebarMode::Scales,
        SidebarMode::Mixers,
        SidebarMode::Draws,
        SidebarMode::Grooves,
    ];

    /// The commands that show the modes, in the modes' order.
    pub(crate) const COMMANDS: [Command; SidebarMode::ALL.len()] = SidebarMode::commands();

    /// The command of each mode, in the modes' order.
    const fn commands() -> [Command; SidebarMode::ALL.len()] {
        let mut commands = [SidebarMode::ALL[0].command(); SidebarMode::ALL.len()];
        let mut at = 0;
        while at < commands.len() {
            commands[at] = SidebarMode::ALL[at].command();
            at += 1;
        }
        commands
    }

    /// The mode's icon.
    pub const fn icon(self) -> Icon {
        self.declaration().kind.icon
    }

    /// The picture printed behind the mode's list.
    pub fn artwork(self) -> Artwork {
        self.declaration().artwork
    }

    /// What the mode is declared to be.
    const fn declaration(self) -> &'static ModeDeclaration {
        match self {
            SidebarMode::Patterns => &PATTERNS_MODE,
            SidebarMode::Scales => &SCALES_MODE,
            SidebarMode::Mixers => &MIXERS_MODE,
            SidebarMode::Draws => &DRAWS_MODE,
            SidebarMode::Grooves => &GROOVES_MODE,
        }
    }

    /// The command that shows the mode.
    pub const fn command(self) -> Command {
        self.declaration().command
    }

    /// The mode's title: its command's text.
    pub fn title(self) -> &'static str {
        let definition = self.command().definition();
        definition.map_or("", |definition| definition.text)
    }

    /// The list the mode shows.
    pub fn list(self) -> &'static ItemList {
        self.declaration().list
    }
}

/// A mode's rows, and the groups they stand under, each under its heading, where it shows them so.
pub struct ModeRows {
    pub rows: Vec<ListedRow>,
    pub headings: Vec<ListGroup>,
}

impl ModeRows {
    pub fn row(&self, name: &str) -> Option<&ListedRow> {
        self.rows.iter().find(|row| row.name == name)
    }

    /// The row at the top of the list, under the first heading that has one where the rows are under headings.
    pub fn first(&self) -> Option<&ListedRow> {
        let first_under =
            |group: &ListGroup| self.rows.iter().find(|row| group.names.contains(&row.name));
        self.headings.iter().find_map(first_under).or_else(|| self.rows.first())
    }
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
