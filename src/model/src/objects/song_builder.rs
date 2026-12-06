// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A whole song added to a set through the model's own edits and objects, as the tracker's pages add each part of one:
//! the song, its scales, tracks, scenes, patterns, generators and clips, in turn, checked as the set reads each step.

use llamatron_names::file_format::{ClipSlotSetting, SceneSetting, Section};

use crate::file::data::Data;
use crate::objects::edits::{self, ClipSpot, NewTrack};
use crate::objects::instrument::Instrument;
use crate::objects::named::{Chain, GeneratorSettings, NamedScale};
use crate::objects::pattern::Pattern;
use crate::objects::setlist::{Item, Setlist};

/// A clip to put in a scene: the pattern it plays, how many times, and the chains it plays through, in order.
pub struct NewClip<'c> {
    pub pattern: &'c str,
    pub repeat: i64,
    pub chains: &'c [&'c str],
}

impl NewClip<'_> {
    /// The clip as the set holds it.
    fn to_data(&self) -> Data {
        let mut clip = edits::new_clip(self.pattern);
        clip.set(ClipSlotSetting::REPEAT, Data::whole(self.repeat));
        if !self.chains.is_empty() {
            let chains = self.chains.iter().map(|name| Data::text(name)).collect();
            clip.set(ClipSlotSetting::CHAINS, Data::List(chains));
        }
        clip
    }
}

/// A set with a song being added to it, and the song's name.
pub struct SongBuilder {
    set: Setlist,
    song: String,
}

impl SongBuilder {
    /// A set with a new song of no tracks and no scenes added to it, at a tempo.
    pub fn start(setlist: &Setlist, song: &str, tempo: i64) -> Result<SongBuilder, String> {
        let set = read(&edits::added_song(&setlist.to_data(), song, tempo))?;
        Ok(SongBuilder {
            set,
            song: song.to_string(),
        })
    }

    /// Add a scale to the set.
    pub fn add_scale(&mut self, name: &str, scale: NamedScale) {
        self.set.add_item(Section::SCALES, name, Item::Scale(scale));
    }

    /// Add a pattern to the set.
    pub fn add_pattern(&mut self, name: &str, pattern: Pattern) {
        self.set
            .add_item(Section::PATTERNS, name, Item::Pattern(pattern));
    }

    /// Add a generator of one kind's section to the set.
    pub fn add_generator(&mut self, section: &str, name: &str, settings: GeneratorSettings) {
        self.set.add_item(section, name, Item::Generator(settings));
    }

    /// Add a chain of generators to the set.
    pub fn add_chain(&mut self, name: &str, chain: Chain) {
        self.set.add_item(Section::CHAINS, name, Item::Chain(chain));
    }

    /// Add a track at the end of the song's tracks, playing an instrument.
    pub fn add_track(
        &mut self,
        track: &NewTrack<'_>,
        instrument: &Instrument,
    ) -> Result<(), String> {
        let data = edits::added_track(
            &self.set.to_data(),
            &self.song,
            track,
            Some(&instrument.to_data()),
        );
        self.set = read(&data)?;
        Ok(())
    }

    /// Add a scene at the end of the song's scenes, marked as a kind of section where one is given; its place.
    pub fn add_scene(&mut self, name: &str, section: Option<&str>) -> Result<usize, String> {
        let index = self.scene_count();
        let data = edits::added_scene(&self.set.to_data(), &self.song, index, name);
        self.set = read(&data)?;
        if let Some(song) = self.set.song_mut(&self.song) {
            song.set_scene_written(index, SceneSetting::SECTION, section.map(Data::text));
        }
        Ok(index)
    }

    /// Put a clip on a track in a scene.
    pub fn put_clip(
        &mut self,
        index: usize,
        track: &str,
        clip: &NewClip<'_>,
    ) -> Result<(), String> {
        let spot = ClipSpot {
            song: &self.song,
            index,
            track,
        };
        let data = edits::put_clip(&self.set.to_data(), &spot, &clip.to_data());
        self.set = read(&data)?;
        Ok(())
    }

    /// Set one of the song's own settings.
    pub fn set_song_value(&mut self, name: &str, value: Option<Data>) {
        if let Some(song) = self.set.song_mut(&self.song) {
            song.set_written(name, value);
        }
    }

    /// Set the song's genre and subgenre.
    pub fn set_style(&mut self, genre: &str, subgenre: &str) {
        if let Some(song) = self.set.song_mut(&self.song) {
            song.set_style(Some(&Data::text(genre)), Some(&Data::text(subgenre)));
        }
    }

    /// The set with the song in it, read again whole so that every setting that names another is checked.
    pub fn finish(self) -> Result<Setlist, String> {
        read(&self.set.to_data())
    }

    fn scene_count(&self) -> usize {
        self.set
            .song(&self.song)
            .map_or(0, |song| song.scenes().len())
    }
}

/// A set read from its data, or why it refuses.
fn read(data: &Data) -> Result<Setlist, String> {
    Setlist::from_data(data).map_err(|problem| problem.message)
}
