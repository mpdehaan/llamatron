// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A whole song added to a set through the model's own edits and objects, as the tracker's pages add each part of one:
//! the song, its scales, tracks, scenes, patterns, generators and clips, in turn, checked as the set reads each step.

use llamatron_names::file_format::{ClipSlotSetting, Section, GENERATOR_ENABLED};
use llamatron_names::fill;
use llamatron_strings::{errors, named};

use crate::file::data::Data;
use crate::objects::edits::{self, ClipSpot, NewTrack};
use crate::objects::instrument::Instrument;
use crate::objects::named::{Chain, GeneratorSettings, Groove, NamedScale};
use crate::objects::naming::{is_taken, unique_name};
use crate::objects::pattern::Pattern;
use crate::objects::scene::Scene;
use crate::objects::setlist::{Item, Setlist};
use crate::objects::track::Track;

/// A clip to put in a scene: the pattern it plays, how many times, and the chains it plays through, in order.
pub struct NewClip<'c> {
    pattern: &'c str,
    repeat: i64,
    chains: &'c [&'c str],
    /// The generators built into the clip, each its kind and its settings, switched on.
    built_ins: &'c [(&'c str, &'c GeneratorSettings)],
}

impl<'c> NewClip<'c> {
    /// A clip playing a pattern a number of times, through nothing but its track's generators.
    pub fn playing(pattern: &'c str, repeat: i64) -> NewClip<'c> {
        NewClip {
            pattern,
            repeat,
            chains: &[],
            built_ins: &[],
        }
    }

    /// The clip playing through chains of its own, in order.
    pub fn through(self, chains: &'c [&'c str]) -> NewClip<'c> {
        NewClip { chains, ..self }
    }

    /// The clip with generators built into it, switched on.
    pub fn with_built_ins(self, built_ins: &'c [(&'c str, &'c GeneratorSettings)]) -> NewClip<'c> {
        NewClip { built_ins, ..self }
    }
    /// The clip as the set holds it.
    fn to_data(&self) -> Data {
        let mut clip = edits::new_clip(self.pattern);
        clip.set(ClipSlotSetting::REPEAT, Data::whole(self.repeat));
        if !self.chains.is_empty() {
            let chains = self.chains.iter().map(|name| Data::text(name)).collect();
            clip.set(ClipSlotSetting::CHAINS, Data::List(chains));
        }
        if !self.built_ins.is_empty() {
            let mut built_ins = Data::map_of(Vec::new());
            for (kind, settings) in self.built_ins {
                built_ins.set(kind, switched_on(settings));
            }
            clip.set(ClipSlotSetting::BUILT_IN, built_ins);
        }
        clip
    }
}

/// A built-in generator's settings as a track or a clip holds them, switched on.
fn switched_on(settings: &GeneratorSettings) -> Data {
    let mut data = settings.to_data();
    data.set(GENERATOR_ENABLED, Data::Bool(true));
    data
}

/// A set with a song being added to it, and the song's name.
pub struct SongBuilder {
    set: Setlist,
    song: String,
}

impl SongBuilder {
    /// A set with a new song of no tracks and no scenes added to it, at a tempo; refused where a song has the name.
    pub fn start(setlist: &Setlist, song: &str, tempo: i64) -> Result<SongBuilder, String> {
        if is_taken(song, &setlist.song_names()) {
            return Err(named_twice(song));
        }
        let set = read(&edits::added_song(&setlist.to_data(), song, tempo))?;
        Ok(SongBuilder {
            set,
            song: song.to_string(),
        })
    }

    /// A song name free in a set: the name wanted where no song has it, else counted up from it.
    pub fn free_song_name(setlist: &Setlist, wanted: &str) -> String {
        unique_name(wanted, &setlist.song_names())
    }

    /// A name free in a section of the set: the name wanted where no item has it, else counted up from it.
    pub fn free_name(&self, section: &str, wanted: &str) -> String {
        unique_name(wanted, &self.names_in(section))
    }

    /// Add a scale to the set; refused where a scale has the name.
    pub fn add_scale(&mut self, name: &str, scale: NamedScale) -> Result<(), String> {
        self.add_item(Section::SCALES, name, Item::Scale(scale))
    }

    /// Add a pattern to the set; refused where a pattern has the name.
    pub fn add_pattern(&mut self, name: &str, pattern: Pattern) -> Result<(), String> {
        self.add_item(Section::PATTERNS, name, Item::Pattern(pattern))
    }

    /// Add a generator of one kind's section to the set; refused where one of its kind has the name.
    pub fn add_generator(
        &mut self,
        section: &str,
        name: &str,
        settings: GeneratorSettings,
    ) -> Result<(), String> {
        self.add_item(section, name, Item::Generator(settings))
    }

    /// Add a groove to the set; refused where a groove has the name.
    pub fn add_groove(&mut self, name: &str, groove: Groove) -> Result<(), String> {
        self.add_item(Section::GROOVES, name, Item::Groove(groove))
    }

    /// Add a chain of generators to the set; refused where a chain has the name.
    pub fn add_chain(&mut self, name: &str, chain: Chain) -> Result<(), String> {
        self.add_item(Section::CHAINS, name, Item::Chain(chain))
    }

    /// Add an item to a section, refused where an item of the section has the name.
    fn add_item(&mut self, section: &str, name: &str, item: Item) -> Result<(), String> {
        if is_taken(name, &self.names_in(section)) {
            return Err(named_twice(name));
        }
        self.set.add_item(section, name, item);
        Ok(())
    }

    /// The names of a section's items.
    fn names_in(&self, section: &str) -> Vec<&str> {
        self.set
            .items(section)
            .iter()
            .map(|(name, _)| name.as_str())
            .collect()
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
            if let Some(scene) = song.scene_mut(index) {
                scene
                    .set_section(section.map(str::to_string))
                    .map_err(|refusal| refusal.message().to_string())?;
            }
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

    /// The scene at a place in the song being added, to change through its own setters.
    pub fn scene_mut(&mut self, index: usize) -> Option<&mut Scene> {
        self.set.song_mut(&self.song)?.scene_mut(index)
    }

    /// Set one of the song's own settings.
    pub fn set_song_value(&mut self, name: &str, value: Option<Data>) {
        if let Some(song) = self.set.song_mut(&self.song) {
            song.set_written(name, value);
        }
    }

    /// A track of the song being added, by its name, to change through its own setters.
    pub fn track_mut(&mut self, name: &str) -> Option<&mut Track> {
        self.set.song_mut(&self.song)?.track_mut(name)
    }

    /// Switch on a generator built into a track, with its settings.
    pub fn set_track_built_in(&mut self, track: &str, kind: &str, settings: &GeneratorSettings) {
        let Some(song) = self.set.song_mut(&self.song) else {
            return;
        };
        let Some(track) = song.track_mut(track) else {
            return;
        };
        let mut built_ins = track
            .built_ins()
            .cloned()
            .unwrap_or_else(|| Data::map_of(Vec::new()));
        built_ins.set(kind, switched_on(settings));
        // A built-in switched on with its kind's settings is what the track's check holds.
        let _ = track.set_built_ins(Some(built_ins));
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

/// Why a name already taken is refused.
fn named_twice(name: &str) -> String {
    named(errors::ERR_NAMED_TWICE, &[(fill::NAME, name.into())])
}

/// A set read from its data, or why it refuses.
fn read(data: &Data) -> Result<Setlist, String> {
    Setlist::from_data(data).map_err(|problem| problem.message)
}
