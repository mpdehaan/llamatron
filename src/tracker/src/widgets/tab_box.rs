// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tab box: a row of tabs over a box holding the chosen tab's settings in columns, as tall as its tallest tab so that
//! changing tab never moves what is under it, its columns in one row scrolling sideways where they do not fit and its
//! rows scrolling inside where it is taller than its room, its bottom edge always drawn and counting what is hidden.

use llamatron_names::fill;
use llamatron_strings::{legends, marks, named};

use crate::drawing::{cursor_mark, padded, Style, INDENT, SPACE};
use crate::forms::drawing::TABLE_CELL_GAP;
use crate::forms::drawing::{field_lines, FieldPlace, Looks};
use crate::forms::nodes::Field;
use crate::forms::tab_box::{Spot, Tab, TabBox, TabColumn, ON_TAB_ROW, TOP_BAND};
use crate::text::{cell_width, Text};
use crate::widgets::boxes::Weight;
use crate::widgets::choice_field::Choice;
use crate::widgets::frame::BOX_SIDES;
use crate::widgets::frame::{Edge, Frame};
use crate::widgets::tab_bar::{boxed_tabs, TabBar, NAME_LINE};
use crate::widgets::viewport::{Follow, Window};

/// The space between two columns of a band.
const COLUMN_GAP: &str = INDENT;
const MOST_REMARKS: usize = 3;
/// The space inside each side of the box.
pub(crate) const INSET: &str = SPACE;
/// The tab row's lines over the box, the line of the tabs' names among them, and the blank line under the box.
pub(crate) const TAB_ROW_LINES: usize = 3;
const SPACE_UNDER: usize = 1;

pub fn inner_width(width: usize) -> usize {
    width.saturating_sub(BOX_SIDES + INSET.len() * BOX_SIDES)
}

/// How many of a tab box's rows are shown, where the box is taller than the space it is drawn in, and which comes first:
/// the box shows that many rows of its tab, scrolled so that the cursor's row is among them, its bottom edge always
/// drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoxWindow {
    pub most_rows: usize,
    pub first_row: usize,
}

/// The rows inside a tab box, the tallest tab's, so that changing tab never moves what is under the box.
pub fn box_rows(looks: &Looks<'_>, tab_box: &TabBox, width: usize) -> usize {
    let inner = inner_width(width);
    tab_box
        .tabs
        .iter()
        .map(|tab| tab_contents(looks, tab, inner, None).lines.len())
        .max()
        .unwrap_or(0)
        + SPACE_UNDER
}

/// The lines a tab box draws over and under its rows: the row of tabs and the bottom edge.
pub const BOX_FRAME_LINES: usize = TAB_ROW_LINES + 1;

/// How a tab box is drawn: the tab chosen; where the cursor is, ON_TAB_ROW, the place of the field it is on among the
/// chosen tab's, or None outside the box; the box's width; and a window, where given, showing only its most rows,
/// scrolled to keep the cursor's row in sight.
pub struct BoxView {
    pub chosen: usize,
    pub cursor: Option<i64>,
    pub width: usize,
    pub window: Option<BoxWindow>,
}

/// A tab box drawn: its lines, the place among them of the line the cursor is on, and the first of its rows shown.
pub struct DrawnBox {
    pub lines: Vec<Text>,
    pub cursor_line: Option<usize>,
    pub first_row: usize,
}

/// A tab box drawn as a view of it says.
pub fn drawn_tab_box(looks: &Looks<'_>, tab_box: &TabBox, view: &BoxView) -> DrawnBox {
    let BoxView {
        chosen,
        cursor,
        width,
        window,
    } = *view;
    let inner = inner_width(width);
    let height = box_rows(looks, tab_box, width);
    let Contents {
        mut lines,
        selected,
        hidden,
        said,
    } = tab_contents(looks, &tab_box.tabs[chosen], inner, cursor);
    if tab_box.tabs[chosen].not_ready {
        // A tab that does nothing now, such as the MIDI tab of a built-in instrument, is dim inside as well as by its name.
        dimmed(&mut lines);
    }
    while lines.len() < height {
        lines.push(Text::default());
    }
    let (shown, first_row) = windowed_rows(lines, selected, window);
    let bar = TabBar {
        tabs: &tab_box.tabs,
        chosen,
        here: cursor == Some(ON_TAB_ROW),
    };
    let mut result = boxed_tabs(bar, width, &shown);
    // The columns hidden at either side are counted in the bottom edge, and what the cursor's row does is said there, so
    // that neither takes a row of its own.
    if hidden.any() || said.is_some() {
        result.pop();
        result.push(bottom_edge_saying(said.as_deref(), hidden, width));
    }
    let cursor_line = if cursor == Some(ON_TAB_ROW) {
        Some(NAME_LINE)
    } else {
        selected.map(|line| TAB_ROW_LINES + line - first_row)
    };
    DrawnBox {
        lines: result,
        cursor_line,
        first_row,
    }
}

/// Lines drawn dim from end to end.
fn dimmed(lines: &mut [Text]) {
    for line in lines {
        let end = line.len();
        line.stylize(Style::DIM, 0, end);
    }
}

/// A box's rows cut to a window, where given and smaller than they are: from the window's first row, moved on as little
/// as keeps the selected row in sight; and the first row shown.
fn windowed_rows(
    lines: Vec<Text>,
    selected: Option<usize>,
    window: Option<BoxWindow>,
) -> (Vec<Text>, usize) {
    let Some(window) = window.filter(|window| window.most_rows < lines.len()) else {
        return (lines, 0);
    };
    let start = window.first_row.min(lines.len() - window.most_rows);
    let followed = Window {
        count: lines.len(),
        room: window.most_rows,
        start,
        important: selected.unwrap_or(start),
    };
    let shown = followed.shown(Follow::LeastScroll);
    let first = shown.start;
    let rows = lines.into_iter().skip(first).take(shown.len()).collect();
    (rows, first)
}

/// Which band of a tab a column stands in, and its place in the band.
#[derive(Clone, Copy)]
struct SpotPlace {
    band: i64,
    column: i64,
}

/// Where each of a column's fields is drawn, in a box with so much room inside, and the fields beside them in the
/// place after the column's own.
fn column_spots(column: &TabColumn, looks: &Looks<'_>, inner: usize, at: SpotPlace) -> Vec<Spot> {
    let mut spots = Vec::new();
    let mut line = usize::from(column.boxed) + usize::from(column.heading.is_some());
    let mut lines = Vec::new();
    let place = FieldPlace {
        here: false,
        label_width: 0,
        width: inner,
    };
    for field in &column.fields {
        lines.push(line);
        spots.push(Spot {
            band: at.band,
            column: at.column,
            line: (line + field.selected_line()) as i64,
        });
        line += field_lines(field, looks, place).len();
    }
    if column.fields_beside().next().is_none() {
        return spots;
    }
    for beside in column.beside.iter().filter(|beside| beside.field.is_some()) {
        spots.push(Spot {
            band: at.band,
            column: at.column + 1,
            line: lines.get(beside.of).copied().unwrap_or(line) as i64,
        });
    }
    spots
}

/// Where each of a tab's fields is drawn in a box of a width.
pub fn spots_of(looks: &Looks<'_>, tab: &Tab, width: usize) -> Vec<Spot> {
    let inner = inner_width(width);
    let mut spots: Vec<Spot> = (0..tab.top.len())
        .map(|place| Spot {
            band: TOP_BAND,
            column: 0,
            line: place as i64,
        })
        .collect();
    let drawn = drawn_columns(looks, tab, inner, None);
    let widths: Vec<usize> = drawn.iter().map(|(lines, _)| column_width(lines)).collect();
    for (band_place, band) in bands_of(&widths, &footer_columns(tab))
        .into_iter()
        .enumerate()
    {
        // A column with fields beside its own takes two places in its band, so that Left and Right reach them.
        let mut column_place = 0i64;
        for place in band {
            let column = &tab.columns[place];
            let at = SpotPlace {
                band: band_place as i64,
                column: column_place,
            };
            spots.extend(column_spots(column, looks, inner, at));
            column_place += 1 + i64::from(column.fields_beside().next().is_some());
        }
    }
    spots
}

/// A tab's lines inside its box, the line the cursor is on among them, how many columns are hidden at either side, and
/// what the row under the cursor says it does, where it says.
struct Contents {
    lines: Vec<Text>,
    selected: Option<usize>,
    hidden: Hidden,
    said: Option<String>,
}

/// How many columns of a row too wide for its box are hidden at its left and at its right.
#[derive(Clone, Copy, Default)]
struct Hidden {
    left: usize,
    right: usize,
}

impl Hidden {
    /// Whether any column is hidden.
    fn any(self) -> bool {
        self.left > 0 || self.right > 0
    }
}

fn tab_contents(looks: &Looks<'_>, tab: &Tab, inner: usize, cursor: Option<i64>) -> Contents {
    let mut lines = vec![Text::default()];
    let mut selected = None;
    let top_width = tab
        .top
        .iter()
        .map(|field| cell_width(&field.drawn_label((looks.open)(field))))
        .max()
        .unwrap_or(0)
        + COLUMN_GAP.len();
    for (place, field) in tab.top.iter().enumerate() {
        let here = cursor == Some(place as i64);
        if here {
            selected = Some(lines.len() + field.selected_line());
        }
        let place = FieldPlace {
            here,
            label_width: top_width,
            width: inner,
        };
        lines.extend(field_lines(field, looks, place));
    }
    if !tab.top.is_empty() && !tab.columns.is_empty() {
        lines.push(Text::default());
    }
    let after_top = cursor
        .filter(|place| *place >= tab.top.len() as i64)
        .map(|place| place - tab.top.len() as i64);
    let (bands, band_selected, hidden) = bands(looks, tab, inner, after_top);
    if let Some(line) = band_selected {
        selected = Some(lines.len() + line);
    }
    lines.extend(bands);
    // A row that says what it does says it in the box's bottom edge while the cursor is on it, taking no row.
    let said = cursor
        .and_then(|place| tab.every_field().get(place as usize).copied())
        .and_then(|field| field.remark.clone());
    if !tab.remarks.is_empty() {
        lines.push(Text::default());
        for remark in tab.remarks.iter().take(MOST_REMARKS) {
            lines.push(Text::styled(remark, Style::DIM));
        }
    }
    Contents {
        lines,
        selected,
        hidden,
        said,
    }
}

fn bands(
    looks: &Looks<'_>,
    tab: &Tab,
    inner: usize,
    cursor: Option<i64>,
) -> (Vec<Text>, Option<usize>, Hidden) {
    let drawn = drawn_columns(looks, tab, inner, cursor);
    let widths: Vec<usize> = drawn.iter().map(|(lines, _)| column_width(lines)).collect();
    let mut lines: Vec<Text> = Vec::new();
    let mut selected = None;
    let mut hidden = Hidden::default();
    for (band_place, band) in bands_of(&widths, &footer_columns(tab))
        .into_iter()
        .enumerate()
    {
        if !lines.is_empty() {
            lines.push(Text::default());
        }
        // The row of columns shows as many as fit, always the cursor's, counting how many are hidden each side.
        let band = if band_place == 0 {
            let cursor_place = band.iter().position(|place| drawn[*place].1.is_some());
            let (start, end) = shown_window(
                &band.iter().map(|place| widths[*place]).collect::<Vec<_>>(),
                inner,
                cursor_place,
            );
            hidden = Hidden {
                left: start,
                right: band.len() - 1 - end,
            };
            band[start..=end].to_vec()
        } else {
            band
        };
        let parts: Vec<&(Vec<Text>, Option<usize>)> =
            band.iter().map(|place| &drawn[*place]).collect();
        let start = lines.len();
        lines.extend(band_lines(&parts));
        for (_, column_selected) in &parts {
            if let Some(line) = column_selected {
                selected = Some(start + line);
            }
        }
    }
    (lines, selected, hidden)
}

/// A band's columns side by side, a gap between them, each padded to its widest line.
fn band_lines(parts: &[&(Vec<Text>, Option<usize>)]) -> Vec<Text> {
    let widths: Vec<usize> = parts
        .iter()
        .map(|(column, _)| column_width(column))
        .collect();
    let height = parts
        .iter()
        .map(|(column, _)| column.len())
        .max()
        .unwrap_or(0);
    let mut lines = Vec::new();
    for row in 0..height {
        let mut line = Text::default();
        for (place, (column, _)) in parts.iter().enumerate() {
            if place > 0 {
                line.append(COLUMN_GAP, Style::PLAIN);
            }
            let part = column.get(row).cloned().unwrap_or_default();
            let used = part.cell_len();
            line.append_text(&part);
            line.append(&SPACE.repeat(widths[place] - used), Style::PLAIN);
        }
        lines.push(line);
    }
    lines
}

fn drawn_columns(
    looks: &Looks<'_>,
    tab: &Tab,
    inner: usize,
    cursor: Option<i64>,
) -> Vec<(Vec<Text>, Option<usize>)> {
    let mut drawn = Vec::new();
    let mut first = 0i64;
    for column in &tab.columns {
        let count = column.field_count() as i64;
        let within = cursor
            .filter(|place| first <= *place && *place < first + count)
            .map(|place| (place - first) as usize);
        drawn.push(column_lines(looks, column, inner, within));
        first += count;
    }
    let boxed: Vec<usize> = (0..tab.columns.len())
        .filter(|place| tab.columns[*place].boxed)
        .collect();
    if boxed.is_empty() {
        return drawn;
    }
    let width = boxed
        .iter()
        .map(|place| column_width(&drawn[*place].0))
        .max()
        .unwrap_or(0);
    let height = boxed
        .iter()
        .map(|place| drawn[*place].0.len())
        .max()
        .unwrap_or(0);
    for place in boxed {
        let (lines, selected) = drawn[place].clone();
        drawn[place] = in_a_box(&lines, selected, width, height);
    }
    drawn
}

fn in_a_box(
    lines: &[Text],
    selected: Option<usize>,
    width: usize,
    height: usize,
) -> (Vec<Text>, Option<usize>) {
    let frame = Frame::of(Weight::Light);
    let inside = width + INSET.len() * BOX_SIDES;
    let mut boxed = vec![Text::styled(&frame.edge(Edge::Top, inside), Style::DIM)];
    for row in 0..height {
        // The bar alone is dim: a line made styled would dim everything appended to it, the fields in the box too.
        let mut line = Text::default();
        line.append(&format!("{}{INSET}", frame.bar()), Style::DIM);
        let part = lines.get(row).cloned().unwrap_or_default();
        let used = part.cell_len();
        line.append_text(&part);
        line.append(
            &format!("{}{INSET}", SPACE.repeat(width - used)),
            Style::PLAIN,
        );
        line.append(frame.bar(), Style::DIM);
        boxed.push(line);
    }
    boxed.push(Text::styled(&frame.edge(Edge::Bottom, inside), Style::DIM));
    (boxed, selected.map(|line| line + 1))
}

fn footer_columns(tab: &Tab) -> Vec<usize> {
    (0..tab.columns.len())
        .filter(|place| tab.columns[*place].footer)
        .collect()
}

/// The first and last of a row of columns of widths to show in a box's inner width: every one where all fit; otherwise
/// from the first as far as fit where the cursor's column is among them, else ending on the cursor's column, reaching
/// back as far as fit, then on to the right as far as fit.
fn shown_window(widths: &[usize], inner: usize, cursor: Option<usize>) -> (usize, usize) {
    if widths.is_empty() {
        return (0, 0);
    }
    let fits = |start: usize, end: usize| band_width(&widths[start..=end]) <= inner;
    let target = cursor.unwrap_or(0);
    let mut start = 0;
    if !fits(0, target) {
        start = target;
        while start > 0 && fits(start - 1, target) {
            start -= 1;
        }
    }
    let mut end = target.max(start);
    while end + 1 < widths.len() && fits(start, end + 1) {
        end += 1;
    }
    (start, end)
}

/// A tab box's bottom edge of a width, saying in dim text along the rule what the cursor's row does, or else how many
/// columns are hidden at the left, and how many at the right: `└─ ◀ 1 more ───── 3 more ▶ ─┘`.
fn bottom_edge_saying(said: Option<&str>, hidden: Hidden, width: usize) -> Text {
    let counted = |count: usize, template: &str| {
        if count > 0 {
            format!(
                "{SPACE}{}{SPACE}",
                named(template, &[(fill::COUNT, count.into())])
            )
        } else {
            String::new()
        }
    };
    let left = match said {
        Some(said) => format!("{SPACE}{said}{SPACE}"),
        None => counted(hidden.left, marks::MSG_HIDDEN_LEFT),
    };
    let right = counted(hidden.right, marks::MSG_HIDDEN_RIGHT);
    // The edge's corners and the run of rule a cell long at either end, which the counts stand between.
    let frame = Frame::of(Weight::Light);
    let (lead, tail) = frame.corners_and_runs(Edge::Bottom);
    let used = cell_width(&lead) + cell_width(&left) + cell_width(&right) + cell_width(&tail);
    let middle = frame.run(width.saturating_sub(used));
    let mut edge = Text::plain(&lead);
    edge.append(&left, Style::DIM);
    edge.append(&middle, Style::PLAIN);
    edge.append(&right, Style::DIM);
    edge.append(&tail, Style::PLAIN);
    edge
}

fn band_width(widths: &[usize]) -> usize {
    widths.iter().sum::<usize>() + COLUMN_GAP.len() * widths.len().saturating_sub(1)
}

/// The bands a tab's columns stand in: every column in one row, then each footer in a row of its own under it.
fn bands_of(widths: &[usize], footers: &[usize]) -> Vec<Vec<usize>> {
    let row: Vec<usize> = (0..widths.len())
        .filter(|place| !footers.contains(place))
        .collect();
    let mut bands = Vec::new();
    if !row.is_empty() {
        bands.push(row);
    }
    bands.extend(footers.iter().map(|footer| vec![*footer]));
    bands
}

fn column_lines(
    looks: &Looks<'_>,
    column: &TabColumn,
    inner: usize,
    cursor: Option<usize>,
) -> (Vec<Text>, Option<usize>) {
    // A table's rows keep only the table's own gap after their labels, as their cells carry no padding.
    let gap = if column.fields.iter().all(Field::is_table_row) {
        TABLE_CELL_GAP
    } else {
        COLUMN_GAP
    };
    let label_width = column
        .fields
        .iter()
        .map(|field| cell_width(&field.drawn_label((looks.open)(field))))
        .max()
        .unwrap_or(0)
        + cell_width(gap);
    let mut lines = Vec::new();
    if let Some(heading) = &column.heading {
        lines.push(Text::styled(&format!("{INDENT}{heading}"), Style::BOLD));
    }
    let mut selected = None;
    let mut starts = Vec::new();
    for (place, field) in column.fields.iter().enumerate() {
        let here = cursor == Some(place);
        if here {
            selected = Some(lines.len() + field.selected_line());
        }
        starts.push(lines.len());
        let place = FieldPlace {
            here,
            label_width,
            width: inner,
        };
        lines.extend(field_lines(field, looks, place));
    }
    if !column.beside.is_empty() {
        let beside_cursor = cursor.and_then(|place| place.checked_sub(column.fields.len()));
        let drawn = DrawnColumn {
            lines: &mut lines,
            starts: &starts,
        };
        if let Some(line) = beside_lines(column, drawn, label_width, beside_cursor) {
            selected = Some(line);
        }
    }
    (lines, selected)
}

/// The widest value a field can show, every choice included, with the picker's mark where it has one, so that what
/// stands beside it never moves as the value changes.
fn widest_value(field: &Field) -> usize {
    let shown = match &field.kind {
        crate::forms::nodes::Kind::Choice(Choice {
            names: Some(names), ..
        }) => names.iter().map(|name| cell_width(name)).max(),
        _ => None,
    };
    let mark = if field.enter_what == legends::What::CHOOSE {
        cell_width(marks::MSG_PICKER_MARK)
    } else {
        0
    };
    cell_width(&padded("")) + shown.unwrap_or(0).max(cell_width(field.value())) + mark
}

/// A column's drawn lines, and the line each of its fields starts on.
struct DrawnColumn<'a> {
    lines: &'a mut [Text],
    starts: &'a [usize],
}

/// The fields beside a column's own drawn onto the lines of the fields they stand beside, in a column of their own past
/// the widest the fields they stand beside can be: each its label and value, or its label over a dash where it has no field.
/// Gives the line the cursor is on where it is on one of them.
fn beside_lines(
    column: &TabColumn,
    drawn: DrawnColumn<'_>,
    label_width: usize,
    cursor: Option<usize>,
) -> Option<usize> {
    let DrawnColumn { lines, starts } = drawn;
    let not_here = false;
    // Past the widest the fields with something beside them can be; a field with nothing beside it may run under.
    let main_width = column
        .beside
        .iter()
        .filter_map(|beside| column.fields.get(beside.of).map(|field| (beside.of, field)))
        .map(|(of, field)| {
            let drawn = starts
                .get(of)
                .and_then(|start| lines.get(*start))
                .map_or(0, Text::cell_len);
            drawn.max(cell_width(cursor_mark(not_here)) + label_width + widest_value(field))
        })
        .max()
        .unwrap_or(0);
    let beside_label = column
        .beside
        .iter()
        .map(|beside| cell_width(&beside.label))
        .max()
        .unwrap_or(0)
        + COLUMN_GAP.len();
    let value_width = column
        .beside
        .iter()
        .filter_map(|beside| beside.field.as_ref())
        .map(widest_value)
        .max()
        .unwrap_or(0)
        .max(cell_width(&padded(marks::MSG_NOTHING_BESIDE)));
    let mut selected = None;
    let mut stopping = 0;
    for beside in &column.beside {
        let Some(line) = starts
            .get(beside.of)
            .and_then(|start| lines.get_mut(*start))
        else {
            continue;
        };
        let here = beside.field.is_some() && cursor == Some(stopping);
        let used = line.cell_len();
        line.append(&SPACE.repeat(main_width.saturating_sub(used)), Style::PLAIN);
        line.append(cursor_mark(here), Style::PLAIN);
        let label_style = if here { Style::BOLD } else { Style::PLAIN };
        match &beside.field {
            Some(field) => {
                line.append(
                    &crate::text::padded(&beside.label, beside_label),
                    label_style,
                );
                line.append(&padded(field.value()), Style::PLAIN);
                if here {
                    selected = Some(starts[beside.of]);
                }
                stopping += 1;
            }
            None => {
                line.append(
                    &crate::text::padded(&beside.label, beside_label),
                    Style::DIM,
                );
                line.append(
                    &format!("{:^value_width$}", marks::MSG_NOTHING_BESIDE),
                    Style::DIM,
                );
            }
        }
    }
    selected
}

fn column_width(lines: &[Text]) -> usize {
    lines.iter().map(Text::cell_len).max().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use llamatron_names::file_format;

    use super::*;
    use crate::drawing::BoxCharacters as Box;
    use crate::forms::drawing::{picker_suffix, table_widths, TableColumn};

    /// A tab box of many fields, each a toggle named by its number.
    fn tall_box(fields: usize) -> TabBox {
        let off = false;
        let toggles = (0..fields)
            .map(|place| Field::toggle(place, &format!("Field {place}"), off))
            .collect();
        let label = "Many";
        TabBox {
            label: label.to_string(),
            tabs: vec![Tab::new(label, vec![TabColumn::new(None, toggles)])],
        }
    }

    /// A tab box cut to fit its page keeps its bottom edge, shows only as many rows as it is given, and scrolls to keep
    /// the cursor's field in sight, whichever field the cursor is on.
    #[test]
    fn a_box_cut_to_fit_keeps_its_bottom_edge_and_the_cursor_in_sight() {
        let (fields, most_rows, wide) = (20, 5, 80);
        let tab_box = tall_box(fields);
        let looks = Looks {
            cell: 0,
            open: &|_| false,
        };
        let mut first_row = 0;
        for field in 0..fields {
            let window = BoxWindow {
                most_rows,
                first_row,
            };
            let view = BoxView {
                chosen: 0,
                cursor: Some(field as i64),
                width: wide,
                window: Some(window),
            };
            let drawn = drawn_tab_box(&looks, &tab_box, &view);
            let lines = drawn.lines;
            assert_eq!(lines.len(), BOX_FRAME_LINES + most_rows, "field {field}");
            let bottom = lines.last().expect("a bottom edge").text();
            assert!(
                bottom.starts_with(Box::BOTTOM_LEFT) && bottom.ends_with(Box::BOTTOM_RIGHT),
                "field {field}: {bottom}"
            );
            let line = drawn.cursor_line.expect("the cursor's line");
            assert!(
                lines[line].text().contains(&format!("Field {field}")),
                "field {field} is in sight"
            );
            first_row = drawn.first_row;
        }
    }

    /// A box with room for all its rows is drawn whole.
    #[test]
    fn a_box_with_room_is_drawn_whole() {
        let (fields, wide) = (4, 80);
        let tab_box = tall_box(fields);
        let looks = Looks {
            cell: 0,
            open: &|_| false,
        };
        let whole = box_rows(&looks, &tab_box, wide);
        let window = BoxWindow {
            most_rows: whole + 1,
            first_row: 0,
        };
        let view = BoxView {
            chosen: 0,
            cursor: None,
            width: wide,
            window: Some(window),
        };
        let drawn = drawn_tab_box(&looks, &tab_box, &view);
        assert_eq!(drawn.lines.len(), BOX_FRAME_LINES + whole);
        assert_eq!(drawn.first_row, 0);
    }

    /// A boxed column dims its box alone: the fields inside are drawn as any field is, never greyed out with the edges.
    #[test]
    fn a_boxed_column_dims_its_edges_but_not_its_fields() {
        let label = "LFO 1";
        let mut column = TabColumn::new(None, vec![Field::toggle(1, label, false)]);
        column.boxed = true;
        let tab = Tab::new("LFOs", vec![column]);
        let looks = Looks {
            cell: 0,
            open: &|_| false,
        };
        let wide = 80;
        let drawn = drawn_columns(&looks, &tab, wide, None);
        let line = drawn[0]
            .0
            .iter()
            .find(|line| line.text().contains(label))
            .expect("the field's line");
        let dimmed = |segment: &crate::text::Segment| {
            segment.style.is_on(file_format::ChordSymbol::DIMINISHED)
        };
        let segments = line.segments();
        assert!(
            segments
                .iter()
                .filter(|segment| segment.text.contains(label))
                .all(|segment| !dimmed(segment)),
            "the label is not dim"
        );
        assert!(
            segments
                .iter()
                .any(|segment| segment.text.contains(Box::BAR) && dimmed(segment)),
            "the box's bar is"
        );
    }

    /// A table's column is as wide as its heading or its widest value, a picker's with room for its mark, every value
    /// counted whichever one a cell shows now.
    #[test]
    fn a_table_column_is_as_wide_as_its_widest_value_or_heading() {
        let (wide, narrow) = ("a long value", "x");
        let heading = "Heading of a column";
        let widths = table_widths(&[
            TableColumn {
                heading: narrow,
                values: vec![wide.to_string(), narrow.to_string()],
                picker: true,
            },
            TableColumn {
                heading,
                values: vec![narrow.to_string()],
                picker: false,
            },
        ]);
        assert_eq!(
            widths,
            [
                cell_width(wide) + cell_width(&picker_suffix()),
                cell_width(heading)
            ]
        );
    }

    /// The bottom edge saying what a row does keeps the box's width and corners, with the words along its rule, and
    /// with nothing to say or count it is the plain edge's width too.
    #[test]
    fn a_bottom_edge_saying_what_a_row_does_keeps_its_width_and_corners() {
        let width = 40;
        let said = "Mod 1 to Osc / Pitch";
        let hidden_at_right = 3;
        let hidden = Hidden {
            left: 0,
            right: hidden_at_right,
        };
        for (words, hidden) in [
            (Some(said), Hidden::default()),
            (None, hidden),
            (Some(said), hidden),
        ] {
            let edge = bottom_edge_saying(words, hidden, width).text();
            assert_eq!(cell_width(&edge), width, "{edge}");
            assert!(
                edge.starts_with(Box::BOTTOM_LEFT) && edge.ends_with(Box::BOTTOM_RIGHT),
                "{edge}"
            );
            if let Some(words) = words {
                assert!(edge.contains(words), "{edge}");
            }
        }
    }
}
