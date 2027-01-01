// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window of the set's patterns described on the glass: the list that sorts them, the box that searches them, a tile
//! for each pattern of the row chosen, and the facts of the one under the cursor; and the place of it under the pointer.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_document::Document;
use llamatron_model::objects::setlist::uses::counted;
use llamatron_model::objects::track_type::TRACK_TYPE;
use llamatron_model::pages::pattern_lists::{pattern_facts, pattern_uses, PatternListView};
use llamatron_session::patterns_window::{
    PatternsPlace, PatternsSpot, PatternsWindow, ShownPatterns, SEARCH_LIMIT,
};
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::labels::PageName;
use llamatron_strings::text::window::{
    ActionTitle, MSG_ADD_GROUP_ROW, MSG_NEW_PATTERN_BUTTON, MSG_PATTERNS_COUNTED,
    MSG_PATTERNS_SHOWN, MSG_WINDOW_FILTER_PLACEHOLDER,
};

use crate::description::button_bar::UiBarButton;
use crate::description::details::UiBoxButton;
use crate::description::list::UiListDescription;
use crate::description::page::UiPageDescription;
use crate::description::pattern_row::UiAddingButton;
use crate::description::patterns::{UiPatternFacts, UiPatternTile, UiPatternsPart};
use crate::description::subwindow::{UiSubwindowDescription, UiTextBox};
use crate::lights::UiLightId;
use crate::window::input::{UiClickCount, UiPointerPress};
use crate::window::targets::{UiTargetId, UiTargetRange};

/// The light of the tile whose pattern is listened to. Arrange's lights are numbered from 1.
pub const LISTENED_LIGHT: UiLightId = UiLightId(0);

/// The places of the window that are neither a row of its list nor a tile, each at its own number in their range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UiSinglePlace {
    Views,
    AddGroup = PatternListView::ALL.len() as isize,
    NewPattern,
}

/// The target at a place in a range of targets.
fn target_at(range: UiTargetRange, at: usize) -> UiTargetId {
    UiTargetId(range.first() + u32::try_from(at).unwrap_or_default())
}

fn single_target(place: UiSinglePlace) -> UiTargetId {
    target_at(UiTargetRange::PatternsPlaces, place as usize)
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
    let part = UiPatternsPart {
        views: view_buttons(window.view()),
        add_group: window
            .has_add_group_row()
            .then(|| adding_button(UiSinglePlace::AddGroup, MSG_ADD_GROUP_ROW)),
        search_placeholder: MSG_WINDOW_FILTER_PLACEHOLDER.to_string(),
        has_search_keys: shown.place == PatternsPlace::Search,
        heading: named(
            MSG_PATTERNS_SHOWN,
            &[
                (fill::NAME, shown.rows[shown.chosen].title.as_str().into()),
                (fill::PATTERNS, counted(shown.names().len(), MSG_PATTERNS_COUNTED).into()),
            ],
        ),
        tiles: tiles(&shown, document, listened),
        new_pattern: window
            .has_new_pattern_tile()
            .then(|| adding_button(UiSinglePlace::NewPattern, MSG_NEW_PATTERN_BUTTON)),
        play_hint: ActionTitle::LISTEN.to_string(),
        facts: facts(&shown, document),
        cursor: cursor(window, &shown),
    };
    let look = UiPageDescription::List(list(&shown));
    UiSubwindowDescription::settings_window(PageName::PATTERNS, look)
        .with_buttons(buttons)
        .with_text_box(Some(search_box(window)))
        .with_patterns(part)
}

fn adding_button(place: UiSinglePlace, title: &str) -> UiAddingButton {
    UiAddingButton { target: single_target(place), title: title.to_string() }
}

fn view_buttons(chosen: PatternListView) -> Vec<UiBoxButton> {
    let button = |(at, view): (usize, PatternListView)| UiBoxButton {
        target: target_at(UiTargetRange::PatternsPlaces, UiSinglePlace::Views as usize + at),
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
    let tile = |(at, name): (usize, &String)| {
        Some(UiPatternTile {
            target: tile_target(at),
            play: target_at(UiTargetRange::PatternPlays, at),
            rename: target_at(UiTargetRange::PatternNames, at),
            name: name.clone(),
            icon: setlist.pattern(name)?.get(&TRACK_TYPE).icon(),
            light: (listened == Some(name)).then_some(LISTENED_LIGHT),
        })
    };
    shown.names().iter().enumerate().filter_map(tile).collect()
}

fn facts(shown: &ShownPatterns, document: &Document) -> UiPatternFacts {
    let of_pattern = match &shown.place {
        PatternsPlace::Pattern(name) => {
            pattern_facts(document.setlist(), name).map(|facts| (name, facts))
        }
        _ => None,
    };
    match of_pattern {
        Some((name, facts)) => {
            UiPatternFacts { name: name.clone(), facts, uses: pattern_uses(document.scope(), name) }
        }
        None => UiPatternFacts {
            name: shown.rows[shown.chosen].title.clone(),
            facts: counted(shown.names().len(), MSG_PATTERNS_COUNTED),
            uses: String::new(),
        },
    }
}

/// The target of the place the cursor is on, where the list and the search box do not show it themselves.
fn cursor(window: &PatternsWindow, shown: &ShownPatterns) -> Option<UiTargetId> {
    match &shown.place {
        PatternsPlace::Views => {
            let at = PatternListView::ALL.iter().position(|view| *view == window.view())?;
            Some(target_at(UiTargetRange::PatternsPlaces, UiSinglePlace::Views as usize + at))
        }
        PatternsPlace::AddGroup => Some(single_target(UiSinglePlace::AddGroup)),
        PatternsPlace::NewPattern => Some(single_target(UiSinglePlace::NewPattern)),
        PatternsPlace::Pattern(_) => shown.cursor_tile().map(tile_target),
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
        return of_click(PatternsSpot::Pattern(tile), PatternsSpot::OpenPattern(tile));
    }
    if let Some(tile) = at(UiTargetRange::PatternNames) {
        return of_click(PatternsSpot::Pattern(tile), PatternsSpot::RenamePattern(tile));
    }
    if let Some(tile) = at(UiTargetRange::PatternPlays) {
        let is_single = press.clicks == UiClickCount::Single;
        return is_single.then_some(PatternsSpot::HearPattern(tile));
    }
    let place = at(UiTargetRange::PatternsPlaces)?;
    if let Some(view) = PatternListView::ALL.get(place) {
        return Some(PatternsSpot::View(*view));
    }
    let spots = [
        (UiSinglePlace::AddGroup, PatternsSpot::AddGroup),
        (UiSinglePlace::NewPattern, PatternsSpot::NewPattern),
    ];
    spots.into_iter().find(|(single, _)| *single as usize == place).map(|(_, spot)| spot)
}
