// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A settings page's drawing: its settings' lines, its tab box, the buttons under them, and the cut that fits them
//! to the page's height.

use llamatron_strings::labels;

use super::{FieldPage, Form, Settled, Shown, FEWEST_BOX_ROWS};
use crate::fields::drawing::{field_lines, FieldPlace, Looks};
use crate::fields::field::Field;
use crate::ui::app::App;
use crate::ui::drawing::INDENT;
use crate::ui::text::{cell_width, Text};
use crate::widgets::controls::button::{Button, ButtonRow};
use crate::widgets::controls::setting::LABEL_GAP;
use crate::widgets::map::Map;
use crate::widgets::panels::tab_box::{
    box_rows, drawn_tab_box, spots_of, BoxView, BoxWindow, TabLayout,
};
use crate::widgets::viewport::{Follow, Window};

/// The page's lines before they are cut to its height: the line the cursor is on, the rows inside its tab box where it
/// has one, and what drawing them settled.
#[derive(Default)]
struct FormLines {
    lines: Vec<Text>,
    selected: usize,
    box_rows: Option<usize>,
    settled: Settled,
}

/// The page's lines as drawn at its size, and what drawing them settled.
pub(super) struct FormDrawing {
    pub(super) lines: Vec<Text>,
    pub(super) settled: Settled,
}

/// The buttons' lines, and whether they stack one a line.
struct ButtonLines {
    lines: Vec<Text>,
    stacked: bool,
}

/// What drawing the settings above the buttons goes by: the fields shown, their looks, the cursor's place, the labels'
/// width, the page's width, and the tab box's window where it is cut to fit.
struct SettingsAt<'a> {
    shown: &'a Shown,
    looks: &'a Looks<'a>,
    cursor: usize,
    label_width: usize,
    width: usize,
    window: Option<BoxWindow>,
}

impl<F: Form> FieldPage<F> {
    fn looks<'a>(&self, open: &'a dyn Fn(&Field) -> bool) -> Looks<'a> {
        Looks {
            cell: self.state.cell,
            open,
        }
    }

    /// How the tab box lays out its chosen tab's fields, which its arrows move over; empty where there is no box.
    pub(super) fn box_layout(&self, app: &App, shown: &Shown) -> TabLayout {
        let Some(tab_box) = shown.tab_box() else {
            return TabLayout::new(Vec::new());
        };
        let open = |field: &Field| Self::is_open(app, field);
        let tab = &tab_box.tabs[shown.chosen];
        TabLayout::new(spots_of(&self.looks(&open), tab, self.state.box_width))
    }

    // The drawing.
    fn label_width(&self, app: &App, shown: &Shown) -> usize {
        shown
            .every_field()
            .filter(|field| !field.is_button())
            .map(|field| cell_width(&field.drawn_label(Self::is_open(app, field))))
            .max()
            .unwrap_or(0)
            + LABEL_GAP
    }

    /// The page's lines for a height, with what drawing them settled: drawn whole, and where they are too tall and hold
    /// a tab box, drawn again with the box cut by as many rows as they are over, never below the fewest a box shows, so
    /// that the box's bottom edge stays on the page.
    pub(super) fn draw(&self, app: &App, width: usize, height: usize) -> FormDrawing {
        let whole = self.drawn_lines(app, width, None);
        let over = whole.lines.len().saturating_sub(height);
        let Some(rows) = whole.box_rows.filter(|_| over > 0) else {
            return self.cut_to_height(whole, height);
        };
        let window = BoxWindow {
            most_rows: rows.saturating_sub(over).max(FEWEST_BOX_ROWS).min(rows),
            first_row: self.state.first_box_row,
        };
        let cut = self.drawn_lines(app, width, Some(window));
        self.cut_to_height(cut, height)
    }

    /// The page's lines, the line the cursor is on, and the rows inside its tab box where it has one, its box cut to a
    /// window where given.
    fn drawn_lines(&self, app: &App, width: usize, window: Option<BoxWindow>) -> FormLines {
        let shown = self.shown(app);
        let cursor = self.place(&shown);
        let open = |field: &Field| Self::is_open(app, field);
        let looks = self.looks(&open);
        let mut form = FormLines {
            lines: vec![Text::default()],
            ..FormLines::default()
        };
        let at = SettingsAt {
            shown: &shown,
            looks: &looks,
            cursor,
            label_width: self.label_width(app, &shown),
            width,
            window,
        };
        self.push_settings(&mut form, &at);
        self.push_buttons(&mut form, &at);
        let remarks = self.form.remarks(app, width);
        if !remarks.is_empty() {
            form.lines.push(Text::default());
            form.lines.extend(remarks);
        }
        form
    }

    /// The settings above the buttons, a tab box among them drawn whole in place of its fields.
    fn push_settings(&self, form: &mut FormLines, at: &SettingsAt<'_>) {
        let first_button = at.shown.first_button_place();
        let mut seen_heading = false;
        let mut inside_box = 0;
        for (place, field) in at.shown.fields[..first_button].iter().enumerate() {
            if inside_box > 0 {
                inside_box -= 1;
                continue;
            }
            if field.is_tab_row() && at.shown.tab_box().is_some() {
                inside_box = self.push_tab_box(form, at, place);
                continue;
            }
            let apart = !seen_heading || self.form.headings_apart();
            if field.is_heading() && apart {
                seen_heading = true;
                if place > 0 {
                    form.lines.push(Text::default());
                }
            }
            self.push_field(form, at, place);
        }
    }

    /// One field's lines, noting the line the cursor is on, and the gap after it where it leaves one.
    fn push_field(&self, form: &mut FormLines, at: &SettingsAt<'_>, place: usize) {
        let field = &at.shown.fields[place];
        if place == at.cursor {
            form.selected = form.lines.len() + field.selected_line();
        }
        let drawn_at = FieldPlace {
            here: place == at.cursor,
            label_width: at.label_width,
            width: at.width,
        };
        form.lines.extend(field_lines(field, at.looks, drawn_at));
        if field.may_leave_a_gap() && self.has_gap_after(place, field, at.shown) {
            form.lines.push(Text::default());
        }
    }

    /// The tab box's lines, apart from the settings above it by a blank line as a section is, and how many of the
    /// page's fields it draws.
    fn push_tab_box(&self, form: &mut FormLines, at: &SettingsAt<'_>, place: usize) -> usize {
        let Some(tab_box) = at.shown.tab_box() else {
            return 0;
        };
        if form
            .lines
            .last()
            .is_some_and(|line| !line.text().is_empty())
        {
            form.lines.push(Text::default());
        }
        let count = tab_box.tabs[at.shown.chosen].field_count();
        form.box_rows = Some(box_rows(at.looks, tab_box, at.width));
        let view = BoxView {
            chosen: at.shown.chosen,
            cursor: self.box_cursor(at.shown),
            width: at.width,
            window: at.window,
        };
        let drawn = drawn_tab_box(at.looks, tab_box, &view);
        form.settled.box_width = Some(at.width);
        form.settled.first_box_row = Some(drawn.first_row);
        if let Some(line) = drawn.cursor_line {
            form.selected = form.lines.len() + line;
        }
        form.lines.extend(drawn.lines);
        // The buttons keep their own blank line above them; only a field under the box needs one here.
        if place + count + 1 < at.shown.first_button_place() {
            form.lines.push(Text::default());
        }
        count
    }

    /// The buttons' lines after a blank line, where the page has buttons, noting the line the cursor is on where it is
    /// on one.
    fn push_buttons(&self, form: &mut FormLines, at: &SettingsAt<'_>) {
        let first_button = at.shown.first_button_place();
        let buttons = &at.shown.fields[first_button..];
        if buttons.is_empty() {
            return;
        }
        let place = at.cursor as i64 - first_button as i64;
        form.lines.push(Text::default());
        let row = self.row_of_buttons(buttons, place, at.width);
        form.settled.stacked_buttons = row.stacked;
        if let Ok(place) = usize::try_from(place) {
            let line = if row.stacked { place } else { 1 };
            form.selected = form.lines.len() + line;
        }
        form.lines.extend(row.lines);
    }

    /// The page's lines cut to its height, scrolled from the first line shown only as far as keeps the cursor's line in
    /// sight.
    fn cut_to_height(&self, form: FormLines, height: usize) -> FormDrawing {
        let window = Window {
            count: form.lines.len(),
            room: height,
            start: self.state.first_line,
            important: form.selected,
        };
        let shown = window.shown(Follow::LeastScroll);
        let settled = Settled {
            first_line: shown.start,
            ..form.settled
        };
        let lines = form
            .lines
            .into_iter()
            .skip(shown.start)
            .take(shown.len())
            .collect();
        FormDrawing { lines, settled }
    }

    fn has_gap_after(&self, place: usize, field: &Field, shown: &Shown) -> bool {
        if place == 0
            && field.label == labels::MSG_NAME_LABEL
            && shown.fields.len() > 1
            && !shown.fields[1].is_button()
        {
            return true;
        }
        field.ends_a_list
    }

    /// The page's buttons as one row, indented as its fields are, or stacked one a line where the row does not fit.
    fn row_of_buttons(&self, buttons: &[Field], selected: i64, width: usize) -> ButtonLines {
        let row = ButtonRow::new(
            buttons
                .iter()
                .map(|button| Button::new(&button.key_name, &button.label))
                .collect(),
            usize::try_from(selected).ok(),
        );
        let stacked = row.stacks_in(width.saturating_sub(cell_width(INDENT)));
        if stacked {
            return ButtonLines {
                lines: row.stacked(&mut Map::default()),
                stacked,
            };
        }
        let lines = row
            .boxed_lines()
            .into_iter()
            .map(|line| {
                let mut indented = Text::plain(INDENT);
                indented.append_text(&line);
                indented
            })
            .collect();
        ButtonLines { lines, stacked }
    }
}
