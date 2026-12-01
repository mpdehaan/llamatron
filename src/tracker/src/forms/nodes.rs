// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The fields a settings page is made of: a Field is a label, the text of its value, and what
//! [ and ], ENTER and Bksp do there. A field's kind says what most settings are, and works out what a key makes of it: a page
//! is handed that as an Edit to store, by the field's id, so that a setting's behavior is said once, in its kind.

use std::rc::Rc;

use llamatron_names::characters;
use llamatron_names::units::HALVES;
use llamatron_strings::{labels, legends, marks};

use crate::dialogs::MessageDialog;
use crate::forms::handlers::{Change, Handlers};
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

/// The line of a strip's six its values stand on, under its top edge, numbers and rule.
const STRIP_VALUES_LINE: usize = 4;

/// How the tracker draws a field.
#[derive(Clone, Debug, PartialEq)]
pub enum Drawn {
    SettingLine,
    Button,
    Heading,
    Cells,
    TableRow {
        widths: Vec<usize>,
    },
    CaptionedTableRow {
        widths: Vec<usize>,
        caption: String,
        headings: Vec<String>,
    },
    Strip {
        lit: Option<usize>,
    },
    TabRow,
    /// A line of a table of statements, the first drawing the grid's top edge and the last its bottom edge.
    StatementRow {
        first: bool,
        last: bool,
    },
}

/// What a field's value is, the widget that says what its keys do.
#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// What the page says of each key, its own actions by the field's id.
    Custom,
    Toggle(Toggle),
    Name,
    Number(Number),
    Choice(Choice),
    Text(TypedText),
    Button,
    Heading(SectionHeading),
}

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
    /// A number to type, a choice to pick or text to type, which a dialog asks.
    AskNumber {
        title: String,
        value: i64,
        lowest: Option<i64>,
        highest: Option<i64>,
    },
    AskChoice {
        title: String,
        options: Vec<String>,
        current: usize,
        choices: Vec<String>,
    },
    AskText {
        title: String,
        value: String,
    },
    /// A choice to pick from a grid, on pages each named or not, with what each choice is said under it where details
    /// are given.
    AskGrid {
        title: String,
        options: Vec<String>,
        current: usize,
        choices: Vec<String>,
        pages: Vec<(Option<String>, Vec<Vec<GridCell>>)>,
        details: Option<Vec<String>>,
    },
    /// A sound to pick from groups, each opening a flyout of its sounds, after rows of their own at the top; each sound a
    /// label and the value it answers with, current the value the dialog opens on.
    AskSound {
        title: String,
        top: Vec<(String, usize)>,
        groups: Vec<(String, Vec<(String, usize)>)>,
        current: usize,
    },
    /// Several choices to pick together, each on or off: the values, the names they are shown by, and the values
    /// picked when it opens.
    AskMany {
        title: String,
        options: Vec<String>,
        names: Vec<String>,
        picked: Vec<String>,
    },
    /// The values picked together, in the options' order.
    Picked(Vec<String>),
    /// A choice to pick from groups under headings: the headings' places among the options are never chosen.
    AskGrouped {
        title: String,
        options: Vec<String>,
        current: usize,
        choices: Vec<String>,
        headings: Vec<usize>,
    },
}

/// Why ENTER on a control asks nothing, told in a dialog: its title, and the line under it saying what to do.
pub(crate) struct Explained {
    pub(crate) title: &'static str,
    pub(crate) line: &'static str,
}

impl Explained {
    /// Show the dialog explaining it.
    fn show(&self, app: &mut App) {
        let lines = vec![self.line.to_string()];
        app.show_dialog(Box::new(MessageDialog::new(self.title, lines)));
    }
}

impl Edit {
    /// The picker of a choice: its title, the options shown, the values they write, and the current value, which the
    /// picker opens on, or the first where the value is none of them.
    pub(crate) fn choice_on(
        title: &str,
        options: Vec<String>,
        choices: Vec<String>,
        current: &str,
    ) -> Edit {
        let place = choices
            .iter()
            .position(|choice| choice == current)
            .unwrap_or(0);
        Edit::AskChoice {
            title: title.to_string(),
            options,
            current: place,
            choices,
        }
    }
}

/// What a number field is made of, each value named where the field is made: its id and label, the number it holds,
/// its ends, the number it starts from where it holds none, and its text where that is not the number.
#[derive(Clone, Debug, Default)]
pub struct NumberField<'a> {
    pub id: usize,
    pub label: &'a str,
    pub number: Option<i64>,
    pub lowest: Option<i64>,
    pub highest: Option<i64>,
    pub start: i64,
    pub shown: Option<String>,
}

/// What a choice field is made of, each value named where the field is made: its id and label, its choices, the one
/// chosen, and its text where that is not the choice itself.
#[derive(Clone, Debug, Default)]
pub struct ChoiceField<'a> {
    pub id: usize,
    pub label: &'a str,
    pub choices: Vec<String>,
    pub current: &'a str,
    pub shown: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Field {
    pub id: usize,
    pub label: String,
    pub shown_label: Option<String>,
    value: String,
    pub kind: Kind,
    pub drawn: Drawn,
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
    /// What the control does on each of its events.
    pub(crate) handlers: Handlers,
}

/// The field of an id among fields, or among the cells of a row of them.
pub(crate) fn find_field(fields: &[Field], id: usize) -> Option<&Field> {
    for field in fields {
        if field.id == id {
            return Some(field);
        }
        if let Some(cell) = field.cells.iter().find(|cell| cell.id == id) {
            return Some(cell);
        }
    }
    None
}

/// What a step does at either end of a list of choices: stops there, or goes round to the other end, as a short fixed
/// cycle may.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AtTheEnds {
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
    fn of_picker(asked: Edit) -> Option<Steps> {
        let Edit::AskChoice {
            current, choices, ..
        } = asked
        else {
            return None;
        };
        Some(Steps {
            choices,
            current,
            ends: AtTheEnds::Stop,
        })
    }

    /// The choice a signed count of places from the current one; none where there are no choices.
    fn stepped(&self, offset: i64) -> Option<String> {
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
    fn plain(id: usize, label: &str, value: &str, kind: Kind) -> Field {
        Field {
            id,
            label: label.to_string(),
            shown_label: None,
            value: value.to_string(),
            kind,
            drawn: Drawn::SettingLine,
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

    /// The control with what ENTER asks for, a picker or a prompt, as the edit that asks it: the page asks it, and the
    /// answer comes back to the control's change handler.
    pub(crate) fn asks(self, asked: impl Fn(&App) -> Edit + 'static) -> Field {
        self.on_open(move |app| app.asking = Some(asked(app)))
    }

    /// The control with a picker of choices as what ENTER asks for, which `[` and `]` also step through, stopping at
    /// both ends: the answer and each step come back to the control's change handler as the choice.
    pub(crate) fn asks_and_steps(self, asked: impl Fn(&App) -> Edit + 'static) -> Field {
        let asked = Rc::new(asked);
        let stepping = asked.clone();
        let mut field = self.on_open(move |app| app.asking = Some(asked(app)));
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
        self,
        asked: impl Fn(&App) -> Result<Edit, &'static str> + 'static,
    ) -> Field {
        self.on_open(move |app| match asked(app) {
            Ok(edit) => app.asking = Some(edit),
            Err(refusal) => app.refuse(refusal),
        })
    }

    /// The control with what ENTER asks for, or the dialog explaining why nothing can be asked where that must not be
    /// missed, such as a picker of the song's other tracks in a song of one track.
    pub(crate) fn asks_or_explains(
        self,
        asked: impl Fn(&App) -> Result<Edit, Explained> + 'static,
    ) -> Field {
        self.on_open(move |app| match asked(app) {
            Ok(edit) => app.asking = Some(edit),
            Err(explained) => explained.show(app),
        })
    }

    /// A field whose keys the page says itself, by its id.
    pub fn custom(id: usize, label: &str, value: &str) -> Field {
        Field::plain(id, label, value, Kind::Custom)
    }

    pub fn toggle(id: usize, label: &str, on: bool) -> Field {
        let toggle = Toggle { on };
        let mut field = Field::plain(id, label, toggle.shown(), Kind::Toggle(toggle));
        field.enters = true;
        field.enter_what = legends::What::TOGGLE.to_string();
        field
    }

    pub fn name(id: usize, value: &str) -> Field {
        let mut field = Field::plain(id, labels::MSG_NAME_LABEL, value, Kind::Name);
        field.enters = true;
        field.enter_what = legends::What::RENAME.to_string();
        field
    }

    /// A whole number between two ends, either of which may be None; shown is its text where that isn't the number.
    pub fn number(made: NumberField<'_>) -> Field {
        let NumberField {
            id,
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
        let mut field = Field::plain(id, label, &value, Kind::Number(held));
        field.adjusts = true;
        field.enters = true;
        field
    }

    /// The field, a number, stepped by [ and ] by strides that grow with the number it holds.
    pub fn with_strides(mut self, steps: Strides) -> Field {
        if let Kind::Number(number) = &mut self.kind {
            number.strides = steps;
        }
        self
    }

    /// One of a fixed list of choices, shown as its text where given.
    pub fn choice(made: ChoiceField<'_>) -> Field {
        let ChoiceField {
            id,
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
        let mut field = Field::plain(id, label, &value, Kind::Choice(choice));
        field.adjusts = true;
        field.enters = true;
        field.enter_what = legends::What::CHOOSE.to_string();
        field
    }

    /// A line of text; a blank one shows (none), and Bksp blanks it.
    pub fn text(id: usize, label: &str, current: &str, blank: &str) -> Field {
        let typed = TypedText {
            current: current.to_string(),
            blank: blank.to_string(),
        };
        let value = typed.shown().to_string();
        let mut field = Field::plain(id, label, &value, Kind::Text(typed));
        field.enters = true;
        field.clears = true;
        field.clear_what = marks::MSG_NONE_SHOWN.to_string();
        field
    }

    /// A row that acts on ENTER, showing the key it stands for.
    pub fn button(id: usize, label: &str, key_name: &str, enter_what: &str) -> Field {
        let mut field = Field::plain(id, label, "", Kind::Button);
        field.drawn = Drawn::Button;
        field.enters = true;
        field.key_name = key_name.to_string();
        field.enter_what = enter_what.to_string();
        field
    }

    /// A button that shows one of two faces, its name centered in the room of the wider name, so that it never changes
    /// its width as it changes its name.
    pub fn button_of_two_faces(
        id: usize,
        key_name: &str,
        shown: &ButtonFace,
        other: &ButtonFace,
    ) -> Field {
        let room = cell_width(shown.name).max(cell_width(other.name));
        let label = centered_in(shown.name, room);
        Field::button(id, &label, key_name, shown.enter_what)
    }

    /// A section's heading, closed until opened, marked where a value inside is set.
    pub fn heading(id: usize, label: &str, is_set: bool) -> Field {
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
        let mut field = Field::plain(id, label, "", Kind::Heading(heading));
        field.drawn = Drawn::Heading;
        field.enters = true;
        field
    }

    /// The row of tabs, where the cursor stops.
    pub fn tab_row(label: &str) -> Field {
        let mut field = Field::plain(usize::MAX, label, "", Kind::Custom);
        field.drawn = Drawn::TabRow;
        field
    }

    /// A row of settings side by side under one label.
    pub fn cells(id: usize, label: &str, cells: Vec<Field>) -> Field {
        let value = cells
            .iter()
            .map(|cell| cell.value.clone())
            .collect::<Vec<_>>()
            .join(marks::MSG_CELLS_GAP);
        let mut field = Field::plain(id, label, &value, Kind::Custom);
        field.drawn = Drawn::Cells;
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
    pub fn table_row(
        mut self,
        widths: Vec<usize>,
        caption: Option<(String, Vec<String>)>,
    ) -> Field {
        self.stepped_cells = true;
        self.drawn = match caption {
            None => Drawn::TableRow { widths },
            Some((caption, headings)) => Drawn::CaptionedTableRow {
                widths,
                caption,
                headings,
            },
        };
        self
    }

    /// The row with what it says it does, shown under its table while the cursor is on it.
    pub fn with_remark(mut self, remark: &str) -> Field {
        self.remark = Some(remark.to_string());
        self
    }

    /// Whether the field is a row of a table of settings.
    pub fn is_table_row(&self) -> bool {
        matches!(
            self.drawn,
            Drawn::TableRow { .. } | Drawn::CaptionedTableRow { .. }
        )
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
        if let Kind::Choice(choice) = &mut self.kind {
            choice.names = Some(names);
        }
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
    pub fn written(&self, edit: &Edit) -> Option<Option<llamatron_model::file::data::Data>> {
        use llamatron_model::file::data::Data;
        match (edit, &self.kind) {
            (Edit::Number(number), _) => Some(Some(Data::whole(*number))),
            (Edit::Toggle(on), _) => Some(Some(Data::Bool(*on))),
            (Edit::Choice(chosen), Kind::Choice(choice)) => {
                Some((choice.choices.first() != Some(chosen)).then(|| Data::text(chosen)))
            }
            (Edit::Clear, _) => Some(None),
            _ => None,
        }
    }

    /// The field of an id, this one or one of its cells.
    pub fn find(&self, id: usize) -> Option<&Field> {
        if self.id == id {
            return Some(self);
        }
        self.cells.iter().find_map(|cell| cell.find(id))
    }

    pub fn with_shown_label(mut self, label: &str) -> Field {
        self.shown_label = Some(label.to_string());
        self
    }

    pub fn is_button(&self) -> bool {
        self.kind == Kind::Button
    }

    pub fn is_heading(&self) -> bool {
        matches!(self.kind, Kind::Heading { .. })
    }

    pub fn is_tab_row(&self) -> bool {
        self.drawn == Drawn::TabRow
    }

    pub fn is_cells(&self) -> bool {
        !self.cells.is_empty()
            || matches!(
                self.drawn,
                Drawn::Cells
                    | Drawn::TableRow { .. }
                    | Drawn::CaptionedTableRow { .. }
                    | Drawn::Strip { .. }
            )
    }

    pub fn is_toggle(&self) -> bool {
        matches!(self.kind, Kind::Toggle(_) | Kind::Heading(_))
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
        match self.drawn {
            Drawn::Button => 1,
            Drawn::CaptionedTableRow { .. } => 1,
            Drawn::Strip { .. } => STRIP_VALUES_LINE,
            Drawn::StatementRow { first: true, .. } => 1,
            _ => 0,
        }
    }

    /// Whether a blank line may follow the field.
    pub fn may_leave_a_gap(&self) -> bool {
        !matches!(
            self.drawn,
            Drawn::Heading
                | Drawn::Cells
                | Drawn::TableRow { .. }
                | Drawn::CaptionedTableRow { .. }
                | Drawn::Strip { .. }
                | Drawn::StatementRow { .. }
        )
    }

    /// The label as drawn: its shown label where it has one, and a heading's after its open or closed mark.
    pub fn drawn_label(&self, open: bool) -> String {
        if let Kind::Heading(heading) = &self.kind {
            return heading.drawn_label(open);
        }
        self.shown_label
            .clone()
            .unwrap_or_else(|| self.label.clone())
    }

    /// What [ or ] makes of the field: its widget's step, or the page's own where it has none.
    pub fn adjusted(&self, offset: i64) -> Edit {
        match &self.kind {
            Kind::Number(number) => number.adjusted(offset),
            Kind::Choice(choice) => choice.adjusted(offset),
            _ => Edit::Adjust(offset),
        }
    }

    /// What ENTER (or Space on a toggle) makes of the field: its widget's answer, a number's prompt titled by the
    /// field's own title where it has one.
    pub fn entered(&self) -> Edit {
        match &self.kind {
            Kind::Toggle(toggle) => toggle.entered(),
            Kind::Number(number) => {
                let title = self.title.as_deref().unwrap_or(&self.label);
                number.entered(title)
            }
            Kind::Choice(choice) => choice.entered(&self.label),
            Kind::Text(typed) => typed.entered(&self.label),
            _ => Edit::Enter,
        }
    }

    /// What Bksp makes of the field.
    pub fn cleared(&self) -> Edit {
        match &self.kind {
            Kind::Text(typed) => typed.cleared(),
            _ => Edit::Clear,
        }
    }

    /// What a value field's key makes of the field, by its binding: [ and ] step it, ENTER, or Space on a toggle, types,
    /// chooses or turns it over, and Bksp gives it back; any other key is none of the field's.
    pub fn pressed(&self, item: &KeyItem) -> Option<Edit> {
        let step_up = 1;
        let step_down = -1;
        if item.is(&ValueKeys::MORE) {
            return Some(self.adjusted(step_up));
        }
        if item.is(&ValueKeys::LESS) {
            return Some(self.adjusted(step_down));
        }
        if item.is(&ValueKeys::TOGGLE) || item.is(&ValueKeys::ENTER) {
            return Some(self.entered());
        }
        if item.is(&ValueKeys::CLEAR) {
            return Some(self.cleared());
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
mod tests {
    use super::*;

    /// A button's two faces, the shorter first.
    const SHORT: ButtonFace = ButtonFace {
        name: labels::MSG_STOP_LISTENING_LABEL,
        enter_what: legends::MSG_STOP_LISTENING_WHAT,
    };
    const LONG: ButtonFace = ButtonFace {
        name: labels::MSG_LISTEN_LABEL,
        enter_what: legends::MSG_LISTEN_WHAT,
    };

    #[test]
    fn a_button_of_two_faces_keeps_its_width_whichever_it_shows() {
        let id = 0;
        let short = Field::button_of_two_faces(id, legends::KeyName::L, &SHORT, &LONG);
        let long = Field::button_of_two_faces(id, legends::KeyName::L, &LONG, &SHORT);
        assert_eq!(cell_width(&short.label), cell_width(&long.label));
        assert_eq!(short.label.trim(), SHORT.name);
        assert_eq!(short.enter_what, SHORT.enter_what);
    }
}
