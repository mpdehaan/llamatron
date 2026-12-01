// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Songs page: every song of the set, the current one
//! marked, each with its tempo, its scale and how many tracks and scenes it has; Space makes one current and ENTER opens its
//! settings.

use llamatron_model::file::data::Data;
use llamatron_names::{file_format, fill};
use llamatron_strings::{labels, marks};

use crate::dialogs::Answer;
use crate::dialogs::PromptDialog;
use crate::keybindings::{KeyClass, SongsPage as Keys};
use crate::pages::field_page::FieldPage;
use crate::pages::list_page::{on_a_thing, Listing, NamedWords, Row, RowOffer};
use crate::pages::set::song_page::SongPage;
use crate::settings::number_text;
use crate::ui::app::App;
use crate::ui::drawing::Align;
use crate::ui::page::Identity;
use crate::ui::themes::{self, Color};
use crate::widgets::panels::table::TableColumn;

const COLUMNS: [TableColumn<'static>; 6] = [
    TableColumn {
        heading: labels::Column::SELECT_SONG,
        width: None,
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: labels::Column::CURRENT,
        width: Some(7),
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: labels::Column::TEMPO,
        width: Some(7),
        align: Align::Right,
        picks: false,
    },
    TableColumn {
        heading: labels::Column::SCALE,
        width: Some(14),
        align: Align::Left,
        picks: false,
    },
    TableColumn {
        heading: labels::Column::TRACKS,
        width: Some(6),
        align: Align::Right,
        picks: false,
    },
    TableColumn {
        heading: labels::Column::SCENES,
        width: Some(6),
        align: Align::Right,
        picks: false,
    },
];

pub struct SongsPage;

impl Identity for SongsPage {
    fn name(&self) -> &'static str {
        "SongsPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }

    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![labels::Crumb::SONGS.to_string()]
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::SONGS)
    }
}

impl Listing for SongsPage {
    fn columns(&self) -> &[TableColumn<'static>] {
        &COLUMNS
    }

    fn rows(&self, app: &App) -> Vec<Row> {
        let setlist = app.document.get_setlist();
        let current = app.document.get_current_song_name();
        let mut rows = Vec::new();
        for name in setlist.song_names() {
            let Some(song) = setlist.get_song(name) else {
                continue;
            };
            let mark = if name == current {
                marks::MSG_CURRENT_SONG_MARK
            } else {
                ""
            };
            let scale = song
                .get_scale_name()
                .unwrap_or_else(|| marks::MSG_NONE_SHOWN.to_string());
            let cells = vec![
                name.to_string(),
                mark.to_string(),
                number_text(&song.get_tempo()),
                scale,
                song.track_names().len().to_string(),
                song.scenes().len().to_string(),
            ];
            rows.push((name.to_string(), cells));
        }
        rows
    }

    fn is_current(&self, app: &App, row: &str) -> bool {
        app.document.get_current_song_name() == row
    }

    fn named(&self) -> Option<NamedWords> {
        Some(NamedWords {
            section: file_format::Section::SONGS,
            rename_prompt: llamatron_strings::messages::MSG_RENAME_SONG_PROMPT,
            what: llamatron_strings::legends::MSG_SONG_WHAT,
        })
    }

    fn delete_refusal(&self, app: &App) -> Option<&'static str> {
        (app.document.names_of(file_format::Section::SONGS).len() <= 1)
            .then_some(llamatron_strings::errors::ERR_LAST_SONG_SHOWN)
    }

    fn offers(&self) -> &'static [RowOffer<Self>] {
        OFFERS
    }

    fn add_new(&mut self, app: &mut App) -> Option<String> {
        ask_new_song(app);
        None
    }
}

/// Ask for a new song's name, which cannot be empty or another's, and add the song, making it current.
fn ask_new_song(app: &mut App) {
    let taken = app.document.names_of(file_format::Section::SONGS);
    let mut prompt = PromptDialog::new(llamatron_strings::messages::MSG_NEW_SONG_PROMPT, "");
    prompt.max_length = Some(llamatron_model::schema::tables::limits::MAX_NAME_LENGTH as usize);
    let prompt = prompt.then(Box::new(move |app: &mut App, answer: &Answer| {
        add_new_song(app, answer, &taken);
    }));
    app.show_dialog(Box::new(prompt));
}

/// Add the song a new name was typed for, making it current, or refuse a name that is empty or another's.
fn add_new_song(app: &mut App, answer: &Answer, taken: &[String]) {
    let Answer::Typed(typed) = answer else {
        return;
    };
    let text = typed.trim();
    if text.is_empty() {
        app.refuse(llamatron_strings::errors::ERR_EMPTY_NAME);
        return;
    }
    if llamatron_model::objects::naming::is_taken(text, taken) {
        app.refuse(&llamatron_strings::named(
            llamatron_strings::errors::ERR_NAME_IN_USE,
            &[(fill::NAME, text.into())],
        ));
        return;
    }
    // The song's main and drum tracks each get an instrument of their own, as a track made on Arrange does.
    let melodic = false;
    let drum = true;
    let main_instrument = new_track_instrument(app, melodic);
    let drum_instrument = new_track_instrument(app, drum);
    if let Err(problem) = app
        .document
        .add_song(text, main_instrument, drum_instrument)
    {
        app.refuse(&problem);
    }
}

/// The instrument a new track gets, a drum track's or another's.
fn new_track_instrument(app: &App, drum: bool) -> Data {
    crate::track_instrument::for_new_track(&app.preferences, app.fluidsynth_installed, drum)
}

/// The Songs page's own keys: Space makes a song current, where it is not already (`UX.md`'s `G2`), and ENTER opens its
/// settings.
static OFFERS: &[RowOffer<SongsPage>] = &[
    RowOffer {
        binding: &Keys::CURRENT,
        on: SongsPage::on_another_song,
        act: SongsPage::make_current,
    },
    RowOffer {
        binding: &Keys::SETTINGS,
        on: on_a_thing,
        act: SongsPage::open_settings,
    },
];

impl SongsPage {
    /// Whether the cursor is on a song that is not the current one.
    fn on_another_song(&self, app: &App, row: Option<&str>) -> bool {
        row.is_some_and(|row| !self.is_current(app, row))
    }

    /// Space: the song under the cursor made current.
    fn make_current(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        app.document.select_song(row?);
        None
    }

    /// ENTER: the song under the cursor made current, and its settings opened.
    fn open_settings(&mut self, app: &mut App, row: Option<&str>) -> Option<String> {
        app.document.select_song(row?);
        app.show_page(Box::new(FieldPage::new(SongPage)));
        None
    }
}

#[cfg(test)]
mod tests {
    use llamatron_model::objects::setlist::Setlist;

    use super::*;
    use crate::pages::list_page::ListPage;
    use crate::testing::screen_reader::{move_cursor_to, Screen};
    use crate::ui::app::Tracker;
    use crate::ui::keys::first_key;

    /// A set of two songs, first and second, first current.
    const TWO_SONGS_SET: &str =
        include_str!("../../../../../src/tracker/tests/data/two_songs_set.yml");

    /// On the Songs page, the current song's row offers no Space; another song's does, and Space makes it current,
    /// after which its row offers none.
    #[test]
    fn space_is_offered_on_every_song_but_the_current_one() {
        let setlist = Setlist::read_text(TWO_SONGS_SET).expect("the scenario's set is valid");
        let mut tracker = Tracker::new(crate::document::Document::new(setlist, None));
        tracker.app.show_page(Box::new(ListPage::new(SongsPage)));
        tracker.settle();
        let (first, second) = ("first", "second");
        assert!(move_cursor_to(&mut tracker, &[first]));
        assert!(!Screen::of(&tracker).offers(&Keys::CURRENT));
        assert!(move_cursor_to(&mut tracker, &[second]));
        assert!(Screen::of(&tracker).offers(&Keys::CURRENT));
        tracker.press(first_key(&Keys::CURRENT));
        assert_eq!(tracker.app.document.get_current_song_name(), second);
        assert!(!Screen::of(&tracker).offers(&Keys::CURRENT));
    }
}
