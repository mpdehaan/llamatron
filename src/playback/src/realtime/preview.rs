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

use llamatron_backend::engine::metering::OutputReading;
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::value_error::ValueError;
use llamatron_core::editing::word::ClosedSet;
use llamatron_document::Document;
use llamatron_engine::order::walk_order;
use llamatron_engine::pattern_plays::PlayingPlace;
use llamatron_math::Rational;
use llamatron_midi::{DRUM_CHANNEL, MIN_CHANNEL};
use llamatron_model::file::constants::file_format;
use llamatron_model::file::constants::file_format::{
    LiveResponsivenessWords, PatternWords, SetSectionWords,
};
use llamatron_model::fundamentals::tables::scale_shapes::MAJOR;
use llamatron_model::objects::choices::step_direction::StepDirection;
use llamatron_model::objects::clip::{ClipSlot, SCALE as CLIP_SCALE};
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::listened_instrument::{
    listened_instrument, ListenInstrument,
};
use llamatron_model::objects::instrument::owner::{instrument_label, InstrumentOwner};
use llamatron_model::objects::instrument::previews::{
    preview_kind, preview_scale, starting_preview,
};
use llamatron_model::objects::instrument::settings::MIN_GM_SOUND;
use llamatron_model::objects::instrument::{Instrument, CHANNEL};
use llamatron_model::objects::naming::unique_name;
use llamatron_model::objects::pattern::notes::{scale_run, scales_of_pattern};
use llamatron_model::objects::pattern::{Pattern, DIRECTION};
use llamatron_model::objects::plugin_places::PluginPlace;
use llamatron_model::objects::scale::NamedScale;
use llamatron_model::objects::setlist::{Item, Setlist};
use llamatron_model::objects::song::{NewTrack, Song, LIVE_RESPONSIVENESS};
use llamatron_model::objects::track::{Track, DEFAULT_VELOCITY};
use llamatron_model::objects::track_type::{TrackType, TRACK_TYPE};
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::{errors, fill, named, names};
use llamatron_synthesis::constants::file_format::KitVoiceWords;

use crate::engine_setup::RoutedInstrument;
use crate::error::PlaybackError;
use crate::offline::fluidsynth_installed;
use crate::plugins::song_plugins;
use crate::realtime::backend::output_port_names;
use crate::realtime::keys::KeyInstrument;
use crate::realtime::player::ClipLaunch;
use crate::realtime::relay::{RelayedRequests, RelayedRoute};
#[cfg(feature = "testing")]
use crate::realtime::test_clock::TestClock;
#[cfg(feature = "testing")]
use crate::realtime::timeline::TimelineEvent;
use crate::realtime::timeline::TrackOutput;
use crate::realtime::transport::{
    built_in_route, device_of, fluidsynth_route, instrument, plugin_route, routes, PlaybackEnd,
    Transport,
};

/// The scene the copy plays, and the General MIDI channel the preview takes, the last melodic one.
const PREVIEW_SCENE: usize = 0;
const PREVIEW_CHANNEL: u8 = 15;
/// How long a voice that is heard alone has to ring.
const HIT_STEP_SIZE: Rational = Rational::whole(1);
/// A beat's step, a scale's notes each taking one.
const BEAT_STEP_SIZE: Rational = Rational::from_lowest_terms(1, 4);
const ONE_PASS: i64 = 1;

/// A sound is tried once through.
const TRIAL_PASSES: i64 = 1;
/// A sound is tried by a run up and down C major in eighth notes from the C an octave below middle C, as the text UI
/// tried it.
const TRIAL_STEP_SIZE: Rational = Rational::from_lowest_terms(1, 8);
const TRIAL_LOWEST_NOTE: i64 = 48;

/// The built-in synth of Listen's engine a key on no track plays.
const KEYS_SYNTH: usize = 0;

/// What the preview plays: a pattern of the set, an instrument's preview pattern through the instrument, a scale, a
/// pattern's note, a General MIDI sound being tried, or a kit's voice hit, each by what tells it from another.
#[derive(Clone, Debug, PartialEq)]
pub enum PreviewSource {
    Pattern(PatternToHear),
    /// An instrument's preview pattern through the instrument, by its key.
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

    /// Whether a Listen started it; else it is a note or a voice heard as it was written.
    pub fn is_listen(&self) -> bool {
        !matches!(self, PreviewSource::Note(_) | PreviewSource::Voice(_))
    }
}

/// A pattern to listen to, and the track of the clip that its editor was opened from, if it was.
#[derive(Clone, Debug, PartialEq)]
pub struct PatternToHear {
    pub pattern: String,
    pub opened_track: Option<TrackId>,
}

impl PatternToHear {
    /// The instrument the pattern is listened to on.
    pub(crate) fn instrument(&self, document: &Document) -> ListenInstrument {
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
pub struct PatternPreview {
    transport: Transport,
    playing: Option<PreviewSource>,
    scale: Option<String>,
    /// The key of the instrument heard last; none where the set has none by the one heard.
    instrument: Option<String>,
}

impl Default for PatternPreview {
    /// A preview that plays nothing yet, whose notes on a plugin go into the song's engine (4056 A).
    fn default() -> PatternPreview {
        PatternPreview {
            transport: Transport::default().relaying(),
            playing: None,
            scale: None,
            instrument: None,
        }
    }
}

impl PatternPreview {
    /// Why a pattern cannot be listened to, for the status line, or None when it can: the instrument found for it cannot
    /// sound.
    pub fn refusal(document: &Document, listened: &PatternToHear) -> Option<Refused> {
        Self::instrument_refusal(document, listened.instrument(document).key()?)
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
    ) -> Result<(), PlaybackError> {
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
        self.now_playing(PreviewSource::Pattern(listened.clone()), instrument.key(), scale);
        Ok(())
    }

    /// Play a scale once, a note a beat on the way up from its root to the octave above (scale_run), through an
    /// instrument, in place of whatever the preview played.
    pub fn play_scale(
        &mut self,
        document: &Document,
        scale: &str,
        instrument: &ListenInstrument,
    ) -> Result<(), PlaybackError> {
        self.stop();
        let pattern = run_pattern(&scale_run(document.setlist(), scale), BEAT_STEP_SIZE);
        let setting = instrument_setting(instrument);
        let one = one_clip_copy(document, &TrialPattern::chromatic(&pattern, &setting))?;
        self.play_one_clip(document, &one, pattern_route(&one.copy, instrument, one.track))?;
        let source = PreviewSource::Scale(scale.to_string());
        self.now_playing(source, instrument.key(), Some(scale.to_string()));
        Ok(())
    }

    /// Try a General MIDI sound once, by its number: the run a sound is tried with (`sound_run`), through an
    /// instrument's own route with its program set to the sound, in place of whatever the preview played.
    pub fn play_sound(
        &mut self,
        document: &Document,
        instrument: &str,
        sound: i64,
    ) -> Result<(), PlaybackError> {
        self.stop();
        let (one, route) = sound_trial(document, instrument, sound)?;
        self.play_one_clip(document, &one, route)?;
        self.now_playing(PreviewSource::Sound(sound), Some(instrument), None);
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
    ) -> Result<(), PlaybackError> {
        self.stop();
        let instrument = listened.instrument(document);
        let mut alone = document_on(document.setlist().clone(), document.current_song_name());
        alone
            .change_pattern(&listened.pattern, |pattern| Ok(pattern.take_steps(steps)?))
            .map_err(|refused| PlaybackError::new(refused.lines.concat()))?;
        let one = pattern_copy(&alone, listened, &instrument)?;
        self.play_one_clip(document, &one, pattern_route(&one.copy, &instrument, one.track))?;
        self.now_playing(PreviewSource::Note(listened.pattern.clone()), instrument.key(), None);
        Ok(())
    }

    /// Play one hit of a kit pattern's sound, by its number and at a velocity, through the instrument the pattern is
    /// listened to on.
    pub fn play_voice(
        &mut self,
        document: &Document,
        listened: &PatternToHear,
        hit: (i64, i64),
    ) -> Result<(), PlaybackError> {
        self.play_hit(document, &listened.instrument(document), hit)
    }

    /// Play one hit of a kit's sound, by its number and at a velocity, through the kit's instrument, by its key.
    pub fn play_drum(
        &mut self,
        document: &Document,
        instrument: &str,
        hit: (i64, i64),
    ) -> Result<(), PlaybackError> {
        self.play_hit(document, &ListenInstrument::Held(instrument.to_string()), hit)
    }

    /// Play one hit of a sound, by its number and at a velocity, through an instrument, in place of whatever the preview
    /// played.
    fn play_hit(
        &mut self,
        document: &Document,
        instrument: &ListenInstrument,
        (sound, velocity): (i64, i64),
    ) -> Result<(), PlaybackError> {
        self.stop();
        let setting = instrument_setting(instrument);
        let pattern = one_hit_pattern(sound, velocity);
        let one = one_clip_copy(document, &TrialPattern::chromatic(&pattern, &setting))?;
        self.play_one_clip(document, &one, pattern_route(&one.copy, instrument, one.track))?;
        self.now_playing(PreviewSource::Voice(sound), instrument.key(), None);
        Ok(())
    }

    /// Hear a one-pattern copy of the set once through the preview's scene, on a route, following the set's edits.
    fn play_one_clip(
        &mut self,
        document: &Document,
        one: &OneClip,
        route: TrackOutput,
    ) -> Result<(), PlaybackError> {
        self.transport.play_routed(
            &one.copy,
            ClipLaunch { scene: PREVIEW_SCENE, tracks: vec![one.track], forever: false },
            vec![(one.track, route)],
        )?;
        self.transport.follows_revision(document.revision());
        Ok(())
    }

    /// What the preview now plays, in place of what it played, the instrument it is heard through, by its key, and the
    /// scale it is heard in, where it has them.
    fn now_playing(
        &mut self,
        source: PreviewSource,
        instrument: Option<&str>,
        scale: Option<String>,
    ) {
        self.playing = Some(source);
        self.instrument = instrument.map(str::to_string);
        self.scale = scale;
    }

    /// Meter an instrument, by its key, where the preview last played it; else nothing.
    pub(crate) fn meter(&mut self, instrument: Option<&str>) {
        let is_metered = instrument.is_some() && self.instrument.as_deref() == instrument;
        self.transport.meter(|_, _| is_metered);
    }

    /// The spectrum and the newest note of the instrument metered; none where none is, or before the first is told.
    pub(crate) fn output(&self) -> Option<OutputReading> {
        self.transport.output()
    }

    /// What Listen played on a plugin since last asked, for the song's engine, which plays every plugin (4056 A); none
    /// where it played nothing there.
    pub(crate) fn take_relayed(&mut self) -> Option<RelayedRequests> {
        self.transport.take_relayed()
    }

    /// Why an instrument cannot be listened to, for the status line, or None when it can: it is off, its device is missing
    /// or not connected, or FluidSynth is not installed for it.
    pub fn instrument_refusal(document: &Document, name: &str) -> Option<Refused> {
        let held = instrument(document, name)?;
        if held.is_built_in() || held.played_plugin().is_some() {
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
    pub fn play_instrument(
        &mut self,
        document: &Document,
        name: &str,
    ) -> Result<(), PlaybackError> {
        self.stop();
        let OneClip { copy, track, scale } = instrument_copy(document, name)?;
        let route = instrument_route(&copy, name, track);
        self.transport.play_routed(
            &copy,
            ClipLaunch { scene: PREVIEW_SCENE, tracks: vec![track], forever: true },
            vec![(track, route)],
        )?;
        self.transport.follows_revision(document.revision());
        self.now_playing(PreviewSource::Instrument(name.to_string()), Some(name), scale);
        Ok(())
    }

    /// Draw each new play's seed from one seeded from this, so that a test of a random outcome plays the same each time.
    #[cfg(feature = "testing")]
    pub fn seed_plays(&mut self, seed: i64) {
        self.transport.seed_plays(seed);
    }

    /// Run what the preview plays on a test's clock from now on.
    #[cfg(feature = "testing")]
    pub fn use_test_clock(&mut self, clock: &TestClock) {
        self.transport.use_test_clock(clock);
    }

    /// The events the preview's sender was given and has not been told to forget, for a test of what is heard.
    #[cfg(feature = "testing")]
    pub fn sent_events(&self) -> &[TimelineEvent] {
        self.transport.sent_events()
    }

    /// Stop what the preview plays.
    pub fn stop(&mut self) {
        self.transport.stop_all();
        self.playing = None;
    }

    /// Why the preview ended by itself, once.
    pub(crate) fn take_ended(&mut self) -> Option<PlaybackEnd> {
        self.transport.take_ended()
    }

    /// Lose the sound output as an unplugged one is lost, for a test of what a person is told.
    #[cfg(feature = "testing")]
    pub(crate) fn lose_output(&self) {
        self.transport.lose_output();
    }

    /// Silence the preview's built-in sound; an output the safety guard has muted sounds again.
    pub(crate) fn silence(&mut self) {
        self.stop();
        self.transport.silence_channels(&[]);
    }

    /// Whether the safety guard has muted the preview's output since last asked.
    pub(crate) fn take_newly_muted(&self) -> bool {
        self.transport.take_newly_muted()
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
        self.instrument = instrument.key().map(str::to_string);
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
            return Some(problem.into_message());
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

    /// The route a key on an instrument, by its key, goes to in Listen's engine while Listen plays the instrument there;
    /// none while it does not, or sends what it plays into the song's engine, which plays the instrument whole.
    pub(crate) fn key_route(&self, instrument: &str) -> Option<TrackOutput> {
        let is_heard = self.playing().is_some() && self.instrument.as_deref() == Some(instrument);
        let route = self.transport.first_route().filter(|_| is_heard)?;
        (!self.transport.is_relaying()).then_some(route)
    }

    /// Send what Listen plays from now on into the song's engine, on the route that engine plays the instrument
    /// through, or with none play it in Listen's own.
    pub(crate) fn relay_to_song(&mut self, onto: Option<RelayedRoute>) {
        self.transport.relay_events(onto);
    }

    /// Make Listen's engine ready to sound a key on an instrument on no track of the song, without playing anything
    /// (4041 A): its built-in synth, else the route Listen takes outside llamatron; the route the key goes to.
    pub(crate) fn ready_for_key(
        &mut self,
        document: &Document,
        played: &KeyInstrument,
        tempo: f64,
    ) -> Result<TrackOutput, PlaybackError> {
        let route = match played.instrument.is_built_in() {
            true => built_in_route("", KEYS_SYNTH),
            false => outside_route(Some(&played.instrument), played.kind.is_drum()),
        };
        let track = TrackId::first_free(std::iter::empty());
        let routed =
            RoutedInstrument { route: route.clone(), instrument: &played.instrument, key: None };
        self.transport.ready_for_keys(document, &[(track, routed)], tempo)?;
        Ok(route)
    }

    /// Listen's transport, for a test of what its engine was sent.
    #[cfg(feature = "testing")]
    pub(crate) fn transport(&self) -> &Transport {
        &self.transport
    }

    /// Listen's transport, for the keys' notes sent into its engine.
    pub(crate) fn transport_mut(&mut self) -> &mut Transport {
        &mut self.transport
    }
}

/// The instrument a MIDI input is tried on (3640 A): FluidSynth's piano where FluidSynth is installed, else a new
/// melodic track's, which starts on Basic.
pub(crate) fn trial_instrument() -> Instrument {
    match fluidsynth_installed() {
        true => Instrument::piano(),
        false => Instrument::starting(TrackType::Normal),
    }
}

/// A copy of the set whose current song holds one scene, the pattern's clip on a track made for it, for as many passes
/// as its direction takes to come round, in the scale of the first clip that uses it or the song's, at the Default
/// velocity of the track its page was opened from, else the song's (1586 A); with the track's name and the scale.
fn pattern_copy(
    document: &Document,
    listened: &PatternToHear,
    instrument: &ListenInstrument,
) -> Result<OneClip, PlaybackError> {
    let pattern = listened.pattern.as_str();
    let setlist = document.setlist();
    let song_name = document.current_song_name().to_string();
    let held = setlist.pattern(pattern).ok_or_else(|| PlaybackError::not_found(pattern))?;
    let kind = held.get(&TRACK_TYPE);
    let scales = if kind.is_drum() {
        Vec::new()
    } else {
        scales_of_pattern(setlist, document.song(), pattern)
    };
    let scale = scales.first().cloned();
    let passes = passes_to_come_round(held.step_count() as usize, held.get(&DIRECTION));
    let track = preview_track_name(document);
    let setting = instrument_setting(instrument);
    let clip = PreviewClip {
        track: &track,
        instrument: &setting,
        kind,
        pattern,
        passes,
        scale: scale.as_deref(),
        default_velocity: Some(document.song().default_velocity_of(listened.opened_track)),
    };
    let (copy, track) = one_clip_set(setlist.clone(), &song_name, &clip)?;
    Ok(OneClip { copy, track, scale })
}

/// A copy of the set that plays an instrument's preview pattern, or the one it would start with, on a track of its own
/// through the instrument made ready to be tried: a drum pattern under no scale, any other under the preview's scale.
fn instrument_copy(document: &Document, name: &str) -> Result<OneClip, PlaybackError> {
    let mut ready = document.setlist().clone();
    ready.change_instrument(name, |held| {
        held.prepare_to_try();
        Ok(())
    })?;
    let document = &document_on(ready, document.current_song_name());
    let held = instrument(document, name).ok_or_else(|| PlaybackError::not_found(name))?;
    let pattern = match held.preview() {
        Some(preview) => preview.to_data(),
        None => starting_preview(
            preview_kind(document.setlist(), name).ok_or_else(|| PlaybackError::not_found(name))?,
        ),
    };
    let setting = instrument_setting(&ListenInstrument::Held(name.to_string()));
    let chromatic = TrialPattern::chromatic(&pattern, &setting);
    let trial = TrialPattern { scale: held.preview_scale().or(chromatic.scale), ..chromatic };
    one_clip_copy(document, &trial)
}

/// A pattern's data to play for a number of passes, through an instrument, in a scale unless it is of drums.
#[derive(Clone, Copy)]
struct TrialPattern<'a> {
    pattern: &'a Data,
    passes: i64,
    instrument: &'a Instrument,
    scale: Option<&'a NamedScale>,
}

impl<'a> TrialPattern<'a> {
    /// A pattern played once in the hidden chromatic scale on C.
    fn chromatic(pattern: &'a Data, instrument: &'a Instrument) -> TrialPattern<'a> {
        TrialPattern { pattern, passes: TRIAL_PASSES, instrument, scale: preview_scale() }
    }
}

/// A copy of the set whose current song holds one scene, a trial's pattern on a track made for it: the pattern added
/// under a name of its own, a drum pattern under no scale and any other under a copy of the trial's scale; an edit heard
/// at the pattern's next pass.
fn one_clip_copy(document: &Document, trial: &TrialPattern<'_>) -> Result<OneClip, PlaybackError> {
    let TrialPattern { pattern, passes, instrument, scale: preview_scale } = *trial;
    let setlist = document.setlist();
    let song_name = document.current_song_name().to_string();
    let held = Pattern::from_data(pattern)?;
    let kind = held.get(&TRACK_TYPE);
    let pattern_name = unique_name(
        names::MSG_PREVIEW_PATTERN_NAME,
        &item_names(setlist, SetSectionWords::PATTERNS),
    );
    let mut copy = setlist.clone();
    copy.add_item(SetSectionWords::PATTERNS, &pattern_name, Item::Pattern(held))?;
    let mut scale = None;
    if let (false, Some(preview_scale)) = (kind.is_drum(), preview_scale) {
        let name = unique_name(
            names::MSG_PREVIEW_SCALE_NAME,
            &item_names(setlist, SetSectionWords::SCALES),
        );
        copy.add_item(SetSectionWords::SCALES, &name, Item::Scale(preview_scale.clone()))?;
        scale = Some(name);
    }
    let track = preview_track_name(document);
    let clip = PreviewClip {
        track: &track,
        instrument,
        kind,
        pattern: &pattern_name,
        passes,
        scale: scale.as_deref(),
        default_velocity: None,
    };
    let (copy, track) = one_clip_set(copy, &song_name, &clip)?;
    Ok(OneClip { copy, track, scale })
}

/// The name of a preview's new track: a name no track of the song has.
fn preview_track_name(document: &Document) -> String {
    let names: Vec<String> = document.song().tracks().iter().map(Track::name).collect();
    unique_name(names::MSG_PREVIEW_TRACK_NAME, &names)
}

/// The one clip a preview's song plays: its new track, the track's instrument, the track's kind, the pattern, its
/// passes, its scale, and the track's Default velocity if it names one.
struct PreviewClip<'a> {
    track: &'a str,
    instrument: &'a Instrument,
    kind: TrackType,
    pattern: &'a str,
    passes: i64,
    scale: Option<&'a str>,
    default_velocity: Option<i64>,
}

/// The instrument of a preview's track: a use of the track that has the instrument, a new track's, or the one a MIDI
/// input is tried on.
fn instrument_setting(instrument: &ListenInstrument) -> Instrument {
    match instrument {
        ListenInstrument::New(kind) => Instrument::starting(*kind),
        ListenInstrument::Trial => trial_instrument(),
        ListenInstrument::Held(key) => {
            let owner = InstrumentOwner::of_key(key).map(|owner| owner.track);
            Instrument::through_track(owner.unwrap_or_default())
        }
    }
}

/// A set, as a copy made for a preview, with its song of a name holding one scene of a preview's clip, as a document
/// on that song; with the id of the clip's track.
fn one_clip_set(
    mut copy: Setlist,
    song_name: &str,
    preview: &PreviewClip<'_>,
) -> Result<(Document, TrackId), PlaybackError> {
    let song = copy.song_mut(song_name).ok_or_else(|| PlaybackError::not_found(song_name))?;
    let track = one_clip_song(song, preview)?;
    Ok((document_on(copy, song_name), track))
}

/// A set, as a copy made for a preview, as a document on its song of a name.
fn document_on(copy: Setlist, song_name: &str) -> Document {
    let mut copy = Document::new(copy, None);
    copy.select_song(song_name);
    copy
}

/// Make a song hold one scene of a preview's clip, on a new track after its own, an edit heard at the clip's restart;
/// the new track's id.
fn one_clip_song(song: &mut Song, preview: &PreviewClip<'_>) -> Result<TrackId, ValueError> {
    let PreviewClip { track, instrument, kind, pattern, passes, scale, default_velocity } =
        *preview;
    let id = song.add_track(&NewTrack { name: track, place: None, kind }, instrument.clone());
    if let (Some(added), Some(velocity)) = (song.track_mut(id), default_velocity) {
        added.set(&DEFAULT_VELOCITY, Some(velocity))?;
    }
    while !song.scenes().is_empty() {
        song.remove_scene(PREVIEW_SCENE);
    }
    song.add_scene(PREVIEW_SCENE, "");
    let mut clip = ClipSlot::playing(pattern)?;
    if passes != ONE_PASS {
        clip.set_repeat(Some(passes))?;
    }
    clip.set(&CLIP_SCALE, scale.map(str::to_string))?;
    song.put_clip(PREVIEW_SCENE, id, clip);
    song.set(&LIVE_RESPONSIVENESS, ClosedSet::from_word(LiveResponsivenessWords::CLIP_RESTART))?;
    Ok(id)
}

/// The names of a section's items, in order.
fn item_names<'a>(setlist: &'a Setlist, section: &str) -> Vec<&'a str> {
    setlist.items(section).iter().map(|(name, _)| name.as_str()).collect()
}

/// The data of a kit pattern that hits one sound on its only step.
fn one_hit_pattern(sound: i64, velocity: i64) -> Data {
    let voice = Data::map_of(vec![
        (KitVoiceWords::SOUND, Data::whole(sound)),
        (file_format::PatternRowWords::VELOCITY, Data::List(vec![Data::whole(velocity)])),
    ]);
    Data::map_of(vec![
        (PatternWords::STEPS, Data::Whole(1)),
        (PatternWords::STEP_SIZE, Data::fraction(HIT_STEP_SIZE)),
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
) -> Result<(OneClip, TrackOutput), PlaybackError> {
    let pattern = run_pattern(&sound_run(), TRIAL_STEP_SIZE);
    let setting = instrument_setting(&ListenInstrument::Held(instrument.to_string()));
    let one = one_clip_copy(document, &TrialPattern::chromatic(&pattern, &setting))?;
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
fn run_pattern(numbers: &[i64], step_size: Rational) -> Data {
    let mut data = Data::Map(Vec::new());
    data.set(PatternWords::STEPS, Data::Whole(numbers.len() as i128));
    data.set(file_format::SetlistWords::STEP_SIZE, Data::fraction(step_size));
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
    let place = PluginPlace::from_instrument_key(copy.setlist(), name);
    let plugin = song_plugins(copy).into_iter().find(|plugin| Some(plugin.place) == place);
    if let (Some(plugin), Some(held)) = (plugin, held) {
        return plugin_route(held, plugin.slot);
    }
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
/// on the preview's channel, so that the song's own tracks keep theirs, a drum on the drums' channel, or its device and
/// channel.
pub(crate) fn outside_route(held: Option<&Instrument>, is_drum: bool) -> TrackOutput {
    if let Some(sampled) = held.filter(|held| held.uses_fluidsynth()) {
        let channel = if is_drum { DRUM_CHANNEL } else { PREVIEW_CHANNEL };
        // Every preview shares the channel, so the pan in effect is always sent, the middle included.
        let pan = Some(sampled.pan_control_in_effect());
        return TrackOutput { pan, ..fluidsynth_route(sampled, channel, 0.0) };
    }
    let device = held.and_then(device_of).unwrap_or_default();
    device_route(device, held.and_then(|own| own.own(&CHANNEL)).map(i128::from))
}

/// A route to a MIDI device on a channel counted from 1, the first where none is written.
fn device_route(device: String, channel: Option<i128>) -> TrackOutput {
    TrackOutput {
        port: device,
        channel: channel.map_or(1, |channel| channel as i64) - MIN_CHANNEL,
        program: None,
        pan: None,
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
    match instrument.key() {
        Some(key) => instrument_route(copy, key, track),
        None => {
            let held = InstrumentOwner { song: copy.current_song_name(), track };
            instrument_route(copy, &held.key(), track)
        }
    }
}

#[cfg(test)]
mod tests {
    use llamatron_document::testing::found::track_named;
    use llamatron_document::testing::sets::read_set;
    use llamatron_document::testing::test_names::{LEAD, NOWHERE};
    use llamatron_math::rational::Rational;
    use llamatron_midi::MIDDLE_C;
    use llamatron_model::file::constants::file_format::ChordQualityWords;
    use llamatron_model::objects::choices::sound_engine::SoundEngine;
    use llamatron_model::objects::instrument::listened_instrument::scale_instrument;
    use llamatron_model::objects::instrument::previews::{preview_key, PreviewKind};
    use llamatron_model::objects::instrument::sound::Sound;
    use llamatron_model::objects::instrument::{DEVICE, PREVIEW_WORDS, SOUND, SOUND_ENGINE};
    use llamatron_model::objects::pattern::{load_pattern_over, FADE_IN};
    use llamatron_model::objects::setlist::Item;
    use llamatron_model::objects::song;
    use llamatron_strings::synths::MSG_PREVIEW_WORDS;
    use llamatron_synthesis::constants::spec;
    use llamatron_synthesis::synth::oscillators::speech::SpeechCue;
    use llamatron_synthesis::synth::sound::SynthSound;

    use super::*;
    use crate::launches::Playback;
    use crate::realtime::score::PlayableSong;
    use crate::realtime::timeline::{
        gain_controls, ControlValue, TimelineEvent, CONTROL_CHANGE, FADE_COARSE, FADE_FINE, NOTE_ON,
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
        track.set(&DEFAULT_VELOCITY, Some(softer)).expect("a velocity");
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

    /// The tests' set with a Speech instrument on the lead, by its key: saying a line a pass or a word a note, its
    /// Preview words those given, else those it starts with.
    fn with_speech(cue: SpeechCue, words: Option<&str>) -> (Document, String) {
        let mut document = Document::new(read_set("pages/listening.yml"), None);
        let lead = track_named(document.song(), LEAD).expect("the lead");
        let key = InstrumentOwner { song: document.current_song_name(), track: lead }.key();
        let oscillators = Data::map_of(vec![
            (spec::TYPE, Data::text(spec::SPEECH)),
            (spec::NOTE_TRIGGER, Data::Bool(cue == SpeechCue::EachNote)),
        ]);
        let sound = Data::map_of(vec![(spec::OSCILLATORS, oscillators)]);
        let sound = SynthSound::from_data(&sound);
        document.change_set(|setlist| {
            let changed = setlist.change_instrument(&key, |held| {
                held.set(&SOUND, Some(sound))?;
                held.set(&PREVIEW_WORDS, words.map(|words| vec![words.to_string()]))
            });
            changed.expect("the lead takes Speech");
        });
        (document, key)
    }

    /// What an instrument's Listen says in one time through its preview: the pitch of each piece of Words, and the
    /// piece; with every pitch it plays, in order.
    fn said_by_listen(document: &Document, name: &str) -> (Vec<(i64, String)>, Vec<i64>) {
        let OneClip { copy, track, .. } = instrument_copy(document, name).expect("the copy");
        let route = instrument_route(&copy, name, track);
        let score = PlayableSong::new(copy.setlist(), copy.song(), &[(track, route)], None)
            .expect("the copy renders");
        let held = instrument(&copy, name).expect("the lead's instrument");
        let lines = copy.setlist().words_lines(held);
        let pieces = Sound::of(held).speech_cue().pieces(&lines);
        let events = score.clip_events(PREVIEW_SCENE, track);
        let started = events.iter().filter(|event| event.kind == NOTE_ON);
        let said = started.clone().filter_map(|event| {
            let said = event.details.words_line?;
            Some((event.number, pieces[usize::from(said.line)].to_string()))
        });
        let pitches = started.filter(|event| event.details.words_line.is_none());
        (said.collect(), pitches.map(|event| event.number).collect())
    }

    /// A Speech instrument is listened to on one pitch, C3, saying the Preview words it starts with, all of them at once
    /// or, under Note trigger, one after another; and those typed in their place.
    #[test]
    fn listen_says_a_speech_instruments_preview_words_on_one_pitch() {
        let c3 = MIDDLE_C;
        for (cue, expected) in [
            (SpeechCue::EachPass, vec![MSG_PREVIEW_WORDS]),
            (SpeechCue::EachNote, MSG_PREVIEW_WORDS.split_whitespace().collect::<Vec<&str>>()),
        ] {
            let (document, key) = with_speech(cue, None);
            let before = document.setlist().clone();
            let (said, pitches) = said_by_listen(&document, &key);
            let expected: Vec<(i64, String)> =
                expected.into_iter().map(|piece| (c3, piece.to_string())).collect();
            assert_eq!(said, expected, "{cue:?}");
            assert!(!pitches.is_empty() && pitches.iter().all(|pitch| *pitch == c3), "{pitches:?}");
            assert_eq!(*document.setlist(), before, "nothing is written into the set");
        }
        let own = "hello";
        let (document, key) = with_speech(SpeechCue::EachPass, Some(own));
        let (said, pitches) = said_by_listen(&document, &key);
        assert_eq!(said, [(c3, own.to_string())]);
        assert_eq!(pitches, [c3]);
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
            one_clip_copy(&document, &TrialPattern::chromatic(&pattern, &setting))
                .expect("the scale's copy");
        let route = pattern_route(&copy, &instrument, track);
        let score = PlayableSong::new(copy.setlist(), copy.song(), &[(track, route)], None)
            .expect("the copy renders");
        let events = score.clip_events(PREVIEW_SCENE, track);
        let notes: Vec<i64> =
            events.iter().filter(|event| event.kind == NOTE_ON).map(|event| event.number).collect();
        assert_eq!(notes, G_MAJOR_RUN, "G A B C D E F# G");
        let mut playback = Playback::default();
        playback.use_test_clock(&TestClock::default());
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
        let eighth = TRIAL_STEP_SIZE;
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
        const OVER: Rational = Rational::from_lowest_terms(1, 8);
        let (pattern, silent, full, over) = ("shared tune", 0, 100, OVER);
        let gains_heard = |fade_over: Option<Rational>| {
            let mut document = Document::new(read_set("pages/listening.yml"), None);
            if let Some(over) = fade_over {
                document.change_set(|setlist| {
                    let held = setlist.pattern_mut(pattern).expect("the pattern");
                    held.set(&FADE_IN.start, Some(silent)).expect("a start");
                    held.set(&FADE_IN.end, Some(full)).expect("an end");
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
            let parts: Vec<ControlValue> = events
                .iter()
                .filter(|event| event.kind == CONTROL_CHANGE)
                .filter(is_fade)
                .map(|event| ControlValue { number: event.number, value: event.value })
                .collect();
            let coarse_and_fine = 2;
            parts.chunks(coarse_and_fine).map(|pair| [pair[0], pair[1]]).collect::<Vec<_>>()
        };
        let faded = gains_heard(Some(over));
        let silence = gain_controls(0.0);
        let full_gain = gain_controls(1.0);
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
