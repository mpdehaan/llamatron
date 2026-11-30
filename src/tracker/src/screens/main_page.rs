// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The main screen: a button for every page and the file's actions, with a
//! double-lined box around what the cursor is on. Arrange is a bar across the top; under it three rows of three, in the order
//! a song is made; then a blank line and one bar with the file's six actions in two rows on the grid's own columns.
//!
//! The main screen's cells are a bespoke layout, drawn by hand on the canvas, since no widget
//! lays out its block of buttons.

use llamatron_engine::realizer::SongRealizer;
use llamatron_model::schema::tables::file_format::Section;
use llamatron_names::characters;
use llamatron_names::words;
use llamatron_strings::{labels, messages};

use crate::app::App;
use crate::drawing::{padded, Canvas, Style};
use crate::keybindings::{Binding, KeyClass, MainPage as Keys, Page as PageKeys};
use crate::keys::KeyItem;
use crate::page::{Duration, Page};
use crate::screens::arrange::arrange_page::ArrangePage;
use crate::screens::field_page::FieldPage;
use crate::screens::generators::generators_page::GeneratorsPage;
use crate::screens::list_page::ListPage;
use crate::screens::pattern::patterns_page::PatternsPage;
use crate::screens::set::draws_page::DrawsPage;
use crate::screens::set::file_page::FilePage;
use crate::screens::set::grooves_page::GroovesPage;
use crate::screens::set::instruments_page::InstrumentsPage;
use crate::screens::set::open_page::OpenPage;
use crate::screens::set::scales_page::ScalesPage;
use crate::screens::set::songs_page::SongsPage;
use crate::stepping::{arrow_direction, Direction};
use crate::style::Style as RichStyle;
use crate::text::cell_width;
use crate::text::Text;
use crate::themes::{self, Color};
use crate::widgets::boxes::Weight;
use crate::widgets::frame::Edge;
use crate::widgets::frame::Frame;

/// The main screen's grid of cells, three columns of six rows, its last column, and the row its file bar starts on.
const GRID_COLUMNS: usize = 3;
const GRID_ROWS: usize = 6;
const LAST_COLUMN: usize = GRID_COLUMNS - 1;
const FILE_BAR_ROWS_FROM: usize = 4;

const COLUMNS: usize = 3;
const GRID_WIDTH: usize = 80;
const CELL_GAP: usize = 1;
const EDGE_GAP: &str = " ";
const NAME_GAP: &str = " ";
const BORDERS: usize = 2;
const CELL_LINES: usize = 3;
const BUTTON_ROWS: usize = 3;
const BAR_ROWS: usize = 2;

/// The sections whose items a page's button counts, and the sections that hold generators.
const GENERATOR_SECTIONS: [&str; 10] = [
    words::ARPS,
    words::CHORDS,
    words::DRIFTS,
    words::GUITARIFIES,
    words::HOCKETS,
    words::MUSICIANS,
    words::PHRASINGS,
    words::SHAPES,
    words::TIMINGS,
    Section::CHAINS,
];

type Grid = [[&'static Binding; GRID_COLUMNS]; GRID_ROWS];

/// The cells by the geometry drawn, six rows of three.
fn rows() -> Grid {
    [
        [&Keys::ARRANGE, &Keys::ARRANGE, &Keys::ARRANGE],
        [&Keys::SONGS, &Keys::WIZARD, &Keys::PATTERNS],
        [&Keys::SCALES, &Keys::GENERATORS, &Keys::DRAWS],
        [&Keys::GROOVES, &Keys::INSTRUMENTS, &Keys::INSTRUMENTS],
        [&Keys::OPEN_SET_HERE, &Keys::IMPORT_HERE, &Keys::FILE],
        [&PageKeys::SAVE, &Keys::EXPORT_HERE, &Keys::QUIT],
    ]
}

/// What a cell is called: the page its key opens, or the name of the action.
fn cell_name(binding: &'static Binding) -> &'static str {
    let names: &[(&'static Binding, &'static str)] = &[
        (&PageKeys::SAVE, labels::PageName::SAVE),
        (&Keys::OPEN_SET_HERE, labels::PageName::OPEN),
        (&Keys::EXPORT_HERE, labels::PageName::EXPORT),
        (&Keys::IMPORT_HERE, labels::PageName::IMPORT),
        (&Keys::QUIT, labels::PageName::QUIT),
    ];
    names
        .iter()
        .find(|(found, _)| std::ptr::eq(*found, binding))
        .map(|(_, name)| *name)
        .unwrap_or(binding.what)
}

fn cell_theme(binding: &'static Binding) -> Option<Color> {
    let found = [
        (&Keys::SONGS, themes::SONGS),
        (&Keys::WIZARD, themes::WIZARD),
        (&Keys::PATTERNS, themes::PATTERNS),
        (&Keys::GENERATORS, themes::GENERATORS),
        (&Keys::SCALES, themes::SCALES),
        (&Keys::GROOVES, themes::GROOVES),
        (&Keys::INSTRUMENTS, themes::INSTRUMENTS),
        (&Keys::DRAWS, themes::DRAWS),
        (&Keys::FILE, themes::SET_FILE),
    ];
    found
        .iter()
        .find(|(cell, _)| std::ptr::eq(*cell, binding))
        .map(|(_, theme)| *theme)
}

fn same(first: &'static Binding, second: &'static Binding) -> bool {
    std::ptr::eq(first, second)
}

/// Every row and column of the geometry a binding's cell covers, in reading order.
fn cell_positions(rows: &Grid, binding: &'static Binding) -> Vec<(usize, usize)> {
    let mut positions = Vec::new();
    for (row, cells) in rows.iter().enumerate() {
        for (column, cell) in cells.iter().enumerate() {
            if same(cell, binding) {
                positions.push((row, column));
            }
        }
    }
    positions
}

/// The row and column an arrow takes the cursor to, or None where it stops at an edge; a cell entered across the way it
/// stretches remembers where, and one entered along it is at its first row and column.
fn moved(rows: &Grid, position: (usize, usize), direction: Direction) -> Option<(usize, usize)> {
    let offset = direction.step().offset();
    let (row_step, column_step) = if direction.is_vertical() {
        (offset, 0)
    } else {
        (0, offset)
    };
    let here = rows[position.0][position.1];
    let (mut row, mut column) = (position.0 as i64, position.1 as i64);
    let there = loop {
        row += row_step;
        column += column_step;
        if row < 0 || column < 0 || row as usize >= rows.len() || column as usize >= COLUMNS {
            return None;
        }
        let there = rows[row as usize][column as usize];
        if !same(there, here) {
            break there;
        }
    };
    let places = cell_positions(rows, there);
    let tall = places.iter().any(|place| place.0 != places[0].0);
    let wide = places.iter().any(|place| place.1 != places[0].1);
    if (row_step != 0 && tall) || (column_step != 0 && wide) {
        return Some(places[0]);
    }
    Some((row as usize, column as usize))
}

pub struct MainPage {
    chosen: &'static Binding,
    position: Option<(usize, usize)>,
}

/// A key's cell on the main screen: the key, and where its box stands.
#[derive(Clone, Copy)]
struct KeyCell {
    binding: &'static Binding,
    cell: CellBox,
}

/// The bar of keys under the main screen's grid: its rows of keys, the grid's columns' left edges, and its width.
#[derive(Clone, Copy)]
struct KeyBar<'a> {
    rows: &'a [[&'static Binding; GRID_COLUMNS]],
    lefts: &'a [usize; GRID_COLUMNS],
    width: usize,
}

/// Where a cell's box stands on the main screen: its left column, its width, and whether it is selected.
#[derive(Clone, Copy)]
struct CellBox {
    left: usize,
    width: usize,
    selected: bool,
}

impl Default for MainPage {
    fn default() -> Self {
        MainPage::new()
    }
}

impl MainPage {
    pub fn new() -> MainPage {
        MainPage {
            chosen: &Keys::ARRANGE,
            position: None,
        }
    }

    fn cursor_keys(&self) -> Vec<KeyItem> {
        vec![
            KeyItem::of(&Keys::CLASS, &Keys::SELECT).wanting_key(),
            KeyItem::of(&Keys::CLASS, &Keys::OPEN),
        ]
    }

    fn row_and_column(&self) -> (usize, usize) {
        let places = cell_positions(&rows(), self.chosen);
        match self.position {
            Some(position) if places.contains(&position) => position,
            _ => places[0],
        }
    }

    fn in_bar(&self) -> bool {
        rows()[FILE_BAR_ROWS_FROM..]
            .iter()
            .any(|row| row.iter().any(|cell| same(cell, self.chosen)))
    }

    fn move_cursor(&mut self, key: &str) {
        let rows = rows();
        if let Some(there) = moved(&rows, self.row_and_column(), arrow_direction(key)) {
            self.chosen = rows[there.0][there.1];
            self.position = Some(there);
        }
    }

    /// Do what a cell's key does: open its page.
    fn act(&mut self, app: &mut App, binding: &'static Binding) {
        if same(binding, &Keys::FILE) {
            app.show_page(Box::new(FieldPage::new(FilePage)));
            return;
        }
        if same(binding, &Keys::GENERATORS) {
            let page = GeneratorsPage::new(app);
            app.show_page(Box::new(page));
            return;
        }
        if same(binding, &Keys::ARRANGE) {
            app.show_page(Box::new(ArrangePage::new()));
            return;
        }
        if same(binding, &Keys::PATTERNS) {
            let page = PatternsPage::new(app);
            app.show_page(Box::new(page));
            return;
        }
        if same(binding, &Keys::GROOVES) {
            app.show_page(Box::new(ListPage::new(GroovesPage)));
            return;
        }
        if same(binding, &Keys::SCALES) {
            app.show_page(Box::new(ListPage::new(ScalesPage)));
            return;
        }
        if same(binding, &Keys::DRAWS) {
            let page = FieldPage::new(DrawsPage);
            app.show_page(Box::new(page));
            return;
        }
        if same(binding, &Keys::INSTRUMENTS) {
            let page = InstrumentsPage;
            app.show_page(Box::new(ListPage::new(page)));
            return;
        }
        if same(binding, &Keys::SONGS) {
            app.show_page(Box::new(ListPage::new(SongsPage)));
            return;
        }
        if same(binding, &Keys::QUIT) {
            crate::everywhere::quit_program(app);
            return;
        }
        if same(binding, &PageKeys::SAVE) {
            crate::everywhere::save(app, None);
            return;
        }
        if same(binding, &Keys::EXPORT_HERE) {
            crate::exporting::export(app);
            return;
        }
        if same(binding, &Keys::OPEN_SET_HERE) {
            app.open_set();
            return;
        }
        if same(binding, &Keys::IMPORT_HERE) {
            let picker = OpenPage::for_midi(app);
            app.show_page(Box::new(picker));
            return;
        }
        // The song wizard is not in this version: its key says so rather than opening a page.
        if same(binding, &Keys::WIZARD) {
            app.refuse(messages::MSG_WIZARD_NOT_YET);
        }
    }

    /// What a cell shows at its right: how many of its things the set has, or nothing.
    fn count(&self, app: &App, binding: &'static Binding) -> Option<String> {
        let setlist = app.document.get_setlist();
        if same(binding, &Keys::GENERATORS) {
            return Some(
                GENERATOR_SECTIONS
                    .iter()
                    .map(|section| setlist.items(section).len())
                    .sum::<usize>()
                    .to_string(),
            );
        }
        let section = [
            (&Keys::SONGS, Section::SONGS),
            (&Keys::PATTERNS, Section::PATTERNS),
            (&Keys::SCALES, Section::SCALES),
            (&Keys::INSTRUMENTS, Section::INSTRUMENTS),
            (&Keys::GROOVES, Section::GROOVES),
        ]
        .into_iter()
        .find(|(cell, _)| same(cell, binding))
        .map(|(_, section)| section)?;
        Some(setlist.items(section).len().to_string())
    }

    fn column_widths(&self) -> [usize; GRID_COLUMNS] {
        let room = GRID_WIDTH - CELL_GAP * (COLUMNS - 1);
        let other = room / COLUMNS;
        [room - other * (COLUMNS - 1), other, other]
    }

    fn column_lefts(&self, widths: &[usize; GRID_COLUMNS]) -> [usize; GRID_COLUMNS] {
        let mut lefts = [0; GRID_COLUMNS];
        let mut left = 0;
        for (place, width) in widths.iter().enumerate() {
            lefts[place] = left;
            left += width + CELL_GAP;
        }
        lefts
    }

    fn edge_style(&self, binding: &'static Binding) -> RichStyle {
        match cell_theme(binding) {
            None => RichStyle::parse(Style::DIM),
            Some(theme) => RichStyle::parse(&RichStyle::rgb(themes::balanced(theme))),
        }
    }

    /// A cell's box: light, or double-lined where it is selected.
    fn draw_box(canvases: &mut [Canvas], cell: CellBox, style: &RichStyle) {
        let CellBox {
            left,
            width,
            selected,
        } = cell;
        let frame = Frame::of(if selected {
            Weight::Double
        } else {
            Weight::Light
        });
        let inner = width - BORDERS;
        let left = left as i64;
        let last = canvases.len() - 1;
        canvases[0].write_style(left, &frame.edge(Edge::Top, inner), style);
        canvases[last].write_style(left, &frame.edge(Edge::Bottom, inner), style);
        let bar = frame.bar();
        for canvas in &mut canvases[1..last] {
            canvas.write_style(left, bar, style);
            canvas.write_style(left + width as i64 - 1, bar, style);
        }
    }

    /// A key's cell: its box, the key's name and the page it opens, and the count of what that page holds.
    fn draw_cell(&self, app: &App, canvases: &mut [Canvas], key: KeyCell) {
        let KeyCell { binding, cell } = key;
        let CellBox {
            left,
            width,
            selected,
        } = cell;
        let (edge, name_style) = if selected {
            (RichStyle::parse(Style::SELECTED_EDGE), Style::BOLD)
        } else {
            (self.edge_style(binding), Style::PLAIN)
        };
        Self::draw_box(canvases, cell, &edge);
        let middle = &mut canvases[1];
        let right = (left + width - 1) as i64;
        let label = padded(binding.name);
        let name = cell_name(binding);
        let start = (left + 1 + EDGE_GAP.len()) as i64;
        let label_length = cell_width(&label) as i64;
        middle.write(start, &label, Style::KEY);
        middle.write(
            start + label_length,
            &format!("{NAME_GAP}{name}"),
            name_style,
        );
        if let Some(count) = self.count(app, binding) {
            let name_end = start + label_length + NAME_GAP.len() as i64 + cell_width(name) as i64;
            let length = cell_width(&count) as i64;
            let column =
                (right - 1 - length).max((name_end + NAME_GAP.len() as i64).min(right - length));
            middle.write(column, &count, Style::PLAIN);
        }
    }

    /// The bar of keys under the grid: its box, and each row's keys in the grid's columns.
    fn draw_bar(&self, canvases: &mut [Canvas], bar: &KeyBar<'_>) {
        let KeyBar { rows, lefts, width } = *bar;
        let in_bar = self.in_bar();
        let edge = RichStyle::parse(if in_bar {
            Style::SELECTED_EDGE
        } else {
            Style::DIM
        });
        let cell = CellBox {
            left: 0,
            width,
            selected: in_bar,
        };
        Self::draw_box(canvases, cell, &edge);
        for (column, column_left) in lefts.iter().enumerate() {
            let labels: Vec<String> = rows.iter().map(|row| padded(row[column].name)).collect();
            let key_room = labels
                .iter()
                .map(|label| cell_width(label))
                .max()
                .unwrap_or(0) as i64;
            let start = (column_left + 1 + EDGE_GAP.len()) as i64;
            for (line, (row, label)) in rows.iter().zip(&labels).enumerate() {
                let binding = row[column];
                let canvas = &mut canvases[1 + line];
                canvas.write(start, label, Style::KEY);
                let mut text = format!("{NAME_GAP}{}", cell_name(binding));
                let mut style = Style::PLAIN;
                if same(binding, self.chosen) {
                    text.push(characters::SPACE);
                    style = Style::REVERSE;
                }
                canvas.write(start + key_room, &text, style);
            }
        }
    }
}

impl Page for MainPage {
    fn name(&self) -> &'static str {
        "MainPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }

    fn keys(&self, _app: &App) -> Vec<KeyItem> {
        let mut keys: Vec<KeyItem> = Keys::PAGES
            .iter()
            .map(|binding| KeyItem::of(&Keys::CLASS, binding))
            .collect();
        for binding in [
            &Keys::OPEN_SET_HERE,
            &Keys::EXPORT_HERE,
            &Keys::IMPORT_HERE,
            &Keys::QUIT,
        ] {
            keys.push(KeyItem::of(&Keys::CLASS, binding));
        }
        keys.extend(self.cursor_keys());
        keys
    }

    fn shown_keys(&self, _app: &App) -> Vec<KeyItem> {
        let mut keys = self.cursor_keys();
        keys.push(KeyItem::of(&Keys::CLASS, &Keys::FOOTER_HELP));
        keys.push(KeyItem::of(&Keys::CLASS, &Keys::FOOTER_ABOUT));
        keys
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if item.is(&Keys::SELECT) {
            self.move_cursor(key);
        } else if item.is(&Keys::OPEN) {
            let chosen = self.chosen;
            self.act(app, chosen);
        } else {
            self.act(app, item.binding);
        }
    }

    fn body(&self, app: &App, _width: usize, _height: usize) -> Vec<Text> {
        let rows = rows();
        let widths = self.column_widths();
        let lefts = self.column_lefts(&widths);
        let total = lefts[LAST_COLUMN] + widths[LAST_COLUMN];
        let mut grid: Vec<Canvas> = (0..(1 + BUTTON_ROWS) * CELL_LINES)
            .map(|_| Canvas::new(total))
            .collect();
        let arrange = KeyCell {
            binding: &Keys::ARRANGE,
            cell: CellBox {
                left: 0,
                width: total,
                selected: same(self.chosen, &Keys::ARRANGE),
            },
        };
        self.draw_cell(app, &mut grid[..CELL_LINES], arrange);
        for (number, row) in rows[1..1 + BUTTON_ROWS].iter().enumerate() {
            let number = number + 1;
            let lines = &mut grid[number * CELL_LINES..(number + 1) * CELL_LINES];
            // A cell that covers several places side by side is drawn once, as wide as all of them.
            let mut column = 0;
            while column < COLUMNS {
                let binding = row[column];
                let mut last = column;
                while last + 1 < COLUMNS && same(row[last + 1], binding) {
                    last += 1;
                }
                let width = lefts[last] + widths[last] - lefts[column];
                let key = KeyCell {
                    binding,
                    cell: CellBox {
                        left: lefts[column],
                        width,
                        selected: same(binding, self.chosen),
                    },
                };
                self.draw_cell(app, lines, key);
                column = last + 1;
            }
        }
        let mut bar: Vec<Canvas> = (0..BAR_ROWS + BORDERS)
            .map(|_| Canvas::new(total))
            .collect();
        let keys = KeyBar {
            rows: &rows[1 + BUTTON_ROWS..],
            lefts: &lefts,
            width: total,
        };
        self.draw_bar(&mut bar, &keys);
        let mut lines = vec![Text::default()];
        lines.extend(grid.iter().map(Canvas::text));
        lines.push(Text::default());
        lines.extend(bar.iter().map(Canvas::text));
        lines
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![labels::Crumb::MAIN_SCREEN.to_string()]
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::MAIN_SCREEN)
    }

    fn caption(&self, _app: &App) -> String {
        String::new()
    }

    fn duration(&self, app: &App) -> Duration {
        if let Some(playing) = app.transport.playing_clock() {
            return Duration::Clock(playing);
        }
        let document = &app.document;
        Duration::Seconds(
            SongRealizer::new(document.get_setlist(), document.song(), None).song_seconds(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preferences::TrackInstrumentDefault;
    use crate::screen_reader::Screen;

    /// The main screen as a person reads it: every page it opens is named in exactly one cell, at the smallest size and
    /// a large one, so that no cell is drawn twice and none is missing.
    #[test]
    fn the_main_screen_names_each_page_once() {
        let synth = |drum: bool| {
            crate::track_instrument::new_track_instrument(
                TrackInstrumentDefault::BuiltIn,
                drum,
                false,
                None,
            )
        };
        let tracker = crate::app::Tracker::new(
            crate::document::Document::new_set(synth(false), synth(true)).expect("a new set"),
        );
        let pages = [
            labels::PageName::ARRANGE,
            labels::PageName::SONGS,
            labels::PageName::PATTERNS,
            labels::PageName::SCALES,
            labels::PageName::GENERATORS,
            labels::PageName::DRAWS,
            labels::PageName::GROOVES,
            labels::PageName::INSTRUMENTS,
        ];
        for (width, height) in [
            (crate::app::SMALL_WIDTH, crate::app::SMALL_HEIGHT),
            (crate::app::LARGE_WIDTH, crate::app::LARGE_HEIGHT),
        ] {
            let screen = Screen::at(&tracker, width, height);
            for page in pages {
                let cell = format!(" {page} ");
                let count = screen
                    .lines()
                    .iter()
                    .map(|line| line.matches(&cell).count())
                    .sum::<usize>();
                assert_eq!(
                    count,
                    1,
                    "{page} at {width}x{height}:\n{:#?}",
                    screen.lines()
                );
            }
        }
    }
}
