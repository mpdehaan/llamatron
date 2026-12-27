// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pictures printed under the glass (UX-96): each page's with its kind in words, and the current song's on the set's
//! page alone, where its tabs are.

use llamatron_model::pages::artwork::Artwork;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_strings::labels::{PageName, MSG_SONG_TAB};

use crate::description::page::UiPageDescription;
use crate::testing::live_pages::{every_tab, window_on_each_kind_of_page};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::UiWindow;

/// The picture and words the page shown prints under its glass; none on a page that is not a details page, or prints
/// nothing.
fn shown_artwork(window: &UiWindow) -> Option<(Artwork, String)> {
    match &*window.describe_page() {
        UiPageDescription::Details(page) => {
            page.artwork.as_ref().map(|artwork| (artwork.picture, artwork.label.to_string()))
        }
        _ => None,
    }
}

/// Each kind of page an object of the tests' set opens, but the set's own, shows a picture under its glass with the
/// page's kind in words on every tab, as the Track page shows its slippery-road sign with "Track" on each of its tabs.
#[test]
fn each_kind_of_page_shows_its_picture_and_its_kind_in_words_on_every_tab() {
    let pages = window_on_each_kind_of_page().into_iter().filter(|(_, window)| {
        !matches!(window.page_address(), PageAddress::Arrange | PageAddress::SetFile)
    });
    for (name, mut window) in pages {
        for tab in every_tab(&mut window) {
            let shown = shown_artwork(&window);
            let label = shown.map(|(_, label)| label).unwrap_or_default();
            assert!(!label.is_empty(), "{name} on {tab:?} shows no picture and words");
        }
    }
}

/// The set's page shows the current song's picture, a staff of sixteenth notes with "Song", on the Song tab the gear opens, and
/// none on its Global tab, which is the set's own.
#[test]
fn the_sets_page_shows_the_songs_picture_on_the_song_tab_alone() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_place(&Focus::Corner, UiClickCount::Single), "Arrange shows its gear");
    assert_eq!(reader.chosen_tab(), Some(MSG_SONG_TAB));
    let song = (Artwork::Staff, PageName::SONG.to_string());
    assert_eq!(shown_artwork(reader.window()), Some(song));
    let global =
        reader.details().and_then(|page| page.tabs.labels.first()).map(|tab| tab.title.clone());
    assert!(reader.click(&global.expect("the set's page has tabs"), UiClickCount::Single));
    assert_eq!(shown_artwork(reader.window()), None, "the Global tab is the set's own");
}
