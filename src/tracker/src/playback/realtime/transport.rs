// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The transport: the tracker's side of real-time playback, between the pages
//! and the player. It says why nothing can play before anything is rendered, works out each track's route from its
//! instrument, starts the sender on the ports the routes need, launches through the player, ticks it from the app's loop,
//! and answers the lights' questions.

use llamatron_backend::constants::wire::INSTRUMENTS_PER_PORT;
use llamatron_backend::fluid::FLUID_CHANNELS;
use llamatron_backend::protocol::live::{OpenedPort, PortKind};
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_engine::order::walk_order;
use llamatron_engine::realizer::tempo::tempo_in;
use llamatron_engine::registers::DrawPlaces;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_math::rational::Rational;
use llamatron_midi::{DRUM_CHANNEL, MELODIC_CHANNELS, MIN_CHANNEL};
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::instrument::{
    Instrument, CHANNEL, GM_SOUND, LATENCY, MIXER, SOUND_ENGINE,
};
use llamatron_model::objects::pattern::DIRECTION;
use llamatron_model::objects::song::{self, Song};
use llamatron_model::objects::track::{self, Track};
use llamatron_model::objects::{clip, scene};
use llamatron_model::schema::tables::limits::MIN_GM_SOUND;
use llamatron_strings::{errors, messages};
use llamatron_synthesis::dsp::{
    MILLISECONDS_A_SECOND, PERCENT, QUARTERS_A_WHOLE_NOTE, SECONDS_A_MINUTE,
};
use llamatron_synthesis::mixers::FIRST_SUBMIXER;

use crate::constants::ports::{BUILT_IN_PORT_PREFIX, FLUIDSYNTH_PORT_PREFIX};
use crate::document::Document;
use crate::playback::exporting::loop_error_lines;
use crate::playback::realtime::backend::{output_port_names, BackendSender, RouteSound};
use crate::playback::realtime::clip_notes::HeardClipNote;
use crate::playback::realtime::player::{ClipLaunch, PlayableSongUpdate, Player, Sender};
use crate::playback::realtime::score::PlayableSong;
use crate::playback::realtime::timeline::{ClipTag, TimelineEvent, TrackOutput, PROGRAM_CHANGE};
use crate::playback::sound_spec::{fluid_channel_effects, mixers_spec, synth_spec, FluidChannels};
use crate::playback::wav::fluidsynth_installed;
use crate::prelude::*;
use crate::visualizers::FrameInput;

/// How far ahead of now a launch from silence starts, so that its first window reaches the sender before it is due.
const LAUNCH_LEAD_SECONDS: f64 = 0.003;
/// The range a play's seed is drawn from.
const SEED_RANGE: i128 = 1 << 31;

/// Why nothing can play: a dialog's title and lines.
pub(crate) struct PlayRefusal {
    pub(crate) title: String,
    pub(crate) lines: Vec<String>,
}

/// The step that sounds a time into a clip's play, by its direction's order, or None for a direction that chooses its
/// steps as it goes.
pub(crate) fn step_sounding(
    elapsed: f64,
    step_seconds: f64,
    steps: usize,
    direction: &str,
) -> Option<usize> {
    let order = walk_order(steps, direction)?;
    if order.is_empty() || step_seconds <= 0.0 {
        return None;
    }
    order.get((elapsed / step_seconds) as usize % order.len()).copied()
}

/// The tracker's side of real-time playback: the sender while open, the player while something has played, and the
/// seed the song's random parts are drawn from while it plays.
#[derive(Default)]
pub(crate) struct Transport {
    sender: Option<BackendSender>,
    ports: Vec<OpenedPort>,
    player: Option<Player>,
    song_name: String,
    previewing: bool,
    seed: Option<i64>,
    /// What plays was made from, for hearing an edit made while it plays.
    following: Option<ScoreInputs>,
}

/// What a play's score was made from, which an edit made while it plays is measured against: the set's revision, the
/// routes, each scene's name by its place and the tracks' names, and the revision last seen changing, with when.
struct ScoreInputs {
    revision: u64,
    routes: Vec<(String, TrackOutput)>,
    scenes: Vec<Option<String>>,
    tracks: Vec<String>,
    seen: u64,
    changed_at: std::time::Instant,
}

/// How long the set must stay unchanged after an edit before the song is rendered again, so that typing a number of
/// several digits renders once.
const LIVE_SETTLE: std::time::Duration = std::time::Duration::from_millis(150);
/// The scene a program change sent for an edit is tagged with, which no clip's play has.
const EDIT_SCENE: usize = usize::MAX;

impl Transport {
    /// Why nothing can play now, or None: the Real Time switch, the instruments, their devices, FluidSynth, the built-in
    /// sound and the scenes that never end.
    pub(crate) fn refusal(&self, app: &App) -> Option<PlayRefusal> {
        let document = &app.document;
        let cannot = |line: String| {
            Some(PlayRefusal { title: errors::ERR_CANT_PLAY_TITLE.to_string(), lines: vec![line] })
        };
        if !document.song().plays_in_real_time() {
            return Some(PlayRefusal {
                title: errors::ERR_NO_INSTRUMENTS_TITLE.to_string(),
                lines: vec![errors::ERR_ADD_INSTRUMENT_FIRST.to_string()],
            });
        }
        let tracks = document.song().track_names();
        if !tracks.iter().any(|name| has_a_device(document, name)) {
            return cannot(errors::ERR_NO_TRACK_HAS_A_DEVICE.to_string());
        }
        let missing = missing_devices(document);
        if !missing.is_empty() {
            return Some(PlayRefusal {
                title: errors::ERR_CANT_PLAY_TITLE.to_string(),
                lines: missing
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
            });
        }
        if routes(document).iter().any(|(_, route)| route.port.starts_with(FLUIDSYNTH_PORT_PREFIX))
            && !fluidsynth_installed()
        {
            return cannot(errors::ERR_FLUIDSYNTH_NOT_INSTALLED.to_string());
        }
        let lines = loop_error_lines(app);
        if !lines.is_empty() {
            return Some(PlayRefusal { title: errors::ERR_LOOP_SCENES_TITLE.to_string(), lines });
        }
        None
    }

    /// Play the current song from a scene, every clip of it; whether it waits for the next bar of what plays.
    pub(crate) fn play_scene(&mut self, document: &Document, index: usize) -> Result<bool, String> {
        self.previewing = false;
        let now = self.ready_on(document, routes(document))?;
        let (Some(sender), Some(player)) = (self.sender.as_mut(), self.player.as_mut()) else {
            return Err(sender_gone());
        };
        let at = player.play_scene(sender, now, index);
        Ok(at > now + LAUNCH_LEAD_SECONDS)
    }

    /// Play the song from its first scene, and again each time it ends, as a loop that Space ends by playing as usual;
    /// whether it waits for the next bar.
    pub(crate) fn loop_song(&mut self, document: &Document) -> Result<bool, String> {
        if self.is_playing() {
            self.stop_all();
        }
        self.previewing = true;
        let now = self.ready_on(document, routes(document))?;
        let (Some(sender), Some(player)) = (self.sender.as_mut(), self.player.as_mut()) else {
            return Err(sender_gone());
        };
        let at = player.loop_song(sender, now);
        Ok(at > now + LAUNCH_LEAD_SECONDS)
    }

    /// Play clips of a scene on their own, through their tracks' instruments, once as their scene would or again and again
    /// (forever), as a listening page's preview; whether they wait for the next bar.
    pub(crate) fn play_clips(
        &mut self,
        document: &Document,
        launch: ClipLaunch,
    ) -> Result<bool, String> {
        let forever = launch.forever;
        if forever && self.is_playing() && !self.previewing {
            self.stop_all();
        }
        self.previewing = forever;
        let now = self.ready_on(document, routes(document))?;
        let (Some(sender), Some(player)) = (self.sender.as_mut(), self.player.as_mut()) else {
            return Err(sender_gone());
        };
        let at = player.play_clips(sender, now, launch);
        Ok(at > now + LAUNCH_LEAD_SECONDS)
    }

    /// Play clips of a scene of a document through the routes given rather than the tracks' instruments, again and again
    /// with forever, as the pattern preview plays its copy of the set; whether they wait for the next bar.
    pub(crate) fn play_routed(
        &mut self,
        document: &Document,
        launch: ClipLaunch,
        routes: Vec<(String, TrackOutput)>,
    ) -> Result<bool, String> {
        self.previewing = launch.forever;
        let now = self.ready_on(document, routes)?;
        let (Some(sender), Some(player)) = (self.sender.as_mut(), self.player.as_mut()) else {
            return Err(sender_gone());
        };
        let at = player.play_clips(sender, now, launch);
        Ok(at > now + LAUNCH_LEAD_SECONDS)
    }

    /// Cut what a track plays now.
    pub(crate) fn stop_clip(&mut self, track: &str) {
        let Some(sender) = self.sender.as_mut() else {
            return;
        };
        let now = sender.now();
        if let Some(player) = self.player.as_mut() {
            player.stop_clip(sender, now, track);
        }
    }

    /// Stop everything playing, silencing what sounded.
    pub(crate) fn stop_all(&mut self) {
        let Some(sender) = self.sender.as_mut() else {
            return;
        };
        if let Some(player) = self.player.as_mut() {
            player.stop_all(sender);
        }
        self.previewing = false;
    }

    /// The emergency stop: note offs, all notes off and all sound off on every channel the instruments use; what the status
    /// line says.
    pub(crate) fn silence_everything(&mut self, document: &Document) -> String {
        let channels = channels_in_use(document);
        if channels.is_empty() {
            return messages::MSG_NOTHING_TO_SILENCE.to_string();
        }
        self.stop_all();
        let mut devices: Vec<&String> = channels.iter().map(|(port, _)| port).collect();
        devices.sort();
        devices.dedup();
        let said = named(
            messages::MSG_SILENCED,
            &[(fill::CHANNELS, channels.len().into()), (fill::DEVICES, devices.len().into())],
        );
        if let Some(sender) = self.sender.as_mut() {
            sender.silence(&channels);
        }
        said
    }

    /// Whether the sender ended by itself while something played, which only a bug does: the player and the sender are
    /// let go, so that playing again starts them afresh. True once, for the dialog that says so.
    pub(crate) fn take_ended(&mut self) -> bool {
        let ended = self.player.is_some()
            && self.sender.as_ref().is_some_and(|sender| !sender.is_running());
        if ended {
            self.sender = None;
            self.player = None;
            self.following = None;
        }
        ended
    }

    /// Hear an edit to the document made while its song plays, once the edit has settled, and plan ahead; what the status
    /// line says of an edit that cannot be heard, if anything. Another song made current stops what plays, since nothing on
    /// screen could show or stop it any more.
    pub(crate) fn tick(&mut self, document: &Document) -> Option<String> {
        let mut said = None;
        if self.is_playing() && self.following.is_some() {
            if document.current_song_name() != self.song_name {
                self.stop_all();
                return None;
            }
            let revision = document.revision();
            if self.is_edit_stable(revision) {
                said = self.follow(document, revision, routes(document));
            }
        }
        self.plan_ahead();
        said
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
        new_routes: Vec<(String, TrackOutput)>,
    ) -> Option<String> {
        let is_open = self.is_open_for(&new_routes);
        let following = self.following.as_mut()?;
        following.revision = revision;
        following.seen = revision;
        if !is_open {
            return Some(messages::MSG_LIVE_EDIT_NEEDS_A_DEVICE.to_string());
        }
        let song = document.song();
        let score = match PlayableSong::new(document.setlist(), song, &new_routes, self.seed) {
            Ok(score) => score,
            Err(problem) => {
                let problem = format!("{problem:?}");
                return Some(named(
                    messages::MSG_LIVE_EDIT_NOT_HEARD,
                    &[(fill::PROBLEM, problem.as_str().into())],
                ));
            }
        };
        let (Some(sender), Some(player)) = (self.sender.as_mut(), self.player.as_mut()) else {
            return None;
        };
        match sounds(document, &new_routes) {
            Ok(sounds) => sender.set_sounds(&sounds),
            Err(refusal) => return Some(refusal.into_message()),
        }
        let fluid = fluid_channels(document.song(), &new_routes);
        match mixers_spec(document.song(), &fluid) {
            Ok(mixers) => sender.set_mixers(&mixers),
            Err(refusal) => return Some(refusal.into_message()),
        }
        let now = sender.now();
        let changes = program_changes(&following.routes, &new_routes, now + LAUNCH_LEAD_SECONDS);
        if !changes.is_empty() {
            Sender::add(sender, changes);
        }
        let new_scenes = scene_names(song);
        let new_tracks = track_names(song);
        let (old_scenes, old_tracks) = (&following.scenes, &following.tracks);
        let scene_map = |old: usize| scene_after_edit(old, old_scenes, &new_scenes);
        let track_map = |old: &str| track_after_edit(old, old_tracks, &new_tracks);
        let update = PlayableSongUpdate {
            score,
            responsiveness: song.get(&song::LIVE_RESPONSIVENESS).word(),
            scene_map: &scene_map,
            track_map: &track_map,
        };
        player.update_score(sender, now, update);
        following.routes = new_routes;
        following.scenes = new_scenes;
        following.tracks = new_tracks;
        None
    }

    /// Plan ahead: turn the moments due within the lookahead into queued events.
    pub(crate) fn plan_ahead(&mut self) {
        let (Some(sender), Some(player)) = (self.sender.as_mut(), self.player.as_mut()) else {
            return;
        };
        let now = sender.now();
        player.tick(sender, now);
    }

    /// Stop everything and end the sender, as the tracker quits.
    pub(crate) fn close(&mut self) {
        self.stop_all();
        if let Some(mut sender) = self.sender.take() {
            sender.close();
        }
        self.player = None;
    }

    /// The song playing's name, or none.
    pub(crate) fn song_name(&self) -> &str {
        &self.song_name
    }

    /// Whether the sender is open on every port the routes play through, so that an edit through them can be heard
    /// without launching again.
    pub(crate) fn is_open_for(&self, routes: &[(String, TrackOutput)]) -> bool {
        routes.iter().all(|(_, route)| self.ports.iter().any(|port| port.name == route.port))
    }

    /// Whether a listening page's preview plays.
    pub(crate) fn is_previewing(&self) -> bool {
        self.previewing && self.is_playing()
    }

    pub(crate) fn is_playing(&self) -> bool {
        self.asking(|player, now| player.is_playing(now)) == Some(true)
    }

    pub(crate) fn playing_scenes(&self) -> Vec<usize> {
        self.asking(|player, now| player.playing_scenes(now)).unwrap_or_default()
    }

    pub(crate) fn is_clip_playing(&self, index: usize, track: &str) -> bool {
        self.asking(|player, now| player.is_clip_playing(now, index, track)) == Some(true)
    }

    pub(crate) fn is_track_sounding(&self, track: &str) -> bool {
        self.asking(|player, now| player.is_track_sounding(now, track)) == Some(true)
    }

    /// Where every draw stands in what plays now, for the Draws page's lights, or None while nothing plays.
    pub(crate) fn draw_places(&self) -> Option<DrawPlaces> {
        self.asking(|player, now| player.draw_places(now)).flatten()
    }

    pub(crate) fn scene_elapsed(&self, index: usize) -> Option<f64> {
        self.asking(|player, now| player.scene_elapsed(now, index)).flatten()
    }

    pub(crate) fn clip_elapsed(&self, index: usize, track: &str) -> Option<f64> {
        self.asking(|player, now| player.clip_elapsed(now, index, track)).flatten()
    }

    /// The step of a pattern that sounds now, for the pattern editor's read head: the step of the first playing clip that
    /// plays the pattern, in the clip's direction, or None when no playing clip plays it or its direction chooses its
    /// steps as it goes. What a generator or a morph does to the clip is not followed.
    pub(crate) fn playing_step(&self, document: &Document, pattern: &str) -> Option<usize> {
        if !self.is_playing() {
            return None;
        }
        let setlist = document.setlist();
        let song = setlist.song(self.song_name())?;
        let held = setlist.pattern(pattern)?;
        let whole_notes_a_step = setlist.pattern_step_size(held).to_float();
        for index in self.playing_scenes() {
            let Some(scene) = song.scenes().get(index) else {
                continue;
            };
            for track in song.track_names() {
                let Some(clip) = scene.clip_slot(track) else {
                    continue;
                };
                if clip.first_pattern_name() != pattern || !self.is_clip_playing(index, track) {
                    continue;
                }
                let Some(elapsed) = self.clip_elapsed(index, track) else {
                    continue;
                };
                let tempo = tempo_in(scene, song).to_float();
                let step_seconds =
                    whole_notes_a_step * QUARTERS_A_WHOLE_NOTE * SECONDS_A_MINUTE / tempo;
                let direction = clip
                    .own(&clip::DIRECTION)
                    .unwrap_or_else(|| held.get(&DIRECTION))
                    .word()
                    .to_string();
                return step_sounding(
                    elapsed,
                    step_seconds,
                    held.step_count() as usize,
                    &direction,
                );
            }
        }
        None
    }

    pub(crate) fn repeats_left(&self, index: usize, track: &str) -> Option<i64> {
        self.asking(|player, now| player.repeats_left(now, index, track)).flatten()
    }

    pub(crate) fn song_position(&self) -> Option<f64> {
        self.asking(|player, now| player.song_position(now)).flatten()
    }

    /// Where the song is and how long it is while it plays, such as ▶ 0:22 / 3:00, or None while it doesn't.
    pub(crate) fn playing_clock(&self) -> Option<String> {
        let position = self.song_position()?;
        let at = crate::page_core::page::clock(Some(position));
        let total = crate::page_core::page::clock(self.song_seconds());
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

    /// The clock's time now and what the visualizer hears since an earlier time: each note that started since then or
    /// still sounds, by its track's place in the song, and the beat, at the playing scene's tempo; silence, and no time,
    /// while nothing plays.
    pub(crate) fn heard(
        &self,
        document: &Document,
        since: Option<f64>,
    ) -> (Option<f64>, FrameInput) {
        use crate::visualizers::{FrameInput, FrameNote, REFERENCE_SECONDS_PER_BEAT};
        let (Some(sender), Some(player)) = (self.sender.as_ref(), self.player.as_ref()) else {
            return (None, FrameInput::silence());
        };
        let now = sender.now();
        if !player.is_playing(now) {
            return (Some(now), FrameInput::silence());
        }
        let song = document.song();
        let names: Vec<String> = song.track_names().into_iter().map(str::to_string).collect();
        let mut notes = Vec::new();
        for (track, started, held) in player.heard(now, since.unwrap_or(now)) {
            let Some(place) = names.iter().position(|name| *name == track) else {
                continue;
            };
            let drum = song.track(&track).is_some_and(|found| found.is_drum());
            let heard = |note: &HeardClipNote, started: bool| FrameNote {
                track: place,
                pitch: note.number,
                velocity: note.velocity,
                started,
                drum,
            };
            let (started_now, held_on) = (true, false);
            notes.extend(started.iter().map(|note| heard(note, started_now)));
            notes.extend(held.iter().map(|note| heard(note, held_on)));
        }
        let seconds_per_minute = 60.0;
        let seconds_per_beat = player
            .playing_scenes(now)
            .first()
            .and_then(|scene| song.scenes().get(*scene))
            .map(|scene| seconds_per_minute / tempo_in(scene, song).to_float())
            .filter(|seconds| seconds.is_finite() && *seconds > 0.0)
            .unwrap_or(REFERENCE_SECONDS_PER_BEAT);
        let beats = player.song_position(now).unwrap_or(0.0) / seconds_per_beat;
        (Some(now), FrameInput { notes, seconds_per_beat, beats, names })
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

    /// A score of a document's current song through the routes given, with the sender open on their ports and the player
    /// holding it; the sender's clock now.
    fn ready_on(
        &mut self,
        document: &Document,
        routes: Vec<(String, TrackOutput)>,
    ) -> Result<f64, String> {
        let playing = self.is_playing();
        if !playing || self.seed.is_none() {
            self.seed = Some(MersenneTwister::unseeded().randrange(0, SEED_RANGE, 1) as i64);
        }
        let mut ports: Vec<OpenedPort> = Vec::new();
        for (_, route) in &routes {
            if !ports.iter().any(|port| port.name == route.port) {
                ports.push(opened_port(&route.port));
            }
        }
        ports.sort_by(|a, b| a.name.cmp(&b.name));
        if self.sender.as_ref().is_none_or(|sender| !sender.is_running())
            || ports.iter().any(|port| !self.ports.contains(port))
        {
            if let Some(mut sender) = self.sender.take() {
                sender.close();
            }
            self.player = None;
            let mut wanted = self.ports.clone();
            for port in ports {
                if !wanted.contains(&port) {
                    wanted.push(port);
                }
            }
            self.sender = Some(BackendSender::start(&wanted)?);
            self.ports = wanted;
        }
        let setlist = document.setlist();
        let song = document.song();
        let score = PlayableSong::new(setlist, song, &routes, self.seed)
            .map_err(|problem| format!("{problem:?}"))?;
        let sender = self.sender.as_mut().ok_or_else(sender_gone)?;
        sender.set_sounds(&sounds(document, &routes).map_err(Refusal::into_message)?);
        let mixers = mixers_spec(song, &fluid_channels(song, &routes));
        sender.set_mixers(&mixers.map_err(Refusal::into_message)?);
        let now = sender.now();
        self.song_name = document.current_song_name().to_string();
        self.following = Some(ScoreInputs {
            revision: document.revision(),
            routes,
            scenes: scene_names(song),
            tracks: track_names(song),
            seen: document.revision(),
            changed_at: std::time::Instant::now(),
        });
        match self.player.as_mut() {
            Some(player) if playing => player.set_score(score),
            _ => self.player = Some(Player::new(score, LAUNCH_LEAD_SECONDS)),
        }
        Ok(now)
    }
}

/// Why a launch found no sender.
fn sender_gone() -> String {
    errors::ERR_SENDER_DID_NOT_START.to_string()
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

/// The instrument of a track of the current song by the track's name, or any track's by its key.
pub(crate) fn instrument<'a>(document: &'a Document, name: &str) -> Option<&'a Instrument> {
    let held = document.song().track(name).map(Track::own_instrument);
    held.or_else(|| document.setlist().instrument(name))
}

/// The device an instrument plays through, where it has one.
pub(crate) fn device_of(instrument: &Instrument) -> Option<String> {
    instrument.played_device().filter(|device| !device.is_empty())
}

pub(crate) fn is_built_in(instrument: &Instrument) -> bool {
    instrument.get(&SOUND_ENGINE) == SoundEngine::Synth
}

/// Whether a track plays through an instrument that has a device, plays through FluidSynth or is built in.
pub(crate) fn has_a_device(document: &Document, track: &str) -> bool {
    document.song().track_instrument(track).is_some_and(|instrument| {
        device_of(instrument).is_some() || instrument.uses_fluidsynth() || is_built_in(instrument)
    })
}

/// Each instrument whose MIDI port this computer doesn't list now, with its device.
fn missing_devices(document: &Document) -> Vec<(String, String)> {
    let connected = output_port_names();
    let mut missing = Vec::new();
    for (name, instrument) in document.setlist().sounding_instruments() {
        if let Some(device) = device_of(instrument) {
            if !connected.contains(&device) {
                missing.push((name.to_string(), device));
            }
        }
    }
    missing
}

/// Each track's route, for the tracks whose instrument has a device or is built in. A track through FluidSynth takes the channel the General MIDI export gives it and its
/// instrument's sound as the program; each track on a built-in instrument has a channel of the built-in ports and so a
/// synth of its own, whose settings another track may share.
pub fn routes(document: &Document) -> Vec<(String, TrackOutput)> {
    let song = document.song();
    let mut midi: Vec<(String, &Instrument)> = Vec::new();
    let mut built_in: Vec<(String, String)> = Vec::new();
    for track in song.track_names() {
        let Some(owner) = song.instrument_owner(track) else {
            continue;
        };
        let Some(held) = song.track(&owner).map(Track::own_instrument) else {
            continue;
        };
        if is_built_in(held) {
            built_in.push((track.to_string(), owner));
        } else if held.uses_fluidsynth() || device_of(held).is_some() {
            midi.push((track.to_string(), held));
        }
    }
    let is_drum = |track: &str| song.track(track).is_some_and(|held| held.is_drum());
    let is_muted = |name: &str| song.track(name).is_some_and(|held| held.get(&track::MUTE));
    let mut melodic = 0;
    let mut channels: Vec<(String, i64)> = Vec::new();
    for (track, held) in &midi {
        if held.uses_fluidsynth() && (is_drum(track) || !is_muted(track)) {
            let channel = if is_drum(track) {
                i64::from(DRUM_CHANNEL)
            } else {
                melodic += 1;
                i64::from(MELODIC_CHANNELS[(melodic - 1) % MELODIC_CHANNELS.len()])
            };
            channels.push((track.clone(), channel));
        }
    }
    let mut routes = Vec::new();
    for (track, held) in &midi {
        let early = held.get(&LATENCY) as f64 / MILLISECONDS_A_SECOND;
        if !held.uses_fluidsynth() {
            routes.push((
                track.clone(),
                device_route(held, device_of(held).unwrap_or_default(), early),
            ));
        } else if let Some((_, channel)) = channels.iter().find(|(name, _)| name == track) {
            let route = fluidsynth_route(held, *channel, is_drum(track), early);
            routes.push((track.clone(), route));
        }
    }
    for (number, (track, name)) in built_in.into_iter().enumerate() {
        routes.push((track, built_in_route(&name, number)));
    }
    routes
}

/// What each FluidSynth channel, counted from 0, plays into: the submixer its track's instrument chose, counted from
/// 1, and that instrument's effect blocks; the first submixer and no effects for a channel no track plays.
pub fn fluid_channels(song: &Song, routes: &[(String, TrackOutput)]) -> FluidChannels {
    let port = fluidsynth_port();
    let mut channels = FluidChannels {
        submixers: vec![FIRST_SUBMIXER; FLUID_CHANNELS],
        effects: vec![Data::List(Vec::new()); FLUID_CHANNELS],
    };
    for (track, route) in routes {
        let Some(instrument) = song.track_instrument(track) else {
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

/// The route a track takes through FluidSynth: the channel given it, its instrument's sound as the program unless it is
/// a drum track, and its pan.
fn fluidsynth_route(held: &Instrument, channel: i64, drum: bool, early: f64) -> TrackOutput {
    let sound = held.own(&GM_SOUND);
    let program = if drum { None } else { sound.map(|sound| sound - MIN_GM_SOUND) };
    TrackOutput {
        port: fluidsynth_port(),
        channel,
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
    routes: &[(String, TrackOutput)],
) -> Result<Vec<RouteSound>, Refusal> {
    let drums_from = crate::document::settings::drums_from(document.setlist());
    let mut found = Vec::new();
    for (_, route) in routes {
        let Some(name) = &route.sound else { continue };
        let Some(held) = instrument(document, name) else {
            continue;
        };
        let key = (route.port.clone(), route.channel);
        if !found.iter().any(|(held_key, _): &RouteSound| *held_key == key) {
            found.push((key, synth_spec(held, drums_from)?));
        }
    }
    Ok(found)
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

/// Each scene's name by its place, None for a scene with none.
fn scene_names(song: &Song) -> Vec<Option<String>> {
    song.scenes().iter().map(|scene| scene.own(&scene::NAME)).collect()
}

/// The song's tracks' names, in order.
fn track_names(song: &Song) -> Vec<String> {
    song.track_names().into_iter().map(str::to_string).collect()
}

/// Where a scene that played at a place is after an edit: the same place while the song has as many scenes, else the
/// place of the scene of its name, or None where it has gone.
fn scene_after_edit(
    old: usize,
    old_scenes: &[Option<String>],
    new_scenes: &[Option<String>],
) -> Option<usize> {
    if new_scenes.len() == old_scenes.len() {
        return Some(old);
    }
    let name = old_scenes.get(old)?.as_ref()?;
    new_scenes.iter().position(|found| found.as_ref() == Some(name))
}

/// What a track that played is named after an edit: its own name while a track has it, else the name of the track in its
/// place where the song has as many tracks, as a rename leaves it, or None where it has gone.
fn track_after_edit(old: &str, old_tracks: &[String], new_tracks: &[String]) -> Option<String> {
    if new_tracks.iter().any(|name| name == old) {
        return Some(old.to_string());
    }
    if new_tracks.len() != old_tracks.len() {
        return None;
    }
    let place = old_tracks.iter().position(|name| name == old)?;
    Some(new_tracks[place].clone())
}

/// A program change at a moment for every track whose route an edit changed and whose instrument chooses a sound, since a
/// clip's own program change comes only at its start.
fn program_changes(
    old: &[(String, TrackOutput)],
    new: &[(String, TrackOutput)],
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
            tag: ClipTag { scene: EDIT_SCENE, track: track.clone(), play: 0 },
            switch: false,
        });
    }
    changes
}

#[cfg(test)]
mod tests {
    use llamatron_model::file::constants::file_format;

    use super::*;
    use crate::testing::sets::read_set;
    use crate::testing::test_names::LEAD;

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
        let track = LEAD.to_string();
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
        assert!(transport.is_open_for(&[(track.clone(), built_in)]));
        assert!(!transport.is_open_for(&[(track, fluid)]));
    }

    /// The sounding step follows the clip's time through its direction's order, and a direction chosen as it goes has none.
    #[test]
    fn the_sounding_step_follows_the_direction() {
        let step_seconds = 0.125;
        let steps = 4;
        let halves = 2.0;
        let a_step_in = |place: f64| place * step_seconds + step_seconds / halves;
        let (third, sixth, first_backward) = (2, 5, 3);
        assert_eq!(
            step_sounding(
                a_step_in(third as f64),
                step_seconds,
                steps,
                file_format::StepDirectionWords::FORWARD
            ),
            Some(third)
        );
        assert_eq!(
            step_sounding(
                a_step_in(sixth as f64),
                step_seconds,
                steps,
                file_format::StepDirectionWords::FORWARD
            ),
            Some(1)
        );
        let backward = file_format::StepDirectionWords::REVERSE_B;
        assert_eq!(
            step_sounding(a_step_in(0.0), step_seconds, steps, backward),
            Some(first_backward)
        );
        assert_eq!(
            step_sounding(
                a_step_in(0.0),
                step_seconds,
                steps,
                file_format::StepDirectionWords::RANDOM
            ),
            None
        );
    }
}
