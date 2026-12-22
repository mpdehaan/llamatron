// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A new song added to the set, and the operation that asks its name and turns to it.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_strings::text::fill;
use llamatron_strings::text::messages::MSG_NEW_SONG_PROMPT;
use llamatron_strings::text::window::ActionTitle;
use llamatron_strings::{named, names};

use crate::addresses::scope::{EditScope, ReadScope};
use crate::commands::dialog::{Answer, Check, Dialog};
use crate::commands::operation::{Change, Operation, Request, Target};
use crate::commands::outcome::{FocusAfter, Outcome};
use crate::file::constants::file_format::SetSectionWords;
use crate::objects::instrument::Instrument;
use crate::objects::naming::check_name;
use crate::objects::setlist::new_set::{first_name, FIRST_NUMBER};
use crate::objects::setlist::{Item, Setlist};
use crate::objects::song::{self, NewTrack, Song};
use crate::objects::track_type::TrackType;

impl Setlist {
    /// Adds a new song at the default tempo, in the set's first scale where it has one, with a main track and a first
    /// scene; refused where a song has the name.
    pub fn add_starting_song(&mut self, name: &str) -> Result<(), Refused> {
        let scale = self.names_of(SetSectionWords::SCALES).first().cloned();
        let scene = named(names::MSG_NEW_SCENE_NAME, &[(fill::NUMBER, FIRST_NUMBER.into())]);
        let mut song = Song::blank(&scene);
        song.set(&song::SCALE, scale)?;
        let main = first_name(names::MSG_JOINED_NUMBERED_NAME, names::MSG_NEW_MAIN_TRACK_WORD);
        let track = NewTrack { name: &main, place: None, kind: TrackType::Normal };
        song.add_track(&track, Instrument::starting(TrackType::Normal));
        Ok(self.add_item(SetSectionWords::SONGS, name, Item::Song(Box::new(song)))?)
    }
}

/// New song: its name asked, a name new to the set first; Arrange then shown on it.
pub static NEW_SONG: Operation =
    Operation::asks_once(ActionTitle::ADD, new_song_box, Change::Edit(add_song)).closing_pages();

/// The new song's name asked, a name new to the set's songs first.
fn new_song_box(scope: ReadScope<'_>, _: &Target) -> Result<Option<Dialog>, Refused> {
    let first_text = scope.setlist().new_name(SetSectionWords::SONGS, names::MSG_NEW_SONG_WORD);
    Ok(Some(Dialog::text_input(MSG_NEW_SONG_PROMPT.to_string(), first_text, Check::Name)))
}

/// A song of the name typed added and turned to; refused where the name is empty, too long or a song's already.
fn add_song(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Some(Answer::Text(typed)) = request.answers.first() else {
        return Ok(Outcome::default());
    };
    let name = typed.trim();
    check_name(name, &scope.setlist.names_taken(SetSectionWords::SONGS))?;
    scope.setlist.add_starting_song(name)?;
    scope.song = name.to_string();
    Ok(Outcome::at(FocusAfter::Arrange))
}
