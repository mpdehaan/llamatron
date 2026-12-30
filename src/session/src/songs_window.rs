// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window of the set's songs, for every front end: the place its cursor is on, and what a key or a click there does:
//! turns to a song, asks whether to delete one, or adds one.

use llamatron_document::history::Renames;
use llamatron_document::Document;
use llamatron_model::addresses::listed_item::{ListedItem, DELETE};
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::commands::outcome::{FocusAfter, Outcome};
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::setlist::new_song::NEW_SONG;
use llamatron_model::objects::setlist::song_choice::TURN_TO_SONG;
use llamatron_model::pages::lists::songs_by_name;

use crate::input::key::Key;
use crate::open_dialog::OpenDialog;
use crate::prompts::Reply;
use crate::set_session::SetSession;

/// A place of the window its cursor can be on: a song, by its name, or the button under the songs that adds one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SongsPlace {
    Song(String),
    AddSong,
}

/// What a key or a click on the window asks of the session: a song turned to, a song deleted, or a song added.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SongsPress {
    TurnTo(String),
    Delete(String),
    Add,
}

/// The window of the set's songs, with the place its cursor was put on.
#[derive(Clone, Debug, PartialEq)]
pub struct SongsWindow {
    place: SongsPlace,
}

/// Every place of the window, from its top: the songs by name, then the button that adds one.
fn places(document: &Document) -> Vec<SongsPlace> {
    let songs = songs_by_name(document.setlist()).into_iter().map(SongsPlace::Song);
    songs.chain([SongsPlace::AddSong]).collect()
}

impl SongsWindow {
    /// The window as it opens, its cursor on the current song.
    pub(crate) fn new(document: &Document) -> SongsWindow {
        SongsWindow { place: SongsPlace::Song(document.current_song_name().to_string()) }
    }

    /// The place the cursor is on: the current song where the set no longer has the song it was put on.
    pub fn place(&self, document: &Document) -> SongsPlace {
        if places(document).contains(&self.place) {
            return self.place.clone();
        }
        SongsWindow::new(document).place
    }

    /// The song the cursor is on; none on the button.
    pub fn song(&self, document: &Document) -> Option<String> {
        match self.place(document) {
            SongsPlace::Song(name) => Some(name),
            SongsPlace::AddSong => None,
        }
    }

    /// Put the cursor on a song.
    pub(crate) fn put_on_song(&mut self, name: String) {
        self.place = SongsPlace::Song(name);
    }

    /// The cursor stays on its song where a change of the set renamed it.
    pub(crate) fn follow_renames(&mut self, renames: &Renames) {
        if let SongsPlace::Song(name) = &mut self.place {
            renames.follow(name, SetSectionWords::SONGS);
        }
    }

    /// A key: Up and Down move the cursor over the songs and the button under them, stopping at either end, and ENTER
    /// turns to the song it is on, or adds one on the button.
    pub(crate) fn press(&mut self, key: Key, document: &Document) -> Option<SongsPress> {
        let places = places(document);
        let place = self.place(document);
        let at = places.iter().position(|each| *each == place).unwrap_or_default();
        let moved = match (key, place) {
            (Key::Up, _) => at.saturating_sub(1),
            (Key::Down, _) => at + 1,
            (Key::Enter, SongsPlace::Song(name)) => return Some(SongsPress::TurnTo(name)),
            (Key::Enter, SongsPlace::AddSong) => return Some(SongsPress::Add),
            _ => return None,
        };
        if let Some(reached) = places.into_iter().nth(moved) {
            self.place = reached;
        }
        None
    }
}

impl SetSession {
    /// Open the window of the set's songs.
    pub fn open_songs_window(&mut self) {
        let window = SongsWindow::new(&self.document);
        self.open_dialog(OpenDialog::Songs(window));
    }

    /// The window of the set's songs, where it is open and nothing is asked over it.
    pub fn songs_window(&self) -> Option<&SongsWindow> {
        match &self.dialog {
            Some(OpenDialog::Songs(window)) => Some(window),
            _ => None,
        }
    }

    /// The song of a row of the window of the songs, by its place in the list, clicked: turned to.
    pub(crate) fn click_song(&mut self, row: usize) -> Option<Reply> {
        let name = songs_by_name(self.document.setlist()).into_iter().nth(row)?;
        self.follow_songs_press(SongsPress::TurnTo(name))
    }

    /// The button at the end of a song's row clicked: whether to delete the song asked, the cursor on it.
    pub(crate) fn click_delete_song(&mut self, row: usize) -> Option<Reply> {
        let name = songs_by_name(self.document.setlist()).into_iter().nth(row)?;
        if let Some(OpenDialog::Songs(window)) = self.dialog.as_mut() {
            window.put_on_song(name.clone());
        }
        self.follow_songs_press(SongsPress::Delete(name))
    }

    /// What a key or a click on the window of the songs asks: the window closed on the song turned to, with nothing else
    /// to do where it is the current one; or a song deleted or added by the operation that asks first.
    pub(crate) fn follow_songs_press(&mut self, press: SongsPress) -> Option<Reply> {
        let (operation, target) = match press {
            SongsPress::TurnTo(name) => {
                self.close_dialog();
                if name == self.document.current_song_name() {
                    return None;
                }
                (&TURN_TO_SONG, self.listed_target(ListedItem::song(&name)))
            }
            SongsPress::Delete(name) => (&DELETE, self.listed_target(ListedItem::song(&name))),
            SongsPress::Add => (&NEW_SONG, Target::Song),
        };
        let outcome = self.run(operation, Request::new(target))?;
        Some(Reply::Applied(Box::new(outcome)))
    }

    /// The window of the songs after an operation run from it: closed where the operation shows another song, and its
    /// cursor on the song of the row where the operation puts the cursor of a list, which is then done.
    pub(crate) fn follow_in_songs_window(&mut self, outcome: &mut Outcome) {
        let Some(OpenDialog::Songs(window)) = self.dialog.as_mut() else { return };
        match outcome.focus_after.take() {
            Some(FocusAfter::SidebarRow(name)) => window.put_on_song(name),
            Some(FocusAfter::Arrange) => {
                self.dialog = None;
                outcome.focus_after = Some(FocusAfter::Arrange);
            }
            other => outcome.focus_after = other,
        }
    }

    /// An item a list shows, or a track or a scene, as an operation acts on it, with whether the song is playing.
    pub fn listed_target(&self, item: ListedItem) -> Target {
        Target::Listed { item, is_playing: self.playback.transport().is_playing() }
    }
}
