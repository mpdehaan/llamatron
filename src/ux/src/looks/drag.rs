// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The drag under way described from the session's drag and what the page, the sidebar and the window of the patterns
//! show: the block as the place it came from shows the carried thing, that place's target, and where it would land, only
//! where it can.

use llamatron_core::editing::icon::Icon;
use llamatron_model::addresses::effect_moves;
use llamatron_model::pages::lists::ListRowId;
use llamatron_model::pages::pattern_lists::PatternFilter;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::dragging::{Carried, Drag, DragPlace, Landing};
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::patterns_window::ShownPatterns;

use crate::description::arrange::UiArrangeDescription;
use crate::description::details::UiDetailsDescription;
use crate::description::drag::{UiDragDescription, UiDragLook, UiLanding};
use crate::description::list::UiListDescription;
use crate::description::page::UiPageDescription;
use crate::subwindows::patterns::{row_target, tile_target};
use crate::window::targets::{UiTargetId, UiTargetTable};

/// Where a drag lands, where it can land and what is shown has a target for the place.
fn landing_shown(
    drag: &Drag,
    target_of: impl Fn(&DragPlace) -> Option<UiTargetId>,
) -> Option<UiLanding> {
    let landing = drag.landing().filter(|landing| landing.can_land())?;
    Some(UiLanding { target: target_of(landing.place())?, kind: landing.kind() })
}

/// A drag of a tile in the window of the patterns as the page draws it.
pub fn describe_tile_drag(drag: &Drag, shown: &ShownPatterns) -> UiDragDescription {
    let name = match drag.carried() {
        Carried::Item { name, .. } => name.as_str(),
        _ => "",
    };
    let from = shown.names().iter().position(|each| each == name).map(tile_target);
    let group_target = |place: &DragPlace| {
        let DragPlace::PatternGroup(group) = place else { return None };
        let filter = PatternFilter::Group(group.clone());
        shown.rows.iter().position(|row| row.filter == filter).map(row_target)
    };
    let landing = landing_shown(drag, group_target);
    UiDragDescription { landing, ..block(UiDragLook::AsItsBox, None, name, from) }
}

/// A drag as the page draws it: the block of what is dragged, and its landing.
pub fn describe_drag(
    drag: &Drag,
    page: &UiPageDescription,
    sidebar: &UiListDescription,
) -> UiDragDescription {
    let block = match (drag.carried(), page) {
        (Carried::Item { mode, name }, _) => item_block(item_look(drag), (*mode, name), sidebar),
        (carried, UiPageDescription::Arrange(arrange)) => arrange_block(carried, arrange),
        (carried, UiPageDescription::Details(details)) => details_block(carried, details),
        (_, UiPageDescription::List(_)) => block(UiDragLook::Named, None, "", None),
    };
    let page_target = |place: &DragPlace| match place {
        DragPlace::Page(place) => UiTargetTable::of(page.places()).target(place),
        DragPlace::PatternGroup(_) => None,
    };
    UiDragDescription { landing: landing_shown(drag, page_target), ..block }
}

/// A block on the pointer, by its look, its icon, its name and the place it came from, not yet over any place.
fn block(
    look: UiDragLook,
    icon: Option<Icon>,
    name: &str,
    from: Option<UiTargetId>,
) -> UiDragDescription {
    UiDragDescription { look, icon, name: name.to_string(), from, landing: None }
}

/// How the block of an item of the sidebar's list looks: a clip, or over a field of a page that it would land on, its name
/// at the pointer.
fn item_look(drag: &Drag) -> UiDragLook {
    let landing = drag.landing().filter(|landing| landing.can_land());
    if let Some(DragPlace::Page(Focus::Field(_))) = landing.map(Landing::place) {
        return UiDragLook::NameAtCorner;
    }
    UiDragLook::AsAClip
}

/// The block of an item of the sidebar's list, by its row's first cell and its row's icon, else its mode's.
fn item_block(
    look: UiDragLook,
    (mode, name): (SidebarMode, &str),
    sidebar: &UiListDescription,
) -> UiDragDescription {
    let from = UiTargetTable::of(sidebar.places()).target(&Focus::Row(ListRowId::new(name)));
    let row = sidebar.rows.iter().find(|row| Some(row.target) == from);
    let shown = row.and_then(|row| row.cells.first()).map_or(name, String::as_str);
    let icon = row.and_then(|row| row.icon).unwrap_or(mode.icon());
    block(look, Some(icon), shown, from)
}

/// The block of a thing of Arrange: a scene and a track as their headers and a clip as its cell, a scene and a clip by
/// their name alone and a track by its header's icon and name.
fn arrange_block(carried: &Carried, arrange: &UiArrangeDescription) -> UiDragDescription {
    let (icon, name, from) = match *carried {
        Carried::Scene(id) => {
            let mut headers = arrange.scenes.iter().map(|row| &row.header);
            let header = headers.find(|header| header.id == id);
            (None, header.map(|header| &header.name), header.map(|header| header.target))
        }
        Carried::Track(id) => {
            let header = arrange.tracks().find(|header| header.id == id);
            let icon = header.map(|header| header.icon);
            (icon, header.map(|header| &header.name), header.map(|header| header.target))
        }
        Carried::Clip { track, scene } => {
            let from = UiTargetTable::of(arrange.places()).target(&Focus::Clip { track, scene });
            (None, arrange.clip_at(track, scene).map(|clip| &clip.name), from)
        }
        _ => (None, None, None),
    };
    block(UiDragLook::AsItsBox, icon, name.map_or("", String::as_str), from)
}

/// The block of a thing of a page of details: a row of its list by its name alone, and an effect block by its effect's
/// name as its FX field shows it.
fn details_block(carried: &Carried, details: &UiDetailsDescription) -> UiDragDescription {
    match carried {
        Carried::Row(row) => {
            let from = UiTargetTable::of(details.places()).target(&Focus::Row(row.clone()));
            block(UiDragLook::Named, None, row.name(), from)
        }
        Carried::EffectBlock { owner, number } => {
            let (rows, setting) = effect_moves::head(owner.clone(), *number);
            let id = FieldId::Setting { rows, setting };
            let effect = details.field(&id).map_or("", |field| field.value_text.as_str());
            let tile = details.cursor_place_of(&id);
            let from = UiTargetTable::of(details.places()).target(&tile);
            block(UiDragLook::NamedBox, None, effect, from)
        }
        _ => block(UiDragLook::Named, None, "", None),
    }
}
