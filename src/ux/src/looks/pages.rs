// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages the window draws from the open set itself, by their addresses: a song's. Every other page is still drawn
//! from its capture until its look is live.

use llamatron_model::objects::song::Song;
use llamatron_session::document::addresses::SongRef;
use llamatron_session::document::Document;
use llamatron_strings::text::window::MSG_WINDOW_SONG_CAPTION;
use llamatron_strings::{fill, named};

use crate::description::details::{UiDetailsDescription, UiPageColor, UiPageStripe, UiTabId};
use crate::looks::details::{describe_layout_page, UiLayoutPage};
use crate::window::page_address::UiPageAddress;

/// The page at an address as the open set shows it, on its first tab; None for a page still drawn from its capture.
pub fn describe_live_page(
    document: &Document,
    address: &UiPageAddress,
) -> Option<UiDetailsDescription> {
    match address {
        UiPageAddress::Song { name } if name == document.current_song_name() => {
            Some(song_page(document))
        }
        _ => None,
    }
}

/// The current song's page: its name, then its settings as its layout places them.
fn song_page(document: &Document) -> UiDetailsDescription {
    let name = document.current_song_name().to_string();
    let caption = named(MSG_WINDOW_SONG_CAPTION, &[(fill::NAME, name.as_str().into())]);
    let page = UiLayoutPage {
        address: &SongRef,
        stripe: UiPageStripe { color: UiPageColor::Songs, caption },
        tabs: Song::placed().into_iter().map(|tab| (UiTabId::Song, tab)).collect(),
        chosen: 0,
        name: Some(name),
    };
    describe_layout_page(&page, document)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::captured_pages::constants::CAPTURE_SET;
    use crate::captured_pages::page_capture::UiPageFile;
    use crate::description::details::UiFieldDescription;

    /// A field as a person reads it: its label, its value, and where the value comes from.
    fn read(field: &UiFieldDescription) -> (String, String, Option<String>) {
        (field.label.clone(), field.value_text.clone(), field.source_text.clone())
    }

    /// The song's page drawn from the set shows every field the text UI's song page shows, in its order, each with the
    /// same value and source.
    #[test]
    fn the_live_song_page_shows_what_the_text_ui_shows() {
        let document = Document::open(Path::new(CAPTURE_SET)).expect("the captures' set opens");
        let address = UiPageAddress::Song { name: document.current_song_name().to_string() };
        let live = describe_live_page(&document, &address).expect("the song's page is live");
        let captured =
            UiPageFile::of(&address).and_then(|file| file.tabs.first()).expect("its capture");
        let live_fields: Vec<_> = live.fields().map(read).collect();
        let captured_fields: Vec<_> = captured.fields().map(read).collect();
        assert_eq!(live_fields, captured_fields);
        assert_eq!(live.stripe, captured.stripe);
        let titles = |page: &UiDetailsDescription| {
            page.tabs.iter().map(|tab| tab.title.clone()).collect::<Vec<_>>()
        };
        assert_eq!(titles(&live), titles(captured));
    }
}
