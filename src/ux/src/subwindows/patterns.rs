// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window of the set's patterns described on the glass: the list that sorts them, the box that searches them, a tile
//! for each pattern of the row chosen, and where the one under the cursor is used; and the place of it under the
//! pointer.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_model::objects::setlist::uses::counted;
use llamatron_model::objects::track_type::TRACK_TYPE;
use llamatron_model::pages::pattern_lists::{pattern_uses, PatternListView};
use llamatron_session::patterns_window::{
    PatternsPlace, PatternsSpot, PatternsWindow, ShownPatterns, SEARCH_LIMIT,
};
use llamatron_strings::text::labels::PageName;
use llamatron_strings::text::marks::MSG_NONE_SHOWN;
use llamatron_strings::text::window::{
    ActionTitle, MSG_ADD_GROUP_ROW, MSG_NEW_PATTERN_BUTTON, MSG_PATTERNS_COUNTED,
    MSG_WINDOW_FILTER_PLACEHOLDER,
};

use crate::description::button_bar::UiBarButton;
use crate::description::details::UiBoxButton;
use crate::description::list::UiListDescription;
use crate::description::page::UiPageDescription;
use crate::description::pattern_row::UiTitledButton;
use crate::description::patterns::{UiPatternTile, UiPatternsPart};
use crate::description::subwindow::{UiSubwindowDescription, UiTextBox};
use crate::lights::UiLightId;
use crate::window::input::{UiClickCount, UiPointerPress};
use crate::window::targets::{UiTargetId, UiTargetRange};

/// The light of the tile whose pattern is listened to. Arrange's lights are numbered from 1.
pub const LISTENED_LIGHT: UiLightId = UiLightId(0);

/// The place of the row that adds a group in the range of the buttons over the list, after them.
const ADD_GROUP_PLACE: usize = PatternListView::ALL.len();

/// The target at a place in a range of targets.
fn target_at(range: UiTargetRange, at: usize) -> UiTargetId {
    UiTargetId(range.first() + u32::try_from(at).unwrap_or_default())
}

fn view_target(view: usize) -> UiTargetId {
    target_at(UiTargetRange::PatternsPlaces, view)
}

fn add_group_target() -> UiTargetId {
    target_at(UiTargetRange::PatternsPlaces, ADD_GROUP_PLACE)
}

pub(crate) fn row_target(row: usize) -> UiTargetId {
    target_at(UiTargetRange::PatternListRows, row)
}

pub(crate) fn tile_target(tile: usize) -> UiTargetId {
    target_at(UiTargetRange::PatternTiles, tile)
}

/// The window, its buttons as the window's commands are where its cursor is.
pub fn patterns_subwindow(
    window: &PatternsWindow,
    document: &Document,
    listened: Option<&str>,
    buttons: Vec<UiBarButton>,
) -> UiSubwindowDescription {
    let shown = window.shown(document);
    let title = shown.choice.as_ref().map_or(PageName::PATTERNS, |choice| &choice.title);
    let titled_tile = |place: PatternsPlace, title: &str| {
        let target = tile_target(shown.index_of(&place)?);
        Some(UiTitledButton { target, title: title.to_string() })
    };
    let part = UiPatternsPart {
        views: view_buttons(window.view()),
        add_group: window.has_add_group_row().then(|| UiTitledButton {
            target: add_group_target(),
            title: MSG_ADD_GROUP_ROW.to_string(),
        }),
        search_placeholder: MSG_WINDOW_FILTER_PLACEHOLDER.to_string(),
        has_search_keys: shown.place == PatternsPlace::Search,
        count: counted(shown.count(), MSG_PATTERNS_COUNTED),
        no_pattern: titled_tile(PatternsPlace::NoPattern, MSG_NONE_SHOWN),
        tiles: tiles(&shown, document, listened),
        new_pattern: titled_tile(PatternsPlace::NewPattern, MSG_NEW_PATTERN_BUTTON),
        play_hint: ActionTitle::LISTEN.to_string(),
        uses: uses(&shown, document),
        cursor: cursor(window, &shown),
    };
    let look = UiPageDescription::List(list(&shown));
    UiSubwindowDescription::settings_window(title, look)
        .with_buttons(buttons)
        .with_text_box(Some(search_box(window)))
        .with_patterns(part)
}

fn view_buttons(chosen: PatternListView) -> Vec<UiBoxButton> {
    let button = |(at, view): (usize, PatternListView)| UiBoxButton {
        target: view_target(at),
        section: None,
        icon: None,
        label: view.label().to_string(),
        is_open: view == chosen,
        has_settings: false,
    };
    PatternListView::ALL.into_iter().enumerate().map(button).collect()
}

/// The rows of the list, each with how many patterns it shows at its right.
fn list(shown: &ShownPatterns) -> UiListDescription {
    let cells = shown.rows.iter().map(|row| vec![row.title.clone(), row.names.len().to_string()]);
    let first = UiTargetRange::PatternListRows.first();
    let mut list = UiListDescription::of_rows(cells.collect(), first);
    if let Some(counts) = list.headings.last_mut() {
        counts.is_number = true;
    }
    list.chosen = list.row_target(shown.chosen);
    list.cursor = list.chosen.filter(|_| shown.place == PatternsPlace::Row);
    list
}

fn search_box(window: &PatternsWindow) -> UiTextBox {
    UiTextBox {
        target: UiTargetId(UiTargetRange::TextBox.first()),
        text: window.search().to_string(),
        area: None,
        longest: SEARCH_LIMIT.longest(),
        is_on_last_line: false,
    }
}

fn tiles(shown: &ShownPatterns, document: &Document, listened: Option<&str>) -> Vec<UiPatternTile> {
    let setlist = document.setlist();
    let tile = |at: usize| {
        let name = shown.pattern_at(at)?;
        Some(UiPatternTile {
            target: tile_target(at),
            play: target_at(UiTargetRange::PatternPlays, at),
            rename: target_at(UiTargetRange::PatternNames, at),
            name: name.to_string(),
            icon: setlist.pattern(name)?.get(&TRACK_TYPE).icon(),
            light: (listened == Some(name)).then_some(LISTENED_LIGHT),
        })
    };
    (0..shown.tiles.len()).filter_map(tile).collect()
}

/// Where the pattern under the cursor is used; empty with the cursor on any other place.
fn uses(shown: &ShownPatterns, document: &Document) -> String {
    match &shown.place {
        PatternsPlace::Pattern(name) => pattern_uses(document.scope(), name),
        _ => String::new(),
    }
}

/// The target of the place the cursor is on, where the list and the search box do not show it themselves.
fn cursor(window: &PatternsWindow, shown: &ShownPatterns) -> Option<UiTargetId> {
    match &shown.place {
        PatternsPlace::Views => {
            PatternListView::ALL.iter().position(|view| *view == window.view()).map(view_target)
        }
        PatternsPlace::AddGroup => Some(add_group_target()),
        PatternsPlace::NoPattern | PatternsPlace::Pattern(_) | PatternsPlace::NewPattern => {
            shown.cursor_tile().map(tile_target)
        }
        PatternsPlace::Row | PatternsPlace::Search => None,
    }
}

/// The place of the window under a press; none off them. The second click of a double click on a play button does
/// nothing, since it would stop what the first one started.
pub fn patterns_spot(press: &UiPointerPress) -> Option<PatternsSpot> {
    let at = |range: UiTargetRange| range.place_of(press.target);
    let of_click = |single: PatternsSpot, double: PatternsSpot| match press.clicks {
        UiClickCount::Single => Some(single),
        UiClickCount::Double => Some(double),
    };
    if at(UiTargetRange::TextBox).is_some() {
        return Some(PatternsSpot::Search);
    }
    if let Some(row) = at(UiTargetRange::PatternListRows) {
        return of_click(PatternsSpot::Row(row), PatternsSpot::OpenRow(row));
    }
    if let Some(tile) = at(UiTargetRange::PatternTiles) {
        return of_click(PatternsSpot::Tile(tile), PatternsSpot::TakeTile(tile));
    }
    if let Some(tile) = at(UiTargetRange::PatternNames) {
        return of_click(PatternsSpot::Tile(tile), PatternsSpot::RenameTile(tile));
    }
    if let Some(tile) = at(UiTargetRange::PatternPlays) {
        let is_single = press.clicks == UiClickCount::Single;
        return is_single.then_some(PatternsSpot::HearTile(tile));
    }
    let place = at(UiTargetRange::PatternsPlaces)?;
    let view = PatternListView::ALL.get(place).copied().map(PatternsSpot::View);
    view.or_else(|| (place == ADD_GROUP_PLACE).then_some(PatternsSpot::AddGroup))
}
