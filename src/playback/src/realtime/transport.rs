// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The transport: the program's side of real-time playback, between the session
//! and the player. It says why nothing can play before anything is rendered, works out each track's route from its
//! instrument, starts the sender on the ports the routes need, launches through the player, ticks it from the app's loop,
//! and answers the lights' questions.

use llamatron_backend::constants::wire::INSTRUMENTS_PER_PORT;
use llamatron_backend::fluid::FLUID_CHANNELS;
use llamatron_backend::protocol::live::{OpenedPort, PortKind};
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::value_error::ValueError;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_document::Document;
use llamatron_engine::error::Rendered;
use llamatron_engine::pattern_plays::PlayingPlace;
use llamatron_engine::realizer::draw_seed;
use llamatron_math::mersenne_twister::MersenneTwister;
#[cfg(feature = "testing")]
use llamatron_math::mersenne_twister::Seed;
use llamatron_math::rational::Rational;
use llamatron_midi::{DRUM_CHANNEL, MELODIC_CHANNELS, MIN_CHANNEL};
use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::objects::instrument::settings::MIN_GM_SOUND;
use llamatron_model::objects::instrument::{Instrument, CHANNEL, GM_SOUND, LATENCY, MIXER};
use llamatron_model::objects::scene::Scene;
use llamatron_model::objects::setlist::music::SetMusic;
use llamatron_model::objects::song::endless_scenes::loop_error_lines;
use llamatron_model::objects::song::{self, Song};
use llamatron_model::objects::track::{self, Track};
use llamatron_strings::{errors, fill, marks, messages, named};
#[cfg(feature = "testing")]
use llamatron_synthesis::dsp::PlaySeed;
use llamatron_synthesis::dsp::{MILLISECONDS_A_SECOND, PERCENT};
use llamatron_synthesis::mixers::FIRST_SUBMIXER;
use llamatron_synthesis::synth::note_details::NoteDetails;

use crate::clock::clock;
use crate::constants::ports::{BUILT_IN_PORT_PREFIX, FLUIDSYNTH_PORT_PREFIX};
use crate::error::{cannot_play, PlaybackError};
use crate::offline::fluidsynth_installed;
use crate::realtime::backend::{output_port_names, BackendSender, RouteSound};
use crate::realtime::player::{ClipLaunch, PlayPlace, PlayableSongUpdate, Player, Sender};
use crate::realtime::score::PlayableSong;
#[cfg(feature = "testing")]
use crate::realtime::test_clock::TestClock;
use crate::realtime::timeline::{ClipTag, TimelineEvent, TrackOutput, PROGRAM_CHANGE};
use crate::sound_spec::{
    fluid_channel_effects, mixers_spec, sound_seed, synth_spec, FluidChannels, SetGiven,
};

/// How far ahead of now a launch from silence starts, so that its first window reaches the sender before it is due.
const LAUNCH_LEAD_SECONDS: f64 = 0.003;

/// The program's side of real-time playback: the sender while open, the player while something has played, and the
/// seed the song's random parts are drawn from while it plays.
#[derive(Default)]
pub struct Transport {
    sender: Option<BackendSender>,
    ports: Vec<OpenedPort>,
    player: Option<Player>,
    song_name: String,
    previewing: bool,
    seed: Option<i64>,
    /// What each new play's seed is drawn from, seeded from the clock at the first play unless a test seeds it.
    seeds: Option<MersenneTwister>,
    /// What plays was made from, for hearing an edit made while it plays.
    following: Option<ScoreInputs>,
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
        if routes(document).iter().any(|(_, route)| route.port.starts_with(FLUIDSYNTH_PORT_PREFIX))
            && !fluidsynth_installed()
        {
            return Some(cannot_play(errors::ERR_FLUIDSYNTH_NOT_INSTALLED.to_string()));
        }
        let lines = loop_error_lines(document.setlist(), document.song());
        if !lines.is_empty() {
            return Some(Refused::shown(errors::ERR_LOOP_SCENES_TITLE, lines));
        }
        None
    }

    /// Play the current song from a scene, every clip of it; whether it waits for the next bar of what plays.
    pub fn play_scene(&mut self, document: &Document, index: usize) -> Result<bool, PlaybackError> {
        self.previewing = false;
        let now = self.ready_on(document, self.routes_now(document))?;
        let (Some(sender), Some(player)) = (self.sender.as_mut(), self.player.as_mut()) else {
            return Err(sender_gone());
        };
        let waits = player.next_bar(now).is_some();
        player.play_scene(sender, now, index);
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
        let (Some(sender), Some(player)) = (self.sender.as_mut(), self.player.as_mut()) else {
            return Err(sender_gone());
        };
        let waits = player.next_bar(now).is_some();
        player.loop_song(sender, now);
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
        let (Some(sender), Some(player)) = (self.sender.as_mut(), self.player.as_mut()) else {
            return Err(sender_gone());
        };
        let waits = player.next_bar(now).is_some();
        player.play_clips(sender, now, launch);
        Ok(waits)
    }

    /// Stop everything playing, silencing what sounded.
    pub fn stop_all(&mut self) {
        let Some(sender) = self.sender.as_mut() else {
            return;
        };
        if let Some(player) = self.player.as_mut() {
            player.stop_all(sender);
        }
        self.previewing = false;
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
        self.sender = None;
        self.player = None;
        self.following = None;
        ended
    }

    /// Lose the sound output as an unplugged one is lost, for a test of what a person is told.
    #[cfg(feature = "testing")]
    pub(crate) fn lose_output(&self) {
        if let Some(sender) = &self.sender {
            sender.lose_output();
        }
    }

    /// Hear an edit to the document made while its song plays, and plan ahead; what the status line says of an edit that
    /// cannot be heard, if anything. Another song made current stops what plays.
    pub fn tick(&mut self, document: &Document) -> Option<String> {
        let mut said = None;
        if self.is_playing() && self.following.is_some() {
            if self.stop_another_song(document) {
                return None;
            }
            said = self.hear_edit(document);
        }
        self.plan_ahead();
        said
    }

    /// Hear an edit made while the song plays: an edit of sounds alone at once, its sounds sent without the song
    /// rendered again; an edit of the music once it has settled, the song rendered again.
    fn hear_edit(&mut self, document: &Document) -> Option<String> {
        let revision = document.revision();
        if self.following.as_ref().is_some_and(|following| following.revision == revision) {
            return None;
        }
        let new_routes = self.routes_now(document);
        if self.is_sound_edit(document, revision, &new_routes) {
            self.follows_revision(revision);
            let sender = self.sender.as_mut()?;
            return send_sounds(sender, document, &new_routes).err().map(ValueError::into_message);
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
                taken.err().map(ValueError::into_message)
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
    ) -> Result<(), ValueError> {
        let (Some(following), Some(sender), Some(player)) =
            (self.following.as_mut(), self.sender.as_mut(), self.player.as_mut())
        else {
            return Ok(());
        };
        let song = document.song();
        following.music = document.setlist().music();
        send_sounds(sender, document, &new_routes)?;
        let now = sender.now();
        let changes = program_changes(&following.routes, &new_routes, now + LAUNCH_LEAD_SECONDS);
        if !changes.is_empty() {
            Sender::add(sender, changes);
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

    /// Plan ahead: turn the moments due within the lookahead into queued events.
    pub(crate) fn plan_ahead(&mut self) {
        let (Some(sender), Some(player)) = (self.sender.as_mut(), self.player.as_mut()) else {
            return;
        };
        let now = sender.now();
        player.tick(sender, now);
    }

    /// Whether the sender is open on every port the routes play through, so that an edit through them can be heard
    /// without launching again.
    pub(crate) fn is_open_for(&self, routes: &[(TrackId, TrackOutput)]) -> bool {
        routes.iter().all(|(_, route)| self.ports.iter().any(|port| port.name == route.port))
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
        self.seeds = Some(MersenneTwister::new(Seed::Whole(seed.into())));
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
    #[cfg(feature = "testing")]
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

    /// How far through its length a scene is, a share from 0 to 1, while a clip of it plays.
    pub fn scene_progress(&self, index: usize) -> Option<f64> {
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

    pub(crate) fn song_position(&self) -> Option<f64> {
        self.asking(|player, now| player.song_position(now)).flatten()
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

    /// Have a sender running that is open on ports: the one there is where it is open on them all, else one started
    /// afresh on them and on those it was open on, but the devices no longer connected, what played ended.
    fn open_ports(&mut self, ports: Vec<OpenedPort>) -> Result<(), PlaybackError> {
        let is_running = self.sender.as_ref().is_some_and(BackendSender::is_running);
        if is_running && ports.iter().all(|port| self.ports.contains(port)) {
            return Ok(());
        }
        if let Some(mut sender) = self.sender.take() {
            sender.close();
        }
        self.player = None;
        let connected = output_port_names();
        let is_there =
            |port: &OpenedPort| port.kind != PortKind::Midi || connected.contains(&port.name);
        let mut wanted: Vec<OpenedPort> =
            self.ports.iter().filter(|port| is_there(port)).cloned().collect();
        for port in ports {
            if !wanted.contains(&port) {
                wanted.push(port);
            }
        }
        self.sender = Some(BackendSender::start(&wanted)?);
        #[cfg(feature = "testing")]
        self.give_sender_test_clock();
        self.ports = wanted;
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
            _ => draw_seed(self.seeds.get_or_insert_with(MersenneTwister::unseeded)),
        };
        self.seed = Some(seed);
        let mut ports: Vec<OpenedPort> = Vec::new();
        for (_, route) in &routes {
            if !ports.iter().any(|port| port.name == route.port) {
                ports.push(opened_port(&route.port));
            }
        }
        ports.sort_by(|a, b| a.name.cmp(&b.name));
        self.open_ports(ports)?;
        let score = self.render(document, &routes)?;
        if self.is_playing() {
            self.follows_revision(document.revision());
            self.take_edited_song(document, score, routes)?;
            return self.sender.as_ref().map(BackendSender::now).ok_or_else(sender_gone);
        }
        let sender = self.sender.as_mut().ok_or_else(sender_gone)?;
        sender.set_play_seed(sound_seed(seed));
        send_sounds(sender, document, &routes)?;
        let now = sender.now();
        self.song_name = document.current_song_name().to_string();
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

    /// Each track's route for playing a document's song: one that plays now stays on its channel.
    fn routes_now(&self, document: &Document) -> Vec<(TrackId, TrackOutput)> {
        let following = self.following.as_ref().filter(|_| self.is_playing());
        routes_after(document, following.map_or(&[], |following| &following.routes))
    }

    /// Stop what plays where it is another song than the document's current one, since nothing on screen could show or
    /// stop it any more; whether it was.
    fn stop_another_song(&mut self, document: &Document) -> bool {
        let is_another = self.is_playing() && document.current_song_name() != self.song_name;
        if is_another {
            self.stop_all();
        }
        is_another
    }
}

/// Why a launch found no sender.
fn sender_gone() -> PlaybackError {
    PlaybackError::new(errors::ERR_SENDER_DID_NOT_START.to_string())
}

/// A port as the daemon opens it, its kind told by its name.
pub(crate) fn opened_port(name: &str) -> OpenedPort {
    if let Some(group) = name.strip_prefix(BUILT_IN_PORT_PREFIX) {
        let group = group.trim().parse().unwrap_or(0);
        return OpenedPort { name: name.to_string(), kind: PortKind::BuiltIn { group } };
    }
    if name.starts_with(FLUIDSYNTH_PORT_PREFIX) {
        return OpenedPort { name: name.to_string(), kind: PortKind::FluidSynth };
    }
    OpenedPort { name: name.to_string(), kind: PortKind::Midi }
}

/// FluidSynth's port, named after this process.
pub(crate) fn fluidsynth_port() -> String {
    format!("{FLUIDSYNTH_PORT_PREFIX} {}", std::process::id())
}

/// The instrument of any track, by its key.
pub(crate) fn instrument<'a>(document: &'a Document, key: &str) -> Option<&'a Instrument> {
    document.setlist().instrument(key)
}

/// The device an instrument plays through, where it has one.
pub(crate) fn device_of(instrument: &Instrument) -> Option<String> {
    instrument.played_device().filter(|device| !device.is_empty())
}

/// Whether a track plays through an instrument that has a device, plays through FluidSynth or is built in.
pub(crate) fn has_a_device(document: &Document, track: TrackId) -> bool {
    document.song().track_instrument(track).is_some_and(|instrument| {
        device_of(instrument).is_some() || instrument.uses_fluidsynth() || instrument.is_built_in()
    })
}

/// Each instrument whose MIDI port this computer doesn't list now, with its device.
fn missing_devices(document: &Document) -> Vec<(String, String)> {
    let connected = output_port_names();
    let mut missing = Vec::new();
    for (track, instrument) in document.setlist().sounding_instruments() {
        if let Some(device) = device_of(instrument) {
            if !connected.contains(&device) {
                missing.push((document.song().track_name(track), device));
            }
        }
    }
    missing
}

/// Each track's route, for the tracks whose instrument has a device or is built in. A track through FluidSynth takes the channel the General MIDI export gives it and its
/// instrument's sound as the program; each track on a built-in instrument has a channel of the built-in ports and so a
/// synth of its own, whose settings another track may share.
pub fn routes(document: &Document) -> Vec<(TrackId, TrackOutput)> {
    routes_after(document, &[])
}

/// Each track's route, as `routes` gives them, a track among those that play staying on the channel it plays through,
/// one muted since then too, so that none is heard through another's sound until what plays is played anew.
fn routes_after(
    document: &Document,
    playing: &[(TrackId, TrackOutput)],
) -> Vec<(TrackId, TrackOutput)> {
    let number_playing = |track: TrackId, number: fn(&TrackOutput) -> Option<usize>| {
        playing.iter().find(|(each, _)| *each == track).and_then(|(_, route)| number(route))
    };
    let song = document.song();
    let mut midi: Vec<(TrackId, &Instrument)> = Vec::new();
    let mut built_in: Vec<(TrackId, String)> = Vec::new();
    for track in song.track_ids() {
        let Some(owner) = song.instrument_owner(track) else {
            continue;
        };
        let Some(held) = song.track(owner).map(Track::own_instrument) else {
            continue;
        };
        if held.is_built_in() {
            let key = InstrumentOwner { song: document.current_song_name(), track: owner }.key();
            built_in.push((track, key));
        } else if held.uses_fluidsynth() || device_of(held).is_some() {
            midi.push((track, held));
        }
    }
    let is_drum = |track: TrackId| song.track(track).is_some_and(|held| held.is_drum());
    let is_muted = |track: TrackId| song.track(track).is_some_and(|held| held.get(&track::MUTE));
    let melodic: Vec<(TrackId, Option<usize>)> = midi
        .iter()
        .filter(|(track, held)| held.uses_fluidsynth() && !is_drum(*track))
        .map(|(track, _)| (*track, number_playing(*track, melodic_number)))
        .filter(|(track, number)| number.is_some() || !is_muted(*track))
        .collect();
    let melodic = numbered(&melodic);
    let mut routes = Vec::new();
    for (track, held) in midi.iter().copied() {
        let early = held.get(&LATENCY) as f64 / MILLISECONDS_A_SECOND;
        if !held.uses_fluidsynth() {
            routes.push((track, device_route(held, device_of(held).unwrap_or_default(), early)));
        } else if is_drum(track) {
            routes.push((track, fluidsynth_route(held, DRUM_CHANNEL, early)));
        } else if let Some((_, number)) = melodic.iter().find(|(each, _)| *each == track) {
            let channel = MELODIC_CHANNELS[number % MELODIC_CHANNELS.len()];
            routes.push((track, fluidsynth_route(held, channel, early)));
        }
    }
    let numbers: Vec<(TrackId, Option<usize>)> = built_in
        .iter()
        .map(|(track, _)| (*track, number_playing(*track, built_in_number)))
        .collect();
    for ((track, number), (_, name)) in numbered(&numbers).into_iter().zip(built_in) {
        routes.push((track, built_in_route(&name, number)));
    }
    routes
}

/// Each track with its number: the one it has, else the first that no track has, in the tracks' order.
fn numbered(tracks: &[(TrackId, Option<usize>)]) -> Vec<(TrackId, usize)> {
    let is_taken = |number: &usize| tracks.iter().any(|(_, taken)| *taken == Some(*number));
    let mut free = (0..).filter(|number| !is_taken(number));
    let number_of = |(track, number): &(TrackId, Option<usize>)| {
        Some((*track, number.or_else(|| free.next())?))
    };
    tracks.iter().filter_map(number_of).collect()
}

/// Which melodic channel of FluidSynth's, counted from 0, a route plays through; none for another route.
fn melodic_number(route: &TrackOutput) -> Option<usize> {
    MELODIC_CHANNELS
        .iter()
        .position(|channel| i64::from(*channel) == route.channel)
        .filter(|_| route.port == fluidsynth_port())
}

/// Which of the built-in synths, counted from 0, a route plays through; none for another route.
fn built_in_number(route: &TrackOutput) -> Option<usize> {
    let PortKind::BuiltIn { group } = opened_port(&route.port).kind else { return None };
    Some(group * INSTRUMENTS_PER_PORT + usize::try_from(route.channel).ok()?)
}

/// What each FluidSynth channel, counted from 0, plays into: the submixer its track's instrument chose, counted from
/// 1, and that instrument's effect blocks; the first submixer and no effects for a channel no track plays.
pub fn fluid_channels(song: &Song, routes: &[(TrackId, TrackOutput)]) -> FluidChannels {
    let port = fluidsynth_port();
    let mut channels = FluidChannels {
        submixers: vec![FIRST_SUBMIXER; FLUID_CHANNELS],
        effects: vec![Data::List(Vec::new()); FLUID_CHANNELS],
    };
    for (track, route) in routes {
        let Some(instrument) = song.track_instrument(*track) else {
            continue;
        };
        let Some(place) = usize::try_from(route.channel).ok() else {
            continue;
        };
        if route.port != port || place >= FLUID_CHANNELS {
            continue;
        }
        channels.submixers[place] = instrument.get(&MIXER);
        channels.effects[place] = fluid_channel_effects(instrument);
    }
    channels
}

/// The route a track takes through a MIDI device: the instrument's channel, keyswitches sent, early by its latency.
fn device_route(held: &Instrument, device: String, early: f64) -> TrackOutput {
    let channel = held.get(&CHANNEL) - MIN_CHANNEL;
    TrackOutput {
        port: device,
        channel,
        program: None,
        pan: None,
        keyswitches: true,
        sound: None,
        early,
    }
}

/// The route a track takes through FluidSynth: the channel given it, its instrument's sound as the program unless that
/// is the drums' channel, and its pan.
fn fluidsynth_route(held: &Instrument, channel: u8, early: f64) -> TrackOutput {
    let sound = held.own(&GM_SOUND).filter(|_| channel != DRUM_CHANNEL);
    let program = sound.map(|sound| sound - MIN_GM_SOUND);
    TrackOutput {
        port: fluidsynth_port(),
        channel: i64::from(channel),
        program,
        pan: held.pan_control(),
        keyswitches: false,
        sound: None,
        early,
    }
}

/// The route a track on a built-in instrument plays through, the number-th synth the play uses: a channel of a built-in
/// port, carrying the instrument's name so that the backend compiles its sound.
pub(crate) fn built_in_route(name: &str, number: usize) -> TrackOutput {
    TrackOutput {
        port: format!("{BUILT_IN_PORT_PREFIX} {}", number / INSTRUMENTS_PER_PORT),
        channel: (number % INSTRUMENTS_PER_PORT) as i64,
        program: None,
        pan: None,
        keyswitches: false,
        sound: Some(name.to_string()),
        early: 0.0,
    }
}

/// The sound each built-in route's port and channel plays, as the backend compiles it; refused where a sound's spec is.
fn sounds(
    document: &Document,
    routes: &[(TrackId, TrackOutput)],
) -> Result<Vec<RouteSound>, ValueError> {
    let mut found = Vec::new();
    for (_, route) in routes {
        let Some(name) = &route.sound else { continue };
        let Some(held) = instrument(document, name) else {
            continue;
        };
        let key = (route.port.clone(), route.channel);
        if !found.iter().any(|(held_key, _): &RouteSound| *held_key == key) {
            found.push((key, synth_spec(held, SetGiven::of(document.setlist(), held))?));
        }
    }
    Ok(found)
}

/// Give a sender the sounds of a document's built-in routes and its song's mixers as the set holds them, sending only
/// what changed; refused where a sound's spec or the mixers' is.
fn send_sounds(
    sender: &mut BackendSender,
    document: &Document,
    routes: &[(TrackId, TrackOutput)],
) -> Result<(), ValueError> {
    sender.set_sounds(&sounds(document, routes)?);
    let song = document.song();
    sender.set_mixers(&mixers_spec(song, &fluid_channels(song, routes))?);
    Ok(())
}

/// The port and channel pairs the set's instruments use on the devices connected now, each once.
fn channels_in_use(document: &Document) -> Vec<(String, i64)> {
    let connected = output_port_names();
    let mut pairs: Vec<(String, i64)> = Vec::new();
    for (_, instrument) in document.setlist().sounding_instruments() {
        let Some(device) = device_of(instrument) else {
            continue;
        };
        if !connected.contains(&device) {
            continue;
        }
        let channel = instrument.get(&CHANNEL) - MIN_CHANNEL;
        if !pairs.contains(&(device.clone(), channel)) {
            pairs.push((device, channel));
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
    use llamatron_model::addresses::addressed::SettingRows as _;
    use llamatron_model::addresses::TrackRef;
    use llamatron_model::fields::field_edits::FieldEdit;

    use super::*;

    /// A FluidSynth track muted while it plays leaves every track on its channel, itself until what plays is played
    /// anew, and so does one unmuted then.
    #[test]
    fn a_fluidsynth_track_muted_while_it_plays_moves_no_track_to_another_channel() {
        let set = read_set("playing/as_many_melodic_tracks_as_fluidsynth_plays.yml");
        let mut document = Document::new(set, None);
        let first = TrackRef { id: routes(&document)[0].0 };
        let turn_mute = |document: &mut Document| {
            let turned = document
                .change_whole_set(|scope, _| first.edit(scope, track::MUTE.id(), FieldEdit::Flip));
            turned.expect("the track takes it");
        };
        let playing = routes(&document);
        turn_mute(&mut document);
        assert_ne!(routes(&document), playing, "a play from silence passes over the muted track");
        assert_eq!(routes_after(&document, &playing), playing);
        let without_first = routes(&document);
        turn_mute(&mut document);
        let after = routes_after(&document, &without_first);
        assert!(without_first.iter().all(|route| after.contains(route)), "{after:?}");
    }

    /// A track that uses another track's settings plays a synth of its own with them, so that neither track's notes cut
    /// the other's, as in the WAV export.
    #[test]
    fn tracks_that_share_settings_play_synths_of_their_own() {
        let set = read_set("playing/a_synth_used_by_two_tracks.yml");
        let document = Document::new(set, None);
        let routes = routes(&document);
        let sounds = sounds(&document, &routes).expect("the set's sounds are valid");
        let [(owners_place, owners_sound), (users_place, users_sound), (_, _)] = &sounds[..] else {
            panic!("expected three synths, got {}", sounds.len());
        };
        assert_ne!(owners_place, users_place);
        assert_eq!(owners_sound, users_sound);
    }

    /// An edit can be heard through a route only when the sender is open on its port: a preview opened on a built-in
    /// synth's port is open for that instrument's route, and not for the same instrument once its Engine is FluidSynth,
    /// which the preview then launches again on.
    #[test]
    fn a_transport_is_open_only_for_routes_through_its_ports() {
        let track = TrackId::first_free(std::iter::empty());
        let first_synth = 0;
        let built_in = built_in_route(LEAD, first_synth);
        let fluid = TrackOutput {
            port: fluidsynth_port(),
            channel: built_in.channel,
            program: None,
            pan: None,
            keyswitches: false,
            sound: None,
            early: 0.0,
        };
        let transport =
            Transport { ports: vec![opened_port(&built_in.port)], ..Transport::default() };
        assert!(transport.is_open_for(&[(track, built_in)]));
        assert!(!transport.is_open_for(&[(track, fluid)]));
    }
}
