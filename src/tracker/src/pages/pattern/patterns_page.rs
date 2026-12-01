// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Patterns page: every pattern of the set in a
//! tab of its group, a tab per group sorted by name, then Ungrouped while a pattern is in no group, then + New; each group's
//! patterns sorted by name, with + (New) under them. Tab goes between the row of tabs and the list.

#[path = "patterns_edits.rs"]
mod edits;
use llamatron_engine::units::{seconds_at, DEFAULT_TEMPO};
use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::naming::name_order;
use llamatron_model::objects::setlist::Item;
use llamatron_model::schema::tables::file_format::{PatternSetting, Section};
use llamatron_model::schema::tables::limits::MAX_NAME_LENGTH;
use llamatron_names::{file_format, fill, words};
use llamatron_strings::{labels, marks, messages, named};

use crate::keybindings::{KeyClass, PatternsPage as Keys};
use crate::pages::list_page::HEADING_LINES;
use crate::pages::listening::listen_to_pattern;
use crate::pages::listening::pattern_listen_key;
use crate::pages::listening::stop_listening_to_pattern;
use crate::pages::listening::ListenKey;
use crate::pages::pattern::open_pattern;
use crate::ui::app::App;
use crate::ui::drawing::{Align, Style};
use crate::ui::keys::{in_order, KeyItem};
use crate::ui::page::{clock_exact, Drawn, Keyed, Page};
use crate::ui::stepping::{arrow_step, stepped_place, Step};
use crate::ui::text::Text;
use crate::ui::themes::{self, Color};
use crate::uses::uses_of;
use crate::widgets::controls::list_cursor::{ListCursor, ListRows};
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::panels::list::{ListColumn, ListTable};
use crate::widgets::panels::tab_bar::{boxed_tabs, TabBar};
use crate::widgets::panels::tab_box::inner_width;
use crate::widgets::panels::tab_box::Tab;
use crate::widgets::panels::tab_box::TAB_ROW_LINES;
use crate::widgets::viewport::Window;
use crate::widgets::Pressed;

const COLUMNS: [ListColumn; 5] = [
    ListColumn {
        heading: labels::Column::SELECT_PATTERN,
        width: None,
        align: Align::Left,
    },
    ListColumn {
        heading: labels::Column::TYPE,
        width: Some(5),
        align: Align::Left,
    },
    ListColumn {
        heading: labels::Column::STEPS,
        width: Some(5),
        align: Align::Right,
    },
    ListColumn {
        heading: labels::Column::TIME,
        width: Some(6),
        align: Align::Right,
    },
    ListColumn {
        heading: labels::Column::USED,
        width: Some(4),
        align: Align::Right,
    },
];
/// The blank lines inside the box above and below the list, and the row of tabs' lines.
const INSIDE_ABOVE: usize = 1;
const INSIDE_BELOW: usize = 1;

/// A tab of the page: a group's, Ungrouped, or + New.
#[derive(Clone, Debug, PartialEq)]
enum PatternTab {
    Group(String),
    Ungrouped,
    New,
}

/// What a row is: a pattern, the + (New) row of a group, or the button that makes a group.
#[derive(Clone, Debug, PartialEq)]
enum Listed {
    Pattern(String),
    NewPattern(String),
    NewGroup,
}

pub struct PatternsPage {
    /// The row the cursor is on among the rows shown, and the search, which lists every group's rows.
    pub(super) list: ListCursor,
    /// The groups made on the page that hold no pattern yet, shared with the dialogs that make and rename them.
    new_groups: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
    /// The pattern the cursor goes to when the page is next drawn, such as one just renamed here.
    going_to: std::cell::RefCell<Option<String>>,
    on_tabs: bool,
}

fn group_of(item: &Item) -> Option<String> {
    match item {
        Item::Pattern(pattern) => pattern
            .get_written(PatternSetting::GROUP)
            .and_then(Data::as_str)
            .map(str::to_string),
        _ => None,
    }
}

impl PatternsPage {
    /// The row of tabs, a pattern, or a + row.
    fn cursor_place(&self, app: &App) -> String {
        // A search offers keys of its own, so a row found by one is a place apart from the same row otherwise.
        if self.list.is_searching() {
            return words::SEARCHING.to_string();
        }
        if self.on_tabs {
            return words::TABS.to_string();
        }
        match self.listed(app) {
            Listed::Pattern(_) => file_format::ClipSlotSetting::PATTERN.to_string(),
            Listed::NewPattern(_) => words::NEW_ROW_PLACE.to_string(),
            Listed::NewGroup => "new group".to_string(),
        }
    }

    pub fn new(app: &App) -> PatternsPage {
        let mut page = PatternsPage {
            list: ListCursor::default(),
            new_groups: std::rc::Rc::new(std::cell::RefCell::new(Vec::new())),
            going_to: std::cell::RefCell::new(None),
            on_tabs: false,
        };
        page.list.set_place(page.first_pattern_place(app));
        page
    }

    fn groups(&self, app: &App) -> Vec<String> {
        let mut groups: Vec<String> = app
            .document
            .get_setlist()
            .items(Section::PATTERNS)
            .iter()
            .filter_map(|(_, item)| group_of(item))
            .collect();
        for made in self.groups_made_here() {
            if !groups.contains(&made) {
                groups.push(made);
            }
        }
        groups.sort_by_key(|group| name_order(group));
        groups.dedup();
        groups
    }

    fn patterns_in(&self, app: &App, group: Option<&str>) -> Vec<String> {
        let mut names: Vec<String> = app
            .document
            .get_setlist()
            .items(Section::PATTERNS)
            .iter()
            .filter(|(_, item)| group_of(item).as_deref() == group)
            .map(|(name, _)| name.clone())
            .collect();
        names.sort_by_key(|name| name_order(name));
        names
    }

    fn tabs(&self, app: &App) -> Vec<PatternTab> {
        let mut tabs: Vec<PatternTab> = self
            .groups(app)
            .into_iter()
            .map(PatternTab::Group)
            .collect();
        if !self.patterns_in(app, None).is_empty() {
            tabs.push(PatternTab::Ungrouped);
        }
        tabs.push(PatternTab::New);
        tabs
    }

    fn tab_label(tab: &PatternTab) -> String {
        match tab {
            PatternTab::Group(group) => group.clone(),
            PatternTab::Ungrouped => labels::MSG_UNGROUPED.to_string(),
            PatternTab::New => labels::MSG_NEW_GROUP_TAB.to_string(),
        }
    }

    fn chosen(&self, app: &App) -> PatternTab {
        let tabs = self.tabs(app);
        let held = app.session.chosen_tabs.get(Keys::CLASS.name);
        tabs.iter()
            .find(|tab| Some(&Self::tab_label(tab)) == held)
            .cloned()
            .unwrap_or_else(|| tabs[0].clone())
    }

    fn pattern_rows(&self, app: &App, group: Option<&str>) -> Vec<(Listed, Vec<String>)> {
        let setlist = app.document.get_setlist();
        let song = app.document.song();
        let tempo = llamatron_model::schema::checking::number(&song.get_tempo())
            .unwrap_or(Rational::whole(DEFAULT_TEMPO));
        let mut rows = Vec::new();
        for name in self.patterns_in(app, group) {
            let Some(pattern) = setlist.get_pattern(&name) else {
                continue;
            };
            let kind = if pattern.is_drum() {
                labels::MSG_DRUM_KIND
            } else {
                labels::MSG_NOTES_KIND
            };
            let seconds = seconds_at(setlist.pattern_length(pattern), tempo);
            let uses = uses_of(setlist, Section::PATTERNS, &name).len();
            rows.push((
                Listed::Pattern(name.clone()),
                vec![
                    name,
                    kind.to_string(),
                    pattern.get_steps().to_string(),
                    clock_exact(seconds),
                    uses.to_string(),
                ],
            ));
        }
        rows
    }

    fn one_cell(text: &str) -> Vec<String> {
        let mut cells = vec![text.to_string()];
        cells.extend(std::iter::repeat_n(String::new(), COLUMNS.len() - 1));
        cells
    }

    fn rows(&self, app: &App) -> Vec<(Listed, Vec<String>)> {
        if self.list.is_searching() {
            return self
                .tabs(app)
                .iter()
                .flat_map(|tab| {
                    let group = match tab {
                        PatternTab::Group(group) => Some(group.as_str()),
                        _ => None,
                    };
                    self.pattern_rows(app, group)
                })
                .collect();
        }
        match self.chosen(app) {
            PatternTab::New => vec![(
                Listed::NewGroup,
                Self::one_cell(labels::MSG_NEW_GROUP_BUTTON),
            )],
            PatternTab::Ungrouped => self.pattern_rows(app, None),
            PatternTab::Group(group) => {
                let mut rows = self.pattern_rows(app, Some(&group));
                rows.push((
                    Listed::NewPattern(group),
                    Self::one_cell(marks::MSG_NEW_ROW),
                ));
                rows
            }
        }
    }

    fn first_pattern_place(&self, app: &App) -> usize {
        self.rows(app)
            .iter()
            .position(|(listed, _)| matches!(listed, Listed::Pattern(_)))
            .unwrap_or(0)
    }

    fn place(&self, _app: &App) -> usize {
        self.list.place()
    }

    /// The cursor put on the pattern a dialog's answer asked for, then kept on the list as rows go.
    fn settle_place(&mut self, app: &App) {
        let rows = self.rows(app);
        if let Some(name) = self.going_to.borrow_mut().take() {
            let wanted = Listed::Pattern(name);
            if let Some(found) = rows.iter().position(|(listed, _)| *listed == wanted) {
                self.list.set_place(found);
            }
        }
        self.list.kept_within(rows.len());
    }

    fn listed(&self, app: &App) -> Listed {
        let rows = self.rows(app);
        rows[self.place(app)].0.clone()
    }

    /// The rows shown by their names, as the list's cursor and its search read them.
    pub(super) fn named_rows(&self, app: &App) -> Vec<String> {
        self.rows(app)
            .into_iter()
            .map(|(_, cells)| cells.into_iter().next().unwrap_or_default())
            .collect()
    }

    pub(super) fn matches(&self, app: &App) -> Vec<usize> {
        let names = self.named_rows(app);
        self.list.matches(ListRows {
            names: &names,
            count: names.len(),
        })
    }

    /// Say on the status line what the search has typed, while searching.
    pub(super) fn show_search(&self, app: &mut App) {
        if self.list.is_searching() {
            app.say(&named(
                messages::MSG_SEARCH_STATUS,
                &[(fill::TEXT, self.list.typed().into())],
            ));
        }
    }

    /// A key the list's cursor answers alike on every list, its search's Bksp, Tab and ESC among them, over the rows
    /// shown; whether it was one.
    fn press_list(&mut self, app: &mut App, item: &KeyItem, key: &str) -> bool {
        let names = self.named_rows(app);
        let rows = ListRows {
            names: &names,
            count: names.len(),
        };
        let pressed = self.list.press(item, key, rows);
        if matches!(pressed, Pressed::Passed) {
            return false;
        }
        self.settle_place(app);
        self.show_search(app);
        true
    }

    fn bind(&self, binding: &'static crate::keybindings::Binding) -> KeyItem {
        KeyItem::of(&Keys::CLASS, binding)
    }

    /// Tab from the row of tabs into the chosen tab, onto its first pattern.
    fn enter_tab(&mut self, app: &mut App) {
        self.on_tabs = false;
        self.list.set_place(self.first_pattern_place(app));
    }

    /// `/`: start a search from the row the cursor is on, found again among every group's rows, which a search lists.
    fn start_search(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        let before = self.listed(app);
        self.on_tabs = false;
        self.press_list(app, item, key);
        let rows = self.rows(app);
        if let Some(place) = rows.iter().position(|(listed, _)| *listed == before) {
            self.list.set_place(place);
        }
    }

    /// The group's tab before or after the chosen one, stopping at both ends, the cursor on its first pattern.
    fn step_tab(&mut self, app: &mut App, step: Step) {
        let tabs = self.tabs(app);
        let here = tabs
            .iter()
            .position(|tab| *tab == self.chosen(app))
            .unwrap_or(0);
        let place = stepped_place(here, tabs.len(), step);
        app.session
            .chosen_tabs
            .insert(Keys::CLASS.name.to_string(), Self::tab_label(&tabs[place]));
        self.list.set_place(self.first_pattern_place(app));
    }

    fn tab_row_keys(&self, app: &App) -> Vec<KeyItem> {
        let mut keys = vec![self.bind(&Keys::ALONG_TABS), self.bind(&Keys::INTO_TAB)];
        match self.chosen(app) {
            PatternTab::New => keys.push(self.bind(&Keys::NEW_GROUP)),
            PatternTab::Ungrouped => {}
            PatternTab::Group(_) => keys.extend(
                [&Keys::ADD, &Keys::RENAME, &Keys::COPY, &Keys::UNGROUP]
                    .into_iter()
                    .map(|binding| self.bind(binding)),
            ),
        }
        keys
    }

    fn pattern_keys(&self, app: &App, name: &str) -> Vec<KeyItem> {
        let mut keys = vec![self.bind(&Keys::EDIT), self.bind(&Keys::GROUP)];
        let grouped = app
            .document
            .get_setlist()
            .get_pattern(name)
            .and_then(|pattern| pattern.get_written(PatternSetting::GROUP))
            .and_then(Data::as_str)
            .is_some();
        if grouped {
            keys.push(self.bind(&Keys::ADD));
        }
        keys.extend(
            [&Keys::RENAME, &Keys::COPY, &Keys::DELETE]
                .into_iter()
                .map(|binding| self.bind(binding)),
        );
        match pattern_listen_key(app, name) {
            Some(ListenKey::Listen) => {
                keys.push(self.bind(&Keys::LISTEN));
            }
            Some(ListenKey::Stop) => {
                keys.push(self.bind(&Keys::STOP_LISTENING));
            }
            None => {}
        }
        keys
    }

    /// Up or Down among the rows shown, Up from the first row onto the row of tabs and Down from the tabs back.
    fn move_cursor(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        let step = arrow_step(key);
        let matches = self.matches(app);
        if self.on_tabs {
            if step == Step::Forward && !matches.is_empty() {
                self.on_tabs = false;
                self.list.set_place(matches[0]);
            }
            return;
        }
        let on_first = matches.first() == Some(&self.list.place());
        if step == Step::Back && !self.list.is_searching() && on_first {
            self.on_tabs = true;
            return;
        }
        self.press_list(app, item, key);
    }
}

impl Keyed for PatternsPage {
    fn lay_out(&mut self, app: &App, _screen: Size) {
        self.settle_place(app);
    }

    fn name(&self) -> &'static str {
        Keys::CLASS.name
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }

    fn keys(&self, app: &App) -> Vec<KeyItem> {
        let mut keys = vec![self.bind(&Keys::BACK), self.bind(&Keys::SELECT)];
        if self.on_tabs {
            keys.extend(self.tab_row_keys(app));
            keys.push(self.bind(&Keys::TAB_PAGES));
            return keys;
        }
        match self.listed(app) {
            Listed::Pattern(name) => keys.extend(self.pattern_keys(app, &name)),
            Listed::NewPattern(_) => keys.push(self.bind(&Keys::NEW_PATTERN)),
            Listed::NewGroup => keys.push(self.bind(&Keys::NEW_GROUP)),
        }
        keys.push(self.bind(&Keys::TO_TABS));
        keys.push(self.bind(&Keys::TAB_PAGES));
        keys
    }

    fn page_key_table(&self, app: &App) -> Vec<KeyItem> {
        if self.list.is_searching() {
            return in_order(&Keys::CLASS, self.list.keys(&Keys::CLASS));
        }
        let mut table = in_order(&Keys::CLASS, self.keys(app));
        table.push(self.bind(&Keys::SEARCH));
        in_order(&Keys::CLASS, table)
    }

    fn takes_text(&self) -> bool {
        self.list.is_searching()
    }

    /// A character typed into the search, which keeps the rows holding what was typed.
    fn type_text(&mut self, app: &mut App, character: char) {
        let names = self.named_rows(app);
        let rows = ListRows {
            names: &names,
            count: names.len(),
        };
        self.list.type_character(character, rows);
        self.show_search(app);
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if item.is(&Keys::BACK) {
            app.go_back();
        } else if item.is(&Keys::SELECT) {
            self.move_cursor(app, item, key);
        } else if item.is(&Keys::ALONG_TABS) || item.is(&Keys::TAB_PAGES) {
            self.step_tab(app, item.step_of(key));
        } else if item.is(&Keys::TO_TABS) {
            self.on_tabs = true;
        } else if item.is(&Keys::INTO_TAB) {
            self.enter_tab(app);
        } else if item.is(&Keys::SEARCH) {
            self.start_search(app, item, key);
        } else if item.is(&Keys::SEARCH_KEEP) {
            self.keep_found(app, item, key);
        } else if self.press_list(app, item, key) || self.press_edit(app, item) {
            // The list's cursor and search answered the key, or the key edited the patterns or their groups.
        } else if item.is(&Keys::EDIT) {
            if let Listed::Pattern(name) = self.listed(app) {
                app.show_page(open_pattern(&name));
            }
        } else if item.is(&Keys::LISTEN) {
            if let Listed::Pattern(name) = self.listed(app) {
                listen_to_pattern(app, &name);
            }
        } else if item.is(&Keys::STOP_LISTENING) {
            stop_listening_to_pattern(app);
        }
    }
}

impl PatternsPage {
    /// The lines between the header and the status line.
    fn body_lines(&self, app: &App, width: usize, height: usize) -> Vec<Text> {
        let inner = inner_width(width);
        let room = height.saturating_sub(TAB_ROW_LINES + INSIDE_ABOVE + INSIDE_BELOW + 1);
        let table = ListTable::across(&COLUMNS, Some(MAX_NAME_LENGTH as usize), inner);
        let mut rows = table.heading_lines();
        let listed = self.rows(app);
        let matches = self.matches(app);
        let cursor = self.place(app);
        if !matches.is_empty() {
            let at = matches
                .iter()
                .position(|place| *place == cursor)
                .unwrap_or(0);
            let button = themes::text_style(themes::PATTERNS);
            for index in
                Window::centered_on(matches.len(), at, room.saturating_sub(HEADING_LINES).max(1))
            {
                let place = matches[index];
                let (what, cells) = &listed[place];
                let style = if matches!(what, Listed::Pattern(_)) {
                    Style::PLAIN
                } else {
                    button.as_str()
                };
                let selected = !self.on_tabs && place == cursor;
                rows.push(table.row(cells, style, selected));
            }
        }
        let mut lines = vec![Text::default(); INSIDE_ABOVE];
        lines.extend(rows);
        lines.extend(vec![Text::default(); INSIDE_BELOW]);
        let tabs = self.tabs(app);
        let chosen = self.chosen(app);
        let shown: Vec<Tab> = tabs
            .iter()
            .map(|tab| Tab::new(&Self::tab_label(tab), Vec::new()))
            .collect();
        let place = tabs.iter().position(|tab| *tab == chosen).unwrap_or(0);
        let bar = TabBar {
            tabs: &shown,
            chosen: place,
            here: self.on_tabs,
        };
        boxed_tabs(bar, width, &lines)
    }
}

impl Page for PatternsPage {
    fn go_to_row(&mut self, app: &App, row: &str) {
        self.put_cursor_at(app, row);
    }

    /// After a rename made here, the cursor goes to the pattern under its new name.
    fn follow_renames(&mut self, renames: &crate::history::Renames) {
        if !renames.made_here {
            return;
        }
        if let Some((_, _, new)) = renames
            .named
            .iter()
            .find(|(section, _, _)| section == Section::PATTERNS)
        {
            *self.going_to.borrow_mut() = Some(new.clone());
        }
    }

    /// The body's lines; the page reports nothing it drew, so the map is empty.
    fn drawn(&self, app: &App, width: usize, height: usize) -> Drawn {
        let mut map = Map::default();
        map.mark_place(&self.cursor_place(app));
        Drawn {
            lines: self.body_lines(app, width, height),
            map,
        }
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![labels::Crumb::PATTERNS.to_string()]
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::PATTERNS)
    }
}
