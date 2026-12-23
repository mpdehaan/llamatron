// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The drag under way described from the session's drag and what the page and the sidebar show: the label as the place
//! it came from shows the carried thing, that place's target, and where it would land, only where it can.

use llamatron_core::editing::icon::Icon;
use llamatron_model::addresses::effect_moves;
use llamatron_model::pages::lists::ListRowId;
use llamatron_session::dragging::{Carried, Drag, DragPlace};
use llamatron_session::navigation::focus::{FieldId, Focus};

use crate::description::arrange::UiTrackHeader;
use crate::description::drag::{UiDragDescription, UiLanding};
use crate::description::list::UiListDescription;
use crate::description::page::UiPageDescription;
use crate::window::targets::{UiTargetId, UiTargetTable};

/// Where a drag lands, where the page or the sidebar's list shows the place and it can land.
fn landing_shown(
    drag: &Drag,
    page: &UiPageDescription,
    sidebar: &UiListDescription,
) -> Option<UiLanding> {
    let landing = drag.landing().filter(|landing| landing.can_land())?;
    let target = match landing.place() {
        DragPlace::Page(place) => UiTargetTable::of(page.places()).target(place),
        DragPlace::Sidebar(place) => UiTargetTable::of(sidebar.places()).target(place),
    };
    Some(UiLanding { target: target?, kind: landing.kind() })
}

/// A drag as the page draws it: a scene by its header's name alone, a track by its header's icon and name, an item of
/// the sidebar's list by its row's icon and first cell, a row of a page's list or an item of a tab's by its name alone,
/// an effect block by its effect's name as its FX field shows it; its landing where the page or the sidebar's list shows the place and it
/// can land.
pub fn describe_drag(
    drag: &Drag,
    page: &UiPageDescription,
    sidebar: &UiListDescription,
) -> UiDragDescription {
    let landing = landing_shown(drag, page, sidebar);
    let described = |icon: Option<Icon>, name: &str, from: Option<UiTargetId>| UiDragDescription {
        icon,
        name: name.to_string(),
        from,
        landing,
    };
    match (drag.carried(), page) {
        (&Carried::Scene(id), UiPageDescription::Arrange(arrange)) => {
            let header =
                arrange.scenes.iter().map(|row| &row.header).find(|header| header.id == id);
            described(
                None,
                header.map_or("", |header| &header.name),
                header.map(|header| header.target),
            )
        }
        (&Carried::Track(id), UiPageDescription::Arrange(arrange)) => {
            let header = arrange.tracks().find(|header| header.id == id);
            let (icon, from) =
                (header.map(UiTrackHeader::kind_icon), header.map(UiTrackHeader::target));
            described(icon, header.map_or("", |header| &header.name), from)
        }
        (Carried::Item { name, .. }, _) => {
            let from =
                UiTargetTable::of(sidebar.places()).target(&Focus::Row(ListRowId::new(name)));
            let row = sidebar.rows.iter().find(|row| Some(row.target) == from);
            let shown = row.and_then(|row| row.cells.first()).unwrap_or(name);
            described(row.and_then(|row| row.icon), shown, from)
        }
        (Carried::Row(row), _) => {
            let from = UiTargetTable::of(page.places()).target(&Focus::Row(row.clone()));
            described(None, row.name(), from)
        }
        (Carried::TabItem(item), UiPageDescription::Details(details)) => {
            let field = details.field(&FieldId::Item(item.clone()));
            described(None, field.map_or("", |field| &field.label), field.map(|field| field.target))
        }
        (Carried::EffectBlock { owner, number }, UiPageDescription::Details(details)) => {
            let (rows, setting) = effect_moves::head(owner.clone(), *number);
            let id = FieldId::Setting { rows, setting };
            let from = UiTargetTable::of(page.places()).target(&Focus::Field(id.clone()));
            let effect = details.field(&id).map_or("", |field| field.value_text.as_str());
            described(None, effect, from)
        }
        _ => described(None, "", None),
    }
}
