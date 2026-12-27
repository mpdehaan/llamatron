// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The details look worked out from the open set each time it is described: the model's tabs of a page, the chosen
//! tab's rows above its columns, its columns and blocks of fields and its table, each value as the session shows it with
//! where it comes from, and the page's name field above them where it has one. Every place is numbered in that order,
//! tabs first.

use std::cmp::Ordering;
use std::sync::Arc;

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::{ControlKind, Growth};
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::inherited::InheritedFrom;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::tab_name::TabName;
use llamatron_document::Document;
use llamatron_drawing::PICKED_MARK;
use llamatron_model::addresses::addressed::SharedRows;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::bars::Bar;
use llamatron_model::commands::command::Command;
use llamatron_model::fields::picker::{FieldPicker, PickerChoice};
use llamatron_model::fields::shown_numbers::whole_part;
use llamatron_model::fields::shown_rows::{gauge_texts, shown_row, ShownValue};
use llamatron_model::pages::lists::songs_by_name;
use llamatron_model::pages::page::PageGroup;
use llamatron_model::pages::page_tab::{
    ItemDetail, PageBlock, PageColumn, PageField, PageList, PageRow, PageTab, PageTable,
    PageTableColumn, PageTableRow, TabHead, TabItem, TabItemId, TabItems, TabSwitch,
};
use llamatron_session::exporting::WHOLE_PERCENT;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_strings::text::window::{MSG_WINDOW_ADD_ROW, MSG_WINDOW_NEW_SONG_ROW};
use llamatron_strings::{fill, labels, midi_devices, named, shown};

use crate::description::button_bar::UiBarButton;
use crate::description::details::{
    UiColumnDescription, UiColumnFrame, UiColumnGroupDescription, UiColumnMeasure,
    UiDetailHeadings, UiDetailsDescription, UiFieldControl, UiFieldDescription, UiFieldSubject,
    UiFieldTable, UiFieldTableRow, UiGroupStyle, UiInfoText, UiPairMeasure, UiPlacedButton,
    UiSecondPlace, UiTabBoxMeasure, UiTabLabel, UiTabRow, UiTileSettings, BLANK_ABOVE_LINES,
    HEADING_ABOVE_LINES,
};
use crate::description::list::{UiListDescription, UiListHeading, UiRowTint};
use crate::looks::info_box::fit_info_box;
use crate::looks::measures::{
    GAUGE_CELLS, GAUGE_SEGMENTS, LEAST_BOX_CELLS, LEAST_INFO_CELLS, MARKS_CELLS, PAIR_MARK_CELLS,
    PAIR_SECOND_CELLS, PANEL_GAUGE_CELLS, PICKER_MARK_CELLS, TOGGLE_CELLS, VALUE_GAP_CELLS,
};
use crate::looks::part_panel::{panel_columns, panel_of, tile_columns};
use crate::window::targets::{UiTargetId, UiTargetRange};

/// The set's songs by name, each stored by its name, the current one current, and last the row that adds a song,
/// which stores nothing.
fn song_choices(document: &Document) -> FieldPicker {
    let songs = songs_by_name(document.setlist());
    let current = songs.iter().position(|name| name == document.current_song_name());
    let keys = songs.iter().cloned().map(Some).chain(std::iter::once(None)).collect();
    let rows = songs.into_iter().chain(std::iter::once(MSG_WINDOW_NEW_SONG_ROW.to_string()));
    let choices = rows.map(PickerChoice::from_name).collect();
    FieldPicker { title: None, choices, current: current.unwrap_or_default(), keys, above: None }
}

/// How many place numbers the page has given out, from the first of its range.
#[derive(Default)]
struct UiDetailsNumbers {
    given: u32,
}

impl UiDetailsNumbers {
    fn target(&mut self) -> UiTargetId {
        let target = UiTargetId(UiTargetRange::Page.first() + self.given);
        self.given += 1;
        target
    }
}

/// A page of the model's tabs: its group, its tabs, and the item chosen on each tab that lists items.
pub struct UiSourcedPage {
    pub color: PageGroup,
    pub tabs: Vec<PageTab>,
    pub chosen_items: Vec<TabItemId>,
}

/// The page as the open set shows it on the tab of a name, else on its first, the cursor on the tab shown, its tab box
/// as tall as the longest of the tabs with the same buttons under them, so that those buttons are in one place from
/// tab to tab, but on a page of tiles, whose buttons are above them; None for a page of no tabs.
pub fn describe_sourced_page(
    page: &UiSourcedPage,
    name: Option<TabName>,
    document: &Document,
) -> Option<UiDetailsDescription> {
    let chosen = page.tabs.iter().position(|tab| Some(tab.name) == name).unwrap_or(0);
    let shown = page.tabs.get(chosen)?;
    let has_buttons_under = shown.above_tabs.is_empty();
    let with_its_buttons = page.tabs.iter().filter(|tab| tab.buttons == shown.buttons);
    let mut measured = with_its_buttons.filter(|_| has_buttons_under);
    let longest = measured.clone().map(|tab| tab_lines(tab, document)).max();
    let mut numbers = UiDetailsNumbers::default();
    let above_tabs = boxes_above_tabs(shown, document, &mut numbers);
    let mut tabs = UiTabRow::new(tab_labels(page, chosen, &mut numbers));
    page.show_tile_settings(&mut tabs, document, &mut numbers);
    let mut groups = groups_above_columns(shown, document, &mut numbers);
    let mut columns = page.column_groups(shown, document, &mut numbers);
    let tab_buttons = placed_buttons(shown.foot_bar, &mut numbers);
    let first_label = longest_label(&shown.first_rows, document);
    align_first_boxes(&mut groups, columns.first_mut(), first_label);
    let first_of_columns = groups.len();
    groups.extend(columns);
    let widest_of = if shown.tile.is_some() { widest_in_panel } else { widest_value };
    let table =
        shown.table.as_ref().map(|table| table_of(table, widest_of, document, &mut numbers));
    let cursor = tabs.labels.iter().find(|tab| tab.is_chosen).map(|tab| tab.target);
    let shown_columns: Vec<_> = groups.iter().flat_map(|group| &group.columns).collect();
    let panel = panel_of(shown, &shown_columns, || numbers.target());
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
        bars: shown.buttons,
        table,
        remarks: shown.remarks.iter().map(ToString::to_string).collect(),
        artwork: shown.artwork.clone(),
        ..UiDetailsDescription::new(page.color)
    };
    if let Some(list) = &shown.list {
        let first = u32::try_from(described.places().len() + 1).unwrap_or(u32::MAX);
        place_list(&mut described.groups, first_of_columns, list_of(list, first));
    }
    let (above, under) = described.groups.split_at_mut(first_of_columns);
    fit_info_box(above, under);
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
/// own where the tab has no columns, as More Generators has none.
fn place_list(groups: &mut Vec<UiColumnGroupDescription>, at: usize, list: UiListDescription) {
    match groups.get_mut(at) {
        Some(group) => group.list = Some(list),
        None => groups.push(UiColumnGroupDescription {
            list: Some(list),
            ..UiColumnGroupDescription::new(Vec::new())
        }),
    }
}

/// The rows a list that scrolls shows at once, and the cells every list's box is wide at least, room for a long name.
const SCROLLED_LIST_ROWS: u32 = 8;
const LIST_CELLS: u32 = 40;

/// A tab's list under its heading, the row that adds an item last, gray where there is none to add, its rows' targets
/// numbered from a first, as wide as a long name at least.
fn list_of(list: &PageList, first: u32) -> UiListDescription {
    let mut described = UiListDescription::adding(list.heading, list.rows.clone(), first);
    if let Some(heading) = described.headings.first_mut() {
        heading.cells = heading.cells.max(LIST_CELLS);
    }
    if let Some(adding) = described.rows.last_mut() {
        adding.tint = (!list.can_add).then_some(UiRowTint::Unavailable);
    }
    described.shown_rows = list.is_scrolled.then_some(SCROLLED_LIST_ROWS);
    described
}

/// A tab's column groups above its columns, its places numbered on: its lines of fields, then one box of the fields of
/// its name and of its rows above its columns, where any shows, and of its info text under them, where it has one.
fn groups_above_columns(
    tab: &PageTab,
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiColumnGroupDescription> {
    let lines: Vec<_> = tab.lines.iter().map(|line| line_fields(line, document, numbers)).collect();
    let header = lines.iter().any(|line| !line.is_empty()).then(|| header_group(&lines));
    let mut top =
        tab.head.as_ref().map_or_else(Vec::new, |head| head_fields(head, document, numbers));
    top.extend(row_fields(&tab.top, document, numbers));
    let info = tab.info.map(|text| UiInfoText { text: text.to_string(), spanned_boxes: 1 });
    let top = (!top.is_empty() || info.is_some()).then(|| {
        let column = column_of(None, top, UiColumnFrame::Unboxed);
        UiColumnGroupDescription::new(vec![UiColumnDescription { info, ..column }])
    });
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

impl UiSourcedPage {
    /// The groups of columns of one of its tabs while the item chosen there shows, its places numbered on: the names of
    /// its items, the item's columns and its own, then each row of its blocks, a column that shows nothing left out, and
    /// no group where none shows, as on the Mod Matrix's tab, where an empty group would stand above its table.
    fn column_groups(
        &self,
        tab: &PageTab,
        document: &Document,
        numbers: &mut UiDetailsNumbers,
    ) -> Vec<UiColumnGroupDescription> {
        let mut groups = Vec::new();
        let item = tab.items.as_ref().and_then(|items| items.shown(&self.chosen_items));
        let names = tab.items.as_ref().map(|items| items_column(items, item, numbers));
        let mut placed_groups = placed_groups(tab, item);
        if tab.tile.is_some() {
            placed_groups = vec![placed_groups.into_iter().flatten().collect()];
        }
        for placed in placed_groups {
            let described = |column: UiPlacedColumn| column.described(document, numbers);
            let columns: Vec<_> = placed.into_iter().filter_map(described).collect();
            if !columns.is_empty() {
                groups.push(group_of(tab, columns));
            }
        }
        match (names, groups.first_mut()) {
            (Some(names), Some(first)) => first.columns.insert(0, names),
            (Some(names), None) => groups.push(UiColumnGroupDescription::new(vec![names])),
            (None, _) => {}
        }
        groups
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
                let groups = self.column_groups(tab, document, numbers);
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

/// The column of a tab's items by their names, under its heading, each with what the list shows beside it, the one shown
/// marked, and the row that adds one last where a person adds to the list.
fn items_column(
    items: &TabItems,
    shown: Option<&TabItem>,
    numbers: &mut UiDetailsNumbers,
) -> UiColumnDescription {
    let details = items.items.iter().filter_map(|item| item.detail.as_ref());
    let detail_cells = details.map(|detail| cells(&detail.text)).max();
    let mut field = |item: &TabItem| {
        let is_shown = shown.is_some_and(|shown| shown.id == item.id);
        let mark = if is_shown { PICKED_MARK.trim_end() } else { "" };
        let control = match &item.detail {
            Some(ItemDetail { number, range, .. }) => {
                gauge_at(Growth::Even, *number, *range, detail_cells.unwrap_or(0))
            }
            None => UiFieldControl::Fixed,
        };
        let subject = UiFieldSubject::of(FieldId::Item(item.id.clone()));
        UiFieldDescription::edited(numbers.target(), item.name.clone(), control, subject)
            .with_value(beside_name(item.detail.as_ref(), detail_cells, mark))
    };
    let mut fields: Vec<_> = items.items.iter().map(&mut field).collect();
    if items.is_added_to {
        let label = MSG_WINDOW_ADD_ROW.to_string();
        fields.push(UiFieldDescription::fixed(
            numbers.target(),
            FieldId::NewItem,
            label,
            String::new(),
        ));
    }
    let detail_headings = items.detail_headings.as_ref().map(|headings| UiDetailHeadings {
        gauge: headings.gauge.clone(),
        text: headings.text.clone(),
    });
    // A list of names alone leaves room for the item's column beside it in every window; one with details may not.
    let frame = match detail_headings {
        Some(_) => UiColumnFrame::Unboxed,
        None => UiColumnFrame::Items,
    };
    UiColumnDescription { detail_headings, ..column_of(Some(&items.heading), fields, frame) }
}

/// The text a list shows after an item's name and its gauge: its detail's text and the mark of the item shown, the
/// marks in a line, a blank between them and the widest detail; an item with no detail in a list that has some leaves
/// the room of its gauge and its text blank.
fn beside_name(detail: Option<&ItemDetail>, detail_cells: Option<u32>, mark: &str) -> String {
    let Some(detail_cells) = detail_cells else { return mark.to_string() };
    let (gauge_room, text) = match detail {
        Some(detail) => (0, detail.text.as_str()),
        None => (GAUGE_CELLS + VALUE_GAP_CELLS, ""),
    };
    let text_room = (gauge_room + detail_cells) as usize;
    format!("{text:<text_room$} {mark}")
}

/// The fields of a line that show, each under the label the line gives it, else its own.
fn line_fields(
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

/// Lines of fields over a pattern's drawing: each column the fields at one place of every line, so that the fields of
/// every line start at the columns' starts, each field on its own line though the lines over it are shorter.
pub(crate) fn header_group(lines: &[Vec<UiFieldDescription>]) -> UiColumnGroupDescription {
    let widest = lines.iter().map(Vec::len).max().unwrap_or(0);
    let column = |place: usize| {
        let fields: Vec<_> = lines.iter().filter_map(|line| line.get(place).cloned()).collect();
        let measure = header_measure(&fields);
        let shorter = lines.iter().take_while(|line| line.len() <= place).count();
        UiColumnDescription {
            measure,
            blank_lines_above: shorter as u32,
            ..column_of(None, fields, UiColumnFrame::Unboxed)
        }
    };
    UiColumnGroupDescription {
        list: None,
        columns: (0..widest).map(column).collect(),
        style: UiGroupStyle::Header,
    }
}

/// The cells a header's field's value takes at its widest: a choice's the widest of all it can show, a value from above
/// that another field changes too.
fn widest_header_value(field: &UiFieldDescription) -> u32 {
    let choices = match &field.control {
        UiFieldControl::Choice { choices } => choices.as_ref(),
        _ => None,
    };
    let texts = choices.into_iter().flat_map(FieldPicker::shown_texts);
    texts.map(|text| cells(&text)).max().unwrap_or(0).max(widest_value(field))
}

/// The room a header's column takes: the widest of its fields, its label then the widest value it can show, so that a
/// column stays where it is whatever value is chosen.
fn header_measure(fields: &[UiFieldDescription]) -> UiColumnMeasure {
    let widths: Vec<(u32, u32)> =
        fields.iter().map(|field| (cells(&field.label), widest_header_value(field))).collect();
    let label_cells = widths.iter().map(|(label, _)| *label).max().unwrap_or(0);
    let whole = widths.iter().map(|(label, value)| label + value).max().unwrap_or(0);
    UiColumnMeasure {
        label_cells,
        value_cells: whole - label_cells,
        gauge_text_cells: 0,
        pair: None,
    }
}

/// The cells a field's value takes as it shows now, with where a value from above comes from.
fn shown_value_cells(field: &UiFieldDescription) -> u32 {
    cells(&field.value_text) + source_cells(field)
}

/// The cells of where a field's value comes from and the gap before it; none where it is the field's own.
fn source_cells(field: &UiFieldDescription) -> u32 {
    field.source_text.as_deref().map_or(0, |source| VALUE_GAP_CELLS + cells(source))
}

/// The rows of a line of fields, in order.
fn line_rows(line: &[PageField]) -> Vec<PageRow> {
    line.iter().map(|field| field.row.clone()).collect()
}

/// The lines a tab takes on the glass, those of its item that takes the most where it lists items, so that it keeps its
/// size from item to item.
fn tab_lines(tab: &PageTab, document: &Document) -> u32 {
    match &tab.items {
        Some(list) => {
            let lines = list.items.iter().map(|item| lines_showing(tab, Some(item), document));
            lines.max().unwrap_or(0)
        }
        None => lines_showing(tab, None, document),
    }
}

/// The lines a tab takes on the glass while an item shows, counted from the fields it shows without describing its rows:
/// its lines of fields; the box of its name's fields, its rows above its columns and its info text; its tallest column,
/// at least as tall as the fewest lines its columns take, its list or its items among the first group of its columns; a
/// blank line under each of them but a line of fields with another under it; and its table under them.
fn lines_showing(tab: &PageTab, item: Option<&TabItem>, document: &Document) -> u32 {
    let head = tab.head.as_ref().map_or(0, |head| {
        let fields = head_fields(head, document, &mut UiDetailsNumbers::default());
        fields.iter().map(UiFieldDescription::lines).sum()
    });
    let lines_of = |column: &UiPlacedColumn| match row_lines(&column.rows, document) {
        0 => 0,
        fields => column.blank_lines_above + HEADING_LINES + fields,
    };
    let group_lines = |group: Vec<UiPlacedColumn>| {
        group.iter().map(|column| column.fewest_lines.max(lines_of(column))).max().unwrap_or(0)
    };
    let mut columns: Vec<u32> = placed_groups(tab, item).into_iter().map(group_lines).collect();
    let list = tab.list.as_ref().map_or(0, |list| list_of(list, 0).lines());
    let items = tab.items.as_ref().map_or(0, item_lines);
    match columns.first_mut() {
        Some(first) => *first = (*first).max(list).max(items),
        None => columns.push(list.max(items)),
    }
    let line_count = |line: &Vec<PageField>| u32::from(row_lines(&line_rows(line), document) > 0);
    let lines = tab.lines.iter().map(line_count).sum();
    let top = head + row_lines(&tab.top, document) + u32::from(tab.info.is_some());
    let groups = [lines, top].into_iter().chain(columns);
    let shown: Vec<u32> = groups.filter(|lines| *lines > 0).collect();
    let gaps = u32::try_from(shown.len().saturating_sub(1)).unwrap_or(u32::MAX);
    let table = tab.table.as_ref().map_or(0, |table| table.rows.len() + TABLE_HEADING_LINES);
    shown.iter().sum::<u32>() + gaps + u32::try_from(table).unwrap_or(u32::MAX)
}

/// The lines a tab's list of items takes: its heading's, one an item and the one that adds another.
fn item_lines(items: &TabItems) -> u32 {
    let names = u32::try_from(items.items.len()).unwrap_or(u32::MAX);
    names + HEADING_LINES + u32::from(items.is_added_to)
}

/// How many lines rows take for their objects as they are, as `row_fields` describes them, the line under a field and
/// the heading or the blank line over it counted.
fn row_lines(rows: &[PageRow], document: &Document) -> u32 {
    let count = |(row, facts): (&PageRow, Option<ResolvedRow>)| match (row, facts) {
        (PageRow::Setting { .. }, None) | (PageRow::Heading(_) | PageRow::BlankLine, _) => 0,
        (_, Some(facts)) if facts.control == ControlKind::MultiPicker => switch_count(&facts),
        (_, Some(facts)) => 1 + usize::from(facts.remark.is_some()),
        _ => 1,
    };
    let mut lines = 0;
    let mut lines_above = 0;
    for (row, facts) in rows.iter().zip(shown_facts(rows, document)) {
        let of_row = u32::try_from(count((row, facts))).unwrap_or(u32::MAX);
        match row {
            PageRow::Heading(_) => lines_above = HEADING_ABOVE_LINES,
            PageRow::BlankLine => lines_above = BLANK_ABOVE_LINES,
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

/// The page's tabs in order, each with its icon and its marks, the chosen one marked chosen.
fn tab_labels(
    page: &UiSourcedPage,
    chosen: usize,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiTabLabel> {
    let flipped = |switch: &TabSwitch| FieldId::Setting {
        rows: switch.flips.rows.address(),
        setting: switch.flips.setting,
    };
    let label = |(place, tab): (usize, &PageTab)| UiTabLabel {
        target: numbers.target(),
        icon: tab.name.icon(),
        title: tab.shown_title(),
        is_chosen: place == chosen,
        is_group_start: place == 0 || tab.is_group_start,
        is_on: tab.switch.as_ref().map(|switch| switch.is_on),
        tile: tab.tile.clone(),
        settings: None,
        name: Some(tab.name),
        flips: tab.switch.as_ref().map(flipped),
    };
    page.tabs.iter().enumerate().map(label).collect()
}

/// The fields of what stands first above a tab's columns: the current song's choice where the page offers it, then the
/// page's name, typed in a field of its own.
fn head_fields(
    head: &TabHead,
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiFieldDescription> {
    let (TabHead::Name(name) | TabHead::CurrentSong(name)) = head;
    let mut named = |label: &str, control: UiFieldControl, id: FieldId| {
        let subject = UiFieldSubject::of(id);
        UiFieldDescription::edited(numbers.target(), label.to_string(), control, subject)
            .with_value(name.clone())
    };
    let songs = matches!(head, TabHead::CurrentSong(_)).then(|| {
        let control = UiFieldControl::Choice { choices: Some(song_choices(document)) };
        named(labels::MSG_ACTIVE_SONG_LABEL, control, FieldId::CurrentSong)
    });
    let own = named(labels::MSG_NAME_LABEL, UiFieldControl::Typed, FieldId::Name);
    songs.into_iter().chain([own]).collect()
}

/// The cells of the longest label of the settings among rows, whether each shows or not.
fn longest_label(rows: &[PageRow], document: &Document) -> u32 {
    let label = |(row, facts): (&PageRow, Option<ResolvedRow>)| match row {
        PageRow::Setting { rows, .. } => Some(cells(&rows.labels(&facts?).shown)),
        PageRow::Fixed { .. }
        | PageRow::Heading(_)
        | PageRow::Button { .. }
        | PageRow::InputLevel { .. }
        | PageRow::BlankLine => None,
    };
    rows.iter().zip(all_facts(rows, document)).filter_map(label).max().unwrap_or(0)
}

/// The box above a page's columns (the page's name, the rows above its columns) and the first box of settings under it,
/// each with the room of the wider, and of the longest label the first box can have, so that they are as wide as each
/// other and their values start in one line; a list of a tab's items under it stays as wide as it is. A box that ends
/// with the tab's info text is as wide as such a text needs, and lines up the first box's values with its own and leaves
/// it as wide as its own values need.
fn align_first_boxes(
    above: &mut [UiColumnGroupDescription],
    columns: Option<&mut UiColumnGroupDescription>,
    longest_label: u32,
) {
    let first = columns.and_then(|group| group.columns.first_mut());
    let Some(first) = first else { return };
    let is_settings = first.frame == UiColumnFrame::Unboxed;
    let spanning = above.iter_mut().filter(|group| group.style == UiGroupStyle::Columns);
    let columns = spanning.flat_map(|group| group.columns.iter_mut());
    for column in columns.filter(|column| !column.fields.is_empty()) {
        let shown_label = column.measure.label_cells.max(first.measure.label_cells);
        let label_cells = shown_label.max(longest_label);
        let value_cells = column.measure.value_cells.max(first.measure.value_cells);
        let (above_cells, first_cells) = match column.info {
            Some(_) => {
                let least = LEAST_INFO_CELLS.saturating_sub(label_cells);
                (value_cells.max(least), first.measure.value_cells)
            }
            None => (value_cells, value_cells),
        };
        column.measure =
            UiColumnMeasure { label_cells, value_cells: above_cells, ..column.measure };
        if is_settings {
            first.measure =
                UiColumnMeasure { label_cells, value_cells: first_cells, ..first.measure };
        }
    }
}

/// The fields of rows, each that shows for its object as it is, in order, the first one after a heading or a blank line
/// under it.
fn row_fields(
    rows: &[PageRow],
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiFieldDescription> {
    let mut fields = Vec::new();
    let mut heading = None;
    let mut is_blank_above = false;
    for (row, facts) in rows.iter().zip(shown_facts(rows, document)) {
        match row {
            PageRow::Heading(text) => heading = Some(text.clone()),
            PageRow::BlankLine => is_blank_above = true,
            _ => {}
        }
        let mut shown = fields_of(row, facts, document, numbers);
        if let Some(first) = shown.first_mut() {
            first.heading_above = heading.take();
            first.is_blank_above = std::mem::take(&mut is_blank_above);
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
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiFieldDescription> {
    match row {
        PageRow::Setting { rows, setting } => {
            let Some(facts) = facts else { return Vec::new() };
            if facts.control == ControlKind::MultiPicker {
                return switches_of(&facts, (rows, *setting), numbers);
            }
            let field = setting_field((rows, *setting), &facts, numbers);
            let second = second_place(rows, &facts, document, numbers);
            vec![UiFieldDescription { second, ..field }]
        }
        PageRow::Fixed { label, text } => {
            let id = FieldId::Fixed(label);
            vec![UiFieldDescription::fixed(numbers.target(), id, label.to_string(), text.clone())]
        }
        PageRow::Heading(_) | PageRow::BlankLine => Vec::new(),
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

/// The second place of the line of a field, by its facts, where the line has one: the second setting's field where it
/// shows, its source the line's; and the widest of the first field's choices.
fn second_place(
    rows: &SharedRows,
    first: &ResolvedRow,
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> Option<UiSecondPlace> {
    let setting = first.second_field?;
    let facts = rows.row(document.scope(), setting).filter(|facts| facts.is_visible);
    let field = facts.map(|facts| {
        let field = setting_field((rows, setting), &facts, numbers);
        UiFieldDescription { source_text: None, ..field }
    });
    let names = first.choices.iter().flatten().map(|choice| cells(&choice.label));
    Some(UiSecondPlace { field: field.map(Box::new), first_cells: names.max().unwrap_or(0) })
}

/// A row of several names a switch each: a switch under each name it offers that can be taken, on where the object
/// stores the name, as the draws a scene starts again; where it offers none, the row's word for that, as "No draws
/// configured", standing alone.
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
    match unset_text_alone(row) {
        Some(text) => {
            let id = FieldId::NoSwitches { rows: rows.address(), setting };
            vec![UiFieldDescription::fixed(numbers.target(), id, text.clone(), String::new())]
        }
        None => offered_switches(row).map(switch).collect(),
    }
}

/// The names a row of switches offers that can be taken.
fn offered_switches(row: &ResolvedRow) -> impl Iterator<Item = &LabeledChoice> {
    row.choices.iter().flatten().filter(|choice| !row.unavailable.contains(&choice.value))
}

/// The row's word for offering no name, where it offers none and has such a word, which stands alone in its switches'
/// place.
fn unset_text_alone(row: &ResolvedRow) -> Option<&String> {
    row.unset_text.as_ref().filter(|_| offered_switches(row).next().is_none())
}

/// How many fields a row of switches shows: a switch a name it offers, or its word for none standing alone.
fn switch_count(row: &ResolvedRow) -> usize {
    match unset_text_alone(row) {
        Some(_) => 1,
        None => offered_switches(row).count(),
    }
}

/// A row as its field shows it under a label, its value as the session shows it with its source apart, and how it is
/// changed; what it changes is the caller's to give.
pub(crate) fn field_of(row: &ResolvedRow, label: String, target: UiTargetId) -> UiFieldDescription {
    let ShownValue { text, source } = shown_row(row);
    UiFieldDescription {
        target,
        label,
        value_text: text,
        control: control_of(row),
        source_text: source.and_then(InheritedFrom::source_text),
        is_locked: row.locked.is_some(),
        remark: row.remark.clone(),
        heading_above: None,
        is_blank_above: false,
        second: None,
        is_loading: false,
        subject: None,
    }
}

/// How a row's field is changed, as its row draws it.
fn control_of(row: &ResolvedRow) -> UiFieldControl {
    if row.locked.is_some() {
        return UiFieldControl::Fixed;
    }
    match row.control {
        ControlKind::Toggle => UiFieldControl::Toggle { is_on: row.is_on() },
        ControlKind::Prompted => UiFieldControl::Prompted,
        ControlKind::OwnEditor => UiFieldControl::OwnEditor,
        ControlKind::MultiPicker => UiFieldControl::MultiPicker,
        _ if row.gauge().is_some() => gauge_of(row),
        ControlKind::TextArea(area) => UiFieldControl::TextArea(area),
        _ if row.choices.is_some() => {
            UiFieldControl::Choice { choices: Some(FieldPicker::of(row)) }
        }
        ControlKind::Typed => UiFieldControl::Typed,
        _ => UiFieldControl::Stepped,
    }
}

/// A row's gauge: the number that plays, else what it shows while left out, with the cells of the widest text it can
/// show.
fn gauge_of(row: &ResolvedRow) -> UiFieldControl {
    let growth = row.gauge().map_or(Growth::Even, |gauge| gauge.growth);
    let (number, range) = row.choice_place().unwrap_or_else(|| gauge_number(row));
    let texts = gauge_texts(row);
    gauge_at(growth, number, range, texts.iter().map(|text| cells(text)).max().unwrap_or(0))
}

/// A gauge of a share of a whole in percent, with room for its widest text.
pub(crate) fn percent_gauge(percent: i64) -> UiFieldControl {
    gauge_at(Growth::Even, percent, (0, WHOLE_PERCENT), cells(&shown::percent(WHOLE_PERCENT)))
}

/// A gauge at a number of its range: its lit segments are those between where it fills from and the number, as far
/// along as its growth puts it. It fills from zero, marked there, where its range runs either side of zero, else from
/// its lowest; a number off that place lights one segment at least.
fn gauge_at(growth: Growth, number: i64, range: (i64, i64), widest_cells: u32) -> UiFieldControl {
    let segments_to = |at: i64| growth.share(at, range) * f64::from(GAUGE_SEGMENTS);
    let zero_at = (range.0 < 0 && range.1 > 0)
        .then(|| (segments_to(0).round() as u32).clamp(1, GAUGE_SEGMENTS - 1));
    let origin = if zero_at.is_some() { 0 } else { range.0 };
    let start = zero_at.unwrap_or(0);
    let (lit_from, lit_to) = match number.cmp(&origin) {
        Ordering::Less => ((segments_to(number).floor() as u32).min(start - 1), start),
        Ordering::Equal => (start, start),
        Ordering::Greater => (start, (segments_to(number).ceil() as u32).max(start + 1)),
    };
    UiFieldControl::Gauge { lit_from, lit_to, zero_at, widest_cells }
}

/// A gauge's number and its range: the number that plays, else what it shows while left out, else its lowest.
fn gauge_number(row: &ResolvedRow) -> (i64, (i64, i64)) {
    let (lowest, highest) = row.range.unwrap_or_default();
    let unset = row.unset_value.as_ref().and_then(whole_part);
    let number = whole_part(row.played()).or(unset).unwrap_or(lowest).clamp(lowest, highest);
    (number, (lowest, highest))
}

/// The cells a field's value takes at its widest, of a line of one field: its value with its source, or any of its
/// picker's choices; an area of text its own columns, whatever its lines contain; a switch its square with its source; a
/// gauge its widest text and its segments.
fn widest_value(field: &UiFieldDescription) -> u32 {
    let shown = shown_value_cells(field);
    match &field.control {
        UiFieldControl::Choice { choices: Some(choices) } => {
            let widest = choices.choices.iter().map(|choice| cells(&choice.name)).max();
            shown.max(widest.unwrap_or(0))
        }
        UiFieldControl::TextArea(area) => area.columns,
        UiFieldControl::Toggle { .. } => shown.max(TOGGLE_CELLS + source_cells(field)),
        UiFieldControl::Gauge { widest_cells, .. } => {
            shown.max(*widest_cells) + GAUGE_CELLS + VALUE_GAP_CELLS
        }
        UiFieldControl::Level { .. } => GAUGE_CELLS,
        _ => shown,
    }
}

/// The cells of the widest text that any gauge of some fields can show, none where they have no gauge.
fn widest_gauge_text(fields: &[UiFieldDescription]) -> u32 {
    let texts = fields.iter().filter_map(|field| match field.control {
        UiFieldControl::Gauge { widest_cells, .. } => {
            Some(widest_cells.max(cells(&field.value_text)))
        }
        _ => None,
    });
    texts.max().unwrap_or(0)
}

/// The widths of a column's lines of two values: every first value as wide as the widest any of them can show, and the
/// second's room; None for a column with no such line.
fn pair_measure(fields: &[UiFieldDescription]) -> Option<UiPairMeasure> {
    let firsts = fields.iter().filter_map(|field| Some(field.second.as_ref()?.first_cells));
    Some(UiPairMeasure { first_cells: firsts.max()?, second_cells: PAIR_SECOND_CELLS })
}

/// A column's widths by its fields: its longest label, and the widest line of values any of them can show, with the
/// marks after it; a column in a box of its own no narrower than a box's least.
fn column_measure(fields: &[UiFieldDescription], frame: UiColumnFrame) -> UiColumnMeasure {
    let label_cells = fields.iter().map(|field| cells(&field.label)).max().unwrap_or(0);
    let pair = pair_measure(fields);
    let widest = |field: &UiFieldDescription| match (&field.second, pair) {
        (Some(_), Some(UiPairMeasure { first_cells, second_cells })) => {
            let source = field.source_text.as_deref().map_or(0, cells);
            first_cells + PAIR_MARK_CELLS + second_cells + PAIR_MARK_CELLS + source
        }
        _ => widest_value(field),
    };
    let least = match frame {
        UiColumnFrame::Unboxed => LEAST_BOX_CELLS.saturating_sub(label_cells),
        UiColumnFrame::Boxed | UiColumnFrame::Joined | UiColumnFrame::Items => 0,
    };
    let value_cells = fields.iter().map(widest).max().unwrap_or(0) + MARKS_CELLS;
    UiColumnMeasure {
        label_cells,
        value_cells: value_cells.max(least),
        gauge_text_cells: widest_gauge_text(fields),
        pair,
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
fn widest_in_panel(field: &UiFieldDescription) -> u32 {
    let narrower = match field.control {
        UiFieldControl::Gauge { .. } | UiFieldControl::Level { .. } => {
            GAUGE_CELLS - PANEL_GAUGE_CELLS
        }
        _ => 0,
    };
    widest_value(field) - narrower
}

/// A column on a page of tiles, whose boxes leave room only for the marks that their fields show.
pub(super) fn tiled_column_of(
    heading: Option<&str>,
    fields: Vec<UiFieldDescription>,
    frame: UiColumnFrame,
) -> UiColumnDescription {
    let mut column = column_of(heading, fields, frame);
    if column.measure.pair.is_none() {
        let shown = column.fields.iter().map(|field| widest_in_panel(field) + marks_cells(field));
        column.measure.value_cells = shown.max().unwrap_or(0);
    }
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
        detail_headings: None,
        measure: column_measure(&fields, frame),
        fields,
        info: None,
        heading_target: None,
        blank_lines_above: 0,
        frame,
    }
}

/// The lines a table of fields takes beyond its rows: its heading over them.
const TABLE_HEADING_LINES: usize = 1;

/// The lines the heading of a box takes.
pub(super) const HEADING_LINES: u32 = 1;

/// A column of a tab as the window places it: its heading, its rows, the blank lines above it so that its heading is
/// beside one lower in the column before it, the box it is in, and the fewest lines it takes.
struct UiPlacedColumn {
    heading: String,
    rows: Vec<PageRow>,
    blank_lines_above: u32,
    frame: UiColumnFrame,
    fewest_lines: u32,
}

impl UiPlacedColumn {
    /// A column of a tab's own, standing in a frame.
    fn new(column: &PageColumn, frame: UiColumnFrame) -> UiPlacedColumn {
        UiPlacedColumn {
            heading: column.heading.clone(),
            rows: column.rows.clone(),
            blank_lines_above: column.blank_lines_above,
            frame,
            fewest_lines: u32::try_from(column.fewest_lines).unwrap_or(u32::MAX),
        }
    }

    /// The column with its fields that show; None where none shows.
    fn described(
        self,
        document: &Document,
        numbers: &mut UiDetailsNumbers,
    ) -> Option<UiColumnDescription> {
        let fields = row_fields(&self.rows, document, numbers);
        let first = fields.first().filter(|first| moves_box(first));
        let heading_target = first.map(|first| first.target);
        (!fields.is_empty()).then(|| UiColumnDescription {
            heading_target,
            blank_lines_above: self.blank_lines_above,
            ..column_of(Some(&self.heading), fields, self.frame)
        })
    }
}

/// A tab's groups of columns as the window places them while an item shows, one above another: the item's columns and
/// the tab's own where it has any, a new group at each column that starts a row, then its blocks side by side where it
/// has any.
fn placed_groups(tab: &PageTab, item: Option<&TabItem>) -> Vec<Vec<UiPlacedColumn>> {
    let mut groups: Vec<Vec<UiPlacedColumn>> = Vec::new();
    for column in item.into_iter().flat_map(|item| &item.columns).chain(&tab.columns) {
        let placed = UiPlacedColumn::new(column, UiColumnFrame::Unboxed);
        match groups.last_mut() {
            Some(group) if !column.is_row_start => group.push(placed),
            _ => groups.push(vec![placed]),
        }
    }
    let blocks: Vec<UiPlacedColumn> = tab.blocks.iter().flat_map(placed_block).collect();
    groups.extend((!blocks.is_empty()).then_some(blocks));
    groups
}

/// A block as every block is placed, in one box: its first column, and each further one joined beside it, lowered so
/// that its heading is in line with the one over a group of the first's rows, where one is.
fn placed_block(block: &PageBlock) -> Vec<UiPlacedColumn> {
    let is_heading = |row: &PageRow| matches!(row, PageRow::Heading(_));
    let rows_before = block.first.rows.iter().position(is_heading);
    let rows_before = rows_before.and_then(|rows| u32::try_from(rows).ok());
    // Under the block's heading and those rows, the heading of the group is the last of its lines.
    let lowered = rows_before.map_or(0, |rows| HEADING_LINES + rows + HEADING_ABOVE_LINES - 1);
    let joined = |column: &PageColumn| UiPlacedColumn {
        blank_lines_above: lowered,
        ..UiPlacedColumn::new(column, UiColumnFrame::Joined)
    };
    let first = UiPlacedColumn::new(&block.first, UiColumnFrame::Boxed);
    std::iter::once(first).chain(block.further.iter().map(joined)).collect()
}

/// Whether a drag of a field moves the box it is in, as that of an FX slot's Type does.
fn moves_box(field: &UiFieldDescription) -> bool {
    let place = field.id().cloned().map(Focus::Field);
    place.is_some_and(|place| place.effect_block_head_of().is_some())
}

/// A table's fields, row by row, each cell under its full label, each column as wide as the widest value it can show.
fn table_of(
    table: &PageTable,
    widest_of: fn(&UiFieldDescription) -> u32,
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
    let heading = |(at, column): (usize, &PageTableColumn)| {
        let shown = rows.iter().filter_map(|row| row.cells.get(at)?.as_ref()).map(widest_of);
        let widest = column.values.iter().map(|value| cells(value)).chain(shown).max();
        let width = cells(column.heading).max(widest.unwrap_or(0));
        UiListHeading::new(column.heading, width)
    };
    let columns = table.columns.iter().enumerate().map(heading).collect();
    UiFieldTable { columns, label_cells, rows }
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
            heading(labels::MSG_WIZARD_PART_LABEL),
            heading(labels::MSG_WIZARD_VOICING_LABEL),
            row(labels::MSG_WIZARD_ROLE_LABEL),
            heading(labels::MSG_WIZARD_PART_LABEL),
        ];
        let fields = row_fields(&rows, &document, &mut UiDetailsNumbers::default());
        let headings: Vec<_> = fields.iter().map(|field| field.heading_above.as_deref()).collect();
        assert_eq!(headings, [None, Some(labels::MSG_WIZARD_VOICING_LABEL)]);
        let drawn: u32 = fields.iter().map(UiFieldDescription::lines).sum();
        assert_eq!(row_lines(&rows, &document), drawn);
    }
}
