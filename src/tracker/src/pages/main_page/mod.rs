// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The main screen, a grid of buttons that open the pages.

use llamatron_engine::realizer::SongRealizer;
use llamatron_names::file_format::Section;
use llamatron_names::generator_names;
use llamatron_strings::{labels, messages};

use crate::fields::field_page::FieldPage;
use crate::keybindings::{Binding, KeyClass, MainPage as Keys, Page as PageKeys};
use crate::keys::shown::KeyItem;
use crate::keys::stepping::{arrow_direction, Direction};
use crate::page_core::app::App;
use crate::page_core::everywhere::quit_program;
use crate::page_core::key_table::{always, KeyEntry, KeyPress, KeyTable};
use crate::page_core::page::{Drawn, Duration, Identity, Keyed, Named, Page};
use crate::pages::arrange::arrange_page::ArrangePage;
use crate::pages::generators::generators_page::GeneratorsPage;
use crate::pages::list_page::{ListPage, TabbedListPage};
use crate::pages::pattern::patterns_page::PatternsPage;
use crate::pages::set::draws_page::DrawsPage;
use crate::pages::set::file_page::FilePage;
use crate::pages::set::grooves_page::GroovesPage;
use crate::pages::set::mixers_page::MixersPage;
use crate::pages::set::open_page::OpenPage;
use crate::pages::set::scales_page::ScalesPage;
use crate::pages::set::songs_page::SongsPage;
use crate::playback::exporting::export;
use crate::screen::drawing::Style;
use crate::screen::style::Style as RichStyle;
use crate::screen::text::Text;
use crate::screen::themes::{self, Color};
use crate::widgets::grids::key_grid::{BarKey, KeyButton, KeyGrid, COLUMNS};
use crate::widgets::map::Map;
use crate::widgets::Widget;

const GRID_ROWS: usize = 6;
const FIRST_FILE_BAR_ROW: usize = 4;

const GENERATOR_SECTIONS: [&str; 10] = [
    generator_names::ARPS,
    generator_names::CHORDS,
    generator_names::DRIFTS,
    generator_names::GUITARIFIES,
    generator_names::HOCKETS,
    generator_names::MUSICIANS,
    generator_names::PHRASINGS,
    generator_names::SHAPES,
    generator_names::TIMINGS,
    Section::CHAINS,
];

/// A row's buttons from left to right, None where there is no button.
type GridRow = [Option<&'static Binding>; COLUMNS];
type Grid = [GridRow; GRID_ROWS];

fn rows() -> Grid {
    [
        [&Keys::ARRANGE, &Keys::ARRANGE, &Keys::ARRANGE].map(Some),
        [&Keys::SONGS, &Keys::WIZARD, &Keys::PATTERNS].map(Some),
        [&Keys::SCALES, &Keys::GENERATORS, &Keys::DRAWS].map(Some),
        [Some(&Keys::GROOVES), Some(&Keys::MIXERS), None],
        [&Keys::OPEN_SET_HERE, &Keys::IMPORT_HERE, &Keys::FILE].map(Some),
        [&PageKeys::SAVE, &Keys::EXPORT_HERE, &Keys::QUIT].map(Some),
    ]
}

fn holds_button(cell: Option<&'static Binding>, binding: &'static Binding) -> bool {
    cell.is_some_and(|held| is_same_button(held, binding))
}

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
        (&Keys::MIXERS, themes::MIXERS),
        (&Keys::DRAWS, themes::DRAWS),
        (&Keys::FILE, themes::SET_FILE),
    ];
    found
        .iter()
        .find(|(cell, _)| std::ptr::eq(*cell, binding))
        .map(|(_, theme)| *theme)
}

static KEYS: KeyTable<MainPage> = KeyTable {
    class: &Keys::CLASS,
    table: &[
        KeyEntry {
            binding: &Keys::FILE,
            when: always,
            action: |_, app, _| open_file(app),
        },
        KeyEntry {
            binding: &Keys::SONGS,
            when: always,
            action: |_, app, _| open_songs(app),
        },
        KeyEntry {
            binding: &Keys::WIZARD,
            when: always,
            action: |_, app, _| refuse_wizard(app),
        },
        KeyEntry {
            binding: &Keys::PATTERNS,
            when: always,
            action: |_, app, _| open_patterns(app),
        },
        KeyEntry {
            binding: &Keys::GENERATORS,
            when: always,
            action: |_, app, _| open_generators(app),
        },
        KeyEntry {
            binding: &Keys::SCALES,
            when: always,
            action: |_, app, _| open_scales(app),
        },
        KeyEntry {
            binding: &Keys::GROOVES,
            when: always,
            action: |_, app, _| open_grooves(app),
        },
        KeyEntry {
            binding: &Keys::MIXERS,
            when: always,
            action: |_, app, _| open_mixers(app),
        },
        KeyEntry {
            binding: &Keys::DRAWS,
            when: always,
            action: |_, app, _| open_draws(app),
        },
        KeyEntry {
            binding: &Keys::ARRANGE,
            when: always,
            action: |_, app, _| open_arrange(app),
        },
        KeyEntry {
            binding: &Keys::OPEN_SET_HERE,
            when: always,
            action: |_, app, _| App::open_set(app),
        },
        KeyEntry {
            binding: &Keys::EXPORT_HERE,
            when: always,
            action: |_, app, _| export(app),
        },
        KeyEntry {
            binding: &Keys::IMPORT_HERE,
            when: always,
            action: |_, app, _| open_import(app),
        },
        KeyEntry {
            binding: &Keys::QUIT,
            when: always,
            action: |_, app, _| quit_program(app),
        },
        KeyEntry {
            binding: &PageKeys::SAVE,
            when: never_offered,
            action: |_, app, _| save(app),
        },
        KeyEntry {
            binding: &Keys::SELECT,
            when: always,
            action: |page, _, press| page.move_cursor(press.key),
        },
        KeyEntry {
            binding: &Keys::OPEN,
            when: always,
            action: MainPage::open_chosen,
        },
    ],
};

/// For Save, which the tracker offers on every page.
fn never_offered(_page: &MainPage, _app: &App) -> bool {
    false
}

fn open_file(app: &mut App) {
    app.show_page(Box::new(FieldPage::new(FilePage)));
}

fn open_mixers(app: &mut App) {
    app.show_page(Box::new(FieldPage::new(MixersPage)));
}

fn open_songs(app: &mut App) {
    app.show_page(Box::new(ListPage::new(SongsPage)));
}

fn refuse_wizard(app: &mut App) {
    app.refuse(messages::MSG_WIZARD_NOT_YET);
}

fn open_patterns(app: &mut App) {
    app.show_page(Box::new(TabbedListPage::new(PatternsPage::default())));
}

fn open_generators(app: &mut App) {
    app.show_page(Box::new(ListPage::new(GeneratorsPage::default())));
}

fn open_scales(app: &mut App) {
    app.show_page(Box::new(ListPage::new(ScalesPage)));
}

fn open_grooves(app: &mut App) {
    app.show_page(Box::new(ListPage::new(GroovesPage)));
}

fn open_draws(app: &mut App) {
    app.show_page(Box::new(FieldPage::new(DrawsPage)));
}

fn open_arrange(app: &mut App) {
    app.show_page(Box::new(ArrangePage::new()));
}

fn open_import(app: &mut App) {
    let picker = OpenPage::for_midi(app);
    app.show_page(Box::new(picker));
}

fn save(app: &mut App) {
    crate::page_core::everywhere::save(app, None);
}

fn is_same_button(first: &'static Binding, second: &'static Binding) -> bool {
    std::ptr::eq(first, second)
}

fn cell_positions(rows: &Grid, binding: &'static Binding) -> Vec<(usize, usize)> {
    let mut positions = Vec::new();
    for (row, cells) in rows.iter().enumerate() {
        for (column, cell) in cells.iter().enumerate() {
            if holds_button(*cell, binding) {
                positions.push((row, column));
            }
        }
    }
    positions
}

/// None at an edge of the grid.
fn next_position(
    rows: &Grid,
    position: (usize, usize),
    direction: Direction,
) -> Option<(usize, usize)> {
    let offset = direction.step().offset();
    let (row_step, column_step) = if direction.is_vertical() {
        (offset, 0)
    } else {
        (0, offset)
    };
    let here = rows[position.0][position.1]?;
    let (mut row, mut column) = (position.0 as i64, position.1 as i64);
    let there = loop {
        row += row_step;
        column += column_step;
        if row < 0 || column < 0 || row as usize >= rows.len() || column as usize >= COLUMNS {
            return None;
        }
        let Some(there) = rows[row as usize][column as usize] else {
            continue;
        };
        if !is_same_button(there, here) {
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

    fn open_chosen(&mut self, app: &mut App, press: &KeyPress<'_>) {
        let chosen = KeyItem::of(&Keys::CLASS, self.chosen);
        if let Some(act) = KEYS.action_for(&chosen) {
            act(self, app, press);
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
        rows()[FIRST_FILE_BAR_ROW..]
            .iter()
            .any(|row| row.iter().any(|cell| holds_button(*cell, self.chosen)))
    }

    fn move_cursor(&mut self, key: &str) {
        let rows = rows();
        let Some(there) = next_position(&rows, self.row_and_column(), arrow_direction(key)) else {
            return;
        };
        if let Some(chosen) = rows[there.0][there.1] {
            self.chosen = chosen;
            self.position = Some(there);
        }
    }

    fn count(&self, app: &App, binding: &'static Binding) -> Option<String> {
        let setlist = app.document.setlist();
        if is_same_button(binding, &Keys::GENERATORS) {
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
            (&Keys::GROOVES, Section::GROOVES),
        ]
        .into_iter()
        .find(|(cell, _)| is_same_button(cell, binding))
        .map(|(_, section)| section)?;
        Some(setlist.items(section).len().to_string())
    }

    fn button(&self, app: &App, binding: &'static Binding, span: usize) -> KeyButton {
        KeyButton {
            key: binding.name.to_string(),
            name: cell_name(binding).to_string(),
            count: self.count(app, binding),
            edge: self.edge_style(binding),
            chosen: is_same_button(binding, self.chosen),
            span,
        }
    }

    fn button_row(&self, app: &App, row: &GridRow) -> Vec<KeyButton> {
        let mut buttons = Vec::new();
        let mut column = 0;
        while column < COLUMNS {
            let Some(binding) = row[column] else {
                break;
            };
            let mut last = column;
            while last + 1 < COLUMNS && holds_button(row[last + 1], binding) {
                last += 1;
            }
            buttons.push(self.button(app, binding, last + 1 - column));
            column = last + 1;
        }
        buttons
    }

    fn bar_key(&self, binding: &'static Binding) -> BarKey {
        BarKey {
            key: binding.name.to_string(),
            name: cell_name(binding).to_string(),
            chosen: is_same_button(binding, self.chosen),
        }
    }

    fn edge_style(&self, binding: &'static Binding) -> RichStyle {
        match cell_theme(binding) {
            None => RichStyle::parse(Style::DIM),
            Some(theme) => RichStyle::parse(&RichStyle::rgb(themes::balanced(theme))),
        }
    }
}

impl Named for MainPage {
    fn name(&self) -> &'static str {
        "MainPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Keyed for MainPage {
    fn keys(&self, app: &App) -> Vec<KeyItem> {
        KEYS.keys(self, app)
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if let Some(act) = KEYS.action_for(item) {
            act(self, app, &KeyPress { item, key });
        }
    }
}

impl MainPage {
    fn body_lines(&self, app: &App, width: usize, _height: usize) -> Vec<Text> {
        let rows = rows();
        let (buttons, bar) = rows.split_at(FIRST_FILE_BAR_ROW);
        let bar_keys = |row: &GridRow| -> Vec<BarKey> {
            let buttons = row.iter().flatten();
            buttons.map(|binding| self.bar_key(binding)).collect()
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

const FOOTER: [&Binding; 4] = [
    &Keys::SELECT,
    &Keys::OPEN,
    &Keys::FOOTER_HELP,
    &Keys::FOOTER_ABOUT,
];

impl Identity for MainPage {
    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![labels::Crumb::MAIN_SCREEN.to_string()]
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::MAIN_SCREEN)
    }

    fn caption(&self, _app: &App) -> Option<String> {
        Some(String::new())
    }

    fn duration(&self, app: &App) -> Duration {
        if let Some(playing) = app.transport.playing_clock() {
            return Duration::Clock(playing);
        }
        let document = &app.document;
        Duration::Seconds(
            SongRealizer::new(document.setlist(), document.song(), None).song_seconds(),
        )
    }
}

impl Page for MainPage {
    fn shown_keys(&self, _app: &App) -> Vec<KeyItem> {
        FOOTER
            .iter()
            .map(|binding| KeyItem::of(&Keys::CLASS, binding))
            .collect()
    }

    fn drawn(&self, app: &App, width: usize, height: usize) -> Drawn {
        Drawn::unmapped(self.body_lines(app, width, height))
    }

    fn identity(&self) -> &dyn Identity {
        self
    }

    fn identity_mut(&mut self) -> &mut dyn Identity {
        self
    }
}

#[cfg(test)]
mod tests;
