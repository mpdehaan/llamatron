// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window of the set's patterns, for every front end: the list that sorts them, the text that searches them, the
//! place its cursor is on, and what a key or a click there does.

use llamatron_core::editing::text_limit::TextLimit;
use llamatron_document::history::Renames;
use llamatron_document::Document;
use llamatron_model::addresses::listed_item::{ListedItem, RENAME};
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::commands::outcome::{FocusAfter, Outcome};
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::setlist::pattern_groups::{ADD_GROUP, ADD_PATTERN, RENAME_GROUP};
use llamatron_model::objects::setlist::shown::sorted_names;
use llamatron_model::pages::lists::ListGroupKind;
use llamatron_model::pages::opened_from::OpenedFrom;
use llamatron_model::pages::pattern_lists::{PatternFilter, PatternListRow, PatternListView};
use llamatron_playback::realtime::preview::{PatternToHear, PreviewSource};

use crate::input::key::Key;
use crate::navigation::page_address::PageAddress;
use crate::open_dialog::OpenDialog;
use crate::page_opening::{PageOpener, PageOpening};
use crate::playing::Started;
use crate::prompts::Reply;
use crate::set_session::SetSession;

pub const SEARCH_LIMIT: TextLimit = TextLimit::ONE_LINE;
/// The columns of tiles until the front end has measured how many there is room for.
pub(crate) const FIRST_COLUMN_COUNT: usize = 4;

/// A place of the window its cursor can be on: the buttons that choose the list's view, the row of the list chosen, the
/// row under the list that adds a group, the box that searches, a pattern's tile, or the tile that adds a pattern.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PatternsPlace {
    Views,
    Row,
    AddGroup,
    Search,
    Pattern(String),
    NewPattern,
}

/// A place of the window under the pointer, a row and a tile by their index; `Open` and `Rename` are double clicks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatternsSpot {
    View(PatternListView),
    Row(usize),
    OpenRow(usize),
    AddGroup,
    Search,
    Pattern(usize),
    OpenPattern(usize),
    RenamePattern(usize),
    HearPattern(usize),
    NewPattern,
}

/// What a key or a click on the window asks of the session.
enum PatternsPress {
    Open(String),
    Rename(String),
    Hear,
    RenameGroup(String),
    AddGroup,
    AddPattern,
}

/// The list as the window was left: its view, and the row chosen.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct PatternList {
    view: PatternListView,
    filter: PatternFilter,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PatternsWindow {
    list: PatternList,
    search: String,
    place: PatternsPlace,
    /// The index of the tile the cursor was last on, where the cursor stays if the pattern there goes away.
    tile: usize,
    /// Whether a pattern was listened to in the window, whose closing then stops it.
    has_listened: bool,
}

/// The window as the set is now: the rows of its list, which of them is chosen, and where the cursor is.
pub struct ShownPatterns {
    pub rows: Vec<PatternListRow>,
    pub chosen: usize,
    pub place: PatternsPlace,
}

impl ShownPatterns {
    /// The patterns whose tiles the window shows.
    pub fn names(&self) -> &[String] {
        &self.rows[self.chosen].names
    }

    fn tile_of(&self, name: &str) -> Option<usize> {
        self.names().iter().position(|each| each == name)
    }

    /// The index of the tile the cursor is on, the tile that adds a pattern after the last; none on any other place.
    pub fn cursor_tile(&self) -> Option<usize> {
        match &self.place {
            PatternsPlace::Pattern(name) => self.tile_of(name),
            PatternsPlace::NewPattern => Some(self.names().len()),
            _ => None,
        }
    }
}

/// Whether the list ends in a row that adds a group.
fn has_add_group_row(view: PatternListView) -> bool {
    view == PatternListView::ByGroup
}

/// Whether the tiles end in one that adds a pattern.
fn has_new_pattern_tile(view: PatternListView) -> bool {
    view == PatternListView::ByGroup
}

impl PatternsWindow {
    /// The window as it opens: its list as it was left, where that shows the pattern of the page shown, and its cursor on
    /// that pattern, else on the first.
    pub(crate) fn new(
        list: PatternList,
        document: &Document,
        shown: Option<String>,
    ) -> PatternsWindow {
        let mut window = PatternsWindow {
            list,
            search: String::new(),
            place: PatternsPlace::NewPattern,
            tile: 0,
            has_listened: false,
        };
        match shown {
            Some(name) => window.put_on_pattern(&name, document),
            None => window.put_on_tile(&window.shown(document), 0),
        }
        window
    }

    pub fn view(&self) -> PatternListView {
        self.list.view
    }

    pub fn search(&self) -> &str {
        &self.search
    }

    pub fn has_add_group_row(&self) -> bool {
        has_add_group_row(self.list.view)
    }

    pub fn has_new_pattern_tile(&self) -> bool {
        has_new_pattern_tile(self.list.view)
    }

    /// The patterns the search finds, by name.
    fn found(&self, document: &Document) -> Vec<String> {
        let searched = self.search.to_lowercase();
        let mut names = document.setlist().names_of(SetSectionWords::PATTERNS);
        names.retain(|name| name.to_lowercase().contains(&searched));
        sorted_names(&names)
    }

    pub fn shown(&self, document: &Document) -> ShownPatterns {
        let rows = self.list.view.rows(document.scope(), &self.found(document));
        let chosen = rows.iter().position(|row| row.filter == self.list.filter);
        let mut shown =
            ShownPatterns { rows, chosen: chosen.unwrap_or_default(), place: self.place.clone() };
        let is_there = match &self.place {
            PatternsPlace::Pattern(name) => shown.tile_of(name).is_some(),
            PatternsPlace::NewPattern => self.has_new_pattern_tile(),
            PatternsPlace::AddGroup => self.has_add_group_row(),
            PatternsPlace::Views | PatternsPlace::Row | PatternsPlace::Search => true,
        };
        if !is_there {
            let last = shown.names().len().saturating_sub(1);
            shown.place = self.place_of_tile(&shown, self.tile.min(last));
        }
        shown
    }

    /// The place of the tile at an index, the tile that adds a pattern being after the last; the chosen row of the list
    /// where there is no such tile.
    fn place_of_tile(&self, shown: &ShownPatterns, index: usize) -> PatternsPlace {
        match shown.names().get(index) {
            Some(name) => PatternsPlace::Pattern(name.clone()),
            None if self.has_new_pattern_tile() => PatternsPlace::NewPattern,
            None => PatternsPlace::Row,
        }
    }

    fn put_on_tile(&mut self, shown: &ShownPatterns, index: usize) {
        self.tile = index;
        self.place = self.place_of_tile(shown, index);
    }

    /// Put the cursor on a pattern, every pattern shown where the row chosen or the search leaves it out.
    fn put_on_pattern(&mut self, name: &str, document: &Document) {
        if self.shown(document).tile_of(name).is_none() {
            self.list.filter = PatternFilter::All;
            self.search.clear();
        }
        let shown = self.shown(document);
        self.put_on_tile(&shown, shown.tile_of(name).unwrap_or_default());
    }

    fn put_on_group(&mut self, name: &str) {
        self.list.view = PatternListView::ByGroup;
        self.choose_filter(PatternFilter::Group(ListGroupKind::Named(name.to_string())));
    }

    /// Choose the row of the list with a filter, the cursor on it.
    fn choose_filter(&mut self, filter: PatternFilter) {
        if self.list.filter != filter {
            self.tile = 0;
        }
        self.list.filter = filter;
        self.place = PatternsPlace::Row;
    }

    fn choose_view(&mut self, view: PatternListView) {
        if self.list.view != view {
            self.choose_filter(PatternFilter::All);
        }
        self.list.view = view;
        self.place = PatternsPlace::Views;
    }

    pub(crate) fn type_search(&mut self, text: &str) {
        self.search = SEARCH_LIMIT.fit(text);
        self.place = PatternsPlace::Search;
        self.tile = 0;
    }

    pub(crate) fn follow_renames(&mut self, renames: &Renames) {
        if let PatternsPlace::Pattern(name) = &mut self.place {
            renames.follow(name, SetSectionWords::PATTERNS);
        }
    }

    /// A key that no command takes: an arrow moves the cursor, and ENTER does what the row or the box it is on does.
    fn press(&mut self, key: Key, document: &Document, columns: usize) -> Option<PatternsPress> {
        let shown = self.shown(document);
        match &shown.place {
            PatternsPlace::Views => self.press_on_views(key),
            PatternsPlace::Row | PatternsPlace::AddGroup => return self.press_on_list(key, &shown),
            PatternsPlace::Search if matches!(key, Key::Down | Key::Enter) => {
                self.put_on_tile(&shown, 0);
            }
            PatternsPlace::Search => {}
            PatternsPlace::NewPattern if key == Key::Enter => {
                return Some(PatternsPress::AddPattern);
            }
            PatternsPlace::Pattern(_) | PatternsPlace::NewPattern => {
                self.press_on_tiles(key, &shown, columns);
            }
        }
        None
    }

    fn press_on_views(&mut self, key: Key) {
        match key {
            Key::Left => self.choose_view(PatternListView::ByGroup),
            Key::Right => self.choose_view(PatternListView::ByTrack),
            Key::Down => self.place = PatternsPlace::Row,
            _ => {}
        }
    }

    fn press_on_list(&mut self, key: Key, shown: &ShownPatterns) -> Option<PatternsPress> {
        let is_on_add_group = shown.place == PatternsPlace::AddGroup;
        let at = if is_on_add_group { shown.rows.len() } else { shown.chosen };
        match key {
            Key::Up if at == 0 => self.place = PatternsPlace::Views,
            Key::Up => self.choose_filter(shown.rows[at - 1].filter.clone()),
            Key::Down => match shown.rows.get(at + 1) {
                Some(row) => self.choose_filter(row.filter.clone()),
                None if self.has_add_group_row() => self.place = PatternsPlace::AddGroup,
                None => {}
            },
            Key::Right => {
                let last = shown.names().len().saturating_sub(1);
                self.put_on_tile(shown, self.tile.min(last));
            }
            Key::Enter if is_on_add_group => return Some(PatternsPress::AddGroup),
            Key::Enter => return rename_group_press(&shown.rows[at]),
            _ => {}
        }
        None
    }

    fn press_on_tiles(&mut self, key: Key, shown: &ShownPatterns, columns: usize) {
        let Some(at) = shown.cursor_tile() else { return };
        let count = shown.names().len() + usize::from(self.has_new_pattern_tile());
        let last = count.saturating_sub(1);
        let columns = columns.max(1);
        let (row, column) = (at / columns, at % columns);
        match key {
            Key::Left if column == 0 => {
                self.tile = at;
                self.place = PatternsPlace::Row;
            }
            Key::Left => self.put_on_tile(shown, at - 1),
            Key::Right if column + 1 < columns => self.put_on_tile(shown, (at + 1).min(last)),
            Key::Up if row == 0 => {
                self.tile = at;
                self.place = PatternsPlace::Search;
            }
            Key::Up => self.put_on_tile(shown, at - columns),
            Key::Down if row < last / columns => {
                self.put_on_tile(shown, (at + columns).min(last));
            }
            _ => {}
        }
    }

    fn click(&mut self, spot: PatternsSpot, document: &Document) -> Option<PatternsPress> {
        let shown = self.shown(document);
        match spot {
            PatternsSpot::View(view) => self.choose_view(view),
            PatternsSpot::Row(row) => self.choose_filter(shown.rows.get(row)?.filter.clone()),
            PatternsSpot::OpenRow(row) => return rename_group_press(shown.rows.get(row)?),
            PatternsSpot::AddGroup => {
                self.place = PatternsPlace::AddGroup;
                return Some(PatternsPress::AddGroup);
            }
            PatternsSpot::Search => self.place = PatternsPlace::Search,
            PatternsSpot::NewPattern => {
                self.place = PatternsPlace::NewPattern;
                return Some(PatternsPress::AddPattern);
            }
            PatternsSpot::Pattern(tile) => self.put_on_tile(&shown, tile),
            PatternsSpot::OpenPattern(tile) => {
                return Some(PatternsPress::Open(shown.names().get(tile)?.clone()));
            }
            PatternsSpot::RenamePattern(tile) => {
                return Some(PatternsPress::Rename(shown.names().get(tile)?.clone()));
            }
            PatternsSpot::HearPattern(tile) => {
                self.put_on_tile(&shown, tile);
                return Some(PatternsPress::Hear);
            }
        }
        None
    }
}

/// The group of a row renamed; none for a row of no group that has a name.
fn rename_group_press(row: &PatternListRow) -> Option<PatternsPress> {
    match &row.filter {
        PatternFilter::Group(ListGroupKind::Named(name)) => {
            Some(PatternsPress::RenameGroup(name.clone()))
        }
        _ => None,
    }
}

fn open_pattern_reply(name: &str) -> Reply {
    Reply::Open(PageOpening::new(PageAddress::pattern(name), PageOpener::SidebarRow))
}

impl SetSession {
    /// Open the window of the set's patterns, in place of a list open in the sidebar.
    pub fn open_patterns_window(&mut self) {
        self.navigation.close_sidebar();
        let scope = self.document.scope();
        let shown = self.navigation.trail().on_glass().shown_pattern(scope);
        let window = PatternsWindow::new(self.pattern_list.clone(), &self.document, shown);
        self.open_dialog(OpenDialog::Patterns(Box::new(window)));
    }

    /// The window of the set's patterns, where it is open and nothing is asked over it.
    pub fn patterns_window(&self) -> Option<&PatternsWindow> {
        match &self.dialog {
            Some(OpenDialog::Patterns(window)) => Some(window),
            _ => None,
        }
    }

    /// How many columns of tiles the window has room for, as the front end measured it.
    pub fn set_pattern_columns(&mut self, columns: usize) {
        self.pattern_columns = columns;
    }

    /// The pattern under the window's cursor; none on any other place of it, and while the window is not open.
    pub fn pattern_in_window(&self) -> Option<String> {
        match self.patterns_window()?.shown(&self.document).place {
            PatternsPlace::Pattern(name) => Some(name),
            _ => None,
        }
    }

    /// The group whose row the window's cursor is on; none on any other place of it, and while it is not open.
    pub fn group_in_window(&self) -> Option<String> {
        let shown = self.patterns_window()?.shown(&self.document);
        match &shown.rows[shown.chosen].filter {
            PatternFilter::Group(ListGroupKind::Named(name))
                if shown.place == PatternsPlace::Row =>
            {
                Some(name.clone())
            }
            _ => None,
        }
    }

    /// The group that a row of the window's list, by its index, stands for, the one of the patterns in none included;
    /// none for a row of no group.
    pub fn group_of_row(&self, row: usize) -> Option<ListGroupKind> {
        let shown = self.patterns_window()?.shown(&self.document);
        match &shown.rows.get(row)?.filter {
            PatternFilter::Group(group) => Some(group.clone()),
            _ => None,
        }
    }

    pub(crate) fn press_on_patterns(&mut self, key: Key) -> Option<Reply> {
        let Some(OpenDialog::Patterns(window)) = self.dialog.as_mut() else { return None };
        let press = window.press(key, &self.document, self.pattern_columns);
        self.follow_patterns_press(press)
    }

    pub(crate) fn click_patterns(&mut self, spot: PatternsSpot) -> Option<Reply> {
        let Some(OpenDialog::Patterns(window)) = self.dialog.as_mut() else { return None };
        let press = window.click(spot, &self.document);
        self.follow_patterns_press(press)
    }

    /// Do what a key or a click on the window asks; where it asks nothing, a pattern that is being listened to gives way
    /// to the one the cursor moved to.
    fn follow_patterns_press(&mut self, press: Option<PatternsPress>) -> Option<Reply> {
        let Some(press) = press else {
            self.listen_to_shown_pattern();
            return None;
        };
        let (operation, target) = match press {
            PatternsPress::Open(name) => {
                return Some(open_pattern_reply(&name));
            }
            PatternsPress::Hear => {
                self.listen_or_stop_in_window();
                return None;
            }
            PatternsPress::Rename(name) => {
                let item = ListedItem::Named { section: SetSectionWords::PATTERNS, name };
                (&RENAME, self.listed_target(item))
            }
            PatternsPress::RenameGroup(name) => (&RENAME_GROUP, Target::Group(name)),
            PatternsPress::AddGroup => (&ADD_GROUP, Target::Song),
            PatternsPress::AddPattern => return self.add_pattern_from_window(),
        };
        let outcome = self.run(operation, Request::new(target))?;
        Some(Reply::Applied(Box::new(outcome)))
    }

    /// Add a pattern, in the group whose row the window's list has chosen, else in none.
    pub fn add_pattern_from_window(&mut self) -> Option<Reply> {
        let shown = self.patterns_window()?.shown(&self.document);
        let target = match &shown.rows[shown.chosen].filter {
            PatternFilter::Group(ListGroupKind::Named(group)) => Target::Group(group.clone()),
            _ => Target::Song,
        };
        let outcome = self.run(&ADD_PATTERN, Request::new(target))?;
        Some(Reply::Applied(Box::new(outcome)))
    }

    /// What the window asks for where the pattern under its cursor is opened.
    pub(crate) fn open_pattern_in_window(&self) -> Option<Reply> {
        self.pattern_in_window().map(|name| open_pattern_reply(&name))
    }

    /// The window after an operation run from it: its cursor on the pattern or the group that the operation puts the
    /// cursor of a list on, which is then done.
    pub(crate) fn follow_in_patterns_window(&mut self, outcome: &mut Outcome) {
        let Some(OpenDialog::Patterns(window)) = self.dialog.as_mut() else { return };
        match outcome.focus_after.take() {
            Some(FocusAfter::SidebarRow(name) | FocusAfter::NewRow(name)) => {
                window.put_on_pattern(&name, &self.document);
            }
            Some(FocusAfter::GroupHeading(name)) => window.put_on_group(&name),
            other => outcome.focus_after = other,
        }
    }

    /// Loop the pattern under the window's cursor on its own.
    pub(crate) fn listen_in_window(&mut self) -> Started {
        let pattern = self.pattern_in_window()?;
        let Some(OpenDialog::Patterns(window)) = self.dialog.as_mut() else { return None };
        window.has_listened = true;
        let listened = PatternToHear { pattern, opened_from: OpenedFrom::Elsewhere };
        Some(self.playback.listen_to_pattern(&self.document, &listened))
    }

    /// Listen to the pattern under the window's cursor, or stop it where it is the one that plays.
    fn listen_or_stop_in_window(&mut self) {
        let is_playing = self.listened_pattern().is_some_and(|playing| {
            self.pattern_in_window().is_some_and(|shown| shown == playing.pattern)
        });
        if is_playing {
            self.stop();
            return;
        }
        let started = self.listen_in_window();
        self.say_started(started);
    }

    /// The pattern that a Listen loops; none where none does.
    pub fn listened_pattern(&self) -> Option<&PatternToHear> {
        match self.playback.preview().playing()? {
            PreviewSource::Pattern(playing) => Some(playing),
            _ => None,
        }
    }

    /// The window closed: how its list was left remembered, and a pattern listened to in it stopped, but for the one
    /// that the page shown shows.
    pub(crate) fn leave_patterns_window(&mut self, window: PatternsWindow) {
        self.pattern_list = window.list;
        let shown = self.pattern_to_hear().map(|shown| shown.pattern);
        let playing = self.listened_pattern().map(|playing| &playing.pattern);
        let is_left = playing.is_some() && playing != shown.as_ref();
        if window.has_listened && is_left {
            self.stop();
        }
    }
}
