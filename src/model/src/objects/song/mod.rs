// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A song and its parts as a set stores them: the song's settings, each reached through its declaration
//! (`song.get(&TEMPO)`), its draws and tracks by name, and its scenes in order (each scene in `scene.rs`), each scene's
//! clips by track.

pub mod clip_patterns;
pub mod clipboard;
pub mod constants;
pub mod draw_settings;
pub mod endless_scenes;
#[rustfmt::skip]
pub(crate) mod genres;
mod grabs;
pub mod settings;
#[cfg(test)]
mod tests;

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout};
use llamatron_core::editing::listing::move_in_list;
use llamatron_core::editing::plain::AsPlain as _;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::{NearestValueError, ValueError};
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_math::rational::Rational;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::ActionTitle;
use llamatron_strings::utils::pairs::lookup;
use llamatron_strings::{errors, messages, midi_devices, named, names};
use llamatron_synthesis::mixers::{MixerChannel, MixerPlace};
use llamatron_synthesis::song_mixers;

pub use self::settings::{
    SongContext, DEFAULT_SONG_VELOCITY, DEFAULT_VELOCITY, DESCRIPTION, ENTRY_SIZE, GENRE, GROOVE,
    LIVE_RESPONSIVENESS, MASTER, MIXERS, PREVIEW_INSTRUMENT, SCALE, SUBGENRE, TEMPO,
    TIME_SIGNATURE, WIZARD,
};
use crate::addresses::scope::{EditScope, ReadScope};
use crate::commands::dialog::{Answer, Dialog};
use crate::commands::operation::{Change, Operation, Request, Target};
use crate::commands::outcome::{FocusAfter, Outcome, Status};
use crate::constants::problem_keys;
use crate::file::constants::file_format::{FileLayout, SetSectionWords, DRAW_NAMES};
use crate::kinds::checked::leave_out_unnamed;
use crate::objects::choices::sound_engine::SoundEngine;
use crate::objects::clip::ClipSlot;
use crate::objects::fluidsynth_tracks::fluidsynth_limit_text;
use crate::objects::fracturing::{CopiedClip, FracturePlan, FracturedClips, PatternCopies};
use crate::objects::generators::known_settings;
use crate::objects::generators::registry::GENERATOR_REGISTRY;
use crate::objects::ids::{SceneId, SongId, TrackId};
use crate::objects::instrument::{Instrument, DEVICE, SOUND_ENGINE, TRACK};
use crate::objects::midi_devices::MidiDevices;
use crate::objects::naming::{display_name, name_order, new_track_name};
use crate::objects::rename::Rename;
use crate::objects::scene::{self, Scene};
use crate::objects::song::draw_settings::{
    draw_layout, HIGHEST, LOWEST, MAX_DRAW_SLOTS, MIN_DRAW_SLOTS, SLOTS, STARTING_SLOTS,
};
use crate::objects::song::genres::{GENRES, MASHUP, MASHUP_SUFFIX, SUBGENRES};
use crate::objects::track::{self, Track};
use crate::objects::track_type::{TrackType, TRACK_TYPE};
use crate::schema::validation::{refused_unless, KnownNames};

/// The names a song's settings may name: the set's, and the song's own tracks once read.
pub(crate) struct SongKnownNames<'a> {
    pub(crate) set: &'a dyn KnownNames,
    pub(crate) tracks: Vec<TrackId>,
}

impl SongKnownNames<'_> {
    /// Refused where the song has no track of an id a clip is on.
    fn check_track(&self, track: TrackId) -> Result<(), NearestValueError> {
        refused_unless(self.has_track(track), errors::ERR_NO_SUCH_TRACK, || {
            vec![(fill::TRACK, (&track.to_data()).into())]
        })
    }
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
    fn has_track(&self, id: TrackId) -> bool {
        self.tracks.contains(&id)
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
    /// A draw read from its data: its lowest and highest values both left out where they cross, then each slot past
    /// them taking the nearer; refused where its data holds no settings.
    pub(crate) fn from_data(data: &Data) -> Result<Draw, NearestValueError> {
        if !data.is_null() && !matches!(data, Data::Map(_)) {
            return Err(NearestValueError::new(named(
                errors::ERR_DRAW_EXPECTED_SETTINGS,
                &[(fill::DATA, data.into())],
            )));
        }
        let mut draw = Draw { settings: Draw::settings_layout().settings_of(data) };
        if draw.get(&LOWEST) > draw.get(&HIGHEST) {
            draw.unset(&LOWEST);
            draw.unset(&HIGHEST);
        }
        draw.hold_slots_within_values()?;
        Ok(draw)
    }

    pub(crate) fn to_data(&self) -> Data {
        Data::Map(Draw::settings_layout().written(&self.settings))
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
        Draw::settings_layout().written(&self.settings).is_empty()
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

/// A song's settings, its draws by name, and its tracks and scenes in order, each with its hidden id; and its own id
/// while the program runs.
#[derive(Clone, Debug)]
pub struct Song {
    id: SongId,
    settings: Settings,
    draws: Option<Vec<(String, Draw)>>,
    tracks: Vec<Track>,
    scenes: Vec<Scene>,
}

/// Two songs are the same where a file writes them alike, whatever their ids.
impl PartialEq for Song {
    fn eq(&self, other: &Song) -> bool {
        let Song { id: _, settings, draws, tracks, scenes } = self;
        (settings, draws, tracks, scenes)
            == (&other.settings, &other.draws, &other.tracks, &other.scenes)
    }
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
    ) -> Result<(), ValueError> {
        let mut draw = self.draw(name);
        change(&mut draw)?;
        draw.hold_slots_within_values()?;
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
        let mut song = Song::empty();
        song.add_scene(0, first_scene);
        song
    }

    /// A new song of no tracks and no scenes, its settings left out.
    fn empty() -> Song {
        Song::from_settings(Settings::default())
    }

    /// A new song of these settings and no draws, tracks or scenes.
    fn from_settings(settings: Settings) -> Song {
        Song { id: SongId::new(), settings, draws: None, tracks: Vec::new(), scenes: Vec::new() }
    }

    /// Its id, which stays the same through a rename and in every undo step.
    pub fn id(&self) -> SongId {
        self.id
    }

    /// The song under an id of its own, as a copy of it is.
    pub(crate) fn with_new_id(&self) -> Song {
        Song { id: SongId::new(), ..self.clone() }
    }

    /// A new song of no tracks and no scenes, at a tempo; refused for a tempo a song does not take.
    pub(crate) fn at_tempo(tempo: i64) -> Result<Song, ValueError> {
        let mut song = Song::empty();
        song.set(&TEMPO, Some(Rational::whole(tempo.into())))?;
        Ok(song)
    }

    /// Adds a new track of no clips at its place, playing an instrument, under the lowest id no track has; its id.
    pub fn add_track(&mut self, track: &NewTrack<'_>, instrument: Instrument) -> TrackId {
        let id = self.free_track_id();
        let at = track.place.unwrap_or(self.tracks.len()).min(self.tracks.len());
        self.tracks.insert(at, Track::new(id, track.name, track.kind, instrument));
        id
    }

    /// The lowest id no track has.
    fn free_track_id(&self) -> TrackId {
        TrackId::first_free(self.tracks.iter().map(Track::id))
    }

    /// The lowest id no scene has.
    fn free_scene_id(&self) -> SceneId {
        SceneId::first_free(self.scenes.iter().map(Scene::id))
    }

    /// Puts a new scene of no clips at a place among the scenes, under a name and the lowest id no scene has; its id.
    pub fn add_scene(&mut self, index: usize, name: &str) -> SceneId {
        let id = self.free_scene_id();
        self.scenes.insert(index.min(self.scenes.len()), Scene::new(id, name));
        id
    }

    /// Puts a scene, its clips with it, at a place among the scenes, as a paste of a scene cut puts it back: under its
    /// own id while no scene has it, else the lowest id no scene has.
    pub fn insert_scene(&mut self, index: usize, scene: Scene) {
        let taken = self.scenes.iter().any(|each| each.id() == scene.id());
        let scene = if taken { scene.with_new_id(self.free_scene_id()) } else { scene };
        self.scenes.insert(index.min(self.scenes.len()), scene);
    }

    /// Puts a track at a place in the file's order, as a paste of a track cut puts it back: under its own id while no
    /// track has it, else the lowest id no track has; its id. A track whose MIDI device another track plays through uses
    /// that track's instrument, since one track plays a device.
    pub fn insert_track(&mut self, place: usize, track: Track) -> TrackId {
        let taken = self.tracks.iter().any(|each| each.id() == track.id());
        let mut track = if taken { track.with_new_id(self.free_track_id()) } else { track };
        let device = track.own_instrument().played_device();
        if let Some(user) = device.and_then(|device| self.track_on_midi_device(&device, None)) {
            track.set_instrument(Instrument::through_track(user));
        }
        let id = track.id();
        self.tracks.insert(place.min(self.tracks.len()), track);
        id
    }

    /// Puts a copy of a scene, its clips with it, right after it under a new name and the lowest id no scene has.
    pub fn copy_scene(&mut self, index: usize, name: &str) {
        let id = self.free_scene_id();
        let Some(mut copy) = self.scene(index).map(|scene| scene.with_new_id(id)) else {
            return;
        };
        copy.put(&scene::NAME, Some(name.to_string()));
        self.scenes.insert(index + 1, copy);
    }

    /// Takes a scene out, with its clips.
    pub fn remove_scene(&mut self, index: usize) {
        if index < self.scenes.len() {
            self.scenes.remove(index);
        }
    }

    /// Moves a scene from one place to another, the scenes between closing up behind it; nothing where either place
    /// is past the last.
    pub fn move_scene_to(&mut self, from: usize, to: usize) {
        if from < self.scenes.len() && to < self.scenes.len() {
            let moved = self.scenes.remove(from);
            self.scenes.insert(to, moved);
        }
    }

    /// Take a clip out of its cell, by its scene's place and its track, and hand it back.
    pub fn take_clip(&mut self, index: usize, track: TrackId) -> Option<ClipSlot> {
        self.scenes.get_mut(index)?.take_clip(track)
    }

    /// Puts a clip in a cell, by its scene's place and its track, in place of the one there, or after the scene's others
    /// where there is none.
    pub fn replace_or_add_clip(&mut self, index: usize, track: TrackId, clip: ClipSlot) {
        if let Some(scene) = self.scene_mut(index) {
            scene.replace_or_add_clip(track, clip);
        }
    }

    /// Puts a clip in a cell, by its scene's place and its track, the scene's clips in the order of the song's tracks.
    pub fn put_clip(&mut self, index: usize, track: TrackId, clip: ClipSlot) {
        let order = self.track_ids();
        if let Some(scene) = self.scenes.get_mut(index) {
            scene.put_clip(track, clip, &order);
        }
    }

    /// A track, by its id, to change through its own setters.
    pub fn track_mut(&mut self, id: TrackId) -> Option<&mut Track> {
        self.tracks.iter_mut().find(|track| track.id() == id)
    }

    /// The scene at a place among the scenes; none past the last.
    pub fn scene(&self, index: usize) -> Option<&Scene> {
        self.scenes.get(index)
    }

    /// The scene at a place, to change through its own setters.
    pub fn scene_mut(&mut self, index: usize) -> Option<&mut Scene> {
        self.scenes.get_mut(index)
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
        let names = SongKnownNames { set, tracks: track_ids_in(&data) };
        let mut settings = Song::settings_layout().settings_of(&data);
        leave_out_unnamed(&mut settings, &SCALE, &names);
        leave_out_unnamed(&mut settings, &GROOVE, &names);
        leave_out_unnamed(&mut settings, &PREVIEW_INSTRUMENT, &names);
        let draws = match data.get(SetSectionWords::DRAWS) {
            None => None,
            Some(draws) => Some(draws_from_data(draws)?),
        };
        let tracks = tracks_from_data(listed(&data, SetSectionWords::TRACKS), &names)?;
        let scenes = items_from_data(listed(&data, SetSectionWords::SCENES), |scene| {
            Scene::from_data(scene, &names)
        })?;
        let mut song = Song { id: SongId::new(), settings, draws, tracks, scenes };
        for clip in listed(&data, FileLayout::CLIPS) {
            song.read_clip(clip, &names)?;
        }
        let (genre, subgenre) = (song.own(&GENRE), song.own(&SUBGENRE));
        song.put_style(genre.as_deref(), subgenre.as_deref());
        song.share_plugin_states();
        Ok(song)
    }

    /// Store each mixer's sound that has a plugin effect as read, so that the plugin's saved state, read once from the
    /// file's text, is one block every copy of the set shares (3957 A).
    fn share_plugin_states(&mut self) {
        for place in MixerPlace::every() {
            let mixer = self.mixer(place);
            let sound = mixer.sound();
            if sound.has_plugin_effect() {
                self.set_mixer(place, &mixer.with_sound(&sound));
            }
        }
    }

    /// Reads one clip of the song's list, its scene's id, its track's id and its settings, into its scene; refused
    /// where it names a scene or a track the song lacks.
    fn read_clip(
        &mut self,
        entry: &Data,
        names: &SongKnownNames<'_>,
    ) -> Result<(), NearestValueError> {
        let refused = || {
            NearestValueError::new(named(
                errors::ERR_BAD_CLIP_ENTRY,
                &[(fill::VALUE, entry.into())],
            ))
        };
        let [scene, track, clip] = entry.as_list().ok_or_else(refused)? else {
            return Err(refused());
        };
        let scene_id = SceneId::from_data(scene).ok_or_else(refused)?;
        let track_id = TrackId::from_data(track).ok_or_else(refused)?;
        names.check_track(track_id)?;
        let Some(held) = self.scenes.iter_mut().find(|each| each.id() == scene_id) else {
            let words = [(fill::SCENE, scene.into())];
            return Err(NearestValueError::new(named(errors::ERR_NO_SUCH_SCENE, &words)));
        };
        held.replace_or_add_clip(track_id, ClipSlot::from_data(clip, names, track_id)?);
        Ok(())
    }

    /// Refused where a clip is on a track the song lacks, or where its patterns are not all in the set and of one kind,
    /// as reading the song refuses it.
    pub(crate) fn check_references(&self, set: &dyn KnownNames) -> Result<(), NearestValueError> {
        let names = SongKnownNames { set, tracks: self.track_ids() };
        for (track, clip) in self.scenes.iter().flat_map(Scene::clip_slots) {
            names.check_track(*track)?;
            clip.check_patterns(&names)?;
        }
        Ok(())
    }

    pub fn tracks(&self) -> &[Track] {
        &self.tracks
    }

    /// The ids of the tracks, in the file's order.
    pub fn track_ids(&self) -> Vec<TrackId> {
        self.tracks.iter().map(Track::id).collect()
    }

    /// A track's place in the file's order, by its id; None where the song has no such track.
    fn track_index(&self, id: TrackId) -> Option<usize> {
        self.tracks.iter().position(|track| track.id() == id)
    }

    /// The place in the file's order just after a track.
    pub fn place_after_track(&self, track: TrackId) -> Option<usize> {
        self.track_index(track).map(|at| at + 1)
    }

    /// The names of the tracks, which a new track's and a copy's name count up from.
    pub fn track_names(&self) -> Vec<String> {
        self.tracks.iter().map(Track::name).collect()
    }

    /// The tracks as Arrange shows them: the melodic tracks in the file's order, then the drum tracks in the file's order.
    /// The file keeps its own order, which the exports follow.
    pub fn shown_tracks(&self) -> Vec<&Track> {
        let (melodic, drums): (Vec<_>, Vec<_>) =
            self.tracks.iter().partition(|track| !track.is_drum());
        melodic.into_iter().chain(drums).collect()
    }

    /// How many of the tracks are melodic, the first group Arrange shows.
    pub fn melodic_count(&self) -> usize {
        self.tracks.iter().filter(|track| !track.is_drum()).count()
    }

    /// The song's tracks that pass a test, in Arrange's order, each a choice of its id shown by its display name.
    pub fn track_choices(&self, wanted: impl Fn(&Track) -> bool) -> Vec<LabeledChoice> {
        let choice =
            |track: &Track| LabeledChoice::of(track.id().to_plain(), self.track_name(track.id()));
        self.shown_tracks().into_iter().filter(|track| wanted(track)).map(choice).collect()
    }

    /// Moves a track up or down the file's order, as Move mode carries it; false where it would pass either end.
    pub fn move_track(&mut self, place: usize, offset: i64) -> bool {
        move_in_list(&mut self.tracks, place, offset)
    }

    /// Sorts the tracks by name for good, ignoring capitals and reading a number a name ends in as a number.
    pub fn sort_tracks(&mut self) {
        self.tracks.sort_by_key(|track| name_order(&track.name()));
    }

    /// Moves a track to the place of another of its kind in the file's order, as a track dragged onto another's header
    /// takes its place, after it where it came from before it; refused, nothing moved, for a track of the other kind.
    pub fn move_track_onto(&mut self, id: TrackId, onto: TrackId) -> Result<(), ValueError> {
        if self.is_drum_track(id) != self.is_drum_track(onto) {
            return Err(ValueError::new(messages::MSG_PASTE_TRACK_AMONG_ITS_KIND.to_string()));
        }
        let to = self.track_index(onto);
        let before = if self.track_index(id) <= to {
            to.and_then(|at| self.tracks.get(at + 1)).map(Track::id)
        } else {
            Some(onto)
        };
        if id != onto && before != Some(id) {
            self.move_track_before(id, before);
        }
        Ok(())
    }

    /// Move a track to just before another in the file's order, or to the end of the file when there is none to go before,
    /// as a paste on Arrange places it; false when the track is not found.
    pub fn move_track_before(&mut self, id: TrackId, before: Option<TrackId>) -> bool {
        let Some(from) = self.track_index(id) else {
            return false;
        };
        let moved = self.tracks.remove(from);
        let to = before.and_then(|other| self.track_index(other)).unwrap_or(self.tracks.len());
        self.tracks.insert(to, moved);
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
        &self.scenes
    }

    /// A scene's row among the scenes, by its id; None where the song has no such scene.
    pub fn scene_index(&self, id: SceneId) -> Option<usize> {
        self.scenes.iter().position(|scene| scene.id() == id)
    }

    /// A scene's row among the scenes, by its id, where it holds a clip on a track; None where it holds none.
    pub fn clip_scene(&self, scene: SceneId, track: TrackId) -> Option<usize> {
        let index = self.scene_index(scene)?;
        self.scenes[index].clip_slot(track).map(|_| index)
    }

    /// A scene's name as it is shown and chosen, by its index: its display name among the scenes' names.
    pub fn scene_name(&self, index: usize) -> String {
        let names: Vec<String> = (0..self.scenes.len()).map(|at| self.scene_own_name(at)).collect();
        display_name(&names, index)
    }

    /// A scene's own name, by its index, else the name a new scene there takes, such as scene-3.
    pub fn scene_own_name(&self, index: usize) -> String {
        let own = self.scene(index).and_then(|scene| scene.own(&scene::NAME));
        own.unwrap_or_else(|| {
            named(names::MSG_NEW_SCENE_NAME, &[(fill::NUMBER, (index + 1).into())])
        })
    }

    /// The settings the file writes, in the file's order, then its draws, tracks, scenes and clips, each where it has
    /// any.
    pub(crate) fn to_data(&self) -> Data {
        let mut pairs = Song::settings_layout().written(&self.settings);
        if let Some(draws) = self.draws.as_ref().filter(|draws| !draws.is_empty()) {
            pairs.push((
                Data::text(SetSectionWords::DRAWS),
                Data::Map(
                    draws.iter().map(|(name, draw)| (Data::text(name), draw.to_data())).collect(),
                ),
            ));
        }
        let tracks: Vec<Data> = self.tracks.iter().map(Track::to_data).collect();
        let scenes: Vec<Data> = self.scenes.iter().map(Scene::to_data).collect();
        let clips: Vec<Data> = self.scenes.iter().flat_map(Scene::clips_data).collect();
        let lists = [
            (SetSectionWords::TRACKS, tracks),
            (SetSectionWords::SCENES, scenes),
            (FileLayout::CLIPS, clips),
        ];
        for (key, items) in lists {
            if !items.is_empty() {
                pairs.push((Data::text(key), Data::List(items)));
            }
        }
        Data::Map(pairs)
    }
}

/// The items a song's data lists under a key, none where it lists none.
fn listed<'d>(song: &'d Data, key: &str) -> &'d [Data] {
    song.get(key).and_then(Data::as_list).unwrap_or(&[])
}

/// A song's tracks or scenes, each read, refusing two that the file gives one id.
fn items_from_data<T>(
    items: &[Data],
    read: impl Fn(&Data) -> Result<T, NearestValueError>,
) -> Result<Vec<T>, NearestValueError> {
    let mut ids: Vec<&Data> = Vec::new();
    let mut read_items: Vec<T> = Vec::new();
    for item in items {
        read_items.push(read(item)?);
        let id = item.get(FileLayout::ID).unwrap_or(&Data::Null);
        if ids.contains(&id) {
            return Err(NearestValueError::new(named(
                errors::ERR_ID_TWICE,
                &[(fill::ID, id.into())],
            )));
        }
        ids.push(id);
    }
    Ok(read_items)
}

/// A song's draws, each by its name, refusing a draw whose name is none of the draws'.
fn draws_from_data(draws: &Data) -> Result<Vec<(String, Draw)>, NearestValueError> {
    let mut read = Vec::new();
    for (name, draw) in draws.pairs() {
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

/// The ids of the tracks in a song's data.
fn track_ids_in(song: &Data) -> Vec<TrackId> {
    let id = |track: &Data| track.get(FileLayout::ID).and_then(TrackId::from_data);
    listed(song, SetSectionWords::TRACKS).iter().filter_map(id).collect()
}

/// A song's tracks, each read, a track playing through one that plays through another's left off.
fn tracks_from_data(
    tracks: &[Data],
    names: &SongKnownNames<'_>,
) -> Result<Vec<Track>, NearestValueError> {
    let mut read = items_from_data(tracks, |track| Track::from_data(track, names))?;
    let unplayable: Vec<usize> =
        (0..read.len()).filter(|place| !plays_an_instrument(&read[*place], &read)).collect();
    for place in unplayable {
        *read[place].instrument_mut() = Instrument::off();
    }
    Ok(read)
}

/// Whether a track plays an instrument: its own, or one used from a track the song has that has one of its own.
fn plays_an_instrument(track: &Track, tracks: &[Track]) -> bool {
    let instrument = track.own_instrument();
    if instrument.get(&SOUND_ENGINE) != SoundEngine::OtherTrack {
        return true;
    }
    let other = instrument.own(&TRACK);
    tracks
        .iter()
        .find(|used| Some(used.id()) == other)
        .is_some_and(|used| used.own_instrument().get(&SOUND_ENGINE) != SoundEngine::OtherTrack)
}

impl Song {
    /// Follows a rename through the song: its preview instrument, its scale and its groove, then its tracks and its scenes.
    pub(crate) fn follow_rename(&mut self, rename: &Rename<'_>) -> Result<(), ValueError> {
        if rename.is_in(SetSectionWords::SCALES) {
            rename.follow_in(self, &SCALE)?;
        }
        if rename.is_in(SetSectionWords::GROOVES) {
            rename.follow_in(self, &GROOVE)?;
        }
        for track in &mut self.tracks {
            track.follow_rename(rename)?;
        }
        for scene in &mut self.scenes {
            scene.follow_rename(rename)?;
        }
        Ok(())
    }

    /// Takes an item of a section that goes out of everything of the song that uses it: its tracks, its scenes and
    /// their clips.
    pub(crate) fn forget(&mut self, section: &str, name: &str) -> Result<(), ValueError> {
        for track in &mut self.tracks {
            track.forget(section, name)?;
        }
        for scene in &mut self.scenes {
            scene.forget(section, name)?;
        }
        Ok(())
    }

    /// What giving each of the clips chosen patterns of its own changes, every other clip keeping its patterns,
    /// reading the scenes from the top and each scene's tracks in the file's order.
    pub(crate) fn fracture_plan(
        &self,
        chosen: FracturedClips,
        mut fracturing: PatternCopies,
    ) -> FracturePlan {
        let tracks = self.track_ids();
        for scene in &self.scenes {
            let kept = tracks.iter().filter(|track| !chosen.holds(scene.id(), **track));
            for clip in kept.filter_map(|track| scene.clip_slot(*track)) {
                fracturing.keep_patterns(clip);
            }
        }
        let mut changed = Vec::new();
        for scene in &self.scenes {
            for track in tracks.iter().filter(|track| chosen.holds(scene.id(), **track)) {
                let Some(clip) = scene.clip_slot(*track) else { continue };
                let own = fracturing.own_patterns(clip);
                if !own.is_empty() {
                    changed.push(CopiedClip::new(scene.id(), *track, own));
                }
            }
        }
        fracturing.into_plan(changed)
    }

    /// Has each clip of a plan play the copies it names in place of its patterns.
    pub(crate) fn play_copies(&mut self, plan: &FracturePlan) -> Result<(), ValueError> {
        for copied in plan.clips() {
            let at = self.scenes.iter_mut().find(|each| each.id() == copied.scene());
            let Some(clip) = at.and_then(|each| each.clip_slot_mut(copied.track())) else {
                continue;
            };
            clip.play_renamed_patterns(&|name| copied.renamed(name))?;
        }
        Ok(())
    }

    /// Adds a copy of a track right after it under a new name and the lowest id no track has, with a copy of its clip in
    /// every scene; the copy's id, None where the song has no such track.
    pub fn copy_track(&mut self, id: TrackId, name: &str) -> Option<TrackId> {
        let place = self.track_index(id)?;
        let new = self.free_track_id();
        let mut copy = self.tracks[place].with_new_id(new);
        copy.put(&track::NAME, Some(name.to_string()));
        self.tracks.insert(place + 1, copy);
        for scene in &mut self.scenes {
            scene.copy_clip(id, new);
        }
        Some(new)
    }

    /// Takes a track out with its clips: the first track that played through its instrument gets the instrument, the
    /// others play through that track's, the song's preview instrument forgets it, and every clip that grabbed from it
    /// grabs no more.
    pub fn remove_track(&mut self, id: TrackId) {
        self.hand_over_instrument(id);
        self.tracks.retain(|track| track.id() != id);
        if self.own(&PREVIEW_INSTRUMENT) == Some(id) {
            self.unset(&PREVIEW_INSTRUMENT);
        }
        for scene in &mut self.scenes {
            scene.forget_track(id);
        }
    }

    /// Gives the instrument of a track about to go to the first track that plays through it, and has the others that do
    /// play through that track's.
    fn hand_over_instrument(&mut self, id: TrackId) {
        let Some(instrument) = self.track(id).map(|track| track.own_instrument().clone()) else {
            return;
        };
        let mut users =
            self.tracks.iter_mut().filter(|track| track.own_instrument().other_track() == Some(id));
        let Some(heir) = users.next() else {
            return;
        };
        heir.set_instrument(instrument);
        let heir = heir.id();
        for track in users {
            track.instrument_mut().put(&TRACK, Some(heir));
        }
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

    pub fn track(&self, id: TrackId) -> Option<&Track> {
        self.tracks.iter().find(|track| track.id() == id)
    }

    /// Whether a track is heard as muted, in real time, in every export and on a MIDI keyboard's keys: its Mute is on,
    /// or another track is soloed and it is not, since a soloed track plays alone; false where the song has no such
    /// track.
    pub fn is_heard_as_muted(&self, id: TrackId) -> bool {
        let is_soloed = |track: &Track| track.get(&track::SOLO);
        let Some(track) = self.track(id) else { return false };
        let is_soloing = self.tracks.iter().any(is_soloed);
        track.get(&track::MUTE) || (is_soloing && !is_soloed(track))
    }

    /// A track's name as it is shown and chosen, by its id: its display name among the tracks' names; empty where the
    /// song holds no such track.
    pub fn track_name(&self, id: TrackId) -> String {
        let Some(at) = self.track_index(id) else {
            return String::new();
        };
        let names: Vec<String> = self.tracks.iter().map(Track::name).collect();
        display_name(&names, at)
    }

    /// A track's own name, by its id, which another track may share; empty where the song holds no such track.
    pub fn track_own_name(&self, id: TrackId) -> String {
        self.track(id).map(Track::name).unwrap_or_default()
    }

    /// Whether a track, by its id, is a drum track, of one drum or a kit; not where the song holds no such track.
    pub fn is_drum_track(&self, id: TrackId) -> bool {
        self.track_type(id).is_drum()
    }

    /// The type of a track by its id; Normal where the song holds no such track.
    pub fn track_type(&self, id: TrackId) -> TrackType {
        self.track(id).map_or(TrackType::Normal, |track| track.get(&TRACK_TYPE))
    }
}

impl Song {
    /// Whether the song plays in real time: whether any of its tracks plays through an instrument that can make
    /// sound, whether or not the track has clips.
    pub fn plays_in_real_time(&self) -> bool {
        let can_make_sound =
            |track| self.instrument_of(track).is_some_and(Instrument::can_make_sound);
        self.tracks.iter().any(can_make_sound)
    }

    /// What a step with no velocity typed plays at on one of its tracks: the track's own Default velocity, else the
    /// song's; the song's where no track of the song is given, as for a pattern heard alone.
    pub fn default_velocity_of(&self, track: Option<TrackId>) -> i64 {
        track
            .and_then(|id| self.track(id))
            .and_then(|track| track.own(&track::DEFAULT_VELOCITY))
            .unwrap_or_else(|| self.get(&DEFAULT_VELOCITY))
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
    pub(crate) fn sounding_instruments(&self) -> Vec<(TrackId, &Instrument)> {
        let mut found = Vec::new();
        for track in &self.tracks {
            let instrument = track.own_instrument();
            if instrument.get(&SOUND_ENGINE) != SoundEngine::OtherTrack {
                found.push((track.id(), instrument));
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

    /// The tracks whose instruments play into a submixer, counted from 1, in the song's order, those that play through
    /// one of the computer's MIDI devices as the device says.
    pub fn tracks_in_submixer(&self, submixer: i64, devices: &MidiDevices) -> Vec<TrackId> {
        self.sounding_instruments()
            .into_iter()
            .filter(|(_, instrument)| instrument.plays_into(submixer, devices))
            .map(|(id, _)| id)
            .collect()
    }

    /// The first track that plays through a MIDI device, by the device's name, but for one track, where it is given.
    pub(crate) fn track_on_midi_device(
        &self,
        device: &str,
        except: Option<TrackId>,
    ) -> Option<TrackId> {
        let plays_it = |track: &&Track| {
            Some(track.id()) != except
                && track.own_instrument().played_device().as_deref() == Some(device)
        };
        self.tracks.iter().find(plays_it).map(Track::id)
    }

    /// Changes the instrument of every track that names a MIDI device, whatever engine plays the track now.
    pub(crate) fn change_midi_device(
        &mut self,
        name: &str,
        change: impl Fn(TrackId, &mut Instrument),
    ) {
        for track in &mut self.tracks {
            let id = track.id();
            let instrument = track.instrument_mut();
            if instrument.own(&DEVICE).as_deref() == Some(name) {
                change(id, instrument);
            }
        }
    }

    /// Changes a track's own instrument, by the track's name, through its own setters, then brings what a newly chosen
    /// Engine brings (see `Instrument::start_engine`) and fits its sound to the track. Refused, and the instrument left as
    /// it was, where a setter refuses, where FluidSynth has no channel for a track newly played through it, where the
    /// MIDI device newly chosen is one that another track plays through, or where Use
    /// from other track is newly chosen while another track uses this one's instrument or no track may be used. Use from
    /// other track newly chosen uses its former track while that may still be used, and else takes the first that may; MIDI
    /// newly chosen leaves out its former device where another track plays through that. Nothing
    /// where the song has no such track.
    pub fn change_instrument(
        &mut self,
        track: TrackId,
        change: impl FnOnce(&mut Instrument) -> Result<(), ValueError>,
    ) -> Result<(), ValueError> {
        let Some(held) = self.track(track) else {
            return Ok(());
        };
        let before = held.own_instrument().get(&SOUND_ENGINE);
        let device_before = held.own_instrument().own(&DEVICE);
        let mut instrument = held.own_instrument().clone();
        change(&mut instrument)?;
        let engine = instrument.get(&SOUND_ENGINE);
        if let Some(user) = self.other_user_of_device(track, &instrument) {
            if instrument.own(&DEVICE) != device_before {
                return Err(user);
            }
            if engine != before {
                instrument.choose_device(None);
            }
        }
        if engine != before {
            self.refuse_engine(track, engine)?;
            instrument.start_engine(held.get(&TRACK_TYPE))?;
        }
        if engine != before && engine == SoundEngine::OtherTrack {
            let usable = self.tracks_to_use(track);
            let used = instrument.own(&TRACK).filter(|used| usable.contains(used));
            let first = usable
                .first()
                .copied()
                .ok_or_else(|| ValueError::new(errors::ERR_NO_OTHER_INSTRUMENT.to_string()))?;
            instrument.put(&TRACK, Some(used.unwrap_or(first)));
        }
        if let Some(changed) = self.track_mut(track) {
            changed.set_instrument(instrument);
        }
        Ok(())
    }

    /// Why a track may not newly play through the MIDI device that its instrument would play through: another track
    /// plays through it, which is named; none where it may.
    fn other_user_of_device(&self, track: TrackId, instrument: &Instrument) -> Option<ValueError> {
        let user = self.track_on_midi_device(&instrument.played_device()?, Some(track))?;
        let fills = [(fill::NAME, self.track_name(user).into())];
        Some(ValueError::new(named(midi_devices::ERR_DEVICE_USED_BY_TRACK, &fills)))
    }

    /// Why a track's instrument may not newly take an engine, where it may not.
    fn refuse_engine(&self, track: TrackId, engine: SoundEngine) -> Result<(), ValueError> {
        if engine == SoundEngine::Fluidsynth && !self.can_play_fluidsynth(track) {
            return Err(ValueError::new(fluidsynth_limit_text()));
        }
        if engine != SoundEngine::OtherTrack {
            return Ok(());
        }
        let uses_this = |other: &&Track| {
            other.id() != track && self.instrument_owner(other.id()) == Some(track)
        };
        match self.tracks.iter().find(uses_this) {
            Some(user) => Err(ValueError::new(named(
                errors::ERR_INSTRUMENT_USED_BY_TRACK,
                &[(fill::NAME, user.name().into())],
            ))),
            None => Ok(()),
        }
    }

    /// The other tracks of the song whose instruments a track may use, in the song's order.
    pub(crate) fn tracks_to_use(&self, track: TrackId) -> Vec<TrackId> {
        let mut usable = Vec::new();
        for (other, _) in self.sounding_instruments() {
            if other != track && self.can_use_instrument(track, other) {
                usable.push(other);
            }
        }
        usable
    }

    /// The track whose instrument a track plays through, itself or another.
    pub fn instrument_owner(&self, track: TrackId) -> Option<TrackId> {
        let own = self.track(track)?.own_instrument();
        Some(own.other_track().unwrap_or(track))
    }

    /// The instrument that a track, by its id, plays through.
    pub fn track_instrument(&self, track: TrackId) -> Option<&Instrument> {
        self.instrument_of(self.track(track)?)
    }

    /// The name of what a track plays through, its own instrument or another track's; its own instrument's where the
    /// other track is not in the song.
    pub fn shown_instrument_name(&self, track: TrackId) -> Option<String> {
        let track = self.track(track)?;
        let played = self.instrument_of(track).unwrap_or_else(|| track.own_instrument());
        Some(played.shown_name(track.get(&TRACK_TYPE)))
    }
}

/// Add track: a track after a track, or last among the drums or the others, asked among the drums whether it is a drum
/// or a kit; the cursor then on its header.
pub static ADD_TRACK: Operation =
    Operation::asks_once(ActionTitle::ADD_TRACK, drum_kind_choice, Change::Edit(add_track));

/// Fracture: the clips Arrange's cursor points at given patterns of their own (a clip's at once, a scene's, a track's
/// or the song's asked first), the status saying how many patterns were copied.
pub static FRACTURE: Operation =
    Operation::asks_once(ActionTitle::FRACTURE, fracture_question, Change::Edit(fracture));

/// Asked of a new track among the drums: a drum or a kit.
fn drum_kind_choice(_: ReadScope<'_>, target: &Target) -> Result<Option<Dialog>, Refused> {
    let is_drums = matches!(target, Target::NewTrack { is_drums: true, .. });
    let kinds = TrackType::DRUM_KINDS.map(TrackType::label);
    Ok(is_drums.then(|| Dialog::of_words(messages::MSG_NEW_DRUM_TRACK_TITLE, kinds)))
}

/// A track of the kind chosen, or a main track where none was asked, under a name of its kind's word no track has,
/// playing its kind's starting instrument, the cursor on its header; refused where the set would name something it
/// does not hold.
fn add_track(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Target::NewTrack { after, .. } = request.target else { return Ok(Outcome::default()) };
    let kind = match request.answers.first() {
        None => Some(TrackType::Normal),
        Some(answer) => {
            TrackType::DRUM_KINDS.into_iter().find(|kind| *answer == Answer::Word(kind.label()))
        }
    };
    let (Some(kind), Some(song)) = (kind, scope.setlist.song_mut(&scope.song)) else {
        return Ok(Outcome::default());
    };
    let place = after.and_then(|track| song.place_after_track(track));
    let id = add_starting_track(song, kind, place);
    scope.setlist.check_references()?;
    Ok(Outcome::at(FocusAfter::Track(id)))
}

/// A new track of a kind, named from its kind's word unlike every track's name and given the kind's starting
/// instrument, put at a place in the file's order, or last; its id.
pub(crate) fn add_starting_track(
    song: &mut Song,
    kind: TrackType,
    place: Option<usize>,
) -> TrackId {
    let word = if kind.is_drum() {
        names::MSG_NEW_DRUM_TRACK_WORD
    } else {
        names::MSG_NEW_MAIN_TRACK_WORD
    };
    let name = new_track_name(word, &song.track_names());
    song.add_track(&NewTrack { name: &name, place, kind }, Instrument::starting(kind))
}

/// Asked before anything changes, except of one clip, titled with how many clips would play copies.
fn fracture_question(scope: ReadScope<'_>, target: &Target) -> Result<Option<Dialog>, Refused> {
    let Some(chosen) = FracturedClips::of(target) else { return Ok(None) };
    if chosen.is_one_clip() {
        return Ok(None);
    }
    let count = scope.setlist().fracture_plan(scope.song_name(), chosen).clip_count();
    let title = named(messages::MSG_FRACTURE_TITLE, &[(fill::COUNT, count.into())]);
    Ok(Some(Dialog::yes_no(title, Vec::new())))
}

/// The clips the target points at given patterns of their own, the status saying how many patterns were copied, or
/// that none needed one; refused where the set refuses a copy.
fn fracture(
    scope: &mut EditScope<'_>,
    request: &Request,
    _: &mut MersenneTwister,
) -> Result<Outcome, Refused> {
    let Some(chosen) = FracturedClips::of(&request.target) else { return Ok(Outcome::default()) };
    let copies = scope.setlist.fracture(&scope.song, chosen)?;
    let said = if copies.is_empty() {
        messages::MSG_NOTHING_TO_FRACTURE.to_string()
    } else {
        named(messages::MSG_FRACTURED, &[(fill::COUNT, copies.len().into())])
    };
    Ok(Outcome { status: Some(Status::Told(said)), ..Outcome::default() })
}

#[cfg(test)]
mod draw_tests;
