// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song and its parts as a set stores them: the song's settings, its draws and tracks by name, and its scenes in order, each scene's clips by track.

use llamatron_names::file_format::{
    ClipSlotSetting, DrawSetting, FileLayout, InstrumentKind, SceneSetting, Section, SongSetting,
    TrackSetting, DRAW_NAMES, GENERATOR_ENABLED, VISUALIZER_NAMES,
};
use llamatron_names::pairs::lookup;
use llamatron_names::{file_format, fill, problem_keys, spec, test_names};
use llamatron_strings::{errors, messages, named};

use crate::file::data::Data;
use crate::file::layout::OBJECT_SCENE_TRACKS;
use crate::objects::holder::{in_table, passed_over, Holder};
use crate::objects::instrument::Instrument;
use crate::objects::named::generator_setting_table;
use crate::objects::track_kind::TrackKind;
use crate::schema::tables::generator_registry::GENERATOR_REGISTRY;
use crate::schema::tables::genres::{GENRES, MASHUP, MASHUP_SUFFIX, SUBGENRES};
use crate::schema::tables::settings::{CLIP_SLOT, DRAW, SCENE, SONG, TRACK};
use crate::schema::tables::{defaults, limits};
use crate::schema::validation::{time_signature, Context, InvalidValue};
use crate::values::time_signature::TimeSignature;

/// The names a song's settings may name: the set's, and the song's own tracks once read.
pub struct Names<'a> {
    pub set: &'a dyn Context,
    pub tracks: Vec<String>,
}

/// Refuse a track whose Lowest octave is above its Highest, once each is checked on its own.
fn checked_octave_order(settings: &Holder) -> Result<(), InvalidValue> {
    let octave =
        |name: &str, default: i64| settings.get(name).and_then(Data::as_i64).unwrap_or(default);
    let lowest = octave(TrackSetting::LOWEST_OCTAVE, limits::MIN_OCTAVE);
    let highest = octave(TrackSetting::HIGHEST_OCTAVE, limits::MAX_OCTAVE);
    if lowest > highest {
        return Err(InvalidValue::new(named(
            errors::ERR_OCTAVE_RANGE_BACKWARDS,
            &[
                (spec::LOWEST, lowest.into()),
                (spec::HIGHEST, highest.into()),
            ],
        )));
    }
    Ok(())
}

/// Refuse a draw whose lowest value is above its highest, or with a slot outside them.
fn checked_draw_range(settings: &Holder) -> Result<(), InvalidValue> {
    let value =
        |name: &str, default: i64| settings.get(name).and_then(Data::as_i64).unwrap_or(default);
    let lowest = value(DrawSetting::VALUE_MIN, limits::MIN_DRAW_VALUE);
    let highest = value(DrawSetting::VALUE_MAX, limits::MAX_DRAW_VALUE);
    if lowest > highest {
        return Err(InvalidValue::new(named(
            errors::ERR_DRAW_VALUES_OUT_OF_ORDER,
            &[
                (spec::LOWEST, lowest.into()),
                (spec::HIGHEST, highest.into()),
            ],
        )));
    }
    let slots = settings
        .get(DrawSetting::SLOTS)
        .and_then(Data::as_list)
        .unwrap_or(&[]);
    for slot in slots.iter().filter(|slot| !slot.is_null()) {
        let within = slot
            .as_whole()
            .is_some_and(|slot| (lowest as i128..=highest as i128).contains(&slot));
        if !within {
            let message = named(
                errors::ERR_DRAW_SLOT_OUT_OF_RANGE,
                &[
                    (spec::LOWEST, lowest.into()),
                    (spec::HIGHEST, highest.into()),
                    (file_format::StatementPart::VALUE, slot.into()),
                ],
            );
            return Err(InvalidValue::new(message));
        }
    }
    Ok(())
}

/// The fewest repeats a morph needs: its first pass all the clip's own pattern and its last all the target.
pub const MIN_MORPH_REPEAT: i64 = 2;

/// Refuse a morph without both its settings, or without enough repeats to go from the pattern to its target.
fn checked_morph(settings: &Holder) -> Result<(), InvalidValue> {
    let written = |name: &str| settings.get(name).is_some_and(|value| !value.is_null());
    let morphs = written(ClipSlotSetting::MORPH_TO);
    if morphs != written(ClipSlotSetting::MORPH_STYLE) {
        return Err(InvalidValue::new(errors::ERR_MORPH_NEEDS_BOTH.to_string()));
    }
    let repeat = settings
        .get(ClipSlotSetting::REPEAT)
        .and_then(Data::as_whole)
        .map_or(defaults::DEFAULT_REPEAT, |repeat| repeat as i64);
    if morphs && repeat < MIN_MORPH_REPEAT {
        return Err(InvalidValue::new(named(
            errors::ERR_MORPH_TOO_FEW_REPEATS,
            &[(spec::LOWEST, MIN_MORPH_REPEAT.into())],
        )));
    }
    Ok(())
}

impl Context for Names<'_> {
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

/// A visualizer setting made sensible: a mode's name as it is, anything else nothing.
pub fn sensible_visualizer(value: Option<Data>) -> Option<Data> {
    value.filter(|value| {
        value
            .as_str()
            .is_some_and(|name| VISUALIZER_NAMES.contains(&name))
    })
}

/// Whether a built-in generator's settings switch it on.
pub fn is_switched_on(settings: &Data) -> bool {
    settings.get(GENERATOR_ENABLED).is_some_and(Data::is_true)
}

/// A file's built-in generators with each kind's unknown settings passed over, as reading the set's list does.
fn built_ins_passed_over(data: &Data, name: &str) -> Data {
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
            match (
                built_in,
                kind.as_str().and_then(generator_setting_table),
                &settings,
            ) {
                (true, Some(table), Data::Map(_)) => (
                    kind,
                    passed_over(&settings, &|setting| in_table(table, setting)),
                ),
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
        let data = if data.is_null() {
            Data::Map(Vec::new())
        } else {
            data.clone()
        };
        if !matches!(data, Data::Map(_)) {
            return Err(InvalidValue::new(named(
                errors::ERR_DRAW_EXPECTED_SETTINGS,
                &[(spec::DATA, (&data).into())],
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
        let settings = Holder::read(DRAW, &without_blanks, None, &[])?;
        checked_draw_range(&settings)?;
        Ok(Draw { settings })
    }

    pub fn stored_value(&self, name: &str) -> Option<&Data> {
        self.settings.get(name)
    }

    pub fn to_data(&self) -> Data {
        self.settings.to_data()
    }
}

/// A track's settings and its instrument.
#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    settings: Holder,
    instrument: Instrument,
}

impl Track {
    pub fn from_data(data: &Data, names: &dyn Context) -> Result<Track, InvalidValue> {
        let data = if data.is_null() {
            Data::Map(Vec::new())
        } else {
            data.clone()
        };
        if !matches!(data, Data::Map(_)) {
            return Err(InvalidValue::new(named(
                errors::ERR_TRACK_EXPECTED_SETTINGS,
                &[(spec::DATA, (&data).into())],
            )));
        }
        let instrument = match data.get(TrackSetting::INSTRUMENT) {
            None | Some(Data::Null) => Instrument::off(),
            Some(held) => Instrument::from_data(held)?,
        };
        let data = passed_over(&data, &|name| in_table(TRACK, name));
        let data = built_ins_passed_over(&data, TrackSetting::BUILT_IN);
        let settings = Holder::read(TRACK, &data, Some(names), &[])?;
        checked_octave_order(&settings)?;
        Ok(Track {
            settings,
            instrument,
        })
    }

    /// The track's instrument, which may play through another track's.
    pub fn own_instrument(&self) -> &Instrument {
        &self.instrument
    }

    pub fn kind(&self) -> TrackKind {
        let drum = self.settings.is_true(TrackSetting::DRUM);
        TrackKind::of(drum, self.settings.is_true(TrackSetting::KIT))
    }

    /// Whether it plays drums: one drum, or a kit.
    pub fn is_drum(&self) -> bool {
        self.kind().is_drum()
    }

    pub fn stored_value(&self, name: &str) -> Option<&Data> {
        self.settings.get(name)
    }

    /// Write one of its settings as a file holds it, or take it out with None.
    pub fn set_written(&mut self, name: &str, value: Option<Data>) {
        self.settings.put(name, value);
    }

    /// The settings the file writes, and the instrument last, unless it is off with nothing else set.
    pub fn to_data(&self) -> Data {
        let mut pairs = self.settings.written();
        if self.instrument != Instrument::off() {
            let instrument = self.instrument.to_data();
            pairs.push((Data::text(TrackSetting::INSTRUMENT), instrument));
        }
        Data::Map(pairs)
    }
}

/// What a track plays in a scene.
#[derive(Clone, Debug, PartialEq)]
pub struct ClipSlot {
    settings: Holder,
}

impl ClipSlot {
    pub fn from_data(
        data: &Data,
        names: &dyn Context,
        track: &str,
    ) -> Result<ClipSlot, InvalidValue> {
        if !matches!(data, Data::Map(_)) {
            return Err(InvalidValue::new(named(
                errors::ERR_CLIP_SLOT_EXPECTED_SETTINGS,
                &[(spec::DATA, data.into())],
            )));
        }
        let mut data = built_ins_passed_over(
            &passed_over(data, &|name| {
                in_table(CLIP_SLOT, name) || name == ClipSlotSetting::PATTERN
            }),
            ClipSlotSetting::BUILT_IN,
        );
        // One pattern, as a file names it, is read as a list of one.
        if let Some(pattern) = data.get(ClipSlotSetting::PATTERN).cloned() {
            if data.get(ClipSlotSetting::PATTERNS).is_some() {
                return Err(InvalidValue::new(
                    errors::ERR_PATTERN_AND_PATTERNS.to_string(),
                ));
            }
            data = Data::Map(
                data.as_map()
                    .unwrap_or(&[])
                    .iter()
                    .map(|(key, value)| {
                        if key.as_str() == Some(ClipSlotSetting::PATTERN) {
                            (
                                Data::text(ClipSlotSetting::PATTERNS),
                                Data::List(vec![pattern.clone()]),
                            )
                        } else {
                            (key.clone(), value.clone())
                        }
                    })
                    .collect(),
            );
        }
        let settings = Holder::read(CLIP_SLOT, &data, Some(names), &[])?;
        if settings
            .get(ClipSlotSetting::GRAB_TRACK)
            .and_then(Data::as_str)
            == Some(track)
        {
            return Err(InvalidValue::new(errors::ERR_GRABS_ITSELF.to_string()));
        }
        if settings.get(ClipSlotSetting::PATTERNS).is_none() {
            return Err(InvalidValue::new(errors::ERR_NEEDS_PATTERN.to_string()));
        }
        checked_morph(&settings)?;
        Ok(ClipSlot { settings })
    }

    pub fn stored_value(&self, name: &str) -> Option<&Data> {
        self.settings.get(name)
    }

    /// Write one of its settings as a file holds it, or take it out with None.
    pub fn set_written(&mut self, name: &str, value: Option<Data>) {
        self.settings.put(name, value);
    }

    /// The clip as a file holds it: one pattern named as pattern, several listed as patterns.
    pub fn to_data(&self) -> Data {
        let pairs = self
            .settings
            .written()
            .into_iter()
            .map(|(key, value)| match (&value, key.as_str()) {
                (Data::List(items), Some(ClipSlotSetting::PATTERNS)) if items.len() == 1 => {
                    (Data::text(ClipSlotSetting::PATTERN), items[0].clone())
                }
                _ => (key, value),
            })
            .collect();
        Data::Map(pairs)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    settings: Holder,
    clip_slots: Option<Vec<(String, ClipSlot)>>,
}

impl Scene {
    pub fn from_data(data: &Data, names: &dyn Context) -> Result<Scene, InvalidValue> {
        if !matches!(data, Data::Map(_)) {
            return Err(InvalidValue::new(
                errors::ERR_SCENE_EXPECTED_SETTINGS.to_string(),
            ));
        }
        let data = passed_over(data, &|name| {
            in_table(SCENE, name) || name == OBJECT_SCENE_TRACKS
        });
        let settings = Holder::read(SCENE, &data, Some(names), &[])?;
        let mut clip_slots = None;
        if let Some(tracks) = data.get(OBJECT_SCENE_TRACKS) {
            let mut read = Vec::new();
            for (track, clip_slot) in tracks.as_map().unwrap_or(&[]) {
                let track = track.as_written();
                if !names.has_track(&track) {
                    return Err(InvalidValue::new(named(
                        errors::ERR_NO_SUCH_TRACK,
                        &[(fill::TRACK, track.as_str().into())],
                    )));
                }
                read.push((
                    track.clone(),
                    ClipSlot::from_data(clip_slot, names, &track)?,
                ));
            }
            clip_slots = Some(read);
        }
        Ok(Scene {
            settings,
            clip_slots,
        })
    }

    pub fn stored_value(&self, name: &str) -> Option<&Data> {
        self.settings.get(name)
    }

    /// Write one of its settings as a file holds it, or take it out with None.
    pub fn set_written(&mut self, name: &str, value: Option<Data>) {
        self.settings.put(name, value);
    }

    pub fn clip_slots(&self) -> &[(String, ClipSlot)] {
        self.clip_slots.as_deref().unwrap_or(&[])
    }

    pub fn to_data(&self) -> Data {
        let mut pairs = self.settings.written();
        if let Some(clip_slots) = &self.clip_slots {
            pairs.push((
                Data::text(OBJECT_SCENE_TRACKS),
                Data::Map(
                    clip_slots
                        .iter()
                        .map(|(track, clip)| (Data::text(track), clip.to_data()))
                        .collect(),
                ),
            ));
        }
        Data::Map(pairs)
    }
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
    choices
        .iter()
        .find(|choice| choice.to_lowercase() == wanted)
        .copied()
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
    let subgenre = known(
        subgenre_text.as_ref(),
        entry_for(SUBGENRES, genre).unwrap_or(&[]),
    );
    (genre, subgenre)
}

impl Song {
    /// Change one of the song's draws, AD to HD, as its settings' data, refusing values out of order and holding its slots
    /// within its values; the file names only the draws whose settings differ from the default, in their order.
    pub fn change_draw(
        &mut self,
        name: &str,
        change: impl FnOnce(&mut Vec<(Data, Data)>),
    ) -> Result<(), String> {
        let draws = self.draws.get_or_insert_with(Vec::new);
        let held = lookup(draws, name).map(|draw| draw.to_data());
        let mut pairs = held
            .and_then(|data| data.as_map().map(<[(Data, Data)]>::to_vec))
            .unwrap_or_default();
        change(&mut pairs);
        pairs.retain(|(_, value)| !value.is_null());
        let of = |pairs: &[(Data, Data)], key: &str| {
            pairs
                .iter()
                .find(|(found, _)| found.as_str() == Some(key))
                .and_then(|(_, value)| value.as_whole())
        };
        let lowest = of(&pairs, DrawSetting::VALUE_MIN).unwrap_or(limits::MIN_DRAW_VALUE as i128);
        let highest = of(&pairs, DrawSetting::VALUE_MAX).unwrap_or(limits::MAX_DRAW_VALUE as i128);
        if lowest > highest {
            return Err(named(
                errors::ERR_DRAW_VALUES_OUT_OF_ORDER,
                &[
                    (spec::LOWEST, (lowest as i64).into()),
                    (spec::HIGHEST, (highest as i64).into()),
                ],
            ));
        }
        let slots = pairs
            .iter_mut()
            .filter(|(key, _)| key.as_str() == Some(DrawSetting::SLOTS))
            .filter_map(|(_, value)| match value {
                Data::List(slots) => Some(slots),
                _ => None,
            });
        for slot in slots.flatten() {
            if let Some(number) = slot.as_whole() {
                *slot = Data::Whole(number.clamp(lowest, highest));
            }
        }
        let draw = Draw::from_data(&Data::Map(pairs.clone())).map_err(|problem| problem.message)?;
        draws.retain(|(found, _)| found != name);
        if !pairs.is_empty() {
            draws.push((name.to_string(), draw));
            draws.sort_by_key(|(found, _)| {
                DRAW_NAMES
                    .iter()
                    .position(|each| each == found)
                    .unwrap_or(usize::MAX)
            });
        }
        if draws.is_empty() {
            self.draws = None;
        }
        Ok(())
    }

    /// Write one of the song's own settings as a file holds it, or take it out with None.
    pub fn set_written(&mut self, name: &str, value: Option<Data>) {
        self.settings.put(name, value);
    }

    /// Write the song's genre and subgenre together, the subgenre kept only where it fits the genre.
    pub fn set_style(&mut self, genre: Option<&Data>, subgenre: Option<&Data>) {
        let (genre, subgenre) = sensible_style(genre, subgenre);
        self.settings.put(SongSetting::GENRE, genre.map(Data::text));
        self.settings
            .put(SongSetting::SUBGENRE, subgenre.map(Data::text));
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
        let clips = scene.clip_slots.as_mut()?;
        let place = clips.iter().position(|(found, _)| found == track)?;
        Some(clips.remove(place).1)
    }

    /// Put a clip in a cell, by its scene's place and its track, the scene's clips kept in the order of the song's tracks.
    pub fn put_clip(&mut self, index: usize, track: &str, clip: ClipSlot) {
        let order: Vec<String> = self
            .tracks
            .iter()
            .flatten()
            .map(|(name, _)| name.clone())
            .collect();
        let Some(scene) = self
            .scenes
            .as_mut()
            .and_then(|scenes| scenes.get_mut(index))
        else {
            return;
        };
        let clips = scene.clip_slots.get_or_insert_with(Vec::new);
        clips.retain(|(found, _)| found != track);
        let rank = |name: &str| {
            order
                .iter()
                .position(|each| each == name)
                .unwrap_or(usize::MAX)
        };
        let place = clips
            .iter()
            .position(|(found, _)| rank(found) > rank(track))
            .unwrap_or(clips.len());
        clips.insert(place, (track.to_string(), clip));
    }

    /// Write one of a track's settings, by the track's name.
    pub fn set_track_written(&mut self, track: &str, name: &str, value: Option<Data>) {
        if let Some((_, found)) = self
            .tracks
            .iter_mut()
            .flatten()
            .find(|(found, _)| found == track)
        {
            found.set_written(name, value);
        }
    }

    /// Write one of a scene's settings, by the scene's place.
    pub fn set_scene_written(&mut self, index: usize, name: &str, value: Option<Data>) {
        if let Some(scene) = self.scenes.iter_mut().flatten().nth(index) {
            scene.set_written(name, value);
        }
    }

    /// Write one of a clip's settings, by its scene's place and its track.
    pub fn set_clip_written(&mut self, index: usize, track: &str, name: &str, value: Option<Data>) {
        let Some(scene) = self.scenes.iter_mut().flatten().nth(index) else {
            return;
        };
        if let Some((_, clip)) = scene
            .clip_slots
            .iter_mut()
            .flatten()
            .find(|(found, _)| found == track)
        {
            clip.set_written(name, value);
        }
    }

    /// A song read from its part of a set file, an empty one where the file gives nothing, refusing what is no song.
    pub fn from_data(data: &Data, set: &dyn Context) -> Result<Song, InvalidValue> {
        let data = if data.is_null() {
            Data::Map(Vec::new())
        } else {
            data.clone()
        };
        if !matches!(data, Data::Map(_)) {
            return Err(InvalidValue::new(named(
                errors::ERR_NOT_A_SONG,
                &[(fill::VALUE, (&data).into())],
            )));
        }
        let data = passed_over(&data, &|name| {
            in_table(SONG, name)
                || [Section::DRAWS, Section::TRACKS, Section::SCENES].contains(&name)
        });
        let names = Names {
            set,
            tracks: track_names_in(&data),
        };
        let mut settings = Holder::read(SONG, &data, Some(&names), &[])?;
        settings.put(
            SongSetting::VISUALIZER,
            sensible_visualizer(settings.get(SongSetting::VISUALIZER).cloned()),
        );
        let (genre, subgenre) = sensible_style(
            settings.get(SongSetting::GENRE),
            settings.get(SongSetting::SUBGENRE),
        );
        settings.put(SongSetting::GENRE, genre.map(Data::text));
        settings.put(SongSetting::SUBGENRE, subgenre.map(Data::text));
        let draws = match data.get(Section::DRAWS) {
            None => None,
            Some(draws) => Some(draws_from_data(draws)?),
        };
        let tracks = match data.get(Section::TRACKS) {
            None => None,
            Some(tracks) => Some(tracks_from_data(tracks, &names)?),
        };
        let scenes = match data.get(Section::SCENES) {
            None => None,
            Some(scenes) => {
                let mut read = Vec::new();
                for scene in scenes.as_list().unwrap_or(&[]) {
                    read.push(Scene::from_data(scene, &names)?);
                }
                Some(read)
            }
        };
        Ok(Song {
            settings,
            draws,
            tracks,
            scenes,
        })
    }

    pub fn stored_value(&self, name: &str) -> Option<&Data> {
        self.settings.get(name)
    }

    pub fn tracks(&self) -> &[(String, Track)] {
        self.tracks.as_deref().unwrap_or(&[])
    }

    /// The tracks as Arrange shows them: the melodic tracks in the file's order, then the drum tracks in the file's order.
    /// The file keeps its own order, which the exports follow.
    pub fn shown_tracks(&self) -> Vec<&(String, Track)> {
        let (melodic, drums): (Vec<_>, Vec<_>) = self
            .tracks()
            .iter()
            .partition(|(_, track)| !track.is_drum());
        melodic.into_iter().chain(drums).collect()
    }

    /// How many of the tracks are melodic, the first group Arrange shows.
    pub fn melodic_count(&self) -> usize {
        self.tracks()
            .iter()
            .filter(|(_, track)| !track.is_drum())
            .count()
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
        let mut pairs = self.settings.written();
        if let Some(draws) = &self.draws {
            pairs.push((
                Data::text(Section::DRAWS),
                Data::Map(
                    draws
                        .iter()
                        .map(|(name, draw)| (Data::text(name), draw.to_data()))
                        .collect(),
                ),
            ));
        }
        if let Some(tracks) = &self.tracks {
            pairs.push((
                Data::text(Section::TRACKS),
                Data::Map(
                    tracks
                        .iter()
                        .map(|(name, track)| (Data::text(name), track.to_data()))
                        .collect(),
                ),
            ));
        }
        if let Some(scenes) = &self.scenes {
            pairs.push((
                Data::text(Section::SCENES),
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
    let tracks = song.get(Section::TRACKS).and_then(Data::as_map);
    tracks
        .unwrap_or(&[])
        .iter()
        .map(|(name, _)| name.as_written())
        .collect()
}

/// A song's tracks, each by its name.
fn tracks_from_data(
    tracks: &Data,
    names: &Names<'_>,
) -> Result<Vec<(String, Track)>, InvalidValue> {
    let pairs = tracks.as_map().unwrap_or(&[]);
    let mut read = Vec::new();
    for (name, track) in pairs {
        read.push((name.as_written(), Track::from_data(track, names)?));
    }
    for (_, track) in &read {
        checked_other_track(track, &read)?;
    }
    Ok(read)
}

/// Refuse an instrument used from a track that the song does not have, or that uses another's itself.
fn checked_other_track(track: &Track, tracks: &[(String, Track)]) -> Result<(), InvalidValue> {
    let instrument = track.own_instrument();
    if instrument.kind() != InstrumentKind::OTHER_TRACK {
        return Ok(());
    }
    let other = instrument.other_track().unwrap_or_default();
    let has_one = lookup(tracks, other)
        .is_some_and(|held| held.own_instrument().kind() != InstrumentKind::OTHER_TRACK);
    if has_one {
        return Ok(());
    }
    Err(InvalidValue::new(named(
        errors::ERR_NO_INSTRUMENT_ON_TRACK,
        &[(fill::NAME, other.into())],
    )))
}

impl Song {
    pub fn tempo(&self) -> Data {
        self.stored_value(SongSetting::TEMPO)
            .cloned()
            .unwrap_or(Data::whole(defaults::DEFAULT_TEMPO))
    }

    pub fn time_signature(&self) -> TimeSignature {
        let written = self
            .stored_value(SongSetting::TIME_SIGNATURE)
            .cloned()
            .unwrap_or(Data::text(defaults::DEFAULT_TIME_SIGNATURE));
        time_signature(&written).unwrap_or(TimeSignature::COMMON)
    }

    pub fn scale_name(&self) -> Option<String> {
        self.stored_value(SongSetting::SCALE)
            .and_then(Data::as_text)
    }

    pub fn track(&self, name: &str) -> Option<&Track> {
        self.tracks()
            .iter()
            .find(|(found, _)| found == name)
            .map(|(_, track)| track)
    }

    pub fn track_names(&self) -> Vec<&str> {
        self.tracks()
            .iter()
            .map(|(name, _)| name.as_str())
            .collect()
    }
}

impl Scene {
    pub fn repeat(&self) -> i64 {
        self.settings
            .whole_or(SceneSetting::REPEAT, defaults::DEFAULT_REPEAT)
    }

    pub fn scale_name(&self) -> Option<String> {
        self.stored_value(SceneSetting::SCALE)
            .and_then(Data::as_text)
    }

    pub fn name(&self) -> Option<String> {
        self.stored_value(SceneSetting::NAME)
            .and_then(Data::as_text)
    }

    /// The kind of section the scene is marked as (verse, chorus), or None when it is not marked.
    pub fn section_kind(&self) -> Option<String> {
        self.stored_value(SceneSetting::SECTION)
            .and_then(Data::as_text)
    }

    pub fn clip_slot(&self, track: &str) -> Option<&ClipSlot> {
        self.clip_slots()
            .iter()
            .find(|(found, _)| found == track)
            .map(|(_, clip)| clip)
    }

    pub fn track_names(&self) -> Vec<&str> {
        self.clip_slots()
            .iter()
            .map(|(name, _)| name.as_str())
            .collect()
    }

    pub fn every_clip_loops(&self) -> bool {
        !self.clip_slots().is_empty() && self.clip_slots().iter().all(|(_, clip)| clip.loops())
    }
}

impl ClipSlot {
    pub fn pattern_names(&self) -> Vec<String> {
        self.stored_value(ClipSlotSetting::PATTERNS)
            .and_then(Data::as_list)
            .unwrap_or(&[])
            .iter()
            .map(Data::as_written)
            .collect()
    }

    pub fn first_pattern_name(&self) -> String {
        self.pattern_names().into_iter().next().unwrap_or_default()
    }

    /// The chains the clip plays through, in order.
    pub fn chain_names(&self) -> Vec<String> {
        self.stored_value(ClipSlotSetting::CHAINS)
            .and_then(Data::as_list)
            .unwrap_or(&[])
            .iter()
            .map(Data::as_written)
            .collect()
    }

    /// The built-in generators the clip plays through on its track, in the order their tabs run, each its kind and
    /// its settings: of each kind the clip's own where it is switched on, otherwise the track's where that is.
    pub fn built_ins_played<'s>(&'s self, track: &'s Track) -> Vec<(&'static str, &'s Data)> {
        let mut kinds: Vec<_> = GENERATOR_REGISTRY
            .iter()
            .filter(|entry| entry.built_in_place.is_some())
            .collect();
        kinds.sort_by_key(|entry| entry.built_in_place);
        kinds
            .into_iter()
            .filter_map(|entry| self.built_in_played(track, entry.name))
            .collect()
    }

    /// The clip's own built-in generator of a kind where it is switched on, otherwise its track's where that is.
    fn built_in_played<'s>(
        &'s self,
        track: &'s Track,
        kind: &'static str,
    ) -> Option<(&'static str, &'s Data)> {
        [
            self.stored_value(ClipSlotSetting::BUILT_IN),
            track.stored_value(TrackSetting::BUILT_IN),
        ]
        .into_iter()
        .flatten()
        .filter_map(|built_ins| built_ins.get(kind))
        .find(|settings| is_switched_on(settings))
        .map(|settings| (kind, settings))
    }

    /// The clip's own name, else its one pattern's, else its first pattern's with a count of the others.
    pub fn display_name(&self) -> String {
        if let Some(name) = self
            .stored_value(ClipSlotSetting::NAME)
            .and_then(Data::as_text)
            .filter(|name| !name.is_empty())
        {
            return name;
        }
        let names = self.pattern_names();
        if names.len() == 1 {
            return names[0].clone();
        }
        named(
            llamatron_strings::marks::MSG_CLIP_PATTERNS_COUNTED,
            &[
                (FileLayout::NAME, names[0].as_str().into()),
                (test_names::MORE, ((names.len() - 1) as i64).into()),
            ],
        )
    }

    pub fn loops(&self) -> bool {
        self.stored_value(ClipSlotSetting::LOOP)
            .is_some_and(Data::is_truthy)
    }

    pub fn repeat(&self) -> i64 {
        self.settings
            .whole_or(ClipSlotSetting::REPEAT, defaults::DEFAULT_REPEAT)
    }

    pub fn direction(&self) -> Option<String> {
        self.stored_value(ClipSlotSetting::DIRECTION)
            .and_then(Data::as_text)
    }

    pub fn scale_name(&self) -> Option<String> {
        self.stored_value(ClipSlotSetting::SCALE)
            .and_then(Data::as_text)
    }

    pub fn pattern_order(&self) -> Option<String> {
        self.stored_value(ClipSlotSetting::PATTERN_ORDER)
            .and_then(Data::as_text)
            .filter(|order| !order.is_empty())
    }
}

impl Track {
    pub fn transpose(&self) -> i64 {
        if self.is_drum() {
            return defaults::DEFAULT_TRANSPOSE;
        }
        self.settings
            .whole_or(TrackSetting::TRANSPOSE, defaults::DEFAULT_TRANSPOSE)
    }

    pub fn default_velocity(&self) -> Option<i64> {
        self.stored_value(TrackSetting::DEFAULT_VELOCITY)
            .and_then(Data::as_i64)
    }

    pub fn accent(&self) -> i64 {
        self.settings
            .whole_or(TrackSetting::ACCENT, defaults::DEFAULT_TRACK_ACCENT)
    }
}

impl Song {
    /// Whether the song plays in real time: whether any of its tracks plays through an instrument that can sound, one
    /// through FluidSynth or an outside MIDI device, or a built-in synth, whether or not the track has clips.
    pub fn plays_in_real_time(&self) -> bool {
        self.track_names()
            .iter()
            .filter_map(|name| self.track(name))
            .any(|track| {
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
        let tracks = self.tracks.as_mut()?;
        let (_, found) = tracks.iter_mut().find(|(name, _)| name == track)?;
        Some(&mut found.instrument)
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
