// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Description of the set and of a song in the set's file: every line, blank ones and ones that read as numbers or
//! words of the file among them, reads back as it was typed.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::addresses::addressed::SettingRows as _;
use llamatron_model::addresses::scope::EditScope;
use llamatron_model::addresses::{SetRef, SongRef};
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::file::layout::as_file_layout;
use llamatron_model::file::writing::dump_file_layout;
use llamatron_model::objects::global::GlobalSettings;
use llamatron_model::objects::setlist::{Setlist, DESCRIPTION};

const SONG: &str = "a song";
/// Lines that would read back as other values unquoted, a line starting with a space, and a blank line between.
const TYPED: &str = "A set for the walk.\n\n3\n true\ngo, now: \"go\"";
/// One line, as most descriptions are.
const ONE_LINE: &str = "a twelve-bar blues";

/// A set of one song, the set's Description and the song's typed as a person types them on their tabs.
fn described(set_text: &str, song_text: &str) -> Setlist {
    let mut set = Setlist::empty().expect("an empty set");
    set.add_starting_song(SONG).expect("a song");
    let mut global = GlobalSettings::new();
    let mut scope = EditScope { setlist: &mut set, global: &mut global, song: SONG.to_string() };
    SetRef.edit(&mut scope, DESCRIPTION.id(), FieldEdit::Type(set_text)).expect("the set's");
    SongRef.edit(&mut scope, DESCRIPTION.id(), FieldEdit::Type(song_text)).expect("the song's");
    set
}

/// The set as its saved file reads back.
fn saved_and_read(set: &Setlist) -> Setlist {
    let written = dump_file_layout(&as_file_layout(&set.to_data()));
    Setlist::read_text(&written).expect("a saved set reads")
}

/// The song's own Description.
fn song_description(set: &Setlist) -> Option<String> {
    set.song(SONG).and_then(|song| song.own(&DESCRIPTION))
}

#[test]
fn the_sets_and_a_songs_description_of_several_lines_read_back_line_for_line() {
    let read = saved_and_read(&described(TYPED, TYPED));
    assert_eq!(read.own(&DESCRIPTION).as_deref(), Some(TYPED), "the set's");
    assert_eq!(song_description(&read).as_deref(), Some(TYPED), "the song's");
}

#[test]
fn the_sets_and_a_songs_description_of_one_line_read_back_as_typed() {
    let read = saved_and_read(&described(ONE_LINE, ONE_LINE));
    assert_eq!(read.own(&DESCRIPTION).as_deref(), Some(ONE_LINE), "the set's");
    assert_eq!(song_description(&read).as_deref(), Some(ONE_LINE), "the song's");
}
