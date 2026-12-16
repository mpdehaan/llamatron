// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A groove's page: its name, what its cells mean, and every one of its cells over its amount.

use llamatron_document::Document;
use llamatron_drawing::groove_cells::groove_lines;
use llamatron_drawing::map::Map;
use llamatron_drawing::pattern_grid::CELL_WIDTH;
use llamatron_drawing::row_grid::{RowGrid, RowGridLine, VisibleRowSteps};
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::groove::choice::groove_label;
use llamatron_model::objects::groove::factory::groove_cells;
use llamatron_strings::text::window::MSG_WINDOW_GROOVE_CAPTION;
use llamatron_strings::{fill, named};

use crate::description::details::{UiDetailsDescription, UiPageStripe};
use crate::description::sidebar::UiModeId;
use crate::looks::bespoke::{character_grid, drawn_page, UiBespokePage};
use crate::looks::page_colors::page_color;
use crate::window::page_trail::UiPageVisit;

pub(super) const PAGE: UiBespokePage = UiBespokePage { mode: UiModeId::Grooves, describe };

/// The width the grid is drawn at: any, since every cell is shown and its heading names no steps out of sight.
const ANY_WIDTH: usize = 0;

fn describe(document: &Document, name: &str, _: &UiPageVisit) -> Option<UiDetailsDescription> {
    let is_groove =
        document.setlist().names_of(SetSectionWords::GROOVES).iter().any(|found| found == name);
    if !is_groove {
        return None;
    }
    let setlist = document.setlist();
    let count = groove_cells(setlist, name).0.len();
    let every_cell = VisibleRowSteps { first: 0, last: count, height: count, step: 0 };
    let heading = |text, style| RowGridLine::Heading { text, style, steps_text: String::new() };
    let grid = RowGrid {
        lines: groove_lines(setlist, name, &heading, every_cell),
        cell_width: CELL_WIDTH,
    };
    let caption = named(MSG_WINDOW_GROOVE_CAPTION, &[(fill::NAME, groove_label(name).into())]);
    let stripe = UiPageStripe { color: page_color(UiModeId::Grooves.mode().group), caption };
    Some(drawn_page(stripe, character_grid(&grid.draw(ANY_WIDTH, &mut Map::default()))))
}
