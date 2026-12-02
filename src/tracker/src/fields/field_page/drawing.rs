// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A settings page's drawing: its settings' lines, its tab box, the buttons under them, and the cut that fits them
//! to the page's height.

use super::visible_fields::VisibleFields;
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
use crate::widgets::viewport::{Follow, Window};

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

/// The buttons' lines, and whether they stack one a line.
struct ButtonLines {
    lines: Vec<Text>,
    stacked: bool,
}

/// What drawing the settings above the buttons goes by: the fields shown, their looks, the cursor's place, the labels'
/// width, the page's width, and the tab box's window where it is cut to fit.
struct SettingsAt<'a> {
    visible: &'a VisibleFields,
    looks: &'a DrawOptions<'a>,
    cursor: usize,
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
    fn label_width(&self, app: &App, visible: &VisibleFields) -> usize {
        visible
            .every_field()
            .filter(|field| !field.is_button())
            .map(|field| cell_width(&field.display_label(Self::is_open(app, field))))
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
        let cursor = self.cursor_row(&visible);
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
            label_width: self.label_width(app, &visible),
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
        let first_button = at.visible.first_button_place();
        let mut seen_heading = false;
        let mut inside_box = 0;
        for (place, field) in at.visible.fields[..first_button].iter().enumerate() {
            if inside_box > 0 {
                inside_box -= 1;
                continue;
            }
            if field.is_tab_row() && at.visible.tab_box().is_some() {
                inside_box = self.push_tab_box(form, at, place);
                continue;
            }
            let apart = !seen_heading || field.has_gap_above();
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
        let field = &at.visible.fields[place];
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

    /// The tab box's lines, apart from the settings above it by a blank line as a section is, and how many of the
    /// page's fields it draws.
    fn push_tab_box(&self, form: &mut FormLines, at: &SettingsAt<'_>, place: usize) -> usize {
        let Some(tab_box) = at.visible.tab_box() else {
            return 0;
        };
        if form
            .lines
            .last()
            .is_some_and(|line| !line.text().is_empty())
        {
            form.lines.push(Text::default());
        }
        let count = tab_box.tabs[at.visible.chosen].field_count();
        form.box_rows = Some(box_rows(at.looks, tab_box, at.width));
        let view = BoxView {
            chosen: at.visible.chosen,
            cursor: self.box_cursor(at.visible),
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
        // The buttons keep their own blank line above them; only a field under the box needs one here.
        if place + count + 1 < at.visible.first_button_place() {
            form.lines.push(Text::default());
        }
        count
    }

    /// The buttons' lines after a blank line, where the page has buttons, noting the line the cursor is on where it is
    /// on one.
    fn push_buttons(&self, form: &mut FormLines, at: &SettingsAt<'_>) {
        let first_button = at.visible.first_button_place();
        let buttons = &at.visible.fields[first_button..];
        if buttons.is_empty() {
            return;
        }
        let place = at.cursor as i64 - first_button as i64;
        form.lines.push(Text::default());
        let row = self.row_of_buttons(buttons, place, at.width);
        form.metrics.stacked_buttons = row.stacked;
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
        let in_view = window.shown(Follow::LeastScroll);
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

    fn has_gap_after(&self, place: usize, field: &Field, visible: &VisibleFields) -> bool {
        if place == 0
            && field.is_name()
            && visible.fields.len() > 1
            && !visible.fields[1].is_button()
        {
            return true;
        }
        field.is_last_in_list()
    }

    /// The page's buttons as one row, indented as its fields are, or stacked one a line where the row does not fit.
    fn row_of_buttons(&self, buttons: &[Field], selected: i64, width: usize) -> ButtonLines {
        let row = ButtonRow::new(
            buttons.iter().filter_map(Field::as_button).collect(),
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
