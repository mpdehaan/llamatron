// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The row of a clip's patterns, each with its count, over the notes of the one chosen in it.

use llamatron_document::Document;
use llamatron_model::addresses::addressed::SettingRows as _;
use llamatron_model::addresses::clip_pattern_ref::ClipPatternRef;
use llamatron_model::addresses::ClipRef;
use llamatron_model::commands::bars::CLIP_PATTERN_BUTTONS;
use llamatron_model::objects::clip::clip_pattern::COUNT;
use llamatron_model::pages::lists::row_ids;
use llamatron_model::pages::page_tab::PageRow;
use llamatron_session::navigation::open_pages::PageVisit;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_strings::text::marks::MSG_PATTERN_COUNT_SHOWN;
use llamatron_strings::text::window::{MSG_WINDOW_ADD_PATTERN, MSG_WINDOW_PATTERN_LIST};
use llamatron_strings::{fill, named};

use crate::description::button_bar::enabled_buttons;
use crate::description::details::UiFieldDescription;
use crate::description::pattern_row::{UiAddingButton, UiPatternRow, UiPlacedPattern};
use crate::looks::details::{placed_buttons, row_fields, UiDetailsNumbers};

/// None on a page that shows no row of patterns. A pattern picked up is where the keys took it.
pub(super) fn pattern_row(
    document: &Document,
    visit: &PageVisit,
    numbers: &mut UiDetailsNumbers,
) -> Option<UiPatternRow> {
    let scope = document.scope();
    let names = visit.clip_patterns(scope)?;
    let chosen = visit.chosen_pattern(scope)?;
    let PageAddress::Clip { track, scene } = visit.address else { return None };
    let clip = ClipRef { scene: scope.song().scene_index(scene)?, track };
    let mut entries: Vec<(usize, String)> = names.into_iter().enumerate().collect();
    if let Some(carried) = visit.carried_row {
        carried.move_in(&mut entries);
    }
    let rows = row_ids(entries.iter().map(|(_, name)| name.as_str()));
    let mut patterns = Vec::new();
    for ((index, name), row) in entries.into_iter().zip(rows) {
        let target = numbers.target();
        let count = count_field(ClipPatternRef { clip, index }, document, numbers)?;
        let is_chosen = index == chosen;
        patterns.push(UiPlacedPattern { target, row: Some(row), name, is_chosen, count });
    }
    let title = MSG_WINDOW_ADD_PATTERN.to_string();
    let adding = UiAddingButton { target: numbers.target(), title };
    let buttons = placed_buttons(enabled_buttons(CLIP_PATTERN_BUTTONS), numbers);
    let label = MSG_WINDOW_PATTERN_LIST.to_string();
    Some(UiPatternRow { label, patterns, adding, buttons })
}

fn count_field(
    entry: ClipPatternRef,
    document: &Document,
    numbers: &mut UiDetailsNumbers,
) -> Option<UiFieldDescription> {
    let row = PageRow::Setting { rows: entry.shared(), setting: COUNT.id() };
    let field = row_fields(&[row], document, numbers).pop()?;
    let shown = named(MSG_PATTERN_COUNT_SHOWN, &[(fill::COUNT, field.value_text.as_str().into())]);
    Some(field.with_value(shown))
}
