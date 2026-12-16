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
use llamatron_engine::realizer::grid::ExportedSong;
use llamatron_engine::realizer::SongRealizer;
use llamatron_engine::registers::DrawPlaces;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::FollowActionWords;
use llamatron_model::objects::clip;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::scene::{self, Scene};
use llamatron_model::objects::setlist::{self, Setlist};
use llamatron_model::objects::song::{self, Song};

#[cfg(test)]
use crate::constants::spec;
use crate::realtime::row_clock::RowClock;
use crate::realtime::timeline::{
    clip_timeline, clock_of, ClipTag, ScenePlace, TimelineEvent, TrackOutput, NOTE_OFF, NOTE_ON,
    PROGRAM_CHANGE,
};

/// A whole note's seconds at the tempo a song plays at until it says, 120 quarter notes a minute.
const WHOLE_NOTE_SECONDS_AT_FIRST_TEMPO: f64 = 2.0;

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
    clip_seconds: HashMap<(usize, usize, TrackId), f64>,
    bar: f64,
    routes: Vec<(TrackId, TrackOutput)>,
    /// Each scene's moments a draw drew, in seconds from the scene's start, with where every draw then stood.
    draw_lights: Vec<Vec<(f64, DrawPlaces)>>,
    /// What a clip does when it ends where it says nothing: the set's default.
    default_action: String,
}

impl PlayableSong {
    /// Where every draw stood a number of seconds into a scene: the slot each last took its value from, none before the
    /// scene's first draw.
    pub(crate) fn draw_places_at(&self, scene: usize, seconds: f64) -> Option<DrawPlaces> {
        let moments = self.draw_lights.get(scene)?;
        let found = moments.partition_point(|(time, _)| *time <= seconds);
        found.checked_sub(1).map(|place| moments[place].1)
    }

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
            clip_seconds: HashMap::new(),
            bar: song.get(&song::TIME_SIGNATURE).bar_length().to_float(),
            routes: routes.to_vec(),
            draw_lights: Vec::new(),
            default_action: setlist.get(&setlist::DEFAULT_FOLLOW_ACTION).word().to_string(),
        };
        let mut song_start = 0.0;
        for (index, scene) in song.scenes().iter().enumerate() {
            score.launches_together.push(scene.get(&scene::LAUNCH_TOGETHER));
            score.scene_starts.push(song_start);
            score.rows.push(Vec::new());
            score.draw_lights.push(Vec::new());
            score.read_clip_slots(index, scene, &realizer);
            let scene_start = score.read_rows(index, &grid, &realizer)?;
            score.scene_seconds.push(scene_start);
            song_start += scene_start;
        }
        Ok(score)
    }

    /// Read how each track's clip slot in a scene plays: whether it loops, its follow action, from the set's default
    /// where it has none, and how many times it repeats; an empty slot is done when its scene is done and counts as With
    /// Scene, so the track below starts as the export has it start.
    fn read_clip_slots(&mut self, index: usize, scene: &Scene, realizer: &SongRealizer<'_>) {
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
        }
    }

    /// Read a scene's rows: each row's start and clock, each clip's length, the moments a draw drew, and the events of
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
            let clock = clock_of(grid, row);
            let row_seconds = clock.seconds_at_exact(row.length()?);
            let row_place = self.rows[index].len();
            for (time, places) in realizer.draw_moments(place)? {
                self.draw_lights[index].push((scene_start + clock.seconds_at_exact(time), places));
            }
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
                let Some((_, route)) = self.routes.iter().find(|(track, _)| *track == column.id)
                else {
                    continue;
                };
                if column.mute {
                    continue;
                }
                let tag = ClipTag { scene: index, track: column.id, play: 0 };
                // Each row's events are put in time order within the row, and the rows follow one another, so that a
                // clip's events are in time order across every repeat of its scene.
                let place =
                    ScenePlace { start: Rational::ZERO, seconds: scene_start, clock: &clock };
                let mut events = clip_timeline(clip, route, &tag, &place)?;
                events.sort_by_key(in_time_order);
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

    /// A clip's events as a replay plays them, leaving out those before its after and the note offs of notes that
    /// started before it, for a clip whose notes change while it plays.
    pub(crate) fn events_from(
        &self,
        scene: usize,
        track: TrackId,
        replay: Replay<'_>,
    ) -> Vec<TimelineEvent> {
        let Replay { start, tag, after } = replay;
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
                }
                continue;
            }
            if event.kind == NOTE_OFF && started_before.contains(&key) {
                started_before.retain(|held| *held != key);
                continue;
            }
            let mut moved = event.clone();
            moved.seconds = seconds;
            moved.tag = tag.clone();
            events.push(moved);
        }
        events
    }

    /// The scene's row playing at a moment counted from the scene's start, and its place among the scene's rows.
    pub(crate) fn row_at(&self, scene: usize, elapsed: f64) -> (usize, &PlayableSceneRepeat) {
        let rows = &self.rows[scene];
        let place = rows.iter().rposition(|row| row.start <= elapsed).unwrap_or(0);
        (place, &rows[place])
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

    /// When a clip next starts a pass of its pattern, in seconds from its scene's start, at or after a moment, or None for a
    /// slot with no clip.
    pub(crate) fn next_pass_start(
        &self,
        scene: usize,
        track: TrackId,
        elapsed: f64,
    ) -> Option<f64> {
        let ClipPosition { row, seconds: clip_seconds } =
            self.clip_position(scene, track, elapsed)?;
        let pass_seconds = match self.repeats.get(&(scene, track)).copied().flatten() {
            Some(repeat) if repeat != 0 => clip_seconds / repeat as f64,
            _ => clip_seconds,
        };
        let passes = ((elapsed - row.start).max(0.0) / pass_seconds - PASS_TOLERANCE).ceil();
        Some((row.start + passes * pass_seconds).min(row.start + row.seconds))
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

    /// How long a bar of the song's time signature lasts in seconds at a moment of a scene, at that moment's tempo.
    pub(crate) fn bar_seconds(&self, scene: usize, elapsed: f64) -> f64 {
        self.bar * self.seconds_per_whole(scene, elapsed)
    }

    /// How long a whole note lasts at a moment of a scene, in seconds.
    pub(crate) fn seconds_per_whole(&self, scene: usize, elapsed: f64) -> f64 {
        if self.rows[scene].is_empty() {
            return WHOLE_NOTE_SECONDS_AT_FIRST_TEMPO;
        }
        let (_, row) = self.row_at(scene, elapsed);
        row.clock.seconds_per_whole_at(elapsed - row.start)
    }

    /// How far into a clip's play a moment counted from the scene's start is, in seconds, for the clip's bar on Arrange:
    /// a looping clip starting over each time it ends; None for a slot with no clip.
    pub(crate) fn clip_elapsed(&self, scene: usize, track: TrackId, elapsed: f64) -> Option<f64> {
        let ClipPosition { row, seconds: clip_seconds } =
            self.clip_position(scene, track, elapsed)?;
        let into_row = (elapsed - row.start).max(0.0);
        if self.loops(scene, track) {
            return Some(into_row.rem_euclid(clip_seconds));
        }
        Some(into_row.min(clip_seconds))
    }

    /// How many of a clip's repeats are still to play at a moment counted from the scene's start, or None for a clip that
    /// loops or has none.
    pub(crate) fn repeats_left(&self, scene: usize, track: TrackId, elapsed: f64) -> Option<i64> {
        let repeat = self.repeats.get(&(scene, track)).copied().flatten()?;
        let ClipPosition { row, seconds: clip_seconds } =
            self.clip_position(scene, track, elapsed)?;
        let played = ((elapsed - row.start) / (clip_seconds / repeat as f64)).floor() as i64;
        Some((repeat - played).max(0))
    }
}

/// Where an event goes in a clip's time order: by its time, and at one time a note's end and a program change before
/// anything else, so that a note ending and the next starting at one time never overlap.
fn in_time_order(event: &TimelineEvent) -> (Rational, i64) {
    let goes_first = event.kind == NOTE_OFF || event.kind == PROGRAM_CHANGE;
    (event.whole, if goes_first { 0 } else { 1 })
}

#[cfg(test)]
mod tests {
    use llamatron_document::testing::sets::read_set;

    use super::*;

    /// Each step that draws lights the slot it took, from the step's time on, and nothing is lit before the first draw.
    #[test]
    fn draw_places_follow_each_step_that_draws() {
        let setlist = read_set("pages/one_draw_stepping.yml");
        let song = setlist.song(spec::SONG).expect("the song");
        let score = PlayableSong::new(&setlist, song, &[], None).expect("the song renders");
        let first_draw = 0;
        // At 120 a minute a sixteenth lasts 0.125 s, so the middle of the third step is 0.3125 s in.
        let third_step_middle = 0.3125;
        let third_slot = 2;
        let at =
            |seconds: f64| score.draw_places_at(0, seconds).and_then(|places| places[first_draw]);
        assert_eq!(at(third_step_middle), Some(third_slot));
        assert_eq!(score.draw_places_at(0, -1.0), None);
    }
}
