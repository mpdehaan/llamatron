// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a test reads and clicks in the window of the set's patterns, each thing by the words a person reads on it.

use llamatron_strings::labels::PageName;

use crate::description::list::UiListRow;
use crate::description::patterns::{UiPatternTile, UiPatternsPart};
use crate::description::subwindow::UiSubwindowDescription;
use crate::testing::{expect_shown, subwindow_list, UiDescriptionReader};
use crate::window::input::UiClickCount;
use crate::window::targets::UiTargetId;

/// The part of a tile that is clicked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiTilePart {
    Picture,
    Name,
    PlayButton,
}

fn patterns_part(open: &UiSubwindowDescription) -> Option<&UiPatternsPart> {
    match open {
        UiSubwindowDescription::Open { patterns, .. } => patterns.as_deref(),
        _ => None,
    }
}

/// The target of a pattern's tile in the window open.
pub fn tile_target(open: &UiSubwindowDescription, name: &str) -> Option<UiTargetId> {
    let tiles = &patterns_part(open)?.tiles;
    tiles.iter().find(|tile| tile.name == name).map(|tile| tile.target)
}

impl UiDescriptionReader {
    /// Open the window by its button.
    #[track_caller]
    pub fn open_patterns(&mut self) {
        self.click_mode(PageName::PATTERNS);
    }

    /// Open a pattern's page by a double click on its tile, the window of the patterns opened first.
    #[track_caller]
    pub fn open_pattern(&mut self, name: &str) {
        self.open_patterns();
        self.take_tile(name);
    }

    /// Open a pattern or choose it, as the window is open to do, by a double click on its tile.
    #[track_caller]
    pub fn take_tile(&mut self, name: &str) {
        self.click_tile(name, UiTilePart::Picture, UiClickCount::Double);
    }

    fn patterns_part(&self) -> Option<&UiPatternsPart> {
        self.subwindow().and_then(patterns_part)
    }

    /// The name on each tile, in order.
    pub fn tiles(&self) -> Vec<String> {
        let tiles = self.patterns_part().map(|part| part.tiles.as_slice()).unwrap_or_default();
        tiles.iter().map(|tile| tile.name.clone()).collect()
    }

    #[track_caller]
    fn tile(&self, name: &str) -> &UiPatternTile {
        let mut tiles = self.patterns_part().into_iter().flat_map(|part| &part.tiles);
        let tile = tiles.find(|tile| tile.name == name);
        expect_shown(tile, "tile of a pattern", name, || self.tiles())
    }

    #[track_caller]
    pub fn click_tile(&mut self, name: &str, part: UiTilePart, clicks: UiClickCount) {
        let tile = self.tile(name);
        let target = match part {
            UiTilePart::Picture => tile.target,
            UiTilePart::Name => tile.rename,
            UiTilePart::PlayButton => tile.play,
        };
        self.click_target(target, clicks);
    }

    /// The name on the tile the window's cursor is on.
    pub fn tile_under_cursor(&self) -> Option<&str> {
        let part = self.patterns_part()?;
        let tile = part.tiles.iter().find(|tile| Some(tile.target) == part.cursor)?;
        Some(&tile.name)
    }

    /// The words of what the window's cursor is on, a row of its list left out.
    pub(super) fn words_under_patterns_cursor(&self) -> Option<&str> {
        let part = self.patterns_part()?;
        if part.has_search_keys {
            return Some(&part.search_placeholder);
        }
        let views = part.views.iter().map(|view| (view.target, view.label.as_str()));
        let titled = part.add_group.iter().chain(&part.no_pattern).chain(&part.new_pattern);
        let titled = titled.map(|button| (button.target, button.title.as_str()));
        let mut others = views.chain(titled);
        let other = others.find(|(target, _)| Some(*target) == part.cursor);
        other.map(|(_, title)| title).or_else(|| self.tile_under_cursor())
    }

    /// The name on the tile whose pattern plays.
    pub fn playing_tile(&self) -> Option<&str> {
        let tiles = &self.patterns_part()?.tiles;
        tiles.iter().find(|tile| tile.light.is_some()).map(|tile| tile.name.as_str())
    }

    /// What the window says of where the pattern under its cursor is used.
    pub fn pattern_uses(&self) -> Option<&str> {
        self.patterns_part().map(|part| part.uses.as_str())
    }

    /// Click the tile that chooses no pattern or the one that adds a pattern, by its words.
    #[track_caller]
    pub fn click_titled_tile(&mut self, title: &str, clicks: UiClickCount) {
        let titled = |part: &UiPatternsPart| [part.no_pattern.clone(), part.new_pattern.clone()];
        let tiles = self.patterns_part().map(titled).unwrap_or_default();
        let tile = tiles.iter().flatten().find(|tile| tile.title == title);
        let target = expect_shown(tile, "tile of no pattern's own", title, Vec::new).target;
        self.click_target(target, clicks);
    }

    /// Click a row of the window's list, by its words.
    #[track_caller]
    pub fn click_pattern_row(&mut self, title: &str, clicks: UiClickCount) {
        let target = self.pattern_row_target(title);
        self.click_target(target, clicks);
    }

    #[track_caller]
    fn pattern_row_target(&self, title: &str) -> UiTargetId {
        let list = self.subwindow().and_then(subwindow_list);
        let row = list.and_then(|list| list.rows.iter().find(|row| row.name() == title));
        expect_shown(row, "row of the window's list", title, || self.subwindow_rows()).target
    }

    /// The words of each row of the window's list, and its count.
    pub fn pattern_row_counts(&self) -> Vec<(String, String)> {
        let rows = self.subwindow().and_then(subwindow_list).map(|list| list.rows.as_slice());
        let counted = |row: &UiListRow| {
            (row.name().to_string(), row.cells.last().cloned().unwrap_or_default())
        };
        rows.unwrap_or_default().iter().map(counted).collect()
    }

    /// Click the row under the window's list that adds a group.
    #[track_caller]
    pub fn click_add_group(&mut self) {
        let add_group = self.patterns_part().and_then(|part| part.add_group.as_ref());
        let add_group = expect_shown(add_group, "row that adds a group", "", Vec::new);
        self.click_target(add_group.target, UiClickCount::Single);
    }

    /// Click the button of one of the views of the window's list, by its title.
    #[track_caller]
    pub fn click_patterns_view(&mut self, title: &str) {
        let mut views = self.patterns_part().into_iter().flat_map(|part| &part.views);
        let view = views.find(|view| view.label == title);
        let target = expect_shown(view, "view of the window's list", title, Vec::new).target;
        self.click_target(target, UiClickCount::Single);
    }

    /// Drag a pattern's tile onto a row of the window's list and let go there.
    #[track_caller]
    pub fn drag_tile_onto(&mut self, name: &str, title: &str) {
        let (from, onto) = (self.tile(name).target, self.pattern_row_target(title));
        self.carry_over(from, onto);
        self.let_go();
    }
}
