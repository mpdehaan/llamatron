// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song and its parts as a set stores them: the song's settings, each reached through its declaration
//! (`song.get(&TEMPO)`), its draws and tracks by name, and its scenes in order (each scene in `scene.rs`), each scene's
//! clips by track.

pub mod constants;
pub mod draw_settings;
#[rustfmt::skip]
pub(crate) mod genres;
mod grabs;
pub mod settings;
#[cfg(test)]
mod tests;

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, SettingsTab};
use llamatron_core::editing::listing::move_in_list;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::{NearestValueError, ValueError};
use llamatron_math::rational::Rational;
use llamatron_strings::text::fill;
use llamatron_strings::utils::pairs::lookup;
use llamatron_strings::{errors, messages, named, names};
use llamatron_synthesis::mixers::{MixerChannel, MixerPlace};
use llamatron_synthesis::song_mixers;

pub use self::settings::{
    SongContext, ENTRY_SIZE, GENRE, GROOVE, LIVE_RESPONSIVENESS, MASTER, MIXERS,
    PREVIEW_INSTRUMENT, SCALE, SUBGENRE, TEMPO, TIME_SIGNATURE, WIZARD,
};
use crate::constants::problem_keys;
use crate::file::constants::file_format::{SetSectionWords, DRAW_NAMES};
use crate::kinds::checked::leave_out_unnamed;
use crate::objects::choices::sound_engine::SoundEngine;
use crate::objects::clip::ClipSlot;
use crate::objects::fluidsynth_tracks::MOST_FLUIDSYNTH_TRACKS;
use crate::objects::fracturing::PatternCopies;
use crate::objects::generators::known_settings;
use crate::objects::generators::registry::GENERATOR_REGISTRY;
use crate::objects::instrument::{Instrument, ACCENT, DEFAULT_VELOCITY, SOUND_ENGINE, TRACK};
use crate::objects::named_list::sort_named;
use crate::objects::rename::{rename_named, Rename};
use crate::objects::scene::{self, Scene};
use crate::objects::song::draw_settings::{
    draw_layout, CONDITIONS_REDRAW, DIRECTION, HIGHEST, LOWEST, MAX_DRAW_SLOTS, MIN_DRAW_SLOTS,
    SLOTS, STARTING_SLOTS,
};
use crate::objects::song::genres::{GENRES, MASHUP, MASHUP_SUFFIX, SUBGENRES};
use crate::objects::track::{self, Track};
use crate::objects::track_type::{TrackType, TRACK_TYPE};
use crate::schema::validation::KnownNames;
use crate::values::note;

/// The names a song's settings may name: the set's, and the song's own tracks once read.
pub(crate) struct SongKnownNames<'a> {
    pub(crate) set: &'a dyn KnownNames,
    pub(crate) tracks: Vec<String>,
}

impl KnownNames for SongKnownNames<'_> {
    fn has_scale(&self, name: &str) -> bool {
        self.set.has_scale(name)
    }
    fn has_pattern(&self, name: &str) -> bool {
        self.set.has_pattern(name)
    }
    fn pattern_kind(&self, name: &str) -> Option<TrackType> {
        self.set.pattern_kind(name)
    }
    fn has_track(&self, name: &str) -> bool {
        self.tracks.iter().any(|track| track == name)
    }
    fn has_groove(&self, name: &str) -> bool {
        self.set.has_groove(name)
    }
    fn has_generator_named(&self, name: &str) -> bool {
        self.set.has_generator_named(name)
    }
}

/// A file's built-in generators with each kind's unknown settings passed over, as reading the set's list does.
pub(crate) fn built_ins_passed_over(data: &Data, name: &str) -> Data {
    let mut data = data.clone();
    let Some(Data::Map(built_ins)) = data.get(name).cloned() else {
        return data;
    };
    let kept = built_ins
        .into_iter()
        .map(|(kind, settings)| {
            let built_in = GENERATOR_REGISTRY
                .iter()
                .any(|entry| entry.built_in_place.is_some() && Some(entry.name) == kind.as_str());
            let known = kind.as_str().and_then(|kind| known_settings(kind, &settings));
            match (built_in, known, &settings) {
                (true, Some(known), Data::Map(_)) => (kind, known),
                _ => (kind, settings),
            }
        })
        .collect();
    data.set(name, Data::Map(kept));
    data
}

/// A draw: the order it takes its slots in, its slots, the lowest and highest value a slot may hold, and whether a
/// step's condition draws again, each reached through its declaration (`draw.get(&SLOTS)`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Draw {
    settings: Settings,
}

impl Draw {
    /// A draw's settings in the order its page shows them, above the strip of its slots.
    pub fn shown_settings() -> Vec<SettingId> {
        vec![DIRECTION.id(), SLOTS.id(), LOWEST.id(), HIGHEST.id(), CONDITIONS_REDRAW.id()]
    }

    /// A draw read from its data: its lowest and highest values both left out where they cross, then each slot past
    /// them taking the nearer; refused where its data holds no settings.
    pub(crate) fn from_data(data: &Data) -> Result<Draw, NearestValueError> {
        if !data.is_null() && !matches!(data, Data::Map(_)) {
            return Err(NearestValueError::new(named(
                errors::ERR_DRAW_EXPECTED_SETTINGS,
                &[(fill::DATA, data.into())],
            )));
        }
        let mut draw = Draw { settings: draw_layout().settings_of(data) };
        if draw.get(&LOWEST) > draw.get(&HIGHEST) {
            draw.unset(&LOWEST);
            draw.unset(&HIGHEST);
        }
        draw.hold_slots_within_values().map_err(NearestValueError::without_nearest)?;
        Ok(draw)
    }

    pub(crate) fn to_data(&self) -> Data {
        Data::map_of(draw_layout().written(&self.settings))
    }

    /// The draw's slots, or the blank slots it starts with where it holds none.
    pub fn slots(&self) -> Vec<Option<i64>> {
        self.own(&SLOTS).unwrap_or_else(|| vec![None; STARTING_SLOTS])
    }

    /// Gives the draw as many slots as the count, adding blank slots at the end or taking the last away; None takes its
    /// slots out.
    pub fn set_slot_count(&mut self, count: Option<i64>) -> Result<(), ValueError> {
        // A count past the limits stops one past them, so that the slots' own declaration refuses it.
        let counted = |count: i64| count.clamp(MIN_DRAW_SLOTS - 1, MAX_DRAW_SLOTS + 1) as usize;
        let resized = count.map(|count| {
            let mut slots = self.slots();
            slots.resize(counted(count), None);
            slots
        });
        self.set(&SLOTS, resized)
    }

    /// Whether any of the draw's slots holds a value.
    pub fn has_filled_slot(&self) -> bool {
        self.get(&SLOTS).iter().any(Option::is_some)
    }

    /// Whether the draw writes no setting, every one left at what it plays when left out.
    pub fn is_empty(&self) -> bool {
        draw_layout().written(&self.settings).is_empty()
    }

    /// Holds every slot's value within the draw's values, or refuses values out of order.
    fn hold_slots_within_values(&mut self) -> Result<(), ValueError> {
        let (lowest, highest) = (self.get(&LOWEST), self.get(&HIGHEST));
        if lowest > highest {
            return Err(ValueError::new(named(
                errors::ERR_DRAW_VALUES_OUT_OF_ORDER,
                &[(fill::LOWEST, lowest.into()), (fill::HIGHEST, highest.into())],
            )));
        }
        let Some(slots) = self.own(&SLOTS) else {
            return Ok(());
        };
        let held = slots.into_iter().map(|slot| slot.map(|value| value.clamp(lowest, highest)));
        self.set(&SLOTS, Some(held.collect()))
    }
}

impl HasSettings for Draw {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for Draw {
    fn of(settings: Settings) -> Draw {
        Draw { settings }
    }

    fn layout() -> ObjectLayout<Draw> {
        draw_layout()
    }
}

/// A track to add to a song: its name, its place among the tracks in the file's order (the end where None), and its kind.
pub struct NewTrack<'n> {
    pub name: &'n str,
    pub place: Option<usize>,
    pub kind: TrackType,
}

/// A song's settings, its draws and tracks by name, and its scenes in order.
#[derive(Clone, Debug, PartialEq)]
pub struct Song {
    settings: Settings,
    draws: Option<Vec<(String, Draw)>>,
    tracks: Option<Vec<(String, Track)>>,
    scenes: Option<Vec<Scene>>,
}

/// The song's layout, wherever it stands: its settings in the file's order.
fn layout<'a>() -> ObjectLayout<Song, SongContext<'a>> {
    <Song as HasLayout<SongContext<'a>>>::layout()
}

/// A text matching one of some choices without regard to capitals or the spaces around it, as the choice writes it.
fn known(text: Option<&str>, choices: &[&'static str]) -> Option<&'static str> {
    let wanted = text?.trim().to_lowercase();
    choices.iter().find(|choice| choice.to_lowercase() == wanted).copied()
}

/// The entry of a genre table for a genre or a subgenre, where one is named and the table holds it.
fn entry_for<T: Copy>(table: &[(&str, T)], key: Option<&str>) -> Option<T> {
    lookup(table, &key?).copied()
}

/// A genre and subgenre made sensible, each as the program writes it, or nothing where it names nothing known; a genre
/// written as a subgenre's mashup is the mashup genre and that subgenre.
fn sensible_style(
    genre: Option<&str>,
    subgenre: Option<&str>,
) -> (Option<&'static str>, Option<&'static str>) {
    let mashup = genre.map(str::trim).and_then(|written| written.strip_suffix(MASHUP_SUFFIX));
    let (genre, subgenre) = match mashup {
        Some(mashed) => (Some(MASHUP), Some(mashed)),
        None => (genre, subgenre),
    };
    let genre = known(genre, GENRES);
    let subgenre = known(subgenre, entry_for(SUBGENRES, genre).unwrap_or(&[]));
    (genre, subgenre)
}

impl Song {
    /// Change one of the song's draws, AD to HD, through its own setters: its slots are then held within its values, and
    /// values out of order are refused. The file names only the draws whose settings differ from the default, in their
    /// order.
    pub fn change_draw(
        &mut self,
        name: &str,
        change: impl FnOnce(&mut Draw) -> Result<(), ValueError>,
    ) -> Result<(), String> {
        let mut draw = self.draw(name);
        change(&mut draw).map_err(ValueError::into_message)?;
        draw.hold_slots_within_values().map_err(ValueError::into_message)?;
        let draws = self.draws.get_or_insert_with(Vec::new);
        draws.retain(|(found, _)| found != name);
        if !draw.is_empty() {
            draws.push((name.to_string(), draw));
            draws.sort_by_key(|(found, _)| {
                DRAW_NAMES.iter().position(|each| each == found).unwrap_or(usize::MAX)
            });
        }
        if draws.is_empty() {
            self.draws = None;
        }
        Ok(())
    }

    /// A new song as the Songs page adds it: no tracks yet, a first scene that lists no clips, and its settings left
    /// out, so it plays at the default tempo.
    pub fn blank(first_scene: &str) -> Song {
        Song { scenes: Some(vec![Scene::named_without_clips(first_scene)]), ..Song::empty() }
    }

    /// A new song of no tracks and no scenes, its settings left out.
    fn empty() -> Song {
        Song {
            settings: Settings::default(),
            draws: None,
            tracks: Some(Vec::new()),
            scenes: Some(Vec::new()),
        }
    }

    /// A new song of no tracks and no scenes, at a tempo; refused for a tempo a song does not take.
    pub(crate) fn at_tempo(tempo: i64) -> Result<Song, ValueError> {
        let mut song = Song::empty();
        song.set(&TEMPO, Some(Rational::whole(tempo.into())))?;
        Ok(song)
    }

    /// Adds a new track of no clips at its place, playing an instrument.
    pub fn add_track(&mut self, track: &NewTrack<'_>, instrument: Instrument) {
        let tracks = self.tracks.get_or_insert_with(Vec::new);
        let at = track.place.unwrap_or(tracks.len()).min(tracks.len());
        let made = Track::new(track.kind, instrument);
        tracks.insert(at, (track.name.to_string(), made));
    }

    /// Puts a new scene of no clips at a place among the scenes, under a name.
    pub fn add_scene(&mut self, index: usize, name: &str) {
        let scenes = self.scenes.get_or_insert_with(Vec::new);
        scenes.insert(index.min(scenes.len()), Scene::named(name));
    }

    /// Puts a scene, its clips with it, at a place among the scenes, as a paste of a scene cut puts it back.
    pub fn insert_scene(&mut self, index: usize, scene: Scene) {
        let scenes = self.scenes.get_or_insert_with(Vec::new);
        scenes.insert(index.min(scenes.len()), scene);
    }

    /// Puts a track at a place in the file's order, as a paste of a track cut puts it back.
    pub fn insert_track(&mut self, place: usize, name: &str, track: Track) {
        let tracks = self.tracks.get_or_insert_with(Vec::new);
        tracks.insert(place.min(tracks.len()), (name.to_string(), track));
    }

    /// Puts a copy of a scene, its clips with it, right after it under a new name.
    pub fn copy_scene(&mut self, index: usize, name: &str) {
        let Some(scenes) = self.scenes.as_mut() else {
            return;
        };
        let Some(mut copy) = scenes.get(index).cloned() else {
            return;
        };
        copy.put(&scene::NAME, Some(name.to_string()));
        scenes.insert(index + 1, copy);
    }

    /// Takes a scene out, with its clips.
    pub fn remove_scene(&mut self, index: usize) {
        if let Some(scenes) = self.scenes.as_mut() {
            if index < scenes.len() {
                scenes.remove(index);
            }
        }
    }

    /// Move a scene one place up or down, as Move mode carries it; false where it would leave the list.
    pub fn move_scene(&mut self, index: usize, offset: i64) -> bool {
        let Some(scenes) = self.scenes.as_mut() else {
            return false;
        };
        let to = index as i64 + offset;
        if index >= scenes.len() || to < 0 || to as usize >= scenes.len() {
            return false;
        }
        scenes.swap(index, to as usize);
        true
    }

    /// Take a clip out of its cell, by its scene's place and its track, and hand it back.
    pub fn take_clip(&mut self, index: usize, track: &str) -> Option<ClipSlot> {
        let scene = self.scenes.as_mut()?.get_mut(index)?;
        scene.take_clip(track)
    }

    /// Put a clip in a cell, by its scene's place and its track, the scene's clips kept in the order of the song's tracks.
    /// Puts a clip in a cell, by its scene's place and its track, in place of the one there, or after the scene's others
    /// where there is none.
    pub fn replace_or_add_clip(&mut self, index: usize, track: &str, clip: ClipSlot) {
        if let Some(scene) = self.scene_mut(index) {
            scene.replace_or_add_clip(track, clip);
        }
    }

    pub fn put_clip(&mut self, index: usize, track: &str, clip: ClipSlot) {
        let order: Vec<String> =
            self.tracks.iter().flatten().map(|(name, _)| name.clone()).collect();
        let Some(scene) = self.scenes.as_mut().and_then(|scenes| scenes.get_mut(index)) else {
            return;
        };
        scene.put_clip(track, clip, &order);
    }

    /// A track, by its name, to change through its own setters.
    pub fn track_mut(&mut self, name: &str) -> Option<&mut Track> {
        let tracks = self.tracks.as_mut()?;
        let (_, found) = tracks.iter_mut().find(|(found, _)| found == name)?;
        Some(found)
    }

    /// The scene at a place, to change through its own setters.
    pub fn scene_mut(&mut self, index: usize) -> Option<&mut Scene> {
        self.scenes.iter_mut().flatten().nth(index)
    }

    /// A song read from its part of a set file, an empty one where the file gives nothing, refusing what is no song:
    /// every setting taken by its declaration, a scale, groove or preview instrument the set and the song lack left out,
    /// and its genre and subgenre made sensible; then its draws, tracks and scenes.
    pub(crate) fn from_data(data: &Data, set: &dyn KnownNames) -> Result<Song, NearestValueError> {
        let data = if data.is_null() { Data::Map(Vec::new()) } else { data.clone() };
        if !matches!(data, Data::Map(_)) {
            return Err(NearestValueError::new(named(
                errors::ERR_NOT_A_SONG,
                &[(fill::VALUE, (&data).into())],
            )));
        }
        let names = SongKnownNames { set, tracks: track_names_in(&data) };
        let mut settings = layout().settings_of(&data);
        for named in [&SCALE, &GROOVE, &PREVIEW_INSTRUMENT] {
            leave_out_unnamed(&mut settings, named, &names);
        }
        let draws = match data.get(SetSectionWords::DRAWS) {
            None => None,
            Some(draws) => Some(draws_from_data(draws)?),
        };
        let tracks = match data.get(SetSectionWords::TRACKS) {
            None => None,
            Some(tracks) => Some(tracks_from_data(tracks, &names)?),
        };
        let scenes = match data.get(SetSectionWords::SCENES) {
            None => None,
            Some(scenes) => {
                let mut read = Vec::new();
                for scene in scenes.as_list().unwrap_or(&[]) {
                    read.push(Scene::from_data(scene, &names)?);
                }
                Some(read)
            }
        };
        let mut song = Song { settings, draws, tracks, scenes };
        let (genre, subgenre) = (song.own(&GENRE), song.own(&SUBGENRE));
        song.put_style(genre.as_deref(), subgenre.as_deref());
        Ok(song)
    }

    /// The tabs the song's page places its settings on.
    pub fn placed() -> Vec<SettingsTab> {
        layout().tab_placements()
    }

    pub fn tracks(&self) -> &[(String, Track)] {
        self.tracks.as_deref().unwrap_or(&[])
    }

    /// The tracks as Arrange shows them: the melodic tracks in the file's order, then the drum tracks in the file's order.
    /// The file keeps its own order, which the exports follow.
    pub fn shown_tracks(&self) -> Vec<&(String, Track)> {
        let (melodic, drums): (Vec<_>, Vec<_>) =
            self.tracks().iter().partition(|(_, track)| !track.is_drum());
        melodic.into_iter().chain(drums).collect()
    }

    /// How many of the tracks are melodic, the first group Arrange shows.
    pub fn melodic_count(&self) -> usize {
        self.tracks().iter().filter(|(_, track)| !track.is_drum()).count()
    }

    /// Moves a track up or down the file's order, as Move mode carries it; false where it would pass either end.
    pub fn move_track(&mut self, place: usize, offset: i64) -> bool {
        self.tracks.as_mut().is_some_and(|tracks| move_in_list(tracks, place, offset))
    }

    /// Sorts the tracks by name for good.
    pub fn sort_tracks(&mut self) {
        if let Some(tracks) = self.tracks.as_mut() {
            sort_named(tracks);
        }
    }

    /// Move a track to just before another in the file's order, or to the end of the file when there is none to go before,
    /// as a paste on Arrange places it; false when the track is not found.
    pub fn move_track_before(&mut self, name: &str, before: Option<&str>) -> bool {
        let Some(tracks) = self.tracks.as_mut() else {
            return false;
        };
        let Some(from) = tracks.iter().position(|(found, _)| found == name) else {
            return false;
        };
        let moved = tracks.remove(from);
        let to = before
            .and_then(|other| tracks.iter().position(|(found, _)| found == other))
            .unwrap_or(tracks.len());
        tracks.insert(to, moved);
        true
    }

    pub fn draws(&self) -> &[(String, Draw)] {
        self.draws.as_deref().unwrap_or(&[])
    }

    /// The song's draw of a name, AD to HD, or a draw that sets nothing where the song sets none of that name.
    pub fn draw(&self, name: &str) -> Draw {
        lookup(self.draws(), name).cloned().unwrap_or_default()
    }

    pub fn scenes(&self) -> &[Scene] {
        self.scenes.as_deref().unwrap_or(&[])
    }

    /// A scene's name, by its index: its own, else the name a new scene there takes, such as scene-3.
    pub fn scene_name(&self, index: usize) -> String {
        let own = self.scenes().get(index).and_then(|scene| scene.own(&scene::NAME));
        own.unwrap_or_else(|| {
            named(names::MSG_NEW_SCENE_NAME, &[(fill::NUMBER, (index + 1).into())])
        })
    }

    /// The settings the file writes, in the file's order, then its draws, tracks and scenes, each where it has any.
    pub(crate) fn to_data(&self) -> Data {
        let mut pairs = layout().written(&self.settings);
        if let Some(draws) = self.draws.as_ref().filter(|draws| !draws.is_empty()) {
            pairs.push((
                SetSectionWords::DRAWS,
                Data::Map(
                    draws.iter().map(|(name, draw)| (Data::text(name), draw.to_data())).collect(),
                ),
            ));
        }
        if let Some(tracks) = self.tracks.as_ref().filter(|tracks| !tracks.is_empty()) {
            pairs.push((
                SetSectionWords::TRACKS,
                Data::Map(
                    tracks
                        .iter()
                        .map(|(name, track)| (Data::text(name), track.to_data()))
                        .collect(),
                ),
            ));
        }
        if let Some(scenes) = self.scenes.as_ref().filter(|scenes| !scenes.is_empty()) {
            pairs.push((
                SetSectionWords::SCENES,
                Data::List(scenes.iter().map(Scene::to_data).collect()),
            ));
        }
        Data::map_of(pairs)
    }
}

/// A song's draws, each by its name, refusing a draw whose name is none of the draws'.
fn draws_from_data(draws: &Data) -> Result<Vec<(String, Draw)>, NearestValueError> {
    let mut read = Vec::new();
    for (name, draw) in draws.as_map().unwrap_or(&[]) {
        let is_a_draw = name.as_str().is_some_and(|name| DRAW_NAMES.contains(&name));
        if !is_a_draw {
            let names = DRAW_NAMES.join(messages::MSG_LIST_JOIN);
            return Err(NearestValueError::new(named(
                errors::ERR_DRAWS_NOT_NAMED,
                &[(problem_keys::NAMES, names.into())],
            )));
        }
        read.push((name.as_written(), Draw::from_data(draw)?));
    }
    Ok(read)
}

/// The names of the tracks in a song's data.
fn track_names_in(song: &Data) -> Vec<String> {
    let tracks = song.get(SetSectionWords::TRACKS).and_then(Data::as_map);
    tracks.unwrap_or(&[]).iter().map(|(name, _)| name.as_written()).collect()
}

/// A song's tracks, each by its name.
fn tracks_from_data(
    tracks: &Data,
    names: &SongKnownNames<'_>,
) -> Result<Vec<(String, Track)>, NearestValueError> {
    let pairs = tracks.as_map().unwrap_or(&[]);
    let mut read = Vec::new();
    for (name, track) in pairs {
        read.push((name.as_written(), Track::from_data(track, names)?));
    }
    let unplayable: Vec<usize> =
        (0..read.len()).filter(|place| !plays_an_instrument(&read[*place].1, &read)).collect();
    for place in unplayable {
        *read[place].1.instrument_mut() = Instrument::off();
    }
    Ok(read)
}

/// Whether a track plays an instrument: its own, or one used from a track the song has that has one of its own.
fn plays_an_instrument(track: &Track, tracks: &[(String, Track)]) -> bool {
    let instrument = track.own_instrument();
    if instrument.get(&SOUND_ENGINE) != SoundEngine::OtherTrack {
        return true;
    }
    let other = instrument.own(&TRACK).unwrap_or_default();
    lookup(tracks, &other)
        .is_some_and(|used| used.own_instrument().get(&SOUND_ENGINE) != SoundEngine::OtherTrack)
}

impl Song {
    /// Follows a rename through the song: its preview instrument, its scale and its groove, then its tracks and its scenes.
    pub(crate) fn follow_rename(&mut self, rename: &Rename<'_>) -> Result<(), ValueError> {
        if rename.is_in(SetSectionWords::TRACKS) {
            rename.follow_in(self, &PREVIEW_INSTRUMENT)?;
        }
        if rename.is_in(SetSectionWords::SCALES) {
            rename.follow_in(self, &SCALE)?;
        }
        if rename.is_in(SetSectionWords::GROOVES) {
            rename.follow_in(self, &GROOVE)?;
        }
        for (_, track) in self.tracks.iter_mut().flatten() {
            track.follow_rename(rename)?;
        }
        for scene in self.scenes.iter_mut().flatten() {
            scene.follow_rename(rename)?;
        }
        Ok(())
    }

    /// Takes a generator out of every list of generators of the song: its tracks', its scenes' and its clips'.
    pub(crate) fn forget_generator(&mut self, name: &str) -> Result<(), ValueError> {
        for (_, track) in self.tracks.iter_mut().flatten() {
            track.forget_generator(name)?;
        }
        for scene in self.scenes.iter_mut().flatten() {
            scene.forget_generator(name)?;
        }
        Ok(())
    }

    /// Gives each clip patterns of its own, reading the scenes from the top and each scene's tracks in the file's order.
    pub(crate) fn fracture_clips(
        &mut self,
        fracturing: &mut PatternCopies,
    ) -> Result<(), ValueError> {
        let tracks: Vec<String> = self.tracks().iter().map(|(name, _)| name.clone()).collect();
        for scene in self.scenes.iter_mut().flatten() {
            for track in &tracks {
                if let Some(clip) = scene.clip_slot_mut(track) {
                    fracturing.give_own_patterns(clip)?;
                }
            }
        }
        Ok(())
    }

    /// Adds a copy of a track right after it, with a copy of its clip in every scene.
    pub fn copy_track(&mut self, name: &str, new: &str) {
        if let Some(tracks) = self.tracks.as_mut() {
            if let Some(place) = tracks.iter().position(|(each, _)| each == name) {
                let track = tracks[place].1.clone();
                tracks.insert(place + 1, (new.to_string(), track));
            }
        }
        for scene in self.scenes.iter_mut().flatten() {
            scene.copy_clip(name, new);
        }
    }

    /// Takes a track out with its clips: the first track that played through its instrument gets the instrument, the
    /// others play through that track's, the song's preview instrument forgets it, and every clip that grabbed from it
    /// grabs no more.
    pub fn remove_track(&mut self, name: &str) {
        self.hand_over_instrument(name);
        if let Some(tracks) = self.tracks.as_mut() {
            tracks.retain(|(each, _)| each != name);
        }
        if self.own(&PREVIEW_INSTRUMENT).as_deref() == Some(name) {
            self.unset(&PREVIEW_INSTRUMENT);
        }
        for scene in self.scenes.iter_mut().flatten() {
            scene.forget_track(name);
        }
    }

    /// Gives the instrument of a track about to go to the first track that plays through it, and has the others that do
    /// play through that track's.
    fn hand_over_instrument(&mut self, name: &str) {
        let Some(tracks) = self.tracks.as_mut() else {
            return;
        };
        let leaving = tracks.iter().find(|(each, _)| each == name);
        let Some(instrument) = leaving.map(|(_, track)| track.own_instrument().clone()) else {
            return;
        };
        let mut users = tracks
            .iter_mut()
            .filter(|(_, track)| track.own_instrument().other_track().as_deref() == Some(name));
        let Some((heir, heirs_track)) = users.next() else {
            return;
        };
        heirs_track.set_instrument(instrument);
        let heir = heir.clone();
        for (_, track) in users {
            track.instrument_mut().put(&TRACK, Some(heir.clone()));
        }
    }

    /// Renames a track, keeping its place: its clips in every scene keep their places under the new name, and every
    /// setting of the song that names it follows.
    pub(crate) fn rename_track(&mut self, old: &str, new: &str) -> Result<(), ValueError> {
        if let Some(tracks) = self.tracks.as_mut() {
            rename_named(tracks, old, new);
        }
        for scene in self.scenes.iter_mut().flatten() {
            scene.rename_clip_track(old, new);
        }
        let rename = Rename { section: SetSectionWords::TRACKS, old, new };
        self.follow_rename(&rename)
    }

    /// Stores the genre, as the program writes it, or nothing where it names no known genre; the subgenre stays only
    /// where it belongs to the genre, and a genre written as a subgenre's mashup becomes the mashup genre and that
    /// subgenre.
    pub fn set_genre(&mut self, genre: Option<&str>) {
        let subgenre = self.own(&SUBGENRE);
        self.put_style(genre, subgenre.as_deref());
    }

    /// Stores the subgenre, as the program writes it, or nothing where the genre has no such subgenre.
    pub fn set_subgenre(&mut self, subgenre: Option<&str>) {
        let genre = self.own(&GENRE);
        self.put_style(genre.as_deref(), subgenre);
    }

    fn put_style(&mut self, genre: Option<&str>, subgenre: Option<&str>) {
        let (genre, subgenre) = sensible_style(genre, subgenre);
        self.put(&GENRE, genre.map(str::to_string));
        self.put(&SUBGENRE, subgenre.map(str::to_string));
    }

    pub fn track(&self, name: &str) -> Option<&Track> {
        self.tracks().iter().find(|(found, _)| found == name).map(|(_, track)| track)
    }

    /// The type of a track by its name; Normal where the song holds no such track.
    pub fn track_type(&self, name: &str) -> TrackType {
        self.track(name).map_or(TrackType::Normal, |track| track.get(&TRACK_TYPE))
    }

    pub fn track_names(&self) -> Vec<&str> {
        self.tracks().iter().map(|(name, _)| name.as_str()).collect()
    }
}

impl Song {
    /// Whether the song plays in real time: whether any of its tracks plays through an instrument that can sound, one
    /// through FluidSynth or an outside MIDI device, or a built-in synth, whether or not the track has clips.
    pub fn plays_in_real_time(&self) -> bool {
        self.track_names().iter().filter_map(|name| self.track(name)).any(|track| {
            self.instrument_of(track).is_some_and(|instrument| {
                matches!(
                    instrument.get(&SOUND_ENGINE),
                    SoundEngine::Synth | SoundEngine::Fluidsynth
                ) || instrument.played_device().is_some()
            })
        })
    }

    /// What a step with no velocity typed plays at on a track: the track's own, else its instrument's, else the loudest.
    pub fn default_velocity_of(&self, track: &Track) -> i64 {
        if let Some(own) = track.own(&track::DEFAULT_VELOCITY) {
            return own;
        }
        self.instrument_of(track)
            .and_then(|instrument| instrument.own(&DEFAULT_VELOCITY))
            .unwrap_or(note::DEFAULT_VELOCITY)
    }

    /// What an accented step adds on a track: the track's accent on top of its instrument's.
    pub fn accent_of(&self, track: &Track) -> i64 {
        let of_instrument = self
            .instrument_of(track)
            .map_or_else(|| ACCENT.default_value(), |instrument| instrument.get(&ACCENT));
        track.get(&track::ACCENT) + of_instrument
    }

    /// The instrument a track plays through: its own, or another track's.
    pub fn instrument_of<'a>(&'a self, track: &'a Track) -> Option<&'a Instrument> {
        let own = track.own_instrument();
        match own.other_track() {
            Some(other) => self.track(&other).map(Track::own_instrument),
            None => Some(own),
        }
    }

    /// The song's instruments, by track, without the tracks that play through another's.
    pub(crate) fn sounding_instruments(&self) -> Vec<(&str, &Instrument)> {
        let mut found = Vec::new();
        for (name, track) in self.tracks() {
            let instrument = track.own_instrument();
            if instrument.get(&SOUND_ENGINE) != SoundEngine::OtherTrack {
                found.push((name.as_str(), instrument));
            }
        }
        found
    }

    /// One of its mixers, a plain one where it holds none.
    pub fn mixer(&self, place: MixerPlace) -> MixerChannel {
        song_mixers::mixer_in(self, place)
    }

    /// Sets one of its mixers, the submixers before it, where it holds none, filled plain.
    pub fn set_mixer(&mut self, place: MixerPlace, mixer: &MixerChannel) {
        song_mixers::put_mixer(self, place, mixer);
    }

    /// The tracks whose instruments play into a submixer, counted from 1: the built-in synths that chose it, in the
    /// song's order.
    pub fn tracks_in_submixer(&self, submixer: i64) -> Vec<&str> {
        self.sounding_instruments()
            .into_iter()
            .filter(|(_, instrument)| instrument.plays_into(submixer))
            .map(|(name, _)| name)
            .collect()
    }

    /// Changes a track's own instrument, by the track's name, through its own setters, then brings what a newly chosen
    /// Engine brings (see `Instrument::start_engine`) and fits its sound to the track. Refused, and the instrument left as
    /// it was, where a setter refuses, where FluidSynth has no channel for a track newly played through it, or where Use
    /// from other track is newly chosen while another track uses this one's instrument or no track may be used. Use from
    /// other track newly chosen keeps its track to use while that may still be used, and else takes the first that may. Nothing
    /// where the song has no such track.
    pub fn change_instrument(
        &mut self,
        track: &str,
        change: impl FnOnce(&mut Instrument) -> Result<(), ValueError>,
    ) -> Result<(), String> {
        let Some(held) = self.track(track) else {
            return Ok(());
        };
        let before = held.own_instrument().get(&SOUND_ENGINE);
        let mut instrument = held.own_instrument().clone();
        change(&mut instrument).map_err(ValueError::into_message)?;
        let engine = instrument.get(&SOUND_ENGINE);
        if engine != before {
            self.refuse_engine(track, engine)?;
            instrument.start_engine(held.get(&TRACK_TYPE)).map_err(ValueError::into_message)?;
        }
        if engine != before && engine == SoundEngine::OtherTrack {
            let usable = self.tracks_to_use(track);
            let used = instrument.own(&TRACK).filter(|used| usable.contains(used));
            let first = usable.first().cloned().ok_or(errors::ERR_NO_OTHER_INSTRUMENT)?;
            instrument.put(&TRACK, Some(used.unwrap_or(first)));
        }
        if let Some(changed) = self.track_mut(track) {
            changed.set_instrument(instrument);
        }
        Ok(())
    }

    /// Why a track's instrument may not newly take an engine, where it may not.
    fn refuse_engine(&self, track: &str, engine: SoundEngine) -> Result<(), String> {
        if engine == SoundEngine::Fluidsynth && !self.can_play_fluidsynth(track) {
            let most = [(fill::MOST, MOST_FLUIDSYNTH_TRACKS.into())];
            return Err(named(errors::ERR_FLUIDSYNTH_TRACKS_FULL, &most));
        }
        if engine != SoundEngine::OtherTrack {
            return Ok(());
        }
        let uses_this =
            |name: &&str| *name != track && self.instrument_owner(name).as_deref() == Some(track);
        match self.track_names().into_iter().find(uses_this) {
            Some(user) => {
                Err(named(errors::ERR_INSTRUMENT_USED_BY_TRACK, &[(fill::NAME, user.into())]))
            }
            None => Ok(()),
        }
    }

    /// The other tracks of the song whose instruments a track may use, in the song's order.
    pub(crate) fn tracks_to_use(&self, track: &str) -> Vec<String> {
        let mut names = Vec::new();
        for (other, _) in self.sounding_instruments() {
            if other != track && self.can_use_instrument(track, other) {
                names.push(other.to_string());
            }
        }
        names
    }

    /// The track whose instrument a track plays through, itself or another.
    pub fn instrument_owner(&self, track: &str) -> Option<String> {
        let own = self.track(track)?.own_instrument();
        Some(own.other_track().unwrap_or_else(|| track.to_string()))
    }

    /// The instrument that a track, by its name, plays through.
    pub fn track_instrument<'a>(&'a self, track: &str) -> Option<&'a Instrument> {
        self.instrument_of(self.track(track)?)
    }
}

#[cfg(test)]
mod draw_tests;
