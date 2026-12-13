// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The details look worked out from the open set each time it is described: an addressed object's tabs as its layout
//! places them, the chosen tab's columns of fields, each value as the session shows it with where it comes from, and
//! the page's name field above them where it has one. Every place is numbered in that order, tabs first.

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::SettingsTab;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::SettingId;
use llamatron_session::document::addressed::AddressedObject;
use llamatron_session::document::shown_numbers::whole_part;
use llamatron_session::document::shown_rows::{shown_row, ShownValue};
use llamatron_session::document::Document;
use llamatron_strings::labels;

use crate::description::details::{
    UiColumnDescription, UiColumnGroupDescription, UiColumnMeasure, UiDetailsDescription,
    UiFieldControl, UiFieldDescription, UiPageStripe, UiTabBoxMeasure, UiTabLabel,
};
use crate::looks::tab_ids::tab_id;
use crate::window::targets::UiTargetId;

/// A page of an addressed object, as its look draws it: the object, its stripe, its tabs as its layout places them, the
/// tab shown, and the name it is called by where the page renames it, which its first tab shows.
pub struct UiLayoutPage<'a, T> {
    pub address: &'a T,
    pub stripe: UiPageStripe,
    pub tabs: Vec<SettingsTab>,
    pub chosen: usize,
    pub name: Option<String>,
}

/// The next place number the page gives out.
#[derive(Default)]
struct UiDetailsNumbers {
    target: u32,
}

impl UiDetailsNumbers {
    fn target(&mut self) -> UiTargetId {
        self.target += 1;
        UiTargetId(self.target)
    }
}

/// The page as the open set shows it, the cursor on the tab shown.
pub fn describe_layout_page<T: AddressedObject>(
    page: &UiLayoutPage<'_, T>,
    document: &Document,
) -> UiDetailsDescription {
    let mut numbers = UiDetailsNumbers::default();
    let tabs = tab_labels(page, &mut numbers);
    let mut groups = Vec::new();
    if let Some(name) = page.name.as_ref().filter(|_| page.chosen == 0) {
        groups.push(name_group(name, &mut numbers));
    }
    if let Some(tab) = page.tabs.get(page.chosen) {
        groups.extend(tab_groups(page.address, tab, document, &mut numbers));
    }
    let rows = groups.iter().map(group_lines).sum::<u32>();
    let cursor = tabs.iter().find(|tab| tab.is_chosen).map(|tab| tab.target);
    UiDetailsDescription {
        stripe: page.stripe.clone(),
        list: None,
        grid: None,
        sections: Vec::new(),
        sides: Vec::new(),
        tabs,
        tab_box: UiTabBoxMeasure { rows },
        groups,
        cursor,
        view_switch: None,
        buttons: Vec::new(),
    }
}

/// The page's tabs in its layout's order, each of a kind the window draws, the chosen one marked.
fn tab_labels<T>(page: &UiLayoutPage<'_, T>, numbers: &mut UiDetailsNumbers) -> Vec<UiTabLabel> {
    let label = |(place, tab): (usize, &SettingsTab)| {
        Some(UiTabLabel {
            target: numbers.target(),
            id: tab_id(tab.label, page.stripe.color)?,
            title: tab.label.to_string(),
            is_chosen: place == page.chosen,
            is_group_start: place == 0,
            is_on: None,
        })
    };
    page.tabs.iter().enumerate().filter_map(label).collect()
}

/// The page's name, typed in a field of its own above its tab's columns.
fn name_group(name: &str, numbers: &mut UiDetailsNumbers) -> UiColumnGroupDescription {
    let field = UiFieldDescription {
        target: numbers.target(),
        label: labels::MSG_NAME_LABEL.to_string(),
        value_text: name.to_string(),
        control: UiFieldControl::Typed,
        source_text: None,
        is_locked: false,
    };
    UiColumnGroupDescription { columns: vec![column_of(None, vec![field])] }
}

/// A tab's column groups: the settings it shows above its columns, where it has any, then its columns side by side,
/// each of the rows that show for the object as it is.
fn tab_groups<T: AddressedObject>(
    address: &T,
    tab: &SettingsTab,
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiColumnGroupDescription> {
    let mut fields = |ids: &[SettingId]| {
        let rows = ids.iter().filter_map(|id| address.row_facts(document, *id));
        let mut fields = Vec::new();
        for row in rows.filter(|row| row.is_visible) {
            match row.control {
                ControlKind::MultiPicker => fields.extend(switches_of(&row, numbers)),
                _ => fields.push(field_of(&row, document, numbers.target())),
            }
        }
        fields
    };
    let mut groups = Vec::new();
    let top = fields(&tab.top);
    if !top.is_empty() {
        groups.push(UiColumnGroupDescription { columns: vec![column_of(None, top)] });
    }
    let columns =
        tab.columns.iter().map(|(heading, ids)| column_of(*heading, fields(ids))).collect();
    groups.push(UiColumnGroupDescription { columns });
    groups
}

/// A row of several names a switch each: a switch under each name it offers that can be taken, on where the object
/// holds the name, as the draws a scene starts again.
fn switches_of(row: &ResolvedRow, numbers: &mut UiDetailsNumbers) -> Vec<UiFieldDescription> {
    let held = match &row.own {
        PlainValue::Names(names) => names.clone(),
        _ => Vec::new(),
    };
    let offered =
        row.choices.iter().flatten().filter(|choice| !row.unavailable.contains(&choice.value));
    let switch = |choice: &LabeledChoice| {
        let is_on = choice.value.choice_text().is_some_and(|name| held.contains(&name));
        UiFieldDescription {
            target: numbers.target(),
            label: choice.label.clone(),
            value_text: String::new(),
            control: UiFieldControl::Toggle { is_on },
            source_text: None,
            is_locked: false,
        }
    };
    offered.map(switch).collect()
}

/// A row as its field shows it: its label, the shorter one its column shows where it has one, its value as the session shows it with its source apart, and how it is
/// changed.
fn field_of(row: &ResolvedRow, document: &Document, target: UiTargetId) -> UiFieldDescription {
    let ShownValue { text, source } = shown_row(row, document.setlist());
    UiFieldDescription {
        target,
        label: row.short_label.unwrap_or(row.label).to_string(),
        value_text: text,
        control: control_of(row),
        source_text: source.map(|source| source.source_text()),
        is_locked: row.locked.is_some(),
    }
}

/// How a row's field is changed, as its row draws it.
fn control_of(row: &ResolvedRow) -> UiFieldControl {
    if row.locked.is_some() {
        return UiFieldControl::Fixed;
    }
    match row.control {
        ControlKind::Toggle => {
            UiFieldControl::Toggle { is_on: row.effective == PlainValue::Flag(true) }
        }
        ControlKind::Prompted => UiFieldControl::Prompted,
        ControlKind::OwnEditor => UiFieldControl::OwnEditor,
        ControlKind::MultiPicker => UiFieldControl::MultiPicker,
        ControlKind::Gauge(_) => gauge_of(row),
        _ if row.choices.is_some() => UiFieldControl::Choice { choices: None },
        ControlKind::Typed => UiFieldControl::Typed,
        _ => UiFieldControl::Stepped,
    }
}

/// A gauge's share of its track, the level above's value where the object leaves it out, else the one in effect, filled
/// from the middle where its range runs either side of zero.
fn gauge_of(row: &ResolvedRow) -> UiFieldControl {
    let (lowest, highest) = row.range.unwrap_or_default();
    let value = row.inherited.as_ref().map_or(&row.effective, |(_, value)| value);
    let number = whole_part(value).unwrap_or(lowest);
    let span = (highest - lowest).max(1) as f64;
    UiFieldControl::Gauge {
        fraction: (number - lowest) as f64 / span,
        is_centered: lowest < 0 && highest > 0,
    }
}

/// A column of fields under its heading, measured by its longest label and its widest value.
fn column_of(heading: Option<&str>, fields: Vec<UiFieldDescription>) -> UiColumnDescription {
    let cells = |text: &str| u32::try_from(text.chars().count()).unwrap_or(u32::MAX);
    let widest =
        |each: &dyn Fn(&UiFieldDescription) -> u32| fields.iter().map(each).max().unwrap_or(0);
    let measure = UiColumnMeasure {
        label_cells: widest(&|field| cells(&field.label)),
        value_cells: widest(&|field| cells(&field.value_text)),
    };
    UiColumnDescription {
        heading: heading.map(str::to_string),
        measure,
        fields,
        fields_above_heading: 0,
        blank_lines_above: 0,
        envelope: None,
    }
}

/// The lines a group of columns takes: its tallest column's.
fn group_lines(group: &UiColumnGroupDescription) -> u32 {
    group.columns.iter().map(UiColumnDescription::lines).max().unwrap_or(0)
}
