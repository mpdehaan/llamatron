// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The details look worked out from the open set each time it is described: the model's tabs of a page, the chosen
//! tab's rows above its columns, its columns and blocks of fields and its table, each value as the session shows it with
//! where it comes from, and the page's name field above them where it has one. Every place is numbered in that order,
//! tabs first.

use std::sync::Arc;

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::{ControlKind, Growth};
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::SettingId;
use llamatron_document::Document;
use llamatron_drawing::PICKED_MARK;
use llamatron_model::addresses::addressed::SharedRows;
use llamatron_model::fields::shown_numbers::whole_part;
use llamatron_model::fields::shown_rows::{shown_row, ShownValue};
use llamatron_model::objects::naming::name_order;
use llamatron_model::pages::page_tab::{
    PageBlock, PageColumn, PageList, PageRow, PageTab, PageTable, PageTableColumn, PageTableRow,
    TabHead,
};
use llamatron_strings::text::window::MSG_WINDOW_NEW_SONG_ROW;
use llamatron_strings::{fill, labels, named};

use crate::description::details::{
    UiColumnDescription, UiColumnFrame, UiColumnGroupDescription, UiColumnMeasure,
    UiDetailsDescription, UiFieldChoice, UiFieldChoices, UiFieldControl, UiFieldDescription,
    UiFieldEdit, UiFieldTable, UiFieldTableRow, UiPageColor, UiPageStripe, UiTabBoxMeasure,
    UiTabLabel, UiTextArea,
};
use crate::description::list::{UiListDescription, UiListHeading};
use crate::looks::lists::songs_by_name;
use crate::looks::tab_ids::tab_id;
use crate::window::targets::{UiTargetId, UiTargetRange};

/// The cells a switch's square takes, a character and a half wide on the glass (`--toggle-size`), in whole cells.
const TOGGLE_CELLS: u32 = 2;
/// The cells a gauge takes before its value: its ten segments (`--gauge-cells`) and the cell after them.
const GAUGE_CELLS: u32 = 11;
/// The cell between a value and where it comes from (`.field .value`'s gap).
const SOURCE_GAP_CELLS: u32 = 1;

/// The fields a page shows above one of its tabs' columns: the name typed in its own field, and before it, on the set's
/// Song tab, the choice of the current song among the set's.
struct UiHeadFields {
    songs: Option<UiFieldChoices>,
    name: String,
}

impl UiHeadFields {
    /// The fields of what stands above a tab: the object's name, or the current song's choice and name.
    fn of(head: &TabHead, document: &Document) -> UiHeadFields {
        match head {
            TabHead::Name(name) => UiHeadFields { songs: None, name: name.clone() },
            TabHead::CurrentSong(name) => {
                UiHeadFields { songs: Some(song_choices(document)), name: name.clone() }
            }
        }
    }
}

/// The set's songs by name, the current one current, and last the row that adds a song.
fn song_choices(document: &Document) -> UiFieldChoices {
    let songs = songs_by_name(document);
    let current = songs.iter().position(|name| name == document.current_song_name());
    let rows = songs.into_iter().chain(std::iter::once(MSG_WINDOW_NEW_SONG_ROW.to_string()));
    let choices = rows.map(|name| UiFieldChoice { name, description: None }).collect();
    UiFieldChoices {
        choices,
        current: u32::try_from(current.unwrap_or_default()).unwrap_or_default(),
    }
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

    /// A tab's or a side's label, of a kind the window draws, its target the next number, neither chosen nor starting a
    /// group; none for a tab of another kind, which still takes its number.
    fn tab_label(&mut self, title: &str, color: UiPageColor) -> Option<UiTabLabel> {
        let target = self.target();
        let id = tab_id(title, color)?;
        let title = title.to_string();
        Some(UiTabLabel { target, id, title, is_chosen: false, is_group_start: false, is_on: None })
    }
}

/// A page's row of sides, such as a track's Track and Instrument, each by its title, and the side shown.
pub struct UiSides {
    pub titles: &'static [&'static str],
    pub chosen: usize,
}

/// A page of the model's tabs: its stripe, its sides where it has them, and its tabs.
pub struct UiSourcedPage {
    pub stripe: UiPageStripe,
    pub sides: Option<UiSides>,
    pub tabs: Vec<PageTab>,
}

/// The page as the open set shows it on the tab of a title, else on its first, the cursor on the tab shown, the sides
/// numbered first where it has them, its tab box as tall as its tallest tab's lines, so that it keeps its size from tab
/// to tab; None for a page of no tabs.
pub fn describe_sourced_page(
    page: UiSourcedPage,
    title: Option<&str>,
    document: &Document,
) -> Option<UiDetailsDescription> {
    let chosen = page.tabs.iter().position(|tab| Some(tab.label.as_str()) == title).unwrap_or(0);
    let tallest = page.tabs.iter().map(|tab| tab_lines(tab, document)).max().unwrap_or(0);
    let shown = page.tabs.get(chosen)?;
    let mut numbers = UiDetailsNumbers::default();
    let color = page.stripe.color;
    let sides = page.sides.as_ref().map(|sides| side_labels(sides, color, &mut numbers));
    let tabs = tab_labels(&page, chosen, &mut numbers);
    let head = shown.head.as_ref().map(|head| UiHeadFields::of(head, document));
    let mut groups: Vec<_> = head.map(|head| head_group(&head, &mut numbers)).into_iter().collect();
    groups.extend(tab_groups(shown, document, &mut numbers));
    let table = shown.table.as_ref().map(|table| table_of(table, document, &mut numbers));
    let cursor = tabs.iter().find(|tab| tab.is_chosen).map(|tab| tab.target);
    let mut described = UiDetailsDescription {
        sides: sides.unwrap_or_default(),
        tabs,
        tab_box: UiTabBoxMeasure { rows: tallest },
        groups,
        cursor,
        table,
        ..UiDetailsDescription::new(page.stripe)
    };
    if let Some(list) = &shown.list {
        let first = u32::try_from(described.places().len() + 1).unwrap_or(u32::MAX);
        described.list = Some(list_of(list, first));
    }
    Some(described)
}

/// The rows a list scrolling in a box shows at once, and the cells its box is wide at least, room for a long name (the
/// user, 2026-12-14).
const SCROLLED_LIST_ROWS: u32 = 8;
const SCROLLED_LIST_CELLS: u32 = 40;

/// A tab's list under its heading, the row that adds an item last, its rows' targets numbered from a first; one that
/// scrolls in a box of its own as wide as a long name at least.
fn list_of(list: &PageList, first: u32) -> UiListDescription {
    let mut described = UiListDescription::adding(list.heading, list.rows.clone(), first);
    if list.is_scrolled {
        if let Some(heading) = described.headings.first_mut() {
            heading.cells = heading.cells.max(SCROLLED_LIST_CELLS);
        }
        described.shown_rows = Some(SCROLLED_LIST_ROWS);
    }
    described
}

/// A tab's column groups, its places numbered on: its rows above its columns where any shows, then its columns and
/// blocks side by side, a column that shows nothing left out, and no group where none shows, as on the Mod Matrix's
/// tab, where an empty group would stand above its table.
fn tab_groups(
    tab: &PageTab,
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiColumnGroupDescription> {
    let top = row_fields(&tab.top, document, numbers);
    let top =
        (!top.is_empty()).then(|| UiColumnGroupDescription { columns: vec![column_of(None, top)] });
    let described = |column: UiPlacedColumn| column.described(document, numbers);
    let columns: Vec<_> = placed_columns(tab).into_iter().filter_map(described).collect();
    let columns = (!columns.is_empty()).then_some(UiColumnGroupDescription { columns });
    top.into_iter().chain(columns).collect()
}

/// The lines a tab takes on the glass, counted from the fields it shows without describing them: the fields above it,
/// its rows above its columns, its tallest column at least as tall as the fewest lines its columns keep, a blank line
/// between each two of them, and its table under them.
fn tab_lines(tab: &PageTab, document: &Document) -> u32 {
    let head = tab.head.as_ref().map_or(0, |head| {
        let fields = UiHeadFields::of(head, document);
        group_lines(&head_group(&fields, &mut UiDetailsNumbers::default()))
    });
    let lines_of = |column: &UiPlacedColumn| match field_count(&column.rows, document) {
        0 => 0,
        fields => column.blank_lines_above + u32::from(column.heading.is_some()) + fields,
    };
    let placed = placed_columns(tab);
    let columns = placed.iter().map(|column| column.fewest_lines.max(lines_of(column))).max();
    let groups = [head, field_count(&tab.top, document), columns.unwrap_or(0)];
    let shown: Vec<u32> = groups.into_iter().filter(|lines| *lines > 0).collect();
    let gaps = u32::try_from(shown.len().saturating_sub(1)).unwrap_or(u32::MAX);
    let table = tab.table.as_ref().map_or(0, |table| table.rows.len() + TABLE_EDGE_LINES);
    shown.iter().sum::<u32>() + gaps + u32::try_from(table).unwrap_or(u32::MAX)
}

/// How many fields rows show for their objects as they are, as `row_fields` describes them.
fn field_count(rows: &[PageRow], document: &Document) -> u32 {
    let count = |(row, facts): (&PageRow, Option<ResolvedRow>)| match (row, facts) {
        (PageRow::Setting { .. }, None) => 0,
        (_, Some(facts)) if facts.control == ControlKind::MultiPicker => switch_count(&facts),
        _ => 1,
    };
    let fields: usize = rows.iter().zip(shown_facts(rows, document)).map(count).sum();
    u32::try_from(fields).unwrap_or(u32::MAX)
}

/// The facts of each setting's row among rows, in order, where it shows for its object as it is; None for one that does
/// not show and for a row of no setting. The rows of one address standing together are worked out together.
fn shown_facts(rows: &[PageRow], document: &Document) -> Vec<Option<ResolvedRow>> {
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
        let shown = |row: Option<ResolvedRow>| row.filter(|row| row.is_visible);
        facts.extend(source.rows(document.scope(), &settings).into_iter().map(shown));
        rest = &rest[settings.len()..];
    }
    facts
}

/// A page's sides, the one shown chosen.
fn side_labels(
    sides: &UiSides,
    color: UiPageColor,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiTabLabel> {
    let label = |(place, title): (usize, &&'static str)| {
        let label = numbers.tab_label(title, color)?;
        Some(UiTabLabel { is_chosen: place == sides.chosen, is_group_start: place == 0, ..label })
    };
    sides.titles.iter().enumerate().filter_map(label).collect()
}

/// The page's tabs in order, each of a kind the window draws, with its marks, the chosen one marked chosen.
fn tab_labels(
    page: &UiSourcedPage,
    chosen: usize,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiTabLabel> {
    let label = |(place, tab): (usize, &PageTab)| {
        let label = numbers.tab_label(&tab.label, page.stripe.color)?;
        let is_group_start = place == 0 || tab.is_group_start;
        Some(UiTabLabel { is_chosen: place == chosen, is_group_start, is_on: tab.is_on, ..label })
    };
    page.tabs.iter().enumerate().filter_map(label).collect()
}

/// The fields above a tab's columns: the current song's choice where the page offers it, then the page's name, typed in a
/// field of its own.
fn head_group(head: &UiHeadFields, numbers: &mut UiDetailsNumbers) -> UiColumnGroupDescription {
    let songs = head.songs.as_ref().map(|choices| {
        let control = UiFieldControl::Choice { choices: Some(choices.clone()) };
        let label = labels::MSG_SONG_TAB.to_string();
        UiFieldDescription::edited(numbers.target(), label, control, UiFieldEdit::CurrentSong)
            .with_value(head.name.clone())
    });
    let label = labels::MSG_NAME_LABEL.to_string();
    let name = UiFieldDescription::edited(
        numbers.target(),
        label,
        UiFieldControl::Typed,
        UiFieldEdit::Name,
    )
    .with_value(head.name.clone());
    let fields = songs.into_iter().chain(std::iter::once(name)).collect();
    UiColumnGroupDescription { columns: vec![column_of(None, fields)] }
}

/// The fields of rows, each that shows for its object as it is, in order.
fn row_fields(
    rows: &[PageRow],
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> Vec<UiFieldDescription> {
    let mut fields = Vec::new();
    for (row, facts) in rows.iter().zip(shown_facts(rows, document)) {
        fields.extend(fields_of(row, facts, document, numbers));
    }
    fields
}

/// The fields of a row by its facts where it shows: a setting's under the label its column shows, or a switch under
/// each name it offers; a kit's voice's name, renamed from its field, the chosen voice's marked; a row of no setting by
/// its text.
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
                let held = UiRowsSetting { rows: rows.clone(), setting: *setting };
                return switches_of(&facts, held, numbers);
            }
            let label = rows.labels(&facts).shown;
            let edit = Some(UiFieldEdit::Setting { rows: rows.clone(), setting: *setting });
            vec![UiFieldDescription { edit, ..field_of(&facts, label, document, numbers.target()) }]
        }
        PageRow::Voice { number, name, is_chosen } => {
            let text = if *is_chosen { PICKED_MARK.trim_end() } else { "" };
            let edit = UiFieldEdit::KitVoice { number: *number };
            let control = UiFieldControl::Typed;
            let field = UiFieldDescription::edited(numbers.target(), name.clone(), control, edit);
            vec![field.with_value(text.to_string())]
        }
        PageRow::Fixed { label, text } => {
            vec![UiFieldDescription::fixed(numbers.target(), label.to_string(), text.clone())]
        }
    }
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
    let switch = |choice: &LabeledChoice| {
        let name = choice.value.choice_text().unwrap_or_default();
        let control = UiFieldControl::Toggle { is_on: held.contains(&name) };
        let edit = UiFieldEdit::Switch { rows: rows.clone(), setting, name };
        UiFieldDescription::edited(numbers.target(), choice.label.clone(), control, edit)
    };
    match unset_text_alone(row) {
        Some(text) => {
            vec![UiFieldDescription::fixed(numbers.target(), text.clone(), String::new())]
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
fn field_of(
    row: &ResolvedRow,
    label: String,
    document: &Document,
    target: UiTargetId,
) -> UiFieldDescription {
    let ShownValue { text, source } = shown_row(row, document.setlist());
    UiFieldDescription {
        target,
        label,
        value_text: text,
        control: control_of(row),
        source_text: source.map(|source| source.source_text()),
        is_locked: row.locked.is_some(),
        edit: None,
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
    // A row of names lists them in name order, as every picker of names does, unless they have an order of their own.
    let mut listed: Vec<_> = row.choices.iter().flatten().enumerate().collect();
    if row.control == ControlKind::Picked && row.picker.order == PickerOrder::ByName {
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
        frame: UiColumnFrame::Unboxed,
    }
}

/// The lines a group of columns takes: its tallest column's.
fn group_lines(group: &UiColumnGroupDescription) -> u32 {
    group.columns.iter().map(UiColumnDescription::lines).max().unwrap_or(0)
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

/// The lines a table of fields takes beyond its rows: its heading over them and the line under them.
const TABLE_EDGE_LINES: usize = 2;

/// A column of a tab as the window places it: its heading, its rows, how many of them stand above its heading, the
/// blank lines above it so that its heading stands beside one lower in the column before it, the box it stands in, and
/// the fewest lines it takes.
struct UiPlacedColumn {
    heading: Option<String>,
    rows: Vec<PageRow>,
    fields_above_heading: u32,
    blank_lines_above: u32,
    frame: UiColumnFrame,
    fewest_lines: u32,
}

impl UiPlacedColumn {
    /// A column of the tab's own, standing in a frame.
    fn new(column: &PageColumn, frame: UiColumnFrame) -> UiPlacedColumn {
        UiPlacedColumn {
            heading: column.heading.clone(),
            rows: column.rows.clone(),
            fields_above_heading: 0,
            blank_lines_above: 0,
            frame,
            fewest_lines: u32::try_from(column.fewest_lines).unwrap_or(u32::MAX),
        }
    }

    /// The column with its fields that show, measured; None where none shows.
    fn described(
        self,
        document: &Document,
        numbers: &mut UiDetailsNumbers,
    ) -> Option<UiColumnDescription> {
        let fields = row_fields(&self.rows, document, numbers);
        (!fields.is_empty()).then(|| UiColumnDescription {
            fields_above_heading: self.fields_above_heading,
            blank_lines_above: self.blank_lines_above,
            frame: self.frame,
            ..column_of(self.heading.as_deref(), fields)
        })
    }
}

/// A tab's columns as the window places them: its own columns, then its blocks.
fn placed_columns(tab: &PageTab) -> Vec<UiPlacedColumn> {
    let own = |column: &PageColumn| UiPlacedColumn::new(column, UiColumnFrame::Unboxed);
    let mut placed: Vec<UiPlacedColumn> = tab.columns.iter().map(own).collect();
    placed.extend(tab.blocks.iter().flat_map(placed_block));
    placed
}

/// A block as every block is placed, in one box: its first column under the block's own heading where it has one,
/// else with the head's rows above the column's heading, and the foot's rows under its own; each further column joined
/// beside it, lowered by the head's rows where the first column has a heading, so that the headings stand in line.
fn placed_block(block: &PageBlock) -> Vec<UiPlacedColumn> {
    let first = block.columns.first();
    let further = block.columns.get(1..).unwrap_or_default();
    let column_heading = first.and_then(|column| column.heading.clone());
    let head_lines = u32::try_from(block.head.len()).unwrap_or(u32::MAX);
    let lowered = if column_heading.is_some() { head_lines } else { 0 };
    let (heading, fields_above_heading) = match &block.heading {
        Some(own) => (Some(own.clone()), 0),
        None => (column_heading, head_lines),
    };
    let mut rows = block.head.clone();
    rows.extend(first.iter().flat_map(|column| column.rows.iter().cloned()));
    rows.extend(block.foot.iter().cloned());
    let boxed = PageColumn { heading, rows, fewest_lines: 0 };
    let head = UiPlacedColumn {
        fields_above_heading,
        ..UiPlacedColumn::new(&boxed, UiColumnFrame::Boxed)
    };
    let joined = |column: &PageColumn| UiPlacedColumn {
        blank_lines_above: lowered,
        ..UiPlacedColumn::new(column, UiColumnFrame::Joined)
    };
    std::iter::once(head).chain(further.iter().map(joined)).collect()
}

/// A table's fields, row by row, each cell under its full label, each column as wide as the widest value it can show.
fn table_of(
    table: &PageTable,
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> UiFieldTable {
    let heading = |column: &PageTableColumn| {
        let widest = column.values.iter().map(|value| cells(value)).max();
        let width = cells(column.heading).max(widest.unwrap_or(0));
        UiListHeading { title: column.heading.to_string(), cells: width }
    };
    let mut row = |shown: &PageTableRow| UiFieldTableRow {
        label: shown.label.clone(),
        cells: shown
            .cells
            .iter()
            .map(|cell| cell_field(cell.as_ref()?, document, numbers))
            .collect(),
        remark: Some(shown.remark.clone()),
    };
    let rows: Vec<UiFieldTableRow> = table.rows.iter().map(&mut row).collect();
    let label_cells = rows.iter().map(|row| cells(&row.label)).max().unwrap_or(0);
    UiFieldTable { columns: table.columns.iter().map(heading).collect(), label_cells, rows }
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
    let edit = Some(UiFieldEdit::Setting { rows: rows.clone(), setting: *setting });
    Some(UiFieldDescription { edit, ..field_of(&facts, label, document, numbers.target()) })
}

/// The width of a text in character cells.
fn cells(text: &str) -> u32 {
    u32::try_from(text.chars().count()).unwrap_or(u32::MAX)
}
