// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pictures printed under the glass (UX-96): each sidebar mode's own, each page's with its kind in words, the
//! current song's on the set's page alone where its tabs stand, and the llama in place of Arrange's name in the path.

use std::collections::HashSet;

use llamatron_core::editing::icon::Icon;
use llamatron_model::pages::artwork::Artwork;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_strings::labels::{PageName, MSG_SONG_TAB};
use llamatron_strings::text::window::MSG_WINDOW_ARRANGE_CAPTION;

use crate::description::page::UiPageDescription;
use crate::testing::live_pages::{every_page_window, every_tab};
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

/// Every page an object of the tests' set opens, but the set's own, shows a picture under its glass with the page's
/// kind in words on every tab, as the Track page shows its slippery-road sign with "Track" on each of its tabs.
#[test]
fn every_objects_page_shows_its_picture_and_its_kind_in_words_on_every_tab() {
    let pages = every_page_window().into_iter().filter(|(_, window)| {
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

/// A groove's page, whose body is its cells' editor, shows the record player with "Groove".
#[test]
fn a_grooves_page_shows_the_record_player() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_mode(SidebarMode::Grooves.title()));
    let first = reader.sidebar_rows().first().cloned().expect("the set has grooves");
    assert!(reader.click(&first, UiClickCount::Double), "the groove's row opens its page");
    let groove = (Artwork::RecordPlayer, PageName::GROOVE.to_string());
    assert_eq!(shown_artwork(reader.window()), Some(groove));
}

/// Each sidebar mode shows its own picture while it is shown, no two the same, as Grooves shows a record.
#[test]
fn each_sidebar_mode_shows_its_own_picture() {
    let mut reader = UiDescriptionReader::new();
    let mut seen = HashSet::new();
    for mode in SidebarMode::ALL {
        assert!(reader.click_mode(mode.title()), "{mode:?} has its key");
        let modes = reader.sidebar().map(|sidebar| sidebar.modes.clone()).unwrap_or_default();
        let chosen = modes.iter().find(|shown| shown.is_chosen).map(|shown| shown.artwork);
        let artwork = chosen.unwrap_or_else(|| panic!("{mode:?} is shown"));
        assert!(seen.insert(artwork), "{mode:?} shows another mode's picture");
    }
}

/// The path shows the llama in place of Arrange's name, which it says under the pointer.
#[test]
fn the_path_shows_the_llama_in_place_of_arranges_name() {
    let reader = UiDescriptionReader::new();
    let first = reader.path_parts().into_iter().next().expect("the path shows Arrange");
    assert_eq!(first.icon, Some(Icon::Llama));
    assert_eq!(first.name, MSG_WINDOW_ARRANGE_CAPTION);
}
