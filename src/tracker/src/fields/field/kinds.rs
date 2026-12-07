// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Creates each kind of field.

use llamatron_names::characters;
use llamatron_strings::{labels, marks};

use super::Field;
use crate::fields::controls::button::{ButtonControl, ButtonForm};
use crate::fields::controls::cells::CellsControl;
use crate::fields::controls::choice::Choice;
use crate::fields::controls::list_item::ListItemControl;
use crate::fields::controls::name::NameControl;
use crate::fields::controls::number::{Number, Strides, TypedWith, STEPS_OF_ONE};
use crate::fields::controls::plain::PlainControl;
use crate::fields::controls::tab_row::TabRowControl;
use crate::fields::controls::text::TypedText;
use crate::fields::controls::toggle::Toggle;
use crate::fields::controls::tree_node::TreeNodeControl;
use crate::fields::controls::Control;
use crate::fields::handlers::Handlers;
use crate::screen::text::{cell_width, centered_start};
use crate::widgets::controls::section_heading::{GapAbove, HasValue, SectionHeading, StartsOpen};

/// `start` is the number to step from if there is none. `shown` is the text to show in place of the
/// number.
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
    /// What the number is divided by where it is shown and typed.
    pub divisor: Option<i64>,
}

/// `leaves_out` is the choice that removes the setting, such as (none). `shown` is the text to show
/// in place of the choice. The `unavailable` choices cannot be chosen.
#[derive(Clone, Debug, Default)]
pub struct ChoiceField<'a> {
    pub label: &'a str,
    pub choices: Vec<String>,
    pub unavailable: Vec<String>,
    pub names: Option<Vec<String>>,
    pub current: &'a str,
    pub shown: Option<String>,
    pub leaves_out: Option<&'a str>,
}

/// Whether a name in a column is the one whose settings are beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Chosen {
    Yes,
    No,
}

pub struct ButtonFace {
    pub name: &'static str,
    pub enter_what: &'static str,
}

pub(super) fn center_text(name: &str, width: usize) -> String {
    let before = centered_start(width, cell_width(name));
    let after = width.saturating_sub(before + cell_width(name));
    format!(
        "{}{name}{}",
        characters::SPACE.to_string().repeat(before),
        characters::SPACE.to_string().repeat(after)
    )
}

impl Field {
    pub fn fixed(label: &str, value: &str) -> Field {
        Field::of_control(label, value, PlainControl::fixed())
    }

    pub fn opener(label: &str, value: &str) -> Field {
        Field::of_control(label, value, PlainControl::opener())
    }

    pub fn picker(label: &str, value: &str) -> Field {
        Field::of_control(label, value, PlainControl::picker())
    }

    pub fn stepped_picker(label: &str, value: &str) -> Field {
        Field::of_control(label, value, PlainControl::stepped_picker())
    }

    pub fn stepped_prompt(label: &str, value: &str) -> Field {
        Field::of_control(label, value, PlainControl::stepped_prompt())
    }

    pub(crate) fn of_control(label: &str, value: &str, control: impl Control + 'static) -> Field {
        Field {
            label: label.to_string(),
            label_override: None,
            value: value.to_string(),
            control: Box::new(control),
            clear: None,
            handlers: Handlers::default(),
            gap_above: false,
            remark: None,
        }
    }

    /// A name in a column of them, the chosen one marked. `title` is the title of the dialog that renames it.
    pub(crate) fn list_item(name: &str, title: &str, chosen: Chosen) -> Field {
        let control = ListItemControl {
            is_chosen: chosen == Chosen::Yes,
            title: title.to_string(),
        };
        Field::of_control(name, name, control)
    }

    pub fn toggle(label: &str, on: bool) -> Field {
        let toggle = Toggle { on };
        Field::of_control(label, toggle.shown(), toggle)
    }

    /// A toggle whose mark is shown with where it comes from, such as `□ (from energy)`.
    pub(crate) fn toggle_from(label: &str, on: bool, shown: &str) -> Field {
        Field::of_control(label, shown, Toggle { on })
    }

    /// A node of a tree, named by its label.
    pub(crate) fn tree_node(name: &str, node: TreeNodeControl) -> Field {
        Field::of_control(name, name, node)
    }

    pub fn name(value: &str) -> Field {
        Field::of_control(labels::MSG_NAME_LABEL, value, NameControl)
    }

    pub fn number(parts: NumberField<'_>) -> Field {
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
            divisor,
        } = parts;
        let control = Number {
            number,
            lowest,
            highest,
            start,
            strides: strides.unwrap_or(STEPS_OF_ONE),
            prompt,
            typed_with,
            divisor,
        };
        let value = shown.unwrap_or_else(|| control.shown());
        Field::of_control(label, &value, control)
    }

    pub fn choice(parts: ChoiceField<'_>) -> Field {
        let ChoiceField {
            label,
            choices,
            unavailable,
            names,
            current,
            shown,
            leaves_out,
        } = parts;
        let value = shown.unwrap_or_else(|| current.to_string());
        let choice = Choice {
            choices,
            current: current.to_string(),
            unavailable,
            leaves_out: leaves_out.map(str::to_string),
            names,
            picked: None,
        };
        Field::of_control(label, &value, choice)
    }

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

    pub fn button(label: &str, key_name: &str, enter_what: &str) -> Field {
        let button = ButtonControl {
            key_name: key_name.to_string(),
            enter_what: enter_what.to_string(),
            form: ButtonForm::Boxed,
        };
        Field::of_control(label, "", button)
    }

    /// A button on one line in brackets, for a panel of a tree's node, which has no room for a box a button.
    pub fn bracketed_button(label: &str, enter_what: &str) -> Field {
        let button = ButtonControl {
            key_name: String::new(),
            enter_what: enter_what.to_string(),
            form: ButtonForm::Bracketed,
        };
        Field::of_control(label, "", button)
    }

    /// The button is as wide as the wider of the two names, so that its width does not change.
    pub fn button_of_two_faces(key_name: &str, shown: &ButtonFace, other: &ButtonFace) -> Field {
        let width = cell_width(shown.name).max(cell_width(other.name));
        let label = center_text(shown.name, width);
        Field::button(&label, key_name, shown.enter_what)
    }

    pub fn heading(label: &str, is_set: bool) -> Field {
        Field::heading_with_gap(label, is_set, GapAbove::FirstHeading)
    }

    pub fn heading_apart(label: &str, is_set: bool) -> Field {
        Field::heading_with_gap(label, is_set, GapAbove::EveryHeading)
    }

    fn heading_with_gap(label: &str, is_set: bool, gap_above: GapAbove) -> Field {
        let heading = SectionHeading {
            name: label.to_string(),
            starts_open: StartsOpen::No,
            has_value: if is_set { HasValue::Yes } else { HasValue::No },
            note: None,
            gap_above,
        };
        Field::of_control(label, "", heading)
    }

    pub fn tab_row(label: &str) -> Field {
        Field::of_control(label, "", TabRowControl)
    }

    pub fn with_cells(label: &str, cells: Vec<Field>) -> Field {
        Field::row_of_cells(label, CellsControl { cells })
    }

    pub(crate) fn row_of_cells(label: &str, control: impl Control + 'static) -> Field {
        let mut values = Vec::new();
        for cell in control.cells() {
            values.push(cell.value.clone());
        }
        let value = values.join(marks::MSG_CELLS_GAP);
        Field::of_control(label, &value, control)
    }
}
