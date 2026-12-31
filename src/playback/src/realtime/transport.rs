// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The transport: the program's side of real-time playback, between the session
//! and the player. It says why nothing can play before anything is rendered, works out each track's route from its
//! instrument, starts the sender on the ports the routes need, launches through the player, ticks it from the app's loop,
//! and answers the lights' questions.

use llamatron_backend::constants::wire::INSTRUMENTS_PER_PORT;
use llamatron_backend::engine::metering::OutputReading;
use llamatron_backend::engine::recording::{RecordedSource, Recording};
use llamatron_backend::fluid::{fluid_channel, DRUM_CHANNELS};
use llamatron_backend::protocol::answers::InputProblem;
#[cfg(feature = "testing")]
use llamatron_backend::protocol::live::PlayedOutput;
use llamatron_backend::protocol::live::{MeteredSound, OpenedPort, PortKind, RecordingSetup};
#[cfg(feature = "testing")]
use llamatron_backend::protocol::offline::RenderRequest;
#[cfg(feature = "testing")]
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_document::Document;
use llamatron_engine::error::Rendered;
use llamatron_engine::pattern_plays::PlayingPlace;
use llamatron_math::rational::Rational;
use llamatron_midi::{CHANNELS, MELODIC_CHANNELS};
use llamatron_model::objects::ids::{SceneId, SongId, TrackId};
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::settings::MIN_GM_SOUND;
use llamatron_model::objects::instrument::{Instrument, GM_SOUND};
use llamatron_model::objects::plugin_places::PluginPlace;
use llamatron_model::objects::scene::Scene;
use llamatron_model::objects::setlist::music::SetMusic;
use llamatron_model::objects::song::endless_scenes::loop_error_lines;
use llamatron_model::objects::song::{self, Song};
use llamatron_model::objects::track::{self, Track};
use llamatron_strings::utils::pairs::lookup;
use llamatron_strings::{errors, fill, marks, messages, named};
#[cfg(feature = "testing")]
use llamatron_synthesis::dsp::PlaySeed;
use llamatron_synthesis::dsp::PERCENT;
use llamatron_synthesis::mixers::MixerPlace;
use llamatron_synthesis::synth::note_details::NoteDetails;

use crate::clock::clock;
use crate::constants::ports::{
    BUILT_IN_PORT_PREFIX, FLUIDSYNTH_PORT_PREFIX, INPUT_PORT_PREFIX, PLUGIN_PORT_PREFIX,
};
use crate::engine_setup::{
    routed_instrument, routed_instruments, start_controls, EngineSetup, RoutedInstrument,
};
use crate::error::{cannot_play, PlaybackError};
use crate::offline::{fluidsynth_installed, SAMPLE_RATE};
use crate::plugins::{song_plugins, track_effects_delay, PlayingEffect, PlayingPlugin};
use crate::realtime::backend::{output_port_names, BackendSender};
use crate::realtime::device_routes::{device_route, midi_device_of, port_of};
use crate::realtime::heard_inputs::HeardInput;
use crate::realtime::play_seeds::PlaySeeds;
use crate::realtime::player::{ClipLaunch, PlayPlace, PlayableSongUpdate, Player, Sender};
use crate::realtime::relay::{
    Relay, RelayedRequest, RelayedRequests, RelayedRoute, RelayingSender,
};
use crate::realtime::score::{PlayableSong, SceneProgress};
use crate::realtime::sound_output::find_sound_output;
#[cfg(feature = "testing")]
use crate::realtime::test_clock::TestClock;
use crate::realtime::timeline::{
    built_in_places, is_fluidsynth_port, tempo_controls, ClipTag, ControlValue, TimelineEvent,
    TrackOutput, PROGRAM_CHANGE,
};

/// How far ahead of now a launch from silence starts, so that its first window reaches the sender before it is due.
const LAUNCH_LEAD_SECONDS: f64 = 0.003;

/// How far ahead of now a recording starts, so that the engine is told before its first sample is played.
const RECORDING_LEAD_SECONDS: f64 = 0.1;

/// The program's side of real-time playback: the sender while open, the player while something has played, and the
/// seed the song's random parts are drawn from while it plays.
#[derive(Default)]
pub struct Transport {
    sender: Option<BackendSender>,
    ports: Vec<OpenedPort>,
    player: Option<Player>,
    /// The song its player last started; none before one plays.
    song: Option<SongId>,
    previewing: bool,
    seed: Option<i64>,
    /// What each new play's seed is drawn from.
    seeds: PlaySeeds,
    /// What plays was made from, for hearing an edit made while it plays.
    following: Option<ScoreInputs>,
    /// The plugins this transport's sender plays, as last given, and as last sent to the sender.
    plugins: Vec<PlayingPlugin>,
    sent_plugins: Vec<PlayingPlugin>,
    /// The audio inputs this transport's sender plays, as last given, and as last sent to the sender.
    inputs: Vec<HeardInput>,
    sent_inputs: Vec<HeardInput>,
    /// The plugin effects the sounds this transport's sender plays cross through, as last given.
    effects: Vec<PlayingEffect>,
    /// Whether a plugin that plays reported a new delay, or a plugin effect loaded, ended or changed its delay, since
    /// what plays last followed the set, so that the notes not yet sent move to it, and the sounds are sent again, at
    /// once (3.6 of the design).
    is_delay_changed: bool,
    /// How many samples later than its MIDI or the sound it is given a plugin is heard, beside its own delay, as the
    /// events are timed now.
    plugin_delay: usize,
    /// The tempo the built-in instruments were last told while the engine was ready for a MIDI keyboard's keys with no
    /// play; none after the engine opened or a play stopped, so that they are told that playback starts before the next
    /// key.
    keys_tempo: Option<f64>,
    /// Where its player's events are set aside for the song's engine while Listen plays there, on Listen's transport;
    /// none on the song's, which plays every plugin.
    relay: Option<Relay>,
    /// How many scores this transport has made, for a test of whether an edit rendered the song again.
    #[cfg(feature = "testing")]
    scores_made: usize,
    /// The clock a test runs every sender this transport starts on, in place of the real one.
    #[cfg(feature = "testing")]
    test_clock: Option<TestClock>,
}

/// Why playback ended by itself: its sender's thread stopped, which only a bug does, or its sound output went away.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaybackEnd {
    SenderStopped,
    OutputLost,
}

/// What a play's score was made from, which an edit made while it plays is measured against: the set's revision heard,
/// its music, the routes, each scene's id by its place, and the revision last seen changing, with when.
struct ScoreInputs {
    revision: u64,
    music: SetMusic,
    routes: Vec<(TrackId, TrackOutput)>,
    scenes: Vec<SceneId>,
    seen: u64,
    changed_at: std::time::Instant,
}

/// How long the set must stay unchanged after an edit of its music before the song is rendered again, so that typing a
/// number of several digits renders once.
pub const LIVE_SETTLE: std::time::Duration = std::time::Duration::from_millis(150);
/// The scene a program change sent for an edit is tagged with, which no clip's play has.
const EDIT_SCENE: usize = usize::MAX;

impl Transport {
    /// Why nothing can play now, or None: the Real Time switch, the instruments, their devices, FluidSynth, the built-in
    /// sound and the scenes that never end.
    pub fn refusal(&self, document: &Document) -> Option<Refused> {
        if !document.song().plays_in_real_time() {
            let lines = vec![errors::ERR_ADD_INSTRUMENT_FIRST.to_string()];
            return Some(Refused::shown(errors::ERR_NO_INSTRUMENTS_TITLE, lines));
        }
        let tracks = document.song().track_ids();
        if !tracks.iter().any(|track| has_a_device(document, *track)) {
            return Some(cannot_play(errors::ERR_NO_TRACK_HAS_A_DEVICE.to_string()));
        }
        let missing = missing_devices(document);
        if !missing.is_empty() {
            return Some(Refused::shown(
                errors::ERR_CANT_PLAY_TITLE,
                missing
                    .iter()
                    .map(|(instrument, device)| {
                        named(
                            errors::ERR_DEVICE_NOT_CONNECTED,
                            &[
                                (fill::INSTRUMENT, instrument.as_str().into()),
                                (fill::DEVICE, device.as_str().into()),
                            ],
                        )
                    })
                    .collect(),
            ));
        }
        if routes(document).iter().any(|(_, route)| is_fluidsynth_port(&route.port))
            && !fluidsynth_installed()
        {
            return Some(cannot_play(errors::ERR_FLUIDSYNTH_NOT_INSTALLED.to_string()));
        }
        let lines = loop_error_lines(document.song());
        if !lines.is_empty() {
            return Some(Refused::shown(errors::ERR_LOOP_SCENES_TITLE, lines));
        }
        None
    }

    /// Play the current song from a scene, every clip of it; whether it waits for the next bar of what plays.
    pub fn play_scene(&mut self, document: &Document, index: usize) -> Result<bool, PlaybackError> {
        self.previewing = false;
        let now = self.ready_on(document, self.routes_now(document))?;
        let Some((player, mut sender)) = self.player_and_sender() else {
            return Err(sender_gone());
        };
        let waits = player.next_bar(now).is_some();
        player.play_scene(&mut sender, now, index);
        Ok(waits)
    }

    /// Play the song from its first scene, and again each time it ends, as a loop that Space ends by playing as usual;
    /// whether it waits for the next bar.
    pub fn loop_song(&mut self, document: &Document) -> Result<bool, PlaybackError> {
        if self.is_playing() {
            self.stop_all();
        }
        self.previewing = true;
        let now = self.ready_on(document, routes(document))?;
        let Some((player, mut sender)) = self.player_and_sender() else {
            return Err(sender_gone());
        };
        let waits = player.next_bar(now).is_some();
        player.loop_song(&mut sender, now);
        Ok(waits)
    }

    /// Play clips of a scene on their own, through their tracks' instruments, once as their scene would or again and again
    /// (forever), as a listening page's preview; whether they wait for the next bar.
    pub fn play_clips(
        &mut self,
        document: &Document,
        launch: ClipLaunch,
    ) -> Result<bool, PlaybackError> {
        let forever = launch.forever;
        if forever && self.is_playing() && !self.previewing {
            self.stop_all();
        }
        self.previewing = forever;
        self.launch(document, launch, self.routes_now(document))
    }

    /// Play clips of a scene of a document through the routes given rather than the tracks' instruments, again and again
    /// with forever, as the pattern preview plays its copy of the set; whether they wait for the next bar.
    pub(crate) fn play_routed(
        &mut self,
        document: &Document,
        launch: ClipLaunch,
        routes: Vec<(TrackId, TrackOutput)>,
    ) -> Result<bool, PlaybackError> {
        self.previewing = launch.forever;
        self.launch(document, launch, routes)
    }

    /// Start clips on the sender through routes, the sender made ready for the document first; whether they start
    /// late, waiting for the next bar.
    fn launch(
        &mut self,
        document: &Document,
        launch: ClipLaunch,
        routes: Vec<(TrackId, TrackOutput)>,
    ) -> Result<bool, PlaybackError> {
        let now = self.ready_on(document, routes)?;
        let Some((player, mut sender)) = self.player_and_sender() else {
            return Err(sender_gone());
        };
        let waits = player.next_bar(now).is_some();
        player.play_clips(&mut sender, now, launch);
        Ok(waits)
    }

    /// Stop everything playing, silencing what sounded.
    pub fn stop_all(&mut self) {
        if let Some((player, mut sender)) = self.player_and_sender() {
            player.stop_all(&mut sender);
        }
        self.previewing = false;
        self.keys_tempo = None;
    }

    /// The emergency stop: note offs, all notes off and all sound off on every channel the instruments use, their devices
    /// opened where they are not open yet, and the built-in sound silenced; what the status line says.
    pub fn silence_everything(&mut self, document: &Document) -> String {
        self.stop_all();
        let channels = channels_in_use(document);
        if channels.is_empty() {
            self.silence_channels(&channels);
            return messages::MSG_NOTHING_TO_SILENCE.to_string();
        }
        let mut devices: Vec<OpenedPort> =
            channels.iter().map(|(port, _)| opened_port(port)).collect();
        devices.dedup();
        let device_count = devices.len();
        if let Err(problem) = self.open_ports(devices) {
            return problem.into_message();
        }
        self.silence_channels(&channels);
        named(
            messages::MSG_SILENCED,
            &[(fill::CHANNELS, channels.len().into()), (fill::DEVICES, device_count.into())],
        )
    }

    /// Silence channels of the open ports, and the built-in sound whatever the channels; an output the safety guard has
    /// muted sounds again.
    pub(crate) fn silence_channels(&mut self, channels: &[(String, i64)]) {
        if let Some(sender) = self.sender.as_mut() {
            sender.silence(channels);
        }
    }

    /// Whether the safety guard has muted the output since last asked.
    pub(crate) fn take_newly_muted(&self) -> bool {
        self.sender.as_ref().is_some_and(BackendSender::take_newly_muted)
    }

    /// Why playback ended by itself, once, for the dialog that says so: the player and the sender are let go, so that
    /// playing again starts them afresh. A sound output that goes while nothing plays ends nothing a person hears.
    pub(crate) fn take_ended(&mut self) -> Option<PlaybackEnd> {
        let sender = self.sender.as_ref()?;
        let ended = if sender.has_lost_output() {
            self.is_playing().then_some(PlaybackEnd::OutputLost)
        } else if self.player.is_some() && !sender.is_running() {
            Some(PlaybackEnd::SenderStopped)
        } else {
            return None;
        };
        self.close_sender();
        ended
    }

    /// Let the player and the sender go, so that the next play opens a sender afresh.
    pub(crate) fn close_sender(&mut self) {
        self.sender = None;
        self.player = None;
        self.following = None;
    }

    /// What to say of the sound output its sender was opened on, where that is not the one chosen; none otherwise, and
    /// while it sends to MIDI devices alone.
    pub(crate) fn missing_output_text(&self) -> Option<&str> {
        self.sender.as_ref()?.sound_output()?.missing_text.as_deref()
    }

    /// Whether nothing plays through its sender, which was opened while the sound output chosen was not connected, and
    /// another output would be opened now, such as the one chosen connected again.
    fn has_output_to_return_to(&self) -> bool {
        self.missing_output_text().is_some()
            && !self.is_playing()
            && self.sender.as_ref().and_then(BackendSender::sound_output)
                != find_sound_output().ok().as_ref()
    }

    /// The device its sender plays through and the pair of its outputs from 0, for a test of where the
    /// sound goes; none while no sender is open.
    #[cfg(feature = "testing")]
    pub fn played_output(&self) -> Option<&PlayedOutput> {
        self.sender.as_ref()?.sound_output().map(|found| &found.played)
    }

    /// Lose the sound output as an unplugged one is lost, for a test of what a person is told.
    #[cfg(feature = "testing")]
    pub(crate) fn lose_output(&self) {
        if let Some(sender) = &self.sender {
            sender.lose_output();
        }
    }

    /// Have the sound card ask for a chunk of so many samples once, as where another program changes how many it asks for,
    /// for a test of what stays in time.
    #[cfg(feature = "testing")]
    pub fn ask_for_chunk(&self, frames: usize) {
        if let Some(sender) = &self.sender {
            sender.buffer().take_chunk(frames);
        }
    }

    /// Hear an edit to the document made while its song plays, or a plugin effect that came or went while it does not,
    /// and plan ahead; what the status line says of an edit that cannot be heard, if anything. Another song made current
    /// stops what plays, and a scene deleted what it plays.
    pub fn tick(&mut self, document: &Document) -> Option<String> {
        let mut said = None;
        self.follow_plugin_delay();
        if self.is_playing() && self.following.is_some() {
            if self.stop_another_song(document) {
                return None;
            }
            self.stop_deleted_scenes(document);
            said = self.hear_edit(document);
        } else if self.is_delay_changed && self.is_running() && self.following.is_some() {
            said = self.follow_effects(document).err().map(PlaybackError::into_message);
        }
        self.plan_ahead();
        said
    }

    /// Stop what the scenes deleted since the score was made play, before the edit has settled and also where the song
    /// cannot be rendered as it is now.
    fn stop_deleted_scenes(&mut self, document: &Document) {
        let Some(following) = &self.following else { return };
        let (old_scenes, new_scenes) = (&following.scenes, scene_ids(document.song()));
        let is_deleted = |old: &usize| scene_after_edit(*old, old_scenes, &new_scenes).is_none();
        let deleted: Vec<usize> = (0..old_scenes.len()).filter(is_deleted).collect();
        if deleted.is_empty() {
            return;
        }
        if let Some((player, mut sender)) = self.player_and_sender() {
            let now = sender.own.now();
            player.stop_scenes(&mut sender, now, &deleted);
        }
    }

    /// Time events from now on by how long the sender makes plugins wait now, which is longer once the sound card asks
    /// for longer chunks; what plays through a plugin follows it.
    fn follow_plugin_delay(&mut self) {
        let delay = self.sender_plugin_delay();
        let has_plugins = !(self.plugins.is_empty() && self.effects.is_empty());
        self.is_delay_changed |= has_plugins && delay != self.plugin_delay;
        self.plugin_delay = delay;
    }

    /// Make plugins wait no longer than the sound card needs now, as a play starts, and time its events by that.
    fn start_plugin_delay(&mut self) {
        if let Some(sender) = &self.sender {
            sender.buffer().shorten_plugin_delay();
        }
        self.plugin_delay = self.sender_plugin_delay();
    }

    /// How many samples the sender makes plugins wait now, or as it last did where none runs.
    fn sender_plugin_delay(&self) -> usize {
        self.sender.as_ref().map_or(self.plugin_delay, |sender| sender.buffer().plugin_delay())
    }

    /// Give the sound engine the song's sounds as they are now that a plugin effect loaded, ended or changed its delay
    /// while nothing plays, so that no instrument there still plays a plugin that was unloaded, whose memory is freed
    /// only then; refused where a sound or the mixers cannot be compiled.
    fn follow_effects(&mut self, document: &Document) -> Result<(), PlaybackError> {
        self.is_delay_changed = false;
        let routes = self.routes_now(document);
        self.set_up_sender(document, &routes)?;
        if let Some(following) = self.following.as_mut() {
            following.routes = routes;
        }
        Ok(())
    }

    /// Hear an edit made while the song plays: an edit of sounds alone at once, its sounds sent without the song
    /// rendered again; an edit of the music once it has settled, the song rendered again.
    fn hear_edit(&mut self, document: &Document) -> Option<String> {
        let revision = document.revision();
        if std::mem::take(&mut self.is_delay_changed) && self.player.is_some() {
            let new_routes = self.routes_now(document);
            return self.follow(document, revision, new_routes);
        }
        if self.following.as_ref().is_some_and(|following| following.revision == revision) {
            return None;
        }
        let new_routes = self.routes_now(document);
        if self.is_sound_edit(document, revision, &new_routes) {
            self.follows_revision(revision);
            let sent = self.set_up_sender(document, &new_routes);
            return sent.err().map(PlaybackError::into_message);
        }
        if self.is_edit_stable(revision) {
            return self.follow(document, revision, new_routes);
        }
        None
    }

    /// Whether the set has moved on to a revision this play has not seen whose routes and music are the score's, so
    /// that the edit changed only sounds.
    fn is_sound_edit(
        &self,
        document: &Document,
        revision: u64,
        new_routes: &[(TrackId, TrackOutput)],
    ) -> bool {
        self.following.as_ref().is_some_and(|following| {
            revision != following.seen
                && following.routes == new_routes
                && following.music == document.setlist().music()
        })
    }

    /// Whether the set has moved on to a revision this play has not heard, and stayed there long enough to be rendered.
    pub(crate) fn is_edit_stable(&mut self, revision: u64) -> bool {
        let Some(following) = self.following.as_mut() else {
            return false;
        };
        if self.player.is_none() || revision == following.revision {
            return false;
        }
        if revision != following.seen {
            following.seen = revision;
            following.changed_at = std::time::Instant::now();
            return false;
        }
        following.changed_at.elapsed() >= LIVE_SETTLE
    }

    /// Note that what plays was made from a revision of a set, as the pattern preview does of the real set its copy came
    /// from.
    pub(crate) fn follows_revision(&mut self, revision: u64) {
        if let Some(following) = self.following.as_mut() {
            following.revision = revision;
            following.seen = revision;
        }
    }

    /// Render a document's current song again with this play's seed through the routes given, and hand the score to the
    /// player, which takes it from the moment the song's live response says, keeping each clip's place in the music; what
    /// the status line says where the edit cannot be heard. A track whose route changed hears its instrument's sound at once.
    pub(crate) fn follow(
        &mut self,
        document: &Document,
        revision: u64,
        new_routes: Vec<(TrackId, TrackOutput)>,
    ) -> Option<String> {
        self.follows_revision(revision);
        if !self.is_open_for(&new_routes) {
            return Some(messages::MSG_LIVE_EDIT_NEEDS_A_DEVICE.to_string());
        }
        match self.render(document, &new_routes) {
            Ok(score) => {
                let taken = self.take_edited_song(document, score, new_routes);
                taken.err().map(PlaybackError::into_message)
            }
            Err(problem) => {
                let problem = problem.to_string();
                Some(named(
                    messages::MSG_LIVE_EDIT_NOT_HEARD,
                    &[(fill::PROBLEM, problem.as_str().into())],
                ))
            }
        }
    }

    /// A document's current song rendered with this play's seed through the routes given.
    fn render(
        &mut self,
        document: &Document,
        routes: &[(TrackId, TrackOutput)],
    ) -> Rendered<PlayableSong> {
        let score = PlayableSong::new(document.setlist(), document.song(), routes, self.seed)?;
        #[cfg(feature = "testing")]
        {
            self.scores_made += 1;
        }
        Ok(score)
    }

    /// Give the player the song as an edit left it, rendered through the routes given, and the sender its sounds, a
    /// track whose route changed its instrument's sound at once; refused where a sound's spec or the mixers' is.
    fn take_edited_song(
        &mut self,
        document: &Document,
        score: PlayableSong,
        new_routes: Vec<(TrackId, TrackOutput)>,
    ) -> Result<(), PlaybackError> {
        let Some(following) = self.following.as_mut() else {
            return Ok(());
        };
        following.music = document.setlist().music();
        self.set_up_sender(document, &new_routes)?;
        let (Some(following), Some(own), Some(player)) =
            (self.following.as_mut(), self.sender.as_mut(), self.player.as_mut())
        else {
            return Ok(());
        };
        let now = own.now();
        let sender = &mut RelayingSender { own, relay: self.relay.as_mut() };
        let song = document.song();
        let changes = program_changes(&following.routes, &new_routes, now + LAUNCH_LEAD_SECONDS);
        if !changes.is_empty() {
            sender.add(changes);
        }
        let new_scenes = scene_ids(song);
        let new_tracks = song.track_ids();
        let old_scenes = &following.scenes;
        let scene_map = |old: usize| scene_after_edit(old, old_scenes, &new_scenes);
        let track_map = |old: TrackId| new_tracks.contains(&old).then_some(old);
        let update = PlayableSongUpdate {
            score,
            responsiveness: song.get(&song::LIVE_RESPONSIVENESS).word(),
            scene_map: &scene_map,
            track_map: &track_map,
        };
        player.update_score(sender, now, update);
        following.routes = new_routes;
        following.scenes = new_scenes;
        Ok(())
    }

    /// Give the sender what the sound engine is told before the first note for playing a document's song through some
    /// routes, or as an edit left it, from this play's seed; refused where a sound or the mixers cannot be compiled.
    fn set_up_sender(
        &mut self,
        document: &Document,
        routes: &[(TrackId, TrackOutput)],
    ) -> Result<(), PlaybackError> {
        let (Some(sender), Some(seed)) = (self.sender.as_mut(), self.seed) else {
            return Err(sender_gone());
        };
        let played = routed_instruments(document, routes);
        sender.set_up(&EngineSetup::new(document, &played, seed, &self.effects)?);
        Ok(())
    }

    /// Plan ahead: turn the moments due within the lookahead into queued events.
    pub(crate) fn plan_ahead(&mut self) {
        let Some((player, mut sender)) = self.player_and_sender() else {
            return;
        };
        let now = sender.own.now();
        player.tick(&mut sender, now);
    }

    /// The player and the sender it sends through: the engine's own, with a plugin's events set aside for the song's
    /// engine where this transport relays them; none before anything has played or while no sender is open.
    fn player_and_sender(&mut self) -> Option<(&mut Player, RelayingSender<'_>)> {
        let own = self.sender.as_mut()?;
        let player = self.player.as_mut()?;
        Some((player, RelayingSender { own, relay: self.relay.as_mut() }))
    }

    /// Record the whole mix as it is heard from now on: the moment the recording starts, on the sender's clock; refused
    /// where no sender runs.
    pub(crate) fn record_mix(&mut self, recording: &Recording) -> Result<f64, PlaybackError> {
        let sender = self.sender.as_mut().ok_or_else(sender_gone)?;
        let start = sender.now() + RECORDING_LEAD_SECONDS;
        sender.record(Some(RecordingSetup {
            source: RecordedSource::Mix,
            start,
            recording: recording.clone(),
        }));
        Ok(start)
    }

    /// When what plays started, or will start, on the sender's clock; none while nothing plays.
    pub(crate) fn play_start(&self) -> Option<f64> {
        self.player.as_ref()?.first_start()
    }

    /// How many times some sound was lost since its sender opened, as last reported; none of what a test plays through
    /// no sound card.
    pub(crate) fn dropouts(&self) -> u64 {
        self.sender.as_ref().map_or(0, BackendSender::dropouts)
    }

    /// Whether the sound output its sender plays through has gone, or the sender has stopped or was never opened.
    pub(crate) fn has_lost_output(&self) -> bool {
        self.sender.as_ref().is_none_or(|sender| sender.has_lost_output() || !sender.is_running())
    }

    /// Meter what the first of the routes that is asked for plays, while the sender runs; nothing where none is.
    pub(crate) fn meter(&mut self, is_metered: impl Fn(TrackId, &TrackOutput) -> bool) {
        let routes = self.following.iter().flat_map(|following| &following.routes);
        let mut found = routes.filter(|(track, route)| is_metered(*track, route));
        let place = found.next().and_then(|(_, route)| route.place_in_mix());
        if let Some(sender) = self.sender.as_mut() {
            let sound = place.and_then(|(port, channel)| sender.metered_channel(&port, channel));
            sender.meter(sound);
        }
    }

    /// Meter what a mixer of the song sends out, while the sender runs.
    pub(crate) fn meter_mixer(&mut self, mixer: MixerPlace) {
        if let Some(sender) = self.sender.as_mut() {
            sender.meter(Some(MeteredSound::Mixer(mixer)));
        }
    }

    /// The spectrum and the newest note of what is metered; none where nothing is, or before the first is told.
    pub(crate) fn output(&self) -> Option<OutputReading> {
        self.sender.as_ref()?.output()
    }

    /// Whether the sender is open on every port the routes play through, so that an edit through them can be heard
    /// without launching again.
    pub(crate) fn is_open_for(&self, routes: &[(TrackId, TrackOutput)]) -> bool {
        let is_open = |name: &String| self.ports.iter().any(|port| port.name == *name);
        routes.iter().all(|(_, route)| route.ports().iter().all(is_open))
    }

    /// Whether a running sender is open on a port, by its name, for a test of what a device is sent.
    #[cfg(feature = "testing")]
    pub fn is_open_on(&self, port: &str) -> bool {
        self.sender.as_ref().is_some_and(BackendSender::is_running)
            && self.ports.iter().any(|open| open.name == port)
    }

    /// Draw each new play's seed from one seeded from this, so that a test of a random outcome plays the same each time.
    #[cfg(feature = "testing")]
    pub fn seed_plays(&mut self, seed: i64) {
        self.seeds.draw_from(seed);
    }

    /// Run every sender this transport starts from now on on a test's clock, so that where a play head stands repeats
    /// from run to run.
    #[cfg(feature = "testing")]
    pub fn use_test_clock(&mut self, clock: &TestClock) {
        self.test_clock = Some(clock.clone());
    }

    /// The sender just started given the test's clock, where a test gave one.
    #[cfg(feature = "testing")]
    fn give_sender_test_clock(&mut self) {
        if let (Some(sender), Some(clock)) = (self.sender.as_mut(), &self.test_clock) {
            sender.use_test_clock(clock.clone());
        }
    }

    /// The seed of the play now or last, which its draws take, or None before the first play.
    pub fn play_seed(&self) -> Option<i64> {
        self.seed
    }

    /// How many scores this transport has made, each play's and each rendering again of the song an edit asked for.
    #[cfg(feature = "testing")]
    pub fn scores_made(&self) -> usize {
        self.scores_made
    }

    /// The sound a track's built-in route was sent last, for a test of what plays; none where it was sent none.
    #[cfg(feature = "testing")]
    pub fn sent_sound(&self, track: TrackId) -> Option<&Data> {
        let routes = &self.following.as_ref()?.routes;
        let (_, route) = routes.iter().find(|(each, _)| *each == track)?;
        self.sender.as_ref()?.sent_sound(&route.port, route.channel)
    }

    /// The events the open sender was given and has not been told to forget, for a test of what is heard.
    #[cfg(feature = "testing")]
    pub fn sent_events(&self) -> &[TimelineEvent] {
        self.sender.as_ref().map_or(&[], BackendSender::sent_events)
    }

    /// The play's seed the built-in sound was given last, or None while no sender is open.
    #[cfg(feature = "testing")]
    pub fn sound_play_seed(&self) -> Option<PlaySeed> {
        self.sender.as_ref()?.play_seed()
    }

    /// Whether a listening page's preview plays.
    pub fn is_previewing(&self) -> bool {
        self.previewing && self.is_playing()
    }

    pub fn is_playing(&self) -> bool {
        self.asking(|player, now| player.is_playing(now)) == Some(true)
    }

    /// The clips looping now by hand, for their lights (LOOP-1.3).
    pub fn looping_clips(&self) -> Vec<PlayPlace> {
        self.asking(|player, now| player.looping_clips(now)).unwrap_or_default()
    }

    /// Whether the song loops while it plays (LOOP-1.3).
    pub fn is_song_looping(&self) -> bool {
        self.is_playing() && self.player.as_ref().is_some_and(Player::is_song_looping)
    }

    pub fn playing_scenes(&self) -> Vec<usize> {
        self.asking(|player, now| player.playing_scenes(now)).unwrap_or_default()
    }

    /// The scenes and clips queued to start, for their lights.
    pub fn queued_to_start(&self) -> Vec<PlayPlace> {
        self.asking(|player, now| player.queued_to_start(now)).unwrap_or_default()
    }

    /// The scenes and clips queued to stop, for their lights.
    pub fn queued_to_stop(&self) -> Vec<PlayPlace> {
        self.asking(|player, now| player.queued_to_stop(now)).unwrap_or_default()
    }

    pub fn is_clip_playing(&self, index: usize, track: TrackId) -> bool {
        self.asking(|player, now| player.is_clip_playing(now, index, track)) == Some(true)
    }

    pub fn is_track_sounding(&self, track: TrackId) -> bool {
        self.asking(|player, now| player.is_track_sounding(now, track)) == Some(true)
    }

    /// How far through its length a scene is, while a clip of it plays.
    pub fn scene_progress(&self, index: usize) -> Option<SceneProgress> {
        self.asking(|player, now| player.scene_progress(now, index)).flatten()
    }

    /// How far through its length a clip is, a share from 0 to 1, while it plays.
    pub fn clip_progress(&self, index: usize, track: TrackId) -> Option<f64> {
        self.asking(|player, now| player.clip_progress(now, index, track)).flatten()
    }

    /// Where a pattern plays now, for the pattern editor's play head: the step the first playing clip playing the
    /// pattern now plays, as the render chose it in whatever direction, or None when no playing clip plays it now. What
    /// a generator or a morph does to the clip is not followed.
    pub fn playing_place(&self, pattern: &str) -> Option<PlayingPlace> {
        self.asking(|player, now| {
            let tracks = player.score().tracks();
            player.playing_scenes(now).into_iter().find_map(|scene| {
                tracks.iter().find_map(|track| player.pattern_place(now, (scene, *track), pattern))
            })
        })
        .flatten()
    }

    /// The tempo the song plays at now, in quarter notes a minute; none while it does not play.
    pub(crate) fn tempo(&self) -> Option<f64> {
        self.asking(Player::tempo).flatten()
    }

    pub(crate) fn song_position(&self) -> Option<f64> {
        self.asking(|player, now| player.song_position(now)).flatten()
    }

    /// How long the clips started on their own have played, in seconds; None while a scene's play or nothing does.
    pub(crate) fn clips_elapsed(&self) -> Option<f64> {
        self.asking(|player, now| player.clips_elapsed(now)).flatten()
    }

    /// Where the song is in seconds from its top, 0 while it is about to start; None while nothing plays.
    pub(crate) fn elapsed(&self) -> Option<f64> {
        self.is_playing().then(|| self.song_position().unwrap_or_default())
    }

    /// Where the song is and how long it is while it plays, such as ▶ 0:22 / 3:00, or None while it doesn't.
    pub fn playing_clock(&self) -> Option<String> {
        let position = self.song_position()?;
        let at = clock(Some(position));
        let total = clock(self.song_seconds());
        let shown = named(
            marks::MSG_PLAYING_CLOCK,
            &[(fill::AT, at.as_str().into()), (fill::TOTAL, total.as_str().into())],
        );
        // The synths' load follows the clock, and the dropouts once there are any.
        let Some((busy, dropouts)) = self.sender.as_ref().and_then(BackendSender::synth_load)
        else {
            return Some(shown);
        };
        let percent = (busy * PERCENT).round() as i64;
        let clock = shown.as_str().into();
        if dropouts > 0 {
            return Some(named(
                marks::MSG_SYNTH_LOAD_AND_DROPOUTS,
                &[
                    (fill::CLOCK, clock),
                    (fill::PERCENT, percent.into()),
                    (fill::DROPOUTS, (dropouts as i64).into()),
                ],
            ));
        }
        Some(named(marks::MSG_SYNTH_LOAD, &[(fill::CLOCK, clock), (fill::PERCENT, percent.into())]))
    }

    /// How long the song playing lasts, in seconds.
    pub(crate) fn song_seconds(&self) -> Option<f64> {
        self.player.as_ref().map(|player| player.score().song_seconds())
    }

    /// An answer the player gives on the sender's clock, or None while nothing has played.
    fn asking<T>(&self, question: impl Fn(&Player, f64) -> T) -> Option<T> {
        let (sender, player) = (self.sender.as_ref()?, self.player.as_ref()?);
        Some(question(player, sender.now()))
    }

    /// Have a sender running that is open on ports: the one there is where it is open on them all, and has no sound
    /// output to return to, else one started afresh on them and on those it was open on, but the devices no longer
    /// connected, what played ended.
    fn open_ports(&mut self, ports: Vec<OpenedPort>) -> Result<(), PlaybackError> {
        let is_running = self.sender.as_ref().is_some_and(BackendSender::is_running);
        let is_open_on_all = is_running && ports.iter().all(|port| self.ports.contains(port));
        if is_open_on_all && !self.has_output_to_return_to() {
            return Ok(());
        }
        if let Some(mut sender) = self.sender.take() {
            sender.close();
        }
        self.player = None;
        let mut wanted: Vec<OpenedPort> =
            self.ports.iter().filter(|port| is_connected(port)).cloned().collect();
        for port in ports {
            if !wanted.contains(&port) {
                wanted.push(port);
            }
        }
        self.sender = Some(BackendSender::start(&wanted)?);
        #[cfg(feature = "testing")]
        self.give_sender_test_clock();
        self.ports = wanted;
        self.keys_tempo = None;
        self.sent_plugins.clear();
        let plugins = std::mem::take(&mut self.plugins);
        self.play_plugins(&plugins);
        self.sent_inputs.clear();
        let inputs = std::mem::take(&mut self.inputs);
        self.play_inputs(inputs);
        Ok(())
    }

    /// A score of a document's current song through the routes given, with the sender open on their ports and the player
    /// holding it, what plays going on as an edit not heard yet left it; the sender's clock now.
    fn ready_on(
        &mut self,
        document: &Document,
        routes: Vec<(TrackId, TrackOutput)>,
    ) -> Result<f64, PlaybackError> {
        self.stop_another_song(document);
        let playing = self.is_playing();
        let seed = match self.seed {
            Some(seed) if playing => seed,
            _ => self.seeds.draw(),
        };
        self.seed = Some(seed);
        self.open_ports(ports_of(&routes))?;
        // The sender alone knows its sample rate and how long plugins wait, so the routes are timed once it is open.
        if playing {
            self.follow_plugin_delay();
        } else {
            self.start_plugin_delay();
        }
        let routes = self.delayed(document, routes);
        let score = self.render(document, &routes)?;
        if self.is_playing() {
            self.follows_revision(document.revision());
            self.take_edited_song(document, score, routes)?;
            return self.sender.as_ref().map(BackendSender::now).ok_or_else(sender_gone);
        }
        self.set_up_sender(document, &routes)?;
        let now = self.sender.as_ref().map(BackendSender::now).ok_or_else(sender_gone)?;
        self.song = Some(document.song().id());
        self.following = Some(ScoreInputs {
            revision: document.revision(),
            music: document.setlist().music(),
            routes,
            scenes: scene_ids(document.song()),
            seen: document.revision(),
            changed_at: std::time::Instant::now(),
        });
        self.player = Some(Player::new(score, LAUNCH_LEAD_SECONDS));
        Ok(now)
    }

    /// Each track's route for playing a document's song: one that plays now on the same channel, early by the delays
    /// on its way.
    fn routes_now(&self, document: &Document) -> Vec<(TrackId, TrackOutput)> {
        let following = self.following.as_ref().filter(|_| self.is_playing());
        let routes = routes_after(document, following.map_or(&[], |following| &following.routes));
        self.delayed(document, routes)
    }

    /// A document's song's routes, each track's early by the latency of the MIDI device it plays through, by the delay of
    /// the plugin it plays through, where it plays through one that has loaded (`early_on`), and, where it is heard in the
    /// mix, by that of each plugin effect that plays on its way out, so that every track is heard in time with the others.
    fn delayed(
        &self,
        document: &Document,
        mut routes: Vec<(TrackId, TrackOutput)>,
    ) -> Vec<(TrackId, TrackOutput)> {
        for (track, route) in &mut routes {
            let effects = match route.place_in_mix() {
                Some(_) => {
                    let wait = self.plugin_delay_seconds();
                    track_effects_delay(document, *track, (&self.effects, wait))
                }
                None => 0.0,
            };
            let plugin = self.early_on(&route.port).unwrap_or_default();
            route.early = route.latency + plugin + effects;
        }
        routes
    }

    /// How early, in seconds, the events on a port are sent where the port is a plugin's that has loaded: by the
    /// plugin's delay and how much later a live plugin's sound comes (3933 A, 3982); none on any other port.
    fn early_on(&self, port: &str) -> Option<f64> {
        let plugin = self.plugins.iter().find(|plugin| plugin_port(plugin.slot) == port)?;
        Some(plugin.delay + self.plugin_delay_seconds())
    }

    /// How much later than its MIDI or the sound it is given a plugin is heard, beside its own delay, in seconds.
    fn plugin_delay_seconds(&self) -> f64 {
        self.plugin_delay as f64 / self.sample_rate()
    }

    /// The sample rate its sender plays at, or the program's own before one runs.
    fn sample_rate(&self) -> f64 {
        self.sender.as_ref().map_or(f64::from(SAMPLE_RATE), BackendSender::rate)
    }

    /// The sample rate of the sound card its sender plays through, while one runs.
    pub(crate) fn rate(&self) -> Option<f64> {
        self.sender.as_ref().filter(|sender| sender.is_running()).map(BackendSender::rate)
    }

    /// Play through these plugin effects from now on: where one loaded, ended or changed its delay, what plays follows
    /// the set at once, its sounds sent again with each effect's block.
    pub(crate) fn play_effects(&mut self, effects: &[PlayingEffect]) {
        self.is_delay_changed |= self.effects != effects;
        self.effects = effects.to_vec();
    }

    /// Play these plugins from now on, each in its slot, sending the sender each change; given none, this transport's
    /// sender plays no plugin.
    pub(crate) fn play_plugins(&mut self, plugins: &[PlayingPlugin]) {
        let is_delay_changed = |plugin: &PlayingPlugin| {
            let old = self.plugins.iter().find(|old| old.slot == plugin.slot);
            old.is_some_and(|old| old.block == plugin.block && old.delay != plugin.delay)
        };
        self.is_delay_changed |= plugins.iter().any(is_delay_changed);
        self.plugins = plugins.to_vec();
        let Some(sender) = self.sender.as_mut() else {
            self.sent_plugins.clear();
            return;
        };
        for gone in self
            .sent_plugins
            .iter()
            .filter(|sent| !plugins.iter().any(|plugin| plugin.slot == sent.slot))
        {
            sender.play_plugin(gone.slot, None);
        }
        for plugin in plugins.iter().filter(|plugin| {
            !self
                .sent_plugins
                .iter()
                .any(|sent| sent.block == plugin.block && sent.slot == plugin.slot)
        }) {
            sender.play_plugin(plugin.slot, Some(plugin.block.clone()));
        }
        self.sent_plugins = plugins.to_vec();
    }

    /// Play these audio inputs from now on, each in its slot, sending the sender each change; given none, no input is
    /// open.
    pub(crate) fn play_inputs(&mut self, inputs: Vec<HeardInput>) {
        self.inputs = inputs;
        let Some(sender) = self.sender.as_mut() else {
            self.sent_inputs.clear();
            return;
        };
        let is_heard = |slot: usize| self.inputs.iter().any(|input| input.slot == slot);
        for gone in self.sent_inputs.iter().filter(|sent| !is_heard(sent.slot)) {
            sender.play_input(gone.slot, None);
        }
        for input in self.inputs.iter().filter(|input| !self.sent_inputs.contains(input)) {
            sender.play_input(input.slot, Some(input));
        }
        self.sent_inputs = self.inputs.clone();
    }

    /// What is wrong with an audio input that has not been told: an interface that has gone is opened again once it is
    /// connected again.
    pub(crate) fn take_input_problem(&mut self) -> Option<InputProblem> {
        let problem = self.sender.as_ref()?.take_input_problem()?;
        if let InputProblem::Lost(interface) = &problem {
            self.sent_inputs.retain(|sent| sent.input.device.name != *interface);
        }
        Some(problem)
    }

    /// Stop what plays where it is another song than the document's current one, since nothing on screen could show or
    /// stop it any more; whether it was. The current song renamed is the same song, and plays on.
    fn stop_another_song(&mut self, document: &Document) -> bool {
        let is_another = self.is_playing() && self.song != Some(document.song().id());
        if is_another {
            self.stop_all();
        }
        is_another
    }

    /// Make the engine ready to sound a MIDI keyboard's keys on the document's song without starting it (3962 A), as
    /// `ready_for_keys` does, through each track's route.
    pub(crate) fn ready_song_for_keys(
        &mut self,
        document: &Document,
        tempo: f64,
    ) -> Result<(), PlaybackError> {
        let routes = self.routes_now(document);
        let routed = |(track, route): &(TrackId, TrackOutput)| {
            Some((*track, routed_instrument(document, *track, route)?))
        };
        let played: Vec<(TrackId, RoutedInstrument<'_>)> =
            routes.iter().filter_map(routed).collect();
        self.ready_for_keys(document, &played, tempo)
    }

    /// Make the engine ready to sound a MIDI keyboard's keys through tracks' routes, each with its instrument, without
    /// playing anything: open on their ports that are connected, each instrument's sound given, and every built-in one
    /// told that playback starts once after the engine opens or a play stops, with a play's seed drawn afresh, then told
    /// each new tempo. Nothing changes while a play runs, whose own setup applies.
    pub(crate) fn ready_for_keys(
        &mut self,
        document: &Document,
        played: &[(TrackId, RoutedInstrument<'_>)],
        tempo: f64,
    ) -> Result<(), PlaybackError> {
        if self.is_playing() {
            return Ok(());
        }
        let routes: Vec<(TrackId, TrackOutput)> =
            played.iter().map(|(track, routed)| (*track, routed.route.clone())).collect();
        self.open_ports(ports_of(&routes).into_iter().filter(is_connected).collect())?;
        let seed = match (self.keys_tempo, self.seed) {
            (Some(_), Some(seed)) => seed,
            _ => self.seeds.draw(),
        };
        self.seed = Some(seed);
        let instruments: Vec<RoutedInstrument<'_>> = played
            .iter()
            .map(|(_, routed)| RoutedInstrument {
                route: routed.route.clone(),
                key: routed.key.clone(),
                ..*routed
            })
            .collect();
        let setup = EngineSetup::new(document, &instruments, seed, &self.effects)?;
        let sender = self.sender.as_mut().ok_or_else(sender_gone)?;
        sender.set_up(&setup);
        let controls = match self.keys_tempo {
            None => start_controls(tempo),
            Some(told) if told != tempo => tempo_controls(tempo).to_vec(),
            Some(_) => Vec::new(),
        };
        self.keys_tempo = Some(tempo);
        self.following = Some(ScoreInputs {
            revision: document.revision(),
            music: document.setlist().music(),
            routes,
            scenes: scene_ids(document.song()),
            seen: document.revision(),
            changed_at: std::time::Instant::now(),
        });
        self.tell_built_ins_now(&controls);
        Ok(())
    }

    /// Tell every built-in instrument the engine plays some controllers at once, tagged as the keys' events are.
    fn tell_built_ins_now(&mut self, controls: &[ControlValue]) {
        let routes = self.following.as_ref().map_or(&[][..], |following| &following.routes);
        let told: Vec<TimelineEvent> = built_in_places(routes)
            .into_iter()
            .flat_map(|(track, place)| {
                TimelineEvent::from_controls(controls, &place, &ClipTag::from_keys(track), 0.0)
            })
            .collect();
        self.send_now(told);
    }

    /// Send events at once, each at the sender's now; nothing while no sender runs.
    pub(crate) fn send_now(&mut self, events: Vec<TimelineEvent>) {
        self.send_after(0.0, events);
    }

    /// The sender's time now, in seconds; its start while no sender runs.
    pub(crate) fn now(&self) -> f64 {
        self.sender.as_ref().map_or(0.0, BackendSender::now)
    }

    /// Send events so many seconds after the sender's now; nothing while no sender runs.
    pub(crate) fn send_after(&mut self, seconds: f64, mut events: Vec<TimelineEvent>) {
        let Some(sender) = self.sender.as_mut() else { return };
        if events.is_empty() {
            return;
        }
        let due = sender.now() + seconds;
        for event in &mut events {
            event.seconds = due;
        }
        Sender::add(sender, events);
    }

    /// The route a track plays through on this engine now, by its last play or its readiness for keys; none where it has
    /// none.
    pub(crate) fn route_of(&self, track: TrackId) -> Option<TrackOutput> {
        let routes = &self.following.as_ref()?.routes;
        routes.iter().find(|(each, _)| *each == track).map(|(_, route)| route.clone())
    }

    /// The first route this engine plays through now, as a Listen's one track plays; none before any.
    pub(crate) fn first_route(&self) -> Option<TrackOutput> {
        let routes = &self.following.as_ref()?.routes;
        routes.first().map(|(_, route)| route.clone())
    }

    /// Whether the engine's sender runs.
    pub(crate) fn is_running(&self) -> bool {
        self.sender.as_ref().is_some_and(BackendSender::is_running)
    }

    /// This transport, its player's events set aside for the song's engine whenever it is told to, as Listen's are
    /// (4056 A).
    pub(crate) fn relaying(mut self) -> Transport {
        self.relay = Some(Relay::default());
        self
    }

    /// Set its player's events aside for the song's engine from now on, on a route of that engine, or with none play
    /// them here.
    pub(crate) fn relay_events(&mut self, onto: Option<RelayedRoute>) {
        if let Some(relay) = self.relay.as_mut() {
            relay.relay_events(onto);
        }
    }

    /// Whether its player's events go to the song's engine now.
    pub(crate) fn is_relaying(&self) -> bool {
        self.relay.as_ref().is_some_and(Relay::is_relaying)
    }

    /// The requests its player set aside for the song's engine since last asked; none where there are none.
    pub(crate) fn take_relayed(&mut self) -> Option<RelayedRequests> {
        let now = self.sender.as_ref()?.now();
        self.relay.as_mut()?.take(now)
    }

    /// Send another engine's player's requests on into this engine, each time moved onto this engine's clock and early
    /// by the delays of the route it is sent to, as the song's own events are (3933 A); nothing while no sender runs.
    pub(crate) fn send_relayed(&mut self, relayed: RelayedRequests) {
        let Some(now) = self.sender.as_ref().map(BackendSender::now) else { return };
        let sent = self.on_this_clock(relayed, now);
        let Some(sender) = self.sender.as_mut() else { return };
        for request in sent {
            match request {
                RelayedRequest::Add(events) => sender.add(events),
                RelayedRequest::Forget { tag, after, .. } => sender.forget(&tag, after),
                RelayedRequest::StopTag(tag) => sender.stop_tag(&tag),
                RelayedRequest::StopAll(tags) => sender.stop_tags(&tags),
            }
        }
    }

    /// Another engine's player's requests with their times moved onto this engine's clock, which reads now, each early
    /// by the delays of the route its events go to: the plugin's it plays and the plugin effects' on its way out.
    fn on_this_clock(&self, relayed: RelayedRequests, now: f64) -> Vec<RelayedRequest> {
        let moved = |route: &RelayedRoute| now - relayed.now - self.early_of(route);
        let on_clock = |request| match request {
            RelayedRequest::Add(mut events) => {
                for event in &mut events {
                    event.seconds += moved(&RelayedRoute::of(event));
                }
                RelayedRequest::Add(events)
            }
            RelayedRequest::Forget { tag, route, after } => {
                RelayedRequest::Forget { after: after + moved(&route), tag, route }
            }
            other => other,
        };
        relayed.requests.into_iter().map(on_clock).collect()
    }

    /// How early another engine's events on a port and channel are sent: as early as the route of the track that plays
    /// there, but for the latency of a MIDI device, which nothing listened to on its own is lined up with; not at all
    /// where no track plays there.
    fn early_of(&self, relayed: &RelayedRoute) -> f64 {
        let routes = self.following.as_ref().map_or(&[][..], |following| &following.routes);
        let is_route =
            |route: &&TrackOutput| route.port == relayed.port && route.channel == relayed.channel;
        let played = routes.iter().map(|(_, route)| route).find(is_route);
        played.map_or(0.0, |route| route.early - route.latency)
    }

    /// What the sender was given, as the offline renderer plays it, for a test of how the keys sound: what the engine
    /// is told before the first note, and every event sent since.
    #[cfg(feature = "testing")]
    pub fn sent_requests(&self) -> Vec<RenderRequest> {
        self.sender.as_ref().map(BackendSender::sent_requests).unwrap_or_default()
    }

    /// Stop the sender as the backend's thread stops when it fails, for a test that the next key starts it again.
    #[cfg(feature = "testing")]
    pub fn stop_sender(&mut self) {
        if let Some(sender) = self.sender.as_mut() {
            sender.close();
        }
    }
}

/// The ports some routes play through, each once, in order by name.
fn ports_of(routes: &[(TrackId, TrackOutput)]) -> Vec<OpenedPort> {
    let mut names: Vec<String> = routes.iter().flat_map(|(_, route)| route.ports()).collect();
    names.sort();
    names.dedup();
    names.iter().map(|name| opened_port(name)).collect()
}

/// Whether a port can be opened now: one inside llamatron, or a MIDI device's that is connected.
fn is_connected(port: &OpenedPort) -> bool {
    port.kind != PortKind::Midi || output_port_names().contains(&port.name)
}

/// Why a launch found no sender.
fn sender_gone() -> PlaybackError {
    PlaybackError::new(errors::ERR_SENDER_DID_NOT_START.to_string())
}

/// A port as the daemon opens it, its kind told by its name.
pub(crate) fn opened_port(name: &str) -> OpenedPort {
    if let Some(group) = name.strip_prefix(BUILT_IN_PORT_PREFIX) {
        let group = Rational::parse_whole(group).unwrap_or(0);
        return OpenedPort { name: name.to_string(), kind: PortKind::BuiltIn { group } };
    }
    if let Some(port) = name.strip_prefix(FLUIDSYNTH_PORT_PREFIX) {
        let port = Rational::parse_whole(port).unwrap_or(0);
        return OpenedPort { name: name.to_string(), kind: PortKind::FluidSynth { port } };
    }
    if let Some(slot) = name.strip_prefix(PLUGIN_PORT_PREFIX) {
        let slot = Rational::parse_whole(slot).unwrap_or(0);
        return OpenedPort { name: name.to_string(), kind: PortKind::Plugin { slot } };
    }
    if let Some(slot) = name.strip_prefix(INPUT_PORT_PREFIX) {
        let slot = Rational::parse_whole(slot).unwrap_or(0);
        return OpenedPort { name: name.to_string(), kind: PortKind::Input { slot } };
    }
    OpenedPort { name: name.to_string(), kind: PortKind::Midi }
}

/// The name of one of FluidSynth's ports, counted from 0.
pub(crate) fn fluidsynth_port(port: usize) -> String {
    format!("{FLUIDSYNTH_PORT_PREFIX} {port}")
}

/// The instrument of any track, by its key.
pub(crate) fn instrument<'a>(document: &'a Document, key: &str) -> Option<&'a Instrument> {
    document.setlist().instrument(key)
}

/// Whether a track plays through an instrument that can make sound, a MIDI device it plays through having a MIDI port on
/// this computer.
fn has_a_device(document: &Document, track: TrackId) -> bool {
    document.song().track_instrument(track).is_some_and(|instrument| {
        let lacks_a_port =
            instrument.plays_midi_device() && midi_device_of(document, instrument).is_none();
        instrument.can_make_sound() && !lacks_a_port
    })
}

/// The tracks of the current song whose MIDI port is not connected, each with the name of the port.
fn missing_devices(document: &Document) -> Vec<(String, String)> {
    let connected = output_port_names();
    let mut missing = Vec::new();
    for (track, instrument) in played_instruments(document.song()) {
        let port = port_of(document, instrument).filter(|port| !connected.contains(port));
        if let Some(port) = port {
            missing.push((document.song().track_name(track), port));
        }
    }
    missing
}

/// Each track's route, for the tracks whose instrument has a device or is built in: the route of the instrument that it
/// plays, its own or another track's, so that the tracks of one instrument play on it together.
pub fn routes(document: &Document) -> Vec<(TrackId, TrackOutput)> {
    routes_after(document, &[])
}

/// Each track's route, as `routes` gives them, an instrument among those that play staying on the channel it plays
/// through, one whose tracks were muted since then too, so that none is heard through another's sound until what plays
/// is played anew.
fn routes_after(
    document: &Document,
    playing: &[(TrackId, TrackOutput)],
) -> Vec<(TrackId, TrackOutput)> {
    let song = document.song();
    let owners = played_instruments(song);
    let channels = InstrumentChannels::of(song, &owners, playing);
    let plugins = song_plugins(document);
    let route_of = |(owner, held): &(TrackId, &Instrument)| {
        let place = PluginPlace::Synth { song: song.id(), track: *owner };
        let route = if held.is_built_in() {
            let key = InstrumentOwner { song: document.current_song_name(), track: *owner }.key();
            built_in_route(&key, *lookup(&channels.built_in, owner)?)
        } else if let Some(plugin) = plugins.iter().find(|plugin| plugin.place == place) {
            plugin_route(held, plugin.slot)
        } else if held.uses_fluidsynth() {
            fluidsynth_route(held, channels.fluidsynth_channel(song, *owner)?)
        } else {
            device_route(document, held)?
        };
        Some((*owner, TrackOutput { owner: Some(*owner), ..route }))
    };
    let routes: Vec<(TrackId, TrackOutput)> = owners.iter().filter_map(route_of).collect();
    let of_track = |track: TrackId| {
        let route = lookup(&routes, &song.instrument_owner(track)?)?;
        Some((track, route.clone()))
    };
    song.track_ids().into_iter().filter_map(of_track).collect()
}

/// Each instrument that a song's tracks play, once, with the track it belongs to, in the order of the tracks that play
/// them.
fn played_instruments(song: &Song) -> Vec<(TrackId, &Instrument)> {
    let mut owners: Vec<(TrackId, &Instrument)> = Vec::new();
    for owner in song.track_ids().into_iter().filter_map(|track| song.instrument_owner(track)) {
        if lookup(&owners, &owner).is_none() {
            owners.extend(song.track(owner).map(|held| (owner, held.own_instrument())));
        }
    }
    owners
}

/// The numbers of a song's instruments, by the track each belongs to: of a built-in one, which of the built-in synths it
/// is; of one of FluidSynth's melodic ones with a track that is not muted, which melodic channel it plays on; and of one
/// of FluidSynth's drum ones, which drum channel.
struct InstrumentChannels {
    built_in: Vec<(TrackId, usize)>,
    melodic: Vec<(TrackId, usize)>,
    drums: Vec<(TrackId, usize)>,
}

impl InstrumentChannels {
    /// The numbers of some instruments of a song, each one that plays now with the number it has.
    fn of(
        song: &Song,
        owners: &[(TrackId, &Instrument)],
        playing: &[(TrackId, TrackOutput)],
    ) -> InstrumentChannels {
        let number_playing = |owner: TrackId, number: fn(&TrackOutput) -> Option<usize>| {
            let mut routes = playing.iter().map(|(_, route)| route);
            routes.find(|route| route.owner == Some(owner)).and_then(number)
        };
        let is_heard = |owner: TrackId| {
            let plays = |track: &Track| song.instrument_owner(track.id()) == Some(owner);
            song.tracks().iter().any(|track| !track.get(&track::MUTE) && plays(track))
        };
        let built_in: Vec<(TrackId, Option<usize>)> = owners
            .iter()
            .filter(|(_, held)| held.is_built_in())
            .map(|(owner, _)| (*owner, number_playing(*owner, built_in_number)))
            .collect();
        let melodic: Vec<(TrackId, Option<usize>)> = owners
            .iter()
            .filter(|(owner, held)| held.uses_fluidsynth() && !is_drum(song, *owner))
            .map(|(owner, _)| (*owner, number_playing(*owner, melodic_number)))
            .filter(|(owner, number)| number.is_some() || is_heard(*owner))
            .collect();
        let drums: Vec<(TrackId, Option<usize>)> = owners
            .iter()
            .filter(|(owner, held)| held.uses_fluidsynth() && is_drum(song, *owner))
            .map(|(owner, _)| (*owner, number_playing(*owner, drum_number)))
            .collect();
        InstrumentChannels {
            built_in: numbered(&built_in),
            melodic: numbered(&melodic),
            drums: numbered(&drums),
        }
    }

    /// FluidSynth's channel of a track's own instrument, more instruments than channels of a kind taking them in turn;
    /// none for a melodic one whose every track is muted.
    fn fluidsynth_channel(&self, song: &Song, owner: TrackId) -> Option<u8> {
        let (numbers, channels) = match is_drum(song, owner) {
            true => (&self.drums, &DRUM_CHANNELS[..]),
            false => (&self.melodic, &MELODIC_CHANNELS[..]),
        };
        let number = lookup(numbers, &owner)?;
        Some(channels[number % channels.len()])
    }
}

/// Whether a track of a song is a drum track.
fn is_drum(song: &Song, track: TrackId) -> bool {
    song.track(track).is_some_and(Track::is_drum)
}

/// Each instrument with its number: the one it has, else the first that none has, in the instruments' order.
fn numbered(owners: &[(TrackId, Option<usize>)]) -> Vec<(TrackId, usize)> {
    let is_taken = |number: &usize| owners.iter().any(|(_, taken)| *taken == Some(*number));
    let mut free = (0..).filter(|number| !is_taken(number));
    let number_of = |(owner, number): &(TrackId, Option<usize>)| {
        Some((*owner, number.or_else(|| free.next())?))
    };
    owners.iter().filter_map(number_of).collect()
}

/// Which melodic channel of FluidSynth's, counted from 0, a route plays through; none for another route.
fn melodic_number(route: &TrackOutput) -> Option<usize> {
    number_among(&MELODIC_CHANNELS, route)
}

/// Which drum channel of FluidSynth's, counted from 0, a route plays through; none for another route.
fn drum_number(route: &TrackOutput) -> Option<usize> {
    number_among(&DRUM_CHANNELS, route)
}

fn number_among(channels: &[u8], route: &TrackOutput) -> Option<usize> {
    let PortKind::FluidSynth { port } = opened_port(&route.port).kind else { return None };
    let played = fluid_channel(port, usize::try_from(route.channel).ok()?);
    channels.iter().position(|channel| usize::from(*channel) == played)
}

/// Which of the built-in synths, counted from 0, a route plays through; none for another route.
fn built_in_number(route: &TrackOutput) -> Option<usize> {
    built_in_place(&route.port, route.channel)
}

/// Which of the built-in synths, counted from 0, a port's channel plays; none for a port that is not built in.
pub(crate) fn built_in_place(port: &str, channel: i64) -> Option<usize> {
    let PortKind::BuiltIn { group } = opened_port(port).kind else { return None };
    Some(group * INSTRUMENTS_PER_PORT + usize::try_from(channel).ok()?)
}

/// The route a track takes through FluidSynth: the channel given it among all of FluidSynth's, its instrument's sound as
/// the program unless that is a drums' channel, and its pan.
pub(crate) fn fluidsynth_route(held: &Instrument, channel: u8) -> TrackOutput {
    let sound = held.own(&GM_SOUND).filter(|_| !DRUM_CHANNELS.contains(&channel));
    let program = sound.map(|sound| sound - MIN_GM_SOUND);
    let place = usize::from(channel);
    let route = TrackOutput::new(fluidsynth_port(place / CHANNELS), (place % CHANNELS) as i64);
    TrackOutput { program, pan: held.pan_control(), ..route }
}

/// The route a track takes through a plugin: its slot's port, its pan, early by nothing until the plugin's delay is
/// known (`PluginRoutes::delay_routes`).
pub(crate) fn plugin_route(held: &Instrument, slot: usize) -> TrackOutput {
    TrackOutput { pan: held.pan_control(), ..TrackOutput::new(plugin_port(slot), 0) }
}

/// The port of a plugin's slot.
pub(crate) fn plugin_port(slot: usize) -> String {
    format!("{PLUGIN_PORT_PREFIX} {slot}")
}

/// The route a track on a built-in instrument plays through, the number-th synth the play uses: a channel of a built-in
/// port, carrying the instrument's name so that the backend compiles its sound.
pub(crate) fn built_in_route(name: &str, number: usize) -> TrackOutput {
    let port = format!("{BUILT_IN_PORT_PREFIX} {}", number / INSTRUMENTS_PER_PORT);
    let channel = (number % INSTRUMENTS_PER_PORT) as i64;
    TrackOutput { sound: Some(name.to_string()), ..TrackOutput::new(port, channel) }
}

/// The port and channel pairs the set's instruments use on the devices connected now, each once.
fn channels_in_use(document: &Document) -> Vec<(String, i64)> {
    let connected = output_port_names();
    let mut pairs: Vec<(String, i64)> = Vec::new();
    for (_, instrument) in document.setlist().sounding_instruments() {
        let route = device_route(document, instrument);
        let Some(TrackOutput { port, channel, .. }) = route else { continue };
        let pair = (port, channel);
        if connected.contains(&pair.0) && !pairs.contains(&pair) {
            pairs.push(pair);
        }
    }
    pairs.sort();
    pairs
}

/// Each scene's id by its place.
fn scene_ids(song: &Song) -> Vec<SceneId> {
    song.scenes().iter().map(Scene::id).collect()
}

/// Where a scene that played at a place is after an edit: the place of the scene of its id, or None where it has gone.
fn scene_after_edit(old: usize, old_scenes: &[SceneId], new_scenes: &[SceneId]) -> Option<usize> {
    let id = old_scenes.get(old)?;
    new_scenes.iter().position(|found| found == id)
}

/// A program change at a moment for every track whose route an edit changed and whose instrument chooses a sound, since a
/// clip's own program change comes only at its start.
fn program_changes(
    old: &[(TrackId, TrackOutput)],
    new: &[(TrackId, TrackOutput)],
    seconds: f64,
) -> Vec<TimelineEvent> {
    let mut changes = Vec::new();
    for (track, route) in new {
        let Some(program) = route.program else {
            continue;
        };
        let unchanged = old.iter().any(|(name, held)| name == track && held == route);
        if unchanged {
            continue;
        }
        changes.push(TimelineEvent {
            whole: Rational::ZERO,
            seconds,
            port: route.port.clone(),
            channel: route.channel,
            kind: PROGRAM_CHANGE,
            number: program,
            value: 0,
            tag: ClipTag { scene: EDIT_SCENE, track: *track, play: 0 },
            switch: false,
            details: NoteDetails::default(),
        });
    }
    changes
}

#[cfg(test)]
mod tests {
    use llamatron_document::testing::sets::read_set;
    use llamatron_document::testing::test_names::LEAD;
    use llamatron_engine::realizer::TEST_SEED;
    use llamatron_model::addresses::addressed::SettingRows as _;
    use llamatron_model::addresses::TrackRef;
    use llamatron_model::fields::field_edits::FieldEdit;

    use super::*;
    use crate::realtime::timeline::NOTE_ON;
    use crate::sound_spec::sound_seed;

    /// A FluidSynth track muted while it plays leaves every track on its channel, itself until what plays is played
    /// anew, and so does one unmuted then.
    #[test]
    fn a_fluidsynth_track_muted_while_it_plays_moves_no_track_to_another_channel() {
        let set = read_set("playing/as_many_melodic_tracks_as_fluidsynth_plays.yml");
        let mut document = Document::new(set, None);
        // No other track uses the second track's instrument, as one does the first's.
        let second = TrackRef { id: routes(&document)[1].0 };
        let turn_mute = |document: &mut Document| {
            let turned = document
                .change_whole_set(|scope, _| second.edit(scope, track::MUTE.id(), FieldEdit::Flip));
            turned.expect("the track takes it");
        };
        let playing = routes(&document);
        turn_mute(&mut document);
        assert_ne!(routes(&document), playing, "a play from silence passes over the muted track");
        assert_eq!(routes_after(&document, &playing), playing);
        let without_second = routes(&document);
        turn_mute(&mut document);
        let after = routes_after(&document, &without_second);
        assert!(without_second.iter().all(|route| after.contains(route)), "{after:?}");
    }

    /// A track that uses another track's instrument plays the one synth that the other track plays, as in the WAV export,
    /// and a third track plays one of its own.
    #[test]
    fn a_track_that_uses_another_tracks_instrument_plays_the_same_synth() {
        let set = read_set("playing/a_synth_used_by_two_tracks.yml");
        let document = Document::new(set, None);
        let routes = routes(&document);
        let [(_, owners), (_, users), (_, others)] = &routes[..] else {
            panic!("expected three routes: {routes:?}");
        };
        assert_eq!(owners, users);
        assert_ne!((&owners.port, owners.channel), (&others.port, others.channel));
        let played = routed_instruments(&document, &routes);
        let setup = EngineSetup::new(&document, &played, TEST_SEED, &[]);
        let sounds = setup.expect("the set's sounds are valid").sounds;
        let synths = 2;
        assert_eq!(sounds.len(), synths);
    }

    /// A note of Listen's on a plugin track goes into the song's engine early by its route's delays, the plugin's and
    /// how much later a live plugin's sound comes, as the song's own notes through it are, and a forget of Listen's
    /// notes after a time by as much, so that Listen through a plugin is heard on time (3933 A, 4271).
    #[test]
    fn listens_notes_into_a_plugin_are_sent_early_by_its_routes_delays_as_the_songs_are() {
        let document = Document::new(read_set("pages/listening.yml"), None);
        let (delay, slot, plugin_delay) = (0.01, 0, 128);
        let plugin = PlayingPlugin { slot, block: std::path::PathBuf::new(), delay };
        let mut song = Transport { plugins: vec![plugin], plugin_delay, ..Transport::default() };
        let track = TrackId::first_free(std::iter::empty());
        let route = TrackOutput::new(plugin_port(slot), 0);
        let routes = song.delayed(&document, vec![(track, route.clone())]);
        let early = routes[0].1.early;
        assert!(early > delay, "by its delay and the time a live plugin waits: {early}");
        song.following = Some(ScoreInputs {
            revision: document.revision(),
            music: document.setlist().music(),
            routes,
            scenes: Vec::new(),
            seen: document.revision(),
            changed_at: std::time::Instant::now(),
        });
        let (listen_now, song_now, at) = (1.0, 5.0, 2.0);
        let (middle_c, velocity) = (60, 100);
        let tag = ClipTag::from_listen(&ClipTag::from_keys(track));
        let note = TimelineEvent {
            whole: Rational::ZERO,
            seconds: at,
            port: route.port.clone(),
            channel: route.channel,
            kind: NOTE_ON,
            number: middle_c,
            value: velocity,
            tag: tag.clone(),
            switch: false,
            details: NoteDetails::default(),
        };
        let forget = RelayedRequest::Forget { tag, route: RelayedRoute::of(&note), after: at };
        let relayed = RelayedRequests {
            requests: vec![RelayedRequest::Add(vec![note]), forget],
            now: listen_now,
        };
        let on_time = at + song_now - listen_now - early;
        let sent = song.on_this_clock(relayed, song_now);
        let [RelayedRequest::Add(events), RelayedRequest::Forget { after, .. }] = &sent[..] else {
            panic!("the note and the forget are sent: {sent:?}");
        };
        assert!((events[0].seconds - on_time).abs() < f64::EPSILON, "{events:?}");
        assert!((after - on_time).abs() < f64::EPSILON, "{after}");
    }

    #[test]
    fn each_play_draws_a_fresh_seed_that_its_draws_and_its_sound_take() {
        let document = Document::new(read_set("pages/two_by_two_set.yml"), None);
        let mut transport = Transport::default();
        let first_scene = 0;
        let mut play_and_stop = || {
            transport.play_scene(&document, first_scene).expect("the song plays");
            let seeds = (transport.play_seed(), transport.sound_play_seed());
            transport.stop_all();
            seeds
        };
        let (first, first_sound) = play_and_stop();
        let (second, second_sound) = play_and_stop();
        let first = first.expect("the first play's seed");
        let second = second.expect("the second play's seed");
        assert_ne!(first, second, "the second play draws another seed");
        assert_eq!(first_sound, Some(sound_seed(first)), "the first play's sound takes its seed");
        assert_eq!(
            second_sound,
            Some(sound_seed(second)),
            "the second play's sound takes its seed"
        );
    }

    /// An edit can be heard through a route only when the sender is open on its port: a preview opened on a built-in
    /// synth's port is open for that instrument's route, and not for the same instrument once its Engine is FluidSynth,
    /// which the preview then launches again on.
    #[test]
    fn a_transport_is_open_only_for_routes_through_its_ports() {
        let track = TrackId::first_free(std::iter::empty());
        let first_synth = 0;
        let built_in = built_in_route(LEAD, first_synth);
        let fluid = TrackOutput::new(fluidsynth_port(0), built_in.channel);
        let transport =
            Transport { ports: vec![opened_port(&built_in.port)], ..Transport::default() };
        assert!(transport.is_open_for(&[(track, built_in)]));
        assert!(!transport.is_open_for(&[(track, fluid)]));
    }
}
