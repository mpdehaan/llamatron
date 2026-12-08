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

use llamatron_engine::order::walk_order;
use llamatron_model::file::data::Data;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::instrument_keys::{instrument_label, HoldingTrack};
use llamatron_model::objects::instrument_previews::{preview_scale, starting_preview, PreviewKind};
use llamatron_model::objects::named::NamedScale;
use llamatron_model::objects::naming::unique_name;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::track::Track;
use llamatron_model::objects::track_kind::TrackKind;
use llamatron_model::schema::tables::limits::MIN_GM_SOUND;
use llamatron_model::values::tables::note::SHARP_NAMES;
use llamatron_names::file_format::{
    InstrumentKind, InstrumentSetting, KitVoiceSetting, LiveResponsiveness, PatternSetting,
    Section, SongSetting, FLUIDSYNTH_DEVICE,
};
use llamatron_names::midi::{DRUM_CHANNEL, MIN_CHANNEL};
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_names::{file_format, fill};
use llamatron_strings::{errors, named, names};

use crate::document::listened_instrument::ListenedInstrument;
use crate::document::new_instrument::new_instrument;
use crate::document::Document;
use crate::music::patterns::scales_of_pattern;
use crate::playback::instrument_sound::Sound;
use crate::playback::realtime::backend::output_port_names;
use crate::playback::realtime::player::ClipLaunch;
use crate::playback::realtime::timeline::Route;
use crate::playback::realtime::transport::{
    device_of, fluidsynth_port, instrument, is_built_in, routes, Transport,
};
use crate::playback::wav::fluidsynth_installed;

/// The scene the copy plays, and the General MIDI channel the preview takes, the last melodic one.
const PREVIEW_SCENE: usize = 0;
const PREVIEW_CHANNEL: i64 = 15;
/// How long a voice that is heard alone has to ring.
const HIT_STEP_SIZE: &str = "1/1";
/// The pan CC's value in the middle of the stereo field.
const MIDDLE_PAN: i64 = 64;
const ONE_PASS: i64 = 1;

/// A sound is tried once through.
const TRIAL_PASSES: i64 = 1;
/// How loud the notes of a sound's trial are.
const TRIAL_VELOCITY: i128 = 100;

/// What the preview plays: a pattern of the set, an instrument's preview pattern through the instrument, or a sound being
/// tried, by what its picker tells it by.
#[derive(Clone, Debug, PartialEq)]
pub enum Previewing {
    Pattern(ListenedPattern),
    Instrument(String),
    Sound(usize),
    /// Clips of a copy of a set that is not the open one, such as a song the song wizard would make, by what is heard.
    Copy(String),
}

/// A pattern to listen to, and the track of the clip that its editor was opened from, if it was.
#[derive(Clone, Debug, PartialEq)]
pub struct ListenedPattern {
    pub pattern: String,
    pub opened_track: Option<String>,
}

impl ListenedPattern {
    fn instrument(&self, document: &Document) -> ListenedInstrument {
        document.listened_instrument(&self.pattern, self.opened_track.as_deref())
    }
}

/// A sound tried in a picker: the MIDI notes played, the size of the step each takes, the General MIDI sound, or none
/// for the drum kit, and whatever the picker tells one trial from another by, which playing_sound answers.
pub struct SoundTrial<'a> {
    pub numbers: &'a [i64],
    pub step_size: &'a str,
    pub sound: Option<i64>,
    pub key: usize,
}

/// A copy of the set whose current song plays one clip, made for a Listen: the copy, its track's name and its scale.
struct OneClip {
    copy: Document,
    track: String,
    scale: Option<String>,
}

/// Plays one pattern again and again beside whatever the song's transport plays.
#[derive(Default)]
pub struct PatternPreview {
    transport: Transport,
    playing: Option<Previewing>,
    scale: Option<String>,
    /// The copy of the set a pattern's Listen plays, kept to find the step that sounds.
    pattern_set: Option<Document>,
}

impl PatternPreview {
    /// Why a pattern cannot be listened to, for the status line, or None when it can: the instrument found for it cannot
    /// sound.
    pub fn refusal(document: &Document, listened: &ListenedPattern) -> Option<String> {
        match listened.instrument(document) {
            ListenedInstrument::Held(key) => Self::instrument_refusal(document, &key),
            ListenedInstrument::New(_) => None,
        }
    }

    /// What plays now, or None.
    pub fn playing(&self) -> Option<&Previewing> {
        self.playing
            .as_ref()
            .filter(|_| self.transport.is_playing())
    }

    /// The pattern playing now, or None.
    pub fn playing_pattern(&self) -> Option<&str> {
        match self.playing() {
            Some(Previewing::Pattern(listened)) => Some(&listened.pattern),
            _ => None,
        }
    }

    /// The scale the pattern plays in, or None, as a drum pattern has.
    pub fn scale(&self) -> Option<&str> {
        self.scale.as_deref()
    }

    /// Play a pattern at once, again and again, in place of whatever the preview played.
    pub fn play_pattern(
        &mut self,
        document: &Document,
        listened: &ListenedPattern,
    ) -> Result<(), String> {
        self.stop();
        let instrument = listened.instrument(document);
        let OneClip { copy, track, scale } =
            pattern_copy(document, &listened.pattern, &instrument)?;
        let route = pattern_route(&copy, &instrument, &track);
        self.transport.play_routed(
            &copy,
            ClipLaunch {
                scene: PREVIEW_SCENE,
                tracks: vec![track.clone()],
                forever: true,
            },
            vec![(track, route)],
        )?;
        self.transport.follows_revision(document.revision());
        self.playing = Some(Previewing::Pattern(listened.clone()));
        self.scale = scale;
        self.pattern_set = Some(copy);
        Ok(())
    }

    /// Play one hit of a kit pattern's sound, by its number and at a velocity, through the instrument the pattern is
    /// listened to on.
    pub fn play_voice(
        &mut self,
        document: &Document,
        listened: &ListenedPattern,
        (sound, velocity): (i64, i64),
    ) -> Result<(), String> {
        self.stop();
        let instrument = listened.instrument(document);
        let setting = instrument_setting(&instrument);
        let pattern = one_hit_pattern(sound, velocity);
        let OneClip { copy, track, .. } =
            one_clip_copy(document, &TrialPattern::chromatic(&pattern, Some(&setting)))?;
        let route = pattern_route(&copy, &instrument, &track);
        self.transport.play_routed(
            &copy,
            ClipLaunch {
                scene: PREVIEW_SCENE,
                tracks: vec![track.clone()],
                forever: false,
            },
            vec![(track, route)],
        )?;
        self.transport.follows_revision(document.revision());
        self.playing = Some(Previewing::Sound(sound as usize));
        self.scale = None;
        Ok(())
    }

    /// Play clips of a scene of a copy of a set through its tracks' own instruments, again and again with forever, in
    /// place of whatever the preview played; what is heard is told by its name.
    pub fn play_copy(
        &mut self,
        copy: &Document,
        launch: ClipLaunch,
        heard: &str,
    ) -> Result<(), String> {
        self.stop();
        let launched: Vec<(String, Route)> = routes(copy)
            .into_iter()
            .filter(|(track, _)| launch.tracks.contains(track))
            .collect();
        self.transport.play_routed(copy, launch, launched)?;
        self.playing = Some(Previewing::Copy(heard.to_string()));
        self.scale = None;
        Ok(())
    }

    /// What a copy of a set plays now, by its name, or None.
    pub fn playing_copy(&self) -> Option<&str> {
        match self.playing() {
            Some(Previewing::Copy(heard)) => Some(heard),
            _ => None,
        }
    }

    /// Why an instrument cannot be listened to, for the status line, or None when it can: it is off, its device is missing
    /// or not connected, or FluidSynth is not installed for it.
    pub fn instrument_refusal(document: &Document, name: &str) -> Option<String> {
        let held = instrument(document, name)?;
        if is_built_in(held) {
            return None;
        }
        let name = instrument_label(name);
        let kind = held
            .stored_value(InstrumentSetting::KIND)
            .and_then(Data::as_str)
            .unwrap_or(InstrumentKind::MIDI);
        let Some(device) = device_of(held).filter(|_| kind == InstrumentKind::MIDI) else {
            return Some(named(
                errors::ERR_INSTRUMENT_PLAYS_NOTHING,
                &[(fill::NAME, name.into())],
            ));
        };
        if device == FLUIDSYNTH_DEVICE {
            return (!fluidsynth_installed()).then(|| {
                named(
                    errors::ERR_PREVIEW_FLUIDSYNTH_NOT_INSTALLED,
                    &[(fill::NAME, name.into())],
                )
            });
        }
        if !output_port_names().contains(&device) {
            return Some(named(
                errors::ERR_PREVIEW_DEVICE_NOT_CONNECTED,
                &[
                    (fill::NAME, name.into()),
                    (fill::DEVICE, device.as_str().into()),
                ],
            ));
        }
        None
    }

    /// Play an instrument's preview pattern, or the one it would start with, through the instrument, again and again until
    /// stopped, an edit to the instrument or the pattern heard on the next pass.
    pub fn play_instrument(&mut self, document: &Document, name: &str) -> Result<(), String> {
        self.stop();
        let OneClip { copy, track, scale } = instrument_copy(document, name)?;
        let route = instrument_route(&copy, name, &track);
        self.transport.play_routed(
            &copy,
            ClipLaunch {
                scene: PREVIEW_SCENE,
                tracks: vec![track.clone()],
                forever: true,
            },
            vec![(track, route)],
        )?;
        self.transport.follows_revision(document.revision());
        self.playing = Some(Previewing::Instrument(name.to_string()));
        self.scale = scale;
        Ok(())
    }

    /// The instrument being listened to while it plays, or None.
    pub fn playing_instrument(&self) -> Option<&str> {
        match self.playing() {
            Some(Previewing::Instrument(name)) => Some(name),
            _ => None,
        }
    }

    /// Try a sound: play its trial's notes once, a step each, through General MIDI in FluidSynth.
    pub fn play_sound(
        &mut self,
        document: &Document,
        trial: &SoundTrial<'_>,
    ) -> Result<(), String> {
        self.stop();
        let pattern = trial_pattern(trial.numbers, trial.step_size);
        let no_instrument = None;
        let OneClip { copy, track, .. } =
            one_clip_copy(document, &TrialPattern::chromatic(&pattern, no_instrument))?;
        let route = sound_route(trial.sound);
        self.transport.play_routed(
            &copy,
            ClipLaunch {
                scene: PREVIEW_SCENE,
                tracks: vec![track.clone()],
                forever: false,
            },
            vec![(track, route)],
        )?;
        self.transport.follows_revision(document.revision());
        self.playing = Some(Previewing::Sound(trial.key));
        self.scale = None;
        Ok(())
    }

    /// The key of the sound being tried while its notes play, or None.
    pub fn playing_sound(&self) -> Option<usize> {
        match self.playing() {
            Some(Previewing::Sound(key)) => Some(*key),
            _ => None,
        }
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
                Some(Previewing::Pattern(listened)) => {
                    self.follow_pattern(document, &listened, revision)
                }
                Some(Previewing::Instrument(name)) => match instrument_copy(document, &name) {
                    Ok(OneClip { copy, track, .. }) => {
                        let route = instrument_route(&copy, &name, &track);
                        self.follow_route(&copy, revision, vec![(track, route)])
                    }
                    Err(_) => {
                        self.stop();
                        None
                    }
                },
                // A sound's trial plays once, as it was asked for, and a copy of a set holds no edits to follow.
                Some(Previewing::Sound(_) | Previewing::Copy(_)) => None,
                None => None,
            };
        }
        self.transport.plan_ahead();
        said
    }

    /// Hear the pattern as an edit left it, or stop where the edit took it away.
    fn follow_pattern(
        &mut self,
        document: &Document,
        listened: &ListenedPattern,
        revision: u64,
    ) -> Option<String> {
        let instrument = listened.instrument(document);
        let copied = pattern_copy(document, &listened.pattern, &instrument);
        let Ok(OneClip { copy, track, scale }) = copied else {
            self.stop();
            return None;
        };
        self.scale = scale;
        let route = pattern_route(&copy, &instrument, &track);
        let said = self.follow_route(&copy, revision, vec![(track, route)]);
        self.pattern_set = Some(copy);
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
        routes: Vec<(String, Route)>,
    ) -> Option<String> {
        if self.transport.is_open_for(&routes) {
            return self.transport.follow(copy, revision, routes);
        }
        let launch = ClipLaunch {
            scene: PREVIEW_SCENE,
            tracks: routes.iter().map(|(track, _)| track.clone()).collect(),
            forever: true,
        };
        if let Err(problem) = self.transport.play_routed(copy, launch, routes) {
            self.stop();
            return Some(problem);
        }
        self.transport.follows_revision(revision);
        None
    }

    /// The step of a pattern that sounds in the pattern's Listen, for the pattern editor's read head, or None.
    pub fn playing_step(&self, pattern: &str) -> Option<usize> {
        match self.playing()? {
            Previewing::Pattern(listened) if listened.pattern == pattern => self
                .pattern_set
                .as_ref()
                .and_then(|copy| self.transport.playing_step(copy, pattern)),
            _ => None,
        }
    }

    pub fn is_playing(&self) -> bool {
        self.transport.is_playing()
    }

    /// Stop and end the preview's sender, as the tracker quits.
    pub fn close(&mut self) {
        self.transport.close();
        self.playing = None;
    }
}

/// A copy of the set whose current song holds one scene, the pattern's clip on a track made for it, for as many passes
/// as its direction takes to come round, in the scale of the first clip that uses it or the song's; with the track's name
/// and the scale.
fn pattern_copy(
    document: &Document,
    pattern: &str,
    instrument: &ListenedInstrument,
) -> Result<OneClip, String> {
    let setlist = document.setlist();
    let song_name = document.current_song_name().to_string();
    let held = setlist
        .pattern(pattern)
        .ok_or_else(|| pattern.to_string())?;
    let kind = held.kind();
    let scales = if kind.is_drum() {
        Vec::new()
    } else {
        scales_of_pattern(setlist, document.song(), pattern)
    };
    let scale = scales.first().cloned();
    let direction = held
        .stored_value(file_format::ClipSlotSetting::DIRECTION)
        .and_then(Data::as_str)
        .unwrap_or(file_format::Direction::FORWARD)
        .to_string();
    let passes = passes_to_come_round(held.step_count() as usize, &direction);
    let tracks: Vec<&str> = document.song().track_names();
    let track = unique_name(names::MSG_PREVIEW_TRACK_NAME, &tracks);
    let setting = instrument_setting(instrument);
    let mut data = setlist.to_data();
    let Some(Data::Map(mut songs)) = data.get(Section::SONGS).cloned() else {
        return Err(song_name);
    };
    for (name, song) in &mut songs {
        if name.as_str() == Some(song_name.as_str()) {
            let clip = PreviewClip {
                track: &track,
                instrument: Some(&setting),
                kind,
                pattern,
                passes,
                scale: scale.as_deref(),
            };
            one_clip_song(song, &clip);
        }
    }
    data.set(Section::SONGS, Data::Map(songs));
    let copy = Setlist::from_data(&data).map_err(|problem| problem.message)?;
    let mut copy = Document::new(copy, None);
    copy.select_song(&song_name);
    Ok(OneClip { copy, track, scale })
}

/// What an instrument's starting preview is for: a kit on a kit track, or else what its sound plays.
fn preview_kind(document: &Document, held: &Instrument, key: &str) -> PreviewKind {
    let on = HoldingTrack::of_key(key);
    let track = on.and_then(|on| document.setlist().song(on.song)?.track(on.track));
    if track.map(Track::kind) == Some(TrackKind::Kit) {
        return PreviewKind::Kit;
    }
    Sound::of(held).preview_kind(held)
}

/// A copy of the set that plays an instrument's preview pattern, or the one it would start with, on a track of its own
/// through the instrument: a drum pattern under no scale, any other under the preview's scale.
fn instrument_copy(document: &Document, name: &str) -> Result<OneClip, String> {
    let held = instrument(document, name).ok_or_else(|| name.to_string())?;
    let pattern = match held.preview() {
        Some(preview) => preview.to_data(),
        None => starting_preview(preview_kind(document, held, name)),
    };
    let setting = instrument_setting(&ListenedInstrument::Held(name.to_string()));
    let chromatic = TrialPattern::chromatic(&pattern, Some(&setting));
    let trial = TrialPattern {
        scale: held.preview_scale().or(chromatic.scale),
        ..chromatic
    };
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
        TrialPattern {
            pattern,
            passes: TRIAL_PASSES,
            instrument,
            scale: preview_scale(),
        }
    }
}

/// A copy of the set whose current song holds one scene, a trial's pattern on a track made for it: the pattern added
/// under a name of its own, a drum pattern under no scale and any other under a copy of the trial's scale; an edit heard
/// at the pattern's next pass.
fn one_clip_copy(document: &Document, trial: &TrialPattern<'_>) -> Result<OneClip, String> {
    let TrialPattern {
        pattern,
        passes,
        instrument,
        scale: preview_scale,
    } = *trial;
    let setlist = document.setlist();
    let song_name = document.current_song_name().to_string();
    let kind = Pattern::from_data(pattern)
        .map_err(|problem| problem.message)?
        .kind();
    let patterns: Vec<&str> = setlist
        .items(Section::PATTERNS)
        .iter()
        .map(|(name, _)| name.as_str())
        .collect();
    let pattern_name = unique_name(names::MSG_PREVIEW_PATTERN_NAME, &patterns);
    let mut data = setlist.to_data();
    let mut held = data
        .get(Section::PATTERNS)
        .cloned()
        .unwrap_or(Data::Map(Vec::new()));
    if let Data::Map(pairs) = &mut held {
        pairs.push((Data::text(&pattern_name), pattern.clone()));
    }
    data.set(Section::PATTERNS, held);
    let mut scale = None;
    if !kind.is_drum() {
        let scales: Vec<&str> = setlist
            .items(Section::SCALES)
            .iter()
            .map(|(name, _)| name.as_str())
            .collect();
        let name = unique_name(names::MSG_PREVIEW_SCALE_NAME, &scales);
        let mut held = data
            .get(Section::SCALES)
            .cloned()
            .unwrap_or(Data::Map(Vec::new()));
        if let (Data::Map(pairs), Some(preview_scale)) = (&mut held, preview_scale) {
            pairs.push((Data::text(&name), preview_scale.to_data()));
        }
        data.set(Section::SCALES, held);
        scale = Some(name);
    }
    let tracks: Vec<&str> = document.song().track_names();
    let track = unique_name(names::MSG_PREVIEW_TRACK_NAME, &tracks);
    let Some(Data::Map(mut songs)) = data.get(Section::SONGS).cloned() else {
        return Err(song_name);
    };
    for (name, song) in &mut songs {
        if name.as_str() == Some(song_name.as_str()) {
            let clip = PreviewClip {
                track: &track,
                instrument,
                kind,
                pattern: &pattern_name,
                passes,
                scale: scale.as_deref(),
            };
            one_clip_song(song, &clip);
        }
    }
    data.set(Section::SONGS, Data::Map(songs));
    let copy = Setlist::from_data(&data).map_err(|problem| problem.message)?;
    let mut copy = Document::new(copy, None);
    copy.select_song(&song_name);
    Ok(OneClip { copy, track, scale })
}

/// The one clip a preview's song plays: its new track, the track's instrument if it has one, the track's kind, the
/// pattern, its passes and its scale.
struct PreviewClip<'a> {
    track: &'a str,
    instrument: Option<&'a Data>,
    kind: TrackKind,
    pattern: &'a str,
    passes: i64,
    scale: Option<&'a str>,
}

/// The instrument settings of a preview's track: a use of the track that has the instrument, or a new track's.
fn instrument_setting(instrument: &ListenedInstrument) -> Data {
    match instrument {
        ListenedInstrument::New(kind) => new_instrument(*kind),
        ListenedInstrument::Held(key) => Data::map_of(vec![
            (
                InstrumentSetting::KIND,
                Data::text(InstrumentKind::OTHER_TRACK),
            ),
            (InstrumentSetting::TRACK, Data::text(instrument_label(key))),
        ]),
    }
}

/// Make a song's data hold one scene of a preview's clip, an edit heard at the clip's restart.
fn one_clip_song(song: &mut Data, preview: &PreviewClip<'_>) {
    let PreviewClip {
        track,
        instrument,
        kind,
        pattern,
        passes,
        scale,
    } = *preview;
    let mut track_data = Data::Map(Vec::new());
    if let Some(instrument) = instrument {
        track_data.set(file_format::TrackSetting::INSTRUMENT, instrument.clone());
    }
    match kind {
        TrackKind::Normal => {}
        TrackKind::Drum => track_data.set(file_format::TrackSetting::DRUM, Data::Bool(true)),
        TrackKind::Kit => track_data.set(file_format::TrackSetting::KIT, Data::Bool(true)),
    }
    let mut song_tracks = match song.get(Section::TRACKS) {
        Some(Data::Map(pairs)) => pairs.clone(),
        _ => Vec::new(),
    };
    song_tracks.push((Data::text(track), track_data));
    song.set(Section::TRACKS, Data::Map(song_tracks));
    let mut clip = Data::Map(vec![(
        Data::text(file_format::ClipSlotSetting::PATTERN),
        Data::text(pattern),
    )]);
    if passes != ONE_PASS {
        clip.set(file_format::SceneSetting::REPEAT, Data::whole(passes));
    }
    if let Some(scale) = scale {
        clip.set(SongSetting::SCALE, Data::text(scale));
    }
    // A scene's data holds its clips by their tracks' names, as the set's data does, not the file's list of clips.
    let clips = Data::Map(vec![(Data::text(track), clip)]);
    song.set(
        Section::SCENES,
        Data::List(vec![Data::Map(vec![(Data::text(Section::TRACKS), clips)])]),
    );
    song.set(
        SongSetting::LIVE_RESPONSIVENESS,
        Data::text(LiveResponsiveness::CLIP_RESTART),
    );
}

/// The data of a kit pattern that hits one sound on its only step.
fn one_hit_pattern(sound: i64, velocity: i64) -> Data {
    let voice = Data::map_of(vec![
        (KitVoiceSetting::SOUND, Data::whole(sound)),
        (
            file_format::Row::VELOCITY,
            Data::List(vec![Data::whole(velocity)]),
        ),
    ]);
    Data::map_of(vec![
        (PatternSetting::STEPS, Data::Whole(1)),
        (PatternSetting::STEP_SIZE, Data::text(HIT_STEP_SIZE)),
        (PatternSetting::KIT, Data::Bool(true)),
        (PatternSetting::VOICES, Data::List(vec![voice])),
    ])
}

/// The data of a pattern that plays some MIDI notes one after another, a step each, written as a drum pattern's notes
/// are, by name and octave, so that no scale moves them.
fn trial_pattern(numbers: &[i64], step_size: &str) -> Data {
    let names: Vec<&str> = numbers
        .iter()
        .map(|number| SHARP_NAMES[number.rem_euclid(HALF_STEPS_PER_OCTAVE) as usize])
        .collect();
    let mut data = Data::Map(Vec::new());
    data.set(PatternSetting::STEPS, Data::Whole(numbers.len() as i128));
    data.set(
        file_format::SetlistSetting::STEP_SIZE,
        Data::text(step_size),
    );
    data.set(file_format::TrackSetting::DRUM, Data::Bool(true));
    data.set(
        file_format::Row::DEGREE,
        Data::List(names.iter().map(|name| Data::text(&name[..1])).collect()),
    );
    data.set(
        file_format::Row::ACCIDENTAL,
        Data::List(
            names
                .iter()
                .map(|name| {
                    if name.len() > 1 {
                        Data::text(&name[1..])
                    } else {
                        Data::Null
                    }
                })
                .collect(),
        ),
    );
    data.set(
        file_format::Row::OCTAVE,
        Data::List(
            numbers
                .iter()
                .map(|number| Data::whole(number.div_euclid(HALF_STEPS_PER_OCTAVE)))
                .collect(),
        ),
    );
    data.set(
        file_format::TrackSetting::VELOCITY,
        Data::List(
            numbers
                .iter()
                .map(|_| Data::Whole(TRIAL_VELOCITY))
                .collect(),
        ),
    );
    data
}

/// The route an instrument is listened to through: its built-in port, FluidSynth in its sound on the preview's channel,
/// so that the song's own tracks keep theirs, or its device and channel.
fn instrument_route(copy: &Document, name: &str, track: &str) -> Route {
    let held = instrument(copy, name);
    if held.is_some_and(is_built_in) {
        let routes = routes(copy);
        if let Some((_, route)) = routes.into_iter().find(|(found, _)| found == track) {
            return route;
        }
    }
    let device = held.and_then(device_of).unwrap_or_default();
    let is_drum = copy
        .song()
        .track(track)
        .is_some_and(|track| track.is_drum());
    if device == FLUIDSYNTH_DEVICE && is_drum {
        return fluid_route(i64::from(DRUM_CHANNEL), None);
    }
    if device == FLUIDSYNTH_DEVICE {
        let sound = held
            .and_then(|held| held.stored_value(InstrumentSetting::GM_SOUND))
            .and_then(Data::as_whole)
            .map(|sound| sound as i64 - MIN_GM_SOUND);
        // The preview's channel is shared by every preview, so the pan in effect is always sent, the middle included.
        let pan = held.map(Instrument::pan_control_in_effect);
        return Route {
            pan,
            ..fluid_route(PREVIEW_CHANNEL, sound)
        };
    }
    device_route(
        device,
        held.and_then(|held| held.stored_value(InstrumentSetting::CHANNEL))
            .and_then(Data::as_whole),
    )
}

/// The route a sound is tried through: FluidSynth's drum kit, or a General MIDI sound on the preview's channel.
fn sound_route(sound: Option<i64>) -> Route {
    match sound {
        None => fluid_route(i64::from(DRUM_CHANNEL), None),
        Some(sound) => fluid_route(PREVIEW_CHANNEL, Some(sound - MIN_GM_SOUND)),
    }
}

/// A route to FluidSynth on a channel, choosing a program or none.
fn fluid_route(channel: i64, program: Option<i64>) -> Route {
    Route {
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
fn device_route(device: String, channel: Option<i128>) -> Route {
    Route {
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
fn passes_to_come_round(steps: usize, direction: &str) -> i64 {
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
fn pattern_route(copy: &Document, instrument: &ListenedInstrument, track: &str) -> Route {
    match instrument {
        ListenedInstrument::Held(key) => instrument_route(copy, key, track),
        ListenedInstrument::New(_) => {
            let held = HoldingTrack {
                song: copy.current_song_name(),
                track,
            };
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
    use llamatron_model::objects::instrument_previews::preview_key;
    use llamatron_names::scenario::LEAD;

    use super::*;
    use crate::testing::sets::read_set;

    /// Listening plays what is listened to: an instrument's preview copy and a pattern's each hold its clip in their one
    /// scene.
    #[test]
    fn every_preview_holds_its_clip() {
        let set = read_set("playing/a_synth_used_by_two_tracks.yml");
        let with_synths = Document::new(set, None);
        let leads_instrument = HoldingTrack {
            song: with_synths.current_song_name(),
            track: LEAD,
        };
        let OneClip { copy, track, .. } = instrument_copy(&with_synths, &leads_instrument.key())
            .expect("the instrument is in the set");
        assert!(
            copy.song().scenes()[PREVIEW_SCENE]
                .clip_slot(&track)
                .is_some(),
            "an instrument's preview"
        );
        let with_patterns = Document::new(read_set("pages/listening.yml"), None);
        let pattern = "unused tune";
        let new_tracks = ListenedInstrument::New(TrackKind::Normal);
        let OneClip { copy, track, .. } =
            pattern_copy(&with_patterns, pattern, &new_tracks).expect("the pattern is in the set");
        assert!(
            copy.song().scenes()[PREVIEW_SCENE]
                .clip_slot(&track)
                .is_some(),
            "a pattern's preview"
        );
    }

    #[test]
    fn a_pattern_loaded_over_a_preview_plays_in_its_own_scale() {
        let (tune, c_major) = ("tune", "c_major");
        let mut document = Document::new(read_set("pages/clip_of_two_patterns.yml"), None);
        let lead = HoldingTrack {
            song: document.current_song_name(),
            track: LEAD,
        }
        .key();
        document.change_set(|setlist| {
            let held = setlist.instrument_mut(&lead).expect("the instrument");
            held.make_preview(PreviewKind::Melody);
        });
        let preview = preview_key(&lead);
        let played_scale = |document: &Document| {
            let OneClip { copy, scale, .. } = instrument_copy(document, &lead).expect("the copy");
            let scale = scale.expect("a scale of notes");
            copy.setlist().named_scale(&scale).cloned()
        };
        assert_eq!(played_scale(&document).as_ref(), preview_scale());
        let loaded = document.load_over(&preview, tune, Some(c_major));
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

    fn listened(pattern: &str) -> ListenedPattern {
        ListenedPattern {
            pattern: pattern.to_string(),
            opened_track: None,
        }
    }

    #[test]
    fn a_pattern_is_heard_through_a_built_in_synth_whether_a_track_plays_it_or_not() {
        let document = Document::new(read_set("pages/listening.yml"), None);
        for pattern in ["shared tune", "unused tune", "unused beat"] {
            let instrument = listened(pattern).instrument(&document);
            let OneClip { copy, track, .. } =
                pattern_copy(&document, pattern, &instrument).expect("the pattern is in the set");
            let route = pattern_route(&copy, &instrument, &track);
            assert!(route.sound.is_some(), "{pattern}");
            assert!(!route.port.is_empty(), "{pattern}");
        }
    }

    #[test]
    fn a_pattern_whose_track_is_off_is_refused() {
        let document = Document::new(read_set("pages/listening.yml"), None);
        let refusal = |pattern| PatternPreview::refusal(&document, &listened(pattern));
        assert!(refusal("bass line").is_some());
        assert!(refusal("shared tune").is_none());
    }
}
