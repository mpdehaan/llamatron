// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A settings page's drawing: its settings' lines, its tab box, the buttons under them, and the cut that fits them
//! to the page's height.

use super::visible_fields::{ButtonArrangement, FieldPlace, VisibleFields};
use super::{FieldPage, Form, LayoutMetrics, FEWEST_BOX_ROWS};
use crate::fields::controls::{field_lines, DrawOptions, RowDrawing};
use crate::fields::field::Field;
use crate::fields::tab_box::{box_rows, drawn_tab_box, spots_of, BoxView, BoxWindow, TabLayout};
use crate::page_core::app::App;
use crate::screen::drawing::INDENT;
use crate::screen::text::{cell_width, Text};
use crate::widgets::controls::button::ButtonRow;
use crate::widgets::controls::setting::LABEL_GAP;
use crate::widgets::map::Map;
use crate::widgets::viewport::ScrollingList;

/// The page's lines before they are cut to its height: the line the cursor is on, the rows inside its tab box where it
/// has one, and what drawing them settled.
#[derive(Default)]
struct FormLines {
    lines: Vec<Text>,
    selected: usize,
    box_rows: Option<usize>,
    metrics: LayoutMetrics,
}

/// The page's lines as drawn at its size, and what drawing them settled.
pub(super) struct FormDrawing {
    pub(super) lines: Vec<Text>,
    pub(super) metrics: LayoutMetrics,
}

impl FormLines {
    /// Add the blank line above a section's heading, unless the heading is the page's first field.
    fn push_gap_above_heading(&mut self, place: FieldPlace) {
        if place != FieldPlace::default() {
            self.lines.push(Text::default());
        }
    }
}

/// The buttons' lines, and how the buttons stand.
struct ButtonLines {
    lines: Vec<Text>,
    arrangement: ButtonArrangement,
}

/// What drawing the settings above the buttons goes by: the fields shown, their looks, the cursor's place, the labels'
/// width, the page's width, and the tab box's window where it is cut to fit.
struct SettingsAt<'a> {
    visible: &'a VisibleFields,
    looks: &'a DrawOptions<'a>,
    cursor: FieldPlace,
    label_width: usize,
    width: usize,
    window: Option<BoxWindow>,
}

impl<F: Form> FieldPage<F> {
    fn looks<'a>(&self, open: &'a dyn Fn(&Field) -> bool) -> DrawOptions<'a> {
        DrawOptions {
            cell: self.state.cell,
            open,
        }
    }

    /// How the tab box lays out its chosen tab's fields, which its arrows move over; empty where there is no box.
    pub(super) fn box_layout(&self, app: &App, visible: &VisibleFields) -> TabLayout {
        let Some(tab_box) = visible.tab_box() else {
            return TabLayout::new(Vec::new());
        };
        let open = |field: &Field| Self::is_open(app, field);
        let tab = &tab_box.tabs[visible.chosen];
        TabLayout::new(spots_of(&self.looks(&open), tab, self.state.box_width))
    }

    // The drawing.
    fn label_width(visible: &VisibleFields) -> usize {
        visible
            .every_field()
            .filter(|field| !field.is_button())
            .map(|field| cell_width(&field.display_label()))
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
        let visible = self.visible();
        let cursor = self.cursor_place(&visible);
        let open = |field: &Field| Self::is_open(app, field);
        let looks = self.looks(&open);
        let mut form = FormLines {
            lines: vec![Text::default()],
            ..FormLines::default()
        };
        let at = SettingsAt {
            visible: &visible,
            looks: &looks,
            cursor,
            label_width: Self::label_width(&visible),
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

    /// Add the settings above the buttons, and the tab box among them.
    fn push_settings(&self, form: &mut FormLines, at: &SettingsAt<'_>) {
        let mut seen_heading = false;
        for place in at.visible.places() {
            let Some(field) = at.visible.field(place) else {
                continue;
            };
            match place {
                FieldPlace::Tabs => self.push_tab_box(form, at),
                FieldPlace::InTab(_) | FieldPlace::Button(_) => {}
                FieldPlace::Above(_) | FieldPlace::Below(_) => {
                    let is_apart = !seen_heading || field.has_gap_above();
                    if field.is_heading() && is_apart {
                        seen_heading = true;
                        form.push_gap_above_heading(place);
                    }
                    self.push_field(form, at, place);
                }
            }
        }
    }

    /// Add a setting's lines, and the blank line after it if it has one.
    fn push_field(&self, form: &mut FormLines, at: &SettingsAt<'_>, place: FieldPlace) {
        let Some(field) = at.visible.field(place) else {
            return;
        };
        if place == at.cursor {
            form.selected = form.lines.len() + field.cursor_line();
        }
        let drawn_at = RowDrawing {
            is_selected: place == at.cursor,
            label_width: at.label_width,
            width: at.width,
        };
        form.lines.extend(field_lines(field, at.looks, drawn_at));
        if field.allows_gap_below() && self.has_gap_after(place, field, at.visible) {
            form.lines.push(Text::default());
        }
    }

    /// Add the tab box's lines, with a blank line between them and the settings above.
    fn push_tab_box(&self, form: &mut FormLines, at: &SettingsAt<'_>) {
        let Some(tab_box) = at.visible.tab_box() else {
            return;
        };
        if form
            .lines
            .last()
            .is_some_and(|line| !line.text().is_empty())
        {
            form.lines.push(Text::default());
        }
        form.box_rows = Some(box_rows(at.looks, tab_box, at.width));
        let view = BoxView {
            chosen: at.visible.chosen,
            cursor: at.cursor.box_cursor(),
            width: at.width,
            window: at.window,
        };
        let drawn = drawn_tab_box(at.looks, tab_box, &view);
        form.metrics.box_width = Some(at.width);
        form.metrics.first_box_row = Some(drawn.first_row);
        if let Some(line) = drawn.cursor_line {
            form.selected = form.lines.len() + line;
        }
        form.lines.extend(drawn.lines);
        // The buttons have their own blank line above them, so only a setting under the box needs one here.
        if !at.visible.below.is_empty() {
            form.lines.push(Text::default());
        }
    }

    /// Add a blank line and the buttons' lines, if the page has buttons.
    fn push_buttons(&self, form: &mut FormLines, at: &SettingsAt<'_>) {
        if at.visible.buttons.is_empty() {
            return;
        }
        form.lines.push(Text::default());
        let row = self.row_of_buttons(at);
        form.metrics.buttons = row.arrangement;
        if let FieldPlace::Button(index) = at.cursor {
            let line = match row.arrangement {
                ButtonArrangement::Stacked => index,
                ButtonArrangement::Row => 1,
            };
            form.selected = form.lines.len() + line;
        }
        form.lines.extend(row.lines);
    }

    /// The page's lines cut to its height, scrolled from the first line shown only as far as keeps the cursor's line in
    /// sight.
    fn cut_to_height(&self, form: FormLines, height: usize) -> FormDrawing {
        let window = ScrollingList {
            item_count: form.lines.len(),
            visible_count: height,
            previous_first: self.state.first_line,
            cursor: form.selected,
        };
        let in_view = window.visible_items();
        let metrics = LayoutMetrics {
            first_line: in_view.start,
            ..form.metrics
        };
        let lines = form
            .lines
            .into_iter()
            .skip(in_view.start)
            .take(in_view.len())
            .collect();
        FormDrawing { lines, metrics }
    }

    /// Whether a blank line follows a field: a Name at the top of the page with a setting after it, or a list's last row.
    fn has_gap_after(&self, place: FieldPlace, field: &Field, visible: &VisibleFields) -> bool {
        let places = visible.places();
        let next = places.get(1).and_then(|next| visible.field(*next));
        let is_first = place == FieldPlace::default();
        if is_first && field.is_name() && next.is_some_and(|next| !next.is_button()) {
            return true;
        }
        field.is_last_in_list()
    }

    /// The page's buttons in one indented row, or one to a line if the row doesn't fit.
    fn row_of_buttons(&self, at: &SettingsAt<'_>) -> ButtonLines {
        let selected = match at.cursor {
            FieldPlace::Button(index) => Some(index),
            _ => None,
        };
        let buttons = &at.visible.buttons;
        let row = ButtonRow::new(
            buttons.iter().filter_map(Field::as_button).collect(),
            selected,
        );
        if row.stacks_in(at.width.saturating_sub(cell_width(INDENT))) {
            return ButtonLines {
                lines: row.stacked(&mut Map::default()),
                arrangement: ButtonArrangement::Stacked,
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
        ButtonLines {
            lines,
            arrangement: ButtonArrangement::Row,
        }
    }
}
