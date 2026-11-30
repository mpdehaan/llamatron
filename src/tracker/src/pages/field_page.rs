// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings page: settings
//! in a column, a tab box among them, and buttons under them, where the keys depend on the setting under the cursor. A page
//! of settings says only its form and what its edits store; this draws it and moves its cursor.

use std::cell::Cell;

use llamatron_names::{fill, name_templates, words};
use llamatron_strings::{labels, legends, named};

use crate::dialogs::typed_integer;
use crate::dialogs::{GridChoiceDialog, SoundDialog};
use crate::forms::drawing::{field_lines, FieldPlace, Looks};
use crate::forms::nodes::{Edit, Field, Kind};
use crate::keybindings::{FieldPage as Keys, KeyClass, TreeView as TreeKeys};
use crate::pages::not_ported::NOT_PORTED;
use crate::ui::app::App;
use crate::ui::drawing::INDENT;
use crate::ui::keys::KeyItem;
use crate::ui::page::{Duration, Page};
use crate::ui::stepping::{arrow_step, stepped_place, Step};
use crate::ui::text::cell_width;
use crate::ui::text::Text;
use crate::ui::themes::Color;
use crate::widgets::controls::button::Button;
use crate::widgets::controls::button::ButtonRow;
use crate::widgets::controls::section_heading::StartsOpen;
use crate::widgets::controls::setting::LABEL_GAP;
use crate::widgets::map::Map;
use crate::widgets::panels::grid_picker::GridChoices;
use crate::widgets::panels::tab_box::{box_rows, drawn_tab_box, spots_of, BoxView, BoxWindow};
use crate::widgets::panels::tab_box::{BoxCursor, BoxMove, TabBox, TabLayout};
use crate::widgets::panels::tree_view::heading_from;
use crate::widgets::viewport::Follow;
use crate::widgets::viewport::Window;

/// How wide a tab box is drawn before the page has been drawn at a width.
const BOX_WIDTH: usize = 80;
/// The fewest rows a tab box cut to fit its page still shows.
const FEWEST_BOX_ROWS: usize = 3;
/// The place of a tab's first field among its spots.
const FIRST_SPOT: usize = 0;

/// A part of a settings page's form: a field, or a tab box of fields.
pub enum Node {
    Field(Box<Field>),
    TabBox(TabBox),
}

/// What a page of settings says of itself: its form, and what its edits do.
pub trait Form {
    /// The kind of thing the page edits, where one page edits several kinds, as the plugin editor does each kind of
    /// generator, so that a walk of the program tells their fields apart; nothing where the page edits one kind.
    fn edited_kind(&self) -> String {
        String::new()
    }

    /// Keep showing the same thing after a step renamed it, and say whether the thing is still in the set (the page's own).
    fn follow_renames(&mut self, _renames: &crate::history::Renames) {}
    fn still_exists(&self, _app: &App) -> bool {
        true
    }

    /// The page's name, as the frozen screens' tour records it.
    fn name(&self) -> &'static str;
    fn class(&self) -> &'static KeyClass;
    fn crumbs(&self, app: &App) -> Vec<String>;
    fn theme(&self) -> Option<Color>;
    fn form(&self, app: &App) -> Vec<Node>;

    fn duration(&self, _app: &App) -> Duration {
        Duration::Nothing
    }

    /// What the theme's stripe says, where that is more than the page's own crumb in capitals.
    fn caption(&self, _app: &App) -> Option<String> {
        None
    }

    /// The lines under the settings and buttons.
    fn remarks(&self, _app: &App, _width: usize) -> Vec<Text> {
        Vec::new()
    }

    /// Store or act on what a key did to the field of an id.
    fn apply(&mut self, _app: &mut App, _id: usize, _edit: Edit) {}

    /// Ask for a new name for what the page shows, as ENTER on its Name field and F2 do; None where the page's Name is
    /// renamed some other way, which then reaches apply as ENTER on the Name field.
    fn rename(&self, _app: &mut App) -> Option<()> {
        None
    }

    /// The page's own keys besides its fields', where the cursor is on a row.
    fn page_keys(&self, _app: &App, _row: Option<&Field>) -> Vec<KeyItem> {
        Vec::new()
    }

    /// Act on one of the page's own keys, the cursor on a row; a key that asks something leaves the edit that asks it in
    /// the app's asking, which the field under the cursor then asks.
    fn press_own(&mut self, _app: &mut App, _item: &KeyItem, _key: &str, _row: Option<&Field>) {}

    /// Whether Space types into a field as ENTER does, on a field whose ENTER types and where Space has nothing else to do.
    fn types_with_space(&self, _field: &Field) -> bool {
        false
    }

    /// Whether the page is carrying one of its rows in Move mode, when only its own keys work.
    fn carrying(&self) -> bool {
        false
    }

    /// The field, by its id, that the cursor goes to after the page's own key, such as a row carried, once asked.
    fn cursor_wanted(&self) -> Option<usize> {
        None
    }

    /// Whether a blank line comes before every section's heading rather than before the first alone.
    fn headings_apart(&self) -> bool {
        false
    }

    /// The page's keys that step the cell under the cursor in a row of cells that step, less then more, where it has such rows.
    fn slot_keys(
        &self,
    ) -> Option<(
        &'static crate::keybindings::Binding,
        &'static crate::keybindings::Binding,
    )> {
        None
    }

    /// Whether every part of the page is ported, which a page made from declarations, as a generator's is, may not be yet.
    fn is_ported(&self, _app: &App) -> bool {
        true
    }

    /// Whether a field is the last row of a list among the settings, which leaves a blank line after it.
    fn ends_a_list(&self, _field: &Field) -> bool {
        false
    }
}

/// What a settings page keeps of its cursor and of how it was last drawn.
#[derive(Default)]
pub struct FormState {
    cursor: Cell<usize>,
    cell: Cell<usize>,
    box_width: Cell<usize>,
    stacked_buttons: Cell<bool>,
    first_line: Cell<usize>,
    /// The first of the tab box's rows shown, where the box is cut to fit the page.
    first_box_row: Cell<usize>,
}

pub struct FieldPage<F: Form> {
    pub form: F,
    state: FormState,
    /// Whether the page was wholly ported when it last answered, which names it for the screen tour.
    ported: Cell<bool>,
    /// The field a dialog the page opened is asking for, by its id, and what its answer means.
    asking: Option<(usize, Asking)>,
}

/// What a dialog's answer means to the field that opened it: a place among its choices, a number between its bounds, or
/// its text.
enum Asking {
    Choice(Vec<String>),
    Number(Option<i64>, Option<i64>),
    Text,
}

/// A key as pressed on a field: the field, the key's binding and the key's own name.
#[derive(Clone, Copy)]
struct PressedKey<'a> {
    field: &'a Field,
    item: &'a KeyItem,
    key: &'a str,
}

/// A section heading opened where closed and closed where open, remembered by its label for the session.
fn toggle_section(app: &mut App, label: &str) {
    app.session.open_field_sections.toggle(label);
}

/// What a settings page shows now: its fields, its box and its chosen tab.
struct Shown {
    nodes: Vec<Node>,
    fields: Vec<Field>,
    chosen: usize,
}

impl Shown {
    fn tab_box(&self) -> Option<&TabBox> {
        self.nodes.iter().find_map(|node| match node {
            Node::TabBox(tab_box) => Some(tab_box),
            Node::Field(_) => None,
        })
    }

    fn every_field(&self) -> impl Iterator<Item = &Field> {
        self.nodes.iter().filter_map(|node| match node {
            Node::Field(field) => Some(field.as_ref()),
            Node::TabBox(_) => None,
        })
    }

    fn box_place(&self) -> Option<usize> {
        self.fields.iter().position(Field::is_tab_row)
    }

    fn box_field_count(&self) -> usize {
        self.tab_box()
            .map_or(0, |tab_box| tab_box.tabs[self.chosen].field_count())
    }

    /// Where the page's own buttons start: the run of buttons at the end, after the chosen tab's fields.
    fn first_button_place(&self) -> usize {
        let mut start = self.fields.len();
        while start > 0 && self.fields[start - 1].is_button() {
            start -= 1;
        }
        match self.box_place() {
            None => start,
            Some(row) => start.max(row + 1 + self.box_field_count()),
        }
    }
}

impl<F: Form> FieldPage<F> {
    pub fn new(form: F) -> FieldPage<F> {
        let state = FormState::default();
        state.box_width.set(BOX_WIDTH);
        FieldPage {
            form,
            state,
            ported: Cell::new(true),
            asking: None,
        }
    }

    /// A key on a field: ENTER on a Name renames, a heading's key opens or closes its section, a field's own edit is asked
    /// or applied, and any other key is the page's.
    fn press_on_field(&mut self, app: &mut App, shown: &Shown, pressed: PressedKey<'_>) {
        let PressedKey { field, item, key } = pressed;
        let opens_or_closes = item.is(&TreeKeys::OPEN) || item.is(&TreeKeys::CLOSE);
        if field.is_heading() && opens_or_closes {
            toggle_section(app, &field.label);
            return;
        }
        match self.edit_of(field, item) {
            Some(Edit::Enter) if field.kind == Kind::Name => self.rename_or_apply(app, field.id),
            Some(_) if field.is_heading() => toggle_section(app, &field.label),
            Some(edit) => self.ask_or_apply(app, field.id, edit),
            None => self.press_page_key(app, shown, item, key),
        }
    }

    /// Press one of the page's own keys on the row under the cursor, ask what the key asks, and put the cursor where the
    /// page wants it.
    fn press_page_key(&mut self, app: &mut App, shown: &Shown, item: &KeyItem, key: &str) {
        let row = shown.fields.get(self.place(shown)).cloned();
        self.form.press_own(app, item, key, row.as_ref());
        if let (Some(asked), Some(row)) = (app.asking.take(), row.as_ref()) {
            self.ask_or_apply(app, row.id, asked);
        }
        if let Some(wanted) = self.form.cursor_wanted() {
            let now = self.shown(app);
            if let Some(place) = now.fields.iter().position(|field| field.id == wanted) {
                self.state.cursor.set(place);
            }
        }
    }

    /// Open the dialog an edit asks for, remembering which field asked, or apply the edit where it asks nothing.
    fn ask_or_apply(&mut self, app: &mut App, id: usize, edit: Edit) {
        use crate::dialogs::{ChoiceDialog, PromptDialog};
        match edit {
            Edit::AskChoice {
                title,
                options,
                current,
                choices,
            } => {
                self.asking = Some((id, Asking::Choice(choices)));
                app.show_page(Box::new(ChoiceDialog::new(&title, options, current)));
            }
            Edit::AskGrouped {
                title,
                options,
                current,
                choices,
                headings,
            } => {
                self.asking = Some((id, Asking::Choice(choices)));
                let mut dialog = ChoiceDialog::new(&title, options, current);
                dialog.list.headings = headings;
                app.show_page(Box::new(dialog));
            }
            Edit::AskGrid {
                title,
                options,
                current,
                choices,
                pages,
                details,
            } => {
                self.asking = Some((id, Asking::Choice(choices)));
                let grid = GridChoices::new(options, pages, current);
                let dialog = GridChoiceDialog::new(&title, grid, details);
                app.show_page(Box::new(dialog));
            }
            Edit::AskSound {
                title,
                top,
                groups,
                current,
            } => {
                // The dialog answers with a sound's value, which stands for itself among the choices.
                let most = top
                    .iter()
                    .chain(groups.iter().flat_map(|(_, sounds)| sounds.iter()))
                    .map(|(_, value)| *value)
                    .max()
                    .unwrap_or(0);
                self.asking = Some((
                    id,
                    Asking::Choice((0..=most).map(|value| value.to_string()).collect()),
                ));
                app.show_page(Box::new(SoundDialog::new(&title, top, groups, current)));
            }
            Edit::AskNumber {
                title,
                value,
                lowest,
                highest,
            } => {
                self.asking = Some((id, Asking::Number(lowest, highest)));
                app.show_page(Box::new(PromptDialog::new(&title, &value.to_string())));
            }
            Edit::AskText { title, value } => {
                self.asking = Some((id, Asking::Text));
                app.show_page(Box::new(PromptDialog::new(&title, &value)));
            }
            edit => {
                self.form.apply(app, id, edit);
                // A form asks for a picker or a prompt of its own making by leaving the edit that would open it.
                if let Some(asked) = app.asking.take() {
                    self.ask_or_apply(app, id, asked);
                }
            }
        }
    }

    fn is_open(app: &App, field: &Field) -> bool {
        let starts_open =
            matches!(&field.kind, Kind::Heading(heading) if heading.starts_open == StartsOpen::Yes);
        app.session.open_field_sections.is_open(&field.label) != starts_open
    }

    fn chosen_tab(&self, app: &App, tab_box: &TabBox) -> usize {
        tab_box.tab_named(
            app.session
                .chosen_tabs
                .get(self.form.name())
                .map(String::as_str),
        )
    }

    fn shown(&self, app: &App) -> Shown {
        let nodes = self.form.form(app);
        let mut fields = Vec::new();
        let mut chosen = 0;
        let mut open_now = true;
        for node in &nodes {
            match node {
                Node::TabBox(tab_box) => {
                    chosen = self.chosen_tab(app, tab_box);
                    fields.push(Field::tab_row(&tab_box.label));
                    fields.extend(tab_box.tabs[chosen].every_field().into_iter().cloned());
                }
                Node::Field(field) if field.is_heading() => {
                    fields.push(field.as_ref().clone());
                    open_now = Self::is_open(app, field);
                }
                Node::Field(field) => {
                    if open_now || field.is_button() {
                        fields.push(field.as_ref().clone());
                    }
                }
            }
        }
        Shown {
            nodes,
            fields,
            chosen,
        }
    }

    /// The cursor's place, kept within the fields shown.
    fn place(&self, shown: &Shown) -> usize {
        let place = self
            .state
            .cursor
            .get()
            .min(shown.fields.len().saturating_sub(1));
        self.state.cursor.set(place);
        place
    }

    fn cell_field<'a>(&self, shown: &'a Shown) -> Option<&'a Field> {
        let field = shown.fields.get(self.place(shown))?;
        if !field.is_cells() || field.cells.is_empty() {
            return Some(field);
        }
        let cell = self.state.cell.get().min(field.cells.len() - 1);
        self.state.cell.set(cell);
        Some(&field.cells[cell])
    }

    fn looks<'a>(&self, open: &'a dyn Fn(&Field) -> bool) -> Looks<'a> {
        Looks {
            cell: self.state.cell.get(),
            open,
        }
    }

    /// How the tab box lays out its chosen tab's fields, which its arrows move over; empty where there is no box.
    fn box_layout(&self, app: &App, shown: &Shown) -> TabLayout {
        let Some(tab_box) = shown.tab_box() else {
            return TabLayout::new(Vec::new());
        };
        let open = |field: &Field| Self::is_open(app, field);
        let tab = &tab_box.tabs[shown.chosen];
        TabLayout::new(spots_of(
            &self.looks(&open),
            tab,
            self.state.box_width.get(),
        ))
    }

    /// Where the cursor stands in the tab box, or None outside it.
    fn box_cursor(&self, shown: &Shown) -> Option<BoxCursor> {
        let row = shown.box_place()?;
        let place = self.place(shown);
        if place == row {
            return Some(BoxCursor::Tabs);
        }
        let here = place.checked_sub(row + 1)?;
        (here < shown.box_field_count()).then_some(BoxCursor::Field(here))
    }

    /// Put the cursor at a place of the tab box.
    fn put_in_box(&self, shown: &Shown, cursor: BoxCursor) {
        let Some(row) = shown.box_place() else {
            return;
        };
        let place = match cursor {
            BoxCursor::Tabs => row,
            BoxCursor::Field(here) => row + 1 + here,
        };
        self.state.cursor.set(place);
    }

    fn in_box(&self, shown: &Shown) -> bool {
        matches!(self.box_cursor(shown), Some(BoxCursor::Field(_)))
    }

    fn bind(&self, binding: &'static crate::keybindings::Binding) -> KeyItem {
        KeyItem::of(self.form.class(), binding)
    }

    fn box_keys(&self, app: &App, shown: &Shown, row: Option<&Field>) -> Vec<KeyItem> {
        if shown.box_place().is_none() {
            return Vec::new();
        }
        let here = match self.box_cursor(shown) {
            // A tab with no field leaves the cursor on the row of tabs, from where the tabs still turn.
            Some(BoxCursor::Tabs) => {
                return vec![self.bind(&Keys::INTO_TAB), self.bind(&Keys::TAB_PAGES)];
            }
            None => return vec![self.bind(&Keys::TO_TABS)],
            Some(BoxCursor::Field(here)) => here,
        };
        let mut keys = vec![self.bind(&Keys::TO_TABS), self.bind(&Keys::TAB_PAGES)];
        let beside = self.box_layout(app, shown).has_columns_beside(here);
        if !row.is_some_and(Field::is_cells) && beside {
            keys.push(self.bind(&Keys::ACROSS));
        }
        keys
    }

    // The moves.

    /// Up or Down to the field above or below: inside a tab box by its columns, elsewhere in the page's order.
    fn move_cursor(&self, app: &App, shown: &Shown, step: Step) {
        if shown.fields.is_empty() {
            return;
        }
        self.state.cell.set(0);
        // Inside a tab box Up and Down keep to the cursor's column, to the row of tabs from its head, out from its foot.
        if let Some(BoxCursor::Field(here)) = self.box_cursor(shown) {
            let layout = self.box_layout(app, shown);
            let moved = match step {
                Step::Forward => layout.below(here),
                Step::Back => layout.above(here),
            };
            self.follow_box_move(shown, moved);
            return;
        }
        let Some(row) = shown.box_place() else {
            self.move_in_order(shown, step);
            return;
        };
        let count = shown.box_field_count();
        let place = self.place(shown);
        self.move_in_order(shown, step);
        // Up from under the box comes in at the foot of its first column, not at its last field.
        let came_up_to_box = self.state.cursor.get() == row + count && place > row + count;
        if step == Step::Back && came_up_to_box && count > 0 {
            if let Some(foot) = self.box_layout(app, shown).from_below() {
                self.put_in_box(shown, BoxCursor::Field(foot));
            }
        }
    }

    /// Put the cursor where a move inside the tab box leads: on another of its fields, on its row of tabs, or on what
    /// stands under the box, where anything does.
    fn follow_box_move(&self, shown: &Shown, moved: BoxMove) {
        match moved {
            BoxMove::Field(there) => self.put_in_box(shown, BoxCursor::Field(there)),
            BoxMove::Tabs => self.put_in_box(shown, BoxCursor::Tabs),
            BoxMove::Below => {
                let after_box = shown
                    .box_place()
                    .map(|row| row + shown.box_field_count() + 1);
                if let Some(below) = after_box.filter(|below| *below < shown.fields.len()) {
                    self.state.cursor.set(below);
                }
            }
        }
    }

    /// Up or Down in the page's order of fields, buttons stacked one a line counted among them.
    fn move_in_order(&self, shown: &Shown, step: Step) {
        let first_button = shown.first_button_place();
        let place = self.place(shown);
        if self.state.stacked_buttons.get() {
            let count = shown.fields.len();
            self.state.cursor.set(stepped_place(place, count, step));
            return;
        }
        if place >= first_button {
            if step == Step::Back && first_button > 0 {
                self.state.cursor.set(first_button - 1);
            }
            return;
        }
        let count = (first_button + 1).min(shown.fields.len());
        self.state.cursor.set(stepped_place(place, count, step));
    }

    /// Left or Right inside a tab box, to the nearest field of the column beside.
    fn move_across(&self, app: &App, shown: &Shown, step: Step) {
        let Some(BoxCursor::Field(here)) = self.box_cursor(shown) else {
            return;
        };
        let there = self.box_layout(app, shown).beside(here, step);
        self.put_in_box(shown, BoxCursor::Field(there));
    }

    /// Left or Right along the buttons standing in one row.
    fn move_along_buttons(&self, shown: &Shown, step: Step) {
        let first_button = shown.first_button_place();
        let count = shown.fields.len() - first_button;
        let place = self.place(shown).saturating_sub(first_button);
        self.state
            .cursor
            .set(first_button + stepped_place(place, count, step));
    }

    /// Left or Right along a row of cells.
    fn move_along_cells(&self, shown: &Shown, step: Step) {
        let count = shown.fields[self.place(shown)].cells.len();
        let cell = self.state.cell.get();
        self.state.cell.set(stepped_place(cell, count, step));
    }

    /// The tab before or after the chosen one, stopping at both ends.
    fn step_tab(&self, app: &mut App, shown: &Shown, step: Step) {
        let Some(tab_box) = shown.tab_box() else {
            return;
        };
        let place = stepped_place(shown.chosen, tab_box.tabs.len(), step);
        app.session.chosen_tabs.insert(
            self.form.name().to_string(),
            tab_box.tabs[place].label.clone(),
        );
    }

    /// PgUp or PgDn inside a tab box: the tab before or after, the cursor kept where it stood as near as it can be.
    fn page_through_tabs(&self, app: &mut App, shown: &Shown, step: Step) {
        // From the row of tabs there is no field to keep the cursor near: it comes in at the tab's first.
        let field = self.box_cursor(shown).and_then(BoxCursor::field);
        let stood = field.map(|here| self.box_layout(app, shown).position(here));
        self.step_tab(app, shown, step);
        let after = self.shown(app);
        if after.box_field_count() == 0 {
            self.put_in_box(&after, BoxCursor::Tabs);
            return;
        }
        let layout = self.box_layout(app, &after);
        let here = stood.map_or(FIRST_SPOT, |spot| layout.like(spot));
        self.put_in_box(&after, BoxCursor::Field(here));
    }

    /// PgUp or PgDn to the section heading before or after the cursor, staying put at either end.
    fn jump_section(&self, shown: &Shown, step: Step) {
        let place = self.place(shown);
        let headings: Vec<usize> = (0..shown.fields.len())
            .filter(|each| shown.fields[*each].is_heading())
            .collect();
        if let Some(found) = heading_from(&headings, place, step) {
            self.state.cursor.set(found);
        }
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

    /// The page's lines for a height: drawn whole, and where they are too tall and hold a tab box, drawn again with the
    /// box cut by as many rows as they are over, never below the fewest a box shows, so that the box's bottom edge stays
    /// on the page.
    fn draw(&self, app: &App, width: usize, height: usize) -> Vec<Text> {
        let (lines, selected, rows) = self.drawn_lines(app, width, None);
        let over = lines.len().saturating_sub(height);
        let Some(rows) = rows.filter(|_| over > 0) else {
            return self.window_of_lines(lines, selected, height);
        };
        let window = BoxWindow {
            most_rows: rows.saturating_sub(over).max(FEWEST_BOX_ROWS).min(rows),
            first_row: self.state.first_box_row.get(),
        };
        let (lines, selected, _) = self.drawn_lines(app, width, Some(window));
        self.window_of_lines(lines, selected, height)
    }

    /// The page's lines, the line the cursor is on, and the rows inside its tab box where it has one, its box cut to a
    /// window where given.
    fn drawn_lines(
        &self,
        app: &App,
        width: usize,
        window: Option<BoxWindow>,
    ) -> (Vec<Text>, usize, Option<usize>) {
        let shown = self.shown(app);
        let cursor = self.place(&shown);
        self.cell_field(&shown);
        let open = |field: &Field| Self::is_open(app, field);
        let looks = self.looks(&open);
        let mut lines = vec![Text::default()];
        let mut selected = 0;
        let label_width = self.label_width(app, &shown);
        let first_button = shown.first_button_place();
        let mut seen_heading = false;
        let mut inside_box = 0;
        let mut rows = None;
        for (place, field) in shown.fields[..first_button].iter().enumerate() {
            if inside_box > 0 {
                inside_box -= 1;
                continue;
            }
            if let (true, Some(tab_box)) = (field.is_tab_row(), shown.tab_box()) {
                // A tab box stands apart from the settings above it by a blank line, as a section does.
                if lines.last().is_some_and(|line| !line.text().is_empty()) {
                    lines.push(Text::default());
                }
                let count = tab_box.tabs[shown.chosen].field_count();
                self.state.box_width.set(width);
                rows = Some(box_rows(&looks, tab_box, width));
                let view = BoxView {
                    chosen: shown.chosen,
                    cursor: self.box_cursor(&shown),
                    width,
                    window,
                };
                let drawn = drawn_tab_box(&looks, tab_box, &view);
                self.state.first_box_row.set(drawn.first_row);
                if let Some(line) = drawn.cursor_line {
                    selected = lines.len() + line;
                }
                lines.extend(drawn.lines);
                // The buttons keep their own blank line above them; only a field under the box needs one here.
                if place + count + 1 < first_button {
                    lines.push(Text::default());
                }
                inside_box = count;
                continue;
            }
            if field.is_heading() && (!seen_heading || self.form.headings_apart()) {
                seen_heading = true;
                if place > 0 {
                    lines.push(Text::default());
                }
            }
            if place == cursor {
                selected = lines.len() + field.selected_line();
            }
            let drawn_at = FieldPlace {
                here: place == cursor,
                label_width,
                width,
            };
            lines.extend(field_lines(field, &looks, drawn_at));
            if field.may_leave_a_gap() && self.has_gap_after(place, field, &shown) {
                lines.push(Text::default());
            }
        }
        let buttons = &shown.fields[first_button..];
        if !buttons.is_empty() {
            let place = cursor as i64 - first_button as i64;
            lines.push(Text::default());
            let row = self.row_of_buttons(buttons, place, width);
            if place >= 0 {
                selected = lines.len()
                    + if self.state.stacked_buttons.get() {
                        place as usize
                    } else {
                        1
                    };
            }
            lines.extend(row);
        }
        let remarks = self.form.remarks(app, width);
        if !remarks.is_empty() {
            lines.push(Text::default());
            lines.extend(remarks);
        }
        (lines, selected, rows)
    }

    fn has_gap_after(&self, place: usize, field: &Field, shown: &Shown) -> bool {
        if place == 0
            && field.label == labels::MSG_NAME_LABEL
            && shown.fields.len() > 1
            && !shown.fields[1].is_button()
        {
            return true;
        }
        self.form.ends_a_list(field)
    }

    /// The page's buttons as one row, indented as its fields are, or stacked one a line where the row does not fit.
    fn row_of_buttons(&self, buttons: &[Field], selected: i64, width: usize) -> Vec<Text> {
        let row = ButtonRow::new(
            buttons
                .iter()
                .map(|button| Button::new(&button.key_name, &button.label))
                .collect(),
            usize::try_from(selected).ok(),
        );
        let stacked = row.stacks_in(width.saturating_sub(cell_width(INDENT)));
        self.state.stacked_buttons.set(stacked);
        if stacked {
            return row.stacked(&mut Map::default());
        }
        row.boxed_lines()
            .into_iter()
            .map(|line| {
                let mut indented = Text::plain(INDENT);
                indented.append_text(&line);
                indented
            })
            .collect()
    }

    fn window_of_lines(&self, lines: Vec<Text>, selected: usize, height: usize) -> Vec<Text> {
        let window = Window {
            count: lines.len(),
            room: height,
            start: self.state.first_line.get(),
            important: selected,
        };
        let shown = window.shown(Follow::LeastScroll);
        self.state.first_line.set(shown.start);
        lines
            .into_iter()
            .skip(shown.start)
            .take(shown.len())
            .collect()
    }

    /// The edit a field's key makes, by the binding pressed.
    /// Rename what the page shows from its Name field, or hand the page ENTER on the field where it renames another way.
    fn rename_or_apply(&mut self, app: &mut App, id: usize) {
        if self.form.rename(app).is_none() {
            self.form.apply(app, id, Edit::Enter);
        }
    }

    fn edit_of(&self, field: &Field, item: &KeyItem) -> Option<Edit> {
        if let Some((less, more)) = self.form.slot_keys() {
            if item.is(more) {
                return Some(field.adjusted(1));
            }
            if item.is(less) {
                return Some(field.adjusted(-1));
            }
        }
        field.pressed(item)
    }
}

impl<F: Form> Page for FieldPage<F> {
    /// The field or button the cursor is on, by its label, so that every field's keys are tried.
    fn place_kind(&self, app: &App) -> String {
        let shown = self.shown(app);
        let field = shown
            .fields
            .get(self.place(&shown))
            .map(|field| field.label.trim().to_string())
            .unwrap_or_default();
        let kind = self.form.edited_kind();
        // A field in a tab box is told apart by its tab, since two tabs may hold fields of one name.
        let tab = shown.tab_box().filter(|_| self.in_box(&shown));
        let Some(tab) = tab.and_then(|tab_box| tab_box.tabs.get(shown.chosen)) else {
            return named(
                name_templates::PLACE_KIND,
                &[
                    (fill::KIND, kind.into()),
                    (fill::NAME, field.as_str().into()),
                ],
            );
        };
        named(
            name_templates::PLACE_IN_TAB,
            &[
                (fill::KIND, kind.into()),
                (fill::TAB, tab.label.as_str().into()),
                (fill::NAME, field.as_str().into()),
            ],
        )
    }

    fn follow_renames(&mut self, renames: &crate::history::Renames) {
        self.form.follow_renames(renames);
    }

    fn still_exists(&self, app: &App) -> bool {
        self.form.still_exists(app)
    }

    fn answered(&mut self, app: &mut App, answer: crate::dialogs::Answer) {
        use crate::dialogs::Answer;
        let Some((id, asking)) = self.asking.take() else {
            return;
        };
        let edit = match (asking, answer) {
            (Asking::Choice(choices), Answer::Chosen(place)) => match choices.get(place) {
                Some(chosen) => Edit::Choice(chosen.clone()),
                None => return,
            },
            (Asking::Number(lowest, highest), Answer::Typed(text)) => {
                let Some(number) = typed_integer(app, &text) else {
                    return;
                };
                if lowest.is_some_and(|lowest| number < lowest)
                    || highest.is_some_and(|highest| number > highest)
                {
                    let bound = |bound: Option<i64>| {
                        bound.map_or_else(|| "None".to_string(), |bound| bound.to_string())
                    };
                    let words = [
                        (fill::NUMBER, number.into()),
                        (fill::LOW, bound(lowest).as_str().into()),
                        (fill::HIGH, bound(highest).as_str().into()),
                    ];
                    app.refuse(&named(llamatron_strings::errors::ERR_OUT_OF_RANGE, &words));
                    return;
                }
                Edit::Number(number)
            }
            (Asking::Text, Answer::Typed(text)) => Edit::Text(text),
            _ => return,
        };
        // An answer may ask again, as a picker's choice of a number to type does.
        self.ask_or_apply(app, id, edit);
    }

    fn name(&self) -> &'static str {
        if self.ported.get() {
            self.form.name()
        } else {
            NOT_PORTED
        }
    }

    fn stack_name(&self) -> &str {
        self.form.name()
    }

    fn class(&self) -> &'static KeyClass {
        self.form.class()
    }

    fn keys(&self, app: &App) -> Vec<KeyItem> {
        let shown = self.shown(app);
        let place = self.place(&shown);
        let row = shown.fields.get(place);
        // In Move mode only the keys that carry and drop the row work.
        if self.form.carrying() {
            return self.form.page_keys(app, row);
        }
        let mut result = vec![self.bind(&Keys::SELECT).wanting_key()];
        if let Some(row) = row {
            if row.is_tab_row() {
                result.push(self.bind(&Keys::ALONG_TABS));
            } else if row.is_cells() {
                result.push(self.bind(&Keys::ALONG_CELLS).wanting_key());
                let cell = row
                    .cells
                    .get(self.state.cell.get().min(row.cells.len().saturating_sub(1)));
                // The cell under the cursor steps by the page's own keys for a slot, or by [ and ] where it has none.
                if row.stepped_cells && cell.is_some_and(|cell| cell.adjusts) {
                    let (less, more) = self.form.slot_keys().unwrap_or((&Keys::LESS, &Keys::MORE));
                    result.push(self.bind(more));
                    result.push(self.bind(less));
                }
            } else if row.adjusts {
                result.push(self.bind(&Keys::MORE));
                result.push(self.bind(&Keys::LESS));
            }
        }
        let field = self.cell_field(&shown);
        if let Some(field) = field {
            if field.is_heading() {
                let opens = if Self::is_open(app, field) {
                    &TreeKeys::CLOSE
                } else {
                    &TreeKeys::OPEN
                };
                result.push(KeyItem::of(&TreeKeys::CLASS, opens));
            } else if field.enters && field.is_toggle() {
                result.push(self.bind(&Keys::TOGGLE));
            } else if field.enters && self.form.types_with_space(field) {
                let space_too = self
                    .bind(&Keys::ENTER)
                    .saying(&field.enter_what)
                    .with_keys(vec![words::SPACE, words::ENTER]);
                result.push(space_too.named(legends::KeyName::SPACE_ENTER));
            } else if field.enters {
                result.push(self.bind(&Keys::ENTER).saying(&field.enter_what));
            }
            if field.clears {
                result.push(self.bind(&Keys::CLEAR).saying(&field.clear_what));
            }
        }
        if shown.every_field().any(|each| each.kind == Kind::Name) {
            result.push(self.bind(&Keys::RENAME));
        }
        if place >= shown.first_button_place()
            && field.is_some()
            && !self.state.stacked_buttons.get()
        {
            result.push(self.bind(&Keys::ALONG_BUTTONS).wanting_key());
        }
        if shown.tab_box().is_some() {
            result.extend(self.box_keys(app, &shown, row));
        }
        // PgUp and PgDn turn the tabs on the row of tabs, as inside the box.
        let on_tabs = shown.box_place() == Some(self.place(&shown));
        if shown.every_field().any(Field::is_heading) && !self.in_box(&shown) && !on_tabs {
            result.push(self.bind(&Keys::SECTION));
        }
        result.extend(self.form.page_keys(app, row));
        let mut keys = vec![self.bind(&Keys::BACK)];
        keys.extend(result);
        keys
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        let shown = self.shown(app);
        let step = item.step_of(key);
        if self.form.carrying() {
            self.press_page_key(app, &shown, item, key);
        } else if item.is(&Keys::BACK) {
            app.go_back();
        } else if item.is(&Keys::SELECT) {
            self.move_cursor(app, &shown, arrow_step(key));
        } else if item.is(&Keys::ALONG_BUTTONS) && self.place(&shown) >= shown.first_button_place()
        {
            // Left and Right are the one shared moving pair, along the buttons where the cursor is on them and along a
            // row's cells elsewhere.
            self.move_along_buttons(&shown, arrow_step(key));
        } else if item.is(&Keys::ALONG_CELLS) {
            self.move_along_cells(&shown, arrow_step(key));
        } else if item.is(&Keys::ALONG_TABS) {
            self.step_tab(app, &shown, step);
        } else if item.is(&Keys::TO_TABS) {
            self.put_in_box(&shown, BoxCursor::Tabs);
        } else if item.is(&Keys::INTO_TAB) {
            if shown.box_field_count() > 0 {
                self.put_in_box(&shown, BoxCursor::Field(FIRST_SPOT));
            }
        } else if item.is(&Keys::TAB_PAGES) {
            self.page_through_tabs(app, &shown, step);
        } else if item.is(&Keys::ACROSS) {
            self.move_across(app, &shown, step);
        } else if item.is(&Keys::SECTION) {
            self.jump_section(&shown, step);
        } else if item.is(&Keys::RENAME) {
            if let Some(name) = shown.every_field().find(|each| each.kind == Kind::Name) {
                let id = name.id;
                self.rename_or_apply(app, id);
            }
        } else if let Some(field) = self.cell_field(&shown).cloned() {
            let pressed = PressedKey {
                field: &field,
                item,
                key,
            };
            self.press_on_field(app, &shown, pressed);
        } else {
            self.press_page_key(app, &shown, item, key);
        }
    }

    fn body(&self, app: &App, width: usize, height: usize) -> Vec<Text> {
        self.ported.set(self.form.is_ported(app));
        self.draw(app, width, height)
    }

    fn crumbs(&self, app: &App) -> Vec<String> {
        self.form.crumbs(app)
    }

    fn theme(&self) -> Option<Color> {
        self.form.theme()
    }

    fn caption(&self, app: &App) -> String {
        self.form.caption(app).unwrap_or_else(|| {
            self.form
                .crumbs(app)
                .last()
                .map(|crumb| crumb.to_uppercase())
                .unwrap_or_default()
        })
    }

    fn duration(&self, app: &App) -> Duration {
        self.form.duration(app)
    }
}
