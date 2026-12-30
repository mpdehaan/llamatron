// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pictures printed under the glass (UX-96): each page's with its kind in words, and the current song's on the set's
//! page alone, where its tabs are.

use llamatron_model::pages::artwork::Artwork;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_strings::labels::{
    PageName, MSG_SET_DEFAULTS_TAB, MSG_SET_INFO_TAB, MSG_SONG_INFO_TAB, MSG_SONG_SETTINGS_TAB,
};

use crate::description::page::UiPageDescription;
use crate::testing::live_pages::{every_tab, is_on_glass, window_on_each_kind_of_page};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::tests::typed_texts::open_song_tab;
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

/// Each kind of page an object of the tests' set opens on the glass, but the set's own, shows a picture under its glass
/// with the page's kind in words on every tab, as the Track page shows its slippery-road sign with "Track" on each of
/// its tabs.
#[test]
fn each_kind_of_page_shows_its_picture_and_its_kind_in_words_on_every_tab() {
    let pages = window_on_each_kind_of_page().into_iter().filter(|(_, window)| {
        let address = window.page_address();
        is_on_glass(address) && !matches!(address, PageAddress::Arrange | PageAddress::SetFile)
    });
    for (name, mut window) in pages {
        for tab in every_tab(&mut window) {
            let shown = shown_artwork(&window);
            let label = shown.map(|(_, label)| label).unwrap_or_default();
            assert!(!label.is_empty(), "{name} on {tab:?} shows no picture and words");
        }
    }
}

/// The set's page shows the current song's picture, a staff of sixteenth notes with "Song", on the song's two tabs, the
/// first of which the eighth notes on Arrange open, and none on the set's own.
#[test]
fn the_sets_page_shows_the_songs_picture_on_the_songs_tabs_alone() {
    let mut reader = UiDescriptionReader::new();
    open_song_tab(&mut reader);
    let song = Some((Artwork::Staff, PageName::SONG.to_string()));
    for (tab, picture) in [
        (MSG_SONG_INFO_TAB, song.clone()),
        (MSG_SONG_SETTINGS_TAB, song),
        (MSG_SET_INFO_TAB, None),
        (MSG_SET_DEFAULTS_TAB, None),
    ] {
        assert!(reader.click(tab, UiClickCount::Single), "the set's page has {tab}");
        assert_eq!(shown_artwork(reader.window()), picture, "{tab}");
    }
}
