// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The fields a settings page is made of: a Field is a label, the text of its value, and what
//! [ and ], ENTER and Bksp do there. A field's kind says what most settings are, and works out what a key makes of it: a page
//! is handed that as an Edit to store, so that a setting's behavior is said once, in its kind.

mod keys;

use std::rc::Rc;

use llamatron_model::file::data::Data;
use llamatron_names::characters;
use llamatron_names::units::HALVES;
use llamatron_strings::{labels, legends, marks};

pub(crate) use self::keys::{KeysAt, SlotKeys};
use crate::dialogs::MessageDialog;
use crate::fields::controls::button::ButtonControl;
use crate::fields::controls::cells::CellsControl;
use crate::fields::controls::name::NameControl;
use crate::fields::controls::plain::PlainControl;
use crate::fields::controls::tab_row::TabRowControl;
use crate::fields::controls::table_row::{Caption, TableRowControl};
use crate::fields::controls::Control;
use crate::fields::handlers::{Change, Handled, Handlers, Unhandled};
use crate::fields::question::{Made, Question};
use crate::keybindings::ValueField as ValueKeys;
use crate::ui::app::App;
use crate::ui::keys::KeyItem;
use crate::ui::stepping::offset_place;
use crate::ui::text::{cell_width, centered_start};
use crate::widgets::controls::choice_field::Choice;
use crate::widgets::controls::number_field::{Number, Strides, STEPS_OF_ONE};
use crate::widgets::controls::section_heading::{InsideSet, SectionHeading, StartsOpen};
use crate::widgets::controls::text_field::TypedText;
use crate::widgets::controls::toggle::Toggle;

/// One place of a grid picker: a choice by its place among the options, a column's heading, or a gap.
#[derive(Clone, Debug, PartialEq)]
pub enum GridCell {
    Choice(usize),
    Heading(String),
    Gap,
}

/// What a key did to a field, for its page to store or act on.
#[derive(Clone, Debug, PartialEq)]
pub enum Edit {
    Toggle(bool),
    Number(i64),
    Choice(String),
    Text(String),
    /// The setting left out, Bksp's.
    Clear,
    /// A custom field's [ or ] , by its direction.
    Adjust(i64),
    /// A custom field's or a button's ENTER, or a name's rename.
    Enter,
    /// The values picked together in a picker of several, in its options' order.
    Picked(Vec<String>),
}

/// Why ENTER on a control asks nothing, told in a dialog: its title, and the line under it saying what to do.
#[derive(Clone, Copy)]
pub struct Explained {
    pub title: &'static str,
    pub line: &'static str,
}

impl Explained {
    /// Show the dialog explaining it.
    pub(crate) fn show(&self, app: &mut App) {
        let lines = vec![self.line.to_string()];
        app.show_dialog(Box::new(MessageDialog::new(self.title, lines)));
    }
}

/// What a number field is made of, each value named where the field is made: its label, the number it holds,
/// its ends, the number it starts from where it holds none, and its text where that is not the number.
#[derive(Clone, Debug, Default)]
pub struct NumberField<'a> {
    pub label: &'a str,
    pub number: Option<i64>,
    pub lowest: Option<i64>,
    pub highest: Option<i64>,
    pub start: i64,
    pub shown: Option<String>,
}

/// What a choice field is made of, each value named where the field is made: its label, its choices, the one
/// chosen, and its text where that is not the choice itself.
#[derive(Clone, Debug, Default)]
pub struct ChoiceField<'a> {
    pub label: &'a str,
    pub choices: Vec<String>,
    pub current: &'a str,
    pub shown: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Field {
    pub label: String,
    pub shown_label: Option<String>,
    value: String,
    /// What the field's row is: how it is drawn and what its keys make of it.
    pub(crate) control: Box<dyn Control>,
    pub adjusts: bool,
    pub enters: bool,
    pub enter_what: String,
    pub clears: bool,
    pub clear_what: String,
    pub key_name: String,
    pub cells: Vec<Field>,
    /// Whether the cells step with [ and ], as a drift's two versions do.
    pub stepped_cells: bool,
    /// The setting the field writes, where its page stores it by name, as a drift's cells do.
    pub writes: Option<String>,
    /// What the prompt for a number typed into the field asks, where that is more than its label.
    pub title: Option<String>,
    /// What a row says it does, shown under its table while the cursor is on it, as a Mod Matrix lane's route.
    pub remark: Option<String>,
    /// Whether Space types into it as ENTER does, Space having nothing else to do there.
    pub types_with_space: bool,
    /// Its place in a list of names, where it is one of the list's rows.
    pub list_place: Option<usize>,
    /// Whether it is the last row of a list among the settings, which leaves a blank line after it.
    pub ends_a_list: bool,
    /// What the control does on each of its events.
    pub(crate) handlers: Handlers,
}

/// What a step does at either end of a list of choices: stops there, or goes round to the other end, as a short fixed
/// cycle may.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AtTheEnds {
    Stop,
    GoRound,
}

/// The choices `[` and `]` step through, in order, the place of the current one, and what a step does at the ends.
pub(crate) struct Steps {
    pub(crate) choices: Vec<String>,
    pub(crate) current: usize,
    pub(crate) ends: AtTheEnds,
}

impl Steps {
    /// Choices stepped from the current one, from the first where it is none of them, stopping at both ends.
    pub(crate) fn from(choices: Vec<String>, current: &str) -> Steps {
        let current = choices
            .iter()
            .position(|choice| choice == current)
            .unwrap_or(0);
        Steps {
            choices,
            current,
            ends: AtTheEnds::Stop,
        }
    }

    /// The choices a picker of choices offers, from the one it opens on, stopping at both ends; none for an edit that is
    /// no picker of choices.
    pub(crate) fn of_picker(asked: Question) -> Option<Steps> {
        let Question::Choice {
            picks, opens_on, ..
        } = asked
        else {
            return None;
        };
        Some(Steps {
            choices: picks.into_iter().map(|pick| pick.value).collect(),
            current: opens_on,
            ends: AtTheEnds::Stop,
        })
    }

    /// The choice a signed count of places from the current one; none where there are no choices.
    pub(crate) fn stepped(&self, offset: i64) -> Option<String> {
        let count = self.choices.len();
        let place = match self.ends {
            AtTheEnds::Stop => offset_place(self.current, count, offset),
            AtTheEnds::GoRound => {
                (self.current as i64 + offset).rem_euclid(count.max(1) as i64) as usize
            }
        };
        self.choices.get(place).cloned()
    }
}

/// The next value in a list, starting from the middle where the current one isn't there, stopping at both ends.
pub fn stepped(values: &[String], current: &str, offset: i64) -> String {
    let place = values
        .iter()
        .position(|value| value == current)
        .unwrap_or(values.len() / HALVES) as i64;
    values[(place + offset).clamp(0, values.len() as i64 - 1) as usize].clone()
}

impl Field {
    /// A field of a control, with a label and a value, that no key does anything to yet.
    fn plain(label: &str, value: &str, control: Box<dyn Control>) -> Field {
        Field {
            label: label.to_string(),
            shown_label: None,
            value: value.to_string(),
            control,
            adjusts: false,
            enters: false,
            enter_what: legends::What::EDIT.to_string(),
            clears: false,
            clear_what: legends::What::CLEAR.to_string(),
            key_name: String::new(),
            cells: Vec::new(),
            stepped_cells: false,
            writes: None,
            title: None,
            remark: None,
            types_with_space: false,
            list_place: None,
            ends_a_list: false,
            handlers: Handlers::default(),
        }
    }

    /// The control with what ENTER or Space does on it, a button or a toggle.
    pub(crate) fn on_press(mut self, handler: impl Fn(&mut App) + 'static) -> Field {
        self.handlers.press = Some(Rc::new(handler));
        self
    }

    /// The control with what a value stepped, typed or chosen does.
    pub(crate) fn on_change(mut self, handler: impl Fn(&mut App, &Change) + 'static) -> Field {
        self.handlers.change = Some(Rc::new(handler));
        self
    }

    /// The control with what Bksp does.
    pub(crate) fn on_clear(mut self, handler: impl Fn(&mut App) + 'static) -> Field {
        self.handlers.clear = Some(Rc::new(handler));
        self
    }

    /// The control with what ENTER opens: a prompt, a picker or another page.
    pub(crate) fn on_open(mut self, handler: impl Fn(&mut App) + 'static) -> Field {
        self.handlers.open = Some(Rc::new(handler));
        self
    }

    /// The control with what ENTER asks for, a picker or a prompt: the page asks it, and the answer comes back to the
    /// control's change handler.
    pub(crate) fn asks(mut self, asked: impl Fn(&App) -> Question + 'static) -> Field {
        self.handlers.asks = Some(Rc::new(move |app| Ok(asked(app))));
        self
    }

    /// The control with a picker of choices as what ENTER asks for, which `[` and `]` also step through, stopping at
    /// both ends: the answer and each step come back to the control's change handler as the choice.
    pub(crate) fn asks_and_steps(self, asked: impl Fn(&App) -> Question + 'static) -> Field {
        let asked = Rc::new(asked);
        let stepping = asked.clone();
        let mut field = self.asks(move |app| asked(app));
        field.handlers.step = Some(Rc::new(move |app, offset| {
            Steps::of_picker(stepping(app))?.stepped(offset)
        }));
        field
    }

    /// The control with the choices `[` and `]` step through, worked out from the set as each step is taken; each step
    /// comes back to the control's change handler as the choice.
    pub(crate) fn steps_through(mut self, steps: impl Fn(&App) -> Steps + 'static) -> Field {
        self.handlers.step = Some(Rc::new(move |app, offset| steps(app).stepped(offset)));
        self
    }

    /// The control with what ENTER asks for, or the refusal saying why nothing can be asked, such as a picker of a list
    /// the set has nothing in.
    pub(crate) fn asks_unless(
        mut self,
        asked: impl Fn(&App) -> Result<Question, &'static str> + 'static,
    ) -> Field {
        self.handlers.asks = Some(Rc::new(asked));
        self
    }

    /// A field whose keys the page says itself.
    pub fn custom(label: &str, value: &str) -> Field {
        Field::plain(label, value, Box::new(PlainControl))
    }

    pub fn toggle(label: &str, on: bool) -> Field {
        let toggle = Toggle { on };
        let mut field = Field::plain(label, toggle.shown(), Box::new(toggle));
        field.enters = true;
        field.enter_what = legends::What::TOGGLE.to_string();
        field
    }

    pub fn name(value: &str) -> Field {
        let mut field = Field::plain(labels::MSG_NAME_LABEL, value, Box::new(NameControl));
        field.enters = true;
        field.enter_what = legends::What::RENAME.to_string();
        field
    }

    /// A whole number between two ends, either of which may be None; shown is its text where that isn't the number.
    pub fn number(made: NumberField<'_>) -> Field {
        let NumberField {
            label,
            number,
            lowest,
            highest,
            start,
            shown,
        } = made;
        let held = Number {
            number,
            lowest,
            highest,
            start,
            strides: STEPS_OF_ONE,
        };
        let value = shown.unwrap_or_else(|| held.shown());
        let mut field = Field::plain(label, &value, Box::new(held));
        field.adjusts = true;
        field.enters = true;
        field
    }

    /// The field, a number, stepped by [ and ] by strides that grow with the number it holds.
    pub fn with_strides(mut self, steps: Strides) -> Field {
        self.control.set_strides(steps);
        self
    }

    /// One of a fixed list of choices, shown as its text where given.
    pub fn choice(made: ChoiceField<'_>) -> Field {
        let ChoiceField {
            label,
            choices,
            current,
            shown,
        } = made;
        let value = shown.unwrap_or_else(|| current.to_string());
        let choice = Choice {
            choices,
            current: current.to_string(),
            names: None,
            picked: None,
        };
        let mut field = Field::plain(label, &value, Box::new(choice));
        field.adjusts = true;
        field.enters = true;
        field.enter_what = legends::What::CHOOSE.to_string();
        field
    }

    /// A line of text; a blank one shows (none), and Bksp blanks it.
    pub fn text(label: &str, current: &str, blank: &str) -> Field {
        let typed = TypedText {
            current: current.to_string(),
            blank: blank.to_string(),
        };
        let value = typed.shown().to_string();
        let mut field = Field::plain(label, &value, Box::new(typed));
        field.enters = true;
        field.clears = true;
        field.clear_what = marks::MSG_NONE_SHOWN.to_string();
        field
    }

    /// A row that acts on ENTER, showing the key it stands for.
    pub fn button(label: &str, key_name: &str, enter_what: &str) -> Field {
        let mut field = Field::plain(label, "", Box::new(ButtonControl));
        field.enters = true;
        field.key_name = key_name.to_string();
        field.enter_what = enter_what.to_string();
        field
    }

    /// A button that shows one of two faces, its name centered in the room of the wider name, so that it never changes
    /// its width as it changes its name.
    pub fn button_of_two_faces(key_name: &str, shown: &ButtonFace, other: &ButtonFace) -> Field {
        let room = cell_width(shown.name).max(cell_width(other.name));
        let label = centered_in(shown.name, room);
        Field::button(&label, key_name, shown.enter_what)
    }

    /// A section's heading, closed until opened, marked where a value inside is set.
    pub fn heading(label: &str, is_set: bool) -> Field {
        let heading = SectionHeading {
            name: label.to_string(),
            starts_open: StartsOpen::No,
            inside: if is_set {
                InsideSet::Yes
            } else {
                InsideSet::No
            },
            said: None,
        };
        let mut field = Field::plain(label, "", Box::new(heading));
        field.enters = true;
        field
    }

    /// The row of tabs, where the cursor stops.
    pub fn tab_row(label: &str) -> Field {
        Field::plain(label, "", Box::new(TabRowControl))
    }

    /// A row of settings side by side under one label.
    pub fn cells(label: &str, cells: Vec<Field>) -> Field {
        let value = cells
            .iter()
            .map(|cell| cell.value.clone())
            .collect::<Vec<_>>()
            .join(marks::MSG_CELLS_GAP);
        let mut field = Field::plain(label, &value, Box::new(CellsControl));
        field.cells = cells;
        field
    }

    /// The field stepped with [ and ] and never typed, ENTER doing nothing on it.
    pub fn steps_only(mut self) -> Field {
        self.enters = false;
        self
    }

    /// A row of cells whose cell under the cursor [ and ] step, as a drift's two versions of a value.
    pub fn stepped(mut self) -> Field {
        self.stepped_cells = true;
        self
    }

    /// A row of a table of settings, each cell as wide as its column, and the table's first row with its caption above.
    pub fn table_row(mut self, widths: Vec<usize>, caption: Option<Caption>) -> Field {
        self.stepped_cells = true;
        self.control = Box::new(TableRowControl { widths, caption });
        self
    }

    /// The field with a control of its page's own, as the Draws page's strip of slots is.
    pub(crate) fn drawn_as(mut self, control: impl Control + 'static) -> Field {
        self.control = Box::new(control);
        self
    }

    /// The row with what it says it does, shown under its table while the cursor is on it.
    pub fn with_remark(mut self, remark: &str) -> Field {
        self.remark = Some(remark.to_string());
        self
    }

    /// Whether the field is a row of a table of settings.
    pub fn is_table_row(&self) -> bool {
        self.control.is_table_row()
    }

    pub fn with_clear(mut self, what: &str) -> Field {
        self.clears = true;
        self.clear_what = what.to_string();
        self
    }

    pub fn with_enter(mut self, what: &str) -> Field {
        self.enters = true;
        self.enter_what = what.to_string();
        self
    }

    /// The field with the names its picker shows for its choices, where they are not the choices themselves; a field
    /// that is no choice is left as it is.
    pub fn with_names(mut self, names: Vec<String>) -> Field {
        self.control.set_names(names);
        self
    }

    pub fn with_adjust(mut self) -> Field {
        self.adjusts = true;
        self
    }

    /// The field with a prompt's title of its own.
    pub fn titled(mut self, title: &str) -> Field {
        self.title = Some(title.to_string());
        self
    }

    pub fn writing(mut self, setting: &str) -> Field {
        self.writes = Some(setting.to_string());
        self
    }

    /// The value an edit of a field that names its setting writes, None taking the setting out of the file, or None where
    /// the edit writes nothing so: a number or a toggle as it is, a choice as its text but the first choice, which stands for
    /// the setting left out.
    pub fn written(&self, edit: &Edit) -> Option<Option<Data>> {
        self.control.written(edit)
    }

    /// The choices the field steps through, where it is a choice.
    pub fn choices(&self) -> Vec<String> {
        self.control.choices()
    }

    /// The names the field's picker shows for its choices, where they are not the choices themselves.
    pub fn names(&self) -> Vec<String> {
        self.control.names()
    }

    /// Hand an edit to the handler for its event, or hand it back where the field has none.
    pub(crate) fn handle(&self, app: &mut App, edit: Edit) -> Result<Handled, Unhandled> {
        self.handlers.handle(app, self.control.as_ref(), edit)
    }

    pub fn with_shown_label(mut self, label: &str) -> Field {
        self.shown_label = Some(label.to_string());
        self
    }

    pub fn is_button(&self) -> bool {
        self.control.is_button()
    }

    pub fn is_heading(&self) -> bool {
        self.control.is_heading()
    }

    /// Whether the field is its owner's name, which ENTER renames.
    pub fn is_name(&self) -> bool {
        self.control.is_name()
    }

    /// Whether the field is a heading whose section is open until closed.
    pub fn starts_open(&self) -> bool {
        self.control.starts_open()
    }

    pub fn is_tab_row(&self) -> bool {
        self.control.is_tab_row()
    }

    pub fn is_cells(&self) -> bool {
        !self.cells.is_empty() || self.control.is_cells()
    }

    pub fn is_toggle(&self) -> bool {
        self.control.turns_over()
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    /// The field shown at least as wide as width, so that a column of cells of different widths lines up.
    pub fn padded_to(mut self, width: usize) -> Field {
        self.value = format!("{:<width$}", self.value);
        self
    }

    /// Which of the lines the field draws holds the cursor.
    pub fn selected_line(&self) -> usize {
        self.control.cursor_line()
    }

    /// Whether a blank line may follow the field.
    pub fn may_leave_a_gap(&self) -> bool {
        self.control.may_leave_a_gap()
    }

    /// The label as drawn: its shown label where it has one, and a heading's after its open or closed mark.
    pub fn drawn_label(&self, open: bool) -> String {
        self.control.label(self, open)
    }

    /// What [ or ] makes of the field: its widget's step, or the page's own where it has none.
    pub fn adjusted(&self, offset: i64) -> Edit {
        self.control.adjusted(offset)
    }

    /// What ENTER (or Space on a toggle) makes of the field: its widget's answer, a number's prompt titled by the
    /// field's own title where it has one.
    pub fn entered(&self) -> Made {
        self.control.entered(self)
    }

    /// What Bksp makes of the field.
    pub fn cleared(&self) -> Edit {
        self.control.cleared()
    }

    /// What a value field's key makes of the field, by its binding: [ and ] step it, ENTER, or Space on a toggle, types,
    /// chooses or turns it over, and Bksp gives it back; any other key is none of the field's.
    pub fn pressed(&self, item: &KeyItem) -> Option<Made> {
        let step_up = 1;
        let step_down = -1;
        if item.is(&ValueKeys::MORE) {
            return Some(Made::Edit(self.adjusted(step_up)));
        }
        if item.is(&ValueKeys::LESS) {
            return Some(Made::Edit(self.adjusted(step_down)));
        }
        if item.is(&ValueKeys::TOGGLE) || item.is(&ValueKeys::ENTER) {
            return Some(self.entered());
        }
        if item.is(&ValueKeys::CLEAR) {
            return Some(Made::Edit(self.cleared()));
        }
        None
    }
}

/// One face of a button of two faces: the name it shows and what ENTER does then, as the legend says it.
pub struct ButtonFace {
    pub name: &'static str,
    pub enter_what: &'static str,
}

/// A name centered in a room of cells, the odd cell after it.
fn centered_in(name: &str, room: usize) -> String {
    let before = centered_start(room, cell_width(name));
    let after = room.saturating_sub(before + cell_width(name));
    format!(
        "{}{name}{}",
        characters::SPACE.to_string().repeat(before),
        characters::SPACE.to_string().repeat(after)
    )
}

#[cfg(test)]
mod tests;
