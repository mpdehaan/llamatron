// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Creates each kind of field.

use llamatron_core::editing::control::Strides;
use llamatron_session::drawing::text::{cell_width, centered_start};

use super::{Clearing, Field};
use crate::fields::controls::button::{ButtonControl, ButtonStyle};
use crate::fields::controls::cells::CellsControl;
use crate::fields::controls::choice::ChoiceControl;
use crate::fields::controls::list_item::ListItemControl;
use crate::fields::controls::name::NameControl;
use crate::fields::controls::number::{NumberControl, TypedWith};
use crate::fields::controls::plain::PlainControl;
use crate::fields::controls::tab_row::TabRowControl;
use crate::fields::controls::text::TextControl;
use crate::fields::controls::toggle::ToggleControl;
use crate::fields::controls::tree_node::TreeNodeControl;
use crate::fields::controls::FieldControl;
use crate::fields::handlers::Handlers;
use crate::prelude::*;
use crate::widgets::controls::section_heading::{GapAbove, HasValue, SectionHeading, StartsOpen};

/// `start` is the number to step from if there is none. `shown` is the text to show in place of the
/// number.
#[derive(Clone, Debug, Default)]
pub(crate) struct NumberField<'a> {
    pub(crate) label: &'a str,
    pub(crate) number: Option<i64>,
    pub(crate) lowest: Option<i64>,
    pub(crate) highest: Option<i64>,
    pub(crate) start: i64,
    pub(crate) shown: Option<String>,
    pub(crate) prompt: Option<String>,
    pub(crate) typed_with: TypedWith,
    pub(crate) strides: Option<Strides>,
}

/// `leaves_out` is the choice that removes the setting, such as (none). `shown` is the text to show
/// in place of the choice. The `unavailable` choices cannot be chosen.
#[derive(Clone, Debug, Default)]
pub(crate) struct ChoiceField<'a> {
    pub(crate) label: &'a str,
    /// The title of its picker; None for its label.
    pub(crate) title: Option<&'a str>,
    pub(crate) choices: Vec<String>,
    pub(crate) unavailable: Vec<String>,
    pub(crate) names: Option<Vec<String>>,
    pub(crate) current: &'a str,
    pub(crate) shown: Option<String>,
    pub(crate) leaves_out: Option<&'a str>,
}

/// Whether a name in a column is the one whose settings are beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChosenName {
    Yes,
    No,
}

pub(crate) struct ButtonFace {
    pub(crate) name: &'static str,
    pub(crate) enter_what: &'static str,
}

pub(super) fn center_text(name: &str, width: usize) -> String {
    let before = centered_start(width, cell_width(name));
    let after = width.saturating_sub(before + cell_width(name));
    format!("{}{name}{}", ' '.to_string().repeat(before), ' '.to_string().repeat(after))
}

impl Field {
    pub(crate) fn fixed(label: &str, value: &str) -> Field {
        Field::of_control(label, value, PlainControl::fixed())
    }

    pub(crate) fn opener(label: &str, value: &str) -> Field {
        Field::of_control(label, value, PlainControl::opener())
    }

    pub(crate) fn picker(label: &str, value: &str) -> Field {
        Field::of_control(label, value, PlainControl::picker())
    }

    pub(crate) fn stepped_picker(label: &str, value: &str) -> Field {
        Field::of_control(label, value, PlainControl::stepped_picker())
    }

    pub(crate) fn stepped_prompt(label: &str, value: &str) -> Field {
        Field::of_control(label, value, PlainControl::stepped_prompt())
    }

    pub(crate) fn of_control(
        label: &str,
        value: &str,
        control: impl FieldControl + 'static,
    ) -> Field {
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
    pub(crate) fn list_item(name: &str, title: &str, chosen: ChosenName) -> Field {
        let control =
            ListItemControl { is_chosen: chosen == ChosenName::Yes, title: title.to_string() };
        Field::of_control(name, name, control)
    }

    pub(crate) fn toggle(label: &str, on: bool) -> Field {
        let toggle = ToggleControl { on };
        Field::of_control(label, toggle.shown(), toggle)
    }

    /// A toggle whose mark is shown with where it comes from, such as `□ (from energy)`.
    pub(crate) fn toggle_from(label: &str, on: bool, shown: &str) -> Field {
        Field::of_control(label, shown, ToggleControl { on })
    }

    /// A node of a tree, named by its label.
    pub(crate) fn tree_node(name: &str, node: TreeNodeControl) -> Field {
        Field::of_control(name, name, node)
    }

    pub(crate) fn name(value: &str) -> Field {
        Field::of_control(labels::MSG_NAME_LABEL, value, NameControl)
    }

    pub(crate) fn number(parts: NumberField<'_>) -> Field {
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
        } = parts;
        let control = NumberControl {
            number,
            lowest,
            highest,
            start,
            strides: strides.unwrap_or(Strides::ONES),
            prompt,
            typed_with,
        };
        let value = shown.unwrap_or_else(|| control.shown());
        Field::of_control(label, &value, control)
    }

    pub(crate) fn choice(parts: ChoiceField<'_>) -> Field {
        let ChoiceField { label, title, choices, unavailable, names, current, shown, leaves_out } =
            parts;
        let value = shown.unwrap_or_else(|| current.to_string());
        let choice = ChoiceControl {
            choices,
            current: current.to_string(),
            unavailable,
            leaves_out: leaves_out.map(str::to_string),
            names,
            picked: None,
            title: title.map(str::to_string),
        };
        Field::of_control(label, &value, choice)
    }

    pub(crate) fn text(label: &str, current: &str, blank: &str) -> Field {
        let typed = TextControl { current: current.to_string(), blank: blank.to_string() };
        let value = typed.shown().to_string();
        let mut field = Field::of_control(label, &value, typed);
        field.clear = Some(Clearing::Clear);
        field
    }

    pub(crate) fn button(label: &str, key_name: &str, enter_what: &str) -> Field {
        let button = ButtonControl {
            key_name: key_name.to_string(),
            enter_what: enter_what.to_string(),
            form: ButtonStyle::Boxed,
        };
        Field::of_control(label, "", button)
    }

    /// A button on one line in brackets, for a panel of a tree's node, which has no room for a box a button.
    pub(crate) fn bracketed_button(label: &str, enter_what: &str) -> Field {
        let button = ButtonControl {
            key_name: String::new(),
            enter_what: enter_what.to_string(),
            form: ButtonStyle::Bracketed,
        };
        Field::of_control(label, "", button)
    }

    /// The button is as wide as the wider of the two names, so that its width does not change.
    pub(crate) fn button_of_two_faces(
        key_name: &str,
        shown: &ButtonFace,
        other: &ButtonFace,
    ) -> Field {
        let width = cell_width(shown.name).max(cell_width(other.name));
        let label = center_text(shown.name, width);
        Field::button(&label, key_name, shown.enter_what)
    }

    pub(crate) fn heading(label: &str, is_set: bool) -> Field {
        Field::heading_with_gap(label, is_set, GapAbove::FirstHeading)
    }

    pub(crate) fn heading_apart(label: &str, is_set: bool) -> Field {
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

    pub(crate) fn tab_row(label: &str) -> Field {
        Field::of_control(label, "", TabRowControl)
    }

    pub(crate) fn with_cells(label: &str, cells: Vec<Field>) -> Field {
        Field::row_of_cells(label, CellsControl { cells })
    }

    pub(crate) fn row_of_cells(label: &str, control: impl FieldControl + 'static) -> Field {
        let mut values = Vec::new();
        for cell in control.cells() {
            values.push(cell.value.clone());
        }
        let value = values.join(marks::MSG_CELLS_GAP);
        Field::of_control(label, &value, control)
    }
}
