// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The fields a settings page is made of: a Field is a label, the text of its value, and what
//! [ and ], ENTER and Bksp do there. A field's kind says what most settings are, and works out what a key makes of it: a page
//! is handed that as an Edit to store, by the field's id, so that a setting's behavior is said once, in its kind.

use llamatron_names::{characters, fill};
use llamatron_strings::{labels, legends, marks, named};

use crate::text::{cell_width, centered_start};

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

/// What a field's value is, which says what its keys do.
/// How far [ and ] step a number field, by the number it holds below each bound, and past the last.
pub type Strides = (&'static [(i64, i64)], i64);
/// A step of one, whatever the number.
pub const STEPS_OF_ONE: Strides = (&[], 1);

/// How far a field of strides steps from a number.
fn stride(strides: Strides, number: i64) -> i64 {
    let (bounds, longest) = strides;
    if bounds.is_empty() {
        return longest;
    }
    bounds
        .iter()
        .find(|(below, _)| number < *below)
        .map_or(longest, |(_, stride)| *stride)
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// What the page says of each key, its own actions by the field's id.
    Custom,
    Toggle {
        on: bool,
    },
    Name,
    Number {
        number: Option<i64>,
        lowest: Option<i64>,
        highest: Option<i64>,
        start: i64,
        /// How far [ and ] step it from the number it holds, growing as it grows on a gauge of times or hertz.
        strides: Strides,
    },
    Choice {
        choices: Vec<String>,
        current: String,
        names: Option<Vec<String>>,
        picked: Option<String>,
    },
    Text {
        current: String,
        blank: String,
    },
    Button,
    Heading {
        starts_open: bool,
    },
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
    /// A choice to pick from groups under headings: the headings' places among the options are never chosen.
    AskGrouped {
        title: String,
        options: Vec<String>,
        current: usize,
        choices: Vec<String>,
        headings: Vec<usize>,
    },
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
    /// A heading's mark of something set inside, or what it says in its place.
    pub said: Option<String>,
    pub is_set: bool,
    pub cells: Vec<Field>,
    /// Whether the cells step with [ and ], as a drift's two versions do.
    pub stepped_cells: bool,
    /// The setting the field writes, where its page stores it by name, as a drift's cells do.
    pub writes: Option<String>,
    /// What the prompt for a number typed into the field asks, where that is more than its label.
    pub title: Option<String>,
    /// What a row says it does, shown under its table while the cursor is on it, as a Mod Matrix lane's route.
    pub remark: Option<String>,
}

/// The next value in a list, starting from the middle where the current one isn't there, stopping at both ends.
pub fn stepped(values: &[String], current: &str, offset: i64) -> String {
    let place = values
        .iter()
        .position(|value| value == current)
        .unwrap_or(values.len() / crate::text::HALVES) as i64;
    values[(place + offset).clamp(0, values.len() as i64 - 1) as usize].clone()
}

pub fn within(number: i64, lowest: Option<i64>, highest: Option<i64>) -> i64 {
    let number = lowest.map_or(number, |low| number.max(low));
    highest.map_or(number, |high| number.min(high))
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
            said: None,
            is_set: false,
            cells: Vec::new(),
            stepped_cells: false,
            writes: None,
            title: None,
            remark: None,
        }
    }

    /// A field whose keys the page says itself, by its id.
    pub fn custom(id: usize, label: &str, value: &str) -> Field {
        Field::plain(id, label, value, Kind::Custom)
    }

    pub fn toggle(id: usize, label: &str, on: bool) -> Field {
        let mut field = Field::plain(
            id,
            label,
            if on {
                marks::MSG_TOGGLE_ON
            } else {
                marks::MSG_FIELD_TOGGLE_OFF
            },
            Kind::Toggle { on },
        );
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
        let value = shown.unwrap_or_else(|| number.unwrap_or(start).to_string());
        let mut field = Field::plain(
            id,
            label,
            &value,
            Kind::Number {
                number,
                lowest,
                highest,
                start,
                strides: STEPS_OF_ONE,
            },
        );
        field.adjusts = true;
        field.enters = true;
        field
    }

    /// The field, a number, stepped by [ and ] by strides that grow with the number it holds.
    pub fn with_strides(mut self, steps: Strides) -> Field {
        if let Kind::Number { strides, .. } = &mut self.kind {
            *strides = steps;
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
        let mut field = Field::plain(
            id,
            label,
            &value,
            Kind::Choice {
                choices,
                current: current.to_string(),
                names: None,
                picked: None,
            },
        );
        field.adjusts = true;
        field.enters = true;
        field.enter_what = legends::What::CHOOSE.to_string();
        field
    }

    /// A line of text; a blank one shows (none), and Bksp blanks it.
    pub fn text(id: usize, label: &str, current: &str, blank: &str) -> Field {
        let value = if current.is_empty() {
            marks::MSG_NONE_SHOWN
        } else {
            current
        };
        let mut field = Field::plain(
            id,
            label,
            value,
            Kind::Text {
                current: current.to_string(),
                blank: blank.to_string(),
            },
        );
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

    /// A section's heading; said is what it shows after its name in place of the mark of a value inside.
    pub fn heading(
        id: usize,
        label: &str,
        is_set: bool,
        said: Option<String>,
        starts_open: bool,
    ) -> Field {
        let mut field = Field::plain(id, label, "", Kind::Heading { starts_open });
        field.drawn = Drawn::Heading;
        field.enters = true;
        field.is_set = is_set;
        field.said = said;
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
        if let Kind::Choice { names: held, .. } = &mut self.kind {
            *held = Some(names);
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
            (Edit::Choice(chosen), Kind::Choice { choices, .. }) => {
                Some((choices.first() != Some(chosen)).then(|| Data::text(chosen)))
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
        matches!(self.kind, Kind::Toggle { .. } | Kind::Heading { .. })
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
        if self.is_heading() {
            let mark = if open {
                marks::MSG_SECTION_OPEN_MARK
            } else {
                marks::MSG_SECTION_CLOSED_MARK
            };
            return named(
                labels::MSG_SECTION_LABEL,
                &[
                    (fill::MARK, mark.into()),
                    (fill::NAME, self.label.as_str().into()),
                ],
            );
        }
        self.shown_label
            .clone()
            .unwrap_or_else(|| self.label.clone())
    }

    /// A heading's value: what it says, or the mark of a value set inside.
    pub fn heading_value(&self) -> String {
        match &self.said {
            Some(said) => said.clone(),
            None if self.is_set => marks::MSG_SECTION_SET.to_string(),
            None => String::new(),
        }
    }

    /// What [ or ] makes of the field: a number steps by its stride from the number it holds, a choice to the next.
    pub fn adjusted(&self, offset: i64) -> Edit {
        match &self.kind {
            Kind::Number {
                number,
                lowest,
                highest,
                start,
                strides,
            } => {
                let step = number.map_or(1, |held| stride(*strides, held));
                let from = number.unwrap_or(*start);
                Edit::Number(within(from + offset * step, *lowest, *highest))
            }
            Kind::Choice {
                choices, current, ..
            } => Edit::Choice(stepped(choices, current, offset)),
            _ => Edit::Adjust(offset),
        }
    }

    /// What ENTER (or Space on a toggle) makes of the field.
    pub fn entered(&self) -> Edit {
        match &self.kind {
            Kind::Toggle { on } => Edit::Toggle(!on),
            Kind::Number {
                number,
                lowest,
                highest,
                start,
                ..
            } => Edit::AskNumber {
                title: self.title.clone().unwrap_or_else(|| self.label.clone()),
                value: number.unwrap_or(*start),
                lowest: *lowest,
                highest: *highest,
            },
            Kind::Choice {
                choices,
                current,
                names,
                picked,
            } => {
                let opens_on = picked.as_deref().unwrap_or(current);
                let place = choices
                    .iter()
                    .position(|choice| choice == opens_on)
                    .unwrap_or(0);
                Edit::AskChoice {
                    title: self.label.clone(),
                    options: names.clone().unwrap_or_else(|| choices.clone()),
                    current: place,
                    choices: choices.clone(),
                }
            }
            Kind::Text { current, .. } => Edit::AskText {
                title: self.label.clone(),
                value: current.clone(),
            },
            _ => Edit::Enter,
        }
    }

    /// What Bksp makes of the field.
    pub fn cleared(&self) -> Edit {
        match &self.kind {
            Kind::Text { blank, .. } => Edit::Text(blank.clone()),
            _ => Edit::Clear,
        }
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
