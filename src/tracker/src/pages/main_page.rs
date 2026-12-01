// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The main screen: a button for every page and the file's actions, with a
//! double-lined box around what the cursor is on. Arrange is a bar across the top; under it three rows of three, in the order
//! a song is made; then a blank line and one bar with the file's six actions in two rows on the grid's own columns.
//!
//! The key grid widget draws the buttons; the page says what each shows and moves the cursor among them.

use llamatron_engine::realizer::SongRealizer;
use llamatron_model::schema::tables::file_format::Section;
use llamatron_names::words;
use llamatron_strings::{labels, messages};

use crate::keybindings::{Binding, KeyClass, MainPage as Keys, Page as PageKeys};
use crate::pages::arrange::arrange_page::ArrangePage;
use crate::pages::field_page::FieldPage;
use crate::pages::generators::generators_page::GeneratorsPage;
use crate::pages::list_page::ListPage;
use crate::pages::pattern::patterns_page::PatternsPage;
use crate::pages::set::draws_page::DrawsPage;
use crate::pages::set::file_page::FilePage;
use crate::pages::set::grooves_page::GroovesPage;
use crate::pages::set::instruments_page::InstrumentsPage;
use crate::pages::set::open_page::OpenPage;
use crate::pages::set::scales_page::ScalesPage;
use crate::pages::set::songs_page::SongsPage;
use crate::ui::app::App;
use crate::ui::drawing::Style;
use crate::ui::keys::KeyItem;
use crate::ui::offers::{always, Offer, Offers};
use crate::ui::page::{Drawn, Duration, Keyed, Page};
use crate::ui::stepping::{arrow_direction, Direction};
use crate::ui::style::Style as RichStyle;
use crate::ui::text::Text;
use crate::ui::themes::{self, Color};
use crate::widgets::grids::key_grid::{BarKey, KeyButton, KeyGrid, COLUMNS};
use crate::widgets::map::Map;
use crate::widgets::Widget;

/// The main screen's geometry: six rows on the key grid's columns, and the row its file bar starts on.
const GRID_ROWS: usize = 6;
const FILE_BAR_ROWS_FROM: usize = 4;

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

type Grid = [[&'static Binding; COLUMNS]; GRID_ROWS];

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

/// Every key of the main screen and what it does, in the order the page offers them: the pages it opens, the file's
/// actions, then the cursor's keys, ENTER doing what the chosen button's own key does.
static KEYS: Offers<MainPage> = Offers {
    class: &Keys::CLASS,
    table: &[
        Offer {
            binding: &Keys::FILE,
            when: always,
            act: |_, app, _, _| open_file(app),
        },
        Offer {
            binding: &Keys::SONGS,
            when: always,
            act: |_, app, _, _| open_songs(app),
        },
        Offer {
            binding: &Keys::WIZARD,
            when: always,
            act: |_, app, _, _| refuse_wizard(app),
        },
        Offer {
            binding: &Keys::PATTERNS,
            when: always,
            act: |_, app, _, _| open_patterns(app),
        },
        Offer {
            binding: &Keys::GENERATORS,
            when: always,
            act: |_, app, _, _| open_generators(app),
        },
        Offer {
            binding: &Keys::SCALES,
            when: always,
            act: |_, app, _, _| open_scales(app),
        },
        Offer {
            binding: &Keys::GROOVES,
            when: always,
            act: |_, app, _, _| open_grooves(app),
        },
        Offer {
            binding: &Keys::INSTRUMENTS,
            when: always,
            act: |_, app, _, _| open_instruments(app),
        },
        Offer {
            binding: &Keys::DRAWS,
            when: always,
            act: |_, app, _, _| open_draws(app),
        },
        Offer {
            binding: &Keys::ARRANGE,
            when: always,
            act: |_, app, _, _| open_arrange(app),
        },
        Offer {
            binding: &Keys::OPEN_SET_HERE,
            when: always,
            act: |_, app, _, _| App::open_set(app),
        },
        Offer {
            binding: &Keys::EXPORT_HERE,
            when: always,
            act: |_, app, _, _| crate::playback::exporting::export(app),
        },
        Offer {
            binding: &Keys::IMPORT_HERE,
            when: always,
            act: |_, app, _, _| open_import(app),
        },
        Offer {
            binding: &Keys::QUIT,
            when: always,
            act: |_, app, _, _| crate::ui::everywhere::quit_program(app),
        },
        Offer {
            binding: &PageKeys::SAVE,
            when: offered_by_the_tracker,
            act: |_, app, _, _| save(app),
        },
        Offer {
            binding: &Keys::SELECT,
            when: always,
            act: |page, _, _, key| page.move_cursor(key),
        },
        Offer {
            binding: &Keys::OPEN,
            when: always,
            act: MainPage::open_chosen,
        },
    ],
};

/// Save, which the tracker offers on every page itself, is left off the main screen's own keys.
fn offered_by_the_tracker(_page: &MainPage, _app: &App) -> bool {
    false
}

fn open_file(app: &mut App) {
    app.show_page(Box::new(FieldPage::new(FilePage)));
}

fn open_songs(app: &mut App) {
    app.show_page(Box::new(ListPage::new(SongsPage)));
}

/// The song wizard is not in this version: its key says so rather than opening a page.
fn refuse_wizard(app: &mut App) {
    app.refuse(messages::MSG_WIZARD_NOT_YET);
}

fn open_patterns(app: &mut App) {
    let page = PatternsPage::new(app);
    app.show_page(Box::new(page));
}

fn open_generators(app: &mut App) {
    let page = GeneratorsPage::new(app);
    app.show_page(Box::new(page));
}

fn open_scales(app: &mut App) {
    app.show_page(Box::new(ListPage::new(ScalesPage)));
}

fn open_grooves(app: &mut App) {
    app.show_page(Box::new(ListPage::new(GroovesPage)));
}

fn open_instruments(app: &mut App) {
    app.show_page(Box::new(ListPage::new(InstrumentsPage)));
}

fn open_draws(app: &mut App) {
    app.show_page(Box::new(FieldPage::new(DrawsPage)));
}

fn open_arrange(app: &mut App) {
    app.show_page(Box::new(ArrangePage::new()));
}

/// The MIDI import's file picker.
fn open_import(app: &mut App) {
    let picker = OpenPage::for_midi(app);
    app.show_page(Box::new(picker));
}

/// Save the set where it was opened from, asking where for a set never saved.
fn save(app: &mut App) {
    crate::ui::everywhere::save(app, None);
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

    /// ENTER: what the chosen button's own key does.
    fn open_chosen(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        let chosen = KeyItem::of(&Keys::CLASS, self.chosen);
        if let Some(act) = KEYS.act_of(&chosen) {
            act(self, app, item, key);
        }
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

    /// A key's button as the grid shows it, spanning some of its columns.
    fn button(&self, app: &App, binding: &'static Binding, span: usize) -> KeyButton {
        KeyButton {
            key: binding.name.to_string(),
            name: cell_name(binding).to_string(),
            count: self.count(app, binding),
            edge: self.edge_style(binding),
            chosen: same(binding, self.chosen),
            span,
        }
    }

    /// A row of the geometry as buttons, a key covering several places side by side one button spanning them all.
    fn button_row(&self, app: &App, row: &[&'static Binding; COLUMNS]) -> Vec<KeyButton> {
        let mut buttons = Vec::new();
        let mut column = 0;
        while column < COLUMNS {
            let binding = row[column];
            let mut last = column;
            while last + 1 < COLUMNS && same(row[last + 1], binding) {
                last += 1;
            }
            buttons.push(self.button(app, binding, last + 1 - column));
            column = last + 1;
        }
        buttons
    }

    /// A key of the file bar as the grid shows it.
    fn bar_key(&self, binding: &'static Binding) -> BarKey {
        BarKey {
            key: binding.name.to_string(),
            name: cell_name(binding).to_string(),
            chosen: same(binding, self.chosen),
        }
    }

    /// The box style of a key's button while it is not chosen: its page's theme color, or dim.
    fn edge_style(&self, binding: &'static Binding) -> RichStyle {
        match cell_theme(binding) {
            None => RichStyle::parse(Style::DIM),
            Some(theme) => RichStyle::parse(&RichStyle::rgb(themes::balanced(theme))),
        }
    }
}

impl Keyed for MainPage {
    fn name(&self) -> &'static str {
        "MainPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }

    fn keys(&self, app: &App) -> Vec<KeyItem> {
        KEYS.keys(self, app)
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if let Some(act) = KEYS.act_of(item) {
            act(self, app, item, key);
        }
    }
}

impl MainPage {
    /// A blank line, then the key grid: Arrange across the top and the pages under it, then the file bar.
    fn body_lines(&self, app: &App, width: usize, _height: usize) -> Vec<Text> {
        let rows = rows();
        let (buttons, bar) = rows.split_at(FILE_BAR_ROWS_FROM);
        let bar_keys = |row: &[&'static Binding; COLUMNS]| -> Vec<BarKey> {
            row.iter().map(|binding| self.bar_key(binding)).collect()
        };
        let grid = KeyGrid {
            rows: buttons
                .iter()
                .map(|row| self.button_row(app, row))
                .collect(),
            bar: bar.iter().map(bar_keys).collect(),
            in_bar: self.in_bar(),
        };
        let mut lines = vec![Text::default()];
        lines.extend(grid.draw(width, &mut Map::default()));
        lines
    }
}

/// The keys the main screen's footer shows.
const FOOTER: [&Binding; 4] = [
    &Keys::SELECT,
    &Keys::OPEN,
    &Keys::FOOTER_HELP,
    &Keys::FOOTER_ABOUT,
];

impl Page for MainPage {
    /// The footer: the cursor's keys, since the buttons show their own, then help and about.
    fn shown_keys(&self, _app: &App) -> Vec<KeyItem> {
        FOOTER
            .iter()
            .map(|binding| KeyItem::of(&Keys::CLASS, binding))
            .collect()
    }

    /// The body's lines; the page reports nothing it drew, so the map is empty.
    fn drawn(&self, app: &App, width: usize, height: usize) -> Drawn {
        Drawn::unmapped(self.body_lines(app, width, height))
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
    use crate::testing::screen_reader::Screen;

    /// The main screen as a person reads it: every page it opens is named in exactly one cell, at the smallest size and
    /// a large one, so that no cell is drawn twice and none is missing.
    #[test]
    fn the_main_screen_names_each_page_once() {
        let fluidsynth_installed = false;
        let synth = |drum: bool| {
            crate::track_instrument::new_track_instrument(
                TrackInstrumentDefault::BuiltIn,
                drum,
                fluidsynth_installed,
                None,
            )
        };
        let (melodic, drum) = (false, true);
        let mut tracker = crate::ui::app::Tracker::new(
            crate::document::Document::new_set(synth(melodic), synth(drum)).expect("a new set"),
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
            (crate::ui::app::SMALL_WIDTH, crate::ui::app::SMALL_HEIGHT),
            (crate::ui::app::LARGE_WIDTH, crate::ui::app::LARGE_HEIGHT),
        ] {
            tracker.resize(width, height);
            let screen = Screen::of(&tracker);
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
