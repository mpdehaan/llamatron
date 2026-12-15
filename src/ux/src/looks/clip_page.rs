// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A clip's page drawn from the open set: its Patterns tab of the patterns it plays, its own tabs, its name above the
//! first, the generators built into it, then the generators it lists.

use llamatron_core::editing::described::{HasSettings as _, SettingsTab};
use llamatron_model::addresses::generator_address::GeneratorAddress;
use llamatron_model::addresses::{ClipRef, GeneratorOwner};
use llamatron_model::objects::clip::{self, ClipSlot};
use llamatron_model::objects::scene::generators_tab;
use llamatron_session::document::Document;
use llamatron_strings::text::window::MSG_WINDOW_CLIP_CAPTION;
use llamatron_strings::{fill, labels, named};

use crate::description::details::{UiDetailsDescription, UiPageColor, UiPageStripe};
use crate::description::list::UiListDescription;
use crate::looks::details::{describe_sourced_page, UiSourcedPage, UiSourcedTab};
use crate::window::cursor_place::UiCursorPlace;
use crate::window::page_address::UiPageAddress;

/// The rows a clip's list of patterns shows at once, and the cells its box is wide at least, room for a long pattern's
/// name (the user, 2026-12-14).
const SHOWN_PATTERNS: u32 = 8;
const PATTERN_LIST_CELLS: u32 = 40;

/// A clip's page on the tab of a title, else on its Patterns tab; None where the song has no such clip.
pub fn describe_clip_page(
    document: &Document,
    scene: &str,
    track: &str,
    title: Option<&str>,
) -> Option<UiDetailsDescription> {
    let song = document.song();
    let index = (0..song.scenes().len()).find(|index| song.scene_name(*index) == scene)?;
    let held = ClipRef { scene: index, track: track.to_string() };
    let patterns = clip_patterns(document, scene, track)?;
    let own = |placed| UiSourcedTab {
        placed,
        rows: Box::new(held.clone()),
        is_on: None,
        is_group_start: false,
    };
    let list_tab =
        SettingsTab { label: labels::MSG_PATTERNS_LABEL, top: Vec::new(), columns: Vec::new() };
    let mut tabs = vec![UiSourcedTab { is_group_start: true, ..own(list_tab) }];
    let mut placed = ClipSlot::placed();
    if let Some(settings) = placed.first_mut() {
        settings.top = vec![clip::NAME.id()];
    }
    tabs.extend(placed.into_iter().map(own));
    let holder = GeneratorOwner::Clip(held.clone());
    for kind in holder.track_kind(song).built_in_kinds() {
        let address = GeneratorAddress::BuiltIn { holder: holder.clone(), kind };
        let Some(placed) = address.shown_tab(document.scope()) else { continue };
        let is_on = Some(address.is_enabled(document.scope()));
        tabs.push(UiSourcedTab { placed, rows: Box::new(address), is_on, is_group_start: false });
    }
    tabs.push(own(generators_tab()));
    let caption =
        named(MSG_WINDOW_CLIP_CAPTION, &[(fill::SCENE, scene.into()), (fill::TRACK, track.into())]);
    let page = UiSourcedPage {
        stripe: UiPageStripe { color: UiPageColor::Arrange, caption },
        sides: None,
        tabs,
        head: None,
    };
    let mut described = describe_sourced_page(page, title, document)?;
    if described.chosen_tab().is_some_and(|tab| tab.title == labels::MSG_PATTERNS_LABEL) {
        let first = u32::try_from(described.places().len() + 1).unwrap_or(u32::MAX);
        described.list = Some(patterns_list(patterns, first));
    }
    Some(described)
}

/// The patterns a clip plays, in its list's order; None where the song has no such clip.
fn clip_patterns(document: &Document, scene: &str, track: &str) -> Option<Vec<String>> {
    let song = document.song();
    let index = (0..song.scenes().len()).find(|index| song.scene_name(*index) == scene)?;
    let held = ClipRef { scene: index, track: track.to_string() };
    Some(held.clip_in(song)?.get(&clip::PATTERNS))
}

/// The page J opens from a page with its cursor on a place, as the tracker's J does: from a clip's cell on Arrange, its
/// one pattern, or the clip's page where it plays several; from a clip's page, the pattern under the cursor in its list
/// of patterns, else its first. None from any other place.
pub fn jump_target(
    document: &Document,
    address: &UiPageAddress,
    cursor: Option<&UiCursorPlace>,
) -> Option<UiPageAddress> {
    match (address, cursor) {
        (UiPageAddress::Arrange, Some(UiCursorPlace::Clip { track, scene })) => {
            match clip_patterns(document, scene, track)?.as_slice() {
                [only] => Some(UiPageAddress::pattern(only)),
                _ => Some(UiPageAddress::Clip { track: track.clone(), scene: scene.clone() }),
            }
        }
        (UiPageAddress::Clip { track, scene }, _) => {
            let patterns = clip_patterns(document, scene, track)?;
            let under = match cursor {
                Some(UiCursorPlace::Row(name)) if patterns.contains(name) => Some(name),
                _ => patterns.first(),
            };
            under.map(|name| UiPageAddress::pattern(name))
        }
        _ => None,
    }
}

/// The list of the patterns a clip plays, under its heading, the row that adds one last, in a box at least as wide as a
/// long pattern's name, its rows' targets numbered from a first.
fn patterns_list(names: Vec<String>, first: u32) -> UiListDescription {
    let mut list = UiListDescription::adding(labels::MSG_PATTERNS_LABEL, names, first);
    if let Some(heading) = list.headings.first_mut() {
        heading.cells = heading.cells.max(PATTERN_LIST_CELLS);
    }
    list.shown_rows = Some(SHOWN_PATTERNS);
    list
}
