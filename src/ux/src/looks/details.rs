// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The details look worked out from the open set each time it is described: an addressed object's tabs as its layout
//! places them, the chosen tab's columns of fields, each value as the session shows it with where it comes from, and
//! the page's name field above them where it has one. Every place is numbered in that order, tabs first.

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::{ControlKind, Growth};
use llamatron_core::editing::described::SettingsTab;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::SettingId;
use llamatron_model::objects::naming::name_order;
use llamatron_session::document::addressed::{SettingRows, SharedRows};
use llamatron_session::document::shown_numbers::whole_part;
use llamatron_session::document::shown_rows::{shown_row, ShownValue};
use llamatron_session::document::Document;
use llamatron_strings::{fill, labels, named};

use crate::description::details::{
    UiColumnDescription, UiColumnFrame, UiColumnGroupDescription, UiColumnMeasure,
    UiDetailsDescription, UiFieldChoice, UiFieldChoices, UiFieldControl, UiFieldDescription,
    UiFieldEdit, UiFieldTable, UiFieldTableRow, UiPageColor, UiPageStripe, UiTabBoxMeasure,
    UiTabLabel, UiTextArea,
};
use crate::description::list::UiListHeading;
use crate::looks::tab_ids::tab_id;
use crate::window::targets::UiTargetId;

/// The cells a switch's square takes, a character and a half wide on the glass (`--toggle-size`), in whole cells.
const TOGGLE_CELLS: u32 = 2;
/// The cells a gauge takes before its value: its ten segments (`--gauge-cells`) and the cell after them.
const GAUGE_CELLS: u32 = 11;
/// The cell between a value and where it comes from (`.field .value`'s gap).
const SOURCE_GAP_CELLS: u32 = 1;

/// A page of an addressed object, as its look draws it: the object, its stripe, its tabs as its layout places them, the
/// tab shown, and the name it is called by where the page renames it, which its first tab shows.
pub struct UiLayoutPage<'a, T: ?Sized> {
    pub address: &'a T,
    pub stripe: UiPageStripe,
    pub tabs: Vec<SettingsTab>,
    pub chosen: usize,
    pub head: Option<UiHeadFields>,
}

/// The fields a page shows above one of its tabs' columns: the name typed in its own field, and before it, on the set's
/// Song tab, the choice of the current song among the set's.
pub struct UiHeadFields {
    pub tab: usize,
    pub songs: Option<UiFieldChoices>,
    pub name: String,
}

impl UiHeadFields {
    /// A page's name, above its first tab's columns.
    pub fn name(name: &str) -> UiHeadFields {
        UiHeadFields { tab: 0, songs: None, name: name.to_string() }
    }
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
pub fn describe_layout_page<T: SettingRows + ?Sized>(
    page: &UiLayoutPage<'_, T>,
    document: &Document,
) -> UiDetailsDescription {
    let tallest = page.tabs.iter().enumerate().map(|(at, tab)| {
        tab_lines(page.address, tab, page.head.as_ref().filter(|head| head.tab == at), document)
    });
    describe_on_side(page, None, tallest.max().unwrap_or(0), document)
}

/// A page's row of sides, such as a track's Track and Instrument, each by its title, and the side shown.
pub struct UiSides {
    pub titles: &'static [&'static str],
    pub chosen: usize,
}

/// A tab of a page whose tabs show the rows of different things, such as a track's own tabs and its generators': how
/// it places its settings, whose rows it shows, its mark where it has one, and whether it starts a group of tabs.
pub struct UiSourcedTab<'a> {
    pub placed: SettingsTab,
    pub rows: Box<dyn SettingRows + 'a>,
    pub is_on: Option<bool>,
    pub is_group_start: bool,
}

/// A page of such tabs: its stripe, its sides where it has them, its tabs, and the fields above a tab's columns.
pub struct UiSourcedPage<'a> {
    pub stripe: UiPageStripe,
    pub sides: Option<UiSides>,
    pub tabs: Vec<UiSourcedTab<'a>>,
    pub head: Option<UiHeadFields>,
}

/// The page as the open set shows it on the tab of a title, else on its first, the cursor on the tab shown; None for a
/// page of no tabs.
pub fn describe_sourced_page(
    page: UiSourcedPage<'_>,
    title: Option<&str>,
    document: &Document,
) -> Option<UiDetailsDescription> {
    let chosen = page.tabs.iter().position(|tab| Some(tab.placed.label) == title).unwrap_or(0);
    let marks: Vec<_> =
        page.tabs.iter().map(|tab| (tab.placed.label, tab.is_on, tab.is_group_start)).collect();
    let tabs = page.tabs;
    let tallest = tabs.iter().enumerate().map(|(at, tab)| {
        let head = page.head.as_ref().filter(|head| head.tab == at);
        tab_lines(tab.rows.as_ref(), &tab.placed, head, document)
    });
    let tallest = tallest.max().unwrap_or(0);
    let shown = tabs.get(chosen)?;
    let placed = tabs.iter().map(|tab| tab.placed.clone()).collect();
    let layout = UiLayoutPage {
        address: shown.rows.as_ref(),
        stripe: page.stripe,
        tabs: placed,
        chosen,
        head: page.head,
    };
    let mut described = describe_on_side(&layout, page.sides.as_ref(), tallest, document);
    // Each tab's marks go to the tab of its title, since a tab the window draws no kind of is left out of the row.
    for label in &mut described.tabs {
        let found = marks.iter().find(|(title, ..)| *title == label.title);
        if let Some((_, is_on, is_group_start)) = found {
            label.is_on = *is_on;
            label.is_group_start = *is_group_start;
        }
    }
    Some(described)
}

/// The lines a tab shows, with the fields of the page's head where they stand above it.
fn tab_lines<T: SettingRows + ?Sized>(
    address: &T,
    tab: &SettingsTab,
    head: Option<&UiHeadFields>,
    document: &Document,
) -> u32 {
    let mut numbers = UiDetailsNumbers::default();
    let mut groups: Vec<_> = head.map(|head| head_group(head, &mut numbers)).into_iter().collect();
    groups.extend(tab_groups(address, tab, document, &mut numbers));
    groups_lines(&groups)
}

/// The page on a side where it has sides, the sides numbered first, its tab box as tall as its tallest tab's lines, so
/// that it keeps its size from tab to tab.
fn describe_on_side<T: SettingRows + ?Sized>(
    page: &UiLayoutPage<'_, T>,
    sides: Option<&UiSides>,
    tallest: u32,
    document: &Document,
) -> UiDetailsDescription {
    let mut numbers = UiDetailsNumbers::default();
    let sides = sides.map(|sides| side_labels(sides, page.stripe.color, &mut numbers));
    let tabs = tab_labels(page, &mut numbers);
    let mut groups = Vec::new();
    if let Some(head) = page.head.as_ref().filter(|head| head.tab == page.chosen) {
        groups.push(head_group(head, &mut numbers));
    }
    if let Some(tab) = page.tabs.get(page.chosen) {
        groups.extend(tab_groups(page.address, tab, document, &mut numbers));
    }
    let rows = groups_lines(&groups).max(tallest);
    let cursor = tabs.iter().find(|tab| tab.is_chosen).map(|tab| tab.target);
    UiDetailsDescription {
        stripe: page.stripe.clone(),
        list: None,
        grid: None,
        sections: Vec::new(),
        closing: None,
        sides: sides.unwrap_or_default(),
        tabs,
        tab_box: UiTabBoxMeasure { rows },
        groups,
        cursor,
        buttons: Vec::new(),
        button_cursor: None,
        table: None,
        legend: Vec::new(),
    }
}

/// A page's sides, the one shown chosen.
fn side_labels(
    sides: &UiSides,
    color: UiPageColor,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiTabLabel> {
    let label = |(place, title): (usize, &&'static str)| {
        Some(UiTabLabel {
            target: numbers.target(),
            id: tab_id(title, color)?,
            title: title.to_string(),
            is_chosen: place == sides.chosen,
            is_group_start: place == 0,
            is_on: None,
        })
    };
    sides.titles.iter().enumerate().filter_map(label).collect()
}

/// The page's tabs in its layout's order, each of a kind the window draws, the chosen one marked.
fn tab_labels<T: ?Sized>(
    page: &UiLayoutPage<'_, T>,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiTabLabel> {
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

/// The fields above a tab's columns: the current song's choice where the page offers it, then the page's name, typed in a
/// field of its own.
fn head_group(head: &UiHeadFields, numbers: &mut UiDetailsNumbers) -> UiColumnGroupDescription {
    let songs = head.songs.as_ref().map(|choices| UiFieldDescription {
        target: numbers.target(),
        label: labels::MSG_SONG_TAB.to_string(),
        value_text: head.name.clone(),
        control: UiFieldControl::Choice { choices: Some(choices.clone()) },
        source_text: None,
        is_locked: false,
        edit: Some(UiFieldEdit::CurrentSong),
    });
    let name = UiFieldDescription {
        target: numbers.target(),
        label: labels::MSG_NAME_LABEL.to_string(),
        value_text: head.name.clone(),
        control: UiFieldControl::Typed,
        source_text: None,
        is_locked: false,
        edit: Some(UiFieldEdit::Name),
    };
    let fields = songs.into_iter().chain(std::iter::once(name)).collect();
    UiColumnGroupDescription { columns: vec![column_of(None, fields)] }
}

/// A tab's column groups: the settings it shows above its columns, where it has any, then its columns side by side,
/// each of the rows that show for the object as it is, a column that shows none left out.
fn tab_groups<T: SettingRows + ?Sized>(
    address: &T,
    tab: &SettingsTab,
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiColumnGroupDescription> {
    let rows = address.shared();
    let mut fields = |ids: &[SettingId]| {
        let shown = ids.iter().filter_map(|id| Some((*id, address.row(document, *id)?)));
        let mut fields = Vec::new();
        for (setting, row) in shown.filter(|(_, row)| row.is_visible) {
            let rows = rows.clone();
            match row.control {
                ControlKind::MultiPicker => {
                    fields.extend(switches_of(&row, UiRowsSetting { rows, setting }, numbers));
                }
                _ => {
                    let edit = UiFieldEdit::Setting { rows, setting };
                    fields.push(field_of(&row, document, numbers.target(), Some(edit)));
                }
            }
        }
        fields
    };
    let mut groups = Vec::new();
    let top = fields(&tab.top);
    if !top.is_empty() {
        groups.push(UiColumnGroupDescription { columns: vec![column_of(None, top)] });
    }
    let columns = tab.columns.iter().map(|(heading, ids)| column_of(*heading, fields(ids)));
    let columns: Vec<_> = columns.filter(|column| !column.fields.is_empty()).collect();
    // A tab of no columns, such as the Mod Matrix's table, has no group, which would stand empty above what it shows.
    if !columns.is_empty() {
        groups.push(UiColumnGroupDescription { columns });
    }
    groups
}

/// A row of several names a switch each: a switch under each name it offers that can be taken, on where the object
/// holds the name, as the draws a scene starts again; where it offers none, the row's word for that, as "No draws
/// configured", standing alone.
fn switches_of(
    row: &ResolvedRow,
    held: UiRowsSetting,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiFieldDescription> {
    let UiRowsSetting { rows, setting } = held;
    let held = match &row.own {
        PlainValue::Names(names) => names.clone(),
        _ => Vec::new(),
    };
    let offered =
        row.choices.iter().flatten().filter(|choice| !row.unavailable.contains(&choice.value));
    let switch = |choice: &LabeledChoice| {
        let name = choice.value.choice_text().unwrap_or_default();
        UiFieldDescription {
            target: numbers.target(),
            label: choice.label.clone(),
            value_text: String::new(),
            control: UiFieldControl::Toggle { is_on: held.contains(&name) },
            source_text: None,
            is_locked: false,
            edit: Some(UiFieldEdit::Switch { rows: rows.clone(), setting, name }),
        }
    };
    let switches: Vec<UiFieldDescription> = offered.map(switch).collect();
    match &row.unset_text {
        Some(text) if switches.is_empty() => vec![UiFieldDescription {
            target: numbers.target(),
            label: text.clone(),
            value_text: String::new(),
            control: UiFieldControl::Fixed,
            source_text: None,
            is_locked: false,
            edit: None,
        }],
        _ => switches,
    }
}

/// A row as its field shows it: its label, the shorter one its column shows where it has one, its value as the session shows it with its source apart, and how it is
/// changed, and what it changes.
fn field_of(
    row: &ResolvedRow,
    document: &Document,
    target: UiTargetId,
    edit: Option<UiFieldEdit>,
) -> UiFieldDescription {
    let ShownValue { text, source } = shown_row(row, document.setlist());
    UiFieldDescription {
        target,
        label: row.label_with_number(row.short_label.unwrap_or(row.label)),
        value_text: text,
        control: control_of(row),
        source_text: source.map(|source| source.source_text()),
        is_locked: row.locked.is_some(),
        edit,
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
        _ if row.gauge().is_some() => gauge_of(row),
        ControlKind::TextArea(area) => {
            UiFieldControl::TextArea(UiTextArea { rows: area.rows, columns: area.columns })
        }
        _ if row.choices.is_some() => {
            UiFieldControl::Choice { choices: Some(picker_of(row).shown) }
        }
        ControlKind::Typed => UiFieldControl::Typed,
        _ => UiFieldControl::Stepped,
    }
}

/// A choice field's picker as the text UI lists it: a field that gives its setting back to the level above lists that
/// choice first, then every choice; any other lists its word for none first where it has one, then the value from above
/// marked with where it comes from, then each choice, the value from above not listed twice unless the object holds it.
/// Each choice shows by its name with the text beside it; the picker opens on the object's own choice, else on its first,
/// or on what the object plays where nothing is listed before the choices. Each choice keeps the key it stores, none for
/// those that leave the setting out.
pub fn picker_of(row: &ResolvedRow) -> UiPickerChoices {
    let choice = |name: String, description: Option<String>| UiFieldChoice { name, description };
    let mut choices = Vec::new();
    let own = row.own.choice_key();
    let above =
        row.inherited.as_ref().and_then(|(source, value)| Some((*source, value.choice_key()?)));
    match row.picker.reset {
        Some(reset) => {
            let described = Some(reset.description).filter(|text| !text.is_empty());
            choices.push(choice(reset.label.to_string(), described.map(str::to_string)));
        }
        None => {
            if let Some(none) = row.picker.none_label {
                choices.push(choice(none.to_string(), None));
            }
            if let Some((source, key)) = &above {
                let text = row.value_label(key).unwrap_or_else(|| key.clone());
                let marked = named(source.template(), &[(fill::VALUE, text.as_str().into())]);
                choices.push(choice(marked, None));
            }
        }
    }
    // Left out with nothing above and no choice for none, the picker opens on what the object then plays.
    let plays = row.default.as_ref().unwrap_or(&row.effective).choice_key();
    let opens_on = own.clone().or(plays.filter(|_| choices.is_empty()));
    let mut current = None;
    let mut listed_keys = Vec::new();
    // A row of names lists them in name order, as every picker of names does.
    let mut listed: Vec<_> = row.choices.iter().flatten().enumerate().collect();
    if row.control == ControlKind::Picked {
        listed.sort_by_key(|(_, choice)| name_order(&choice.label));
    }
    for (place, offered) in listed {
        let key = offered.value.choice_key();
        let is_above = above.as_ref().is_some_and(|(_, above)| Some(above) == key.as_ref());
        if row.picker.reset.is_none() && is_above && own != key {
            continue;
        }
        if opens_on.is_some() && opens_on == key {
            current = Some(choices.len());
        }
        let detail = row.choice_details.as_ref().and_then(|details| details.get(place).cloned());
        let described =
            key.as_deref().and_then(|key| row.picker.descriptions.and_then(|text| text(key)));
        choices.push(choice(offered.label.clone(), detail.or(described.map(str::to_string))));
        listed_keys.push(key);
    }
    let current = u32::try_from(current.unwrap_or_default()).unwrap_or_default();
    // Every choice listed before the row's own stands for the setting left out.
    let mut keys = vec![None; choices.len() - listed_keys.len()];
    keys.extend(listed_keys);
    UiPickerChoices { shown: UiFieldChoices { choices, current }, keys }
}

/// The segments a gauge is drawn in: few enough for the eye to read.
pub const GAUGE_SEGMENTS: usize = 10;

/// A gauge's segments, each lit or not: those between where it fills from and its number, the level above's where the
/// object leaves it out, else the one in effect, else what it shows while left out, as far along as its growth puts it.
/// It fills from zero where its range runs either side of zero, else from its lowest; a number off that place lights
/// one segment at least (the user, 2026-12-14).
fn gauge_of(row: &ResolvedRow) -> UiFieldControl {
    let (lowest, highest) = row.range.unwrap_or_default();
    let growth = row.gauge().map_or(Growth::Even, |gauge| gauge.growth);
    let value = row.inherited.as_ref().map_or(&row.effective, |(_, value)| value);
    let unset = row.unset_value.as_ref().and_then(whole_part);
    let number = whole_part(value).or(unset).unwrap_or(lowest).clamp(lowest, highest);
    let origin = if lowest < 0 && highest > 0 { 0 } else { lowest };
    let share = |at: i64| growth.share(at, (lowest, highest));
    let (from, to) = (share(origin.min(number)), share(origin.max(number)));
    let lit = (0..GAUGE_SEGMENTS).map(|segment| {
        let (start, end) = (segment as f64, (segment + 1) as f64);
        let segments = GAUGE_SEGMENTS as f64;
        from < to && from < end / segments && to > start / segments
    });
    UiFieldControl::Gauge { lit: lit.collect() }
}

/// A column of fields under its heading, measured by its longest label and the widest value any of its fields can show.
fn column_of(heading: Option<&str>, fields: Vec<UiFieldDescription>) -> UiColumnDescription {
    let cells = |text: &str| u32::try_from(text.chars().count()).unwrap_or(u32::MAX);
    let widest =
        |each: &dyn Fn(&UiFieldDescription) -> u32| fields.iter().map(each).max().unwrap_or(0);
    // A value takes the room of the widest it can show: its value with its source, or any of its picker's choices.
    // An area of text takes its own columns, whatever its lines hold; a switch its square; a gauge its segments too.
    let widest_value = |field: &UiFieldDescription| {
        let source =
            field.source_text.as_deref().map_or(0, |source| SOURCE_GAP_CELLS + cells(source));
        let shown = cells(&field.value_text) + source;
        match &field.control {
            UiFieldControl::Choice { choices: Some(choices) } => {
                let widest = choices.choices.iter().map(|choice| cells(&choice.name)).max();
                shown.max(widest.unwrap_or(0))
            }
            UiFieldControl::TextArea(area) => area.columns,
            UiFieldControl::Toggle { .. } => shown.max(TOGGLE_CELLS),
            UiFieldControl::Gauge { .. } => shown + GAUGE_CELLS,
            _ => shown,
        }
    };
    let measure = UiColumnMeasure {
        label_cells: widest(&|field| cells(&field.label)),
        value_cells: widest(&widest_value),
    };
    UiColumnDescription {
        heading: heading.map(str::to_string),
        measure,
        fields,
        fields_above_heading: 0,
        blank_lines_above: 0,
        envelope: None,
        frame: UiColumnFrame::Unboxed,
    }
}

/// The lines a group of columns takes: its tallest column's.
fn group_lines(group: &UiColumnGroupDescription) -> u32 {
    group.columns.iter().map(UiColumnDescription::lines).max().unwrap_or(0)
}

/// The lines column groups take stacked on the glass, a blank line between each two.
fn groups_lines(groups: &[UiColumnGroupDescription]) -> u32 {
    let gaps = u32::try_from(groups.len().saturating_sub(1)).unwrap_or(u32::MAX);
    groups.iter().map(group_lines).sum::<u32>() + gaps
}

/// A choice field's picker: its choices as shown, and the key each stores, none for one that leaves the setting out.
pub struct UiPickerChoices {
    pub shown: UiFieldChoices,
    pub keys: Vec<Option<String>>,
}

/// A setting of the rows a tab shows.
struct UiRowsSetting {
    rows: SharedRows,
    setting: SettingId,
}

/// A field a page shows: a row's, by its facts under the label its column shows and what it changes where it can be
/// changed yet; one of no row, such as what plays into a submixer, by its label and its text; or a name typed in a box,
/// such as a kit's voice's, by the name as its label, its text and what it renames.
pub enum UiShownRow {
    Row { facts: Box<ResolvedRow>, label: String, edit: Option<UiFieldEdit> },
    Fixed { label: String, text: String },
    Named { label: String, text: String, edit: UiFieldEdit },
}

/// A column of fields under its heading, some above it where the page stands them there, blank lines above it so that
/// its heading stands beside one lower in the column before it, and the box it stands in.
pub struct UiShownColumn {
    pub heading: Option<String>,
    pub rows: Vec<UiShownRow>,
    pub fields_above_heading: u32,
    pub blank_lines_above: u32,
    pub frame: UiColumnFrame,
}

/// A tab of such a page, by its title, and whether it starts a group of tabs.
pub struct UiShownTab {
    pub title: String,
    pub is_group_start: bool,
}

/// A page whose chosen tab's fields are worked out before it is described, such as a sound's: its stripe, its sides
/// where it has them, its tabs and the one shown, that tab's fields above its columns, its columns and its table where
/// it is one, and the lines its tallest tab takes, which its tab box keeps on every tab so that the buttons under it never
/// move.
pub struct UiShownPage {
    pub stripe: UiPageStripe,
    pub sides: Option<UiSides>,
    pub tabs: Vec<UiShownTab>,
    pub chosen: usize,
    pub top: Vec<UiShownRow>,
    pub columns: Vec<UiShownColumn>,
    pub table: Option<UiShownTable>,
    pub tab_lines: u32,
}

/// The lines a table of fields takes beyond its rows: its heading over them and the line under them.
const TABLE_EDGE_LINES: usize = 2;

/// A table of fields worked out before it is described: each column's heading and width, the width of its rows'
/// labels, and its rows.
pub struct UiShownTable {
    pub columns: Vec<UiListHeading>,
    pub label_cells: u32,
    pub rows: Vec<UiShownTableRow>,
}

/// A row of such a table: its label, a field under each column it has one in, and what it does.
pub struct UiShownTableRow {
    pub label: String,
    pub cells: Vec<Option<UiShownRow>>,
    pub remark: Option<String>,
}

impl UiShownTable {
    /// The lines the table takes: its heading, its rows and the line under them that says what the cursor's row does.
    pub fn lines(&self) -> u32 {
        u32::try_from(self.rows.len() + TABLE_EDGE_LINES).unwrap_or(u32::MAX)
    }
}

/// The page as the open set shows it, the cursor on the tab shown; a column that shows nothing left out.
pub fn describe_shown_page(page: UiShownPage, document: &Document) -> UiDetailsDescription {
    let mut numbers = UiDetailsNumbers::default();
    let color = page.stripe.color;
    let sides = page.sides.as_ref().map(|sides| side_labels(sides, color, &mut numbers));
    let label = |(place, tab): (usize, &UiShownTab)| {
        Some(UiTabLabel {
            target: numbers.target(),
            id: tab_id(&tab.title, color)?,
            title: tab.title.clone(),
            is_chosen: place == page.chosen,
            is_group_start: place == 0 || tab.is_group_start,
            is_on: None,
        })
    };
    let tabs: Vec<UiTabLabel> = page.tabs.iter().enumerate().filter_map(label).collect();
    let groups = shown_groups(&page, document, &mut numbers);
    let table = page.table.as_ref().map(|table| shown_table(table, document, &mut numbers));
    let table_lines = page.table.as_ref().map_or(0, UiShownTable::lines);
    let rows = (groups_lines(&groups) + table_lines).max(page.tab_lines);
    let cursor = tabs.iter().find(|tab| tab.is_chosen).map(|tab| tab.target);
    UiDetailsDescription {
        stripe: page.stripe,
        list: None,
        grid: None,
        sections: Vec::new(),
        closing: None,
        sides: sides.unwrap_or_default(),
        tabs,
        tab_box: UiTabBoxMeasure { rows },
        groups,
        cursor,
        buttons: Vec::new(),
        button_cursor: None,
        table,
        legend: Vec::new(),
    }
}

/// A table's fields, row by row.
fn shown_table(
    table: &UiShownTable,
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> UiFieldTable {
    let mut row = |shown: &UiShownTableRow| UiFieldTableRow {
        label: shown.label.clone(),
        cells: shown
            .cells
            .iter()
            .map(|cell| Some(shown_field(cell.as_ref()?, document, numbers)))
            .collect(),
        remark: shown.remark.clone(),
    };
    UiFieldTable {
        columns: table.columns.clone(),
        label_cells: table.label_cells,
        rows: table.rows.iter().map(&mut row).collect(),
    }
}

/// The chosen tab's column groups: its fields above its columns where it has any, then its columns side by side.
fn shown_groups(
    page: &UiShownPage,
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiColumnGroupDescription> {
    let mut groups = Vec::new();
    if !page.top.is_empty() {
        let top = shown_fields(&page.top, document, numbers);
        groups.push(UiColumnGroupDescription { columns: vec![column_of(None, top)] });
    }
    let mut columns = Vec::new();
    for shown in page.columns.iter().filter(|column| !column.rows.is_empty()) {
        let fields = shown_fields(&shown.rows, document, numbers);
        columns.push(UiColumnDescription {
            fields_above_heading: shown.fields_above_heading,
            blank_lines_above: shown.blank_lines_above,
            frame: shown.frame,
            ..column_of(shown.heading.as_deref(), fields)
        });
    }
    // A tab of no columns, such as the Mod Matrix's table, has no group, which would stand empty above what it shows.
    if !columns.is_empty() {
        groups.push(UiColumnGroupDescription { columns });
    }
    groups
}

/// The fields of shown rows, each under its label.
fn shown_fields(
    rows: &[UiShownRow],
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiFieldDescription> {
    rows.iter().map(|row| shown_field(row, document, numbers)).collect()
}

/// The field of a shown row, under its label.
fn shown_field(
    row: &UiShownRow,
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> UiFieldDescription {
    match row {
        UiShownRow::Row { facts, label, edit } => UiFieldDescription {
            label: label.clone(),
            ..field_of(facts, document, numbers.target(), edit.clone())
        },
        UiShownRow::Fixed { label, text } => UiFieldDescription {
            target: numbers.target(),
            label: label.clone(),
            value_text: text.clone(),
            control: UiFieldControl::Fixed,
            source_text: None,
            is_locked: false,
            edit: None,
        },
        UiShownRow::Named { label, text, edit } => UiFieldDescription {
            target: numbers.target(),
            label: label.clone(),
            value_text: text.clone(),
            control: UiFieldControl::Typed,
            source_text: None,
            is_locked: false,
            edit: Some(edit.clone()),
        },
    }
}
