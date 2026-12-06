// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a settings page.

use super::visible_fields::{ButtonArrangement, FieldPlace, VisibleFields};
use super::{FieldPage, Form, LayoutMetrics, MIN_BOX_ROWS};
use crate::fields::controls::{field_lines, DrawOptions, RowDrawing};
use crate::fields::field::Field;
use crate::fields::tab_box::{
    box_rows, draw_tab_box, field_positions, BoxView, BoxWindow, TabLayout,
};
use crate::page_core::app::App;
use crate::screen::drawing::{cursor_text, INDENT};
use crate::screen::text::{cell_width, Text};
use crate::widgets::controls::button::ButtonRow;
use crate::widgets::controls::setting::LABEL_GAP;
use crate::widgets::map::Map;
use crate::widgets::viewport::ScrollingList;

/// The line of the row of sides that holds their names, between the edges of its boxes.
const SIDE_NAME_LINE: usize = 1;
const SIDE_LINES: usize = 3;

#[derive(Default)]
struct FormLines {
    lines: Vec<Text>,
    selected: usize,
    box_rows: Option<usize>,
    metrics: LayoutMetrics,
}

pub(super) struct FormDrawing {
    pub(super) lines: Vec<Text>,
    pub(super) metrics: LayoutMetrics,
}

impl FormLines {
    fn push_gap_above_heading(&mut self, place: FieldPlace) {
        if place != FieldPlace::default() {
            self.lines.push(Text::default());
        }
    }
}

struct ButtonLines {
    lines: Vec<Text>,
    arrangement: ButtonArrangement,
}

struct SettingsDrawing<'a> {
    visible: &'a VisibleFields,
    draw_options: &'a DrawOptions<'a>,
    cursor: FieldPlace,
    label_width: usize,
    width: usize,
    window: Option<BoxWindow>,
}

impl<F: Form> FieldPage<F> {
    fn draw_options<'a>(&self, open: &'a dyn Fn(&Field) -> bool) -> DrawOptions<'a> {
        DrawOptions {
            cell: self.state.cell,
            open,
        }
    }

    pub(super) fn box_layout(&self, app: &App, visible: &VisibleFields) -> TabLayout {
        let Some(tab_box) = visible.tab_box() else {
            return TabLayout::new(Vec::new());
        };
        let open = |field: &Field| Self::is_open(app, field);
        let tab = &tab_box.tabs[visible.chosen];
        TabLayout::new(field_positions(
            &self.draw_options(&open),
            tab,
            self.state.box_width,
        ))
    }

    /// The room the labels take with the gap after them: the widest label of the fields shown, or of every field the
    /// page can show, whichever is wider.
    fn label_width(visible: &VisibleFields, every_label: &[String]) -> usize {
        let mut labels: Vec<String> = visible
            .every_field()
            .filter(|field| !field.is_button())
            .map(|field| field.display_label())
            .collect();
        labels.extend(every_label.iter().cloned());
        labels
            .iter()
            .map(|label| cell_width(label))
            .max()
            .unwrap_or(0)
            + LABEL_GAP
    }

    /// If the page is too tall and has a tab box, the box is made shorter, so that its bottom edge
    /// stays on screen.
    pub(super) fn draw(&self, app: &App, width: usize, height: usize) -> FormDrawing {
        let whole = self.draw_lines(app, width, None);
        let over = whole.lines.len().saturating_sub(height);
        let Some(rows) = whole.box_rows.filter(|_| over > 0) else {
            return self.cut_to_height(whole, height);
        };
        let window = BoxWindow {
            max_rows: rows.saturating_sub(over).max(MIN_BOX_ROWS).min(rows),
            first_row: self.state.first_box_row,
        };
        let cut = self.draw_lines(app, width, Some(window));
        self.cut_to_height(cut, height)
    }

    fn draw_lines(&self, app: &App, width: usize, window: Option<BoxWindow>) -> FormLines {
        let visible = self.visible();
        let cursor = self.cursor_place(&visible);
        let open = |field: &Field| Self::is_open(app, field);
        let draw_options = self.draw_options(&open);
        let mut form = FormLines {
            lines: vec![Text::default()],
            ..FormLines::default()
        };
        let drawing = SettingsDrawing {
            visible: &visible,
            draw_options: &draw_options,
            cursor,
            label_width: Self::label_width(&visible, &self.form.every_label(app)),
            width,
            window,
        };
        self.push_settings(&mut form, &drawing);
        self.push_buttons(&mut form, &drawing);
        let remarks = self.form.remarks(app, width);
        if !remarks.is_empty() {
            form.lines.push(Text::default());
            form.lines.extend(remarks);
        }
        form
    }

    fn push_settings(&self, form: &mut FormLines, drawing: &SettingsDrawing<'_>) {
        let mut seen_heading = false;
        for place in drawing.visible.places() {
            let Some(field) = drawing.visible.field(place) else {
                continue;
            };
            match place {
                FieldPlace::Sides => Self::push_sides(form, drawing),
                FieldPlace::Tabs => self.push_tab_box(form, drawing),
                FieldPlace::InTab(_) | FieldPlace::Button(_) => {}
                FieldPlace::Above(_) | FieldPlace::Below(_) => {
                    let is_apart = !seen_heading || field.has_gap_above();
                    if field.is_heading() && is_apart {
                        seen_heading = true;
                        form.push_gap_above_heading(place);
                    }
                    self.push_field(form, drawing, place);
                }
            }
        }
    }

    /// The row of sides takes the place of the blank line at the top of the page.
    fn push_sides(form: &mut FormLines, drawing: &SettingsDrawing<'_>) {
        let Some(sides) = drawing.visible.sides else {
            return;
        };
        let has_cursor = drawing.cursor == FieldPlace::Sides;
        form.lines = vec![Text::default(); SIDE_LINES];
        for (index, name) in sides.names.iter().enumerate() {
            let is_open = index == sides.open;
            let button = ButtonRow::named(&[*name], is_open.then_some(0));
            for (line, boxed) in button.boxed_lines().iter().enumerate() {
                let has_mark = has_cursor && is_open && line == SIDE_NAME_LINE;
                form.lines[line].append_text(&cursor_text(has_mark));
                form.lines[line].append_text(boxed);
            }
        }
    }

    fn push_field(&self, form: &mut FormLines, drawing: &SettingsDrawing<'_>, place: FieldPlace) {
        let Some(field) = drawing.visible.field(place) else {
            return;
        };
        if place == drawing.cursor {
            form.selected = form.lines.len() + field.cursor_line();
        }
        let row_drawing = RowDrawing {
            is_selected: place == drawing.cursor,
            label_width: drawing.label_width,
            width: drawing.width,
        };
        form.lines
            .extend(field_lines(field, drawing.draw_options, row_drawing));
        if field.allows_gap_below() && self.has_gap_after(place, field, drawing.visible) {
            form.lines.push(Text::default());
        }
    }

    fn push_tab_box(&self, form: &mut FormLines, drawing: &SettingsDrawing<'_>) {
        let Some(tab_box) = drawing.visible.tab_box() else {
            return;
        };
        let follows_a_setting = !drawing.visible.above.is_empty();
        if follows_a_setting
            && form
                .lines
                .last()
                .is_some_and(|line| !line.text().is_empty())
        {
            form.lines.push(Text::default());
        }
        form.box_rows = Some(box_rows(drawing.draw_options, tab_box, drawing.width));
        let view = BoxView {
            chosen: drawing.visible.chosen,
            cursor: drawing.cursor.box_cursor(),
            width: drawing.width,
            window: drawing.window,
        };
        let drawn = draw_tab_box(drawing.draw_options, tab_box, &view);
        form.metrics.box_width = Some(drawing.width);
        form.metrics.first_box_row = Some(drawn.first_row);
        if let Some(line) = drawn.cursor_line {
            form.selected = form.lines.len() + line;
        }
        form.lines.extend(drawn.lines);
        // The buttons add their own blank line, so only a setting needs one here.
        if !drawing.visible.below.is_empty() {
            form.lines.push(Text::default());
        }
    }

    fn push_buttons(&self, form: &mut FormLines, drawing: &SettingsDrawing<'_>) {
        if drawing.visible.buttons.is_empty() {
            return;
        }
        form.lines.push(Text::default());
        let row = self.button_lines(drawing);
        form.metrics.buttons = row.arrangement;
        if let FieldPlace::Button(index) = drawing.cursor {
            let line = match row.arrangement {
                ButtonArrangement::Stacked => index,
                ButtonArrangement::Row => 1,
            };
            form.selected = form.lines.len() + line;
        }
        form.lines.extend(row.lines);
    }

    fn cut_to_height(&self, form: FormLines, height: usize) -> FormDrawing {
        let window = ScrollingList {
            item_count: form.lines.len(),
            visible_count: height,
            previous_first: self.state.first_line,
            cursor: form.selected,
        };
        let visible = window.visible_items();
        let metrics = LayoutMetrics {
            first_line: visible.start,
            ..form.metrics
        };
        let lines = form
            .lines
            .into_iter()
            .skip(visible.start)
            .take(visible.len())
            .collect();
        FormDrawing { lines, metrics }
    }

    fn has_gap_after(&self, place: FieldPlace, field: &Field, visible: &VisibleFields) -> bool {
        let places = visible.places();
        let next = places.get(1).and_then(|next| visible.field(*next));
        let is_first = place == FieldPlace::default();
        if is_first && field.is_name() && next.is_some_and(|next| !next.is_button()) {
            return true;
        }
        field.is_last_in_list()
    }

    fn button_lines(&self, drawing: &SettingsDrawing<'_>) -> ButtonLines {
        let selected = match drawing.cursor {
            FieldPlace::Button(index) => Some(index),
            _ => None,
        };
        let buttons = &drawing.visible.buttons;
        let row = ButtonRow::new(
            buttons.iter().filter_map(Field::as_button).collect(),
            selected,
        );
        if row.stacks_at_width(drawing.width.saturating_sub(cell_width(INDENT))) {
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
