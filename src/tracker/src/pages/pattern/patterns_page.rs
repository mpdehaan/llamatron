// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Patterns page: every pattern of the set in a
//! tab of its group, a tab per group sorted by name, then Ungrouped while a pattern is in no group, then + New; each group's
//! patterns sorted by name, with + (New) under them. A listing of the list page, which holds the row of tabs; Tab goes
//! between the row of tabs and the list.

#[path = "patterns_edits.rs"]
mod edits;
use std::cell::RefCell;
use std::rc::Rc;

use llamatron_engine::units::{seconds_at, DEFAULT_TEMPO};
use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::naming::name_order;
use llamatron_model::objects::setlist::Item;
use llamatron_model::schema::tables::file_format::{PatternSetting, Section};
use llamatron_names::{file_format, words};
use llamatron_strings::{labels, legends, marks, messages};

use crate::keybindings::{KeyClass, PatternsPage as Keys};
use crate::pages::list_page::{chosen_tab, Listing, NamedWords, Row, RowOffer, SharedKey};
use crate::pages::listening::listen_to_pattern;
use crate::pages::listening::pattern_listen_key;
use crate::pages::listening::stop_listening_to_pattern;
use crate::pages::listening::ListenKey;
use crate::pages::pattern::open_pattern;
use crate::ui::app::App;
use crate::ui::drawing::{Align, Style};
use crate::ui::page::{clock_exact, Identity};
use crate::ui::themes::{self, Color};
use crate::uses::uses_of;
use crate::widgets::panels::table::TableColumn;

const COLUMNS: [TableColumn<'static>; 5] = [
    TableColumn {
        heading: labels::Column::SELECT_PATTERN,
        width: None,
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: labels::Column::TYPE,
        width: Some(5),
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: labels::Column::STEPS,
        width: Some(5),
        align: Align::Right,
        picks: false,
    },
    TableColumn {
        heading: labels::Column::TIME,
        width: Some(6),
        align: Align::Right,
        picks: false,
    },
    TableColumn {
        heading: labels::Column::USED,
        width: Some(4),
        align: Align::Right,
        picks: false,
    },
];

/// The row of a tab that is not a pattern: a group's + (New) row, or the + New tab's button that makes a group. No
/// pattern's name is empty, so it is told apart from every pattern's row.
const BUTTON_ROW: &str = "";

/// The keys every list of named things shares that a pattern's row offers: rename, copy and delete.
const PATTERN_KEYS: [SharedKey; 3] = [SharedKey::Rename, SharedKey::Copy, SharedKey::Delete];

/// A tab of the page: a group's, Ungrouped, or + New.
#[derive(Clone, Debug, PartialEq)]
enum PatternTab {
    Group(String),
    Ungrouped,
    New,
}

/// The Patterns page's listing.
#[derive(Default)]
pub struct PatternsPage {
    /// The groups made on the page that hold no pattern yet, shared with the dialogs that make and rename them.
    new_groups: Rc<RefCell<Vec<String>>>,
    /// The pattern the cursor goes to when the page is next laid out, such as one just renamed here.
    going_to: Rc<RefCell<Option<String>>>,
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

    fn pattern_tabs(&self, app: &App) -> Vec<PatternTab> {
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
        let tabs = self.pattern_tabs(app);
        let labels: Vec<String> = tabs.iter().map(Self::tab_label).collect();
        let chosen = chosen_tab(app, Keys::CLASS.name, &labels);
        let place = labels
            .iter()
            .position(|label| *label == chosen)
            .unwrap_or(0);
        tabs[place].clone()
    }

    fn pattern_rows(&self, app: &App, group: Option<&str>) -> Vec<Row> {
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
            let cells = vec![
                name.clone(),
                kind.to_string(),
                pattern.get_steps().to_string(),
                clock_exact(seconds),
                uses.to_string(),
            ];
            rows.push((name, cells));
        }
        rows
    }

    fn one_cell(text: &str) -> Vec<String> {
        let mut cells = vec![text.to_string()];
        cells.extend(std::iter::repeat_n(String::new(), COLUMNS.len() - 1));
        cells
    }

    /// The group a pattern is in, where it is in one.
    fn group_of_pattern(app: &App, name: &str) -> Option<String> {
        app.document
            .get_setlist()
            .get_pattern(name)
            .and_then(|pattern| pattern.get_written(PatternSetting::GROUP))
            .and_then(Data::as_str)
            .map(str::to_string)
    }

    /// Whether the cursor is on a pattern's row.
    fn on_a_pattern(&self, _app: &App, row: Option<&str>) -> bool {
        row.is_some_and(|row| row != BUTTON_ROW)
    }

    /// Whether the cursor is on a pattern in a group.
    fn on_a_grouped_pattern(&self, app: &App, row: Option<&str>) -> bool {
        let pattern = row.filter(|row| *row != BUTTON_ROW);
        pattern.is_some_and(|name| Self::group_of_pattern(app, name).is_some())
    }

    /// Whether the cursor is on a group's + (New) row.
    fn on_a_new_pattern_row(&self, app: &App, row: Option<&str>) -> bool {
        row == Some(BUTTON_ROW) && matches!(self.chosen(app), PatternTab::Group(_))
    }

    /// Whether the cursor is on the + New tab's button.
    fn on_the_new_group_button(&self, app: &App, row: Option<&str>) -> bool {
        row == Some(BUTTON_ROW) && self.chosen(app) == PatternTab::New
    }

    /// Whether the pattern under the cursor can be listened to now.
    fn can_listen(&self, app: &App, row: Option<&str>) -> bool {
        let pattern = row.filter(|row| *row != BUTTON_ROW);
        pattern.is_some_and(|name| matches!(pattern_listen_key(app, name), Some(ListenKey::Listen)))
    }

    /// Whether the pattern under the cursor is being listened to.
    fn is_listening(&self, app: &App, row: Option<&str>) -> bool {
        let pattern = row.filter(|row| *row != BUTTON_ROW);
        pattern.is_some_and(|name| matches!(pattern_listen_key(app, name), Some(ListenKey::Stop)))
    }

    /// Whether the chosen tab is a group's.
    fn on_a_group(&self, app: &App, _row: Option<&str>) -> bool {
        matches!(self.chosen(app), PatternTab::Group(_))
    }

    /// Whether the chosen tab is + New.
    fn on_the_new_tab(&self, app: &App, _row: Option<&str>) -> bool {
        self.chosen(app) == PatternTab::New
    }

    /// ENTER: the pattern under the cursor opened.
    fn edit(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        app.show_page(open_pattern(row?));
        None
    }

    /// `L`: the pattern under the cursor played to listen to it.
    fn listen(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        listen_to_pattern(app, row?);
        None
    }

    /// The pattern being listened to stopped.
    fn stop_listening(&mut self, app: &mut App, _row: Option<&str>) -> Option<String> {
        stop_listening_to_pattern(app);
        None
    }
}

/// The keys of the Patterns page's rows: ENTER opens a pattern, `G` moves it to a group, `A` makes a pattern in its
/// group, the key that plays or stops it; ENTER on a group's + (New) row makes a pattern, and on the + New tab's button
/// a group.
static OFFERS: &[RowOffer<PatternsPage>] = &[
    RowOffer {
        binding: &Keys::EDIT,
        on: PatternsPage::on_a_pattern,
        act: PatternsPage::edit,
    },
    RowOffer {
        binding: &Keys::GROUP,
        on: PatternsPage::on_a_pattern,
        act: PatternsPage::choose_group,
    },
    RowOffer {
        binding: &Keys::ADD,
        on: PatternsPage::on_a_grouped_pattern,
        act: PatternsPage::add,
    },
    RowOffer {
        binding: &Keys::NEW_PATTERN,
        on: PatternsPage::on_a_new_pattern_row,
        act: PatternsPage::add,
    },
    RowOffer {
        binding: &Keys::NEW_GROUP,
        on: PatternsPage::on_the_new_group_button,
        act: PatternsPage::new_group,
    },
    RowOffer {
        binding: &Keys::LISTEN,
        on: PatternsPage::can_listen,
        act: PatternsPage::listen,
    },
    RowOffer {
        binding: &Keys::STOP_LISTENING,
        on: PatternsPage::is_listening,
        act: PatternsPage::stop_listening,
    },
];

/// The keys of the row of tabs: on a group's tab, `A` makes a pattern in it, `N` renames it, `C` copies it and Bksp
/// takes every pattern out of it; on the + New tab, ENTER makes a group.
static TAB_OFFERS: &[RowOffer<PatternsPage>] = &[
    RowOffer {
        binding: &Keys::NEW_GROUP,
        on: PatternsPage::on_the_new_tab,
        act: PatternsPage::new_group,
    },
    RowOffer {
        binding: &Keys::ADD,
        on: PatternsPage::on_a_group,
        act: PatternsPage::add,
    },
    RowOffer {
        binding: &Keys::RENAME,
        on: PatternsPage::on_a_group,
        act: PatternsPage::rename_group,
    },
    RowOffer {
        binding: &Keys::COPY,
        on: PatternsPage::on_a_group,
        act: PatternsPage::copy_group,
    },
    RowOffer {
        binding: &Keys::UNGROUP,
        on: PatternsPage::on_a_group,
        act: PatternsPage::ungroup,
    },
];

impl Identity for PatternsPage {
    fn name(&self) -> &'static str {
        Keys::CLASS.name
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![labels::Crumb::PATTERNS.to_string()]
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::PATTERNS)
    }

    /// After a rename made here, the cursor goes to the pattern under its new name.
    fn follow_renames(&mut self, renames: &crate::history::Renames) {
        if !renames.made_here {
            return;
        }
        let renamed = renames
            .named
            .iter()
            .find(|(section, _, _)| section == Section::PATTERNS);
        if let Some((_, _, new)) = renamed {
            *self.going_to.borrow_mut() = Some(new.clone());
        }
    }
}

impl Listing for PatternsPage {
    fn columns(&self) -> &[TableColumn<'static>] {
        &COLUMNS
    }

    /// The chosen tab's rows: a group's patterns and its + (New) row, the patterns in no group, or the + New tab's
    /// button.
    fn rows(&self, app: &App) -> Vec<Row> {
        match self.chosen(app) {
            PatternTab::New => vec![(
                BUTTON_ROW.to_string(),
                Self::one_cell(labels::MSG_NEW_GROUP_BUTTON),
            )],
            PatternTab::Ungrouped => self.pattern_rows(app, None),
            PatternTab::Group(group) => {
                let mut rows = self.pattern_rows(app, Some(&group));
                rows.push((BUTTON_ROW.to_string(), Self::one_cell(marks::MSG_NEW_ROW)));
                rows
            }
        }
    }

    /// The page's rows are its tabs', each with its + rows of its own.
    fn can_add(&self) -> bool {
        false
    }

    fn named(&self) -> Option<NamedWords> {
        Some(NamedWords {
            section: Section::PATTERNS,
            rename_prompt: messages::MSG_RENAME_PATTERN_PROMPT,
            what: legends::MSG_PATTERN_WHAT,
        })
    }

    fn shared_keys(&self, _app: &App, row: &str) -> &'static [SharedKey] {
        if row == BUTTON_ROW {
            &[]
        } else {
            &PATTERN_KEYS
        }
    }

    /// A pattern's row is plain, and a row that is a button is in the page's color.
    fn row_style(&self, _app: &App, row: &str) -> String {
        if row == BUTTON_ROW {
            themes::text_style(themes::PATTERNS)
        } else {
            Style::PLAIN.to_string()
        }
    }

    fn offers(&self) -> &'static [RowOffer<Self>] {
        OFFERS
    }

    fn tabs(&self, app: &App) -> Vec<String> {
        self.pattern_tabs(app).iter().map(Self::tab_label).collect()
    }

    fn tab_offers(&self) -> &'static [RowOffer<Self>] {
        TAB_OFFERS
    }

    /// Every group's patterns, then those in no group, as the tabs list them.
    fn every_row(&self, app: &App) -> Vec<Row> {
        let mut rows = Vec::new();
        for tab in self.pattern_tabs(app) {
            match tab {
                PatternTab::Group(group) => rows.extend(self.pattern_rows(app, Some(&group))),
                PatternTab::Ungrouped => rows.extend(self.pattern_rows(app, None)),
                PatternTab::New => {}
            }
        }
        rows
    }

    /// A pattern's tab: its group's, or Ungrouped.
    fn tab_of(&self, app: &App, row: &str) -> Option<String> {
        let group = Self::group_of_pattern(app, row);
        Some(group.unwrap_or_else(|| labels::MSG_UNGROUPED.to_string()))
    }

    /// A pattern, a group's + (New) row, or the button that makes a group.
    fn row_place(&self, app: &App, row: &str) -> String {
        if row != BUTTON_ROW {
            return file_format::ClipSlotSetting::PATTERN.to_string();
        }
        if self.chosen(app) == PatternTab::New {
            "new group".to_string()
        } else {
            words::NEW_ROW_PLACE.to_string()
        }
    }

    fn going_to(&self) -> Option<String> {
        self.going_to.borrow_mut().take()
    }
}

#[cfg(test)]
mod tests {
    use llamatron_model::objects::setlist::Setlist;

    use super::*;
    use crate::keybindings::Shared as SharedKeys;
    use crate::pages::list_page::ListPage;
    use crate::testing::screen_reader::Screen;
    use crate::ui::app::Tracker;
    use crate::ui::keys::first_key;

    /// Two groups, bass and leads, the leads holding hook and tune, and a pattern in no group.
    const GROUPED_PATTERNS: &str =
        include_str!("../../../../../src/tracker/tests/data/grouped_patterns.yml");

    /// The Patterns page open on the set of grouped patterns.
    fn grouped_patterns_page() -> Tracker {
        let setlist = Setlist::read_text(GROUPED_PATTERNS).expect("the scenario's set is valid");
        let mut tracker = Tracker::new(crate::document::Document::new(setlist, None));
        tracker
            .app
            .show_page(Box::new(ListPage::new(PatternsPage::default())));
        tracker.settle();
        tracker
    }

    /// Up from a tab's first pattern goes to the row of tabs, Right there chooses the next group, and Down goes into it,
    /// onto its first pattern by name.
    #[test]
    fn up_from_the_first_pattern_reaches_the_tabs_and_down_enters_the_next_group() {
        let bass = "bass";
        let leads = "leads";
        let low = "low";
        let hook = "hook";
        let mut tracker = grouped_patterns_page();
        let screen = Screen::of(&tracker);
        assert_eq!(screen.chosen_tab().as_deref(), Some(bass));
        assert!(screen.cursor_row().is_some_and(|row| row.contains(low)));
        tracker.press(llamatron_names::keys::UP);
        assert_eq!(tracker.screen_drawn().map.place(), words::TABS);
        tracker.press(llamatron_names::keys::RIGHT);
        assert_eq!(Screen::of(&tracker).chosen_tab().as_deref(), Some(leads));
        tracker.press(llamatron_names::keys::DOWN);
        let screen = Screen::of(&tracker);
        assert!(screen.cursor_row().is_some_and(|row| row.contains(hook)));
        assert!(
            screen.offers(&SharedKeys::TO_TABS),
            "under the tabs, Tab goes up to them"
        );
    }

    /// A search looks through every group, and its ENTER leaves the cursor on the pattern found, its group's tab chosen.
    #[test]
    fn a_search_keeps_the_pattern_found_and_chooses_its_group() {
        let leads = "leads";
        let tune = "tune";
        let mut tracker = grouped_patterns_page();
        tracker.press(first_key(&Keys::SEARCH));
        for character in tune.chars() {
            tracker.press(&character.to_string());
        }
        tracker.press(first_key(&Keys::SEARCH_KEEP));
        let screen = Screen::of(&tracker);
        assert_eq!(screen.chosen_tab().as_deref(), Some(leads));
        assert!(screen.cursor_row().is_some_and(|row| row.contains(tune)));
    }
}
