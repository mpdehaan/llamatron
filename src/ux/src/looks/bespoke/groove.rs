// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A groove's page: the groove's page as the model declares it, under its stripe, then what its cells mean and every
//! one of its cells over its amount.

use llamatron_document::Document;
use llamatron_drawing::groove_cells::groove_lines;
use llamatron_drawing::map::Map;
use llamatron_drawing::pattern_grid::CELL_WIDTH;
use llamatron_drawing::row_grid::{RowGrid, RowGridLine, VisibleRowSteps};
use llamatron_model::objects::groove::factory::groove_cells;
use llamatron_model::pages::page_object::PageObject;

use crate::description::details::UiDetailsDescription;
use crate::description::sidebar::UiModeId;
use crate::looks::bespoke::{character_grid, drawn_page, UiBespokePage};
use crate::looks::pages::object_page;
use crate::window::page_trail::UiPageVisit;

pub(super) const PAGE: UiBespokePage = UiBespokePage { mode: UiModeId::Grooves, describe };

/// The width the grid is drawn at: any, since every cell is shown and its heading names no steps out of sight.
const ANY_WIDTH: usize = 0;

fn describe(document: &Document, name: &str, _: &UiPageVisit) -> Option<UiDetailsDescription> {
    let page = object_page(&PageObject::Groove(name.to_string()), document)?;
    let setlist = document.setlist();
    let count = groove_cells(setlist, name).0.len();
    let every_cell = VisibleRowSteps { first: 0, last: count, height: count, step: 0 };
    let heading = |text, style| RowGridLine::Heading { text, style, steps_text: String::new() };
    let grid = RowGrid {
        lines: groove_lines(setlist, name, &heading, every_cell),
        cell_width: CELL_WIDTH,
    };
    Some(drawn_page(page.stripe, character_grid(&grid.draw(ANY_WIDTH, &mut Map::default()))))
}
