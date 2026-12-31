// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The details look worked out from the open set each time it is described: the model's tabs of a page, the chosen
//! tab's rows above its columns, its columns of fields and its table, each value as the session shows it with
//! where it comes from, and the page's name field above them where it has one. Every place is numbered in that order,
//! tabs first.

use std::sync::Arc;

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::inherited::InheritedFrom;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::tab_name::TabName;
use llamatron_document::Document;
use llamatron_model::addresses::addressed::SharedRows;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::bars::Bar;
use llamatron_model::commands::command::Command;
use llamatron_model::fields::picker::FieldPicker;
use llamatron_model::fields::shown_rows::{shown_row, ShownValue};
use llamatron_model::pages::page_tab::{
    PageColumn, PageField, PageList, PageRow, PageTab, PageTable, PageTableColumn, PageTableRow,
    TabSwitch,
};
use llamatron_session::navigation::focus::FieldId;
use llamatron_strings::{fill, labels, midi_devices, named, ValueText};

use crate::description::button_bar::UiBarButton;
use crate::description::details::{
    UiColumnDescription, UiColumnFrame, UiColumnGroupDescription, UiColumnMeasure,
    UiDetailsDescription, UiFieldControl, UiFieldDescription, UiFieldSubject, UiFieldTable,
    UiFieldTableRow, UiGaugeTextCells, UiGroupStyle, UiPlacedButton, UiTabBoxMeasure, UiTabLabel,
    UiTabRow, UiTileSettings, HEADING_ABOVE_LINES,
};
use crate::description::list::{UiListDescription, UiListHeading};
use crate::looks::gauges::{gauge_cells, gauge_of, widest_gauge_text};
use crate::looks::measures::{
    GAUGE_CELLS, HEADER_FIELD_EDGE_CELLS, HEADER_GAP_CELLS, HEADER_INDENT_CELLS, LEAST_BOX_CELLS,
    MARKS_CELLS, PANEL_GAUGE_CELLS, PICKER_MARK_CELLS, TOGGLE_CELLS, VALUE_GAP_CELLS,
};
use crate::looks::part_panel::{panel_columns, panel_of, tile_columns};
use crate::looks::part_tabs::part_tab_groups;
use crate::looks::ramp_graphs::UiColumnFacts;
use crate::window::targets::{UiTargetId, UiTargetRange};

/// How many place numbers the page has given out, from the first of its range.
#[derive(Default)]
pub(super) struct UiDetailsNumbers {
    given: u32,
}

impl UiDetailsNumbers {
    fn target(&mut self) -> UiTargetId {
        let target = UiTargetId(UiTargetRange::Page.first() + self.given);
        self.given += 1;
        target
    }
}

/// A page of the model's tabs, and the bars of buttons under them.
pub struct UiSourcedPage {
    pub tabs: Vec<PageTab>,
    pub bars: &'static [&'static Bar],
}

/// The page as the open set shows it on the tab of a name, else on its first, the cursor on the tab shown, its tab box
/// as tall as the longest of its tabs, so that the buttons under them are in one place from tab to tab, but on a page
/// of tiles, whose buttons are above them; None for a page of no tabs.
pub fn describe_sourced_page(
    page: &UiSourcedPage,
    name: Option<TabName>,
    document: &Document,
) -> Option<UiDetailsDescription> {
    let chosen = page.tabs.iter().position(|tab| Some(tab.name) == name).unwrap_or(0);
    let shown = page.tabs.get(chosen)?;
    let has_buttons_under = shown.above_tabs.is_empty();
    let mut measured = page.tabs.iter().filter(|_| has_buttons_under);
    let longest = measured.clone().map(|tab| lines_showing(tab, document)).max();
    let mut numbers = UiDetailsNumbers::default();
    let above_tabs = boxes_above_tabs(shown, document, &mut numbers);
    let mut tabs = UiTabRow::new(tab_labels(page, chosen, document, &mut numbers));
    page.show_tile_settings(&mut tabs, document, &mut numbers);
    let (mut groups, columns) = placed_tab(shown, document, &mut numbers);
    let tab_buttons = placed_buttons(shown.foot_bar, &mut numbers);
    let first_of_columns = groups.len();
    groups.extend(columns);
    let widest_of = if shown.tile.is_some() { widest_in_panel } else { widest_value };
    let table =
        shown.table.as_ref().map(|table| table_of(table, widest_of, document, &mut numbers));
    let cursor = tabs.labels.iter().find(|tab| tab.is_chosen).map(|tab| tab.target);
    let shown_columns: Vec<_> =
        groups.iter().skip(first_of_columns).flat_map(|group| &group.columns).collect();
    let panel = panel_of((shown, &tabs), &shown_columns, || numbers.target());
    let mut described = UiDetailsDescription {
        above_tabs,
        panel,
        tabs,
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
    };
    if let Some(list) = &shown.list {
        let first = u32::try_from(described.places().len() + 1).unwrap_or(u32::MAX);
        place_list(&mut described.groups, first_of_columns, list_of(list, first));
    }
    Some(described)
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

/// A tab's list put first in the first group of its columns, at a place among the page's groups, or in a group of its
/// own where the tab has no columns.
fn place_list(groups: &mut Vec<UiColumnGroupDescription>, at: usize, list: UiListDescription) {
    match groups.get_mut(at) {
        Some(group) => group.list = Some(list),
        None => groups.push(UiColumnGroupDescription {
            list: Some(list),
            ..UiColumnGroupDescription::new(Vec::new())
        }),
    }
}

/// The rows a list shows at once, and the cells its box is wide at least, room for a long name.
const SCROLLED_LIST_ROWS: u32 = 8;
const LIST_CELLS: u32 = 40;

/// A tab's list under its heading, the row that adds an item last, its rows' targets numbered from a first, as wide as a
/// long name at least.
fn list_of(list: &PageList, first: u32) -> UiListDescription {
    let mut described = UiListDescription::adding(list.heading, list.rows.clone(), first);
    if let Some(heading) = described.headings.first_mut() {
        heading.cells = heading.cells.max(LIST_CELLS);
    }
    described.shown_rows = Some(SCROLLED_LIST_ROWS);
    described
}

/// A tab's column groups above its columns, its places numbered on: its lines of fields, then one box of the fields of
/// its name and of its rows above its columns, where any shows.
fn groups_above_columns(
    tab: &PageTab,
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiColumnGroupDescription> {
    let lines: Vec<_> = tab.lines.iter().map(|line| line_fields(line, document, numbers)).collect();
    let header = lines.iter().any(|line| !line.is_empty()).then(|| header_group(&lines, &[]));
    let name = tab.typed_name.as_ref().map(|name| name_field(name, numbers.target()));
    let mut top: Vec<_> = name.into_iter().collect();
    top.extend(row_fields(&tab.top, document, numbers));
    let top = (!top.is_empty())
        .then(|| UiColumnGroupDescription::new(vec![column_of(None, top, UiColumnFrame::Unboxed)]));
    header.into_iter().chain(top).collect()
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

/// The groups above the columns of the tab shown and those of its columns, its places numbered on: one of the several
/// tabs of a part as its layout places it; any other tab with its first boxes as wide as each other, and its boxes with
/// graphs too.
fn placed_tab(
    tab: &PageTab,
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> (Vec<UiColumnGroupDescription>, Vec<UiColumnGroupDescription>) {
    if tab.label_in_part.is_some() {
        return part_tab_groups(tab, document, numbers);
    }
    let mut above = groups_above_columns(tab, document, numbers);
    let mut columns = column_groups(tab, document, numbers);
    let widest = measure_of_all(&tab.first_rows, document);
    align_first_boxes(&mut above, columns.first_mut(), widest);
    align_graphed_boxes(&mut columns);
    (above, columns)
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
        let described = |(place, column): (usize, &PageColumn)| {
            let mut shown = described_column(column, document, numbers)?;
            if tab.tile.is_some() && place == 0 {
                shown.heading = None;
            }
            Some(shown)
        };
        let columns: Vec<_> = placed.into_iter().enumerate().filter_map(described).collect();
        if !columns.is_empty() {
            groups.push(group_of(tab, columns));
        }
    }
    groups
}

impl UiSourcedPage {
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
                let buttons = placed_buttons(tab.foot_bar, numbers);
                label.settings = Some(UiTileSettings { columns, buttons });
            }
        }
    }
}

/// The buttons of a tab's own bar at the foot of its settings, each a place numbered on; none where it has no such bar.
/// Each is enabled until the window gives it its availability where the person is.
fn placed_buttons(bar: Option<&Bar>, numbers: &mut UiDetailsNumbers) -> Vec<UiPlacedButton> {
    let commands = bar.into_iter().flat_map(|bar| bar.commands());
    let placed = |command| UiPlacedButton {
        target: numbers.target(),
        button: UiBarButton::of(command, Availability::Enabled),
    };
    commands.map(placed).collect()
}

/// The fields of a line that show, each under the label the line gives it, else its own.
fn line_fields(
    line: &[PageField],
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiFieldDescription> {
    let mut fields = Vec::new();
    for (field, facts) in line.iter().zip(shown_facts(&line_rows(line), document)) {
        for shown in fields_of(&field.row, facts, numbers) {
            let label = field.label.map_or_else(|| shown.label.clone(), str::to_string);
            fields.push(UiFieldDescription { label, ..shown });
        }
    }
    fields
}

/// Lines of fields over a pattern's drawing: each column the fields at one place of every line, so that the fields of
/// every line start at the columns' starts, each field on its own line though the lines over it are shorter, and each
/// setting given at least the cells that other settings can make its value take.
fn header_group(
    lines: &[Vec<UiFieldDescription>],
    least: &[UiLeastValueCells],
) -> UiColumnGroupDescription {
    let widest = lines.iter().map(Vec::len).max().unwrap_or(0);
    let column = |place: usize| {
        let fields: Vec<_> = lines.iter().filter_map(|line| line.get(place).cloned()).collect();
        let measure = header_measure(&fields, least);
        let shorter = lines.iter().take_while(|line| line.len() <= place).count();
        UiColumnDescription {
            measure,
            blank_lines_above: shorter as u32,
            ..column_of(None, fields, UiColumnFrame::Unboxed)
        }
    };
    let columns = UiColumnGroupDescription::new((0..widest).map(column).collect());
    UiColumnGroupDescription { style: UiGroupStyle::Header, ..columns }
}

/// The least cells the value of a setting is given in a header: those of the widest value it has whatever is chosen for
/// another setting, so that choosing that one moves no field.
pub(crate) struct UiLeastValueCells {
    pub(crate) setting: SettingId,
    pub(crate) cells: u32,
}

/// The cells a header has across, and the least of the values of some of its settings.
pub(crate) struct UiHeaderRoom {
    pub(crate) cells: u32,
    pub(crate) least_values: Vec<UiLeastValueCells>,
}

/// A header's lines with more fields, which are always side by side: at the end of its last line where all of the header
/// then fits its room, else on a line of their own under it, as wide as the room at most.
pub(crate) fn header_groups(
    lines: &[Vec<UiFieldDescription>],
    more: Vec<UiFieldDescription>,
    room: &UiHeaderRoom,
) -> Vec<UiColumnGroupDescription> {
    let mut joined = lines.to_vec();
    if let Some(last) = joined.last_mut() {
        last.extend(more.iter().cloned());
    }
    let group = |lines: &[Vec<UiFieldDescription>]| header_group(lines, &room.least_values);
    let joined = group(&joined);
    if more.is_empty() || header_cells(&joined) <= room.cells {
        return vec![joined];
    }
    vec![group(lines), limited_header(group(&[more]), room.cells)]
}

/// The cells a header takes across: its indent, its columns and the gaps between them.
fn header_cells(header: &UiColumnGroupDescription) -> u32 {
    let column = |column: &UiColumnDescription| {
        column.measure.label_cells + column.measure.value_cells + HEADER_FIELD_EDGE_CELLS
    };
    let columns: u32 = header.columns.iter().map(column).sum();
    HEADER_INDENT_CELLS + columns + header_gaps(header)
}

/// The cells of the gaps between a header's columns.
fn header_gaps(header: &UiColumnGroupDescription) -> u32 {
    HEADER_GAP_CELLS * (header.columns.len() as u32).saturating_sub(1)
}

/// A header limited to a number of cells across: where it is wider, no column takes more than an equal share of them, so
/// that the window cuts a longer value.
fn limited_header(mut header: UiColumnGroupDescription, room: u32) -> UiColumnGroupDescription {
    if header_cells(&header) <= room {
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
    let choices = match &field.control {
        UiFieldControl::Choice { choices } => choices.as_ref(),
        _ => None,
    };
    let texts = choices.into_iter().flat_map(FieldPicker::shown_texts);
    texts.map(|text| cells(&text)).max().unwrap_or(0).max(widest_value(field, gauge_text))
}

/// The room a header's column takes: the widest of its fields, its label then the widest value it can show, so that a
/// column stays where it is whatever value is chosen.
fn header_measure(fields: &[UiFieldDescription], least: &[UiLeastValueCells]) -> UiColumnMeasure {
    let gauge_text = widest_gauge_text(fields);
    let least_of = |field: &UiFieldDescription| {
        let setting = field.subject.as_ref().and_then(UiFieldSubject::row).map(|(_, id)| id);
        let given = least.iter().filter(|value| Some(&value.setting) == setting.as_ref());
        given.map(|value| value.cells).max().unwrap_or(0)
    };
    let widest = |field| widest_header_value(field, gauge_text).max(least_of(field));
    let widths: Vec<(u32, u32)> =
        fields.iter().map(|field| (cells(&field.label), widest(field))).collect();
    let label_cells = widths.iter().map(|(label, _)| *label).max().unwrap_or(0);
    let whole = widths.iter().map(|(label, value)| label + value).max().unwrap_or(0);
    UiColumnMeasure { label_cells, value_cells: whole - label_cells, gauge_text }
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
/// fields; the box of its name's fields and its rows above its columns; its tallest column, at least as tall as the
/// fewest lines its columns take, its list among the first group of its columns; a blank line under each of them but a
/// line of fields with another under it; and its table under them.
fn lines_showing(tab: &PageTab, document: &Document) -> u32 {
    let name_line = u32::from(tab.typed_name.is_some());
    let lines_of = |column: &&PageColumn| {
        let fewest = u32::try_from(column.fewest_lines).unwrap_or(u32::MAX);
        match row_lines(&column.rows, document) {
            0 => fewest,
            fields => fewest.max(HEADING_LINES + fields),
        }
    };
    let group_lines = |group: Vec<&PageColumn>| group.iter().map(lines_of).max().unwrap_or(0);
    let mut columns: Vec<u32> = placed_groups(tab).into_iter().map(group_lines).collect();
    let list = tab.list.as_ref().map_or(0, |list| list_of(list, 0).lines());
    match columns.first_mut() {
        Some(first) => *first = (*first).max(list),
        None => columns.push(list),
    }
    let line_count = |line: &Vec<PageField>| u32::from(row_lines(&line_rows(line), document) > 0);
    let lines = tab.lines.iter().map(line_count).sum();
    let top = name_line + row_lines(&tab.top, document);
    let groups = [lines, top].into_iter().chain(columns);
    let shown: Vec<u32> = groups.filter(|lines| *lines > 0).collect();
    let gaps = u32::try_from(shown.len().saturating_sub(1)).unwrap_or(u32::MAX);
    let table = tab.table.as_ref().map_or(0, |table| table.rows.len() + TABLE_HEADING_LINES);
    shown.iter().sum::<u32>() + gaps + u32::try_from(table).unwrap_or(u32::MAX)
}

/// How many lines rows take for their objects as they are, as `row_fields` describes them, the line under a field and
/// the heading over it counted.
fn row_lines(rows: &[PageRow], document: &Document) -> u32 {
    let count = |(row, facts): (&PageRow, Option<ResolvedRow>)| match (row, facts) {
        (PageRow::Setting { .. }, None) | (PageRow::Heading(_), _) => 0,
        (_, Some(facts)) if facts.control == ControlKind::MultiPicker => {
            facts.choices.iter().flatten().count()
        }
        (_, Some(facts)) => 1 + usize::from(facts.remark.is_some()),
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

/// The page's tabs in order, each with its icon and its marks, the chosen one marked chosen, and the tab that is on its
/// part's tile with the field of the part's type: the chosen one of a part's several tabs, else the first of them.
fn tab_labels(
    page: &UiSourcedPage,
    chosen: usize,
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiTabLabel> {
    let flipped = |switch: &TabSwitch| {
        let flips = switch.flips.as_ref()?;
        Some(FieldId::Setting { rows: flips.rows.address(), setting: flips.setting })
    };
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
        is_group_start: place == 0 || tab.is_group_start,
        is_on: tab.switch.as_ref().map(|switch| switch.is_on),
        has_switch: tab.switch.as_ref().is_some_and(|switch| switch.flips.is_some()),
        tile: tab.tile.clone(),
        settings: None,
        name: Some(tab.name),
        flips: tab.switch.as_ref().and_then(flipped),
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

/// The measure of a column of rows, whether each shows or not.
fn measure_of_all(rows: &[PageRow], document: &Document) -> UiColumnMeasure {
    let mut numbers = UiDetailsNumbers::default();
    let facts = rows.iter().zip(all_facts(rows, document));
    let fields: Vec<_> =
        facts.flat_map(|(row, facts)| fields_of(row, facts, &mut numbers)).collect();
    column_measure(&fields, UiColumnFrame::Boxed)
}

/// The box above a page's columns (the page's name, the rows above its columns) and the first box of settings under it,
/// each with the room of the wider, and of the widest the first box can be, so that they are as wide as each other and
/// their values start in one line; a first box that is not one of settings stays as wide as it is.
fn align_first_boxes(
    above: &mut [UiColumnGroupDescription],
    columns: Option<&mut UiColumnGroupDescription>,
    widest: UiColumnMeasure,
) {
    let first = columns.and_then(|group| group.columns.first_mut());
    let Some(first) = first else { return };
    let is_settings = first.frame == UiColumnFrame::Unboxed;
    let spanning = above.iter_mut().filter(|group| group.style == UiGroupStyle::Columns);
    let columns = spanning.flat_map(|group| group.columns.iter_mut());
    for column in columns.filter(|column| !column.fields.is_empty()) {
        let shown_label = column.measure.label_cells.max(first.measure.label_cells);
        let label_cells = shown_label.max(widest.label_cells);
        let shown_value = column.measure.value_cells.max(first.measure.value_cells);
        let value_cells = shown_value.max(widest.value_cells);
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
    let fields = |(row, facts)| fields_of(row, facts, &mut numbers);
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
        let mut shown = fields_of(row, facts, numbers);
        if let Some(first) = shown.first_mut() {
            first.heading_above = heading.take();
        }
        fields.extend(shown);
    }
    fields
}

/// The fields of a row by its facts where it shows: a setting's under the label its column shows, or a switch under
/// each name it offers; a row of no setting by its text; a button by its command, enabled until the window gives it its
/// availability where it is; an audio input's level.
fn fields_of(
    row: &PageRow,
    facts: Option<ResolvedRow>,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiFieldDescription> {
    match row {
        PageRow::Setting { rows, setting } => {
            let Some(facts) = facts else { return Vec::new() };
            if facts.control == ControlKind::MultiPicker {
                return switches_of(&facts, (rows, *setting), numbers);
            }
            vec![setting_field((rows, *setting), &facts, numbers)]
        }
        PageRow::Fixed { label, text } => {
            let id = FieldId::Fixed(label);
            vec![UiFieldDescription::fixed(numbers.target(), id, label.to_string(), text.clone())]
        }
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

/// The field of a setting of rows by its facts, under the label its column shows.
fn setting_field(
    (rows, setting): (&SharedRows, SettingId),
    facts: &ResolvedRow,
    numbers: &mut UiDetailsNumbers,
) -> UiFieldDescription {
    let subject = Some(UiFieldSubject::setting(rows, setting));
    let label = rows.labels(facts).shown;
    UiFieldDescription { subject, ..field_of(facts, label, numbers.target()) }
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
        is_switched_off: row.is_switched_off,
        remark: row.remark.clone(),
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
/// its column gives the texts beside its gauges, and its source, also while the value is the field's own.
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
        _ => shown,
    }
}

/// Whether fields are switches alone, whose values are all one width.
fn are_switches(fields: &[UiFieldDescription]) -> bool {
    fields.iter().all(|field| matches!(field.control, UiFieldControl::Toggle { .. }))
}

/// A column's widths by its fields: its longest label, and the widest value any of them can show, with the marks after
/// it; a column in a box of its own no narrower than a box's least, but for a column of switches alone.
fn column_measure(fields: &[UiFieldDescription], frame: UiColumnFrame) -> UiColumnMeasure {
    let label_cells = fields.iter().map(|field| cells(&field.label)).max().unwrap_or(0);
    let gauge_text = widest_gauge_text(fields);
    let widest = |field| widest_value(field, gauge_text);
    let least = match frame {
        UiColumnFrame::Unboxed if !are_switches(fields) => {
            LEAST_BOX_CELLS.saturating_sub(label_cells)
        }
        _ => 0,
    };
    let value_cells = fields.iter().map(widest).max().unwrap_or(0) + MARKS_CELLS;
    UiColumnMeasure { label_cells, value_cells: value_cells.max(least), gauge_text }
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
    column.measure.value_cells = column.fields.iter().map(room).max().unwrap_or(0);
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
        blank_lines_above: 0,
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
    Some(UiFieldDescription { label: column.heading.clone(), ..switch })
}

/// A column of a tab with its fields that show; None where none shows.
fn described_column(
    column: &PageColumn,
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> Option<UiColumnDescription> {
    let switch = heading_switch(column, document, numbers);
    let fields = row_fields(&column.rows, document, numbers);
    if fields.is_empty() {
        return None;
    }
    let graph = column.graph.as_ref().and_then(|graph| {
        let facts = all_facts(&column.rows, document);
        UiColumnFacts { rows: &column.rows, facts: &facts }.picture(graph, document)
    });
    let shown = column_of(Some(&column.heading), fields, UiColumnFrame::Unboxed);
    Some(UiColumnDescription { switch, graph, ..shown })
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
