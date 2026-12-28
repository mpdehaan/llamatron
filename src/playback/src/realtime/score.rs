// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The score: a song rendered for real-time playback, each clip's events
//! counted from its scene's start, with what the song says about launching: how long each scene lasts, which clips loop,
//! each clip's follow action and whether each scene launches together. A scene that repeats is written out once a repeat
//! by the render, and the score keeps those rows together as one scene, so that launching a scene plays all of its
//! repeats. It is read once from the song as it is when something is launched, so the player asks the set nothing while it
//! runs.

use std::collections::HashMap;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_engine::error::Rendered;
use llamatron_engine::pattern_plays::{PatternPlays, PlayingPlace};
use llamatron_engine::realizer::grid::ExportedSong;
use llamatron_engine::realizer::SongRealizer;
use llamatron_engine::row_clock::RowClock;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::FollowActionWords;
use llamatron_model::objects::clip;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::scene::{self, Scene};
use llamatron_model::objects::setlist::{self, Setlist};
use llamatron_model::objects::song::{self, Song};

use crate::realtime::timeline::{
    clip_timeline, ClipTag, ScenePlace, TimelineEvent, TrackOutput, NOTE_OFF, NOTE_ON,
};
use crate::shared_instrument::instrument_gains;

/// How close to a pass's start a moment may be and still count as that start, against rounding in the seconds.
const PASS_TOLERANCE: f64 = 1e-9;
const FIRST_ROW: usize = 0;

/// One written-out repeat of a scene: when it starts within the scene in seconds, how long it lasts, and its clock.
#[derive(Clone, Debug)]
pub(crate) struct PlayableSceneRepeat {
    pub(crate) start: f64,
    pub(crate) seconds: f64,
    pub(crate) clock: RowClock,
}

/// Where a track's clip stands in its scene at a moment: the scene's row playing then, and how long the clip lasts in
/// it, in seconds.
pub(crate) struct ClipPosition<'r> {
    pub(crate) row: &'r PlayableSceneRepeat,
    pub(crate) seconds: f64,
}

/// A clip's events played again from a moment: the moment, in seconds, the tag they carry, and the moment before
/// which they are left out.
#[derive(Clone, Copy)]
pub(crate) struct Replay<'t> {
    pub(crate) start: f64,
    pub(crate) tag: &'t ClipTag,
    pub(crate) after: f64,
}

/// How far a scene has played: the seconds since it started, or since it started over, and how many it lasts.
#[derive(Clone, Copy, Debug)]
pub struct SceneProgress {
    elapsed: f64,
    seconds: f64,
}

impl SceneProgress {
    /// The share of its length that has played, from 0 to 1.
    pub fn share(self) -> f64 {
        self.elapsed / self.seconds
    }

    /// The seconds left of it.
    pub fn seconds_left(self) -> f64 {
        self.seconds - self.elapsed
    }
}

/// What the player knows about a song: each scene's length and launch settings, and each clip's events from its
/// scene's start.
pub struct PlayableSong {
    tracks: Vec<TrackId>,
    scene_seconds: Vec<f64>,
    scene_starts: Vec<f64>,
    rows: Vec<Vec<PlayableSceneRepeat>>,
    events: HashMap<(usize, TrackId), Vec<TimelineEvent>>,
    loops: HashMap<(usize, TrackId), bool>,
    follow_actions: HashMap<(usize, TrackId), String>,
    launches_together: Vec<bool>,
    repeats: HashMap<(usize, TrackId), Option<i64>>,
    /// How long a pass of each clip's patterns lasts, in whole notes.
    passes: HashMap<(usize, TrackId), f64>,
    clip_seconds: HashMap<(usize, usize, TrackId), f64>,
    /// Where each pattern played in each row's clip, and the steps it played.
    plays: HashMap<(usize, usize, TrackId), PatternPlays>,
    bar: f64,
    routes: Vec<(TrackId, TrackOutput)>,
    /// What a clip does when it ends where it says nothing: the set's default.
    default_action: String,
}

impl PlayableSong {
    /// A song rendered and read into the score; a track with no route has no events, since it has nothing to play through.
    pub fn new(
        setlist: &Setlist,
        song: &Song,
        routes: &[(TrackId, TrackOutput)],
        seed: Option<i64>,
    ) -> Rendered<PlayableSong> {
        let realizer = SongRealizer::new(setlist, song, seed).looping_scenes_go_round();
        let grid = realizer.render()?;
        let tracks: Vec<TrackId> = song.track_ids();
        let mut score = PlayableSong {
            tracks,
            scene_seconds: Vec::new(),
            scene_starts: Vec::new(),
            rows: Vec::new(),
            events: HashMap::new(),
            loops: HashMap::new(),
            follow_actions: HashMap::new(),
            launches_together: Vec::new(),
            repeats: HashMap::new(),
            passes: HashMap::new(),
            clip_seconds: HashMap::new(),
            plays: HashMap::new(),
            bar: song.get(&song::TIME_SIGNATURE).bar_length().to_float(),
            routes: routes.to_vec(),
            default_action: setlist.get(&setlist::DEFAULT_FOLLOW_ACTION).word().to_string(),
        };
        let mut song_start = 0.0;
        for (index, scene) in song.scenes().iter().enumerate() {
            score.launches_together.push(scene.get(&scene::LAUNCH_TOGETHER));
            score.scene_starts.push(song_start);
            score.rows.push(Vec::new());
            score.read_clip_slots(index, scene, &realizer)?;
            let scene_start = score.read_rows(index, &grid, &realizer)?;
            score.scene_seconds.push(scene_start);
            song_start += scene_start;
        }
        Ok(score)
    }

    /// Read how each track's clip slot in a scene plays: whether it loops, its follow action, from the set's default
    /// where it has none, how many times it repeats and how long a pass of its patterns lasts; an empty slot is done when
    /// its scene is done and counts as With Scene, so the track below starts as the export has it start.
    fn read_clip_slots(
        &mut self,
        index: usize,
        scene: &Scene,
        realizer: &SongRealizer<'_>,
    ) -> Rendered<()> {
        for track in self.tracks.clone() {
            let key = (index, track);
            self.events.insert(key, Vec::new());
            let clip_slot = scene.clip_slot(track);
            self.loops.insert(key, clip_slot.is_some() && realizer.loops_through(index, track));
            let Some(clip_slot) = clip_slot else {
                // An empty slot is done when its scene is done and counts as With Scene, so the track below starts as
                // the export has it start.
                self.follow_actions.insert(key, FollowActionWords::WITH_SCENE.to_string());
                self.repeats.insert(key, None);
                continue;
            };
            let action =
                clip_slot.own(&clip::FOLLOW_ACTION).map(|action| action.word().to_string());
            let action = action.unwrap_or_else(|| self.default_action.clone());
            self.follow_actions.insert(key, action);
            let repeats = (!clip_slot.get(&clip::LOOP)).then(|| clip_slot.get(&clip::REPEAT));
            self.repeats.insert(key, repeats);
            self.passes.insert(key, realizer.pass_length(clip_slot)?.to_float());
        }
        Ok(())
    }

    /// Read a scene's rows: each row's start and clock, each clip's length and the patterns it played, and the events of
    /// every routed, unmuted track; the scene's length in seconds, or why it could not be played.
    fn read_rows(
        &mut self,
        index: usize,
        grid: &ExportedSong,
        realizer: &SongRealizer<'_>,
    ) -> Rendered<f64> {
        let mut scene_start = 0.0;
        for place in realizer.rows_of_scene(index) {
            let row = &grid.rows[place];
            let clock = RowClock::of(grid, row);
            let row_seconds = clock.seconds_at_exact(row.length()?);
            let row_place = self.rows[index].len();
            self.rows[index].push(PlayableSceneRepeat {
                start: scene_start,
                seconds: row_seconds,
                clock: clock.clone(),
            });
            for column in &grid.columns {
                let Some(clip) = row.clip_of(column.id) else {
                    continue;
                };
                self.clip_seconds.insert(
                    (index, row_place, column.id),
                    clock.seconds_at_exact(clip.total_length()?),
                );
                self.plays.insert((index, row_place, column.id), clip.plays.clone());
                let Some((_, route)) = self.routes.iter().find(|(track, _)| *track == column.id)
                else {
                    continue;
                };
                if column.mute {
                    continue;
                }
                // Each row's events are put in time order within the row, and the rows follow one another, so that a
                // clip's events are in time order across every repeat of its scene.
                let place = ScenePlace {
                    index,
                    start: Rational::ZERO,
                    seconds: scene_start,
                    clock: &clock,
                    gains: &instrument_gains(grid, row, &self.routes, column.id)?,
                };
                let mut events = clip_timeline(clip, column, route, &place)?;
                events.sort_by_key(TimelineEvent::sort_key);
                self.events.entry((index, column.id)).or_default().extend(events);
            }
            scene_start += row_seconds;
        }
        Ok(scene_start)
    }

    /// The routes the score was made for.
    pub(crate) fn routes(&self) -> &[(TrackId, TrackOutput)] {
        &self.routes
    }

    pub(crate) fn tracks(&self) -> &[TrackId] {
        &self.tracks
    }

    pub fn scene_count(&self) -> usize {
        self.scene_seconds.len()
    }

    /// How long a scene lasts, all of its repeats together, in seconds.
    pub(crate) fn scene_seconds(&self, scene: usize) -> f64 {
        self.scene_seconds[scene]
    }

    /// When a scene starts when the song plays from the top, in seconds.
    pub(crate) fn scene_start(&self, scene: usize) -> f64 {
        self.scene_starts[scene]
    }

    /// How long the whole song lasts, in seconds.
    pub fn song_seconds(&self) -> f64 {
        self.scene_seconds.iter().sum()
    }

    /// Whether a start reaching any clip of a scene launches the whole scene.
    pub(crate) fn launches_together(&self, scene: usize) -> bool {
        self.launches_together[scene]
    }

    /// What a clip sends down when its scene is done.
    pub(crate) fn follow_action(&self, scene: usize, track: TrackId) -> &str {
        self.follow_actions
            .get(&(scene, track))
            .map_or(FollowActionWords::WITH_SCENE, String::as_str)
    }

    /// Whether a clip loops for as long as its scene lasts.
    pub(crate) fn loops(&self, scene: usize, track: TrackId) -> bool {
        self.loops.get(&(scene, track)) == Some(&true)
    }

    /// When a clip's own repeats end, in seconds from its scene's start, on the scene's first play, or None for a looping
    /// clip or an empty slot.
    pub(crate) fn clip_end(&self, scene: usize, track: TrackId) -> Option<f64> {
        if self.loops(scene, track) {
            return None;
        }
        self.clip_seconds.get(&(scene, FIRST_ROW, track)).copied()
    }

    /// A clip's events in time order, counted from its scene's start, tagged with play 0.
    pub(crate) fn clip_events(&self, scene: usize, track: TrackId) -> &[TimelineEvent] {
        self.events.get(&(scene, track)).map_or(&[], Vec::as_slice)
    }

    /// Whether a scene's clip on a track plays as another score's did: the same events in a scene of the same length,
    /// as after an edit of a sound alone.
    pub(crate) fn plays_alike(
        &self,
        old: &PlayableSong,
        (old_scene, old_track): (usize, TrackId),
        (scene, track): (usize, TrackId),
    ) -> bool {
        self.scene_seconds(scene) == old.scene_seconds(old_scene)
            && self.clip_events(scene, track) == old.clip_events(old_scene, old_track)
    }

    /// A clip's events as a replay plays them, for a clip whose notes change while it plays: at its after the program and
    /// the value of each controller sent last before it, such as a fade's gain and the tempo, then the events from it on,
    /// without the note offs of notes that started before it.
    pub(crate) fn events_from(
        &self,
        scene: usize,
        track: TrackId,
        replay: Replay<'_>,
    ) -> Vec<TimelineEvent> {
        let Replay { start, tag, after } = replay;
        let moved_to = |event: &TimelineEvent, seconds: f64| TimelineEvent {
            seconds,
            tag: tag.clone(),
            ..event.clone()
        };
        let mut values: Vec<TimelineEvent> = Vec::new();
        let mut events = Vec::new();
        let mut started_before: Vec<(String, i64, i64)> = Vec::new();
        for event in self.clip_events(scene, track) {
            let seconds = start + event.seconds;
            let key = (event.port.clone(), event.channel, event.number);
            if seconds < after {
                if event.kind == NOTE_ON {
                    started_before.push(key);
                } else if event.kind == NOTE_OFF {
                    started_before.retain(|held| *held != key);
                } else if event.sets_a_value() {
                    values.retain(|value| !value.sets_the_same(event));
                    values.push(moved_to(event, after));
                }
                continue;
            }
            if event.kind == NOTE_OFF && started_before.contains(&key) {
                started_before.retain(|held| *held != key);
                continue;
            }
            events.push(moved_to(event, seconds));
        }
        values.extend(events);
        values
    }

    /// The scene's row playing at a moment counted from the scene's start, and its place among the scene's rows.
    pub(crate) fn row_at(&self, scene: usize, elapsed: f64) -> (usize, &PlayableSceneRepeat) {
        let rows = &self.rows[scene];
        let place = rows.iter().rposition(|row| row.start <= elapsed).unwrap_or(0);
        (place, &rows[place])
    }

    /// The tempo a scene plays at, at a moment counted from its start, in quarter notes a minute; none for a scene with no
    /// rows.
    pub(crate) fn tempo_at(&self, scene: usize, elapsed: f64) -> Option<f64> {
        if self.rows[scene].is_empty() {
            return None;
        }
        let (_, row) = self.row_at(scene, elapsed);
        Some(row.clock.tempo_at(elapsed - row.start))
    }

    /// Where a track's clip stands in its scene at a moment counted from the scene's start: the scene's row playing then
    /// and how long the clip lasts in it; none for a scene with no rows, a slot with no clip or a clip of no length.
    pub(crate) fn clip_position(
        &self,
        scene: usize,
        track: TrackId,
        elapsed: f64,
    ) -> Option<ClipPosition<'_>> {
        if self.rows[scene].is_empty() {
            return None;
        }
        let (place, row) = self.row_at(scene, elapsed);
        let seconds = *self.clip_seconds.get(&(scene, place, track))?;
        (seconds != 0.0).then_some(ClipPosition { row, seconds })
    }

    /// How long a pass of a clip's patterns lasts, in whole notes; none for an empty slot or patterns of no length.
    fn pass(&self, scene: usize, track: TrackId) -> Option<f64> {
        self.passes.get(&(scene, track)).copied().filter(|pass| *pass > 0.0)
    }

    /// When a clip next starts a pass of its patterns, in seconds from its scene's start, at or after a moment, through
    /// its row's tempos, a looping clip's and a clip's the draws cut short as any other's; the row's end where its
    /// patterns have no length; None for a slot with no clip.
    pub(crate) fn next_pass_start(
        &self,
        scene: usize,
        track: TrackId,
        elapsed: f64,
    ) -> Option<f64> {
        let ClipPosition { row, .. } = self.clip_position(scene, track, elapsed)?;
        let row_end = row.start + row.seconds;
        let Some(pass) = self.pass(scene, track) else { return Some(row_end) };
        let into_row = row.clock.whole_at((elapsed - row.start).max(0.0));
        let passes = (into_row / pass - PASS_TOLERANCE).ceil();
        Some((row.start + row.clock.seconds_at(passes * pass)).min(row_end))
    }

    /// How far into a scene a moment is in whole notes, each of its rows at its own tempo, so that a moment keeps its place
    /// in the music when the tempo changes.
    pub(crate) fn whole_at(&self, scene: usize, elapsed: f64) -> f64 {
        let rows = &self.rows[scene];
        let mut whole = 0.0;
        for (place, row) in rows.iter().enumerate() {
            if elapsed <= row.start + row.seconds || place == rows.len() - 1 {
                return whole + row.clock.whole_at((elapsed - row.start).max(0.0));
            }
            whole += row.clock.whole_at(row.seconds);
        }
        whole
    }

    /// The moment in seconds from a scene's start that is so many whole notes into it.
    pub(crate) fn seconds_at(&self, scene: usize, whole: f64) -> f64 {
        let rows = &self.rows[scene];
        let mut counted = 0.0;
        for (place, row) in rows.iter().enumerate() {
            let row_whole = row.clock.whole_at(row.seconds);
            if whole <= counted + row_whole || place == rows.len() - 1 {
                return row.start + row.clock.seconds_at(whole - counted);
            }
            counted += row_whole;
        }
        0.0
    }

    /// When the bar of the song's time signature after a moment of a scene starts, both in seconds from the scene's
    /// start, through its tempos.
    pub(crate) fn next_bar_start(&self, scene: usize, elapsed: f64) -> f64 {
        let bars = (self.whole_at(scene, elapsed) / self.bar).floor() + 1.0;
        self.seconds_at(scene, bars * self.bar)
    }

    /// How many seconds before its moment a track's route sends an event.
    pub(crate) fn early(&self, track: TrackId) -> f64 {
        self.routes
            .iter()
            .find(|(routed, _)| *routed == track)
            .map_or(0.0, |(_, route)| route.early)
    }

    /// The most seconds before its moment any track's route sends an event.
    pub(crate) fn earliest(&self) -> f64 {
        self.routes.iter().map(|(_, route)| route.early).fold(0.0, f64::max)
    }

    /// How far into a clip's play a moment counted from the scene's start is, in seconds: a looping clip starting over
    /// each time it ends; None for a slot with no clip.
    pub(crate) fn clip_elapsed(&self, scene: usize, track: TrackId, elapsed: f64) -> Option<f64> {
        let ClipPosition { row, seconds: clip_seconds } =
            self.clip_position(scene, track, elapsed)?;
        let into_row = (elapsed - row.start).max(0.0);
        if self.loops(scene, track) {
            return Some(into_row.rem_euclid(clip_seconds));
        }
        Some(into_row.min(clip_seconds))
    }

    /// How far through its length a clip is at a moment counted from its scene's start, a share from 0 to 1, for its
    /// play head on Arrange; None for a slot with no clip.
    pub(crate) fn clip_progress(&self, scene: usize, track: TrackId, elapsed: f64) -> Option<f64> {
        let ClipPosition { seconds, .. } = self.clip_position(scene, track, elapsed)?;
        Some(self.clip_elapsed(scene, track, elapsed)? / seconds)
    }

    /// How far through its length a scene is at a moment counted from its start, for its play head on Arrange and the
    /// time left in its header, starting over where it plays on past its end; None for a scene of no length.
    pub(crate) fn scene_progress(&self, scene: usize, elapsed: f64) -> Option<SceneProgress> {
        let seconds = self.scene_seconds(scene);
        (seconds > 0.0).then(|| SceneProgress { elapsed: elapsed.rem_euclid(seconds), seconds })
    }

    /// How far into a clip's play a moment counted from the scene's start is, in whole notes through its row's tempos;
    /// None for a slot with no clip.
    pub(crate) fn clip_wholes(&self, scene: usize, track: TrackId, elapsed: f64) -> Option<f64> {
        let seconds = self.clip_elapsed(scene, track, elapsed)?;
        let (_, row) = self.row_at(scene, elapsed);
        Some(row.clock.whole_at(seconds))
    }

    /// Where a pattern plays in a clip at a moment counted from the scene's start, at the step the render played then,
    /// for the pattern editor's play head; None where the clip plays another pattern then, or the slot has no clip.
    pub(crate) fn pattern_place(
        &self,
        (scene, track): (usize, TrackId),
        elapsed: f64,
        pattern: &str,
    ) -> Option<PlayingPlace> {
        let wholes = self.clip_wholes(scene, track, elapsed)?;
        let (row, _) = self.row_at(scene, elapsed);
        self.plays.get(&(scene, row, track))?.place(pattern, wholes)
    }
}

#[cfg(test)]
mod tests {
    use llamatron_document::testing::fixtures::empty_set;
    use llamatron_document::Document;
    use llamatron_engine::realizer::TEST_SEED;
    use llamatron_model::addresses::addressed::SettingRows as _;
    use llamatron_model::addresses::{ClipRef, SceneRef};
    use llamatron_model::fields::field_edits::FieldEdit;

    use super::*;
    use crate::realtime::transport::routes;

    /// The new set's one scene, whose main track's clip plays a pattern of one bar, a note on each beat.
    const SCENE: usize = 0;
    /// A moment half a bar into the scene, at the new set's 120 quarter notes a minute.
    const HALF_A_BAR: f64 = 1.0;
    /// The repeats the looping clip is given, so that its scene lasts four of its passes.
    const REPEATS: i64 = 4;
    /// The ramp the scene is given: to 240 quarter notes a minute over its one bar.
    const RAMP_END: i64 = 240;
    const RAMP_BARS: i64 = 1;

    /// The new set's main track.
    fn main_track(document: &Document) -> TrackId {
        document.song().track_ids()[0]
    }

    /// The score of the document's song, played through its tracks' routes.
    fn score_of(document: &Document) -> PlayableSong {
        let score = PlayableSong::new(
            document.setlist(),
            document.song(),
            &routes(document),
            Some(TEST_SEED),
        );
        score.expect("the song renders")
    }

    /// Clip restart on a looping clip waits for its patterns' next pass, not for its scene's end: the new set's clip,
    /// looping over a scene four of its passes long, restarts a bar in.
    #[test]
    fn a_looping_clip_restarts_at_its_patterns_next_pass() {
        let mut document = empty_set();
        let track = main_track(&document);
        let clip = ClipRef { scene: SCENE, track };
        let edited = document.change_whole_set(|edited, _| {
            clip.edit(edited, clip::REPEAT.id(), FieldEdit::Type(&REPEATS.to_string()))?;
            clip.edit(edited, clip::LOOP.id(), FieldEdit::Flip)
        });
        edited.expect("the clip takes the edits");
        let score = score_of(&document);
        let bar = score.next_bar_start(SCENE, 0.0);
        assert!(score.loops(SCENE, track), "the clip loops");
        assert!(score.scene_seconds(SCENE) > bar, "the scene lasts longer than a pass");
        assert_eq!(score.next_pass_start(SCENE, track, HALF_A_BAR), Some(bar));
    }

    /// The pattern editor's lit step follows a tempo ramp: in a scene ramping to twice its tempo over its bar, the clip's
    /// place in whole notes when each note starts names that note's step.
    #[test]
    fn the_lit_step_follows_a_tempo_ramp() {
        let mut document = empty_set();
        let track = main_track(&document);
        let scene = SceneRef { index: SCENE };
        let edited = document.change_whole_set(|edited, _| {
            scene.edit(edited, scene::TEMPO_IN.end.id(), FieldEdit::Type(&RAMP_END.to_string()))?;
            scene.edit(edited, scene::TEMPO_IN.over.id(), FieldEdit::Type(&RAMP_BARS.to_string()))
        });
        edited.expect("the scene takes the ramp");
        let score = score_of(&document);
        let without_ramp = score_of(&empty_set()).scene_seconds(SCENE);
        assert!(score.scene_seconds(SCENE) < without_ramp, "the ramp quickens the bar");
        let step_size = document.setlist().get(&setlist::STEP_SIZE).to_float();
        let starts = score.clip_events(SCENE, track).iter().filter(|event| event.kind == NOTE_ON);
        let mut heard = 0;
        for start in starts {
            let wholes = score.clip_wholes(SCENE, track, start.seconds).expect("the clip plays");
            let lit = (wholes / step_size + PASS_TOLERANCE).floor();
            assert_eq!(lit, (start.whole.to_float() / step_size).round(), "at {}", start.seconds);
            heard += 1;
        }
        assert!(heard > 1, "the clip plays its notes");
    }
}
