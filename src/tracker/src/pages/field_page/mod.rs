// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings page: settings
//! in a column, a tab box among them, and buttons under them, where the keys depend on the setting under the cursor. A page
//! of settings says only its form and what its edits store; this draws it and moves its cursor.

mod cursor;
mod drawing;
mod nodes;

use std::rc::Rc;

use llamatron_model::file::data::Data;
use llamatron_names::{fill, name_templates, words};
use llamatron_strings::{legends, named};

pub(crate) use self::nodes::map_fields;
pub use self::nodes::Node;
use crate::dialogs::Answer;
use crate::fields::field::{Edit, Field, Kind};
use crate::fields::handlers::{Handled, Unhandled};
use crate::fields::question::{Awaited, Made, Question};
use crate::keybindings::{Binding, FieldPage as Keys, KeyClass, TreeView as TreeKeys};
use crate::ui::app::App;
use crate::ui::keys::KeyItem;
use crate::ui::page::{Drawn, Identity, Keyed, Named, Page};
use crate::ui::stepping::{arrow_step, Step};
use crate::ui::text::Text;
use crate::widgets::controls::section_heading::StartsOpen;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::panels::tab_box::{BoxCursor, TabBox};

/// How wide a tab box is drawn before the page has been drawn at a width.
const BOX_WIDTH: usize = 80;

/// The fewest rows a tab box cut to fit its page still shows.
const FEWEST_BOX_ROWS: usize = 3;

/// The place of a tab's first field among its spots.
const FIRST_SPOT: usize = 0;

/// What a page of settings says of itself, besides what names and places it: its form, and what its edits do.
pub trait Form: Identity + 'static {
    /// The kind of thing the page edits, where one page edits several kinds, as the plugin editor does each kind of
    /// generator, so that a walk of the program tells their fields apart; nothing where the page edits one kind.
    fn edited_kind(&self) -> String {
        String::new()
    }

    fn form(&self, app: &App) -> Vec<Node>;

    /// The lines under the settings and buttons.
    fn remarks(&self, _app: &App, _width: usize) -> Vec<Text> {
        Vec::new()
    }

    /// Write a setting that a field names, where the page keeps the settings it edits in one place, None taking it out
    /// of the file; false where the page keeps none so.
    fn store(&self, _app: &mut App, _setting: &str, _value: Option<Data>) -> bool {
        false
    }

    /// Ask for a new name for what the page shows, as ENTER on its Name field and F2 do; None where the page's Name is
    /// renamed some other way, which then reaches apply as ENTER on the Name field.
    fn rename(&self, _app: &mut App) -> Option<()> {
        None
    }

    /// The page's own keys besides its fields', each with the rows it is offered on and what it does there; a key that
    /// asks something leaves the edit that asks it in the app's asking, which the field under the cursor then asks.
    fn offers(&self) -> &'static [OwnOffer<Self>]
    where
        Self: Sized,
    {
        &[]
    }

    /// Whether the page is carrying one of its rows in Move mode, when only its own keys work.
    fn carrying(&self) -> bool {
        false
    }

    /// The step the cursor takes after the page's own key, with the row it carried, once asked.
    fn cursor_follows(&mut self) -> Option<Step> {
        None
    }

    /// Whether a blank line comes before every section's heading rather than before the first alone.
    fn headings_apart(&self) -> bool {
        false
    }

    /// The page's keys that step the cell under the cursor in a row of cells that step, less then more, where it has such rows.
    fn slot_keys(&self) -> Option<(&'static Binding, &'static Binding)> {
        None
    }
}

/// What a settings page keeps of its cursor and of how it was last drawn.
#[derive(Default)]
pub struct FormState {
    cursor: usize,
    cell: usize,
    box_width: usize,
    stacked_buttons: bool,
    first_line: usize,
    /// The first of the tab box's rows shown, where the box is cut to fit the page.
    first_box_row: usize,
}

/// What drawing the page settles, which the layout step keeps for its keys and its next drawing: the tab box's width
/// and first row shown where it has one, whether its buttons stack, and its first line shown.
#[derive(Clone, Copy, Default)]
struct Settled {
    box_width: Option<usize>,
    first_box_row: Option<usize>,
    stacked_buttons: bool,
    first_line: usize,
}

pub struct FieldPage<F: Form> {
    pub form: F,
    state: FormState,
    /// What the page shows, built from its form when the page is laid out and before a key or an answer acts, and
    /// only read between: shared, so that a row of it can be handed to what changes the page.
    held: Rc<Shown>,
    /// Where the cursor was when the page opened a dialog, which is the field the dialog asks for, and what its
    /// answer means.
    asking: Option<(Cursor, Awaited)>,
}

/// Where the cursor is: the row, and the cell along it where the row is a row of cells.
#[derive(Clone, Copy)]
struct Cursor {
    row: usize,
    cell: Option<usize>,
}

/// One of a settings page's own keys: its binding, the rows it is offered on, and what it does there.
pub struct OwnOffer<F: 'static> {
    pub binding: &'static Binding,
    pub on: fn(&F, &App, Option<&Field>) -> bool,
    pub act: fn(&mut F, &mut App, &OwnKey<'_>),
}

/// A key offered wherever the cursor is.
pub fn on_any_row<F>(_form: &F, _app: &App, _row: Option<&Field>) -> bool {
    true
}

/// One of a page's own keys as pressed: its binding, the key's own name, and the row the cursor is on, where it is
/// on one.
#[derive(Clone, Copy)]
pub struct OwnKey<'a> {
    pub item: &'a KeyItem,
    pub key: &'a str,
    pub row: Option<&'a Field>,
    /// The cursor's place among the fields shown.
    pub place: usize,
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
#[derive(Default)]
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
    /// The field or button the cursor is on, by its label, so that every field's keys are tried.
    fn cursor_place(&self) -> String {
        let shown = self.shown();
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

    pub fn new(form: F) -> FieldPage<F> {
        let state = FormState {
            box_width: BOX_WIDTH,
            ..FormState::default()
        };
        FieldPage {
            form,
            state,
            held: Rc::default(),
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
        let at = self.cursor(shown);
        match self.made_of(field, item) {
            Some(Made::Edit(Edit::Enter)) if field.kind == Kind::Name => {
                self.rename_from_field(app, Some(at));
            }
            Some(_) if field.is_heading() => toggle_section(app, &field.label),
            Some(Made::Edit(edit)) => self.apply_edit(app, at, edit),
            Some(Made::Asks(question)) => self.ask(app, at, question),
            None => self.press_page_key(app, self.own_key(shown, item, key)),
        }
    }

    /// Press one of the page's own keys on the row under the cursor, ask what the key asks, and put the cursor where the
    /// page wants it.
    fn press_page_key(&mut self, app: &mut App, pressed: OwnKey<'_>) {
        let offers = self.form.offers();
        let offer = offers.iter().find(|offer| pressed.item.is(offer.binding));
        if let Some(offer) = offer.filter(|offer| (offer.on)(&self.form, app, pressed.row)) {
            (offer.act)(&mut self.form, app, &pressed);
        }
        if let Some(step) = self.form.cursor_follows() {
            let place = self.state.cursor;
            let followed = place.checked_add_signed(step.offset() as isize);
            self.state.cursor = followed.unwrap_or(place);
        }
    }

    /// One of the page's own keys as pressed, on the row under the cursor.
    fn own_key<'a>(&self, shown: &'a Shown, item: &'a KeyItem, key: &'a str) -> OwnKey<'a> {
        let place = self.place(shown);
        OwnKey {
            item,
            key,
            row: shown.fields.get(place),
            place,
        }
    }

    /// Where the cursor is among the fields shown.
    fn cursor(&self, shown: &Shown) -> Cursor {
        let row = self.place(shown);
        let cells = shown.fields.get(row).filter(|field| field.is_cells());
        let cell = cells
            .filter(|field| !field.cells.is_empty())
            .map(|field| self.cell_place(field));
        Cursor { row, cell }
    }

    /// The field at a place the cursor was: the row, or the cell of it.
    fn field_at(shown: &Shown, at: Cursor) -> Option<&Field> {
        let row = shown.fields.get(at.row)?;
        match at.cell {
            Some(cell) => row.cells.get(cell),
            None => Some(row),
        }
    }

    /// Ask a control's question in its dialog, remembering which field asked and what the answer will mean.
    fn ask(&mut self, app: &mut App, at: Cursor, question: Question) {
        self.asking = Some((at, question.ask(app)));
    }

    /// Hand an edit to its control's handler, or, where the control declares none and names the setting it writes, store
    /// it through the page; then ask what the handler asks for, or refuse as it refuses.
    fn apply_edit(&mut self, app: &mut App, at: Cursor, edit: Edit) {
        let shown = self.shown();
        let Some(field) = Self::field_at(&shown, at) else {
            return;
        };
        match field.handlers.handle(app, &field.kind, edit) {
            Ok(Handled::Done) => {}
            Ok(Handled::Asks(question)) => self.ask(app, at, question),
            Ok(Handled::Refused(refusal)) => app.refuse(refusal),
            Err(Unhandled(edit)) => {
                self.store_written(app, field, &edit);
            }
        }
    }

    /// Write what an edit gives a field that names its setting, where the page stores it; whether it was written.
    fn store_written(&self, app: &mut App, field: &Field, edit: &Edit) -> bool {
        let Some(setting) = field.writes.as_deref() else {
            return false;
        };
        let Some(value) = field.written(edit) else {
            return false;
        };
        self.form.store(app, setting, value)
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

    /// What the page shows, as last built.
    fn shown(&self) -> Rc<Shown> {
        Rc::clone(&self.held)
    }

    /// Build what the page shows from its form as the set stands now, and keep it.
    fn build(&mut self, app: &App) {
        self.held = Rc::new(self.built(app));
    }

    fn built(&self, app: &App) -> Shown {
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

    /// The cursor's place, within the fields shown.
    fn place(&self, shown: &Shown) -> usize {
        self.state.cursor.min(shown.fields.len().saturating_sub(1))
    }

    /// The cell the cursor is on in a row of cells, within the row's cells.
    fn cell_place(&self, field: &Field) -> usize {
        self.state.cell.min(field.cells.len().saturating_sub(1))
    }

    fn cell_field<'a>(&self, shown: &'a Shown) -> Option<&'a Field> {
        let field = shown.fields.get(self.place(shown))?;
        if !field.is_cells() || field.cells.is_empty() {
            return Some(field);
        }
        Some(&field.cells[self.cell_place(field)])
    }

    /// The cursor kept within the fields shown and its row's cells, and what drawing the page settles kept for its keys
    /// and its next drawing.
    fn settle(&mut self, app: &App, width: usize, room: usize) {
        let shown = self.shown();
        let place = self.place(&shown);
        self.state.cursor = place;
        if let Some(field) = shown.fields.get(place) {
            self.state.cell = self.cell_place(field);
        }
        let settled = self.draw(app, width, room).settled;
        if let Some(box_width) = settled.box_width {
            self.state.box_width = box_width;
        }
        if let Some(first_box_row) = settled.first_box_row {
            self.state.first_box_row = first_box_row;
        }
        self.state.stacked_buttons = settled.stacked_buttons;
        self.state.first_line = settled.first_line;
    }

    fn bind(&self, binding: &'static Binding) -> KeyItem {
        KeyItem::of(self.form.class(), binding)
    }

    /// The page's own keys offered on the row under the cursor.
    fn own_keys(&self, app: &App, row: Option<&Field>) -> Vec<KeyItem> {
        let mut keys = Vec::new();
        for offer in self.form.offers() {
            if (offer.on)(&self.form, app, row) {
                keys.push(self.bind(offer.binding));
            }
        }
        keys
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

    /// Rename what the page shows from its Name field, or hand ENTER to the field's own handlers where the page renames
    /// another way.
    fn rename_from_field(&mut self, app: &mut App, name_at: Option<Cursor>) {
        if self.form.rename(app).is_some() {
            return;
        }
        if let Some(at) = name_at {
            self.apply_edit(app, at, Edit::Enter);
        }
    }

    /// What a key makes of a field: a step by the page's own keys for a slot, or what the field's own keys make.
    fn made_of(&self, field: &Field, item: &KeyItem) -> Option<Made> {
        if let Some((less, more)) = self.form.slot_keys() {
            if item.is(more) {
                return Some(Made::Edit(field.adjusted(1)));
            }
            if item.is(less) {
                return Some(Made::Edit(field.adjusted(-1)));
            }
        }
        field.pressed(item)
    }
}

impl<F: Form> Named for FieldPage<F> {
    fn name(&self) -> &'static str {
        self.form.name()
    }

    fn class(&self) -> &'static KeyClass {
        self.form.class()
    }
}

impl<F: Form> Keyed for FieldPage<F> {
    fn lay_out(&mut self, app: &App, screen: Size) {
        self.build(app);
        let room = crate::ui::page::body_room(&*self, app, screen.width, screen.height);
        self.settle(app, screen.width, room);
    }

    fn answered(&mut self, app: &mut App, answer: Answer) {
        self.build(app);
        let Some((at, asking)) = self.asking.take() else {
            return;
        };
        let Some(edit) = asking.edit_of(app, answer) else {
            return;
        };
        // An answer may ask again, as a picker's choice of a number to type does.
        self.apply_edit(app, at, edit);
    }

    fn keys(&self, app: &App) -> Vec<KeyItem> {
        let shown = self.shown();
        let place = self.place(&shown);
        let row = shown.fields.get(place);
        // In Move mode only the keys that carry and drop the row work.
        if self.form.carrying() {
            return self.own_keys(app, row);
        }
        let mut result = vec![self.bind(&Keys::SELECT)];
        if let Some(row) = row {
            if row.is_tab_row() {
                result.push(self.bind(&Keys::ALONG_TABS));
            } else if row.is_cells() {
                result.push(self.bind(&Keys::ALONG_CELLS));
                let cell = row
                    .cells
                    .get(self.state.cell.min(row.cells.len().saturating_sub(1)));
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
            } else if field.enters && field.types_with_space {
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
        if place >= shown.first_button_place() && field.is_some() && !self.state.stacked_buttons {
            result.push(self.bind(&Keys::ALONG_BUTTONS));
        }
        if shown.tab_box().is_some() {
            result.extend(self.box_keys(app, &shown, row));
        }
        // PgUp and PgDn turn the tabs on the row of tabs, as inside the box.
        let on_tabs = shown.box_place() == Some(self.place(&shown));
        if shown.every_field().any(Field::is_heading) && !self.in_box(&shown) && !on_tabs {
            result.push(self.bind(&Keys::SECTION));
        }
        result.extend(self.own_keys(app, row));
        let mut keys = vec![self.bind(&Keys::BACK)];
        keys.extend(result);
        keys
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        self.build(app);
        let shown = self.shown();
        let step = item.step_of(key);
        if self.form.carrying() {
            self.press_page_key(app, self.own_key(&shown, item, key));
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
            let named = |field: &Field| field.kind == Kind::Name;
            if shown.every_field().any(named) {
                let row = shown.fields.iter().position(named);
                let name_at = row.map(|row| Cursor { row, cell: None });
                self.rename_from_field(app, name_at);
            }
        } else if let Some(field) = self.cell_field(&shown).cloned() {
            let pressed = PressedKey {
                field: &field,
                item,
                key,
            };
            self.press_on_field(app, &shown, pressed);
        } else {
            self.press_page_key(app, self.own_key(&shown, item, key));
        }
    }
}

impl<F: Form> Page for FieldPage<F> {
    /// The settings, the buttons and the remarks; the page reports nothing it drew, so the map is empty.
    fn drawn(&self, app: &App, width: usize, height: usize) -> Drawn {
        let mut map = Map::default();
        map.mark_place(&self.cursor_place());
        Drawn {
            lines: self.draw(app, width, height).lines,
            map,
        }
    }

    fn identity(&self) -> &dyn Identity {
        &self.form
    }

    fn identity_mut(&mut self) -> &mut dyn Identity {
        &mut self.form
    }
}
