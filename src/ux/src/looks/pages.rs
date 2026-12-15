// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages the window draws from the open set itself, by their addresses.

use llamatron_model::addresses::SceneRef;
use llamatron_model::objects::scene::{generators_tab, Scene};
use llamatron_session::document::Document;
use llamatron_strings::text::window::MSG_WINDOW_SCENE_CAPTION;
use llamatron_strings::{fill, named};

use crate::description::details::{UiDetailsDescription, UiPageColor, UiPageStripe};
use crate::looks::bespoke::describe_bespoke;
use crate::looks::clip_page::describe_clip_page;
use crate::looks::details::{describe_layout_page, UiHeadFields, UiLayoutPage};
use crate::looks::listed_generators::list_generators;
use crate::looks::set_page::describe_set_page;
use crate::looks::track_page::describe_track_page;
use crate::window::page_address::UiPageAddress;
use crate::window::page_trail::UiPageVisit;

/// The page a visit shows as the open set shows it, on the tab of its title, else its first; None on Arrange, the
/// stress table, and a page of something the set does not hold.
pub fn describe_live_page(
    document: &Document,
    visit: &UiPageVisit,
) -> Option<UiDetailsDescription> {
    let song = document.song();
    let tab = visit.tab.as_deref();
    let mut described = match visit.address {
        UiPageAddress::Scene { scene } => {
            let index = song.scene_index(scene)?;
            let name = song.scene_name(index);
            let caption = named(MSG_WINDOW_SCENE_CAPTION, &[(fill::NAME, name.as_str().into())]);
            let mut tabs = Scene::placed();
            tabs.push(generators_tab());
            let page = UiLayoutPage {
                address: &SceneRef { index },
                stripe: UiPageStripe { color: UiPageColor::Arrange, caption },
                tabs,
                chosen: 0,
                head: Some(UiHeadFields::name(&song.scene_own_name(index))),
            };
            Some(describe_layout_page(&chosen(page, tab), document))
        }
        UiPageAddress::Item { .. } => describe_bespoke(document, visit),
        UiPageAddress::Track { track } => describe_track_page(document, track, visit),
        UiPageAddress::Clip { track, scene } => describe_clip_page(document, scene, track, tab),
        UiPageAddress::SetFile => describe_set_page(document, tab),
        _ => None,
    }?;
    if let Some(holder) = visit.address.generator_owner(song) {
        list_generators(&mut described, document, &holder);
    }
    Some(described)
}

/// The page on the tab of a title, else on its first.
fn chosen<'a, T>(page: UiLayoutPage<'a, T>, title: Option<&str>) -> UiLayoutPage<'a, T> {
    let place = page.tabs.iter().position(|tab| Some(tab.label) == title);
    UiLayoutPage { chosen: place.unwrap_or(0), ..page }
}
