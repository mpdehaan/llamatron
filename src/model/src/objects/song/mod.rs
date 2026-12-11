// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song and its parts as a set stores them: the song's settings, its draws and tracks by name, and its scenes in order
//! (each scene in `scene.rs`), each scene's clips by track.

pub mod rows;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::value::ValueAccess;
use llamatron_math::rational::Rational;
use llamatron_strings::text::fill;
use llamatron_strings::utils::pairs::lookup;
use llamatron_strings::{errors, messages, named};

use crate::constants::problem_keys;
use crate::file::constants::file_format::{
    DrawWords, InstrumentKind, SetSectionWords, SongWords, TrackWords, DRAW_NAMES, VISUALIZER_NAMES,
};
use crate::objects::clip::ClipSlot;
use crate::objects::fracturing::PatternCopies;
use crate::objects::generators::generator_setting_table;
use crate::objects::holder::{in_table, passed_over, Holder};
use crate::objects::instrument::Instrument;
use crate::objects::named_list::{move_named, sort_named};
use crate::objects::rename::{rename_named, Rename};
use crate::objects::scene::{self, Scene};
use crate::objects::track::Track;
use crate::objects::track_kind::TrackKind;
use crate::schema::tables::generator_registry::GENERATOR_REGISTRY;
use crate::schema::tables::genres::{GENRES, MASHUP, MASHUP_SUFFIX, SUBGENRES};
use crate::schema::tables::settings::{Described, DRAW, SONG, TEXT_DESCRIBED};
use crate::schema::tables::{defaults, limits};
use crate::schema::validation::{number, time_signature, written_length, InvalidValue, KnownNames};
use crate::values::time_signature::TimeSignature;

/// The names a song's settings may name: the set's, and the song's own tracks once read.
pub struct SongKnownNames<'a> {
    pub set: &'a dyn KnownNames,
    pub tracks: Vec<String>,
}

/// A pair of settings that must stand in order, as a track's Lowest and Highest octave: the lower then the upper, each
/// with the default it plays where left out.
type OrderedPair = [(&'static str, i64); ENDS_OF_A_PAIR];
/// A pair has a lower end and an upper.
const ENDS_OF_A_PAIR: usize = 2;

/// The lower and upper ends of a pair of settings, each read with its default where left out.
fn pair_ends(settings: &Holder, [lower, upper]: OrderedPair) -> (i64, i64) {
    let end =
        |(name, default): (&str, i64)| settings.get(name).and_then(Data::as_i64).unwrap_or(default);
    (end(lower), end(upper))
}

/// A track's octaves, Lowest then Highest, with the defaults each plays where left out.
const TRACK_OCTAVES: OrderedPair = [
    (TrackWords::LOWEST_OCTAVE, limits::MIN_OCTAVE),
    (TrackWords::HIGHEST_OCTAVE, limits::MAX_OCTAVE),
];

/// Refuse a track whose Lowest octave is above its Highest, once each is checked on its own.
pub(crate) fn checked_octave_order(settings: &Holder) -> Result<(), InvalidValue> {
    let (lowest, highest) = pair_ends(settings, TRACK_OCTAVES);
    if lowest <= highest {
        return Ok(());
    }
    Err(InvalidValue::new(named(
        errors::ERR_OCTAVE_RANGE_BACKWARDS,
        &[(fill::LOWEST, lowest.into()), (fill::HIGHEST, highest.into())],
    )))
}

/// A track's settings read from a file, its Lowest and Highest octave both left out to play their defaults where the
/// Lowest stands above the Highest.
pub(crate) fn leave_out_crossed_octaves(settings: &mut Holder) {
    leave_out_crossed(settings, TRACK_OCTAVES);
}

/// Both of a pair of settings left out, to play their defaults, where the lower stands above the upper.
fn leave_out_crossed(settings: &mut Holder, pair: OrderedPair) {
    let (lowest, highest) = pair_ends(settings, pair);
    if lowest > highest {
        for (name, _) in pair {
            settings.put(name, None);
        }
    }
}

/// A draw's settings read from a file: its lowest and highest values both left out where they cross, then each slot
/// past them taking the nearer, and one that is no number left blank.
fn bring_draw_into_range(settings: &mut Holder) {
    let values = [
        (DrawWords::VALUE_MIN, limits::MIN_DRAW_VALUE),
        (DrawWords::VALUE_MAX, limits::MAX_DRAW_VALUE),
    ];
    leave_out_crossed(settings, values);
    let (lowest, highest) = pair_ends(settings, values);
    let Some(slots) = settings.get(DrawWords::SLOTS).and_then(Data::as_list) else { return };
    let nearest = |slot: &Data| match slot.as_whole() {
        Some(slot) => Data::Whole(slot.clamp(lowest as i128, highest as i128)),
        None => Data::Null,
    };
    let slots = slots.iter().map(nearest).collect();
    settings.put(DrawWords::SLOTS, Some(Data::List(slots)));
}

impl KnownNames for SongKnownNames<'_> {
    fn has_scale(&self, name: &str) -> bool {
        self.set.has_scale(name)
    }
    fn has_pattern(&self, name: &str) -> bool {
        self.set.has_pattern(name)
    }
    fn pattern_kind(&self, name: &str) -> Option<TrackKind> {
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

/// A visualizer as stored: the value where it names a visualizer, else nothing.
pub(crate) fn sensible_visualizer(value: Option<Data>) -> Option<Data> {
    value.filter(|value| value.as_str().is_some_and(|name| VISUALIZER_NAMES.contains(&name)))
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
            match (built_in, kind.as_str().and_then(generator_setting_table), &settings) {
                (true, Some(table), Data::Map(_)) => {
                    (kind, passed_over(&settings, &|setting| in_table(table, setting)))
                }
                _ => (kind, settings),
            }
        })
        .collect();
    data.set(name, Data::Map(kept));
    data
}

/// A draw's settings.
#[derive(Clone, Debug, PartialEq)]
pub struct Draw {
    settings: Holder,
}

impl Draw {
    pub fn from_data(data: &Data) -> Result<Draw, InvalidValue> {
        let data = if data.is_null() { Data::Map(Vec::new()) } else { data.clone() };
        if !matches!(data, Data::Map(_)) {
            return Err(InvalidValue::new(named(
                errors::ERR_DRAW_EXPECTED_SETTINGS,
                &[(fill::DATA, (&data).into())],
            )));
        }
        // A setting left at its default, written as nothing, is not checked.
        let data = passed_over(&data, &|name| in_table(DRAW, name));
        let without_blanks = Data::Map(
            data.as_map()
                .unwrap_or(&[])
                .iter()
                .filter(|(_, value)| !value.is_null())
                .cloned()
                .collect(),
        );
        let mut settings = Holder::read(DRAW, &without_blanks, None, &[]);
        bring_draw_into_range(&mut settings);
        Ok(Draw { settings })
    }

    fn stored_value(&self, name: &str) -> Option<&Data> {
        self.settings.get(name)
    }

    pub fn to_data(&self) -> Data {
        self.settings.to_data()
    }

    /// The order the draw takes its slots in; None where it takes them forward.
    pub fn direction(&self) -> Option<String> {
        self.stored_value(DrawWords::DIRECTION).and_then(Data::as_str).map(str::to_string)
    }

    pub fn set_direction(&mut self, direction: Option<String>) -> Result<(), Refusal> {
        self.put(DrawWords::DIRECTION, Data::optional_text(direction))
    }

    /// The draw's slots, each a value or empty; None where the file leaves them out.
    pub fn slots(&self) -> Option<Vec<Option<i64>>> {
        let slots = self.stored_value(DrawWords::SLOTS)?.as_list()?;
        Some(slots.iter().map(Data::as_i64).collect())
    }

    /// Stores the slots; a value out of the draw's range is refused when the song stores the draw.
    pub fn set_slots(&mut self, slots: Option<Vec<Option<i64>>>) -> Result<(), Refusal> {
        let listed = slots.map(|slots| {
            let values = slots.into_iter().map(|slot| slot.map_or(Data::Null, Data::whole));
            Data::List(values.collect())
        });
        self.put(DrawWords::SLOTS, listed)
    }

    /// Whether any of the draw's slots holds a value.
    pub fn has_filled_slot(&self) -> bool {
        self.slots().is_some_and(|slots| slots.iter().any(Option::is_some))
    }

    pub fn own_lowest(&self) -> Option<i64> {
        self.stored_value(DrawWords::VALUE_MIN).and_then(Data::as_i64)
    }

    /// The lowest value a slot may hold: the draw's own, else the lowest a draw takes.
    pub fn lowest(&self) -> i64 {
        self.own_lowest().unwrap_or(limits::MIN_DRAW_VALUE)
    }

    pub fn set_lowest(&mut self, lowest: Option<i64>) -> Result<(), Refusal> {
        self.put(DrawWords::VALUE_MIN, Data::optional_whole(lowest))
    }

    pub fn own_highest(&self) -> Option<i64> {
        self.stored_value(DrawWords::VALUE_MAX).and_then(Data::as_i64)
    }

    /// The highest value a slot may hold: the draw's own, else the highest a draw takes.
    pub fn highest(&self) -> i64 {
        self.own_highest().unwrap_or(limits::MAX_DRAW_VALUE)
    }

    pub fn set_highest(&mut self, highest: Option<i64>) -> Result<(), Refusal> {
        self.put(DrawWords::VALUE_MAX, Data::optional_whole(highest))
    }

    /// Whether a step's condition draws again; false where the file leaves it out.
    pub fn redraws_in_conditions(&self) -> bool {
        matches!(self.stored_value(DrawWords::CONDITIONS_REDRAW), Some(Data::Bool(true)))
    }

    pub fn set_redraws_in_conditions(&mut self, redraws: Option<bool>) -> Result<(), Refusal> {
        self.put(DrawWords::CONDITIONS_REDRAW, redraws.map(Data::Bool))
    }

    /// Holds every slot's value within the draw's values, or refuses values out of order.
    fn hold_slots_within_values(&mut self) -> Result<(), InvalidValue> {
        let (lowest, highest) = (self.lowest(), self.highest());
        if lowest > highest {
            return Err(InvalidValue::new(named(
                errors::ERR_DRAW_VALUES_OUT_OF_ORDER,
                &[(fill::LOWEST, lowest.into()), (fill::HIGHEST, highest.into())],
            )));
        }
        let Some(slots) = self.slots() else {
            return Ok(());
        };
        let held =
            slots.into_iter().map(|slot| slot.map(|value| value.clamp(lowest, highest))).collect();
        self.set_slots(Some(held)).map_err(|refusal| InvalidValue::new(refusal.into_message()))
    }

    fn put(&mut self, name: &str, value: Option<Data>) -> Result<(), Refusal> {
        self.settings.put_checked(name, value).map_err(Refusal::from)
    }

    fn is_empty(&self) -> bool {
        self.settings.written().is_empty()
    }
}

/// A track to add to a song: its name, its place among the tracks in the file's order (the end where None), and its kind.
pub struct NewTrack<'n> {
    pub name: &'n str,
    pub place: Option<usize>,
    pub kind: TrackKind,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Song {
    settings: Holder,
    draws: Option<Vec<(String, Draw)>>,
    tracks: Option<Vec<(String, Track)>>,
    scenes: Option<Vec<Scene>>,
}

/// A text matching one of some choices without regard to capitals or the spaces around it, as the choice writes it.
fn known(text: Option<&Data>, choices: &[&'static str]) -> Option<&'static str> {
    let wanted = text?.as_str()?.trim().to_lowercase();
    choices.iter().find(|choice| choice.to_lowercase() == wanted).copied()
}

/// The entry of a genre table for a genre or a subgenre, where one is named and the table holds it.
fn entry_for<T: Copy>(table: &[(&str, T)], key: Option<&str>) -> Option<T> {
    lookup(table, &key?).copied()
}

/// A genre and subgenre made sensible, each as the program writes it, or nothing where it names nothing known.
fn sensible_style(
    genre: Option<&Data>,
    subgenre: Option<&Data>,
) -> (Option<&'static str>, Option<&'static str>) {
    let mut subgenre_text = subgenre.cloned();
    let mut genre_text = genre.cloned();
    if let Some(written) = genre
        .and_then(Data::as_str)
        .map(str::trim)
        .filter(|written| written.ends_with(MASHUP_SUFFIX))
    {
        subgenre_text = Some(Data::text(&written[..written.len() - MASHUP_SUFFIX.len()]));
        genre_text = Some(Data::text(MASHUP));
    }
    let genre = known(genre_text.as_ref(), GENRES);
    let subgenre = known(subgenre_text.as_ref(), entry_for(SUBGENRES, genre).unwrap_or(&[]));
    (genre, subgenre)
}

impl Song {
    /// Change one of the song's draws, AD to HD, through its own setters: its slots are then held within its values, and
    /// values out of order are refused. The file names only the draws whose settings differ from the default, in their
    /// order.
    pub fn change_draw(
        &mut self,
        name: &str,
        change: impl FnOnce(&mut Draw) -> Result<(), Refusal>,
    ) -> Result<(), String> {
        let draws = self.draws.get_or_insert_with(Vec::new);
        let mut draw =
            lookup(draws, name).cloned().unwrap_or_else(|| Draw { settings: Holder::empty(DRAW) });
        change(&mut draw).map_err(Refusal::into_message)?;
        draw.hold_slots_within_values().map_err(|problem| problem.message)?;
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

    /// A new song as the Songs page adds it: a tempo, no tracks yet, and a first scene that lists no clips.
    pub fn blank(tempo: i64, first_scene: &str) -> Song {
        Song {
            scenes: Some(vec![Scene::named_without_clips(first_scene)]),
            ..Song::at_tempo(tempo)
        }
    }

    /// A new song of no tracks and no scenes, at a tempo.
    pub fn at_tempo(tempo: i64) -> Song {
        let mut settings = Holder::empty(SONG);
        settings.put(SongWords::TEMPO, Some(Data::whole(tempo)));
        Song { settings, draws: None, tracks: Some(Vec::new()), scenes: Some(Vec::new()) }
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

    /// Puts a copy of a scene, its clips with it, right after it under a new name.
    pub fn copy_scene(&mut self, index: usize, name: &str) {
        let Some(scenes) = self.scenes.as_mut() else {
            return;
        };
        let Some(mut copy) = scenes.get(index).cloned() else {
            return;
        };
        // A scene takes any name.
        let _ = copy.set(&scene::NAME, Some(name.to_string()));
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

    /// A song read from its part of a set file, an empty one where the file gives nothing, refusing what is no song.
    pub fn from_data(data: &Data, set: &dyn KnownNames) -> Result<Song, InvalidValue> {
        let data = if data.is_null() { Data::Map(Vec::new()) } else { data.clone() };
        if !matches!(data, Data::Map(_)) {
            return Err(InvalidValue::new(named(
                errors::ERR_NOT_A_SONG,
                &[(fill::VALUE, (&data).into())],
            )));
        }
        let data = passed_over(&data, &|name| {
            in_table(SONG, name)
                || [SetSectionWords::DRAWS, SetSectionWords::TRACKS, SetSectionWords::SCENES]
                    .contains(&name)
        });
        let names = SongKnownNames { set, tracks: track_names_in(&data) };
        let mut settings = Holder::read(SONG, &data, Some(&names), &[]);
        settings.put(
            SongWords::VISUALIZER,
            sensible_visualizer(settings.get(SongWords::VISUALIZER).cloned()),
        );
        let (genre, subgenre) =
            sensible_style(settings.get(SongWords::GENRE), settings.get(SongWords::SUBGENRE));
        settings.put(SongWords::GENRE, genre.map(Data::text));
        settings.put(SongWords::SUBGENRE, subgenre.map(Data::text));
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
        Ok(Song { settings, draws, tracks, scenes })
    }

    fn stored_value(&self, name: &str) -> Option<&Data> {
        self.settings.get(name)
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
        self.tracks.as_mut().is_some_and(|tracks| move_named(tracks, place, offset))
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

    pub fn scenes(&self) -> &[Scene] {
        self.scenes.as_deref().unwrap_or(&[])
    }

    pub fn to_data(&self) -> Data {
        let mut pairs = self.settings.written_without(&self.names_at_default());
        if let Some(draws) = self.draws.as_ref().filter(|draws| !draws.is_empty()) {
            pairs.push((
                Data::text(SetSectionWords::DRAWS),
                Data::Map(
                    draws.iter().map(|(name, draw)| (Data::text(name), draw.to_data())).collect(),
                ),
            ));
        }
        if let Some(tracks) = self.tracks.as_ref().filter(|tracks| !tracks.is_empty()) {
            pairs.push((
                Data::text(SetSectionWords::TRACKS),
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
                Data::text(SetSectionWords::SCENES),
                Data::List(scenes.iter().map(Scene::to_data).collect()),
            ));
        }
        Data::Map(pairs)
    }
}

/// A song's draws, each by its name, refusing a draw whose name is none of the draws'.
fn draws_from_data(draws: &Data) -> Result<Vec<(String, Draw)>, InvalidValue> {
    let mut read = Vec::new();
    for (name, draw) in draws.as_map().unwrap_or(&[]) {
        let is_a_draw = name.as_str().is_some_and(|name| DRAW_NAMES.contains(&name));
        if !is_a_draw {
            let names = DRAW_NAMES.join(messages::MSG_LIST_JOIN);
            return Err(InvalidValue::new(named(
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
) -> Result<Vec<(String, Track)>, InvalidValue> {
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
    if instrument.kind() != InstrumentKind::OTHER_TRACK {
        return true;
    }
    let other = instrument.other_track().unwrap_or_default();
    lookup(tracks, other)
        .is_some_and(|held| held.own_instrument().kind() != InstrumentKind::OTHER_TRACK)
}

impl Song {
    /// The song's tempo in beats a minute; None where the file leaves it out.
    pub fn own_tempo(&self) -> Option<Rational> {
        self.stored_value(SongWords::TEMPO).and_then(|value| number(value).ok())
    }

    /// The tempo the song plays at: its own, else the default.
    pub fn tempo(&self) -> Rational {
        self.own_tempo().unwrap_or(Rational::whole(i128::from(defaults::DEFAULT_TEMPO)))
    }

    pub fn set_tempo(&mut self, tempo: Option<Rational>) -> Result<(), Refusal> {
        self.put(SongWords::TEMPO, Data::optional_exact(tempo))
    }

    /// The time signature as the file writes it; None where the file leaves it out.
    pub fn own_time_signature(&self) -> Option<String> {
        self.text(SongWords::TIME_SIGNATURE)
    }

    pub fn set_time_signature(&mut self, signature: Option<String>) -> Result<(), Refusal> {
        self.put(SongWords::TIME_SIGNATURE, Data::optional_text(signature))
    }

    /// How far the pattern editor's cursor moves after a note is entered, as a fraction's text; None for one step, or
    /// where the file writes a whole number.
    pub fn entry_size(&self) -> Option<String> {
        self.stored_value(SongWords::ENTRY_SIZE).and_then(Data::as_str).map(str::to_string)
    }

    /// How far the pattern editor's cursor moves after a note is entered, however the file writes it; None for one step.
    pub fn entry_length(&self) -> Option<Rational> {
        let written = self.stored_value(SongWords::ENTRY_SIZE)?;
        written_length(written, Rational::whole(i128::from(limits::MAX_STEP_SIZE))).ok()
    }

    pub fn set_entry_size(&mut self, size: Option<String>) -> Result<(), Refusal> {
        self.put(SongWords::ENTRY_SIZE, Data::optional_text(size))
    }

    pub fn set_scale(&mut self, scale: Option<String>) -> Result<(), Refusal> {
        self.put(SongWords::SCALE, Data::optional_text(scale))
    }

    /// The song's groove by name; None where the file leaves it out.
    pub fn own_groove(&self) -> Option<String> {
        self.text(SongWords::GROOVE)
    }

    /// The groove the song plays with: its own, else no groove.
    pub fn groove(&self) -> String {
        self.own_groove().unwrap_or_else(|| defaults::DEFAULT_GROOVE.to_string())
    }

    pub fn set_groove(&mut self, groove: Option<String>) -> Result<(), Refusal> {
        self.put(SongWords::GROOVE, Data::optional_text(groove))
    }

    /// Follows a rename through the song: its preview instrument, its scale and its groove, then its tracks and its scenes.
    pub(crate) fn follow_rename(&mut self, rename: &Rename<'_>) {
        if rename.is_in(SetSectionWords::TRACKS) {
            self.settings.follow_rename(SongWords::PREVIEW_INSTRUMENT, rename);
        }
        if rename.is_in(SetSectionWords::SCALES) {
            self.settings.follow_rename(SongWords::SCALE, rename);
        }
        if rename.is_in(SetSectionWords::GROOVES) {
            self.settings.follow_rename(SongWords::GROOVE, rename);
        }
        for (_, track) in self.tracks.iter_mut().flatten() {
            track.follow_rename(rename);
        }
        for scene in self.scenes.iter_mut().flatten() {
            scene.follow_rename(rename);
        }
    }

    /// Takes a generator or a chain out of every list of generators of the song: its tracks', its scenes' and its clips'.
    pub(crate) fn forget_generator(&mut self, name: &str) {
        for (_, track) in self.tracks.iter_mut().flatten() {
            track.forget_generator(name);
        }
        for scene in self.scenes.iter_mut().flatten() {
            scene.forget_generator(name);
        }
    }

    /// Gives each clip patterns of its own, reading the scenes from the top and each scene's tracks in the file's order.
    pub(crate) fn fracture_clips(&mut self, fracturing: &mut PatternCopies) {
        let tracks: Vec<String> = self.tracks().iter().map(|(name, _)| name.clone()).collect();
        for scene in self.scenes.iter_mut().flatten() {
            for track in &tracks {
                if let Some(clip) = scene.clip_slot_mut(track) {
                    fracturing.give_own_patterns(clip);
                }
            }
        }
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
        self.settings.forget_name(SongWords::PREVIEW_INSTRUMENT, name);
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
            .filter(|(_, track)| track.own_instrument().other_track() == Some(name));
        let Some((heir, heirs_track)) = users.next() else {
            return;
        };
        heirs_track.set_instrument(instrument);
        let heir = heir.clone();
        for (_, track) in users {
            // The heir is a track of the song, which an instrument may play through.
            let _ = track.instrument_mut().set_track(Some(heir.clone()));
        }
    }

    /// Renames a track, keeping its place: its clips in every scene keep their places under the new name, and every
    /// setting of the song that names it follows.
    pub fn rename_track(&mut self, old: &str, new: &str) {
        if let Some(tracks) = self.tracks.as_mut() {
            rename_named(tracks, old, new);
        }
        for scene in self.scenes.iter_mut().flatten() {
            scene.rename_clip_track(old, new);
        }
        let rename = Rename { section: SetSectionWords::TRACKS, old, new };
        self.follow_rename(&rename);
    }

    /// Whether the song plays with one of the set's grooves, by its name.
    pub fn names_groove(&self, name: &str) -> bool {
        self.groove() == name
    }

    /// Whether the song plays in one of the set's scales, by its name.
    pub fn names_scale(&self, name: &str) -> bool {
        self.scale_name().as_deref() == Some(name)
    }

    pub fn genre(&self) -> Option<String> {
        self.text(SongWords::GENRE)
    }

    /// Stores the genre, as the program writes it, or nothing where it names no known genre; the subgenre stays only
    /// where it belongs to the genre, and a genre written as a subgenre's mashup becomes the mashup genre and that
    /// subgenre.
    pub fn set_genre(&mut self, genre: Option<String>) -> Result<(), Refusal> {
        let subgenre = self.subgenre();
        self.put_style(genre, subgenre);
        Ok(())
    }

    pub fn subgenre(&self) -> Option<String> {
        self.text(SongWords::SUBGENRE)
    }

    /// Stores the subgenre, as the program writes it, or nothing where the genre has no such subgenre.
    pub fn set_subgenre(&mut self, subgenre: Option<String>) -> Result<(), Refusal> {
        let genre = self.genre();
        self.put_style(genre, subgenre);
        Ok(())
    }

    fn put_style(&mut self, genre: Option<String>, subgenre: Option<String>) {
        let genre = genre.map(Data::Text);
        let subgenre = subgenre.map(Data::Text);
        let (genre, subgenre) = sensible_style(genre.as_ref(), subgenre.as_ref());
        self.settings.put(SongWords::GENRE, genre.map(Data::text));
        self.settings.put(SongWords::SUBGENRE, subgenre.map(Data::text));
    }

    /// When a clip launched during play starts; None where the file leaves it out.
    pub fn own_live_responsiveness(&self) -> Option<String> {
        self.text(SongWords::LIVE_RESPONSIVENESS)
    }

    /// When a clip launched during play starts: the song's own choice, else at the next bar.
    pub fn live_responsiveness(&self) -> String {
        self.own_live_responsiveness()
            .unwrap_or_else(|| defaults::DEFAULT_LIVE_RESPONSIVENESS.to_string())
    }

    pub fn set_live_responsiveness(&mut self, response: Option<String>) -> Result<(), Refusal> {
        self.put(SongWords::LIVE_RESPONSIVENESS, Data::optional_text(response))
    }

    /// The visualizer Arrange shows for the song; None where the set's is shown.
    pub fn visualizer(&self) -> Option<String> {
        self.text(SongWords::VISUALIZER)
    }

    /// Stores a visualizer by its name, or nothing where the name is not a visualizer's.
    pub fn set_visualizer(&mut self, visualizer: Option<String>) -> Result<(), Refusal> {
        let known = sensible_visualizer(Data::optional_text(visualizer));
        self.put(SongWords::VISUALIZER, known)
    }

    /// The track whose instrument plays the notes a page previews; None where the page chooses.
    pub fn preview_instrument(&self) -> Option<String> {
        self.text(SongWords::PREVIEW_INSTRUMENT)
    }

    pub fn set_preview_instrument(&mut self, track: Option<String>) -> Result<(), Refusal> {
        self.put(SongWords::PREVIEW_INSTRUMENT, Data::optional_text(track))
    }

    /// The song's mixers, handed over whole until the mixers are objects of their own.
    pub fn mixers(&self) -> Option<&Data> {
        self.stored_value(SongWords::MIXERS)
    }

    pub fn set_mixers(&mut self, mixers: Option<Data>) -> Result<(), Refusal> {
        self.put(SongWords::MIXERS, mixers)
    }

    /// The song's master mixer, handed over whole until the mixers are objects of their own.
    pub fn master(&self) -> Option<&Data> {
        self.stored_value(SongWords::MASTER)
    }

    pub fn set_master(&mut self, master: Option<Data>) -> Result<(), Refusal> {
        self.put(SongWords::MASTER, master)
    }

    fn text(&self, name: &str) -> Option<String> {
        self.stored_value(name).and_then(Data::as_text)
    }

    fn put(&mut self, name: &str, value: Option<Data>) -> Result<(), Refusal> {
        self.settings.put_checked(name, value).map_err(Refusal::from)
    }

    pub fn time_signature(&self) -> TimeSignature {
        let written = self
            .stored_value(SongWords::TIME_SIGNATURE)
            .cloned()
            .unwrap_or(Data::text(defaults::DEFAULT_TIME_SIGNATURE));
        time_signature(&written).unwrap_or(TimeSignature::COMMON)
    }

    pub fn scale_name(&self) -> Option<String> {
        self.stored_value(SongWords::SCALE).and_then(Data::as_text)
    }

    pub fn track(&self, name: &str) -> Option<&Track> {
        self.tracks().iter().find(|(found, _)| found == name).map(|(_, track)| track)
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
                instrument.kind() == InstrumentKind::BUILT_IN
                    || instrument.played_device().is_some()
            })
        })
    }

    /// What a step with no velocity typed plays at on a track: the track's own, else its instrument's, else the loudest.
    pub fn default_velocity_of(&self, track: &Track) -> i64 {
        if let Some(own) = track.default_velocity() {
            return own;
        }
        self.instrument_of(track)
            .and_then(Instrument::default_velocity)
            .unwrap_or(defaults::DEFAULT_VELOCITY)
    }

    /// What an accented step adds on a track: the track's accent on top of its instrument's.
    pub fn accent_of(&self, track: &Track) -> i64 {
        let of_instrument = self
            .instrument_of(track)
            .map(Instrument::accent)
            .unwrap_or(defaults::DEFAULT_INSTRUMENT_ACCENT);
        track.accent() + of_instrument
    }

    /// The instrument a track plays through: its own, or another track's.
    pub fn instrument_of<'a>(&'a self, track: &'a Track) -> Option<&'a Instrument> {
        let own = track.own_instrument();
        match own.other_track() {
            Some(other) => self.track(other).map(Track::own_instrument),
            None => Some(own),
        }
    }

    /// The song's instruments, by track, without the tracks that play through another's.
    pub fn sounding_instruments(&self) -> Vec<(&str, &Instrument)> {
        let mut found = Vec::new();
        for (name, track) in self.tracks() {
            let instrument = track.own_instrument();
            if instrument.kind() != InstrumentKind::OTHER_TRACK {
                found.push((name.as_str(), instrument));
            }
        }
        found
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

    /// A track's own instrument, by the track's name, to change.
    pub fn own_instrument_mut(&mut self, track: &str) -> Option<&mut Instrument> {
        Some(self.track_mut(track)?.instrument_mut())
    }

    /// The track whose instrument a track plays through, itself or another.
    pub fn instrument_owner<'a>(&'a self, track: &'a str) -> Option<&'a str> {
        let own = self.track(track)?.own_instrument();
        Some(own.other_track().unwrap_or(track))
    }

    /// The instrument that a track, by its name, plays through.
    pub fn track_instrument<'a>(&'a self, track: &str) -> Option<&'a Instrument> {
        self.instrument_of(self.track(track)?)
    }
}

/// Every field of the song, in the order the enum lists them.
const EVERY_FIELD: [SongField; 10] = [
    SongField::EntrySize,
    SongField::Genre,
    SongField::Groove,
    SongField::LiveResponsiveness,
    SongField::PreviewInstrument,
    SongField::Scale,
    SongField::Subgenre,
    SongField::Tempo,
    SongField::TimeSignature,
    SongField::Visualizer,
];

/// A typed key for each of the song's settings that a page shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SongField {
    EntrySize,
    Genre,
    Groove,
    LiveResponsiveness,
    PreviewInstrument,
    Scale,
    Subgenre,
    Tempo,
    TimeSignature,
    Visualizer,
}

impl SongField {
    /// The setting's value through the song's own getters and setter.
    pub fn value(self) -> ValueAccess<Song> {
        match self {
            SongField::EntrySize => ValueAccess::held(Song::entry_size, Song::set_entry_size),
            SongField::Genre => ValueAccess::held(Song::genre, Song::set_genre),
            SongField::Groove => ValueAccess::of(Song::own_groove, Song::set_groove, Song::groove),
            SongField::LiveResponsiveness => ValueAccess::of(
                Song::own_live_responsiveness,
                Song::set_live_responsiveness,
                Song::live_responsiveness,
            ),
            SongField::PreviewInstrument => {
                ValueAccess::held(Song::preview_instrument, Song::set_preview_instrument)
            }
            SongField::Scale => ValueAccess::held(Song::scale_name, Song::set_scale),
            SongField::Subgenre => ValueAccess::held(Song::subgenre, Song::set_subgenre),
            SongField::Tempo => ValueAccess::of(Song::own_tempo, Song::set_tempo, Song::tempo),
            SongField::TimeSignature => {
                ValueAccess::held(Song::own_time_signature, Song::set_time_signature)
            }
            SongField::Visualizer => ValueAccess::held(Song::visualizer, Song::set_visualizer),
        }
    }

    /// What the schema says of the setting: its kind, its limits and its choices.
    pub fn described(self) -> &'static Described {
        let name = self.file_name();
        let found = SONG.iter().find(|setting| setting.name == name);
        found.map_or(&TEXT_DESCRIBED, |setting| &setting.described)
    }

    fn file_name(self) -> &'static str {
        match self {
            SongField::EntrySize => SongWords::ENTRY_SIZE,
            SongField::Genre => SongWords::GENRE,
            SongField::Groove => SongWords::GROOVE,
            SongField::LiveResponsiveness => SongWords::LIVE_RESPONSIVENESS,
            SongField::PreviewInstrument => SongWords::PREVIEW_INSTRUMENT,
            SongField::Scale => SongWords::SCALE,
            SongField::Subgenre => SongWords::SUBGENRE,
            SongField::Tempo => SongWords::TEMPO,
            SongField::TimeSignature => SongWords::TIME_SIGNATURE,
            SongField::Visualizer => SongWords::VISUALIZER,
        }
    }
}

impl Song {
    /// A copy holding only the song's own settings, none of its draws, tracks or scenes, for working out what its
    /// settings play: no setting's default depends on what it holds.
    pub fn with_settings_only(&self) -> Song {
        Song { settings: self.settings.clone(), draws: None, tracks: None, scenes: None }
    }

    /// The names in the file of the settings held at the value the object plays with them left out, judged on a copy of
    /// its settings alone, whose defaults its children do not change.
    fn names_at_default(&self) -> Vec<&'static str> {
        let settings_only = self.with_settings_only();
        EVERY_FIELD
            .iter()
            .filter(|field| field.value().is_at_default(&settings_only))
            .map(|field| field.file_name())
            .collect()
    }
}
