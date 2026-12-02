// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A field of each kind, as a page makes one: plain, a toggle, a name, a number, a choice, typed text, a button, a section's heading, the row of tabs, and a row of cells.

use llamatron_names::characters;
use llamatron_strings::{labels, marks};

use super::Field;
use crate::fields::controls::button::ButtonControl;
use crate::fields::controls::cells::CellsControl;
use crate::fields::controls::choice::Choice;
use crate::fields::controls::name::NameControl;
use crate::fields::controls::number::{Number, Strides, TypedWith, STEPS_OF_ONE};
use crate::fields::controls::plain::PlainControl;
use crate::fields::controls::tab_row::TabRowControl;
use crate::fields::controls::text::TypedText;
use crate::fields::controls::toggle::Toggle;
use crate::fields::controls::Control;
use crate::fields::handlers::Handlers;
use crate::screen::text::{cell_width, centered_start};
use crate::widgets::controls::section_heading::{GapAbove, InsideSet, SectionHeading, StartsOpen};

/// What a number field is made of, each value named where the field is made: its label, the number it holds,
/// its ends, the number it starts from where it holds none, its text where that is not the number, what the prompt
/// for a number typed into it asks where that is more than its label, the keys that type into it, and the strides
/// `[` and `]` step it by where they grow with the number it holds.
#[derive(Clone, Debug, Default)]
pub struct NumberField<'a> {
    pub label: &'a str,
    pub number: Option<i64>,
    pub lowest: Option<i64>,
    pub highest: Option<i64>,
    pub start: i64,
    pub shown: Option<String>,
    pub prompt: Option<String>,
    pub typed_with: TypedWith,
    pub strides: Option<Strides>,
}

/// What a choice field is made of, each value named where the field is made: its label, its choices, the one
/// chosen, its text where that is not the choice itself, and the choice that leaves the setting out, such as (none),
/// where the list holds one, and the names the picker shows for the choices where they are not the choices themselves.
#[derive(Clone, Debug, Default)]
pub struct ChoiceField<'a> {
    pub label: &'a str,
    pub choices: Vec<String>,
    pub names: Option<Vec<String>>,
    pub current: &'a str,
    pub shown: Option<String>,
    pub leaves_out: Option<&'a str>,
}

/// One face of a button of two faces: the name it shows and what ENTER does then, as the legend says it.
pub struct ButtonFace {
    pub name: &'static str,
    pub enter_what: &'static str,
}

/// A name centered in a room of cells, the odd cell after it.
pub(super) fn centered_in(name: &str, room: usize) -> String {
    let before = centered_start(room, cell_width(name));
    let after = room.saturating_sub(before + cell_width(name));
    format!(
        "{}{name}{}",
        characters::SPACE.to_string().repeat(before),
        characters::SPACE.to_string().repeat(after)
    )
}

impl Field {
    /// A text that no key changes.
    pub fn fixed(label: &str, value: &str) -> Field {
        Field::of_control(label, value, PlainControl::fixed())
    }

    /// A value that ENTER opens a page or a prompt for.
    pub fn opener(label: &str, value: &str) -> Field {
        Field::of_control(label, value, PlainControl::opener())
    }

    /// A value that ENTER opens a picker for.
    pub fn picker(label: &str, value: &str) -> Field {
        Field::of_control(label, value, PlainControl::picker())
    }

    /// A value that `[` and `]` step and ENTER opens a picker for.
    pub fn stepped_picker(label: &str, value: &str) -> Field {
        Field::of_control(label, value, PlainControl::stepped_picker())
    }

    /// A value that `[` and `]` step and ENTER opens a prompt for.
    pub fn stepped_prompt(label: &str, value: &str) -> Field {
        Field::of_control(label, value, PlainControl::stepped_prompt())
    }

    /// A field of a control, with the label and the value its row shows.
    pub(crate) fn of_control(label: &str, value: &str, control: impl Control + 'static) -> Field {
        Field {
            label: label.to_string(),
            label_override: None,
            value: value.to_string(),
            control: Box::new(control),
            clear: None,
            writes: None,
            handlers: Handlers::default(),
        }
    }

    pub fn toggle(label: &str, on: bool) -> Field {
        let toggle = Toggle { on };
        Field::of_control(label, toggle.shown(), toggle)
    }

    pub fn name(value: &str) -> Field {
        Field::of_control(labels::MSG_NAME_LABEL, value, NameControl)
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
            prompt,
            typed_with,
            strides,
        } = made;
        let held = Number {
            number,
            lowest,
            highest,
            start,
            strides: strides.unwrap_or(STEPS_OF_ONE),
            prompt,
            typed_with,
        };
        let value = shown.unwrap_or_else(|| held.shown());
        Field::of_control(label, &value, held)
    }

    /// One of a fixed list of choices, shown as its text where given.
    pub fn choice(made: ChoiceField<'_>) -> Field {
        let ChoiceField {
            label,
            choices,
            names,
            current,
            shown,
            leaves_out,
        } = made;
        let value = shown.unwrap_or_else(|| current.to_string());
        let choice = Choice {
            choices,
            current: current.to_string(),
            leaves_out: leaves_out.map(str::to_string),
            names,
            picked: None,
        };
        Field::of_control(label, &value, choice)
    }

    /// A line of text; a blank one shows (none), and Bksp blanks it.
    pub fn text(label: &str, current: &str, blank: &str) -> Field {
        let typed = TypedText {
            current: current.to_string(),
            blank: blank.to_string(),
        };
        let value = typed.shown().to_string();
        let mut field = Field::of_control(label, &value, typed);
        field.clear = Some(marks::MSG_NONE_SHOWN.to_string());
        field
    }

    /// A row that acts on ENTER, showing the key it stands for.
    pub fn button(label: &str, key_name: &str, enter_what: &str) -> Field {
        let button = ButtonControl {
            key_name: key_name.to_string(),
            enter_what: enter_what.to_string(),
        };
        Field::of_control(label, "", button)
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
        Field::heading_with_gap(label, is_set, GapAbove::FirstHeading)
    }

    /// A section's heading with a blank line above it wherever it stands, as each of the Draws page's has.
    pub fn heading_apart(label: &str, is_set: bool) -> Field {
        Field::heading_with_gap(label, is_set, GapAbove::EveryHeading)
    }

    fn heading_with_gap(label: &str, is_set: bool, gap_above: GapAbove) -> Field {
        let heading = SectionHeading {
            name: label.to_string(),
            starts_open: StartsOpen::No,
            inside: if is_set {
                InsideSet::Yes
            } else {
                InsideSet::No
            },
            said: None,
            gap_above,
        };
        Field::of_control(label, "", heading)
    }

    /// The row of tabs, where the cursor stops.
    pub fn tab_row(label: &str) -> Field {
        Field::of_control(label, "", TabRowControl)
    }

    /// A row of settings side by side under one label, whose cell under the cursor `[` and `]` step.
    pub fn with_cells(label: &str, cells: Vec<Field>) -> Field {
        Field::row_of_cells(label, CellsControl { cells })
    }

    /// A row of cells drawn by a control of its own, as a table's row and the Draws page's strip are.
    pub(crate) fn row_of_cells(label: &str, control: impl Control + 'static) -> Field {
        let mut values = Vec::new();
        for cell in control.cells() {
            values.push(cell.value.clone());
        }
        let value = values.join(marks::MSG_CELLS_GAP);
        Field::of_control(label, &value, control)
    }
}
