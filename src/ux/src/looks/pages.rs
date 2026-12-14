// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages the window draws from the open set itself, by their addresses: a song's and a scene's. Every other page is
//! still drawn from its capture until its look is live.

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

/// The page a visit shows as the open set shows it, on the tab of its title, else its first; None for a page still
/// drawn from its capture.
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

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::captured_pages::constants::CAPTURE_SET;
    use crate::captured_pages::page_capture::UiPageFile;
    use crate::description::details::UiFieldDescription;
    use crate::testing::live_gaps::{is_field_not_live, is_side_not_live};

    /// A field as a person reads it: its label, its value, and where the value comes from.
    fn read(field: &UiFieldDescription) -> (String, String, Option<String>) {
        (field.label.clone(), field.value_text.clone(), field.source_text.clone())
    }

    /// The fields of a tab as a person reads them, those listed as not live yet left out.
    fn readable<'a>(
        fields: impl Iterator<Item = &'a UiFieldDescription>,
        tab: Option<&str>,
    ) -> Vec<(String, String, Option<String>)> {
        let fields = fields.filter(|field| !is_field_not_live(tab, &field.label));
        fields.map(read).collect()
    }

    /// Every page drawn from the set, on each of its tabs, shows what the text UI's page shows there: every field in its
    /// order with the same value and source, the same stripe, the same tabs and each tab's switch on, off or none, and its list's rows.
    #[test]
    fn every_live_page_shows_on_each_tab_what_the_text_ui_shows() {
        let document = Document::open(Path::new(CAPTURE_SET)).expect("the captures' set opens");
        let titles = |page: &UiDetailsDescription| {
            page.tabs.iter().map(|tab| tab.title.clone()).collect::<Vec<_>>()
        };
        let switches = |page: &UiDetailsDescription| {
            page.tabs.iter().map(|tab| (tab.title.clone(), tab.is_on)).collect::<Vec<_>>()
        };
        let tabs = UiPageFile::all()
            .iter()
            .flat_map(|file| file.tabs.iter().map(|tab| (&file.address, tab)));
        let mut walked = 0;
        for (address, captured) in tabs {
            let tab = captured.chosen_tab().map(|tab| tab.title.as_str());
            // A page the text UI draws, rather than shows as fields, is held to its capture by the bespoke pages' walk.
            let is_drawn = captured.grid.is_some() || !captured.sections.is_empty();
            if is_side_not_live(captured) || is_drawn {
                continue;
            }
            let visit =
                UiPageVisit { tab: tab.map(str::to_string), ..UiPageVisit::of(address.clone()) };
            let Some(live) = describe_live_page(&document, &visit) else {
                continue;
            };
            let live_fields = readable(live.fields(), tab);
            let captured_fields = readable(captured.fields(), tab);
            assert_eq!(live_fields, captured_fields, "{address:?} on {tab:?}");
            assert_eq!(live.stripe, captured.stripe, "{address:?}");
            assert_eq!(titles(&live), titles(captured), "{address:?}");
            assert_eq!(switches(&live), switches(captured), "{address:?}: the tabs' switches");
            // The row that adds is in the window's own words, + Add, where the text UI's says + (New).
            let rows = |page: &UiDetailsDescription| {
                let listed = page.list.iter().flat_map(|list| &list.rows);
                let listed = listed.filter(|row| !row.is_new_item);
                listed.map(|row| row.name().to_string()).collect::<Vec<_>>()
            };
            assert_eq!(rows(&live), rows(captured), "{address:?} on {tab:?}: its list's rows");
            walked += 1;
        }
        assert!(walked > 1, "the walk met no live page");
    }
}
