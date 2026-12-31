// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Realizer, which plays a song into clips: every
//! scene in order, a scene that repeats written out once for each repeat, each track's clip in it played, and a scene's
//! length worked out without playing, as its longest clip that does not loop.

pub mod chords_under;
pub(crate) mod draws;
pub mod estimates;
pub(crate) mod generator_steps;
pub mod grid;
pub(crate) mod launches;
pub mod lengths;
pub mod played_bars;
pub mod scene_notes;
pub mod tempo;

use std::cell::RefCell;
use std::rc::Rc;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::{MersenneTwister, Rational, Seed};
use llamatron_model::constants::problem_keys;
use llamatron_model::file::constants::file_format::{ClipSlotWords, GeneratorKind};
use llamatron_model::objects::groove::choice::GrooveChoice;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::{Instrument, GM_SOUND, KEYSWITCH_LEAD};
use llamatron_model::objects::pattern::{DEFAULT_STEP_SIZE, STEP_SIZE};
use llamatron_model::objects::scene::{self, Scene};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::{self, Song};
use llamatron_model::objects::track::{self, Track};
use llamatron_model::values::time_signature::TimeSignature;
use llamatron_strings::marks::MSG_CIRCLE_ARROW;
use llamatron_strings::text::fill;
use llamatron_strings::{errors, messages};
use llamatron_synthesis::synth::oscillators::NotePlacer;

use crate::chord_source::ChordSource;
use crate::clip::{Clip, ClipTiming, FinishedClip, Glides};
use crate::clip_player::ClipSlotPlayer;
use crate::error::{refused, RenderError, Rendered};
use crate::generators::accompaniment::guitar::strum_values;
use crate::generators::timing::{MovingRow, NudgePlan};
use crate::grab_source::GrabSource;
use crate::groove::{groove_for, GrooveOffsets};
use crate::realizer::draws::{song_draws, takes_draws, REGISTER_SEED_OFFSET};
use crate::realizer::grid::{ExportedScene, ExportedSong, ExportedTrack};
use crate::realizer::launches::RoundStart;
use crate::realizer::tempo::own_tempo;
use crate::registers::{DrawAccess, DrawSlots};
use crate::render_cache::{ClipCache, DrawCache, PatternCache};
use crate::song_events::Keyswitches;
use crate::timing::StrumPlan;
use crate::units::milliseconds_as_whole_notes;

/// One play of a scene: where it stands among the plays of every scene, with the name and scale it plays with.
pub(crate) struct SceneRepeat<'a> {
    /// The play's place among every scene's plays, counted from 1.
    pub(crate) number: i64,
    /// The scene's place among the song's scenes, counted from 1.
    place: usize,
    pub(crate) name: String,
    pub(crate) scale_name: Option<String>,
    /// The tempo it plays at where it changes the song's, or None where it plays at the song's.
    pub(crate) tempo: Option<Rational>,
    pub(crate) scene: &'a Scene,
    pub(crate) first_play: bool,
}

impl SceneRepeat<'_> {
    /// Every scene of a song in order, a scene that repeats written out once for each repeat, a repeat's name with its number.
    pub(crate) fn write_out(song: &Song) -> Vec<SceneRepeat<'_>> {
        let mut written = Vec::new();
        for (index, scene) in song.scenes().iter().enumerate() {
            let scale_name = scene.scale_in(song);
            let repeat = scene.get(&scene::REPEAT);
            for play in 0..repeat {
                let mut name = song.scene_own_name(index);
                if repeat > 1 {
                    name = format!("{name} {}", play + 1);
                }
                written.push(SceneRepeat {
                    number: written.len() as i64 + 1,
                    place: index + 1,
                    name,
                    scale_name: scale_name.clone(),
                    tempo: own_tempo(scene, song),
                    scene,
                    first_play: play == 0,
                });
            }
        }
        written
    }

    /// The scene's place among the song's scenes, counted from 0.
    fn index(&self) -> usize {
        self.place - 1
    }

    /// How error messages name it, like "scene 3 (verse)".
    pub(crate) fn describe(&self) -> String {
        self.scene.to_words(messages::MSG_USE_SCENE, self.place, &self.name)
    }
}

/// A circle of tracks as a refusal shows it: each waiting on the next, round to the first again, each by its name.
fn circle_text(song: &Song, waiting: &[TrackId], first: TrackId) -> String {
    let circle = waiting.iter().chain([&first]).map(|track| song.track_name(*track));
    circle.collect::<Vec<String>>().join(MSG_CIRCLE_ARROW)
}

pub struct SongRealizer<'a> {
    setlist: &'a Setlist,
    song: &'a Song,
    // The song's time signature, read once: a render's set does not change under it.
    time_signature: TimeSignature,
    seed: Option<i64>,
    scenes: Vec<SceneRepeat<'a>>,
    // Each finished clip, played once, since another clip can ask for it (one that follows its chords), and what other clips
    // ask of it.
    clip_cache: ClipCache,
    pattern_cache: Rc<PatternCache>,
    // The clips being made that wait on another's chords, so that tracks that follow each other in a circle are refused.
    following: RefCell<Vec<(i64, TrackId)>>,
    // The tracks whose clips wait on another's notes to grab, so that tracks that grab from each other in a circle are refused.
    grabbing: RefCell<Vec<TrackId>>,
    // The song's draws, AD first, whether any holds a value, and whether playing can take one at all.
    draws: Rc<Vec<DrawSlots>>,
    uses_draws: bool,
    changes_registers: bool,
    // What the draws' values are through each written scene, and what working them out played.
    draw_cache: DrawCache,
    /// Whether a scene in which every clip loops lasts as long as its longest clip played once and goes round, as real-time
    /// playback and a scene's page show, rather than being refused as an export refuses it.
    looping_scenes_go_round: bool,
    /// Where a scene starts that plays as a later round of itself; none where every scene plays as it is launched.
    round_start: Option<RoundStart>,
}

/// A clip by where it is: the written-out scene and the track that plays it.
#[derive(Clone, Copy)]
pub(crate) struct ClipLocation<'s, 'a> {
    pub(crate) scene: &'s SceneRepeat<'a>,
    pub(crate) track: TrackId,
}

/// What a strum's seed adds, so that its loose timing draws apart from everything else, and how many seeds a render picks from.
const STRUM_SEED_OFFSET: i128 = 977;

const STRUM_SEEDS: i128 = 1_000_000;

/// The fixed seeds a check plays a song from, so that its random parts make the same take on every run; playing or
/// exporting for a person draws a fresh one, and every take differs. Every test, and the helper's view of a scene's notes, plays
/// from the first; the helper's other comparisons play from the second, with which their recorded answers were made.
pub const TEST_SEED: i64 = 7;

pub const COMPARISON_SEED: i64 = 1;

/// The range a play's or an export's seed is drawn from.
const SEED_RANGE: i128 = 1 << 31;

/// Draw the seed of a new play or export from a source of seeds: its draws and its sound both take it.
pub fn draw_seed(seeds: &mut MersenneTwister) -> i64 {
    seeds.randrange(0, SEED_RANGE, 1) as i64
}

/// The factors a generator step's seed is made with, so that it differs for every song, scene, track and place in the clip's generators.
const SEED_SONG_FACTOR: i128 = 1_000_003;

const SEED_SCENE_FACTOR: i128 = 1_009;

const SEED_TRACK_FACTOR: i128 = 31;

impl<'a> SongRealizer<'a> {
    pub fn new(setlist: &'a Setlist, song: &'a Song, seed: Option<i64>) -> SongRealizer<'a> {
        let time_signature = song.get(&song::TIME_SIGNATURE);
        SongRealizer {
            setlist,
            song,
            time_signature,
            seed,
            scenes: SceneRepeat::write_out(song),
            clip_cache: ClipCache::default(),
            pattern_cache: Rc::new(PatternCache::default()),
            following: RefCell::new(Vec::new()),
            grabbing: RefCell::new(Vec::new()),
            draws: Rc::new(song_draws(song)),
            uses_draws: song_draws(song).iter().any(|draw| !draw.filled_places().is_empty()),
            changes_registers: takes_draws(setlist),
            draw_cache: DrawCache::new(match seed {
                Some(seed) => MersenneTwister::new(Seed::Whole(
                    seed as i128 * SEED_SONG_FACTOR + REGISTER_SEED_OFFSET,
                )),
                None => MersenneTwister::unseeded(),
            }),
            looping_scenes_go_round: false,
            round_start: None,
        }
    }

    /// The same render, a scene in which every clip loops lasting as long as its longest clip played once.
    pub fn looping_scenes_go_round(mut self) -> SongRealizer<'a> {
        self.looping_scenes_go_round = true;
        self
    }

    /// The places among the written-out scenes of a scene of the song, one for each repeat, in order.
    pub fn rows_of_scene(&self, index: usize) -> Vec<usize> {
        let Some(scene) = self.song.scene(index) else {
            return Vec::new();
        };
        self.scenes
            .iter()
            .enumerate()
            .filter(|(_, written)| std::ptr::eq(written.scene, scene))
            .map(|(place, _)| place)
            .collect()
    }

    pub(crate) fn setlist(&self) -> &'a Setlist {
        self.setlist
    }

    pub(crate) fn song(&self) -> &'a Song {
        self.song
    }

    /// The song's time signature.
    pub(crate) fn time_signature(&self) -> TimeSignature {
        self.time_signature
    }

    pub(crate) fn seed(&self) -> Option<i64> {
        self.seed
    }

    pub(crate) fn track(&self, id: TrackId) -> Rendered<&'a Track> {
        let id_text = id.to_data().as_written();
        self.song
            .track(id)
            .ok_or_else(|| refused(errors::ERR_NO_SUCH_TRACK, &[(fill::TRACK, &id_text)]))
    }

    /// What the render keeps of its patterns, which every clip's player shares.
    pub(crate) fn pattern_cache(&self) -> Rc<PatternCache> {
        Rc::clone(&self.pattern_cache)
    }

    /// Every written-out scene's finished clips.
    pub fn render(&self) -> Rendered<ExportedSong> {
        self.render_scenes(&self.scenes)
    }

    /// The finished clips of every play of one scene of the song.
    pub fn render_scene(&self, index: usize) -> Rendered<ExportedSong> {
        self.render_scenes(self.plays_of(index))
    }

    /// The finished clips of the first play of one scene of the song.
    pub fn render_first_play(&self, index: usize) -> Rendered<ExportedSong> {
        let plays = self.plays_of(index);
        self.render_scenes(&plays[..plays.len().min(1)])
    }

    /// The written-out scenes of one scene of the song, one for each repeat; none for a scene that never plays.
    fn plays_of(&self, index: usize) -> &[SceneRepeat<'a>] {
        let start = self.scenes.partition_point(|written| written.index() < index);
        let after = self.scenes.partition_point(|written| written.index() <= index);
        &self.scenes[start..after]
    }

    /// The finished clips of some written-out scenes, with the song's tracks.
    fn render_scenes(&self, scenes: &[SceneRepeat<'a>]) -> Rendered<ExportedSong> {
        let tracks = self.song.track_ids();
        let mut rows = Vec::new();
        for scene in scenes {
            let mut clips = Vec::new();
            for track in &tracks {
                if let Some(clip) = self.finished_clip(scene, *track)? {
                    clips.push((*track, clip));
                }
            }
            let tempos = self.tempos_of(scene)?;
            rows.push(ExportedScene {
                name: scene.name.clone(),
                tempo: tempos
                    .as_ref()
                    .map(|tempos| tempos[0].1)
                    .or(scene.tempo.map(|tempo| tempo.to_float())),
                tempo_changes: tempos.map(|tempos| tempos[1..].to_vec()).unwrap_or_default(),
                clips,
            });
        }
        let mut columns = Vec::new();
        for id in &tracks {
            let track = self.track(*id)?;
            let instrument = self.song.instrument_of(track);
            let gm_sound = instrument.and_then(|instrument| instrument.own(&GM_SOUND));
            let pan = instrument.and_then(|instrument| instrument.pan_control());
            columns.push(ExportedTrack {
                id: *id,
                name: self.song.track_name(*id),
                mute: self.song.is_heard_as_muted(*id),
                drum: track.is_drum(),
                gm_sound,
                pan,
                keyswitches: Keyswitches::from_instrument(instrument),
            });
        }
        let tempo = self.song_tempo().to_float();
        Ok(ExportedSong { tracks, columns, rows, tempo, time_signature: self.time_signature })
    }

    /// The groove a track's clip plays with in a written-out scene: its track's choice, else its scene's, else its song's.
    fn groove_at(
        &self,
        scene: &SceneRepeat<'_>,
        track: TrackId,
    ) -> Rendered<Option<GrooveOffsets>> {
        let song_groove = Data::text(&self.song.get(&song::GROOVE));
        let track_groove = self.track(track)?.own(&track::GROOVE).map(choice_data);
        let scene_groove = scene.scene.own(&scene::GROOVE).map(choice_data);
        let choices = [track_groove.as_ref(), scene_groove.as_ref(), Some(&song_groove)];
        groove_for(self.setlist, &choices)
    }

    /// How a clip strums its chords at its scene's tempo, from the last Accompaniment that strums among those its generators name, or None.
    fn strum_plan(&self, scene: &SceneRepeat<'a>, track: TrackId) -> Rendered<Option<StrumPlan>> {
        let mut found = None;
        for step in self.generator_steps(scene, track)?.iter() {
            if step.kind == GeneratorKind::Accompaniment {
                found = strum_values(&step.settings).or(found);
            }
        }
        let Some(strum) = found else {
            return Ok(None);
        };
        let tempo = self.scene_tempo(scene);
        let gap = milliseconds_as_whole_notes(strum.spread, tempo);
        Ok(Some(StrumPlan {
            direction: strum.direction,
            gap,
            fade: strum.fade,
            loose_timing: strum.loose_timing,
            upstroke_count: strum.upstroke_count,
            beat: self.time_signature.beat_length(),
            seed: self.strum_seed(scene, track),
        }))
    }

    /// The seed a clip's strum draws its loose timing from: one the render draws once from its own seed, made different for
    /// every scene and track.
    fn strum_seed(&self, scene: &SceneRepeat<'_>, track: TrackId) -> Option<i128> {
        let seed = self.seed? as i128;
        let drawn = MersenneTwister::new(Seed::Whole(seed * SEED_SONG_FACTOR + STRUM_SEED_OFFSET))
            .randrange_to(STRUM_SEEDS);
        let place = self.track_index(track);
        Some(drawn + scene.number as i128 * SEED_SCENE_FACTOR + place * SEED_TRACK_FACTOR)
    }

    /// How much earlier than its note a track's instrument wants each keyswitch, in whole notes at the scene's tempo, or
    /// None for at the same moment.
    fn keyswitch_lead(
        &self,
        scene: &SceneRepeat<'a>,
        track: TrackId,
    ) -> Rendered<Option<Rational>> {
        let track = self.track(track)?;
        let milliseconds =
            self.song.instrument_of(track).map_or(0, |instrument| instrument.get(&KEYSWITCH_LEAD));
        if milliseconds == 0 {
            return Ok(None);
        }
        let tempo = self.scene_tempo(scene);
        Ok(Some(milliseconds_as_whole_notes(milliseconds, tempo)))
    }

    /// How a clip's notes are moved early or late, by every lit Rush and Drag of its generators, or None where nothing
    /// moves them.
    fn nudge_plan(&self, scene: &SceneRepeat<'a>, track: TrackId) -> Rendered<Option<NudgePlan>> {
        let mut plan = NudgePlan::default();
        for step in self.generator_steps(scene, track)?.iter() {
            if let GeneratorKind::Timing(part) = step.kind {
                let pattern_step = self.first_step_size(scene, track);
                let bar = self.time_signature.bar_length();
                plan.rows.extend(MovingRow::of(&step.settings, part, pattern_step, bar));
            }
        }
        Ok((!plan.is_empty()).then_some(plan))
    }

    /// The step size of the first pattern a track's clip plays in a scene, the default where it plays none.
    fn first_step_size(&self, scene: &SceneRepeat<'a>, track: TrackId) -> Rational {
        let name = scene.scene.clip_slot(track).map(|clip| clip.first_pattern_name());
        let pattern = self.setlist.pattern(&name.unwrap_or_default());
        pattern.map_or(DEFAULT_STEP_SIZE, |pattern| pattern.get(&STEP_SIZE))
    }

    /// A track's clip in a scene, with its groove, strum, nudge, hands and keyswitch lead on it, or None where the
    /// track plays nothing there.
    fn finished_clip(
        &self,
        scene: &SceneRepeat<'a>,
        track: TrackId,
    ) -> Rendered<Option<FinishedClip>> {
        let Some(clip) = self.realized_clip(scene, track)? else {
            return Ok(None);
        };
        // The timing stands beside the clip, never on it, so that generators, grabs and lengths never see it.
        let groove = self.groove_at(scene, track)?;
        let strum = self.strum_plan(scene, track)?;
        let nudge = self.nudge_plan(scene, track)?;
        let keyswitch_lead =
            if clip.keyswitches.is_empty() { None } else { self.keyswitch_lead(scene, track)? };
        let timing = ClipTiming {
            groove,
            nudge,
            strum,
            keyswitch_lead,
            glides: Glides::of(self.glides_on(track)),
            placer: self.note_placer(scene, track),
        };
        Ok(Some(FinishedClip::timed(clip, timing)))
    }

    /// What gives a clip's notes their strings and frets: its track's own instrument, tuned as the clip is, else the
    /// instrument of another track that it plays through; None where no hand frets it.
    fn note_placer(&self, scene: &SceneRepeat<'a>, track: TrackId) -> Option<NotePlacer> {
        let clip = scene.scene.clip_slot(track).zip(self.song.track(track));
        let own = clip.and_then(|(clip, track)| clip.note_placer(track));
        own.or_else(|| self.song.track_instrument(track).and_then(Instrument::note_placer))
    }

    /// Whether a track's instrument has Glide on, so that its glided steps run on into the next note.
    pub(crate) fn glides_on(&self, track: TrackId) -> bool {
        self.song.track_instrument(track).is_some_and(Instrument::glides)
    }

    /// A track's clip in a scene after its generators, played once a render and shared by every clip that reads it.
    pub(crate) fn realized_clip(
        &self,
        scene: &SceneRepeat<'a>,
        track: TrackId,
    ) -> Rendered<Option<Rc<Clip>>> {
        let Some(clip_slot) = scene.scene.clip_slot(track) else {
            return Ok(None);
        };
        if let Some(clip) = self.clip_cache.clips.get(&(scene.number, track)) {
            return Ok(Some(clip));
        }
        let registers = self.draw_reader(scene, track)?;
        let clip = Rc::new(
            ClipSlotPlayer::new(self, ClipLocation { scene, track }, clip_slot, &registers)
                .play()?,
        );
        self.clip_cache.clips.put((scene.number, track), Rc::clone(&clip));
        Ok(Some(clip))
    }

    /// A track's clip in a scene after its Chords generator and none of its other generators.
    fn clip_after_chords(&self, scene: &SceneRepeat<'a>, track: TrackId) -> Rendered<Option<Clip>> {
        let Some(clip_slot) = scene.scene.clip_slot(track) else {
            return Ok(None);
        };
        let registers = self.draw_reader(scene, track)?;
        ClipSlotPlayer::new(self, ClipLocation { scene, track }, clip_slot, &registers)
            .play_through_chords()
            .map(Some)
    }

    /// How a track's clip in a scene reads the draws: from the scene's timeline, at the track's place.
    fn draw_reader(&self, scene: &SceneRepeat<'a>, track: TrackId) -> Rendered<DrawAccess> {
        let (place, timeline) = (self.track_index(track), self.draw_timeline(scene)?);
        Ok(DrawAccess::Reader { place, timeline })
    }

    /// The refusal of a scene whose draws playing it did not find.
    fn cannot_be_played(scene: &SceneRepeat<'_>) -> RenderError {
        refused(errors::ERR_SCENE_CANNOT_BE_PLAYED, &[(fill::SCENE, &scene.describe())])
    }

    /// A track's place among the song's tracks, counted from zero, the first's place for a track the song has not. The
    /// changes that tracks make to the draws at one time are in this order.
    fn track_index(&self, track: TrackId) -> i128 {
        let names = self.song.track_ids();
        let found = names.iter().position(|name| *name == track);
        found.unwrap_or(0) as i128
    }

    /// What a track's grab steps take notes from in a written-out scene: the finished clip of the track it grabs, or None
    /// where that track plays nothing there.
    pub(crate) fn grab_source(
        &self,
        scene: &SceneRepeat<'a>,
        track: TrackId,
        other: TrackId,
    ) -> Rendered<Option<GrabSource>> {
        if scene.scene.clip_slot(other).is_none() {
            return Ok(None);
        }
        let mut waiting = self.grabbing.borrow().clone();
        waiting.push(track);
        if let Some(first) = waiting.iter().position(|each| *each == other) {
            let looped = circle_text(self.song, &waiting[first..], other);
            return Err(refused(
                errors::ERR_CIRCULAR_GRAB,
                &[(problem_keys::SCENE, &scene.describe()), (ClipSlotWords::LOOP, &looped)],
            ));
        }
        self.grabbing.borrow_mut().push(track);
        let clip = self.realized_clip(scene, other);
        self.grabbing.borrow_mut().pop();
        match clip? {
            Some(clip) => Ok(Some(GrabSource::of(&clip)?)),
            None => Ok(None),
        }
    }

    /// The finished clip of a track another one follows in a written-out scene, after its own generators, or None where it
    /// plays nothing there, is no track of the song or is the track that follows; tracks following in a circle refused.
    fn followed_clip(
        &self,
        scene: &SceneRepeat<'a>,
        track: TrackId,
        source: Option<TrackId>,
    ) -> Rendered<Option<Rc<Clip>>> {
        let Some(source) = source.filter(|source| {
            *source != track
                && self.song.track(*source).is_some()
                && scene.scene.clip_slot(*source).is_some()
        }) else {
            return Ok(None);
        };
        let mut waiting = self.following.borrow().clone();
        waiting.push((scene.number, track));
        if let Some(first) =
            waiting.iter().position(|(number, each)| *number == scene.number && *each == source)
        {
            let tracks: Vec<TrackId> = waiting[first..].iter().map(|(_, each)| *each).collect();
            let looped = circle_text(self.song, &tracks, source);
            return Err(refused(
                errors::ERR_CIRCULAR_FOLLOW,
                &[(problem_keys::SCENE, &scene.describe()), (ClipSlotWords::LOOP, &looped)],
            ));
        }
        self.following.borrow_mut().push((scene.number, track));
        let clip = self.realized_clip(scene, source);
        self.following.borrow_mut().pop();
        clip
    }

    /// The chords a track followed plays in a written-out scene, after its own generators, or None.
    pub(crate) fn chords_followed(
        &self,
        scene: &SceneRepeat<'a>,
        track: TrackId,
        source: Option<TrackId>,
    ) -> Rendered<Option<ChordSource>> {
        self.followed_clip(scene, track, source)?.map(|clip| ChordSource::of(&clip)).transpose()
    }

    /// Whether a track's clip in a written-out scene plays a drum pattern.
    pub(crate) fn plays_drums(&self, scene: &SceneRepeat<'_>, track: TrackId) -> bool {
        let Some(clip_slot) = scene.scene.clip_slot(track) else {
            return false;
        };
        self.setlist
            .pattern(&clip_slot.first_pattern_name())
            .is_some_and(|pattern| pattern.is_drum())
    }
}

/// A groove choice as the groove reader takes it, beside the song's own, which the engine still reads as data: a
/// groove's name, or false for no groove.
fn choice_data(choice: GrooveChoice) -> Data {
    match choice {
        GrooveChoice::Named(name) => Data::text(&name),
        GrooveChoice::Without => Data::Bool(false),
    }
}
