// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The details look worked out from the open set each time it is described: an addressed object's tabs as its layout
//! places them, the chosen tab's columns of fields, each value as the session shows it with where it comes from, and
//! the page's name field above them where it has one. Every place is numbered in that order, tabs first.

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
    UiFieldControl, UiFieldDescription, UiPageStripe, UiTabBoxMeasure, UiTabId, UiTabLabel,
};
use crate::window::targets::UiTargetId;

/// A page of an addressed object, as its look draws it: the object, its stripe, its tabs as its layout places them with
/// the identity each is drawn by, the tab shown, and the name it is called by where the page renames it.
pub struct UiLayoutPage<'a, T> {
    pub address: &'a T,
    pub stripe: UiPageStripe,
    pub tabs: Vec<(UiTabId, SettingsTab)>,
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
    if let Some(name) = &page.name {
        groups.push(name_group(name, &mut numbers));
    }
    if let Some((_, tab)) = page.tabs.get(page.chosen) {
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

/// The page's tabs in its layout's order, the chosen one marked.
fn tab_labels<T>(page: &UiLayoutPage<'_, T>, numbers: &mut UiDetailsNumbers) -> Vec<UiTabLabel> {
    let label = |(place, (id, tab)): (usize, &(UiTabId, SettingsTab))| UiTabLabel {
        target: numbers.target(),
        id: *id,
        title: tab.label.to_string(),
        is_chosen: place == page.chosen,
        is_group_start: place == 0,
        is_on: None,
    };
    page.tabs.iter().enumerate().map(label).collect()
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
        ids.iter()
            .filter_map(|id| address.row_facts(document, *id))
            .filter(|row| row.is_visible)
            .map(|row| field_of(&row, document, numbers.target()))
            .collect::<Vec<_>>()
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

/// A row as its field shows it: its label, its value as the session shows it with its source apart, and how it is
/// changed.
fn field_of(row: &ResolvedRow, document: &Document, target: UiTargetId) -> UiFieldDescription {
    let ShownValue { text, source } = shown_row(row, document.setlist());
    UiFieldDescription {
        target,
        label: row.label.to_string(),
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
