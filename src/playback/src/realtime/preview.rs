// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pattern preview: Listen on the Patterns page, in the pattern
//! editor, and on the clip page while Real Time is off. One key plays a pattern at once, again and again, and the same key
//! stops it. The preview has a transport of its own beside the song's, so that it never stops or restarts a song played
//! from Arrange and is heard over it.
//!
//! What it plays is a copy of the set whose current song holds one scene: the pattern's clip, on a track made for it,
//! for as many passes as the pattern's direction takes to come round, in the scale of the first clip that uses the
//! pattern, or the song's. It sounds through the instrument that `listened_instrument` finds for the pattern.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_document::Document;
use llamatron_engine::order::walk_order;
use llamatron_engine::pattern_plays::PlayingPlace;
use llamatron_midi::{DRUM_CHANNEL, MIN_CHANNEL};
use llamatron_model::file::constants::file_format;
use llamatron_model::file::constants::file_format::{
    FileLayout, LiveResponsivenessWords, PatternWords, SetSectionWords, SongWords,
};
use llamatron_model::fundamentals::tables::scale_shapes::MAJOR;
use llamatron_model::objects::choices::step_direction::StepDirection;
use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_model::objects::instrument::listened_instrument::{
    listened_instrument, ListenInstrument,
};
use llamatron_model::objects::instrument::owner::{instrument_label, InstrumentOwner};
use llamatron_model::objects::instrument::previews::{
    preview_kind, preview_scale, starting_preview,
};
use llamatron_model::objects::instrument::settings::MIN_GM_SOUND;
use llamatron_model::objects::instrument::{Instrument, CHANNEL, GM_SOUND};
use llamatron_model::objects::naming::unique_name;
use llamatron_model::objects::pattern::notes::{scale_run, scales_of_pattern};
use llamatron_model::objects::pattern::{Pattern, DIRECTION};
use llamatron_model::objects::scale::NamedScale;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track::Track;
use llamatron_model::objects::track_type::{TrackType, TRACK_TYPE};
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::{errors, fill, named, names};
use llamatron_synthesis::constants::file_format::KitVoiceWords;

use crate::offline::fluidsynth_installed;
use crate::realtime::backend::output_port_names;
use crate::realtime::held_keys::trial_instrument;
use crate::realtime::player::ClipLaunch;
use crate::realtime::timeline::TrackOutput;
use crate::realtime::transport::{device_of, fluidsynth_port, instrument, routes, Transport};

/// The scene the copy plays, and the General MIDI channel the preview takes, the last melodic one.
const PREVIEW_SCENE: usize = 0;
const PREVIEW_CHANNEL: i64 = 15;
/// How long a voice that is heard alone has to ring.
const HIT_STEP_SIZE: &str = "1/1";
/// A beat's step, a scale's notes each taking one.
const BEAT_STEP_SIZE: &str = "1/4";
/// The pan CC's value in the middle of the stereo field.
const MIDDLE_PAN: i64 = 64;
const ONE_PASS: i64 = 1;

/// A sound is tried once through.
const TRIAL_PASSES: i64 = 1;
/// A sound is tried by a run up and down C major in eighth notes from the C an octave below middle C, as the text UI
/// tried it.
const TRIAL_STEP_SIZE: &str = "1/8";
const TRIAL_LOWEST_NOTE: i64 = 48;

/// What the preview plays: a pattern of the set, an instrument's preview pattern through the instrument, a scale, a
/// pattern's note, a General MIDI sound being tried, or a kit's voice hit, each by what tells it from another.
#[derive(Clone, Debug, PartialEq)]
pub enum PreviewSource {
    Pattern(PatternToHear),
    Instrument(String),
    /// A scale played once on the way up, by its name.
    Scale(String),
    /// One note of a pattern played once, as it was placed, by the pattern's name.
    Note(String),
    /// A General MIDI sound tried once, by its number.
    Sound(i64),
    /// A kit's voice hit once, by its sound.
    Voice(i64),
}

impl PreviewSource {
    /// Whether it plays once, as it was asked for: a sound's trial, a scale, a note or a voice's hit; else it plays again
    /// and again.
    pub fn is_heard_once(&self) -> bool {
        !matches!(self, PreviewSource::Pattern(_) | PreviewSource::Instrument(_))
    }
}

/// A pattern to listen to, and the track of the clip that its editor was opened from, if it was.
#[derive(Clone, Debug, PartialEq)]
pub struct PatternToHear {
    pub pattern: String,
    pub opened_track: Option<TrackId>,
}

impl PatternToHear {
    fn instrument(&self, document: &Document) -> ListenInstrument {
        listened_instrument(document.scope(), &self.pattern, self.opened_track)
    }
}

/// A copy of the set whose current song plays one clip, made for a Listen: the copy, its track and its scale.
struct OneClip {
    copy: Document,
    track: TrackId,
    scale: Option<String>,
}

/// Plays one pattern again and again beside whatever the song's transport plays.
#[derive(Default)]
pub struct PatternPreview {
    transport: Transport,
    playing: Option<PreviewSource>,
    scale: Option<String>,
}

impl PatternPreview {
    /// Why a pattern cannot be listened to, for the status line, or None when it can: the instrument found for it cannot
    /// sound.
    pub fn refusal(document: &Document, listened: &PatternToHear) -> Option<Refused> {
        match listened.instrument(document) {
            ListenInstrument::Held(key) => Self::instrument_refusal(document, &key),
            ListenInstrument::New(_) | ListenInstrument::Trial => None,
        }
    }

    /// What plays now, or None.
    pub fn playing(&self) -> Option<&PreviewSource> {
        self.playing.as_ref().filter(|_| self.transport.is_playing())
    }

    /// The scale the pattern plays in, or None, as a drum pattern has.
    pub fn scale(&self) -> Option<&str> {
        self.scale.as_deref()
    }

    /// Play a pattern at once, again and again, in place of whatever the preview played.
    pub fn play_pattern(
        &mut self,
        document: &Document,
        listened: &PatternToHear,
    ) -> Result<(), String> {
        self.stop();
        let instrument = listened.instrument(document);
        let OneClip { copy, track, scale } = pattern_copy(document, listened, &instrument)?;
        let route = pattern_route(&copy, &instrument, track);
        self.transport.play_routed(
            &copy,
            ClipLaunch { scene: PREVIEW_SCENE, tracks: vec![track], forever: true },
            vec![(track, route)],
        )?;
        self.transport.follows_revision(document.revision());
        self.now_playing(PreviewSource::Pattern(listened.clone()), scale);
        Ok(())
    }

    /// Play a scale once, a note a beat on the way up from its root to the octave above (scale_run), through an
    /// instrument, in place of whatever the preview played.
    pub fn play_scale(
        &mut self,
        document: &Document,
        scale: &str,
        instrument: &ListenInstrument,
    ) -> Result<(), String> {
        self.stop();
        let pattern = run_pattern(&scale_run(document.setlist(), scale), BEAT_STEP_SIZE);
        let setting = instrument_setting(instrument);
        let one = one_clip_copy(document, &TrialPattern::chromatic(&pattern, Some(&setting)))?;
        self.play_one_clip(document, &one, pattern_route(&one.copy, instrument, one.track))?;
        self.now_playing(PreviewSource::Scale(scale.to_string()), Some(scale.to_string()));
        Ok(())
    }

    /// Try a General MIDI sound once, by its number: the run a sound is tried with (`sound_run`), through an
    /// instrument's own route with its program set to the sound, in place of whatever the preview played.
    pub fn play_sound(
        &mut self,
        document: &Document,
        instrument: &str,
        sound: i64,
    ) -> Result<(), String> {
        self.stop();
        let (one, route) = sound_trial(document, instrument, sound)?;
        self.play_one_clip(document, &one, route)?;
        self.now_playing(PreviewSource::Sound(sound), None);
        Ok(())
    }

    /// The General MIDI sound being tried, by its number; none where no sound's trial plays.
    pub fn playing_sound(&self) -> Option<i64> {
        match self.playing()? {
            PreviewSource::Sound(sound) => Some(*sound),
            _ => None,
        }
    }

    /// Play one note of a pattern once, the steps it lasts taken alone, in its scale and through the instrument the
    /// pattern is listened to on, in place of whatever the preview played.
    pub fn play_note(
        &mut self,
        document: &Document,
        listened: &PatternToHear,
        steps: &[usize],
    ) -> Result<(), String> {
        self.stop();
        let instrument = listened.instrument(document);
        let mut alone = Document::new(document.setlist().clone(), None);
        alone.select_song(document.current_song_name());
        alone
            .change_pattern(&listened.pattern, |pattern| Ok(pattern.take_steps(steps)?))
            .map_err(|refused| refused.lines.concat())?;
        let one = pattern_copy(&alone, listened, &instrument)?;
        self.play_one_clip(document, &one, pattern_route(&one.copy, &instrument, one.track))?;
        self.now_playing(PreviewSource::Note(listened.pattern.clone()), None);
        Ok(())
    }

    /// Play one hit of a kit pattern's sound, by its number and at a velocity, through the instrument the pattern is
    /// listened to on.
    pub fn play_voice(
        &mut self,
        document: &Document,
        listened: &PatternToHear,
        (sound, velocity): (i64, i64),
    ) -> Result<(), String> {
        self.stop();
        let instrument = listened.instrument(document);
        let setting = instrument_setting(&instrument);
        let pattern = one_hit_pattern(sound, velocity);
        let one = one_clip_copy(document, &TrialPattern::chromatic(&pattern, Some(&setting)))?;
        self.play_one_clip(document, &one, pattern_route(&one.copy, &instrument, one.track))?;
        self.now_playing(PreviewSource::Voice(sound), None);
        Ok(())
    }

    /// Hear a one-pattern copy of the set once through the preview's scene, on a route, following the set's edits.
    fn play_one_clip(
        &mut self,
        document: &Document,
        one: &OneClip,
        route: TrackOutput,
    ) -> Result<(), String> {
        self.transport.play_routed(
            &one.copy,
            ClipLaunch { scene: PREVIEW_SCENE, tracks: vec![one.track], forever: false },
            vec![(one.track, route)],
        )?;
        self.transport.follows_revision(document.revision());
        Ok(())
    }

    /// What the preview now plays, in place of what it played, and the scale it is heard in, where it has one.
    fn now_playing(&mut self, source: PreviewSource, scale: Option<String>) {
        self.playing = Some(source);
        self.scale = scale;
    }

    /// Why an instrument cannot be listened to, for the status line, or None when it can: it is off, its device is missing
    /// or not connected, or FluidSynth is not installed for it.
    pub fn instrument_refusal(document: &Document, name: &str) -> Option<Refused> {
        let held = instrument(document, name)?;
        if held.is_built_in() {
            return None;
        }
        let name = instrument_label(document.setlist(), name);
        let words = [(fill::NAME, name.as_str().into())];
        let refusal = if held.uses_fluidsynth() {
            (!fluidsynth_installed())
                .then(|| named(errors::ERR_PREVIEW_FLUIDSYNTH_NOT_INSTALLED, &words))
        } else {
            match device_of(held) {
                None => Some(named(errors::ERR_INSTRUMENT_PLAYS_NOTHING, &words)),
                Some(device) if !output_port_names().contains(&device) => Some(named(
                    errors::ERR_PREVIEW_DEVICE_NOT_CONNECTED,
                    &[(fill::NAME, name.as_str().into()), (fill::DEVICE, device.as_str().into())],
                )),
                Some(_) => None,
            }
        };
        refusal.map(Refused::said)
    }

    /// Play an instrument's preview pattern, or the one it would start with, through the instrument, again and again until
    /// stopped, an edit to the instrument or the pattern heard on the next pass.
    pub fn play_instrument(&mut self, document: &Document, name: &str) -> Result<(), String> {
        self.stop();
        let OneClip { copy, track, scale } = instrument_copy(document, name)?;
        let route = instrument_route(&copy, name, track);
        self.transport.play_routed(
            &copy,
            ClipLaunch { scene: PREVIEW_SCENE, tracks: vec![track], forever: true },
            vec![(track, route)],
        )?;
        self.transport.follows_revision(document.revision());
        self.now_playing(PreviewSource::Instrument(name.to_string()), scale);
        Ok(())
    }

    /// Draw each new play's seed from one seeded from this, so that a test of a random outcome plays the same each time.
    #[cfg(feature = "testing")]
    pub fn seed_plays(&mut self, seed: i64) {
        self.transport.seed_plays(seed);
    }

    /// Stop what the preview plays.
    pub fn stop(&mut self) {
        self.transport.stop_all();
        self.playing = None;
    }

    /// Hear an edit to the set made while the preview plays, once it has settled, by playing a copy made afresh; and plan
    /// ahead. What the status line says of an edit that cannot be heard, if anything.
    pub fn tick(&mut self, document: &Document) -> Option<String> {
        let revision = document.revision();
        let mut said = None;
        if self.transport.is_playing() && self.transport.is_edit_stable(revision) {
            said = match self.playing.clone() {
                Some(PreviewSource::Pattern(listened)) => {
                    self.follow_pattern(document, &listened, revision)
                }
                Some(PreviewSource::Instrument(name)) => match instrument_copy(document, &name) {
                    Ok(OneClip { copy, track, .. }) => {
                        let route = instrument_route(&copy, &name, track);
                        self.follow_route(&copy, revision, vec![(track, route)])
                    }
                    Err(_) => {
                        self.stop();
                        None
                    }
                },
                // What is heard once plays as it was asked for.
                _ => None,
            };
        }
        self.transport.plan_ahead();
        said
    }

    /// Hear the pattern as an edit left it, or stop where the edit took it away.
    fn follow_pattern(
        &mut self,
        document: &Document,
        listened: &PatternToHear,
        revision: u64,
    ) -> Option<String> {
        let instrument = listened.instrument(document);
        let copied = pattern_copy(document, listened, &instrument);
        let Ok(OneClip { copy, track, scale }) = copied else {
            self.stop();
            return None;
        };
        self.scale = scale;
        let route = pattern_route(&copy, &instrument, track);
        let said = self.follow_route(&copy, revision, vec![(track, route)]);
        said
    }

    /// Hear an edit through a track's route: on the next pass where the preview's sender is open on the route's port;
    /// otherwise, as when the instrument's Engine changes between FluidSynth and a built-in synth, by launching the copy
    /// again at once on the new route, which opens its port, so that Listen goes on without being stopped. What the
    /// status line says, if anything.
    fn follow_route(
        &mut self,
        copy: &Document,
        revision: u64,
        routes: Vec<(TrackId, TrackOutput)>,
    ) -> Option<String> {
        if self.transport.is_open_for(&routes) {
            return self.transport.follow(copy, revision, routes);
        }
        let launch = ClipLaunch {
            scene: PREVIEW_SCENE,
            tracks: routes.iter().map(|(track, _)| *track).collect(),
            forever: true,
        };
        if let Err(problem) = self.transport.play_routed(copy, launch, routes) {
            self.stop();
            return Some(problem);
        }
        self.transport.follows_revision(revision);
        None
    }

    /// Where a pattern plays in the pattern's Listen, for the pattern editor's play head, or None.
    pub fn playing_place(&self, pattern: &str) -> Option<PlayingPlace> {
        match self.playing()? {
            PreviewSource::Pattern(listened) if listened.pattern == pattern => {
                self.transport.playing_place(pattern)
            }
            _ => None,
        }
    }

    pub fn is_playing(&self) -> bool {
        self.transport.is_playing()
    }

    /// Stop and end the preview's sender, as the program quits.
    pub fn close(&mut self) {
        self.transport.close();
        self.playing = None;
    }
}

/// A copy of the set whose current song holds one scene, the pattern's clip on a track made for it, for as many passes
/// as its direction takes to come round, in the scale of the first clip that uses it or the song's, at the Default
/// velocity of the track its page was opened from, else the song's (1586 A); with the track's name and the scale.
fn pattern_copy(
    document: &Document,
    listened: &PatternToHear,
    instrument: &ListenInstrument,
) -> Result<OneClip, String> {
    let pattern = listened.pattern.as_str();
    let setlist = document.setlist();
    let song_name = document.current_song_name().to_string();
    let held = setlist.pattern(pattern).ok_or_else(|| pattern.to_string())?;
    let kind = held.get(&TRACK_TYPE);
    let scales = if kind.is_drum() {
        Vec::new()
    } else {
        scales_of_pattern(setlist, document.song(), pattern)
    };
    let scale = scales.first().cloned();
    let passes = passes_to_come_round(held.step_count() as usize, held.get(&DIRECTION));
    let (track, track_id) = preview_track(document);
    let setting = instrument_setting(instrument);
    let mut data = setlist.to_data();
    let Some(Data::Map(mut songs)) = data.get(SetSectionWords::SONGS).cloned() else {
        return Err(song_name);
    };
    for (name, song) in &mut songs {
        if name.as_str() == Some(song_name.as_str()) {
            let clip = PreviewClip {
                track: &track,
                id: track_id,
                instrument: Some(&setting),
                kind,
                pattern,
                passes,
                scale: scale.as_deref(),
                default_velocity: Some(document.song().default_velocity_of(listened.opened_track)),
            };
            one_clip_song(song, &clip);
        }
    }
    data.set(SetSectionWords::SONGS, Data::Map(songs));
    let copy = Setlist::from_data(&data).map_err(|problem| problem.message)?;
    let mut copy = Document::new(copy, None);
    copy.select_song(&song_name);
    Ok(OneClip { copy, track: track_id, scale })
}

/// A copy of the set that plays an instrument's preview pattern, or the one it would start with, on a track of its own
/// through the instrument: a drum pattern under no scale, any other under the preview's scale.
fn instrument_copy(document: &Document, name: &str) -> Result<OneClip, String> {
    let held = instrument(document, name).ok_or_else(|| name.to_string())?;
    let pattern = match held.preview() {
        Some(preview) => preview.to_data(),
        None => starting_preview(
            preview_kind(document.setlist(), name).ok_or_else(|| name.to_string())?,
        ),
    };
    let setting = instrument_setting(&ListenInstrument::Held(name.to_string()));
    let chromatic = TrialPattern::chromatic(&pattern, Some(&setting));
    let trial = TrialPattern { scale: held.preview_scale().or(chromatic.scale), ..chromatic };
    one_clip_copy(document, &trial)
}

/// A pattern's data to play for a number of passes, through an instrument's settings if it has one, in a scale unless it
/// is of drums.
#[derive(Clone, Copy)]
struct TrialPattern<'a> {
    pattern: &'a Data,
    passes: i64,
    instrument: Option<&'a Data>,
    scale: Option<&'a NamedScale>,
}

impl<'a> TrialPattern<'a> {
    /// A pattern played once in the hidden chromatic scale on C.
    fn chromatic(pattern: &'a Data, instrument: Option<&'a Data>) -> TrialPattern<'a> {
        TrialPattern { pattern, passes: TRIAL_PASSES, instrument, scale: preview_scale() }
    }
}

/// A copy of the set whose current song holds one scene, a trial's pattern on a track made for it: the pattern added
/// under a name of its own, a drum pattern under no scale and any other under a copy of the trial's scale; an edit heard
/// at the pattern's next pass.
fn one_clip_copy(document: &Document, trial: &TrialPattern<'_>) -> Result<OneClip, String> {
    let TrialPattern { pattern, passes, instrument, scale: preview_scale } = *trial;
    let setlist = document.setlist();
    let song_name = document.current_song_name().to_string();
    let kind = Pattern::from_data(pattern)
        .map_err(|problem| problem.error.into_message())?
        .get(&TRACK_TYPE);
    let patterns: Vec<&str> =
        setlist.items(SetSectionWords::PATTERNS).iter().map(|(name, _)| name.as_str()).collect();
    let pattern_name = unique_name(names::MSG_PREVIEW_PATTERN_NAME, &patterns);
    let mut data = setlist.to_data();
    let mut held = data.get(SetSectionWords::PATTERNS).cloned().unwrap_or(Data::Map(Vec::new()));
    if let Data::Map(pairs) = &mut held {
        pairs.push((Data::text(&pattern_name), pattern.clone()));
    }
    data.set(SetSectionWords::PATTERNS, held);
    let mut scale = None;
    if !kind.is_drum() {
        let scales: Vec<&str> =
            setlist.items(SetSectionWords::SCALES).iter().map(|(name, _)| name.as_str()).collect();
        let name = unique_name(names::MSG_PREVIEW_SCALE_NAME, &scales);
        let mut held = data.get(SetSectionWords::SCALES).cloned().unwrap_or(Data::Map(Vec::new()));
        if let (Data::Map(pairs), Some(preview_scale)) = (&mut held, preview_scale) {
            pairs.push((Data::text(&name), preview_scale.to_data()));
        }
        data.set(SetSectionWords::SCALES, held);
        scale = Some(name);
    }
    let (track, track_id) = preview_track(document);
    let Some(Data::Map(mut songs)) = data.get(SetSectionWords::SONGS).cloned() else {
        return Err(song_name);
    };
    for (name, song) in &mut songs {
        if name.as_str() == Some(song_name.as_str()) {
            let clip = PreviewClip {
                track: &track,
                id: track_id,
                instrument,
                kind,
                pattern: &pattern_name,
                passes,
                scale: scale.as_deref(),
                default_velocity: None,
            };
            one_clip_song(song, &clip);
        }
    }
    data.set(SetSectionWords::SONGS, Data::Map(songs));
    let copy = Setlist::from_data(&data).map_err(|problem| problem.message)?;
    let mut copy = Document::new(copy, None);
    copy.select_song(&song_name);
    Ok(OneClip { copy, track: track_id, scale })
}

/// The name and the id of a preview's new track: a name no track of the song has, and the lowest id free.
fn preview_track(document: &Document) -> (String, TrackId) {
    let song = document.song();
    let names: Vec<String> = song.tracks().iter().map(Track::name).collect();
    let name = unique_name(names::MSG_PREVIEW_TRACK_NAME, &names);
    (name, TrackId::first_free(song.track_ids().into_iter()))
}

/// The one clip a preview's song plays: its new track, the track's instrument if it has one, the track's kind, the
/// pattern, its passes, its scale, and the track's Default velocity if it names one.
struct PreviewClip<'a> {
    track: &'a str,
    id: TrackId,
    instrument: Option<&'a Data>,
    kind: TrackType,
    pattern: &'a str,
    passes: i64,
    scale: Option<&'a str>,
    default_velocity: Option<i64>,
}

/// The instrument settings of a preview's track: a use of the track that has the instrument, a new track's, or the one
/// a MIDI input is tried on.
fn instrument_setting(instrument: &ListenInstrument) -> Data {
    match instrument {
        ListenInstrument::New(kind) => Instrument::starting(*kind).to_data(),
        ListenInstrument::Trial => trial_instrument().to_data(),
        ListenInstrument::Held(key) => {
            let owner = InstrumentOwner::of_key(key).map(|owner| owner.track);
            Instrument::through_track(owner.unwrap_or_default()).to_data()
        }
    }
}

/// Make a song's data hold one scene of a preview's clip, an edit heard at the clip's restart.
fn one_clip_song(song: &mut Data, preview: &PreviewClip<'_>) {
    let PreviewClip { track, id, instrument, kind, pattern, passes, scale, default_velocity } =
        *preview;
    let mut track_data = Data::Map(Vec::new());
    track_data.set(FileLayout::ID, id.to_data());
    track_data.set(FileLayout::NAME, Data::text(track));
    if let Some(instrument) = instrument {
        track_data.set(file_format::TrackWords::INSTRUMENT, instrument.clone());
    }
    if let Some(velocity) = default_velocity {
        track_data.set(file_format::TrackWords::DEFAULT_VELOCITY, Data::whole(velocity));
    }
    track_data.set(file_format::TrackWords::TRACK_TYPE, Data::text(kind.word()));
    let mut song_tracks = match song.get(SetSectionWords::TRACKS) {
        Some(Data::List(items)) => items.clone(),
        _ => Vec::new(),
    };
    song_tracks.push(track_data);
    song.set(SetSectionWords::TRACKS, Data::List(song_tracks));
    let patterns = Data::List(vec![Data::text(pattern)]);
    let mut clip = Data::Map(vec![(Data::text(file_format::ClipSlotWords::PATTERNS), patterns)]);
    if passes != ONE_PASS {
        clip.set(file_format::SceneWords::REPEAT, Data::whole(passes));
    }
    if let Some(scale) = scale {
        clip.set(SongWords::SCALE, Data::text(scale));
    }
    let scene = SceneId::first_free(std::iter::empty()).to_data();
    song.set(
        SetSectionWords::SCENES,
        Data::List(vec![Data::map_of(vec![(FileLayout::ID, scene.clone())])]),
    );
    song.set(FileLayout::CLIPS, Data::List(vec![Data::List(vec![scene, id.to_data(), clip])]));

    song.set(SongWords::LIVE_RESPONSIVENESS, Data::text(LiveResponsivenessWords::CLIP_RESTART));
}

/// The data of a kit pattern that hits one sound on its only step.
fn one_hit_pattern(sound: i64, velocity: i64) -> Data {
    let voice = Data::map_of(vec![
        (KitVoiceWords::SOUND, Data::whole(sound)),
        (file_format::PatternRowWords::VELOCITY, Data::List(vec![Data::whole(velocity)])),
    ]);
    Data::map_of(vec![
        (PatternWords::STEPS, Data::Whole(1)),
        (PatternWords::STEP_SIZE, Data::text(HIT_STEP_SIZE)),
        (file_format::TrackWords::TRACK_TYPE, Data::text(TrackType::Kit.word())),
        (PatternWords::VOICES, Data::List(vec![voice])),
    ])
}

/// A General MIDI sound's trial: a copy of the set playing the run a sound is tried with through an instrument, and
/// the instrument's own route with its program set to the sound.
fn sound_trial(
    document: &Document,
    instrument: &str,
    sound: i64,
) -> Result<(OneClip, TrackOutput), String> {
    let pattern = run_pattern(&sound_run(), TRIAL_STEP_SIZE);
    let setting = instrument_setting(&ListenInstrument::Held(instrument.to_string()));
    let one = one_clip_copy(document, &TrialPattern::chromatic(&pattern, Some(&setting)))?;
    let route = instrument_route(&one.copy, instrument, one.track);
    Ok((one, TrackOutput { program: Some(sound - MIN_GM_SOUND), ..route }))
}

/// The MIDI notes a General MIDI sound is tried with: C major from its lowest note up to the C above, then back down
/// without playing that C twice.
fn sound_run() -> Vec<i64> {
    let mut run: Vec<i64> = MAJOR.iter().map(|step| TRIAL_LOWEST_NOTE + step).collect();
    run.push(TRIAL_LOWEST_NOTE + HALF_STEPS_PER_OCTAVE);
    let down: Vec<i64> = run.iter().rev().skip(1).copied().collect();
    run.extend(down);
    run
}

/// The data of a melodic pattern that plays some MIDI notes one after another, a step of a size each, as degrees of
/// the hidden chromatic scale on C that a trial plays under, so that every note sounds at its own pitch.
fn run_pattern(numbers: &[i64], step_size: &str) -> Data {
    let mut data = Data::Map(Vec::new());
    data.set(PatternWords::STEPS, Data::Whole(numbers.len() as i128));
    data.set(file_format::SetlistWords::STEP_SIZE, Data::text(step_size));
    let degrees =
        numbers.iter().map(|number| Data::whole(number.rem_euclid(HALF_STEPS_PER_OCTAVE) + 1));
    data.set(file_format::PatternRowWords::DEGREE, Data::List(degrees.collect()));
    let octaves =
        numbers.iter().map(|number| Data::whole(number.div_euclid(HALF_STEPS_PER_OCTAVE)));
    data.set(file_format::PatternRowWords::OCTAVE, Data::List(octaves.collect()));
    data
}

/// The route an instrument is listened to through: its built-in port, FluidSynth in its sound on the preview's channel,
/// so that the song's own tracks keep theirs, or its device and channel.
fn instrument_route(copy: &Document, name: &str, track: TrackId) -> TrackOutput {
    let held = instrument(copy, name);
    if held.is_some_and(Instrument::is_built_in) {
        let routes = routes(copy);
        if let Some((_, route)) = routes.into_iter().find(|(found, _)| *found == track) {
            return route;
        }
    }
    let is_drum = copy.song().track(track).is_some_and(|track| track.is_drum());
    outside_route(held, is_drum)
}

/// The route an instrument that is not built in is listened to through, on a drum track or not: FluidSynth in its sound
/// on the preview's channel, so that the song's own tracks keep theirs, or its device and channel.
pub(crate) fn outside_route(held: Option<&Instrument>, is_drum: bool) -> TrackOutput {
    let through_fluidsynth = held.is_some_and(Instrument::uses_fluidsynth);
    if through_fluidsynth && is_drum {
        return fluid_route(i64::from(DRUM_CHANNEL), None);
    }
    if through_fluidsynth {
        let sound = held.and_then(|own| own.own(&GM_SOUND)).map(|sound| sound - MIN_GM_SOUND);
        // The preview's channel is shared by every preview, so the pan in effect is always sent, the middle included.
        let pan = held.map(Instrument::pan_control_in_effect);
        return TrackOutput { pan, ..fluid_route(PREVIEW_CHANNEL, sound) };
    }
    let device = held.and_then(device_of).unwrap_or_default();
    device_route(device, held.and_then(|own| own.own(&CHANNEL)).map(i128::from))
}

/// A route to FluidSynth on a channel, choosing a program or none.
fn fluid_route(channel: i64, program: Option<i64>) -> TrackOutput {
    TrackOutput {
        port: fluidsynth_port(),
        channel,
        program,
        pan: middle_on_the_preview_channel(channel),
        keyswitches: false,
        sound: None,
        early: 0.0,
    }
}

/// A route to a MIDI device on a channel counted from 1, the first where none is written.
fn device_route(device: String, channel: Option<i128>) -> TrackOutput {
    TrackOutput {
        port: device,
        channel: channel.map_or(1, |channel| channel as i64) - MIN_CHANNEL,
        program: None,
        pan: None,
        keyswitches: true,
        sound: None,
        early: 0.0,
    }
}

/// How many passes of a pattern a direction takes to come back to where it started.
fn passes_to_come_round(steps: usize, direction: StepDirection) -> i64 {
    let Some(order) = walk_order(steps, direction) else {
        return ONE_PASS;
    };
    if steps == 0 {
        return ONE_PASS;
    }
    let (mut a, mut b) = (order.len(), steps);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    // lcm(passes, steps) / steps, the passes the order's length takes to line up with the pattern's steps again.
    (order.len() / a) as i64
}

/// The route a pattern's copy plays through, on its track.
fn pattern_route(copy: &Document, instrument: &ListenInstrument, track: TrackId) -> TrackOutput {
    match instrument {
        ListenInstrument::Held(key) => instrument_route(copy, key, track),
        ListenInstrument::New(_) | ListenInstrument::Trial => {
            let held = InstrumentOwner { song: copy.current_song_name(), track };
            instrument_route(copy, &held.key(), track)
        }
    }
}

/// The pan CC's middle, sent on the preview's channel so that a sound tried after a panned instrument stands in the
/// middle again; None on any other channel, which no instrument's pan reaches.
fn middle_on_the_preview_channel(channel: i64) -> Option<i64> {
    (channel == PREVIEW_CHANNEL).then_some(MIDDLE_PAN)
}

#[cfg(test)]
mod tests {
    use llamatron_document::testing::found::track_named;
    use llamatron_document::testing::sets::read_set;
    use llamatron_document::testing::test_names::{LEAD, NOWHERE};
    use llamatron_math::rational::Rational;
    use llamatron_model::file::constants::file_format::ChordQualityWords;
    use llamatron_model::objects::choices::sound_engine::SoundEngine;
    use llamatron_model::objects::instrument::listened_instrument::scale_instrument;
    use llamatron_model::objects::instrument::previews::{preview_key, PreviewKind};
    use llamatron_model::objects::instrument::{DEVICE, SOUND_ENGINE};
    use llamatron_model::objects::pattern::{load_pattern_over, FADE_IN};
    use llamatron_model::objects::setlist::Item;
    use llamatron_model::objects::{song, track};

    use super::*;
    use crate::launches::Playback;
    use crate::realtime::score::PlayableSong;
    use crate::realtime::timeline::{
        fade_parts, TimelineEvent, CONTROL_CHANGE, FADE_COARSE, FADE_FINE, NOTE_ON,
    };

    /// G, and G major's notes on the way up from the G above middle C, as MIDI numbers.
    const G: &str = "G";
    const G_MAJOR_RUN: [i64; 8] = [67, 69, 71, 72, 74, 76, 78, 79];

    /// Listen on a pattern's page opened from a track plays its blank velocities at that track's Default velocity, and
    /// from no track at the song's (1586 A).
    #[test]
    fn listen_plays_at_the_opened_tracks_default_velocity_else_the_songs() {
        let (pattern, softer) = ("shared tune", 60);
        let mut set = read_set("pages/listening.yml");
        let song_name = Document::new(set.clone(), None).current_song_name().to_string();
        let song = set.song_mut(&song_name).expect("the song");
        let lead = track_named(song, LEAD).expect("the lead");
        let track = song.track_mut(lead).expect("the lead");
        track.set(&track::DEFAULT_VELOCITY, Some(softer)).expect("a velocity");
        let document = Document::new(set, None);
        let heard = |opened_track| {
            let listened = PatternToHear { pattern: pattern.to_string(), opened_track };
            let instrument = listened.instrument(&document);
            let OneClip { copy, track, .. } =
                pattern_copy(&document, &listened, &instrument).expect("the pattern is in the set");
            copy.song().default_velocity_of(Some(track))
        };
        assert_eq!(heard(Some(lead)), softer, "from the lead's clip");
        assert_eq!(heard(None), document.song().get(&song::DEFAULT_VELOCITY), "from no track");
    }

    /// Listening plays what is listened to: an instrument's preview copy and a pattern's each hold its clip in their one
    /// scene.
    #[test]
    fn every_preview_holds_its_clip() {
        let set = read_set("playing/a_synth_used_by_two_tracks.yml");
        let with_synths = Document::new(set, None);
        let lead = track_named(with_synths.song(), LEAD).expect("the lead");
        let leads_instrument =
            InstrumentOwner { song: with_synths.current_song_name(), track: lead };
        let OneClip { copy, track, .. } = instrument_copy(&with_synths, &leads_instrument.key())
            .expect("the instrument is in the set");
        assert!(
            copy.song().scenes()[PREVIEW_SCENE].clip_slot(track).is_some(),
            "an instrument's preview"
        );
        let with_patterns = Document::new(read_set("pages/listening.yml"), None);
        let pattern = "unused tune";
        let new_tracks = ListenInstrument::New(TrackType::Normal);
        let OneClip { copy, track, .. } =
            pattern_copy(&with_patterns, &listened(pattern), &new_tracks)
                .expect("the pattern is in the set");
        assert!(
            copy.song().scenes()[PREVIEW_SCENE].clip_slot(track).is_some(),
            "a pattern's preview"
        );
    }

    #[test]
    fn a_pattern_loaded_over_a_preview_plays_in_its_own_scale() {
        let (tune, c_major) = ("tune", "c_major");
        let mut document = Document::new(read_set("pages/clip_of_two_patterns.yml"), None);
        let track = track_named(document.song(), LEAD).expect("the lead");
        let lead = InstrumentOwner { song: document.current_song_name(), track }.key();
        document.change_set(|setlist| {
            let made = setlist.change_instrument(&lead, |held| {
                held.make_preview(PreviewKind::Melody);
                Ok(())
            });
            made.expect("the instrument takes a preview");
        });
        let preview = preview_key(&lead);
        let played_scale = |document: &Document| {
            let OneClip { copy, scale, .. } = instrument_copy(document, &lead).expect("the copy");
            let scale = scale.expect("a scale of notes");
            copy.setlist().named_scale(&scale).cloned()
        };
        assert_eq!(played_scale(&document).as_ref(), preview_scale());
        let loaded = document.change_whole_set(|scope, _| {
            load_pattern_over(scope.setlist, &preview, tune, Some(c_major))
        });
        loaded.expect("the tune loads");
        let setlist = document.setlist();
        let major = setlist.named_scale(c_major).cloned();
        assert_eq!(played_scale(&document), major);
        let [key] = &scales_of_pattern(setlist, document.song(), &preview)[..] else {
            panic!("the preview plays in one scale");
        };
        assert_eq!(setlist.named_scale(key).cloned(), major);
        let reopened = Setlist::from_data(&setlist.to_data()).expect("the set reads back");
        let reopened = Document::new(reopened, None);
        assert_eq!(played_scale(&reopened), major);
    }

    fn listened(pattern: &str) -> PatternToHear {
        PatternToHear { pattern: pattern.to_string(), opened_track: None }
    }

    #[test]
    fn a_pattern_is_heard_through_a_built_in_synth_whether_a_track_plays_it_or_not() {
        let document = Document::new(read_set("pages/listening.yml"), None);
        for pattern in ["shared tune", "unused tune", "unused beat"] {
            let instrument = listened(pattern).instrument(&document);
            let OneClip { copy, track, .. } =
                pattern_copy(&document, &listened(pattern), &instrument)
                    .expect("the pattern is in the set");
            let route = pattern_route(&copy, &instrument, track);
            assert!(route.sound.is_some(), "{pattern}");
            assert!(!route.port.is_empty(), "{pattern}");
        }
    }

    /// G major listened to plays G A B C D E F# G once, a note a beat on the way up from middle C's octave, through the
    /// Default Preview Instrument; Stop ends it.
    #[test]
    fn a_scale_is_heard_once_on_the_way_up_a_note_a_beat_and_stop_ends_it() {
        let scale = "g major";
        let mut document = Document::new(read_set("pages/listening.yml"), None);
        document.change_set(|setlist| {
            let held = NamedScale::of(G, ChordQualityWords::MAJOR).expect("G major");
            setlist.add_item(SetSectionWords::SCALES, scale, Item::Scale(held)).expect("a scale");
        });
        let instrument = scale_instrument(document.scope());
        let pattern = run_pattern(&scale_run(document.setlist(), scale), BEAT_STEP_SIZE);
        let setting = instrument_setting(&instrument);
        let OneClip { copy, track, .. } =
            one_clip_copy(&document, &TrialPattern::chromatic(&pattern, Some(&setting)))
                .expect("the scale's copy");
        let route = pattern_route(&copy, &instrument, track);
        let score = PlayableSong::new(copy.setlist(), copy.song(), &[(track, route)], None)
            .expect("the copy renders");
        let events = score.clip_events(PREVIEW_SCENE, track);
        let notes: Vec<i64> =
            events.iter().filter(|event| event.kind == NOTE_ON).map(|event| event.number).collect();
        assert_eq!(notes, G_MAJOR_RUN, "G A B C D E F# G");
        let mut playback = Playback::default();
        playback.listen_to_scale(&document, scale).expect("the scale plays");
        assert!(playback.preview().is_playing(), "Listen plays the scale");
        playback.stop();
        assert!(!playback.preview().is_playing(), "Stop ends it");
    }

    /// Every engine a track's instrument can sound through is heard alike (the user: every instrument type works with
    /// preview patterns and Listen): Listen on a pattern the track plays, Listen on its Instrument side and its Preview
    /// pattern each play through the instrument the song itself plays the track through, the pattern's every note sent
    /// there; an engine that plays nothing in the song is left out.
    #[test]
    fn every_engine_is_heard_through_its_instrument_by_listen_and_the_preview_pattern() {
        let pattern = "shared tune";
        let mut walked = Vec::new();
        for engine in SoundEngine::ALL.iter().copied() {
            let mut document = Document::new(read_set("pages/listening.yml"), None);
            let lead = track_named(document.song(), LEAD).expect("the lead");
            let key = InstrumentOwner { song: document.current_song_name(), track: lead }.key();
            document.change_set(|setlist| {
                setlist
                    .change_instrument(&key, |instrument| {
                        instrument.set(&SOUND_ENGINE, Some(engine))?;
                        instrument.set(&DEVICE, Some(NOWHERE.to_string()))
                    })
                    .expect("the lead's instrument takes the engine");
            });
            let song_routes = routes(&document);
            let Some((_, played)) = song_routes.iter().find(|(track, _)| *track == lead) else {
                continue;
            };
            let heard = |route: &TrackOutput| route.sound.clone().unwrap_or(route.port.clone());
            let listened = PatternToHear { pattern: pattern.to_string(), opened_track: Some(lead) };
            let instrument = listened.instrument(&document);
            let OneClip { copy, track, .. } =
                pattern_copy(&document, &listened, &instrument).expect("the pattern is in the set");
            let route = pattern_route(&copy, &instrument, track);
            assert_eq!(heard(&route), heard(played), "{engine:?}: the pattern's Listen");
            let score = PlayableSong::new(copy.setlist(), copy.song(), &[(track, route)], None)
                .expect("the copy renders");
            let notes = score.clip_events(PREVIEW_SCENE, track);
            let notes = notes.iter().filter(|event| event.kind == NOTE_ON).count();
            let steps = document.setlist().pattern(pattern).expect("the pattern").step_count();
            assert_eq!(notes as i128, steps, "{engine:?}: every note of the pattern");
            let side = instrument_copy(&document, &key).expect("the instrument's preview");
            let route = instrument_route(&side.copy, &key, side.track);
            assert_eq!(heard(&route), heard(played), "{engine:?}: the Instrument side's Listen");
            let preview = PatternToHear { pattern: preview_key(&key), opened_track: None };
            assert_eq!(
                preview.instrument(&document),
                ListenInstrument::Held(key.clone()),
                "{engine:?}: the Preview pattern's Listen"
            );
            walked.push(engine);
        }
        assert!(walked.len() > 1, "the walk heard the engines that sound: {walked:?}");
    }

    /// A General MIDI sound is tried as the text UI tried it: C major up from the C an octave below middle C to the C
    /// above and back down, an eighth note each, through the instrument's own route with its program set to the sound.
    #[test]
    fn a_sound_is_tried_by_a_run_up_and_down_c_major_in_eighths_on_its_program() {
        let sound = 25;
        let run = [48, 50, 52, 53, 55, 57, 59, 60, 59, 57, 55, 53, 52, 50, 48];
        let eighth = Rational::parse(TRIAL_STEP_SIZE).expect("an eighth note");
        let document = Document::new(read_set("pages/listening.yml"), None);
        let lead = track_named(document.song(), LEAD).expect("the lead");
        let key = InstrumentOwner { song: document.current_song_name(), track: lead }.key();
        let (one, route) = sound_trial(&document, &key, sound).expect("the trial's copy");
        assert_eq!(route.program, Some(sound - MIN_GM_SOUND), "the program is the sound's");
        let own = instrument_route(&one.copy, &key, one.track);
        assert_eq!((&route.port, route.channel), (&own.port, own.channel), "the instrument's own");
        let score =
            PlayableSong::new(one.copy.setlist(), one.copy.song(), &[(one.track, route)], None)
                .expect("the copy renders");
        let events = score.clip_events(PREVIEW_SCENE, one.track);
        let notes: Vec<&TimelineEvent> =
            events.iter().filter(|event| event.kind == NOTE_ON).collect();
        let numbers: Vec<i64> = notes.iter().map(|event| event.number).collect();
        assert_eq!(numbers, run, "C D E F G A B C B A G F E D C");
        let after = notes.iter().skip(1);
        let gaps: Vec<Rational> =
            notes.iter().zip(after).map(|(note, next)| next.whole - note.whole).collect();
        assert!(gaps.iter().all(|gap| *gap == eighth), "an eighth note each: {gaps:?}");
    }

    /// Listen on a pattern with a fade plays the fade: a fade in from silence to full gain over the first half of the
    /// pattern's quarter bar sends Listen's built-in route a gain that starts silent and ends full, and the same pattern
    /// with no fade sends full gain alone.
    #[test]
    fn listen_on_a_pattern_with_a_fade_plays_the_fade() {
        let (pattern, silent, full, over) = ("shared tune", 0, 100, "1/8");
        let gains_heard = |fade_over: Option<&str>| {
            let mut document = Document::new(read_set("pages/listening.yml"), None);
            if let Some(over) = fade_over {
                document.change_set(|setlist| {
                    let held = setlist.pattern_mut(pattern).expect("the pattern");
                    held.set(&FADE_IN.start, Some(silent)).expect("a start");
                    held.set(&FADE_IN.end, Some(full)).expect("an end");
                    let over = Rational::parse(over).expect("an eighth of a bar");
                    held.set(&FADE_IN.over, Some(over)).expect("an over");
                });
            }
            let instrument = listened(pattern).instrument(&document);
            let OneClip { copy, track, .. } =
                pattern_copy(&document, &listened(pattern), &instrument)
                    .expect("the pattern is in the set");
            let route = pattern_route(&copy, &instrument, track);
            let score = PlayableSong::new(copy.setlist(), copy.song(), &[(track, route)], None)
                .expect("the copy renders");
            let is_fade = |event: &&TimelineEvent| [FADE_COARSE, FADE_FINE].contains(&event.number);
            let events = score.clip_events(PREVIEW_SCENE, track);
            let parts: Vec<i64> = events
                .iter()
                .filter(|event| event.kind == CONTROL_CHANGE)
                .filter(is_fade)
                .map(|event| event.value)
                .collect();
            let coarse_and_fine = 2;
            parts.chunks(coarse_and_fine).map(|pair| (pair[0], pair[1])).collect::<Vec<_>>()
        };
        let faded = gains_heard(Some(over));
        let silence = fade_parts(0.0);
        let full_gain = fade_parts(1.0);
        assert_eq!(faded.first(), Some(&silence), "the fade starts silent: {faded:?}");
        assert_eq!(faded.last(), Some(&full_gain), "the fade ends full: {faded:?}");
        assert_eq!(gains_heard(None), [full_gain], "no fade: full gain from the start");
    }

    #[test]
    fn a_pattern_whose_track_is_off_is_refused() {
        let document = Document::new(read_set("pages/listening.yml"), None);
        let refusal = |pattern| PatternPreview::refusal(&document, &listened(pattern));
        assert!(refusal("bass line").is_some());
        assert!(refusal("shared tune").is_none());
    }
}
