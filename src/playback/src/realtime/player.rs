// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The player: launches a score's scenes and clips, and hands each clip's
//! events to a sender as its moment comes.
//!
//! A scene launched by hand plays every clip of it. A scene is done when every clip launched in it that doesn't loop has
//! finished its repeats; then each clip whose follow action is With Scene, looping or not, sends a start to the clip
//! directly below, an empty slot counting as With Scene. A clip whose follow action is Next sends its start as its own
//! repeats end; Off sends nothing. A start reaching a scene that launches together launches the whole scene, stopping
//! what the scene above still plays; otherwise the one clip starts alone, cutting only its track. A clip launched by hand
//! plays on its own; a clip stopped or cut never finished, so it sends no start. A looping clip never finishes, so it
//! doesn't hold its scene, and a scene whose every clip loops waits for the human. A launch by hand while anything plays
//! is at the next bar, counted from the start of the earliest clip playing; with nothing playing it is at once.
//!
//! Everything is decided ahead: the moments to come are kept in order, and each tick turns those due within
//! LOOKAHEAD_SECONDS into plays, handing the sender every play's events due within the window ahead. The player reads
//! nothing but the score and a clock giving the sender's seconds, so it is driven on a stepped clock in the comparison.

use std::sync::Arc;

use llamatron_engine::pattern_plays::PlayingPlace;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::LiveResponsivenessWords;
use llamatron_model::objects::choices::follow_action::FollowAction;
use llamatron_model::objects::ids::TrackId;
use llamatron_synthesis::synth::note_details::NoteDetails;

use crate::engine_setup::start_controls;
use crate::offline::TAIL_SECONDS;
use crate::realtime::clip_notes::{self, NoteId};
use crate::realtime::scene_round::{Replay, SceneRound};
use crate::realtime::score::{PlayableSong, SceneProgress};
use crate::realtime::timeline::{
    built_in_places, gain_controls, ClipTag, ControlValue, TimelineEvent, NOTE_OFF, PLAY_STOPPED,
    RINGING_STOPPED,
};

/// How far ahead moments are turned into queued events, and how far ahead each play's events are handed to the sender.
pub(crate) const LOOKAHEAD_SECONDS: f64 = 0.5;
/// How far ahead of now each tick hands moments to the sender: the lookahead itself.
const WINDOW_SECONDS: f64 = LOOKAHEAD_SECONDS;
/// How soon after now an edit made while playing is heard at its quickest.
const LIVE_LATENCY_SECONDS: f64 = 0.05;
/// How far apart two moments may be and still count as one.
const SAME_MOMENT_SECONDS: f64 = 1e-6;
const FIRST_SCENE: usize = 0;
/// What a forget forgets from: every event of a tag, however early.
pub(crate) const BEFORE_EVERYTHING: f64 = f64::NEG_INFINITY;

/// What the player hands its events to: the backend's sender, or a recording one in the comparison.
pub trait Sender {
    /// Queue events, each at its seconds on the sender's clock.
    fn add(&mut self, events: Vec<TimelineEvent>);
    /// Forget a tag's events from a moment on.
    fn forget(&mut self, tag: &ClipTag, after: f64);
    /// Stop a tag at once: its sounding notes ended and its events forgotten.
    fn stop_tag(&mut self, tag: &ClipTag);
    /// Stop everything but the notes of a MIDI keyboard's keys that are down, silencing every channel used where none of
    /// them sounds (4055 A).
    fn stop_all(&mut self);
}

/// The kinds of moment, in the order they run at one time: a clip's and a scene's done checks and the launches their
/// follow actions send, then the launches by hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum MomentKind {
    ClipDone,
    SceneDone,
    LaunchScene,
    LaunchClips,
    SceneByHand,
    ClipByHand,
}

impl MomentKind {
    /// Whether a person launched it.
    fn is_by_hand(self) -> bool {
        matches!(self, MomentKind::SceneByHand | MomentKind::ClipByHand)
    }
}

/// Something to do at a time, in order by time, then kind, then the order it was planned in.
#[derive(Clone, Debug)]
struct Moment {
    time: f64,
    kind: MomentKind,
    count: u64,
    scene: usize,
    tracks: Vec<TrackId>,
    forever: bool,
}

impl Moment {
    /// A moment of a kind for a scene at a time, for no tracks of its own, not looping forever and not yet numbered.
    fn of(time: f64, kind: MomentKind, scene: usize) -> Moment {
        Moment { time, kind, count: 0, scene, tracks: Vec::new(), forever: false }
    }

    /// The moment for these tracks' clips alone.
    fn on_tracks(mut self, tracks: Vec<TrackId>) -> Moment {
        self.tracks = tracks;
        self
    }

    /// Whether it comes before another.
    fn before(&self, other: &Moment) -> bool {
        (self.time, self.kind, self.count)
            .partial_cmp(&(other.time, other.kind, other.count))
            .is_some_and(|order| order.is_lt())
    }
}

/// Clips of one scene launched by hand on their own, cutting whatever their tracks play; with forever they loop, as a
/// listening page wants.
pub struct ClipLaunch {
    pub scene: usize,
    pub tracks: Vec<TrackId>,
    pub forever: bool,
}

/// What a light stands for: a scene's clip on a track, or the whole scene where there is no track.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayPlace {
    pub scene: usize,
    pub track: Option<TrackId>,
}

impl PlayPlace {
    pub fn scene(scene: usize) -> PlayPlace {
        PlayPlace { scene, track: None }
    }

    pub fn clip(scene: usize, track: TrackId) -> PlayPlace {
        PlayPlace { scene, track: Some(track) }
    }
}

/// A score rendered afresh after an edit, how soon the song's Live response says the edit is heard, and each old
/// scene's place and track's name in the new score, None for one that has gone.
pub struct PlayableSongUpdate<'u> {
    pub score: PlayableSong,
    pub responsiveness: &'u str,
    pub scene_map: &'u dyn Fn(usize) -> Option<usize>,
    pub track_map: &'u dyn Fn(TrackId) -> Option<TrackId>,
}

/// Where one turn of the player sends, and the sender's time as the turn begins.
struct TurnOutput<'s> {
    sender: &'s mut dyn Sender,
    now: f64,
}

/// One clip to start on its track at a moment: alone or with its scene, looping forever or as its scene says, and as
/// a preview or not.
#[derive(Clone, Copy)]
struct Launch {
    scene: usize,
    track: TrackId,
    at: f64,
    alone: bool,
    forever: bool,
    preview: bool,
}

/// The play that ends, by its place among the plays, and the moment it ends at.
#[derive(Clone, Copy)]
struct PlayEnd {
    place: usize,
    at: f64,
}

/// An edit being heard: the score before it, how soon the song's Live response says it is heard, the time now and
/// when the next bar of what plays starts.
struct EditHandover<'h> {
    old: &'h PlayableSong,
    responsiveness: &'h str,
    now: f64,
    bar: Option<f64>,
}

/// Whether the events due exactly at a moment are among those due by it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Due {
    Through,
    Before,
}

/// The rounds that replace others, each found once, so that the clips that play one round of a scene go to one other.
#[derive(Default)]
struct NewRounds(Vec<(Arc<SceneRound>, Arc<SceneRound>)>);

impl NewRounds {
    /// The round that replaces another, worked out where it is not found yet.
    fn replacing(
        &mut self,
        old: &Arc<SceneRound>,
        new: impl FnOnce() -> Arc<SceneRound>,
    ) -> Arc<SceneRound> {
        if let Some((_, found)) = self.0.iter().find(|(replaced, _)| Arc::ptr_eq(replaced, old)) {
            return Arc::clone(found);
        }
        let new = new();
        self.0.push((Arc::clone(old), Arc::clone(&new)));
        new
    }
}

/// One launch of one clip on its track: the round of its scene it plays, when it starts and ends on the sender's clock,
/// how early its events are sent, its tag, how it was launched and ended, and its events, each at offset plus its
/// seconds, with how many are queued already.
#[derive(Clone, Debug)]
struct ClipRun {
    scene: usize,
    track: TrackId,
    round: Arc<SceneRound>,
    start: f64,
    end: f64,
    early: f64,
    tag: ClipTag,
    alone: bool,
    loops: bool,
    cut: bool,
    done: bool,
    preview: bool,
    events: Vec<TimelineEvent>,
    offset: f64,
    fed: usize,
}

impl ClipRun {
    /// Send these events from the first, each at offset plus its seconds, in place of any not yet queued.
    fn take_events(&mut self, events: Vec<TimelineEvent>, offset: f64) {
        self.events = events;
        self.offset = offset;
        self.fed = 0;
    }

    /// The events not yet queued that are due by a moment, placed on the sender's clock and tagged, marked queued; with
    /// Due::Before, only those due before it. A play cut short sends nothing from its end on.
    fn events_due(&mut self, end: f64, due_by: Due) -> Vec<TimelineEvent> {
        let limit = self.cut.then_some(self.end - self.early);
        let mut due = Vec::new();
        let mut place = self.fed;
        while place < self.events.len() {
            let seconds = self.offset + self.events[place].seconds;
            if seconds > end || (due_by == Due::Before && seconds == end) {
                break;
            }
            if limit.is_none_or(|limit| seconds < limit) {
                let mut event = self.events[place].clone();
                event.seconds = seconds;
                event.tag = self.tag.clone();
                due.push(event);
            }
            place += 1;
        }
        self.fed = place;
        due
    }

    fn is_running(&self, now: f64) -> bool {
        self.start <= now && now < self.end
    }
}

/// Launches scenes and clips of a score through a sender, following the follow actions and Launch together.
pub struct Player {
    score: PlayableSong,
    lead: f64,
    plays: Vec<ClipRun>,
    moments: Vec<Moment>,
    count: u64,
    play_count: i64,
    /// Whether this player is playing, from a start in silence to a stop or to everything having played out, which the
    /// built-in instruments are told of.
    running: bool,
    /// Whether the song starts again from its first scene the moment it ends, as Arrange's Loop plays it; held only while
    /// it plays, never in the set.
    loops_song: bool,
}

impl Player {
    /// The player of a score; lead is how far ahead of now a launch from silence starts.
    pub fn new(score: PlayableSong, lead: f64) -> Player {
        Player {
            score,
            lead,
            plays: Vec::new(),
            moments: Vec::new(),
            count: 0,
            play_count: 0,
            running: false,
            loops_song: false,
        }
    }

    /// Tell every built-in instrument of the score's routes some controllers of the timeline's at a moment.
    fn tell_built_ins(&mut self, sender: &mut dyn Sender, controls: &[ControlValue], at: f64) {
        let told: Vec<TimelineEvent> = built_in_places(self.score.routes())
            .into_iter()
            .flat_map(|(track, place)| {
                let tag = ClipTag { scene: FIRST_SCENE, track, play: 0 };
                TimelineEvent::from_controls(controls, &place, &tag, at)
            })
            .collect();
        if !told.is_empty() {
            sender.add(told);
        }
    }

    /// Return each audio input to its full level once what a synth still sounds after the song has died away, where the
    /// song's last fades left it turned down, so that the synth is heard while nothing plays.
    fn return_inputs_to_full(&mut self, sender: &mut dyn Sender, at: f64) {
        let full = gain_controls(1.0);
        let told: Vec<TimelineEvent> = self
            .audio_inputs()
            .flat_map(|(track, place)| {
                let tag = ClipTag::after_song(track);
                TimelineEvent::from_controls(&full, &place, &tag, at + TAIL_SECONDS)
            })
            .collect();
        if !told.is_empty() {
            sender.add(told);
        }
    }

    /// Each track heard through an audio input, with the port and channel of the input.
    fn audio_inputs(&self) -> impl Iterator<Item = (TrackId, (String, i64))> + '_ {
        let routes = self.score.routes().iter().filter(|(_, route)| route.input.is_some());
        routes.filter_map(|(track, route)| Some((*track, route.place_in_mix()?)))
    }

    /// Playback starting from silence with a scene at a moment, told to the built-in instruments once.
    fn start_running(&mut self, sender: &mut dyn Sender, scene: usize, at: f64) {
        if self.running {
            return;
        }
        if let Some(tempo) = self.score.tempo_at(scene, 0.0) {
            self.running = true;
            for (track, _) in self.audio_inputs() {
                sender.forget(&ClipTag::after_song(track), 0.0);
            }
            self.tell_built_ins(sender, &start_controls(tempo), at);
        }
    }

    /// Playback stopped at a moment, by hand or by everything having played out, told to the built-in instruments once.
    fn stop_running(&mut self, sender: &mut dyn Sender, at: f64) {
        if self.running {
            self.running = false;
            self.tell_built_ins(sender, &[ControlValue::new(PLAY_STOPPED)], at);
            self.return_inputs_to_full(sender, at);
        }
    }

    pub(crate) fn score(&self) -> &PlayableSong {
        &self.score
    }

    /// Play the song from its first scene; when it starts.
    pub fn play_song(&mut self, sender: &mut dyn Sender, now: f64) -> f64 {
        self.play_scene(sender, now, FIRST_SCENE)
    }

    /// Play the song from its first scene, and again from it each time it ends, until anything else plays or it stops;
    /// when it starts.
    pub fn loop_song(&mut self, sender: &mut dyn Sender, now: f64) -> f64 {
        let at = self.play_song(sender, now);
        self.loops_song = true;
        at
    }

    /// When what is launched now starts: at the next bar of what plays, or from silence once the slowest device can be
    /// sent its first events early.
    fn launch_time(&self, now: f64) -> f64 {
        self.next_bar(now).unwrap_or_else(|| now + self.lead + self.score.earliest())
    }

    /// Launch every clip of a scene in place of everything playing and of every launch by hand still waiting; when it
    /// starts: now, or the next bar of what plays.
    pub fn play_scene(&mut self, sender: &mut dyn Sender, now: f64, scene: usize) -> f64 {
        self.loops_song = false;
        let at = self.launch_time(now);
        self.moments.retain(|moment| !moment.kind.is_by_hand());
        self.plan(Moment::of(at, MomentKind::SceneByHand, scene));
        self.tick(sender, now);
        at
    }

    /// Launch clips of one scene on their own; when they start.
    pub fn play_clips(&mut self, sender: &mut dyn Sender, now: f64, launch: ClipLaunch) -> f64 {
        self.loops_song = false;
        let at = self.launch_time(now);
        let mut moment =
            Moment::of(at, MomentKind::ClipByHand, launch.scene).on_tracks(launch.tracks);
        moment.forever = launch.forever;
        self.plan(moment);
        self.tick(sender, now);
        at
    }

    /// When the earliest of what plays or is still to come starts; none where nothing plays.
    pub(crate) fn first_start(&self) -> Option<f64> {
        let playing = self.plays.iter().map(|play| play.start);
        let coming = self.moments.iter().map(|moment| moment.time);
        playing.chain(coming).reduce(f64::min)
    }

    /// Cut what a track plays now, leaving the other tracks alone.
    pub fn stop_clip(&mut self, sender: &mut dyn Sender, now: f64, track: TrackId) {
        if let Some(place) = self.running_on(now, track) {
            let mut out = TurnOutput { sender, now };
            self.cut(&mut out, PlayEnd { place, at: now });
        }
    }

    /// Stop now what some scenes play and forget what is still to come of them, leaving every other scene's clips alone.
    pub(crate) fn stop_scenes(&mut self, sender: &mut dyn Sender, now: f64, scenes: &[usize]) {
        let mut out = TurnOutput { sender, now };
        for place in 0..self.plays.len() {
            let play = &self.plays[place];
            if play.end > now && scenes.contains(&play.scene) {
                self.cut(&mut out, PlayEnd { place, at: now });
            }
        }
        self.moments.retain(|moment| !scenes.contains(&moment.scene));
    }

    /// Stop every clip and every note that rings past its end, and forget every moment to come.
    pub fn stop_all(&mut self, sender: &mut dyn Sender) {
        sender.stop_all();
        self.tell_built_ins(sender, &[ControlValue::new(RINGING_STOPPED)], 0.0);
        self.loops_song = false;
        self.plays.clear();
        self.moments.clear();
        self.stop_running(sender, 0.0);
    }

    /// When the song ends: nothing is still to come, and every clip still sounding has finished its scene, the last
    /// ending then; None while the song goes on or nothing plays.
    fn song_end(&self) -> Option<f64> {
        let sounding: Vec<&ClipRun> = self.plays.iter().filter(|play| !play.cut).collect();
        let over = self.moments.is_empty() && sounding.iter().all(|play| play.done);
        if !over || sounding.is_empty() {
            return None;
        }
        sounding.iter().map(|play| play.end).reduce(f64::max)
    }

    /// When the next bar starts, counted from the start of the earliest clip playing, or that clip's end if it comes
    /// first, or None when nothing plays.
    pub(crate) fn next_bar(&self, now: f64) -> Option<f64> {
        let first = self
            .plays
            .iter()
            .filter(|play| play.is_running(now))
            .min_by(|a, b| a.start.total_cmp(&b.start))?;
        let bar = self.score.next_bar_start(first.scene, now - first.start);
        Some((first.start + bar).min(first.end))
    }

    /// Turn every moment due within the lookahead into queued events and further moments, in time order, and forget the
    /// plays that are over.
    pub fn tick(&mut self, sender: &mut dyn Sender, now: f64) {
        let horizon = now + LOOKAHEAD_SECONDS;
        let mut out = TurnOutput { sender, now };
        while let Some(place) = self.first_moment() {
            if self.moments[place].time > horizon {
                break;
            }
            let moment = self.moments.remove(place);
            self.act_on(&mut out, &moment);
        }
        if let Some(end) = self.song_end().filter(|_| self.loops_song) {
            self.plan(Moment::of(end.max(now), MomentKind::SceneByHand, FIRST_SCENE));
        }
        self.send_windows(out.sender, now);
        self.plays.retain(|play| play.end > now || !(play.done || play.cut));
        if self.plays.is_empty() && self.moments.is_empty() {
            self.stop_running(out.sender, now);
        }
    }

    /// Do what a moment that has come due is for.
    fn act_on(&mut self, out: &mut TurnOutput<'_>, moment: &Moment) {
        match moment.kind {
            MomentKind::ClipDone => self.clip_done(moment.scene, moment.tracks[0], moment.time),
            MomentKind::SceneDone => self.scene_done(out, moment.scene, moment.time),
            MomentKind::LaunchScene => self.launch_scene(out, moment.scene, moment.time),
            MomentKind::LaunchClips | MomentKind::ClipByHand => self.launch_clips(out, moment),
            MomentKind::SceneByHand => {
                self.stop_everything_at(out, moment.time);
                self.launch_scene(out, moment.scene, moment.time);
            }
        }
    }

    /// Start each clip of a moment alone on its track; one launched by hand to loop forever plays as a preview.
    fn launch_clips(&mut self, out: &mut TurnOutput<'_>, moment: &Moment) {
        let round = Arc::clone(self.score.first_round(moment.scene));
        for track in moment.tracks.iter().copied() {
            let launch = Launch {
                scene: moment.scene,
                track,
                at: moment.time,
                alone: true,
                forever: moment.forever,
                preview: moment.forever,
            };
            self.start_play(out, &launch, Arc::clone(&round));
        }
    }

    /// Take a score rendered afresh after an edit, stop at once what a scene that has gone plays, and change what else
    /// plays to the score from the moment the song's Live response says, at the same place in the music.
    pub fn update_score(
        &mut self,
        sender: &mut dyn Sender,
        now: f64,
        update: PlayableSongUpdate<'_>,
    ) {
        let PlayableSongUpdate { score, responsiveness, scene_map, track_map } = update;
        let bar = self.next_bar(now);
        let is_gone = |scene: &usize| scene_map(*scene).is_none();
        let gone: Vec<usize> = (0..self.score.scene_count()).filter(is_gone).collect();
        self.stop_scenes(sender, now, &gone);
        let old = std::mem::replace(&mut self.score, score);
        let hearing = EditHandover { old: &old, responsiveness, now, bar };
        let mut out = TurnOutput { sender, now };
        let mut new_rounds = NewRounds::default();
        for place in 0..self.plays.len() {
            let (old_scene, old_track) = (self.plays[place].scene, self.plays[place].track);
            let at = Self::switch_time(&self.plays[place], &hearing);
            let is_over = self.plays[place].end <= now;
            let (Some(new_scene), Some(new_track)) = (scene_map(old_scene), track_map(old_track))
            else {
                if !is_over {
                    self.cut(&mut out, PlayEnd { place, at: at.max(now) });
                }
                continue;
            };
            let old_round = Arc::clone(&self.plays[place].round);
            let round = new_rounds.replacing(&old_round, || {
                self.score.round_from(new_scene, old_round.starts_on_tracks(track_map))
            });
            // An edit the play's notes do not hear, such as a sound's, leaves its notes sounding.
            let plays_alike = || {
                self.score.scene_seconds(new_scene) == old.scene_seconds(old_scene)
                    && round.events(new_track) == old_round.events(old_track)
            };
            let sender = &mut *out.sender;
            let play_start = self.plays[place].start;
            let start = if !is_over && play_start >= at {
                sender.forget(&self.plays[place].tag, BEFORE_EVERYTHING);
                play_start
            } else if is_over || at >= self.plays[place].end || plays_alike() {
                let play = &mut self.plays[place];
                play.scene = new_scene;
                play.track = new_track;
                play.round = round;
                play.loops = play.preview || self.score.loops(new_scene, new_track);
                continue;
            } else {
                let earlier = self.plays[place].events_due(at, Due::Before);
                if !earlier.is_empty() {
                    sender.add(earlier);
                }
                sender.forget(&self.plays[place].tag, at);
                let notes =
                    clip_notes::sounding_across(old_round.events(old_track), at - play_start);
                Self::send_note_offs(sender, notes, at, &self.plays[place].tag);
                let whole = old.whole_at(old_scene, at - play_start);
                at - self.score.seconds_at(new_scene, whole)
            };
            let tag = self.plays[place].tag.clone();
            let replay = Replay { start, tag: &tag, after: at.max(start) };
            let events = round.events_from(new_track, replay);
            let scene_seconds = self.score.scene_seconds(new_scene);
            let loops = self.score.loops(new_scene, new_track);
            let early = self.score.early(new_track);
            let play = &mut self.plays[place];
            play.scene = new_scene;
            play.track = new_track;
            play.round = round;
            play.start = start;
            play.early = early;
            play.loops = play.preview || loops;
            if !play.cut {
                play.end = start + scene_seconds;
            }
            play.take_events(events, 0.0);
        }
        let mut moments = Vec::new();
        for moment in std::mem::take(&mut self.moments) {
            let Some(scene) = scene_map(moment.scene) else {
                continue;
            };
            let tracks = moment.tracks.iter().filter_map(|track| track_map(*track)).collect();
            moments.push(Moment { scene, tracks, ..moment });
        }
        self.moments = moments;
        self.plan_ends_again(now);
        self.send_windows(out.sender, now);
    }

    /// Whether anything plays now or is still to come.
    pub fn is_playing(&self, now: f64) -> bool {
        self.plays.iter().any(|play| play.end > now)
            || self.moments.iter().any(|moment| self.can_act(moment))
    }

    /// The clips launched by hand to play again and again (LOOP-1.3), each with its scene: those still to start and
    /// those playing, so that a loop is named from the moment it is asked for.
    pub(crate) fn looping_clips(&self, now: f64) -> Vec<PlayPlace> {
        let queued = self.moments.iter().filter(|moment| moment.forever).flat_map(|moment| {
            moment.tracks.iter().map(|track| PlayPlace::clip(moment.scene, *track))
        });
        let playing = self.plays.iter().filter(|play| play.preview && play.end > now);
        let mut places: Vec<PlayPlace> =
            queued.chain(playing.map(|play| PlayPlace::clip(play.scene, play.track))).collect();
        places.dedup();
        places
    }

    /// Whether the song loops, starting over each time it ends (LOOP-1.3).
    pub(crate) fn is_song_looping(&self) -> bool {
        self.loops_song
    }

    /// The scenes with a clip playing now, in order.
    pub(crate) fn playing_scenes(&self, now: f64) -> Vec<usize> {
        let mut scenes: Vec<usize> =
            self.plays.iter().filter(|play| play.is_running(now)).map(|play| play.scene).collect();
        scenes.sort_unstable();
        scenes.dedup();
        scenes
    }

    /// What is queued to start: each launch still to come, a scene's whole or clips on their own, and each play that
    /// starts after now, with its scene where the scene launched together.
    pub(crate) fn queued_to_start(&self, now: f64) -> Vec<PlayPlace> {
        let mut places = Vec::new();
        for moment in &self.moments {
            match moment.kind {
                MomentKind::SceneByHand | MomentKind::LaunchScene => {
                    places.push(PlayPlace::scene(moment.scene));
                }
                MomentKind::ClipByHand | MomentKind::LaunchClips => places.extend(
                    moment.tracks.iter().map(|track| PlayPlace::clip(moment.scene, *track)),
                ),
                MomentKind::ClipDone | MomentKind::SceneDone => {}
            }
        }
        for play in self.plays.iter().filter(|play| play.start > now) {
            places.push(PlayPlace::clip(play.scene, play.track));
            if !play.alone {
                places.push(PlayPlace::scene(play.scene));
            }
        }
        places
    }

    /// What is queued to stop: each play running now that is cut at a moment to come, or that a scene or a clip on its
    /// track launched by hand will cut; and each scene playing whose every running play is.
    pub(crate) fn queued_to_stop(&self, now: f64) -> Vec<PlayPlace> {
        let is_scene_coming =
            self.moments.iter().any(|moment| moment.kind == MomentKind::SceneByHand);
        let clips_coming: Vec<&TrackId> = self
            .moments
            .iter()
            .filter(|moment| moment.kind == MomentKind::ClipByHand)
            .flat_map(|moment| &moment.tracks)
            .collect();
        let is_stopping =
            |play: &ClipRun| play.cut || is_scene_coming || clips_coming.contains(&&play.track);
        let running: Vec<&ClipRun> =
            self.plays.iter().filter(|play| play.is_running(now)).collect();
        let mut places: Vec<PlayPlace> = running
            .iter()
            .filter(|play| is_stopping(play))
            .map(|play| PlayPlace::clip(play.scene, play.track))
            .collect();
        for scene in self.playing_scenes(now) {
            let mut plays = running.iter().filter(|play| play.scene == scene);
            if plays.all(|play| is_stopping(play)) {
                places.push(PlayPlace::scene(scene));
            }
        }
        places
    }

    /// Whether a scene's clip on a track plays now.
    pub(crate) fn is_clip_playing(&self, now: f64, scene: usize, track: TrackId) -> bool {
        self.running_on(now, track).is_some_and(|place| self.plays[place].scene == scene)
    }

    /// Whether a note sounds on a track now, read from the score.
    pub(crate) fn is_track_sounding(&self, now: f64, track: TrackId) -> bool {
        self.running_on(now, track).is_some_and(|place| {
            let play = &self.plays[place];
            clip_notes::is_sounding(play.round.events(track), now - play.start)
        })
    }

    /// How long the clips started on their own have played, in seconds, by the one started first, 0 while they are about
    /// to start; None while a scene's clips play or nothing does.
    pub(crate) fn clips_elapsed(&self, now: f64) -> Option<f64> {
        let mut playing = self.plays.iter().filter(|play| play.end > now).peekable();
        if playing.peek().is_none() {
            let mut coming = self.moments.iter().filter(|moment| self.can_act(moment)).peekable();
            let is_clip_coming = coming.peek().is_some()
                && coming.all(|moment| moment.kind == MomentKind::ClipByHand);
            return is_clip_coming.then_some(0.0);
        }
        let started = playing
            .map(|play| play.alone.then_some(play.start))
            .collect::<Option<Vec<f64>>>()?
            .into_iter()
            .min_by(f64::total_cmp)?;
        Some((now - started).max(0.0))
    }

    /// How far into a scene its earliest running clip is, in seconds, or None when none plays.
    pub(crate) fn scene_elapsed(&self, now: f64, scene: usize) -> Option<f64> {
        let start = self
            .plays
            .iter()
            .filter(|play| play.is_running(now) && play.scene == scene)
            .map(|play| play.start)
            .min_by(f64::total_cmp)?;
        Some(now - start)
    }

    /// How far a scene's clip on a track is into its play now, in seconds from its scene's start, or None when it isn't
    /// playing.
    fn clip_play_elapsed(&self, now: f64, scene: usize, track: TrackId) -> Option<f64> {
        let play = &self.plays[self.running_on(now, track)?];
        (play.scene == scene).then_some(now - play.start)
    }

    /// How far through its length a scene is now, or None when none of its clips plays.
    pub(crate) fn scene_progress(&self, now: f64, scene: usize) -> Option<SceneProgress> {
        self.score.scene_progress(scene, self.scene_elapsed(now, scene)?)
    }

    /// How far through its length a clip is now, a share from 0 to 1, or None when it isn't playing.
    pub(crate) fn clip_progress(&self, now: f64, scene: usize, track: TrackId) -> Option<f64> {
        let elapsed = self.clip_play_elapsed(now, scene, track)?;
        self.score.clip_progress(scene, track, elapsed)
    }

    /// Where a pattern plays now in a scene's clip on a track, or None when the clip isn't playing or plays another
    /// pattern now.
    pub(crate) fn pattern_place(
        &self,
        now: f64,
        (scene, track): (usize, TrackId),
        pattern: &str,
    ) -> Option<PlayingPlace> {
        let elapsed = self.clip_play_elapsed(now, scene, track)?;
        let wholes = self.score.clip_wholes(scene, track, elapsed)?;
        let (row, _) = self.score.row_at(scene, elapsed);
        let play = &self.plays[self.running_on(now, track)?];
        play.round.plays(row, track)?.place(pattern, wholes)
    }

    /// The tempo the music plays at now, in quarter notes a minute: that of the clip started last among those playing;
    /// none while nothing plays.
    pub(crate) fn tempo(&self, now: f64) -> Option<f64> {
        let playing = self.plays.iter().filter(|play| play.is_running(now));
        let last = playing.max_by(|one, other| one.start.total_cmp(&other.start))?;
        self.score.tempo_at(last.scene, now - last.start)
    }

    /// Where the song is, in seconds from its top, by the earliest scene playing, or None when nothing plays.
    pub(crate) fn song_position(&self, now: f64) -> Option<f64> {
        let scene = *self.playing_scenes(now).first()?;
        Some(self.score.scene_start(scene) + self.scene_elapsed(now, scene)?)
    }

    /// When an edit is heard on a play: at once, at the next bar of what plays, or at the play's next pass by the old
    /// score, never before LIVE_LATENCY_SECONDS from now.
    fn switch_time(play: &ClipRun, hearing: &EditHandover<'_>) -> f64 {
        let now = hearing.now;
        let soonest = now + LIVE_LATENCY_SECONDS;
        let at = if hearing.responsiveness == LiveResponsivenessWords::NEXT_BAR {
            hearing.bar
        } else if hearing.responsiveness == LiveResponsivenessWords::CLIP_RESTART
            && play.start < now
        {
            hearing
                .old
                .next_pass_start(play.scene, play.track, now - play.start)
                .map(|into| play.start + into)
        } else {
            Some(soonest)
        };
        at.map_or(soonest, |at| at.max(soonest))
    }

    /// A note off at a moment for each note given, tagged with a play's tag.
    fn send_note_offs(sender: &mut dyn Sender, notes: Vec<NoteId>, at: f64, tag: &ClipTag) {
        let offs = notes
            .into_iter()
            .map(|note| TimelineEvent {
                whole: Rational::ZERO,
                seconds: at,
                port: note.port,
                channel: note.channel,
                kind: NOTE_OFF,
                number: note.number,
                value: 0,
                tag: tag.clone(),
                switch: false,
                details: NoteDetails::default(),
            })
            .collect();
        sender.add(offs);
    }

    /// Plan again when each playing clip's scene and repeats end, by the score as it is now.
    fn plan_ends_again(&mut self, now: f64) {
        self.moments.retain(|moment| {
            !matches!(moment.kind, MomentKind::SceneDone | MomentKind::ClipDone)
                || moment.time <= now
        });
        let mut planned: Vec<(i64, usize)> = Vec::new();
        let plays: Vec<(f64, f64, usize, TrackId)> = self
            .plays
            .iter()
            .filter(|play| !(play.end <= now || play.cut || play.done))
            .map(|play| (play.start, play.end, play.scene, play.track))
            .collect();
        for (start, end, scene, track) in plays {
            let key = ((end / SAME_MOMENT_SECONDS).round() as i64, scene);
            if !planned.contains(&key) {
                planned.push(key);
                self.plan(Moment::of(end, MomentKind::SceneDone, scene));
            }
            let Some(clip_end) = self.score.clip_end(scene, track) else {
                continue;
            };
            let follows = self.score.follow_action(scene, track) == FollowAction::Next;
            if follows && start + clip_end > now {
                let done = Moment::of(start + clip_end, MomentKind::ClipDone, scene);
                self.plan(done.on_tracks(vec![track]));
            }
        }
    }

    /// Queue with the sender, in one message, every play's events due within the window ahead of now.
    fn send_windows(&mut self, sender: &mut dyn Sender, now: f64) {
        let end = now + WINDOW_SECONDS;
        let mut due = Vec::new();
        for play in &mut self.plays {
            due.extend(play.events_due(end, Due::Through));
        }
        if !due.is_empty() {
            sender.add(due);
        }
    }

    /// Whether a moment can still do something: a launch can, and a check of a scene's or a clip's end can while a play of
    /// it is neither cut nor done.
    fn can_act(&self, moment: &Moment) -> bool {
        if !matches!(moment.kind, MomentKind::SceneDone | MomentKind::ClipDone) {
            return true;
        }
        self.plays.iter().any(|play| {
            play.scene == moment.scene && !play.cut && !play.done && play.start < moment.time
        })
    }

    /// The place of the play running on a track now, or None.
    fn running_on(&self, now: f64, track: TrackId) -> Option<usize> {
        self.plays.iter().position(|play| play.is_running(now) && play.track == track)
    }

    /// The place of the moment due first.
    fn first_moment(&self) -> Option<usize> {
        let mut first: Option<usize> = None;
        for (place, moment) in self.moments.iter().enumerate() {
            if first.is_none_or(|held| moment.before(&self.moments[held])) {
                first = Some(place);
            }
        }
        first
    }

    /// Keep a moment to act on when its time comes, numbered after every moment planned before it.
    fn plan(&mut self, moment: Moment) {
        self.count += 1;
        self.moments.push(Moment { count: self.count, ..moment });
    }

    /// Start every clip of a scene together at a moment, and plan the check of the scene's end.
    fn launch_scene(&mut self, out: &mut TurnOutput<'_>, scene: usize, at: f64) {
        let tracks = self.score.tracks().to_vec();
        let round = Arc::clone(self.score.first_round(scene));
        for track in tracks.iter().copied() {
            let launch = Launch { scene, track, at, alone: false, forever: false, preview: false };
            self.start_play(out, &launch, Arc::clone(&round));
        }
        let seconds = self.score.scene_seconds(scene);
        self.plan(Moment::of(at + seconds, MomentKind::SceneDone, scene));
    }

    /// Queue one clip's events in a round of its scene from a moment on its track, cutting what the track plays then, and
    /// cut where a play already queued ahead on the track starts.
    fn start_play(&mut self, out: &mut TurnOutput<'_>, launch: &Launch, round: Arc<SceneRound>) {
        let Launch { scene, track, at, alone, forever, preview } = *launch;
        let mut next_start: Option<f64> = None;
        let mut place = 0;
        while place < self.plays.len() {
            if self.plays[place].track != track {
                place += 1;
                continue;
            }
            let (start, end) = (self.plays[place].start, self.plays[place].end);
            if start == at {
                out.sender.forget(&self.plays[place].tag, BEFORE_EVERYTHING);
                self.plays.remove(place);
                continue;
            }
            if start < at && at < end {
                self.cut(out, PlayEnd { place, at });
            } else if start > at {
                next_start = Some(next_start.map_or(start, |held: f64| held.min(start)));
            }
            place += 1;
        }
        self.start_running(out.sender, scene, at);
        self.play_count += 1;
        let end = at + self.score.scene_seconds(scene);
        let loops = forever || self.score.loops(scene, track);
        let mut play = ClipRun {
            scene,
            track,
            round,
            start: at,
            end,
            early: self.score.early(track),
            tag: ClipTag { scene, track, play: self.play_count },
            alone,
            loops,
            cut: false,
            done: false,
            preview,
            events: Vec::new(),
            offset: 0.0,
            fed: 0,
        };
        play.take_events(play.round.events(track).to_vec(), at);
        self.plays.push(play);
        if let Some(next) = next_start.filter(|next| *next < end) {
            let last = self.plays.len() - 1;
            self.cut(out, PlayEnd { place: last, at: next });
        }
        // A clip launched with its scene is checked by the scene's own moment; one launched alone, or played again to
        // loop, needs a moment of its own.
        if alone || forever {
            self.plan(Moment::of(end, MomentKind::SceneDone, scene));
        }
        let Some(clip_end) = self.score.clip_end(scene, track) else {
            return;
        };
        if self.score.follow_action(scene, track) == FollowAction::Next {
            let done = Moment::of(at + clip_end, MomentKind::ClipDone, scene);
            self.plan(done.on_tracks(vec![track]));
        }
    }

    /// When a clip whose follow action is Next ends its repeats, uncut and not yet done, send its start to the clip below.
    fn clip_done(&mut self, scene: usize, track: TrackId, at: f64) {
        let found = self.plays.iter().position(|play| {
            play.scene == scene
                && play.track == track
                && play.start < at
                && at <= play.end
                && !play.cut
                && !play.done
        });
        if let Some(place) = found {
            self.plays[place].done = true;
            self.send_starts(scene, at, vec![track]);
        }
    }

    /// When a scene comes to its end, send the starts its clips' follow actions say, and play its looping clips again; a
    /// loop with no scene below to go to ends with the scene, so the song ends when the export does.
    fn scene_done(&mut self, out: &mut TurnOutput<'_>, scene: usize, at: f64) {
        let places: Vec<usize> = (0..self.plays.len())
            .filter(|place| {
                let play = &self.plays[*place];
                play.scene == scene && play.start < at && !play.cut && !play.done
            })
            .collect();
        if places.is_empty() || places.iter().any(|place| self.plays[*place].end > at) {
            return;
        }
        for place in &places {
            self.plays[*place].done = true;
        }
        let done = !places.iter().all(|place| self.plays[*place].loops);
        let last_scene = scene + 1 >= self.score.scene_count();
        let plays: Vec<ClipRun> = places.iter().map(|place| self.plays[*place].clone()).collect();
        let mut next_rounds = NewRounds::default();
        for play in &plays {
            let ClipRun { track, alone, preview, .. } = *play;
            let ends_here =
                done && last_scene && self.score.follow_action(scene, track) != FollowAction::Off;
            if play.loops && !ends_here {
                let again = Launch { scene, track, at, alone, forever: true, preview };
                let score = &self.score;
                let next = next_rounds
                    .replacing(&play.round, || score.round_from(scene, play.round.next_starts()));
                self.start_play(out, &again, next);
            }
        }
        if done {
            let starts: Vec<TrackId> = plays
                .iter()
                .map(|play| play.track)
                .filter(|track| self.score.follow_action(scene, *track) != FollowAction::Off)
                .collect();
            self.send_starts(scene, at, starts);
        }
    }

    /// Send a start from each track's clip in a scene to the clip directly below: the whole scene below when it launches
    /// together, the clips alone otherwise, each planned once.
    fn send_starts(&mut self, scene: usize, at: f64, tracks: Vec<TrackId>) {
        let below = scene + 1;
        if tracks.is_empty() || below >= self.score.scene_count() {
            return;
        }
        if self.score.launches_together(below) {
            let launch = Moment::of(at, MomentKind::LaunchScene, below);
            if !self.is_planned(&launch, None) {
                self.plan(launch);
            }
            return;
        }
        let launch = Moment::of(at, MomentKind::LaunchClips, below);
        let new: Vec<TrackId> =
            tracks.into_iter().filter(|track| !self.is_planned(&launch, Some(*track))).collect();
        if !new.is_empty() {
            self.plan(launch.on_tracks(new));
        }
    }

    /// Whether a moment of the same time, kind and scene is planned already, for a track where one is given.
    fn is_planned(&self, wanted: &Moment, track: Option<TrackId>) -> bool {
        self.moments.iter().any(|moment| {
            moment.time == wanted.time
                && moment.kind == wanted.kind
                && moment.scene == wanted.scene
                && track.is_none_or(|track| moment.tracks.contains(&track))
        })
    }

    /// End every play at a moment and forget every moment to come, for a scene launched by hand.
    fn stop_everything_at(&mut self, out: &mut TurnOutput<'_>, at: f64) {
        let mut place = 0;
        while place < self.plays.len() {
            if self.plays[place].start >= at {
                out.sender.forget(&self.plays[place].tag, BEFORE_EVERYTHING);
                self.plays.remove(place);
                continue;
            }
            if self.plays[place].end > at {
                self.cut(out, PlayEnd { place, at });
            }
            place += 1;
        }
        self.moments.clear();
    }

    /// End a play at a moment, its events as early as its route sends them: now, by stopping its tag, or later, by dropping
    /// its events from then and ending the notes sounding across it.
    fn cut(&mut self, out: &mut TurnOutput<'_>, end: PlayEnd) {
        let PlayEnd { place, at } = end;
        let sender = &mut *out.sender;
        let play = &self.plays[place];
        let sent_until = at - play.early;
        if sent_until <= out.now {
            sender.stop_tag(&play.tag);
        } else {
            sender.forget(&play.tag, sent_until);
            let events = play.round.events(play.track);
            let notes = clip_notes::sounding_across(events, sent_until - play.start);
            Self::send_note_offs(sender, notes, sent_until, &play.tag);
        }
        let play = &mut self.plays[place];
        play.end = play.end.min(at);
        play.cut = true;
    }
}

#[cfg(test)]
mod tests {
    use llamatron_document::testing::fixtures::wizard_song;
    use llamatron_engine::realizer::TEST_SEED;

    use super::*;
    use crate::realtime::transport::routes;

    /// How far ahead of now a launch from silence starts; a moment after a launch's start.
    const LEAD: f64 = 0.1;
    const SOON_AFTER: f64 = 0.05;
    const FIRST: usize = 0;
    const SECOND: usize = 1;

    /// A sender that takes everything and keeps nothing.
    struct NoSender;

    impl Sender for NoSender {
        fn add(&mut self, _events: Vec<TimelineEvent>) {}

        fn forget(&mut self, _tag: &ClipTag, _after: f64) {}

        fn stop_tag(&mut self, _tag: &ClipTag) {}

        fn stop_all(&mut self) {}
    }

    /// A scene launched is queued to start until its start, then plays; a scene launched over it queues it to stop and
    /// itself to start until the next bar, when it plays and the first scene has stopped. The clock is stepped by hand.
    #[test]
    fn a_scene_is_queued_to_start_plays_and_is_queued_to_stop_by_the_next_launched() {
        let document = wizard_song();
        let routes = routes(&document);
        let score =
            PlayableSong::new(document.setlist(), document.song(), &routes, Some(TEST_SEED));
        let mut player = Player::new(score.expect("the song renders"), LEAD);
        let sender = &mut NoSender;
        let (first, second) = (PlayPlace::scene(FIRST), PlayPlace::scene(SECOND));
        let start = player.play_scene(sender, 0.0, FIRST);
        assert!(player.queued_to_start(0.0).contains(&first));
        let now = start + SOON_AFTER;
        player.tick(sender, now);
        assert!(player.playing_scenes(now).contains(&FIRST));
        assert!(!player.queued_to_start(now).contains(&first));
        assert!(player.queued_to_stop(now).is_empty());
        let bar = player.play_scene(sender, now, SECOND);
        assert!(bar > now, "the second scene waits for the next bar");
        assert!(player.queued_to_start(now).contains(&second));
        assert!(player.queued_to_stop(now).contains(&first));
        let later = bar + SOON_AFTER;
        player.tick(sender, later);
        assert_eq!(player.playing_scenes(later), [SECOND]);
        assert!(player.queued_to_stop(later).is_empty());
        assert!(player.queued_to_start(later).is_empty());
    }

    /// A sender that counts what it is told to end: the forgets and the note offs.
    #[derive(Default)]
    struct EndingSender {
        forgets: usize,
        note_offs: usize,
    }

    impl Sender for EndingSender {
        fn add(&mut self, events: Vec<TimelineEvent>) {
            self.note_offs += events.iter().filter(|event| event.kind == NOTE_OFF).count();
        }

        fn forget(&mut self, _tag: &ClipTag, _after: f64) {
            self.forgets += 1;
        }

        fn stop_tag(&mut self, _tag: &ClipTag) {}

        fn stop_all(&mut self) {}
    }

    /// An edit of a sound alone leaves the playing scene's notes sounding: the song's score made again as the edit makes
    /// it, its notes the same, forgets nothing and ends no note, so that a held chord plays on through the edit. A score
    /// whose notes differ, here from another seed, is still handed over, its sounding notes ended.
    #[test]
    fn an_edit_of_a_sound_alone_leaves_the_notes_sounding() {
        let document = wizard_song();
        let routes = routes(&document);
        let score = |seed: i64| {
            PlayableSong::new(document.setlist(), document.song(), &routes, Some(seed))
                .expect("the song renders")
        };
        let mut player = Player::new(score(TEST_SEED), LEAD);
        let start = player.play_scene(&mut NoSender, 0.0, FIRST);
        let into_the_scene = 1.0;
        let now = start + into_the_scene;
        player.tick(&mut NoSender, now);
        let edit = |score: PlayableSong| PlayableSongUpdate {
            score,
            responsiveness: LiveResponsivenessWords::ASAP,
            scene_map: &Some,
            track_map: &|track: TrackId| Some(track),
        };
        let mut sound_edit = EndingSender::default();
        player.update_score(&mut sound_edit, now, edit(score(TEST_SEED)));
        assert_eq!((sound_edit.forgets, sound_edit.note_offs), (0, 0));
        let mut notes_edit = EndingSender::default();
        player.update_score(&mut notes_edit, now, edit(score(TEST_SEED + 1)));
        assert!(notes_edit.forgets > 0);
    }
}
