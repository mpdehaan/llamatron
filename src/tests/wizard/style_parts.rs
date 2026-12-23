// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Everything a style writes is heard: each part of each style's declaration, said otherwise, changes a song.

use std::collections::BTreeSet;

use llamatron_model::objects::setlist::Setlist;
use llamatron_song_writing::genres::SUBGENRES;
use llamatron_song_writing::make_song;
use llamatron_song_writing::subgenre::Subgenre;
use llamatron_song_writing::testing::{
    asked_songs, asked_with_every_section, style_parts, AskedSong, StylePart,
};
use llamatron_synthesis::dsp::threads::map_on_threads;

use super::known_faults::{assert_faults_are_known, StyleCheck};

const SONG: &str = "made to compare";

/// The set a style's song is written into.
fn made(style: &'static Subgenre, song: &AskedSong) -> Setlist {
    let empty = Setlist::empty().expect("an empty set");
    let choices = song.choices(style).expect("a type of song the style lists");
    make_song(&empty, &choices, SONG).expect("the made song")
}

/// Whether something else said in a part changes some song of the style. Each song in turn is asked with the next other
/// thing the part could say, so that every one is tried on many songs and a part takes one walk of the songs at most.
fn is_heard(part: &StylePart, songs: &[(AskedSong, Setlist)]) -> bool {
    let others: Vec<&'static Subgenre> = part.others().collect();
    let mut asked = songs.iter().zip(others.iter().cycle());
    asked.any(|((asked, song), other)| made(other, asked) != *song)
}

/// The parts of a style that change no song, one inside another that changes none left out.
fn unheard_parts(style: &'static Subgenre) -> Vec<String> {
    let asked = asked_songs(style).into_iter().chain(asked_with_every_section());
    let songs: Vec<(AskedSong, Setlist)> = asked.map(|song| (song, made(style, &song))).collect();
    let mut unheard: Vec<StylePart> = Vec::new();
    for part in style_parts(style) {
        let is_inside_one = unheard.iter().any(|outer| part.is_inside(outer));
        if !is_inside_one && !is_heard(&part, &songs) {
            unheard.push(part);
        }
    }
    unheard.iter().map(StylePart::name).collect()
}

#[test]
fn every_part_of_every_style_changes_a_song() {
    let unheard = map_on_threads(&SUBGENRES, |style| (style.name, unheard_parts(style)));
    let named = unheard
        .into_iter()
        .flat_map(|(style, parts)| parts.into_iter().map(move |part| (style.to_string(), part)));
    let found: BTreeSet<(String, String)> = named.collect();
    assert_faults_are_known(StyleCheck::PartHeard, &found);
}
