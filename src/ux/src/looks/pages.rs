// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages the window draws from the open set itself, by their addresses.

use llamatron_core::editing::described::HasLayout as _;
use llamatron_model::objects::scene::{chains_tab, Scene};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;
use llamatron_session::document::addresses::{SceneRef, SetRef, SongRef};
use llamatron_session::document::Document;
use llamatron_strings::text::window::{
    MSG_WINDOW_FILE_SETTINGS_CAPTION, MSG_WINDOW_SCENE_CAPTION, MSG_WINDOW_SONG_CAPTION,
};
use llamatron_strings::{fill, named};

use crate::description::details::{UiDetailsDescription, UiPageColor, UiPageStripe};
use crate::looks::bespoke::describe_bespoke;
use crate::looks::clip_page::describe_clip_page;
use crate::looks::details::{describe_layout_page, UiLayoutPage};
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
    match &visit.address {
        UiPageAddress::Song { name } if name == document.current_song_name() => {
            let caption = named(MSG_WINDOW_SONG_CAPTION, &[(fill::NAME, name.as_str().into())]);
            let page = UiLayoutPage {
                address: &SongRef,
                stripe: UiPageStripe { color: UiPageColor::Songs, caption },
                tabs: Song::placed(),
                chosen: 0,
                name: Some(name.clone()),
            };
            Some(describe_layout_page(&chosen(page, tab), document))
        }
        UiPageAddress::Scene { scene } => {
            let index = (0..song.scenes().len()).find(|index| song.scene_name(*index) == *scene)?;
            let caption = named(MSG_WINDOW_SCENE_CAPTION, &[(fill::NAME, scene.as_str().into())]);
            let mut tabs = Scene::placed();
            tabs.push(chains_tab());
            let page = UiLayoutPage {
                address: &SceneRef { index },
                stripe: UiPageStripe { color: UiPageColor::Arrange, caption },
                tabs,
                chosen: 0,
                name: Some(scene.clone()),
            };
            Some(describe_layout_page(&chosen(page, tab), document))
        }
        UiPageAddress::Item { .. } => describe_bespoke(document, visit),
        UiPageAddress::Track { track } => describe_track_page(document, track, tab),
        UiPageAddress::Clip { track, scene } => describe_clip_page(document, scene, track, tab),
        UiPageAddress::SetFile => {
            let caption = MSG_WINDOW_FILE_SETTINGS_CAPTION.to_string();
            let page = UiLayoutPage {
                address: &SetRef,
                stripe: UiPageStripe { color: UiPageColor::SetFile, caption },
                tabs: Setlist::layout().tab_placements(),
                chosen: 0,
                name: None,
            };
            Some(describe_layout_page(&chosen(page, tab), document))
        }
        _ => None,
    }
}

/// The page on the tab of a title, else on its first.
fn chosen<'a, T>(page: UiLayoutPage<'a, T>, title: Option<&str>) -> UiLayoutPage<'a, T> {
    let place = page.tabs.iter().position(|tab| Some(tab.label) == title);
    UiLayoutPage { chosen: place.unwrap_or(0), ..page }
}
