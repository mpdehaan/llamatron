// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Each choice field's choices, read from the tracker's own picker: the tracker's cursor walked over a tab's fields by
//! the arrows, ENTER pressed on each field with a picker, the picker's choices read as its cursor goes from its top to
//! its bottom, and ESC pressed, which changes nothing. What a walk learns of a tab's arrows, and each picker's
//! choices, serve every other page whose tab or picker is the same.

use std::collections::{HashMap, HashSet, VecDeque};

use llamatron_tracker::main::tracker::Tracker;
use llamatron_ux::description::details::{
    UiDetailsDescription, UiFieldChoice, UiFieldChoices, UiFieldControl, UiFieldDescription,
    UiPageColor,
};
use llamatron_ux::keys::constants::{DOWN, ENTER, ESCAPE, LEFT, RIGHT, UP};
use llamatron_ux::window::targets::UiTargetId;

use crate::columns::cells;
use crate::constants::{
    BLANK, CURSOR, DIALOG_EDGE, LIST_COLUMN_GAP, MARK_CELLS, MOST_WALK_PRESSES, SCREEN,
};
use crate::screen_pages::tab_capture;
use crate::screens::{cursor_lines, text_lines};

/// The arrows the walk moves the tracker's cursor by, each opposite the one two places on. Pressed only from a field:
/// on the row of tabs Left and Right would show another tab.
const ARROWS: [&str; 4] = [DOWN, RIGHT, UP, LEFT];

/// The field each arrow reaches from a field, as far as a walk has learned.
type UiArrows = HashMap<(UiTargetId, &'static str), UiTargetId>;

/// What the walks have learned: each tab's arrows, by the tab's title and fields, and each picker's whole list, by
/// its title and the choices it opens on.
#[derive(Default)]
pub struct UiChoiceReader {
    tabs: HashMap<Vec<String>, UiArrows>,
    lists: HashMap<Vec<String>, Vec<UiFieldChoice>>,
}

/// The tracker on one tab, walked over its fields.
struct UiFieldWalk<'a> {
    tracker: Tracker,
    capture: &'a UiDetailsDescription,
    color: UiPageColor,
}

/// A picker as the tracker draws it: its title, the choices it shows, and the place of the one its cursor is on.
struct UiPickerWindow {
    title: String,
    rows: Vec<UiFieldChoice>,
    cursor: usize,
}

impl UiPickerWindow {
    /// The picker's title and the names of the choices it shows, which name the list it opens on.
    fn names(&self) -> Vec<String> {
        let names = self.rows.iter().map(|row| row.name.clone());
        [vec![self.title.clone()], names.collect()].concat()
    }

    fn cursor_choice(self) -> Option<UiFieldChoice> {
        self.rows.into_iter().nth(self.cursor)
    }
}

impl UiChoiceReader {
    /// Give every choice field of a tab's capture its choices, read from the tracker on that tab.
    pub fn read(
        &mut self,
        tracker: Tracker,
        capture: &mut UiDetailsDescription,
        color: UiPageColor,
    ) {
        let pickers: Vec<UiTargetId> = capture
            .fields()
            .filter(|field| matches!(field.control, UiFieldControl::Choice { .. }))
            .map(|field| field.target)
            .collect();
        if pickers.is_empty() {
            return;
        }
        let mut walk = UiFieldWalk { tracker, capture, color };
        let arrows = self.tabs.entry(layout(capture)).or_default();
        let mut read: HashMap<UiTargetId, Option<UiFieldChoices>> = HashMap::new();
        let mut at = walk.field_entered();
        for _ in 0..MOST_WALK_PRESSES {
            let Some(here) = at else { break };
            if pickers.contains(&here) && !read.contains_key(&here) {
                read.insert(here, walk.choices(&mut self.lists));
            }
            let unread: HashSet<UiTargetId> =
                pickers.iter().filter(|picker| !read.contains_key(picker)).copied().collect();
            let Some(arrow) = next_arrow(arrows, here, &unread) else { break };
            at = walk.press(arrow);
            if let Some(reached) = at {
                arrows.insert((here, arrow), reached);
            }
        }
        let fields = capture.groups.iter_mut().flat_map(|group| &mut group.columns);
        for field in fields.flat_map(|column| &mut column.fields) {
            if let UiFieldControl::Choice { choices } = &mut field.control {
                *choices = read.remove(&field.target).flatten();
            }
        }
    }
}

impl UiFieldWalk<'_> {
    /// The field the cursor is on, where the tab opens on one; else the field Down from the row of tabs reaches.
    fn field_entered(&mut self) -> Option<UiTargetId> {
        self.field().or_else(|| {
            self.tracker.press(DOWN);
            self.field()
        })
    }

    /// Press an arrow and say the field the cursor is on; where the arrow left the fields (for the row of tabs, or a
    /// button under the tab box), the opposite arrow brings it back first.
    fn press(&mut self, arrow: &'static str) -> Option<UiTargetId> {
        self.tracker.press(arrow);
        self.field().or_else(|| {
            let at = ARROWS.iter().position(|each| *each == arrow)?;
            self.tracker.press(ARROWS[(at + ARROWS.len() / 2) % ARROWS.len()]);
            self.field()
        })
    }

    /// The field of the capture the cursor is on, while the capture's tab is shown.
    fn field(&self) -> Option<UiTargetId> {
        let page = tab_capture(&cursor_lines(&self.tracker.screen_drawn().lines), self.color)?;
        let title = |page: &UiDetailsDescription| page.chosen_tab().map(|tab| tab.title.clone());
        let cursor = page.cursor.filter(|_| title(&page) == title(self.capture))?;
        self.capture.fields().any(|field| field.target == cursor).then_some(cursor)
    }

    /// The choices of the picker ENTER opens on the field the cursor is on, and the one it holds; none where no picker
    /// of plain rows opens. ESC closes what opened, unchanged.
    fn choices(
        &mut self,
        lists: &mut HashMap<Vec<String>, Vec<UiFieldChoice>>,
    ) -> Option<UiFieldChoices> {
        let before = top_address(&self.tracker);
        self.tracker.press(ENTER);
        let has_opened = top_address(&self.tracker) != before;
        let choices = self.window().and_then(|first| {
            let opened_on = first.names();
            let current = first.cursor_choice()?;
            let choices = match lists.get(&opened_on) {
                Some(choices) => choices.clone(),
                None => {
                    let choices = self.whole_list(current.clone())?;
                    lists.insert(opened_on, choices.clone());
                    choices
                }
            };
            let at = choices.iter().position(|choice| *choice == current)?;
            Some(UiFieldChoices { choices, current: cells(at) })
        });
        if has_opened {
            self.tracker.press(ESCAPE);
        }
        choices
    }

    /// Every choice of the picker open, its cursor walked up to its first and down to its last, where it stops.
    fn whole_list(&mut self, current: UiFieldChoice) -> Option<Vec<UiFieldChoice>> {
        let mut last = current;
        for _ in 0..MOST_WALK_PRESSES {
            self.tracker.press(UP);
            let above = self.window()?.cursor_choice()?;
            if above == last {
                break;
            }
            last = above;
        }
        let mut choices = vec![last.clone()];
        for _ in 0..MOST_WALK_PRESSES {
            self.tracker.press(DOWN);
            let below = self.window()?.cursor_choice()?;
            if below == last {
                break;
            }
            choices.push(below.clone());
            last = below;
        }
        Some(choices)
    }

    /// The open picker as drawn: its title, then after a blank line its rows, each its mark's cells, its choice and
    /// where given, after the gap between columns, what the choice does; none where no picker is open or a row stands indented
    /// (a group's choices under its heading).
    fn window(&self) -> Option<UiPickerWindow> {
        let dialog = self.tracker.top_dialog()?;
        let lines = text_lines(&dialog.box_lines(&self.tracker.app, SCREEN.width));
        let inner: Vec<String> = lines
            .iter()
            .filter_map(|line| line.strip_prefix(DIALOG_EDGE))
            .map(|line| line.trim_end().trim_end_matches(DIALOG_EDGE).trim_end().to_string())
            .collect();
        let mut parts = inner.split(|line| line.trim().is_empty()).filter(|part| !part.is_empty());
        let title = parts.next()?.first()?.trim().to_string();
        let mut cursor = None;
        let mut rows = Vec::new();
        for (at, row) in parts.next()?.iter().enumerate() {
            let cells: Vec<char> = row.chars().skip(1).collect();
            let (mark, text) = cells.split_at(MARK_CELLS.min(cells.len()));
            let text: String = text.iter().collect();
            if text.starts_with(BLANK) {
                return None;
            }
            if mark.contains(&CURSOR) {
                cursor = Some(at);
            }
            let (name, description) = match text.split_once(LIST_COLUMN_GAP) {
                Some((name, description)) => (name, Some(description.trim().to_string())),
                None => (text.as_str(), None),
            };
            rows.push(UiFieldChoice { name: name.to_string(), description });
        }
        Some(UiPickerWindow { title, rows, cursor: cursor? })
    }
}

/// Where the page or dialog on top of the tracker stands in memory, which changes when a key opens another over it.
fn top_address(tracker: &Tracker) -> *const () {
    std::ptr::from_ref(tracker.top()).cast::<()>()
}

/// A tab's title and its fields' targets, headings and labels, which name its layout: tabs of one layout move the
/// same.
fn layout(capture: &UiDetailsDescription) -> Vec<String> {
    let title = capture.chosen_tab().map(|tab| tab.title.clone()).unwrap_or_default();
    let columns = capture.groups.iter().flat_map(|group| &group.columns);
    let names = columns.flat_map(|column| {
        let named = |field: &UiFieldDescription| {
            format!("{:?}{:?}{}", field.target, column.heading, field.label)
        };
        column.fields.iter().map(named)
    });
    [vec![title], names.collect()].concat()
}

/// The arrow to press next: the first of the shortest way, over the arrows learned, to a picker still unread or to a
/// field with an arrow not yet tried; none where every field is known and every picker read.
fn next_arrow(
    arrows: &UiArrows,
    from: UiTargetId,
    unread: &HashSet<UiTargetId>,
) -> Option<&'static str> {
    let mut seen = HashSet::from([from]);
    let mut queue: VecDeque<(UiTargetId, Option<&'static str>)> = VecDeque::from([(from, None)]);
    while let Some((field, first)) = queue.pop_front() {
        if first.is_some() && unread.contains(&field) {
            return first;
        }
        if let Some(untried) = ARROWS.iter().find(|arrow| !arrows.contains_key(&(field, **arrow))) {
            return Some(first.unwrap_or(untried));
        }
        for arrow in ARROWS {
            let Some(reached) = arrows.get(&(field, arrow)).copied() else { continue };
            if seen.insert(reached) {
                queue.push_back((reached, first.or(Some(arrow))));
            }
        }
    }
    None
}
