// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person starts playing, as every front end starts it: the song from a scene, a clip on its own once or looped
//! to listen to it, a pattern or an instrument listened to on its own, a MIDI keyboard's keys held, each refused where
//! nothing can play and answered with what to say; what plays now; and the ticks that plan what plays ahead. One
//! `Playback` has the song's transport and the pattern preview, each with an engine of its own, and the keys that are
//! down, whose notes go into the engine that plays their instrument now; it reads the open set and never changes it.

#[cfg(feature = "testing")]
use std::path::{Path, PathBuf};
use std::time::Instant;

use llamatron_backend::engine::metering::OutputReading;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_document::Document;
use llamatron_engine::pattern_plays::PlayingPlace;
use llamatron_model::addresses::sound_addresses::SoundOwner;
use llamatron_model::objects::global::audio_output::ChosenOutput;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::listened_instrument::{
    instrument_key, scale_instrument, ListenInstrument,
};
use llamatron_model::objects::instrument::owner::{instrument_label, InstrumentOwner};
use llamatron_model::objects::instrument::previews::preview_instrument;
use llamatron_model::objects::midi_devices::MidiDevice;
use llamatron_model::objects::pattern::notes::note_span;
use llamatron_model::objects::plugin_effects::track_plugin_effects;
use llamatron_model::objects::plugin_places::PluginPlace;
use llamatron_model::objects::song::TEMPO;
#[cfg(feature = "testing")]
use llamatron_plugin_host::shared_block::SharedBlock;
use llamatron_strings::{fill, messages, named};
use llamatron_synthesis::mixers::MUTE;

use crate::error::PlaybackError;
use crate::plugins::{LoadingPlugin, PluginFollower, PluginNews};
use crate::realtime::device_routes::midi_device_of;
use crate::realtime::heard_inputs::{
    has_heard_inputs, heard_inputs, input_problem_text, InterfaceList,
};
use crate::realtime::key_moves::{start_after_moves, NoteTimes};
use crate::realtime::key_strokes::KeyMoment;
use crate::realtime::keys::{
    hand_wait, KeyDown, KeyEngine, KeyInstrument, KeyWords, Keys, NoteMoves, PlacedKey, SoundingKey,
};
use crate::realtime::latency_measurement::LatencyMeasurement;
use crate::realtime::output_meter::OutputMeter;
use crate::realtime::player::{ClipLaunch, PlayPlace};
use crate::realtime::preview::{PatternPreview, PatternToHear, PreviewSource};
use crate::realtime::relay::RelayedRoute;
use crate::realtime::sound_output::{choose_saved_output, find_sound_output};
#[cfg(feature = "testing")]
use crate::realtime::test_clock::TestClock;
use crate::realtime::timeline::{TrackOutput, NOTE_ON};
use crate::realtime::transport::{instrument, PlaybackEnd, Transport};
use crate::song_start::{SongStart, WaitingStart};

/// The open set's playback: the song's transport, the pattern preview, which plays beside it, and the keys of a MIDI
/// keyboard that are down.
#[derive(Default)]
pub struct Playback {
    transport: Transport,
    preview: PatternPreview,
    keys: Keys,
    /// The Listen whose notes go into the song's engine, while one plays.
    listen_on_song: Option<ListenOnSong>,
    meter: OutputMeter,
    plugins: PluginFollower,
    /// The start of the song that waits for its plugins to load, while one does.
    waiting: Option<WaitingStart>,
    /// What the plugins said since last asked that the session acts on: a pick loaded, a plugin's new state.
    plugin_news: Vec<PluginNews>,
    /// The sound inputs connected, which the song's MIDI devices are heard through.
    interfaces: InterfaceList,
    /// The revision of the set the song's engine was last made ready at to be heard while nothing plays.
    readied: Option<u64>,
    /// The measurement of a MIDI device's latency, while one is under way.
    measurement: Option<LatencyMeasurement>,
}

/// A Listen whose notes go into the song's engine: the key of the instrument it plays, and the revision of the set the
/// song's engine was last made ready at for it.
struct ListenOnSong {
    instrument: String,
    revision: u64,
}

/// What plays: the song or scenes of it, one clip started on its own, or the preview, which plays a pattern, an
/// instrument, a scale or a sound beside the song.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayedKind {
    Song,
    Clip,
    Preview,
}

/// What plays and where it is: for the song the seconds from its first scene, else those since it started.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlayingTime {
    pub kind: PlayedKind,
    pub seconds: f64,
}

impl Playback {
    /// What the plugins said since last asked that the session acts on: a pick loaded, a plugin's new state.
    pub fn take_plugin_news(&mut self) -> Vec<PluginNews> {
        std::mem::take(&mut self.plugin_news)
    }

    /// Load a plugin for a place, in the place's role, in place of its own, the set not changed until it loads in that
    /// role; what the status line says where it cannot start.
    pub fn pick_plugin(&mut self, place: PluginPlace, name: &str) -> Option<String> {
        self.plugins.pick(place, name)
    }

    /// The plugins that are loading now.
    pub fn loading_plugins(&self) -> Vec<LoadingPlugin> {
        self.plugins.loading()
    }

    /// End the load of the plugin picked for a place, the place's own plugin playing on.
    pub fn cancel_plugin_pick(&mut self, place: PluginPlace) {
        self.plugins.cancel_pick(place);
    }

    /// The name of the plugin that is loading for a place, the one picked there where the place's own loads too.
    pub fn loading_plugin(&self, place: PluginPlace) -> Option<String> {
        let mut loading = self.plugins.loading();
        loading.retain(|plugin| plugin.place == place);
        loading.pop().map(|plugin| plugin.name)
    }

    /// Whether a plugin of a document's song is loading, or is still to start after a change of it.
    pub fn is_waiting_for_plugins(&self, document: &Document) -> bool {
        self.plugins.is_waiting(document)
    }

    /// Whether a plugin that the song plays is loading, so that the song waits for it to start.
    pub(crate) fn is_song_loading(&self) -> bool {
        self.plugins.is_song_loading(Instant::now())
    }

    /// Whether the plugin of a place has loaded and plays.
    pub fn is_plugin_loaded(&self, place: PluginPlace) -> bool {
        self.plugins.is_loaded(place)
    }

    /// Open the own window of the plugin of a place, titled; whether one runs to open.
    pub fn open_plugin_window(&mut self, place: PluginPlace, title: &str) -> bool {
        self.plugins.open_window(place, title)
    }

    /// The folder of the block of each plugin that runs, for a test of what is unloaded.
    #[cfg(feature = "testing")]
    pub fn plugin_blocks(&self) -> Vec<PathBuf> {
        self.plugins.blocks()
    }

    /// How many spans the plugin of a block's folder has played, for a test of how many instruments play it.
    #[cfg(feature = "testing")]
    pub fn played_spans(block: &Path) -> u64 {
        SharedBlock::open(block).map_or(0, |block| block.last_finished())
    }

    /// The keys of a MIDI keyboard that are down, for a test of what they sound now.
    #[cfg(feature = "testing")]
    pub fn keys(&self) -> &Keys {
        &self.keys
    }

    /// The transport whose engine a key's note went into, for a test of what it was sent.
    #[cfg(feature = "testing")]
    pub fn key_transport(&self, engine: KeyEngine) -> &Transport {
        match engine {
            KeyEngine::Song => &self.transport,
            KeyEngine::Listen => self.preview.transport(),
        }
    }

    /// Whether the engine a key's note went into runs, for a test of what the keys sound through.
    #[cfg(feature = "testing")]
    pub fn is_key_engine_running(&self, engine: KeyEngine) -> bool {
        self.key_transport(engine).is_running()
    }

    /// Stop the sender of the engine a key's note went into, as the backend's thread stops when it fails, for a test that
    /// the next key starts it again.
    #[cfg(feature = "testing")]
    pub fn stop_key_sender(&mut self, engine: KeyEngine) {
        self.key_transport_mut(engine).stop_sender();
    }

    /// Sound a key of a MIDI keyboard on an instrument until it is let go, as hard as it was struck, in the engine that
    /// plays the instrument now (3962 A); a key that sounds already is struck again, and a key that plays no note on
    /// the instrument, or is on a muted track (4057), sounds nothing. Refused where the instrument cannot sound, or its
    /// engine does not start.
    pub fn press_key(
        &mut self,
        document: &Document,
        listened: &ListenInstrument,
        key: SoundingKey,
    ) -> Result<(), Refused> {
        if KeyInstrument::is_muted(document, listened) {
            return Ok(());
        }
        let held = listened.key();
        if let Some(refusal) =
            held.and_then(|held| PatternPreview::instrument_refusal(document, held))
        {
            return Err(refusal);
        }
        let played = KeyInstrument::of(document, listened)?;
        let Some(note) = played.note(document, key.note) else { return Ok(()) };
        let (engine, track, route) = self.key_engine(document, listened, &played)?;
        self.release_key(key.note);
        let words = KeyWords::of(document.setlist(), &played.instrument);
        let words_line = self.keys.next_words_line(listened, words);
        let sent = SoundingKey { note, velocity: key.velocity };
        let seconds = self.key_transport_mut(engine).now();
        let moment = KeyMoment { engine, track, seconds };
        let PlacedKey { mut marks, moved } = self.keys.place_key(&played.instrument, &moment, note);
        let moves = self.keys.move_notes(&moved, seconds).map(|NoteMoves { moment, events }| {
            self.key_transport_mut(engine).send_after(moment - seconds, events);
            moment
        });
        let lands = hand_wait(&played.instrument, &marks);
        let waits = start_after_moves(lands, seconds, moves);
        // What the moves delay it by is taken off its own wait in its strum, so that it is plucked as the strum has it.
        marks.style.strum = marks.style.strum.counted_from(waits - lands);
        let strum = self.keys.strum_order(&moment);
        let times = NoteTimes::new(seconds + waits, marks.style.strum);
        let down =
            KeyDown { key: key.note, sent, words_line, marks, waits, moment, strum, times, route };
        let struck = down.note(NOTE_ON, i64::from(key.velocity));
        self.key_transport_mut(engine).send_after(waits, vec![struck]);
        self.keys.press(down, listened, document.revision());
        Ok(())
    }

    /// The engine a key on an instrument goes into, made ready for it, with the track and the route the key plays
    /// through: Listen's while Listen plays the instrument; the song's, opened without starting the song, for a track's
    /// instrument the song plays; else Listen's (4041 A).
    fn key_engine(
        &mut self,
        document: &Document,
        listened: &ListenInstrument,
        played: &KeyInstrument,
    ) -> Result<(KeyEngine, TrackId, TrackOutput), PlaybackError> {
        let tempo = self.song_tempo(document);
        let held = listened.key();
        let listen_track = TrackId::first_free(std::iter::empty());
        if let Some(route) = held.and_then(|held| self.preview.key_route(held)) {
            return Ok((KeyEngine::Listen, listen_track, route));
        }
        let song = document.current_song_name();
        let owner = held.and_then(InstrumentOwner::of_key).filter(|owner| owner.song == song);
        if let Some(track) = owner.map(|owner| owner.track) {
            self.ready_song_engine(document)?;
            if let Some(route) = self.transport.route_of(track) {
                return Ok((KeyEngine::Song, track, route));
            }
        }
        let route = self.preview.ready_for_key(document, played, tempo)?;
        Ok((KeyEngine::Listen, listen_track, route))
    }

    /// The song's transport, for the recording of the song.
    pub(crate) fn transport_mut(&mut self) -> &mut Transport {
        &mut self.transport
    }

    /// The transport whose engine a key's note goes into.
    fn key_transport_mut(&mut self, engine: KeyEngine) -> &mut Transport {
        match engine {
            KeyEngine::Song => &mut self.transport,
            KeyEngine::Listen => self.preview.transport_mut(),
        }
    }

    /// Make the engine the keys last sounded ready again once the set has changed, so that a key that is down, and the
    /// release of a key let go, hear an edit at once; nothing while that engine's sender does not run.
    fn follow_keys(&mut self, document: &Document) {
        let engine = match self.keys.is_down_on(KeyEngine::Song) {
            true => KeyEngine::Song,
            false => KeyEngine::Listen,
        };
        if !self.key_transport_mut(engine).is_running() {
            return;
        }
        let Some(listened) = self.keys.take_edited(document.revision()) else { return };
        // A sound that cannot be compiled now plays on as it was, as a key that cannot sound says nothing.
        if let Ok(played) = KeyInstrument::of(document, &listened) {
            self.key_engine(document, &listened, &played).ok();
        }
    }

    /// Make the song's engine, which plays every plugin, ready to sound notes on the document's song without starting it,
    /// the plugins the set has now given to it first, so that no note reaches it before its plugin (3962 A, 4056 A).
    fn ready_song_engine(&mut self, document: &Document) -> Result<(), PlaybackError> {
        self.follow_plugins(document);
        let tempo = self.song_tempo(document);
        self.transport.ready_song_for_keys(document, tempo)
    }

    /// Start a Listen of an instrument, by its key: where only the song's engine plays the instrument whole
    /// (`is_played_on_song`), that engine is made ready as for a key on it, and what Listen plays goes into it as a
    /// key's notes do, on the route of the instrument's track there, the plugin never moving (4056 A, 4271).
    fn listen<T>(
        &mut self,
        document: &Document,
        listened: Option<&str>,
        start: impl FnOnce(&mut PatternPreview) -> Result<T, PlaybackError>,
    ) -> Result<T, PlaybackError> {
        let on_song = listened.filter(|key| is_played_on_song(document, key));
        self.listen_on_song = None;
        self.preview.relay_to_song(None);
        if let Some(key) = on_song {
            self.listen_on_song =
                Some(ListenOnSong { instrument: key.to_string(), revision: document.revision() });
            self.ready_listen_on_song(document)?;
        }
        let started = start(&mut self.preview)?;
        self.send_listen_on();
        Ok(started)
    }

    /// Make the song's engine ready again once the set has changed while Listen plays a plugin, so that Listen's notes
    /// there hear the edit; what the status line says where it cannot be.
    fn follow_listen(&mut self, document: &Document) -> Option<String> {
        let listening = self.listen_on_song.as_mut().filter(|_| self.preview.is_playing())?;
        if listening.revision == document.revision() {
            return None;
        }
        listening.revision = document.revision();
        self.ready_listen_on_song(document).err().map(PlaybackError::into_message)
    }

    /// Make the song's engine ready for the Listen whose notes go into it, and send them onto the route of its
    /// instrument's track there, where the song's engine has one.
    fn ready_listen_on_song(&mut self, document: &Document) -> Result<(), PlaybackError> {
        self.ready_song_engine(document)?;
        let Some(listening) = &self.listen_on_song else { return Ok(()) };
        let song = document.current_song_name();
        let owner =
            InstrumentOwner::of_key(&listening.instrument).filter(|owner| owner.song == song);
        let route = owner.and_then(|owner| self.transport.route_of(owner.track));
        self.preview.relay_to_song(route.as_ref().map(RelayedRoute::from_output));
        Ok(())
    }

    /// Send what Listen played on a plugin since last asked into the song's engine.
    fn send_listen_on(&mut self) {
        if let Some(relayed) = self.preview.take_relayed() {
            self.transport.send_relayed(relayed);
        }
    }

    /// Stop Listen, ending its notes in the song's engine too.
    fn stop_listen(&mut self) {
        self.preview.stop();
        self.send_listen_on();
    }

    /// The tempo the song plays at now, or the tempo it is written at while it does not play, in quarter notes a minute.
    fn song_tempo(&self, document: &Document) -> f64 {
        self.transport.tempo().unwrap_or_else(|| document.song().get(&TEMPO).to_float())
    }

    /// Let a key of a MIDI keyboard go, where it is down, ending its note in the engine it went into.
    pub fn release_key(&mut self, note: u8) {
        if let Some(down) = self.keys.release(note) {
            let transport = self.key_transport_mut(down.moment.engine);
            let seconds = transport.now();
            let ends = down.times.earliest_end(seconds + down.waits);
            transport.send_after(ends - seconds, vec![down.note_off()]);
            self.keys.note_release(&down, seconds);
        }
    }

    /// The song's transport, for what it plays now.
    pub fn transport(&self) -> &Transport {
        &self.transport
    }

    /// The pattern preview, for what it plays now.
    pub fn preview(&self) -> &PatternPreview {
        &self.preview
    }

    /// Draw each new play's seed, the song's and the preview's, from one seeded from this, so that a test of a
    /// random outcome plays the same each time.
    #[cfg(feature = "testing")]
    pub fn seed_plays(&mut self, seed: i64) {
        self.transport.seed_plays(seed);
        self.preview.seed_plays(seed);
    }

    /// Run what plays, the song and the pattern preview, and so a MIDI keyboard's keys, on a test's clock from now on, which
    /// stands still until the test moves it on, so that where a play head stands repeats exactly from run to run
    /// (3917 A).
    #[cfg(feature = "testing")]
    pub fn use_test_clock(&mut self, clock: &TestClock) {
        self.transport.use_test_clock(clock);
        self.preview.use_test_clock(clock);
    }

    /// Whether anything plays: the song, a clip or the pattern preview, or the song waits for its plugins to start.
    pub fn is_playing(&self) -> bool {
        self.is_song_started() || self.preview.is_playing()
    }

    /// Whether the song, a scene or a clip of it plays, or waits for its plugins to start.
    fn is_song_started(&self) -> bool {
        self.transport.is_playing() || self.waiting.is_some()
    }

    /// The scenes and clips of a document's current song queued to start, for their lights: those whose start waits for
    /// the song's plugins to load, else those that the song's transport is to start.
    pub fn queued_to_start(&self, document: &Document) -> Vec<PlayPlace> {
        match &self.waiting {
            Some(waiting) => waiting.places(document),
            None => self.transport.queued_to_start(),
        }
    }

    /// Whether a key of a MIDI keyboard is down, or was so lately that its sound may still be on its way.
    pub fn is_key_playing(&self) -> bool {
        self.keys.is_playing()
    }

    /// Whether an audio input may be heard at any moment, or lost: the document's current song plays through one, or a
    /// latency is measured.
    pub fn is_following_inputs(&self, document: &Document) -> bool {
        self.measurement.is_some() || has_heard_inputs(document)
    }

    /// Whether a Listen plays: a pattern, an instrument, a scale or a sound in the preview, or one clip looping, which
    /// a Listen and Arrange's Loop start alike.
    pub fn is_listening(&self) -> bool {
        self.preview.playing().is_some_and(PreviewSource::is_listen) || self.is_clip_looping()
    }

    /// Whether one clip loops on its own, or waits for its plugins to.
    fn is_clip_looping(&self) -> bool {
        match &self.waiting {
            Some(waiting) => waiting.start().is_clip_loop(),
            None => matches!(self.transport.looping_clips().as_slice(), [_]),
        }
    }

    /// Where a pattern plays now: in the pattern's Listen, else in a playing clip that plays it.
    pub fn playing_place(&self, pattern: &str) -> Option<PlayingPlace> {
        let place = self.preview.playing_place(pattern);
        place.or_else(|| self.transport.playing_place(pattern))
    }

    /// Start the song: refused where nothing can play or it does not start; else every preview stopped and the song
    /// started, or, where a plugin of it is loading and nothing of it plays yet, once its plugins have loaded; answered
    /// with what to say: that `what` starts at the next bar, or `message`.
    fn start_song(
        &mut self,
        document: &Document,
        start: SongStart,
        (what, message): (&str, &str),
    ) -> Result<String, Refused> {
        if let Some(refusal) = self.transport.refusal(document) {
            return Err(refusal);
        }
        self.stop_every_preview();
        self.follow_plugins(document);
        self.waiting = None;
        if !self.transport.is_playing() && self.is_song_loading() {
            self.waiting = Some(WaitingStart::new(document, start));
            return Ok(message.to_string());
        }
        match start.play(&mut self.transport, document)? {
            true => Ok(named(messages::MSG_STARTS_AT_NEXT_BAR, &[(fill::WHAT, what.into())])),
            false => Ok(message.to_string()),
        }
    }

    /// Start the song where its start waits and no plugin of it is loading any more; the start dropped where another
    /// song is the current one; what the status line says where it does not start.
    fn start_waiting_song(&mut self, document: &Document) -> Option<String> {
        let is_loading = self.is_song_loading();
        let is_over =
            |waiting: &mut WaitingStart| !is_loading || !waiting.is_of_current_song(document);
        let start = self.waiting.take_if(is_over)?.into_start(document)?;
        start.play(&mut self.transport, document).err().map(PlaybackError::into_message)
    }

    /// Stop the song, or its start that waits for its plugins.
    fn stop_song(&mut self) {
        self.waiting = None;
        self.transport.stop_all();
    }

    /// Play the current song from a scene, by its place.
    pub fn play_from_scene(
        &mut self,
        document: &Document,
        index: usize,
    ) -> Result<String, Refused> {
        let scene = document.song().scene_name(index);
        let message = Playback::playing_from(document, index);
        self.start_song(document, SongStart::Scene(index), (&scene, &message))
    }

    /// What playing from a scene, by its place, says once it starts at once.
    pub fn playing_from(document: &Document, index: usize) -> String {
        let scene = document.song().scene_name(index);
        named(messages::MSG_PLAYING_FROM, &[(fill::SCENE, scene.as_str().into())])
    }

    /// Play a scene's clip on a track on its own, once, as its scene would.
    pub fn play_clip(
        &mut self,
        document: &Document,
        index: usize,
        track: TrackId,
    ) -> Result<String, Refused> {
        let clip = Playback::clip_on_track(document, index, track);
        let message = named(messages::MSG_PLAYING_CLIP, &[(fill::CLIP, clip.as_str().into())]);
        let launch = ClipLaunch { scene: index, tracks: vec![track], forever: false };
        self.start_song(document, SongStart::Clips(launch), (&clip, &message))
    }

    /// Loop a scene's clip on a track on its own, to listen to it, after stopping whatever plays; a front end asks
    /// `clip_refusal` first.
    pub fn listen_to_clip(
        &mut self,
        document: &Document,
        index: usize,
        track: TrackId,
    ) -> Result<String, Refused> {
        let clip = Playback::clip_on_track(document, index, track);
        let words = [
            (fill::NAME, clip_name(document, index, track).into()),
            (fill::TRACK, document.song().track_name(track).into()),
        ];
        let message = named(messages::MSG_LISTENING, &words);
        let launch = ClipLaunch { scene: index, tracks: vec![track], forever: true };
        self.stop();
        self.start_song(document, SongStart::Clips(launch), (&clip, &message))
    }

    /// Loop clips of a scene, each on its track, again and again until stopped, after stopping whatever plays, so that
    /// one thing loops at a time (LOOP-1.1); `what` names them in the status.
    pub fn loop_clips(
        &mut self,
        document: &Document,
        launch: ClipLaunch,
        what: &str,
    ) -> Result<String, Refused> {
        self.stop();
        let message = named(messages::MSG_LOOPING, &[(fill::WHAT, what.into())]);
        self.start_song(document, SongStart::Clips(launch), (what, &message))
    }

    /// Loop the song from its first scene, again each time it ends, until stopped (LOOP-1.1).
    pub fn loop_song(&mut self, document: &Document) -> Result<String, Refused> {
        self.stop();
        let what = document.current_song_name().to_string();
        let message = named(messages::MSG_LOOPING, &[(fill::WHAT, what.as_str().into())]);
        self.start_song(document, SongStart::Loop, (&what, &message))
    }

    /// What plays now and how long it has, for the clock; none while nothing plays.
    pub fn playing_time(&self) -> Option<PlayingTime> {
        let preview = self.preview.transport().elapsed();
        let clip = self.transport.clips_elapsed();
        let time = |kind: PlayedKind| move |seconds: f64| PlayingTime { kind, seconds };
        preview
            .map(time(PlayedKind::Preview))
            .or_else(|| clip.map(time(PlayedKind::Clip)))
            .or_else(|| self.transport.elapsed().map(time(PlayedKind::Song)))
    }

    /// What loops now, as the clock names it (LOOP-1.3): the song where it loops, else the pattern a Listen loops, else
    /// the one clip looping, else the scene whose clips loop together; none where nothing loops.
    pub fn looping_name(&self, document: &Document) -> Option<String> {
        if self.transport.is_song_looping() {
            return Some(document.current_song_name().to_string());
        }
        if let Some(PreviewSource::Pattern(listened)) = self.preview.playing() {
            return Some(listened.pattern.clone());
        }
        match self.transport.looping_clips().as_slice() {
            [] => None,
            [PlayPlace { scene, track: Some(track) }] => Some(clip_name(document, *scene, *track)),
            [first, ..] => Some(document.song().scene_name(first.scene)),
        }
    }

    /// Why a track's clips cannot be listened to, by its instrument, or None where they can.
    pub fn clip_refusal(document: &Document, track: TrackId) -> Option<Refused> {
        let key = instrument_key(document.setlist(), document.current_song_name(), track)?;
        PatternPreview::instrument_refusal(document, &key)
    }

    /// A scene's clip on a track as a message names it, by its name and its track.
    pub fn clip_on_track(document: &Document, index: usize, track: TrackId) -> String {
        let name = document.song().track_name(track);
        let words =
            [(fill::NAME, clip_name(document, index, track).into()), (fill::TRACK, name.into())];
        named(messages::MSG_CLIP_ON_TRACK, &words)
    }

    /// Listen to a pattern on its own, again and again, as every front end's Listen does: an instrument's preview pattern
    /// through its instrument, any other through the instrument it is heard on, in place of the song where it plays;
    /// answered with what to say.
    pub fn listen_to_pattern(
        &mut self,
        document: &Document,
        listened: &PatternToHear,
    ) -> Result<String, Refused> {
        let pattern = listened.pattern.as_str();
        if let Some(instrument) = preview_instrument(pattern) {
            return self.listen_to_instrument(document, instrument);
        }
        if let Some(refusal) = PatternPreview::refusal(document, listened) {
            return Err(refusal);
        }
        self.stop_song();
        let key = listened.instrument(document);
        self.listen(document, key.key(), |preview| preview.play_pattern(document, listened))?;
        Ok(match self.preview.scale() {
            None => named(messages::MSG_LISTENING_TO_PATTERN, &[(fill::NAME, pattern.into())]),
            Some(scale) => named(
                messages::MSG_LISTENING_IN_SCALE,
                &[(fill::NAME, pattern.into()), (fill::SCALE, scale.into())],
            ),
        })
    }

    /// Hear one voice of a kit pattern's instrument at a velocity, as the pattern's Listen would play it; refused where
    /// the pattern cannot be heard.
    pub fn hear_voice(
        &mut self,
        document: &Document,
        listened: &PatternToHear,
        voice: (i64, i64),
    ) -> Result<(), Refused> {
        if let Some(refusal) = PatternPreview::refusal(document, listened) {
            return Err(refusal);
        }
        let key = listened.instrument(document);
        Ok(self
            .listen(document, key.key(), |preview| preview.play_voice(document, listened, voice))?)
    }

    /// Hear one note of a melodic pattern once, by the step it starts on, as the pattern's Listen would play it; refused
    /// where the pattern cannot be heard. While the preview plays something again and again, such as a pattern's
    /// Listen, the note is left to it, heard from its next time round, so that the listening goes on (2937).
    pub fn hear_note(
        &mut self,
        document: &Document,
        listened: &PatternToHear,
        start: usize,
    ) -> Result<(), Refused> {
        if let Some(refusal) = PatternPreview::refusal(document, listened) {
            return Err(refusal);
        }
        if self.preview.playing().is_some_and(|source| !source.is_heard_once()) {
            return Ok(());
        }
        let setlist = document.setlist();
        let span = setlist
            .pattern(&listened.pattern)
            .map_or(1, |pattern| note_span(pattern, start, setlist.pattern_step_size(pattern)));
        let steps: Vec<usize> = (start..start + span).collect();
        let key = listened.instrument(document);
        Ok(self
            .listen(document, key.key(), |preview| preview.play_note(document, listened, &steps))?)
    }

    /// Listen to a scale once, a note a beat on the way up from its root to the octave above, through the Default
    /// Preview Instrument (1485 B), in place of the song where it plays; answered with what to say, in the words a
    /// pattern's Listen says.
    pub fn listen_to_scale(&mut self, document: &Document, scale: &str) -> Result<String, Refused> {
        let instrument = scale_instrument(document.scope());
        let key = instrument.key();
        if let Some(refusal) = key.and_then(|key| PatternPreview::instrument_refusal(document, key))
        {
            return Err(refusal);
        }
        self.stop_song();
        self.listen(document, key, |preview| preview.play_scale(document, scale, &instrument))?;
        Ok(named(messages::MSG_LISTENING_TO_PATTERN, &[(fill::NAME, scale.into())]))
    }

    /// Listen to an instrument, by its key, through its preview pattern, again and again, in place of the song where it
    /// plays; answered with what to say.
    pub fn listen_to_instrument(
        &mut self,
        document: &Document,
        instrument: &str,
    ) -> Result<String, Refused> {
        if let Some(refusal) = PatternPreview::instrument_refusal(document, instrument) {
            return Err(refusal);
        }
        self.stop_song();
        self.listen(document, Some(instrument), |preview| {
            preview.play_instrument(document, instrument)
        })?;
        let name = instrument_label(document.setlist(), instrument);
        Ok(named(messages::MSG_LISTENING_TO_INSTRUMENT, &[(fill::NAME, name.into())]))
    }

    /// Listen to one drum of a kit once, by its General MIDI number, through the kit's instrument, by its key, at the
    /// Default velocity of the instrument's track, in place of the song where it plays; refused where the instrument
    /// cannot sound.
    pub fn listen_to_drum(
        &mut self,
        document: &Document,
        instrument: &str,
        drum: i64,
    ) -> Result<(), Refused> {
        if let Some(refusal) = PatternPreview::instrument_refusal(document, instrument) {
            return Err(refusal);
        }
        self.stop_song();
        let track = InstrumentOwner::of_key(instrument).map(|owner| owner.track);
        let velocity = document.song().default_velocity_of(track);
        let drum = (drum, velocity);
        Ok(self.listen(document, Some(instrument), |preview| {
            preview.play_drum(document, instrument, drum)
        })?)
    }

    /// Try a General MIDI sound once, by its number, through an instrument's own route with its program set to the
    /// sound, in place of the song where it plays; refused where the instrument cannot sound.
    pub fn try_sound(
        &mut self,
        document: &Document,
        instrument: &str,
        sound: i64,
    ) -> Result<(), Refused> {
        if let Some(refusal) = PatternPreview::instrument_refusal(document, instrument) {
            return Err(refusal);
        }
        self.stop_song();
        Ok(self.listen(document, Some(instrument), |preview| {
            preview.play_sound(document, instrument, sound)
        })?)
    }

    /// Stop a sound's trial, where one plays, leaving anything else playing.
    pub fn stop_sound_trial(&mut self) {
        if self.preview.playing_sound().is_some() {
            self.stop_listen();
        }
    }

    /// Stop every preview, leaving a song that plays from Arrange alone.
    pub fn stop_every_preview(&mut self) {
        if self.preview.playing().is_some() {
            self.stop_listen();
        }
        let waits_to_loop = self.waiting.as_ref().is_some_and(|waiting| waiting.start().is_loop());
        if self.transport.is_previewing() || waits_to_loop {
            self.stop_song();
        }
    }

    /// Have the next key of a MIDI keyboard say the first of its instrument's Words.
    pub fn restart_key_words(&mut self) {
        self.keys.restart_words();
    }

    /// Stop everything playing: the song, a clip, the pattern preview and the notes a latency is measured with.
    pub fn stop(&mut self) {
        self.stop_measurement();
        self.stop_listen();
        self.stop_song();
    }

    /// Play through the sound output that the global settings choose from now on: where that is another than before, what
    /// plays stops, and the next play opens the new one, the plugins loaded at its rate. Whether it is another.
    pub fn play_through_output(&mut self, chosen: ChosenOutput) -> bool {
        if !choose_saved_output(chosen) {
            return false;
        }
        self.close();
        self.plugins.use_output_rate();
        true
    }

    /// Stop everything playing and close both engines, with the sound output, the audio inputs and the MIDI devices they
    /// have open, until something plays again or `tick` is called.
    pub fn close(&mut self) {
        self.stop();
        self.keys.release_all();
        self.transport.close_sender();
        self.preview.transport_mut().close_sender();
        self.readied = None;
    }

    /// Why no sound output can be opened now, the device chosen lacking the outputs chosen; none where one can.
    pub fn output_refusal(&self) -> Option<String> {
        find_sound_output().err().map(PlaybackError::into_message)
    }

    /// What to say while something plays through another sound output than the one chosen, which is not connected; none
    /// where the one chosen plays.
    pub fn missing_output_text(&self) -> Option<&str> {
        let engines = [
            (&self.transport, self.keys.is_down_on(KeyEngine::Song)),
            (self.preview.transport(), self.keys.is_down_on(KeyEngine::Listen)),
        ];
        let mut heard = engines
            .into_iter()
            .filter(|(engine, has_key_down)| *has_key_down || engine.is_playing());
        heard.find_map(|(engine, _)| engine.missing_output_text())
    }

    /// The emergency stop: everything stopped, every key of a MIDI keyboard let go, every channel the instruments use
    /// silenced, and every output the safety guard has muted sounding again; what to say of it.
    pub fn silence(&mut self, document: &Document) -> String {
        self.stop_measurement();
        self.preview.silence();
        self.keys.release_all();
        self.waiting = None;
        self.transport.silence_everything(document)
    }

    /// Why the song or the preview ended by themselves since last asked, where one did.
    pub fn take_ended(&mut self) -> Option<PlaybackEnd> {
        let ended = [self.transport.take_ended(), self.preview.take_ended()];
        ended.into_iter().flatten().next()
    }

    /// Lose the sound output as an unplugged one is lost, for a test of what a person is told.
    #[cfg(feature = "testing")]
    pub fn lose_output(&self) {
        self.transport.lose_output();
        self.preview.lose_output();
    }

    /// Plan what plays and what the preview plays ahead, hearing the edits made meanwhile, start a song that waited for
    /// its plugins, and make the engine the MIDI keyboard's keys sound in ready for the set as edited and the song's
    /// tempo; what to say of an output the safety guard has muted, of a song that does not start or of an edit that
    /// cannot be heard, if anything.
    pub fn tick(&mut self, document: &Document) -> Option<String> {
        self.follow_plugins(document);
        let input_message = self.follow_inputs(document);
        let start_message = self.start_waiting_song(document);
        let song_message = start_message.or(self.transport.tick(document));
        let preview_message = self.preview.tick(document);
        let listen_message = self.follow_listen(document);
        self.send_listen_on();
        self.follow_keys(document);
        self.follow_metered(document);
        let muted_message =
            self.take_newly_muted().then(|| messages::MSG_OUTPUT_SILENCED.to_string());
        let messages =
            [muted_message, song_message, preview_message, listen_message, input_message];
        messages.into_iter().flatten().next()
    }

    /// Match the plugins' processes to the document's current song, their news set aside for the session, and give the
    /// plugins loaded to the song's engine, the only one that plays a plugin (4056 A).
    fn follow_plugins(&mut self, document: &Document) {
        if let Some(rate) = self.transport.rate() {
            self.plugins.use_rate(rate);
        }
        let news = self.plugins.follow(document);
        self.plugin_news.extend(news);
        self.transport.play_plugins(&self.plugins.playing());
        self.transport.play_effects(&self.plugins.playing_effects());
    }

    /// Hear the audio inputs of the MIDI devices that the document's current song plays through, whether it plays or not:
    /// while it does not, the song's engine, the only one that plays them, is made ready as for a key, and again after
    /// each edit, so that a synth played by hand is heard through its track's effects. What the status line says where it
    /// cannot be, once an edit. None is heard while a latency is measured, which has the inputs to itself.
    fn follow_inputs(&mut self, document: &Document) -> Option<String> {
        if self.measurement.is_some() {
            return None;
        }
        if !has_heard_inputs(document) {
            self.transport.play_inputs(Vec::new());
            return None;
        }
        let (connected, was_looked_at) = self.interfaces.look();
        let listened = self.listen_on_song.as_ref().filter(|_| self.preview.is_playing());
        let listened = listened.map(|listening| listening.instrument.as_str());
        let inputs = heard_inputs(document, connected, listened);
        let is_heard = !inputs.is_empty();
        self.transport.play_inputs(inputs);
        let is_changed = self.readied != Some(document.revision());
        let is_stopped = was_looked_at && !self.transport.is_running();
        if !is_heard || self.transport.is_playing() || !(is_changed || is_stopped) {
            return None;
        }
        self.readied = Some(document.revision());
        let refusal = self.ready_song_engine(document).err().map(PlaybackError::into_message);
        refusal.filter(|_| is_changed)
    }

    /// What is wrong with an audio input that has not been told, in the words a person is told.
    pub fn take_input_problem(&mut self) -> Option<String> {
        let problem = self.transport.take_input_problem()?;
        self.interfaces.forget();
        Some(input_problem_text(problem))
    }

    /// Measure the latency of a MIDI device, set up or not yet: everything stopped, short notes played on it alone, and its
    /// audio input listened to; refused where either is not connected.
    pub fn measure_latency(&mut self, device: &MidiDevice) -> Result<(), PlaybackError> {
        self.close();
        self.measurement = Some(LatencyMeasurement::start(device)?);
        Ok(())
    }

    /// The device whose latency is being measured, as it is measured; none while none is.
    pub fn measured_device(&self) -> Option<&MidiDevice> {
        self.measurement.as_ref().map(LatencyMeasurement::device)
    }

    /// The latency measured, in whole milliseconds, once it is known, or why it is not; the song's audio inputs are heard
    /// again after it.
    pub fn take_measured_latency(&mut self) -> Option<Result<i64, PlaybackError>> {
        let measured = self.measurement.as_ref()?.take_result()?;
        self.stop_measurement();
        Some(measured)
    }

    /// End the measurement under way, where one is, its latency not wanted any more.
    pub fn stop_measurement(&mut self) {
        if self.measurement.take().is_some() {
            self.readied = None;
        }
    }

    /// Show the output of an instrument or a mixer of the open set from now on, or none: measured only while it is asked
    /// for, wherever it plays. A mixer that is muted sends nothing out and shows nothing.
    pub fn show_output_of(&mut self, document: &Document, owner: Option<&SoundOwner>) {
        let is_muted = |owner: &SoundOwner| match owner {
            SoundOwner::Mixer(place) => document.song().mixer(*place).get(&MUTE),
            SoundOwner::Instrument(_) => false,
        };
        self.meter.show(owner.filter(|owner| !is_muted(owner)));
    }

    /// The spectrum of the output shown, the louder of what the song's engine and Listen's play through its owner,
    /// with the newest note of both; or, where it has not sounded since it was shown, the spectrum of what it last
    /// played. None where it has played nothing.
    pub fn output_reading(&mut self) -> Option<OutputReading> {
        let outputs = [self.transport.output(), self.preview.output()];
        self.meter.read(outputs)
    }

    /// Have the output shown measured wherever its owner plays now.
    fn follow_metered(&mut self, document: &Document) {
        let shown = match self.meter.shown() {
            Some(SoundOwner::Mixer(mixer)) => {
                self.transport.meter_mixer(*mixer);
                self.preview.meter_mixer(*mixer);
                return;
            }
            Some(SoundOwner::Instrument(key)) => Some(key.as_str()),
            None => None,
        };
        let (setlist, song) = (document.setlist(), document.current_song_name());
        self.transport.meter(|track, _| {
            shown.is_some() && instrument_key(setlist, song, track).as_deref() == shown
        });
        self.preview.meter(shown);
    }

    /// Whether the safety guard has muted an output since last asked: the song's or the preview's.
    pub(crate) fn take_newly_muted(&self) -> bool {
        let muted = [self.transport.take_newly_muted(), self.preview.take_newly_muted()];
        muted.contains(&true)
    }
}

/// Whether only the song's engine, which alone plays every plugin, plays an instrument whole, by its key: where it plays
/// through a plugin synth, or a MIDI device heard through an audio input, or a plugin is chosen on a plugin effect on its
/// track's way out, its instrument's own FX, its submixer's or the master's (4056 A, 4271).
fn is_played_on_song(document: &Document, key: &str) -> bool {
    let played = instrument(document, key);
    if played.is_some_and(|held| held.played_plugin().is_some()) {
        return true;
    }
    let (setlist, song) = (document.setlist(), document.current_song_name());
    let Some(owner) = InstrumentOwner::of_key(key).filter(|owner| owner.song == song) else {
        return false;
    };
    let device = played.and_then(|held| midi_device_of(document, held));
    if device.is_some_and(|device| device.has_audio_input()) {
        return true;
    }
    let effects = track_plugin_effects(setlist, song, owner.track);
    effects.iter().any(|effect| effect.plugin(setlist, song).is_some())
}

/// The name a scene's clip on a track shows; empty where the cell holds none.
fn clip_name(document: &Document, index: usize, track: TrackId) -> String {
    let scene = document.song().scene(index);
    let clip = scene.and_then(|scene| scene.clip_slot(track));
    clip.map(|clip| clip.display_name()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use llamatron_core::editing::described::HasSettings as _;
    use llamatron_document::testing::found::track_named;
    use llamatron_document::testing::sets::read_set;
    use llamatron_document::testing::test_names::LEAD;
    use llamatron_document::Document;
    use llamatron_model::addresses::addressed::SettingRows as _;
    use llamatron_model::addresses::TrackRef;
    use llamatron_model::fields::field_edits::FieldEdit;
    use llamatron_model::objects::choices::sound_engine::SoundEngine;
    use llamatron_model::objects::instrument::listened_instrument::ListenInstrument;
    use llamatron_model::objects::instrument::owner::InstrumentOwner;
    use llamatron_model::objects::instrument::SOUND_ENGINE;
    use llamatron_model::objects::track::{MUTE, SOLO};

    use super::Playback;
    use crate::offline::fluidsynth_installed;
    use crate::realtime::keys::SoundingKey;
    use crate::realtime::preview::PatternToHear;
    use crate::realtime::timeline::{is_plugin_port, ClipTag, TimelineEvent, NOTE_ON};

    /// A key struck on the lead, middle C, and how hard.
    const KEY: SoundingKey = SoundingKey { note: 60, velocity: 100 };

    /// The set's lead on an engine, and a key on its instrument.
    fn lead_on(engine: SoundEngine) -> (Document, ListenInstrument) {
        let mut document = Document::new(read_set("pages/listening.yml"), None);
        let lead = track_named(document.song(), LEAD).expect("the lead");
        let key = InstrumentOwner { song: document.current_song_name(), track: lead }.key();
        document.change_set(|setlist| {
            let changed =
                setlist.change_instrument(&key, |held| held.set(&SOUND_ENGINE, Some(engine)));
            changed.expect("the lead's instrument takes the engine");
        });
        (document, ListenInstrument::Held(key))
    }

    /// The lead's Mute turned on, as a person turns it on.
    fn mute_lead(document: &mut Document) {
        let lead = TrackRef { id: track_named(document.song(), LEAD).expect("the lead") };
        let muted =
            document.change_whole_set(|scope, _| lead.edit(scope, MUTE.id(), FieldEdit::Flip));
        muted.expect("the lead takes its Mute");
    }

    /// A key on a muted track makes no sound, whatever the track's engine, and sounds once the track is unmuted (4057).
    #[test]
    fn a_key_on_a_muted_track_is_silent_on_every_engine() {
        for engine in [SoundEngine::Synth, SoundEngine::Fluidsynth, SoundEngine::Plugin] {
            for is_muted in [true, false] {
                let (mut document, listened) = lead_on(engine);
                if is_muted {
                    mute_lead(&mut document);
                }
                let mut playback = Playback::default();
                // FluidSynth missing refuses the unmuted key, which says nothing either.
                playback.press_key(&document, &listened, KEY).ok();
                let is_sounding = !playback.keys().sounding().is_empty();
                // No plugin is loaded here, so a key on the plugin track sounds nothing even unmuted.
                let can_sound = match engine {
                    SoundEngine::Fluidsynth => fluidsynth_installed(),
                    SoundEngine::Plugin => false,
                    _ => true,
                };
                assert_eq!(is_sounding, !is_muted && can_sound, "{engine:?}, muted {is_muted}");
            }
        }
    }

    /// Another track than the lead soloed or its Solo turned off, as a person turns it.
    fn flip_another_tracks_solo(document: &mut Document) {
        let lead = track_named(document.song(), LEAD).expect("the lead");
        let other = document.song().track_ids().into_iter().find(|id| *id != lead);
        let other = TrackRef { id: other.expect("a track besides the lead") };
        let soloed =
            document.change_whole_set(|scope, _| other.edit(scope, SOLO.id(), FieldEdit::Flip));
        soloed.expect("the track takes its Solo");
    }

    /// A key on a track that is silent because another track is soloed makes no sound, and sounds again once that Solo
    /// is off (4063 A).
    #[test]
    fn a_key_on_a_track_silenced_by_another_tracks_solo_makes_no_sound() {
        let (mut document, listened) = lead_on(SoundEngine::Synth);
        flip_another_tracks_solo(&mut document);
        let mut playback = Playback::default();
        playback.press_key(&document, &listened, KEY).expect("the key is taken");
        assert!(playback.keys().sounding().is_empty(), "silent while another track is soloed");
        flip_another_tracks_solo(&mut document);
        playback.press_key(&document, &listened, KEY).expect("the key is taken");
        assert!(!playback.keys().sounding().is_empty(), "heard once the Solo is off");
    }

    /// The plugin and its class the lead plays through, which need not be installed: a note's route names its slot.
    const PLUGIN: (&str, &str) = ("Test Synth", "Instrument|Synth");
    /// The lead's pattern, which the second scene plays.
    const LEAD_PATTERN: &str = "shared tune";
    const LEAD_SCENE: usize = 1;

    /// A note heard once on a plugin track's pattern while the song plays goes into the song's engine, which plays the
    /// track's one plugin, under a tag of Listen's own beside the song's notes (4056 A).
    #[test]
    fn a_note_heard_on_a_plugin_pattern_while_the_song_plays_goes_into_the_songs_engine() {
        let (mut document, listened) = lead_on(SoundEngine::Plugin);
        let key = listened.key().expect("the lead's key").to_string();
        document.change_set(|setlist| {
            let changed =
                setlist.change_instrument(&key, |held| held.use_plugin(PLUGIN.0, PLUGIN.1));
            changed.expect("the lead takes the plugin");
        });
        let lead = track_named(document.song(), LEAD).expect("the lead");
        let mut playback = Playback::default();
        playback.play_from_scene(&document, LEAD_SCENE).expect("the song plays");
        let heard = PatternToHear { pattern: LEAD_PATTERN.to_string(), opened_track: Some(lead) };
        playback.hear_note(&document, &heard, 0).expect("the note is heard");
        let is_listens = |event: &&TimelineEvent| {
            is_plugin_port(&event.port)
                && event.kind == NOTE_ON
                && ClipTag::from_listen(&event.tag) == event.tag
        };
        assert!(playback.transport().sent_events().iter().any(|event| is_listens(&event)));
    }

    /// A clip whose track's instrument is off cannot be listened to; one whose instrument sounds can.
    #[test]
    fn a_clip_whose_track_is_off_is_refused() {
        let document = Document::new(read_set("pages/listening.yml"), None);
        let song = document.song();
        let track_that_is_off = track_named(song, "bass track").expect("the bass track");
        let lead = track_named(song, LEAD).expect("the lead");
        assert!(Playback::clip_refusal(&document, track_that_is_off).is_some());
        assert!(Playback::clip_refusal(&document, lead).is_none());
    }
}
