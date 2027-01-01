// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window of the set's patterns, for every front end: the list that sorts them, the text that searches them, the
//! place its cursor is on, and what a key or a click there does.

use llamatron_core::editing::text_limit::TextLimit;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_document::history::Renames;
use llamatron_document::Document;
use llamatron_model::addresses::listed_item::{ListedItem, RENAME};
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::commands::outcome::{FocusAfter, Outcome};
use llamatron_model::commands::pattern_choice::PatternChoice;
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::setlist::pattern_groups::{ADD_GROUP, RENAME_GROUP};
use llamatron_model::objects::setlist::shown::sorted_names;
use llamatron_model::objects::track_type::TrackType;
use llamatron_model::pages::lists::ListGroupKind;
use llamatron_model::pages::opened_from::OpenedFrom;
use llamatron_model::pages::pattern_lists::{PatternFilter, PatternListRow, PatternListView};
use llamatron_playback::realtime::preview::{PatternToHear, PreviewSource};
use llamatron_strings::text::marks::MSG_NONE_SHOWN;

use crate::input::key::Key;
use crate::open_dialog::OpenDialog;
use crate::patterns_purpose::PatternsPurpose;
use crate::playing::Started;
use crate::prompts::Reply;
use crate::set_session::SetSession;

pub const SEARCH_LIMIT: TextLimit = TextLimit::ONE_LINE;
/// The columns of tiles until the front end has measured how many there is room for.
pub(crate) const FIRST_COLUMN_COUNT: usize = 4;

/// A place of the window its cursor can be on: the buttons that choose the list's view, the row of the list chosen, the
/// row under the list that adds a group, the box that searches, or a tile: the one that chooses none, a pattern's, or
/// the one that adds a pattern.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PatternsPlace {
    Views,
    Row,
    AddGroup,
    Search,
    NoPattern,
    Pattern(String),
    NewPattern,
}

/// A place of the window under the pointer, a row and a tile by their index; `Take` and `Rename` are double clicks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatternsSpot {
    View(PatternListView),
    Row(usize),
    OpenRow(usize),
    AddGroup,
    Search,
    Tile(usize),
    TakeTile(usize),
    RenameTile(usize),
    HearTile(usize),
}

/// What a key or a click on the window asks of the session.
enum PatternsPress {
    Take,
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
    purpose: PatternsPurpose,
    list: PatternList,
    search: String,
    place: PatternsPlace,
    /// The index of the tile the cursor was last on, where the cursor stays if the pattern there goes away.
    tile: usize,
    /// Whether a pattern was listened to in the window, whose closing then stops it.
    has_listened: bool,
}

/// The window as the set is now: what a pattern is chosen for, where one is; the rows of its list, and which of them is
/// chosen; its tiles; and where the cursor is.
pub struct ShownPatterns {
    pub choice: Option<PatternChoice>,
    pub rows: Vec<PatternListRow>,
    pub chosen: usize,
    pub tiles: Vec<PatternsPlace>,
    pub place: PatternsPlace,
}

impl ShownPatterns {
    /// How many patterns the row chosen shows.
    pub fn count(&self) -> usize {
        self.rows[self.chosen].names.len()
    }

    /// The index of the tile that is a place; none of a place that is no tile.
    pub fn index_of(&self, place: &PatternsPlace) -> Option<usize> {
        self.tiles.iter().position(|tile| tile == place)
    }

    pub fn tile_of(&self, name: &str) -> Option<usize> {
        self.index_of(&PatternsPlace::Pattern(name.to_string()))
    }

    pub fn pattern_at(&self, tile: usize) -> Option<&str> {
        match self.tiles.get(tile)? {
            PatternsPlace::Pattern(name) => Some(name),
            _ => None,
        }
    }

    /// The index of the tile the cursor is on; none on any other place.
    pub fn cursor_tile(&self) -> Option<usize> {
        self.index_of(&self.place)
    }

    /// The index of the tile the cursor goes to from elsewhere: the one it was last on, else the last but for the one
    /// that adds a pattern.
    fn tile_near(&self, last_on: usize) -> usize {
        let taken = self.tiles.iter().filter(|tile| **tile != PatternsPlace::NewPattern).count();
        last_on.min(taken.saturating_sub(1))
    }

    /// The place of the tile at an index; the chosen row of the list where there is no such tile.
    fn place_of_tile(&self, index: usize) -> PatternsPlace {
        self.tiles.get(index).cloned().unwrap_or(PatternsPlace::Row)
    }
}

/// Whether the text of the search is in a name, ignoring case.
fn is_found(name: &str, search: &str) -> bool {
    name.to_lowercase().contains(&search.to_lowercase())
}

impl PatternsWindow {
    /// The window as it opens, its cursor on a pattern, else on the first tile. To see every pattern its list is as it
    /// was left, where that shows the pattern; to choose one it is in the view last used.
    pub(crate) fn new(
        purpose: PatternsPurpose,
        list: PatternList,
        document: &Document,
        shown: Option<String>,
    ) -> PatternsWindow {
        let mut window = PatternsWindow {
            purpose,
            list,
            search: String::new(),
            place: PatternsPlace::Row,
            tile: 0,
            has_listened: false,
        };
        if window.is_to_choose() {
            window.list.filter = window.first_filter(document);
        }
        match shown {
            Some(name) => window.put_on_pattern(&name, document),
            None => window.put_on_tile(&window.shown(document), 0),
        }
        window
    }

    pub(crate) fn purpose(&self) -> &PatternsPurpose {
        &self.purpose
    }

    /// Whether it is open to choose a pattern.
    pub fn is_to_choose(&self) -> bool {
        self.purpose != PatternsPurpose::Browse
    }

    pub fn view(&self) -> PatternListView {
        self.list.view
    }

    pub fn search(&self) -> &str {
        &self.search
    }

    /// Whether the list ends in a row that adds a group.
    pub fn has_add_group_row(&self) -> bool {
        self.list.view == PatternListView::ByGroup
    }

    /// Whether a pattern can be added in it.
    pub fn can_add(&self, document: &Document) -> bool {
        !self.is_to_choose()
            || self.purpose.choice(document.scope()).is_some_and(|choice| choice.can_be_new)
    }

    /// Whether the tiles end in one that adds a pattern.
    fn has_new_pattern_tile(&self, choice: Option<&PatternChoice>) -> bool {
        match choice {
            Some(choice) => choice.can_be_new,
            None => self.list.view == PatternListView::ByGroup,
        }
    }

    /// The rows of the list with the patterns that the search finds, of those that fit the choice where one is made.
    fn rows(&self, document: &Document, choice: Option<&PatternChoice>) -> Vec<PatternListRow> {
        let scope = document.scope();
        let (mut names, kinds) = match choice {
            Some(choice) => (choice.names.clone(), choice.kinds.as_slice()),
            None => (scope.setlist().names_of(SetSectionWords::PATTERNS), TrackType::ALL),
        };
        names.retain(|name| is_found(name, &self.search));
        self.list.view.rows(scope, &sorted_names(&names), kinds)
    }

    /// The row chosen first in the list's view: by track, that of the track that is to play the pattern, where it plays
    /// one; else the first.
    fn first_filter(&self, document: &Document) -> PatternFilter {
        let choice = self.purpose.choice(document.scope());
        let Some(track) = choice.as_ref().and_then(|choice| choice.track) else {
            return PatternFilter::All;
        };
        let is_of_track = |row: &PatternListRow| {
            row.filter == PatternFilter::Track(track) && !row.names.is_empty()
        };
        let row = self.rows(document, choice.as_ref()).into_iter().find(is_of_track);
        row.map_or(PatternFilter::All, |row| row.filter)
    }

    fn tiles(&self, names: &[String], choice: Option<&PatternChoice>) -> Vec<PatternsPlace> {
        let has_none = choice.is_some_and(|choice| choice.can_be_none)
            && is_found(MSG_NONE_SHOWN, &self.search);
        let none = has_none.then_some(PatternsPlace::NoPattern);
        let new = self.has_new_pattern_tile(choice).then_some(PatternsPlace::NewPattern);
        let patterns = names.iter().cloned().map(PatternsPlace::Pattern);
        none.into_iter().chain(patterns).chain(new).collect()
    }

    pub fn shown(&self, document: &Document) -> ShownPatterns {
        let choice = self.purpose.choice(document.scope());
        let rows = self.rows(document, choice.as_ref());
        let chosen = rows.iter().position(|row| row.filter == self.list.filter).unwrap_or_default();
        let tiles = self.tiles(&rows[chosen].names, choice.as_ref());
        let mut shown = ShownPatterns { choice, rows, chosen, tiles, place: self.place.clone() };
        let is_there = match &self.place {
            PatternsPlace::AddGroup => self.has_add_group_row(),
            PatternsPlace::Views | PatternsPlace::Row | PatternsPlace::Search => true,
            PatternsPlace::NoPattern | PatternsPlace::Pattern(_) | PatternsPlace::NewPattern => {
                shown.cursor_tile().is_some()
            }
        };
        if !is_there {
            shown.place = shown.place_of_tile(shown.tile_near(self.tile));
        }
        shown
    }

    fn put_on_tile(&mut self, shown: &ShownPatterns, index: usize) {
        self.tile = index;
        self.place = shown.place_of_tile(index);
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

    fn choose_view(&mut self, view: PatternListView, document: &Document) {
        if self.list.view != view {
            self.list.view = view;
            self.choose_filter(self.first_filter(document));
        }
        self.place = PatternsPlace::Views;
    }

    pub(crate) fn type_search(&mut self, text: &str) {
        self.search = SEARCH_LIMIT.fit(text);
        self.place = PatternsPlace::Search;
        self.tile = 0;
    }

    pub(crate) fn follow_renames(&mut self, renames: &Renames) {
        self.purpose.follow_renames(renames);
        if let PatternsPlace::Pattern(name) = &mut self.place {
            renames.follow(name, SetSectionWords::PATTERNS);
        }
    }

    /// A key that no command takes: an arrow moves the cursor, and ENTER does what the row or the box it is on does.
    fn press(&mut self, key: Key, document: &Document, columns: usize) -> Option<PatternsPress> {
        let shown = self.shown(document);
        match &shown.place {
            PatternsPlace::Views => self.press_on_views(key, document),
            PatternsPlace::Row | PatternsPlace::AddGroup => return self.press_on_list(key, &shown),
            PatternsPlace::Search if matches!(key, Key::Down | Key::Enter) => {
                self.put_on_tile(&shown, 0);
            }
            PatternsPlace::Search => {}
            PatternsPlace::NewPattern if key == Key::Enter => {
                return Some(PatternsPress::AddPattern);
            }
            PatternsPlace::NoPattern | PatternsPlace::Pattern(_) | PatternsPlace::NewPattern => {
                self.press_on_tiles(key, &shown, columns);
            }
        }
        None
    }

    fn press_on_views(&mut self, key: Key, document: &Document) {
        match key {
            Key::Left => self.choose_view(PatternListView::ByGroup, document),
            Key::Right => self.choose_view(PatternListView::ByTrack, document),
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
            Key::Right => self.put_on_tile(shown, shown.tile_near(self.tile)),
            Key::Enter if is_on_add_group => return Some(PatternsPress::AddGroup),
            Key::Enter => return rename_group_press(&shown.rows[at]),
            _ => {}
        }
        None
    }

    fn press_on_tiles(&mut self, key: Key, shown: &ShownPatterns, columns: usize) {
        let Some(at) = shown.cursor_tile() else { return };
        let last = shown.tiles.len().saturating_sub(1);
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
            PatternsSpot::View(view) => self.choose_view(view, document),
            PatternsSpot::Row(row) => self.choose_filter(shown.rows.get(row)?.filter.clone()),
            PatternsSpot::OpenRow(row) => return rename_group_press(shown.rows.get(row)?),
            PatternsSpot::AddGroup => {
                self.place = PatternsPlace::AddGroup;
                return Some(PatternsPress::AddGroup);
            }
            PatternsSpot::Search => self.place = PatternsPlace::Search,
            PatternsSpot::Tile(tile) => {
                self.put_on_tile(&shown, tile);
                let is_new = self.place == PatternsPlace::NewPattern;
                return is_new.then_some(PatternsPress::AddPattern);
            }
            PatternsSpot::TakeTile(tile) => {
                self.put_on_tile(&shown, tile);
                return Some(PatternsPress::Take);
            }
            PatternsSpot::RenameTile(tile) => {
                return Some(PatternsPress::Rename(shown.pattern_at(tile)?.to_string()));
            }
            PatternsSpot::HearTile(tile) => {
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

impl SetSession {
    /// Open the window to see every pattern of the set, in place of a list open in the sidebar.
    pub fn open_patterns_window(&mut self) {
        self.navigation.close_sidebar();
        self.open_patterns_for(PatternsPurpose::Browse);
    }

    /// Open the window for a purpose, its cursor on the pattern chosen now, or to see every pattern on the one that the
    /// page shows.
    pub(crate) fn open_patterns_for(&mut self, purpose: PatternsPurpose) {
        let scope = self.document.scope();
        let shown = match purpose.choice(scope) {
            Some(choice) => choice.current,
            None => self.navigation.trail().on_glass().shown_pattern(scope),
        };
        let window = PatternsWindow::new(purpose, self.pattern_list.clone(), &self.document, shown);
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

    /// The place the window's cursor is on; none while the window is not open.
    pub fn place_in_patterns_window(&self) -> Option<PatternsPlace> {
        Some(self.patterns_window()?.shown(&self.document).place)
    }

    /// The pattern under the window's cursor; none on any other place of it, and while the window is not open.
    pub fn pattern_in_window(&self) -> Option<String> {
        match self.place_in_patterns_window()? {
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
            PatternsPress::Take => return self.take_pattern_in_window(),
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

    /// The track whose sound a pattern of the window is heard on: the one that is to play the pattern chosen, or the one
    /// that the page shown was opened from; none where the window is open to see every pattern.
    fn listening_track(&self) -> Option<OpenedFrom> {
        let window = self.patterns_window().filter(|window| window.is_to_choose())?;
        let track = window.purpose().choice(self.document.scope())?.track;
        let track = track.or_else(|| self.pattern_to_hear()?.opened_from.track());
        track.map(OpenedFrom::Track)
    }

    /// Loop the pattern under the window's cursor on its own.
    pub(crate) fn listen_in_window(&mut self) -> Started {
        let pattern = self.pattern_in_window()?;
        let opened_from = self.listening_track().unwrap_or_default();
        let Some(OpenDialog::Patterns(window)) = self.dialog.as_mut() else { return None };
        window.has_listened = true;
        let listened = PatternToHear { pattern, opened_from };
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

    /// The window closed: how its list was left remembered, of one open to choose a pattern the view alone; and a
    /// pattern listened to in it stopped, but for the one that the page shown shows.
    pub(crate) fn leave_patterns_window(&mut self, window: PatternsWindow) {
        if !window.is_to_choose() {
            self.pattern_list = window.list;
        } else if self.pattern_list.view != window.list.view {
            self.pattern_list = PatternList { view: window.list.view, ..PatternList::default() };
        }
        let shown = self.pattern_to_hear().map(|shown| shown.pattern);
        let playing = self.listened_pattern().map(|playing| &playing.pattern);
        let is_left = playing.is_some() && playing != shown.as_ref();
        if window.has_listened && is_left {
            self.stop();
        }
    }
}
