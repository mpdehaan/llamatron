// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The details look worked out from the open set each time it is described: the model's tabs of a page, the chosen
//! tab's rows above its columns, its columns of fields and its table, each value as the session shows it with
//! where it comes from, and the page's name field above them where it has one. Every place is numbered in that order,
//! tabs first.

use std::collections::BTreeMap;
use std::sync::Arc;

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::column::ColumnShare;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::inherited::InheritedFrom;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::tab_name::TabName;
use llamatron_document::Document;
use llamatron_math::constants::units::PERCENT;
use llamatron_model::addresses::addressed::SharedRows;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::bars::Bar;
use llamatron_model::commands::command::Command;
use llamatron_model::commands::pending_object::{Remark, RemarkWeight};
use llamatron_model::fields::picker::FieldPicker;
use llamatron_model::fields::shown_rows::{shown_row, ShownValue};
use llamatron_model::objects::naming::MAX_NAME_LENGTH;
use llamatron_model::pages::page::PanelHeight;
use llamatron_model::pages::page_tab::{
    PageColumn, PageField, PageRow, PageTab, PageTable, PageTableColumn, PageTableRow,
};
use llamatron_session::navigation::focus::FieldId;
use llamatron_strings::{fill, labels, midi_devices, named, ValueText};

use crate::description::button_bar::{enabled_buttons, UiBarButton};
use crate::description::details::{
    UiColumnDescription, UiColumnFrame, UiColumnGroupDescription, UiColumnMeasure,
    UiDetailsDescription, UiFieldControl, UiFieldDescription, UiFieldSubject, UiFieldTable,
    UiFieldTableRow, UiGaugeTextCells, UiGroupStyle, UiPlacedButton, UiTabBoxMeasure, UiTabLabel,
    UiTabRow, UiTileSettings, HEADING_ABOVE_LINES,
};
use crate::description::drawing::UiDrawing;
use crate::description::list::UiListHeading;
use crate::looks::gauges::{gauge_cells, gauge_of, widest_gauge_text};
use crate::looks::measures::{
    BUTTON_EDGE_CELLS, GAUGE_CELLS, HEADER_FIELD_EDGE_CELLS, HEADER_GAP_CELLS, HEADER_INDENT_CELLS,
    LABEL_GAP_CELLS, LEAST_BOX_CELLS, MARKS_CELLS, PANEL_GAUGE_CELLS, PICKER_MARK_CELLS,
    STEPS_TYPE_PERCENT, TOGGLE_CELLS, VALUE_GAP_CELLS,
};
use crate::looks::own_editor::steps_in_field;
use crate::looks::part_panel::{panel_columns, panel_of, tile_columns};
use crate::looks::part_tabs::part_tab_groups;
use crate::looks::ramp_graphs::UiColumnFacts;
use crate::looks::remarks::remarks_grid;
use crate::window::targets::{UiTargetId, UiTargetRange};

/// How many place numbers the page has given out, from the first of its range.
#[derive(Default)]
pub(super) struct UiDetailsNumbers {
    given: u32,
}

impl UiDetailsNumbers {
    /// Those after the places that a page has already.
    pub(super) fn from_page(details: &UiDetailsDescription) -> UiDetailsNumbers {
        UiDetailsNumbers { given: details.next_target().0 - UiTargetRange::Page.first() }
    }

    pub(super) fn target(&mut self) -> UiTargetId {
        let target = UiTargetId(UiTargetRange::Page.first() + self.given);
        self.given += 1;
        target
    }
}

/// A page of the model's tabs, the buttons at their right, the bars of buttons under them, and the height of the panel
/// under its tiles.
pub struct UiSourcedPage {
    pub tabs: Vec<PageTab>,
    pub tab_row_buttons: Vec<UiBarButton>,
    pub bars: &'static [&'static Bar],
    pub panel_height: PanelHeight,
}

/// The page as the open set shows it on the tab of a name, else on its first, the cursor on the tab shown, its tab box
/// as tall as the longest of its tabs, so that the buttons under them are in one place from tab to tab, but on a page
/// with a line of fields above its tabs, which has none under them; None for a page of no tabs.
pub fn describe_sourced_page(
    page: &UiSourcedPage,
    name: Option<TabName>,
    document: &Document,
) -> Option<UiDetailsDescription> {
    let chosen = page.shown_index(name);
    let shown = page.tabs.get(chosen)?;
    let has_buttons_under = shown.above_tabs.is_empty();
    let mut measured = page.tabs.iter().filter(|_| has_buttons_under);
    let longest = measured.clone().map(|tab| lines_showing(tab, document)).max();
    let mut numbers = UiDetailsNumbers::default();
    let header = row_fields(&shown.header, document, &mut numbers);
    let above_tabs = boxes_above_tabs(shown, document, &mut numbers);
    let mut tabs = UiTabRow::new(tab_labels(page, chosen, document, &mut numbers));
    let tab_row_buttons = placed_buttons(page.tab_row_buttons.clone(), &mut numbers);
    page.show_tile_settings(&mut tabs, document, &mut numbers);
    let (mut groups, columns) = placed_tab(page, shown, document, &mut numbers);
    let tab_buttons = placed_buttons(foot_buttons(shown), &mut numbers);
    let first_of_columns = groups.len();
    groups.extend(columns);
    let widest_of = if shown.tile.is_some() { widest_in_panel } else { widest_value };
    let table =
        shown.table.as_ref().map(|table| table_of(table, widest_of, document, &mut numbers));
    let cursor = tabs.labels.iter().find(|tab| tab.is_chosen).map(|tab| tab.target);
    let shown_columns: Vec<_> =
        groups.iter().skip(first_of_columns).flat_map(|group| &group.columns).collect();
    let panel = panel_of((shown, &tabs), &shown_columns, page.panel_height, || numbers.target());
    let introduction =
        shown.introduction.map(|text| Remark::new(text.to_string(), RemarkWeight::Main));
    Some(UiDetailsDescription {
        opening: introduction.map(|remark| remarks_grid(&[remark])),
        header: header_group(header, least_header_cells).columns,
        above_tabs,
        panel,
        tabs,
        tab_row_buttons,
        tab_box: UiTabBoxMeasure {
            rows: longest.unwrap_or(0),
            has_remarks: shown.has_remarks() || measured.any(PageTab::has_remarks),
        },
        groups,
        tab_buttons,
        cursor,
        bars: page.bars,
        table,
        remarks: shown.remarks.iter().map(ToString::to_string).collect(),
        artwork: shown.artwork.clone(),
        ..UiDetailsDescription::default()
    })
}

/// The fields above a page's tabs, each in a box of its own, but a button, which is in none.
fn boxes_above_tabs(
    tab: &PageTab,
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiColumnDescription> {
    let fields = row_fields(&tab.above_tabs, document, numbers);
    let placed = |field: UiFieldDescription| {
        let frame = match field.control {
            UiFieldControl::Button { .. } => UiColumnFrame::Unboxed,
            _ => UiColumnFrame::Boxed,
        };
        tiled_column_of(None, vec![field], frame)
    };
    fields.into_iter().map(placed).collect()
}

/// A tab's column groups above its columns, its places numbered on: its lines of fields, then one box of the fields of
/// its rows above its columns, where any shows.
fn groups_above_columns(
    tab: &PageTab,
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiColumnGroupDescription> {
    let lines: Vec<_> = tab.lines.iter().map(|line| line_fields(line, document, numbers)).collect();
    let header = lines.into_iter().filter(|line| !line.is_empty());
    let header = header.map(|line| header_group(line, |_| 0));
    let top = row_fields(&tab.top, document, numbers);
    let share = if tab.has_shared_width() { ColumnShare::Whole } else { ColumnShare::OfSettings };
    let top = (!top.is_empty()).then(|| UiColumnGroupDescription {
        columns: vec![column_of(None, top, UiColumnFrame::Unboxed)],
        style: UiGroupStyle::from_share(share),
    });
    header.chain(top).collect()
}

/// A group of a tab's columns: in a tile that shows its settings, as the tile places them; under a page's tiles, as the
/// panel places them.
fn group_of(tab: &PageTab, columns: Vec<UiColumnDescription>) -> UiColumnGroupDescription {
    UiColumnGroupDescription::new(match &tab.tile {
        Some(tile) if tile.has_settings => tile_columns(columns),
        Some(_) => panel_columns(columns),
        None => columns,
    })
}

/// The groups above the columns of a page's tab shown and those of its columns, its places numbered on: one of the
/// several tabs of a part as its layout places it; one whose boxes take shares of its width with their values in one
/// line; any other tab with its first boxes as wide as each other, and its boxes with graphs too.
fn placed_tab(
    page: &UiSourcedPage,
    tab: &PageTab,
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> (Vec<UiColumnGroupDescription>, Vec<UiColumnGroupDescription>) {
    if tab.label_in_part.is_some() {
        return part_tab_groups(tab, document, numbers);
    }
    let mut above = groups_above_columns(tab, document, numbers);
    let mut columns = column_groups(tab, document, numbers);
    if tab.has_shared_width() {
        let label_cells = shared_label_cells(&page.tabs, document);
        align_shared_boxes(above.iter_mut().chain(&mut columns), label_cells);
        return (above, columns);
    }
    if tab.tile.is_none() {
        align_boxes_in_places(&mut columns);
    }
    align_first_boxes(&mut above, columns.first_mut());
    align_graphed_boxes(&mut columns);
    (above, columns)
}

/// The cells of the longest label in the boxes of a page's tabs that take half of the width and in those at the top of
/// each tab, so that their values start in one line on every tab.
fn shared_label_cells(tabs: &[PageTab], document: &Document) -> u32 {
    let is_half = |column: &&PageColumn| column.share == ColumnShare::Half;
    let of_halves = |tab: &PageTab| -> Vec<PageRow> {
        tab.columns.iter().filter(is_half).flat_map(|column| column.rows.clone()).collect()
    };
    let rows: Vec<PageRow> =
        tabs.iter().flat_map(|tab| tab.top.iter().cloned().chain(of_halves(tab))).collect();
    let fields = every_field(&rows, document);
    fields.iter().map(|field| cells(&field.label)).max().unwrap_or(0)
}

/// Gives the boxes that take half of the width, and the one at the top, which has no heading, the same room for labels.
fn align_shared_boxes<'a>(
    groups: impl Iterator<Item = &'a mut UiColumnGroupDescription>,
    label_cells: u32,
) {
    for group in groups {
        let is_half = group.style == UiGroupStyle::Halves;
        for column in &mut group.columns {
            if is_half || column.heading.is_none() {
                column.measure.label_cells = label_cells;
            }
        }
    }
}

/// The boxes at the same place of each row of as many boxes given the room of the widest of them, so that the boxes of
/// one row are straight under those of the row before; and those at the same place of every row the room of the longest
/// label, so that their values start in one line.
fn align_boxes_in_places(groups: &mut [UiColumnGroupDescription]) {
    let places = groups.iter().map(|group| group.columns.len()).max().unwrap_or(0);
    for place in 0..places {
        let mut widest: BTreeMap<usize, UiColumnMeasure> = BTreeMap::new();
        for group in groups.iter() {
            let Some(column) = group.columns.get(place) else { continue };
            let of_as_many = widest.entry(group.columns.len()).or_insert(column.measure);
            *of_as_many = of_as_many.max(column.measure);
        }
        let label_cells = widest.values().map(|measure| measure.label_cells).max().unwrap_or(0);
        for group in groups.iter_mut() {
            let Some(measure) = widest.get(&group.columns.len()) else { continue };
            if let Some(column) = group.columns.get_mut(place) {
                column.measure = UiColumnMeasure { label_cells, ..*measure };
            }
        }
    }
}

/// Each box with a graph beside its settings given the room of the widest of them, so that the graphs start in one line.
fn align_graphed_boxes(groups: &mut [UiColumnGroupDescription]) {
    let columns = groups.iter_mut().flat_map(|group| &mut group.columns);
    let mut graphed: Vec<_> = columns.filter(|column| column.graph.is_some()).collect();
    let measures = graphed.iter().map(|column| column.measure);
    let Some(widest) = measures.reduce(UiColumnMeasure::max) else { return };
    for column in &mut graphed {
        column.measure = widest;
    }
}

/// The groups of columns of a tab, its places numbered on: a column that shows nothing left out, and no group where none
/// shows, as on the Mod Matrix's tab, where an empty group would be above its table. A tile and its panel have the
/// part's name as their title, so the first column, which is under that name, has no heading there.
fn column_groups(
    tab: &PageTab,
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiColumnGroupDescription> {
    let mut placed_groups = placed_groups(tab);
    if tab.tile.is_some() {
        placed_groups = vec![placed_groups.into_iter().flatten().collect()];
    }
    let mut groups = Vec::new();
    for placed in placed_groups {
        let share = placed.first().map_or(ColumnShare::OfSettings, |column| column.share);
        let described = |(place, column): (usize, &PageColumn)| {
            let mut shown = described_column(column, document, numbers)?;
            if tab.tile.is_some() && place == 0 {
                shown.heading = None;
            }
            Some(shown)
        };
        let columns: Vec<_> = placed.into_iter().enumerate().filter_map(described).collect();
        if !columns.is_empty() {
            let style = UiGroupStyle::from_share(share);
            groups.push(UiColumnGroupDescription { style, ..group_of(tab, columns) });
        }
    }
    groups
}

impl UiSourcedPage {
    /// The index of the tab of a name; the first tab's for no name, or for one that the page does not have.
    pub(super) fn shown_index(&self, name: Option<TabName>) -> usize {
        self.tabs.iter().position(|tab| Some(tab.name) == name).unwrap_or(0)
    }

    /// Each tile that shows its tab's settings given them while another tab is chosen, its places numbered on; the
    /// chosen tab's are its columns.
    fn show_tile_settings(
        &self,
        tabs: &mut UiTabRow,
        document: &Document,
        numbers: &mut UiDetailsNumbers,
    ) {
        for (label, tab) in tabs.labels.iter_mut().zip(&self.tabs) {
            let has_settings = tab.tile.as_ref().is_some_and(|tile| tile.has_settings);
            if has_settings && !label.is_chosen {
                let groups = column_groups(tab, document, numbers);
                let columns = groups.into_iter().flat_map(|group| group.columns).collect();
                let buttons = placed_buttons(foot_buttons(tab), numbers);
                label.settings = Some(UiTileSettings { columns, buttons });
            }
        }
    }
}

/// The buttons at the foot of a tab's settings, each enabled until the window gives it its availability where the person
/// is.
fn foot_buttons(tab: &PageTab) -> Vec<UiBarButton> {
    tab.foot_bar.map_or_else(Vec::new, |bar| enabled_buttons(*bar))
}

pub(super) fn placed_buttons(
    buttons: Vec<UiBarButton>,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiPlacedButton> {
    let placed = |button| UiPlacedButton { target: numbers.target(), button };
    buttons.into_iter().map(placed).collect()
}

/// The fields of a line that show, each under the label the line gives it, else its own.
pub(super) fn line_fields(
    line: &[PageField],
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiFieldDescription> {
    let mut fields = Vec::new();
    for (field, facts) in line.iter().zip(shown_facts(&line_rows(line), document)) {
        for shown in fields_of(&field.row, facts, document, numbers) {
            let label = field.label.map_or_else(|| shown.label.clone(), str::to_string);
            fields.push(UiFieldDescription { label, ..shown });
        }
    }
    fields
}

/// Fields side by side in one line, each a column of its own, each setting given at least the cells that other settings
/// can make its value take.
pub(crate) fn header_group(
    line: Vec<UiFieldDescription>,
    least_value_cells: fn(&UiFieldDescription) -> u32,
) -> UiColumnGroupDescription {
    let column = |field: UiFieldDescription| {
        let measure = header_measure(&field, least_value_cells(&field));
        UiColumnDescription { measure, ..column_of(None, vec![field], UiColumnFrame::Unboxed) }
    };
    let columns = line.into_iter().map(column).collect();
    UiColumnGroupDescription { style: UiGroupStyle::Header, columns }
}

/// The least cells of a value in a header, whatever the page: of Name the longest name's.
pub(crate) fn least_header_cells(field: &UiFieldDescription) -> u32 {
    match field.id() {
        Some(FieldId::Name) => MAX_NAME_LENGTH as u32,
        _ => 0,
    }
}

/// The cells a header has across, and the least cells each field's value is given: those of the widest value it has
/// whatever is chosen for another setting, so that choosing that one moves no field.
pub(crate) struct UiHeaderRoom {
    pub(crate) cells: u32,
    pub(crate) least_value_cells: fn(&UiFieldDescription) -> u32,
}

/// Lines of fields in as few lines as the room takes: each at the end of the line before it where all of it then fits,
/// else on a line of its own, and one wider than the room on as many as it needs.
pub(crate) fn joined_headers(
    lines: Vec<UiColumnGroupDescription>,
    room: u32,
) -> Vec<UiColumnGroupDescription> {
    let unjoined = lines.into_iter().flat_map(|line| match header_cells(&line.columns) <= room {
        true => vec![line.columns],
        false => line.columns.into_iter().map(|column| vec![column]).collect(),
    });
    let mut joined: Vec<Vec<UiColumnDescription>> = Vec::new();
    for columns in unjoined.filter(|columns| !columns.is_empty()) {
        match joined.last_mut() {
            Some(line) if header_cells(line.iter().chain(&columns)) <= room => line.extend(columns),
            _ => joined.push(columns),
        }
    }
    let line = |columns| UiColumnGroupDescription { style: UiGroupStyle::Header, columns };
    joined.into_iter().map(|columns| limited_header(line(columns), room)).collect()
}

/// The cells a header of some columns takes across: its indent, its columns and the gaps between them.
fn header_cells<'a>(columns: impl IntoIterator<Item = &'a UiColumnDescription>) -> u32 {
    let cells = columns.into_iter().map(|UiColumnDescription { measure, .. }| {
        measure.label_cells + measure.value_cells + HEADER_FIELD_EDGE_CELLS + HEADER_GAP_CELLS
    });
    HEADER_INDENT_CELLS + cells.sum::<u32>().saturating_sub(HEADER_GAP_CELLS)
}

/// The cells of the gaps between a header's columns.
fn header_gaps(header: &UiColumnGroupDescription) -> u32 {
    HEADER_GAP_CELLS * (header.columns.len() as u32).saturating_sub(1)
}

/// A header limited to a number of cells across: where it is wider, no column takes more than an equal share of them, so
/// that the window cuts a longer value.
fn limited_header(mut header: UiColumnGroupDescription, room: u32) -> UiColumnGroupDescription {
    if header_cells(&header.columns) <= room {
        return header;
    }
    let for_columns = room.saturating_sub(HEADER_INDENT_CELLS + header_gaps(&header));
    let share = for_columns / (header.columns.len() as u32).max(1);
    for UiColumnDescription { measure, .. } in &mut header.columns {
        let value = share.saturating_sub(HEADER_FIELD_EDGE_CELLS + measure.label_cells);
        measure.value_cells = measure.value_cells.min(value);
    }
    header
}

/// The cells a header's field's value takes at its widest: a choice's the widest of all it can show, a value from above
/// that another field changes too, a gauge's with the room its column gives the texts beside its gauges.
fn widest_header_value(field: &UiFieldDescription, gauge_text: UiGaugeTextCells) -> u32 {
    let texts = choices_of(field).into_iter().flat_map(FieldPicker::shown_texts);
    texts.map(|text| cells(&text)).max().unwrap_or(0).max(widest_in_panel(field, gauge_text))
}

/// The cells of the marks after a field's value, with those of a value from above where it can have one, so that a value
/// of its own moves nothing.
fn possible_marks_cells(field: &UiFieldDescription) -> u32 {
    let is_from_above = choices_of(field).is_some_and(|choices| choices.above.is_some());
    if is_from_above {
        MARKS_CELLS
    } else {
        marks_cells(field)
    }
}

/// The choices of a field whose list opens on it.
fn choices_of(field: &UiFieldDescription) -> Option<&FieldPicker> {
    match &field.control {
        UiFieldControl::Choice { choices } => choices.as_ref(),
        _ => None,
    }
}

/// The room of the widest value that the field can show, so that the fields after it stay where they are whatever value
/// is chosen.
fn header_measure(field: &UiFieldDescription, least_cells: u32) -> UiColumnMeasure {
    let gauge_text = widest_gauge_text(std::slice::from_ref(field));
    let value_cells = widest_header_value(field, gauge_text).max(least_cells);
    let value_cells = value_cells + possible_marks_cells(field);
    let label_cells = cells(&field.label);
    UiColumnMeasure { label_cells, value_cells, least_value_cells: value_cells, gauge_text }
}

/// The cells a field's value takes as it shows now, with where a value from above comes from.
fn shown_value_cells(field: &UiFieldDescription) -> u32 {
    cells(&field.value_text) + source_cells(field.source_text.as_deref())
}

/// The cells of the text of where a value comes from and the gap before it; none where there is no such text.
pub(super) fn source_cells(source: Option<&str>) -> u32 {
    source.map_or(0, |source| VALUE_GAP_CELLS + cells(source))
}

/// The rows of a line of fields, in order.
fn line_rows(line: &[PageField]) -> Vec<PageRow> {
    line.iter().map(|field| field.row.clone()).collect()
}

/// The lines a tab takes on the glass, counted from the fields it shows without describing its rows: its lines of
/// fields; the box of its rows above its columns; its tallest column, at least as tall as the
/// fewest lines its columns take; a blank line under each of them but a line of fields with another under it; and its
/// table under them.
fn lines_showing(tab: &PageTab, document: &Document) -> u32 {
    let lines_of = |column: &&PageColumn| {
        let fewest = u32::try_from(column.fewest_lines).unwrap_or(u32::MAX);
        match row_lines(&column.rows, document) {
            0 => fewest,
            fields => fewest.max(column.heading.as_ref().map_or(0, |_| HEADING_LINES) + fields),
        }
    };
    let group_lines = |group: Vec<&PageColumn>| group.iter().map(lines_of).max().unwrap_or(0);
    let columns = placed_groups(tab).into_iter().map(group_lines);
    let line_count = |line: &Vec<PageField>| u32::from(row_lines(&line_rows(line), document) > 0);
    let lines = tab.lines.iter().map(line_count).sum();
    let top = row_lines(&tab.top, document);
    let groups = [lines, top].into_iter().chain(columns);
    let shown: Vec<u32> = groups.filter(|lines| *lines > 0).collect();
    let gaps = u32::try_from(shown.len().saturating_sub(1)).unwrap_or(u32::MAX);
    let table = tab.table.as_ref().map_or(0, |table| table.rows.len() + TABLE_HEADING_LINES);
    shown.iter().sum::<u32>() + gaps + u32::try_from(table).unwrap_or(u32::MAX)
}

/// How many lines rows take for their objects as they are, as `row_fields` describes them, the heading over a field
/// counted.
fn row_lines(rows: &[PageRow], document: &Document) -> u32 {
    let count = |(row, facts): (&PageRow, Option<ResolvedRow>)| match (row, facts) {
        (PageRow::Setting { .. }, None) | (PageRow::Heading(_), _) => 0,
        (_, Some(facts)) if facts.control == ControlKind::MultiPicker => {
            facts.choices.iter().flatten().count()
        }
        _ => 1,
    };
    let mut lines = 0;
    let mut lines_above = 0;
    for (row, facts) in rows.iter().zip(shown_facts(rows, document)) {
        let of_row = u32::try_from(count((row, facts))).unwrap_or(u32::MAX);
        match row {
            PageRow::Heading(_) => lines_above = HEADING_ABOVE_LINES,
            _ if of_row > 0 => lines += of_row + std::mem::take(&mut lines_above),
            _ => {}
        }
    }
    lines
}

/// The facts of each setting's row among rows, in order, where it shows for its object as it is; None for one that does
/// not show and for a row of no setting.
fn shown_facts(rows: &[PageRow], document: &Document) -> Vec<Option<ResolvedRow>> {
    let shown = |row: Option<ResolvedRow>| row.filter(|row| row.is_visible);
    all_facts(rows, document).into_iter().map(shown).collect()
}

/// The facts of each setting's row among rows, in order, whether it shows or not; None for a row of no setting. The
/// rows of one address that are together are worked out together.
fn all_facts(rows: &[PageRow], document: &Document) -> Vec<Option<ResolvedRow>> {
    let mut facts = Vec::with_capacity(rows.len());
    let mut rest = rows;
    while let Some((first, after)) = rest.split_first() {
        let PageRow::Setting { rows: source, .. } = first else {
            facts.push(None);
            rest = after;
            continue;
        };
        let together = |row: &PageRow| match row {
            PageRow::Setting { rows, setting } if Arc::ptr_eq(rows, source) => Some(*setting),
            _ => None,
        };
        let settings: Vec<SettingId> = rest.iter().map_while(together).collect();
        facts.extend(source.rows(document.scope(), &settings));
        rest = &rest[settings.len()..];
    }
    facts
}

/// The page's tabs in order, each with its icon, the chosen one marked chosen, and the tab that is on its
/// part's tile with the field of the part's type: the chosen one of a part's several tabs, else the first of them.
fn tab_labels(
    page: &UiSourcedPage,
    chosen: usize,
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiTabLabel> {
    let part_of = |tab: &PageTab| tab.name.with_index_in_part(0);
    let chosen_part = page.tabs.get(chosen).map(part_of);
    let is_on_tile = |(place, tab): (usize, &PageTab)| {
        place == chosen || part_of(tab) == tab.name && chosen_part != Some(tab.name)
    };
    let mut type_field = |placed: (usize, &PageTab)| {
        let type_row = placed.1.type_row.as_ref().filter(|_| is_on_tile(placed))?;
        row_fields(std::slice::from_ref(type_row), document, numbers).pop()
    };
    let types: Vec<_> = page.tabs.iter().enumerate().map(&mut type_field).collect();
    let label = |((place, tab), type_field): ((usize, &PageTab), _)| UiTabLabel {
        type_field,
        target: numbers.target(),
        icon: tab.name.icon(),
        title: tab.label_in_part.clone().unwrap_or_else(|| tab.shown_title()),
        is_chosen: place == chosen,
        tile: tab.tile.clone(),
        settings: None,
        name: Some(tab.name),
    };
    page.tabs.iter().enumerate().zip(types).map(label).collect()
}

/// The field that the name of what a tab shows is typed in.
fn name_field(name: &str, target: UiTargetId) -> UiFieldDescription {
    let subject = UiFieldSubject::of(FieldId::Name);
    let label = labels::MSG_NAME_LABEL.to_string();
    UiFieldDescription::edited(target, label, UiFieldControl::Typed, subject)
        .with_value(name.to_string())
}

/// The box above a page's columns (the page's name, the rows above its columns) and the first box of settings under it,
/// each with the room of the wider, so that they are as wide as each other and their values start in one line; a first
/// box that is not one of settings stays as wide as it is.
fn align_first_boxes(
    above: &mut [UiColumnGroupDescription],
    columns: Option<&mut UiColumnGroupDescription>,
) {
    let first = columns.and_then(|group| group.columns.first_mut());
    let Some(first) = first else { return };
    let is_settings = first.frame == UiColumnFrame::Unboxed;
    let spanning = above.iter_mut().filter(|group| group.style == UiGroupStyle::Columns);
    let columns = spanning.flat_map(|group| group.columns.iter_mut());
    for column in columns.filter(|column| !column.fields.is_empty()) {
        let label_cells = column.measure.label_cells.max(first.measure.label_cells);
        let value_cells = column.measure.value_cells.max(first.measure.value_cells);
        column.measure = UiColumnMeasure { label_cells, value_cells, ..column.measure };
        if is_settings {
            first.measure = UiColumnMeasure { label_cells, value_cells, ..first.measure };
        }
    }
}

/// The fields of every setting among rows, whether each shows or not, with places of their own, by which a column is
/// measured.
pub(super) fn every_field(rows: &[PageRow], document: &Document) -> Vec<UiFieldDescription> {
    let mut numbers = UiDetailsNumbers::default();
    let facts = all_facts(rows, document);
    let fields = |(row, facts)| fields_of(row, facts, document, &mut numbers);
    rows.iter().zip(facts).flat_map(fields).collect()
}

/// The fields of rows, each that shows for its object as it is, in order, the first one after a heading under it.
pub(super) fn row_fields(
    rows: &[PageRow],
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiFieldDescription> {
    let mut fields = Vec::new();
    let mut heading = None;
    for (row, facts) in rows.iter().zip(shown_facts(rows, document)) {
        if let PageRow::Heading(text) = row {
            heading = Some(text.clone());
        }
        let mut shown = fields_of(row, facts, document, numbers);
        if let Some(first) = shown.first_mut() {
            first.heading_above = heading.take();
        }
        fields.extend(shown);
    }
    fields
}

/// The fields of a row by its facts where it shows: a setting's under the label its column shows, or a switch under
/// each name it offers; the page's name, typed; a row of no setting by its text; a button by its command, enabled until
/// the window gives it its availability where it is; an audio input's level.
fn fields_of(
    row: &PageRow,
    facts: Option<ResolvedRow>,
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiFieldDescription> {
    match row {
        PageRow::Setting { rows, setting } => {
            let Some(facts) = facts else { return Vec::new() };
            if facts.control == ControlKind::MultiPicker {
                return switches_of(&facts, (rows, *setting), numbers);
            }
            let subject = UiFieldSubject::setting(rows, *setting);
            let field = field_of(&facts, rows.labels(&facts).shown, numbers.target());
            vec![with_steps(UiFieldDescription { subject: Some(subject), ..field }, document)]
        }
        PageRow::Fixed { label, text } => {
            let id = FieldId::Fixed(label);
            vec![UiFieldDescription::fixed(numbers.target(), id, label.to_string(), text.clone())]
        }
        PageRow::Name(name) => vec![name_field(name, numbers.target())],
        PageRow::Heading(_) => Vec::new(),
        PageRow::Button { rows, command } => {
            vec![button_field(rows, *command, numbers.target())]
        }
        PageRow::InputLevel { input, number } => {
            vec![input_level_field(*input, *number, numbers.target())]
        }
    }
}

/// A button among a column's fields: a command on the object of some rows.
fn button_field(rows: &SharedRows, command: Command, target: UiTargetId) -> UiFieldDescription {
    let subject = UiFieldSubject::of(FieldId::Button { rows: rows.address(), command });
    let button = UiBarButton::of(command, Availability::Enabled);
    let control = UiFieldControl::Button { button };
    UiFieldDescription::edited(target, String::new(), control, subject)
}

/// The level of one of an instrument's audio inputs, labeled with the input's number, where no cursor goes.
fn input_level_field(input: usize, number: i64, target: UiTargetId) -> UiFieldDescription {
    let label = named(midi_devices::MSG_INPUT_LEVEL_LABEL, &[(fill::NUMBER, number.into())]);
    let input = u32::try_from(input).unwrap_or_default();
    UiFieldDescription::shown_only(target, label, UiFieldControl::Level { input })
}

/// The field, drawn as a row of steps where its setting is edited as one among the settings of its box.
fn with_steps(field: UiFieldDescription, document: &Document) -> UiFieldDescription {
    let subject = field.subject.as_ref();
    match subject.and_then(|subject| steps_in_field(document, subject, (field.target, 0))) {
        Some(steps) => UiFieldDescription {
            control: UiFieldControl::Steps { steps },
            value_text: String::new(),
            ..field
        },
        None => field,
    }
}

/// A row of several names: a switch for each name it offers, on where the object stores the name.
fn switches_of(
    row: &ResolvedRow,
    (rows, setting): (&SharedRows, SettingId),
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiFieldDescription> {
    let on: &[PlainValue] = match &row.own {
        PlainValue::List(names) => names,
        _ => &[],
    };
    let switch = |choice: &LabeledChoice| {
        let name = choice.value.choice_text().unwrap_or_default();
        let control = UiFieldControl::Toggle { is_on: on.contains(&choice.value) };
        let id = FieldId::Switch { rows: rows.address(), setting, name };
        let subject = UiFieldSubject { id, rows: Some(rows.clone()) };
        UiFieldDescription::edited(numbers.target(), choice.label.clone(), control, subject)
    };
    row.choices.iter().flatten().map(switch).collect()
}

/// A row as its field shows it under a label, its value as the session shows it with its source apart, and how it is
/// changed; what it changes is the caller's to give.
pub(crate) fn field_of(row: &ResolvedRow, label: String, target: UiTargetId) -> UiFieldDescription {
    let ShownValue { text, source } = shown_row(row);
    UiFieldDescription {
        target,
        label,
        value_text: text.whole(),
        control: control_of(row, text),
        source_text: source.and_then(InheritedFrom::source_text),
        is_locked: row.locked.is_some(),
        has_no_effect: row.has_no_effect,
        heading_above: None,
        subject: None,
    }
}

/// How a row's field, which shows a text, is changed, as its row draws it.
fn control_of(row: &ResolvedRow, shown: ValueText) -> UiFieldControl {
    if row.locked.is_some() {
        return UiFieldControl::Fixed;
    }
    match row.control {
        ControlKind::Toggle => UiFieldControl::Toggle { is_on: row.is_on() },
        ControlKind::Prompted => UiFieldControl::Prompted,
        ControlKind::OwnEditor => UiFieldControl::OwnEditor,
        ControlKind::MultiPicker => UiFieldControl::MultiPicker,
        _ if row.gauge().is_some() => gauge_of(row, shown),
        ControlKind::TextArea(area) => UiFieldControl::TextArea(area),
        _ if row.choices.is_some() => {
            UiFieldControl::Choice { choices: Some(FieldPicker::of(row)) }
        }
        ControlKind::Typed => UiFieldControl::Typed,
        _ => UiFieldControl::Stepped,
    }
}

/// The cells a field's value takes at its widest: its value with its source, or any of its picker's choices; an area of
/// text its own columns, whatever its lines contain; a switch its room with its source; a gauge its segments, the room
/// its column gives the texts beside its gauges, and its source, also while the value is the field's own; a button what
/// it has around its word.
fn widest_value(field: &UiFieldDescription, gauge_text: UiGaugeTextCells) -> u32 {
    let shown = shown_value_cells(field);
    match &field.control {
        UiFieldControl::Choice { choices: Some(choices) } => {
            let widest = choices.choices.iter().map(|choice| cells(&choice.name)).max();
            shown.max(widest.unwrap_or(0))
        }
        UiFieldControl::TextArea(area) => area.columns,
        UiFieldControl::Toggle { .. } => {
            shown.max(TOGGLE_CELLS + source_cells(field.source_text.as_deref()))
        }
        UiFieldControl::Gauge { source_cells, .. } => gauge_cells(gauge_text) + source_cells,
        UiFieldControl::Level { .. } => GAUGE_CELLS,
        UiFieldControl::PromptButton { .. } => BUTTON_EDGE_CELLS,
        _ => shown,
    }
}

/// The width of a row of steps in the cells of its box, whose type is larger.
fn steps_cells(steps: &UiDrawing) -> u32 {
    let widest = steps.drawing.lines.iter().map(|line| cells(line)).max().unwrap_or(0);
    (widest * STEPS_TYPE_PERCENT).div_ceil(PERCENT as u32)
}

/// Whether fields are switches alone, whose values are all one width.
fn are_switches(fields: &[UiFieldDescription]) -> bool {
    fields.iter().all(|field| matches!(field.control, UiFieldControl::Toggle { .. }))
}

/// A column's widths by its fields: its longest label, and the widest value any of them can show, with the marks after
/// it; a column in a box of its own no narrower than a box's least, but for a column of switches alone. A row of steps
/// goes across both the labels and the values.
fn column_measure(fields: &[UiFieldDescription], frame: UiColumnFrame) -> UiColumnMeasure {
    let labeled = fields.iter().filter(|field| field.steps().is_none());
    let label_cells = labeled.map(|field| cells(&field.label)).max().unwrap_or(0);
    let gauge_text = widest_gauge_text(fields);
    let widest = |field| widest_value(field, gauge_text);
    let steps = fields.iter().filter_map(UiFieldDescription::steps).map(steps_cells).max();
    let least_box = match frame {
        UiColumnFrame::Unboxed if !are_switches(fields) => LEAST_BOX_CELLS,
        _ => 0,
    };
    let across_steps = steps.unwrap_or(0).saturating_sub(LABEL_GAP_CELLS);
    let least = least_box.max(across_steps).saturating_sub(label_cells);
    let value_cells = fields.iter().map(widest).max().unwrap_or(0) + MARKS_CELLS;
    let beside_another = |field| least_value_cells(field, gauge_text) + possible_marks_cells(field);
    let least_value_cells = fields.iter().map(beside_another).max().unwrap_or(0);
    UiColumnMeasure {
        label_cells,
        value_cells: value_cells.max(least),
        least_value_cells: least_value_cells.max(least),
        gauge_text,
    }
}

/// The least cells that a field's value takes at its widest, with none for where a value comes from.
fn least_value_cells(field: &UiFieldDescription, gauge_text: UiGaugeTextCells) -> u32 {
    match &field.control {
        UiFieldControl::Choice { choices: Some(choices) } => {
            let stored = choices.choices.iter().zip(&choices.keys).filter(|(_, key)| key.is_some());
            let widest = stored.map(|(choice, _)| cells(&choice.name)).max().unwrap_or(0);
            widest.max(cells(&field.value_text))
        }
        UiFieldControl::Gauge { .. } => gauge_cells(gauge_text),
        _ => widest_value(field, gauge_text),
    }
}

/// The cells the marks a field shows after its value take, with the gap before them: those of a value from above or of a
/// lock, with a picker's; a picker's alone; or none.
fn marks_cells(field: &UiFieldDescription) -> u32 {
    if field.source_text.is_some() || field.is_locked {
        return MARKS_CELLS;
    }
    match field.control {
        UiFieldControl::Choice { .. } => PICKER_MARK_CELLS,
        _ => 0,
    }
}

/// The cells that a field's value takes at its widest in the panel under a page's tiles, whose gauges are narrower.
fn widest_in_panel(field: &UiFieldDescription, gauge_text: UiGaugeTextCells) -> u32 {
    let narrower = match field.control {
        UiFieldControl::Gauge { .. } | UiFieldControl::Level { .. } => {
            GAUGE_CELLS - PANEL_GAUGE_CELLS
        }
        _ => 0,
    };
    widest_value(field, gauge_text) - narrower
}

/// A column on a page of tiles, whose boxes leave room only for the marks that their fields show.
pub(super) fn tiled_column_of(
    heading: Option<&str>,
    fields: Vec<UiFieldDescription>,
    frame: UiColumnFrame,
) -> UiColumnDescription {
    let mut column = column_of(heading, fields, frame);
    let gauge_text = column.measure.gauge_text;
    let room = |field| widest_in_panel(field, gauge_text) + marks_cells(field);
    let value_cells = column.fields.iter().map(room).max().unwrap_or(0);
    column.measure =
        UiColumnMeasure { value_cells, least_value_cells: value_cells, ..column.measure };
    column
}

/// A column of fields under its heading, in a frame, measured by its longest label and the widest value any of
/// its fields can show.
pub(crate) fn column_of(
    heading: Option<&str>,
    fields: Vec<UiFieldDescription>,
    frame: UiColumnFrame,
) -> UiColumnDescription {
    UiColumnDescription {
        heading: heading.map(str::to_string),
        switch: None,
        measure: column_measure(&fields, frame),
        fields,
        blank_lines: 0,
        graph: None,
        frame,
    }
}

/// The lines a table of fields takes beyond its rows: its heading over them.
const TABLE_HEADING_LINES: usize = 1;

/// The lines the heading of a box takes.
pub(super) const HEADING_LINES: u32 = 1;

/// The switch in a column's heading, labeled with the heading, which it is drawn beside; None in a heading of no switch.
pub(super) fn heading_switch(
    column: &PageColumn,
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> Option<UiFieldDescription> {
    let switch = row_fields(column.switch.as_slice(), document, numbers).pop()?;
    Some(UiFieldDescription { label: column.heading.clone().unwrap_or_default(), ..switch })
}

/// A column of a tab with its fields that show, and the room of every field that can show in its place; None where none
/// can.
fn described_column(
    column: &PageColumn,
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> Option<UiColumnDescription> {
    let switch = heading_switch(column, document, numbers);
    let fields = row_fields(&column.rows, document, numbers);
    let every_field = every_field(&column.every_row, document);
    if fields.is_empty() && every_field.is_empty() {
        return None;
    }
    let graph = column.graph.as_ref().and_then(|graph| {
        let facts = all_facts(&column.rows, document);
        UiColumnFacts { rows: &column.rows, facts: &facts }.picture(graph, document)
    });
    let shown = column_of(column.heading.as_deref(), fields, UiColumnFrame::Unboxed);
    if every_field.is_empty() {
        return Some(UiColumnDescription { switch, graph, ..shown });
    }
    let fewest_lines = u32::try_from(column.fewest_lines).unwrap_or(u32::MAX);
    let blank_lines = fewest_lines.saturating_sub(shown.lines());
    let measure = shown.measure.max(column_measure(&every_field, UiColumnFrame::Unboxed));
    Some(UiColumnDescription { switch, graph, blank_lines, measure, ..shown })
}

/// A tab's groups of columns, one above another, a new group at each column that starts a row.
fn placed_groups(tab: &PageTab) -> Vec<Vec<&PageColumn>> {
    let mut groups: Vec<Vec<&PageColumn>> = Vec::new();
    for column in &tab.columns {
        match groups.last_mut() {
            Some(group) if !column.is_row_start => group.push(column),
            _ => groups.push(vec![column]),
        }
    }
    groups
}

/// A table's fields, row by row, each cell under its full label, each column as wide as the widest value it can show.
fn table_of(
    table: &PageTable,
    widest_of: fn(&UiFieldDescription, UiGaugeTextCells) -> u32,
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> UiFieldTable {
    let mut row = |shown: &PageTableRow| UiFieldTableRow {
        label: shown.label.clone(),
        cells: shown
            .cells
            .iter()
            .map(|cell| cell_field(cell.as_ref()?, document, numbers))
            .collect(),
        remark: shown.remark.clone(),
        is_idle: shown.is_idle,
    };
    let rows: Vec<UiFieldTableRow> = table.rows.iter().map(&mut row).collect();
    let label_cells = rows.iter().map(|row| cells(&row.label)).max().unwrap_or(0);
    let gauge_text = widest_gauge_text(rows.iter().flat_map(|row| row.cells.iter().flatten()));
    let heading = |(at, column): (usize, &PageTableColumn)| {
        let shown = rows.iter().filter_map(|row| row.cells.get(at)?.as_ref());
        let shown = shown.map(|field| widest_of(field, gauge_text));
        let widest = column.values.iter().map(|value| cells(value)).chain(shown).max();
        let width = cells(column.heading).max(widest.unwrap_or(0));
        UiListHeading::new(column.heading, width)
    };
    let columns = table.columns.iter().enumerate().map(heading).collect();
    UiFieldTable { columns, label_cells, gauge_text, rows }
}

/// A table's cell: its setting's field under its full label; None for a cell of no setting.
fn cell_field(
    cell: &PageRow,
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> Option<UiFieldDescription> {
    let PageRow::Setting { rows, setting } = cell else { return None };
    let facts = rows.row(document.scope(), *setting)?;
    let label = rows.labels(&facts).full;
    let subject = Some(UiFieldSubject::setting(rows, *setting));
    Some(UiFieldDescription { subject, ..field_of(&facts, label, numbers.target()) })
}

/// The width of a text in character cells.
pub(crate) fn cells(text: &str) -> u32 {
    u32::try_from(text.chars().count()).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use llamatron_document::testing::fixtures::empty_set;

    use super::*;

    /// A heading is over the first row after it that shows, and one with no such row before the next heading is not
    /// drawn; the lines counted for the tab box are those the fields then take.
    #[test]
    fn a_heading_is_over_the_first_row_of_its_group_and_not_shown_without_one() {
        let document = empty_set();
        let row = |label| PageRow::Fixed { label, text: String::new() };
        let heading = |text: &str| PageRow::Heading(text.to_string());
        let rows = [
            row(labels::MSG_NAME_LABEL),
            heading(labels::MSG_KIND_LABEL),
            heading(labels::MSG_SCALE_LABEL),
            row(labels::MSG_TEMPO_LABEL),
            heading(labels::MSG_KIND_LABEL),
        ];
        let fields = row_fields(&rows, &document, &mut UiDetailsNumbers::default());
        let headings: Vec<_> = fields.iter().map(|field| field.heading_above.as_deref()).collect();
        assert_eq!(headings, [None, Some(labels::MSG_SCALE_LABEL)]);
        let drawn: u32 = fields.iter().map(UiFieldDescription::lines).sum();
        assert_eq!(row_lines(&rows, &document), drawn);
    }
}
