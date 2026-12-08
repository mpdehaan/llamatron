// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Realizer, which plays a song into clips: every
//! scene in order, a scene that repeats written out once for each repeat, each track's clip in it played, and a scene's
//! length worked out without playing, as its longest clip that does not loop.

pub(crate) mod chains;
pub(crate) mod draws;
pub mod estimates;
pub mod grid;
pub(crate) mod runs;
pub mod tempo;

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use llamatron_math::{MersenneTwister, Rational, Seed};
use llamatron_model::file::data::Data;
use llamatron_model::objects::groove_choice::GrooveChoice;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::scene::Scene;
use llamatron_model::objects::setlist::{Item, Setlist};
use llamatron_model::objects::song::Song;
use llamatron_model::objects::track::Track;
use llamatron_model::schema::tables::defaults;
use llamatron_model::values::time_signature::TimeSignature;
use llamatron_names::file_format::{ClipSlotSetting, GeneratorKind, SongSetting};
use llamatron_names::{file_format, fill, generator_names, problem_keys};
use llamatron_strings::marks::MSG_CIRCLE_ARROW;
use llamatron_strings::{errors, named, names};

use crate::chord_source::ChordSource;
use crate::clip::{Clip, ClipTiming, FinishedClip, Glides};
use crate::clip_player::ClipSlotPlayer;
use crate::drift::DriftPlay;
use crate::error::{refused, RenderError, Rendered};
use crate::generators::accompaniment::guitar::strum_values;
use crate::generators::timing::{MovingRow, NudgePlan};
use crate::grab_source::GrabSource;
use crate::groove::{groove_for, Groove};
use crate::pattern_player::Hearing;
use crate::realizer::chains::ChainStep;
use crate::realizer::draws::{song_draws, takes_draws, REGISTER_SEED_OFFSET};
use crate::realizer::grid::{Grid, GridColumn, GridRow};
use crate::realizer::tempo::own_tempo;
use crate::registers::{Draw, Registers};
use crate::render_cache::{ClipCache, DrawCache, HocketParts, PatternCache};
use crate::sound::Sound;
use crate::timing::{NoteEvent, StrumPlan};
use crate::tune_source::TuneSource;
use crate::units::milliseconds_as_whole_notes;

/// A scene's place in the song, counted from 1, with the name and scale it plays with.
pub struct WrittenScene<'a> {
    pub number: i64,
    pub name: String,
    pub scale_name: Option<String>,
    /// The tempo it plays at where it changes the song's, or None where it plays at the song's.
    pub tempo: Option<Rational>,
    pub scene: &'a Scene,
    pub first_play: bool,
}

impl WrittenScene<'_> {
    /// Every scene of a song in order, a scene that repeats written out once for each repeat, a repeat's name with its number.
    pub fn write_out(song: &Song) -> Vec<WrittenScene<'_>> {
        let mut written = Vec::new();
        for scene in song.scenes() {
            let scale_name = scene.scale_name().or_else(|| song.scale_name());
            let repeat = scene.repeat();
            for place in 0..repeat {
                let number = written.len() as i64 + 1;
                let mut name = match scene.name() {
                    Some(name) => name,
                    None => named(names::MSG_UNNAMED_SCENE, &[(fill::NUMBER, number.into())]),
                };
                if repeat > 1 {
                    name = format!("{name} {}", place + 1);
                }
                written.push(WrittenScene {
                    number,
                    name,
                    scale_name: scale_name.clone(),
                    tempo: own_tempo(scene, song),
                    scene,
                    first_play: place == 0,
                });
            }
        }
        written
    }

    /// How error messages name it, like "scene 3 (verse)".
    pub fn describe(&self) -> String {
        named(
            names::MSG_SCENE_DESCRIPTION,
            &[
                (problem_keys::NUMBER, self.number.into()),
                (file_format::FileLayout::NAME, self.name.as_str().into()),
            ],
        )
    }
}

/// A circle of tracks as a refusal shows it: each waiting on the next, round to the first again.
fn circle_text(waiting: &[String], first: &str) -> String {
    let mut circle = waiting.to_vec();
    circle.push(first.to_string());
    circle.join(MSG_CIRCLE_ARROW)
}

pub struct SongRealizer<'a> {
    setlist: &'a Setlist,
    song: &'a Song,
    // The song's time signature, read once: a render's set does not change under it.
    time_signature: TimeSignature,
    seed: Option<i64>,
    scenes: Vec<WrittenScene<'a>>,
    // Each finished clip, played once, since another clip can ask for it (one that follows its chords, or one that carries
    // on from it), and what other clips ask of it.
    clip_cache: ClipCache,
    pattern_cache: Rc<PatternCache>,
    // The clips being made that wait on another's chords, so that tracks that follow each other in a circle are refused.
    following: RefCell<Vec<(i64, String)>>,
    // The tracks whose clips wait on another's notes to grab, so that tracks that grab from each other in a circle are refused.
    grabbing: RefCell<Vec<String>>,
    // The song's drifts as it plays, which every clip naming one hears.
    drift: Rc<RefCell<DriftPlay>>,
    // The song's draws, AD first, whether any holds a value, and whether playing can take one at all.
    draws: Rc<Vec<Draw>>,
    uses_draws: bool,
    changes_registers: bool,
    // What the draws' values are through each written scene, and what working them out played.
    draw_cache: DrawCache,
    /// Whether a scene in which every clip loops lasts as long as its longest clip played once and goes round, as real-time
    /// playback and Scene View render, rather than being refused as an export refuses it.
    looping_scenes_go_round: bool,
}

/// A clip by where it is: the written-out scene and the track that plays it.
#[derive(Clone, Copy)]
pub struct ClipAt<'s, 'a> {
    pub scene: &'s WrittenScene<'a>,
    pub track: &'s str,
}

/// Every drift of a set, by its name, with its settings.
fn drift_settings(setlist: &Setlist) -> HashMap<String, Data> {
    setlist
        .items(generator_names::DRIFTS)
        .iter()
        .filter_map(|(name, item)| match item {
            Item::Generator(settings) => Some((name.clone(), settings.to_data())),
            _ => None,
        })
        .collect()
}

/// What a strum's seed adds, so that its loose timing draws apart from everything else, and how many seeds a render picks from.
const STRUM_SEED_OFFSET: i128 = 977;

const STRUM_SEEDS: i128 = 1_000_000;

/// How many chords a clip holds, a held chord counted.
fn chords_in(clip: &Clip) -> i64 {
    clip.sounds
        .iter()
        .filter(|sound| match sound {
            Sound::Held { sound, .. } => matches!(sound.as_ref(), Sound::Chord { .. }),
            other => matches!(other, Sound::Chord { .. }),
        })
        .count() as i64
}

/// The factors a chain step's seed is made with, so that it differs for every song, scene, track and place in the chain.
const SEED_SONG_FACTOR: i128 = 1_000_003;

const SEED_SCENE_FACTOR: i128 = 1_009;

const SEED_TRACK_FACTOR: i128 = 31;

impl<'a> SongRealizer<'a> {
    pub fn new(setlist: &'a Setlist, song: &'a Song, seed: Option<i64>) -> SongRealizer<'a> {
        let time_signature = song.time_signature();
        SongRealizer {
            setlist,
            song,
            time_signature,
            seed,
            scenes: WrittenScene::write_out(song),
            clip_cache: ClipCache::default(),
            pattern_cache: Rc::new(PatternCache::default()),
            following: RefCell::new(Vec::new()),
            grabbing: RefCell::new(Vec::new()),
            drift: Rc::new(RefCell::new(DriftPlay::new(
                seed,
                time_signature.bar_length(),
                drift_settings(setlist),
            ))),
            draws: Rc::new(song_draws(song)),
            uses_draws: song_draws(song)
                .iter()
                .any(|draw| !draw.filled_places().is_empty()),
            changes_registers: takes_draws(setlist),
            draw_cache: DrawCache::new(match seed {
                Some(seed) => MersenneTwister::new(Seed::Whole(
                    seed as i128 * SEED_SONG_FACTOR + REGISTER_SEED_OFFSET,
                )),
                None => MersenneTwister::unseeded(),
            }),
            looping_scenes_go_round: false,
        }
    }

    /// The same render, a scene in which every clip loops lasting as long as its longest clip played once.
    pub fn looping_scenes_go_round(mut self) -> SongRealizer<'a> {
        self.looping_scenes_go_round = true;
        self
    }

    /// Whether a track's clip in a scene of the song loops for as long as the scene lasts, as its first written-out play has it.
    pub fn loops_through(&self, index: usize, track: &str) -> bool {
        self.rows_of_scene(index)
            .first()
            .is_some_and(|place| self.fills_its_scene(&self.scenes[*place], track))
    }

    /// The places among the written-out scenes of a scene of the song, one for each repeat, in order.
    pub fn rows_of_scene(&self, index: usize) -> Vec<usize> {
        let Some(scene) = self.song.scenes().get(index) else {
            return Vec::new();
        };
        self.scenes
            .iter()
            .enumerate()
            .filter(|(_, written)| std::ptr::eq(written.scene, scene))
            .map(|(place, _)| place)
            .collect()
    }

    pub fn setlist(&self) -> &'a Setlist {
        self.setlist
    }

    pub fn song(&self) -> &'a Song {
        self.song
    }

    /// The song's time signature.
    pub fn time_signature(&self) -> TimeSignature {
        self.time_signature
    }

    pub fn seed(&self) -> Option<i64> {
        self.seed
    }

    pub fn track(&self, name: &str) -> Rendered<&'a Track> {
        self.song
            .track(name)
            .ok_or_else(|| refused(errors::ERR_NO_SUCH_TRACK, &[(fill::TRACK, &name)]))
    }

    /// What the render keeps of its patterns, which every clip's player shares.
    pub(crate) fn pattern_cache(&self) -> Rc<PatternCache> {
        Rc::clone(&self.pattern_cache)
    }

    /// Every written-out scene's finished clips.
    pub fn render(&self) -> Rendered<Grid> {
        let tracks: Vec<String> = self
            .song
            .track_names()
            .into_iter()
            .map(str::to_string)
            .collect();
        let mut rows = Vec::new();
        for scene in &self.scenes {
            let mut clips = Vec::new();
            for track in &tracks {
                if let Some(clip) = self.finished_clip(scene, track)? {
                    clips.push((track.clone(), clip));
                }
            }
            let tempos = self.tempos_of(scene)?;
            rows.push(GridRow {
                name: scene.name.clone(),
                tempo: tempos
                    .as_ref()
                    .map(|tempos| tempos[0].1)
                    .or(scene.tempo.map(|tempo| tempo.to_float())),
                tempo_changes: tempos
                    .map(|tempos| tempos[1..].to_vec())
                    .unwrap_or_default(),
                clips,
            });
        }
        // A soloed track plays alone: every other track is heard as muted, in real time and in every export.
        let is_soloed = |name: &str| self.track(name).ok().is_some_and(Track::is_soloed);
        let soloing = tracks.iter().any(|name| is_soloed(name));
        let mut columns = Vec::new();
        for name in &tracks {
            let track = self.track(name)?;
            let instrument = self.song.instrument_of(track);
            let gm_sound = instrument
                .and_then(|instrument| {
                    instrument.stored_value(file_format::InstrumentSetting::GM_SOUND)
                })
                .and_then(Data::as_i64);
            let pan = instrument.and_then(|instrument| instrument.pan_control());
            columns.push(GridColumn {
                name: name.clone(),
                mute: track.is_muted() || (soloing && !is_soloed(name)),
                drum: track.is_drum(),
                gm_sound,
                pan,
            });
        }
        let tempo = self.song_tempo().to_float();
        Ok(Grid {
            tracks,
            columns,
            rows,
            tempo,
            time_signature: self.time_signature,
        })
    }

    /// The groove a track's clip plays with in a written-out scene: its track's choice, else its scene's, else its song's.
    fn groove_at(&self, scene: &WrittenScene<'_>, track: &str) -> Rendered<Option<Groove>> {
        let song_groove = Data::text(defaults::DEFAULT_GROOVE);
        let track_groove = self.track(track)?.groove().map(choice_data);
        let scene_groove = scene.scene.groove().map(choice_data);
        let choices = [
            track_groove.as_ref(),
            scene_groove.as_ref(),
            Some(
                self.song
                    .stored_value(SongSetting::GROOVE)
                    .unwrap_or(&song_groove),
            ),
        ];
        groove_for(self.setlist, &choices)
    }

    /// The drifts a track's clip in a written-out scene hears, or None where its chains name none.
    pub fn hearing(&self, scene: &WrittenScene<'a>, track: &str) -> Rendered<Option<Hearing>> {
        let mut names = Vec::new();
        let mut origins = Vec::new();
        for step in self.chains_of(scene, track)?.iter() {
            if step.kind == GeneratorKind::Drift {
                let start = self.run_start(scene, step.restart());
                origins.push((step.name.clone(), self.scene_start(&self.scenes[start])?));
                names.push(step.name.clone());
            }
        }
        if names.is_empty() {
            return Ok(None);
        }
        Ok(Some(Hearing {
            drift: Rc::clone(&self.drift),
            names,
            origins,
            scene_start: self.scene_start(scene)?,
        }))
    }

    /// The notes the Hockets a track's clip names hand it in a written-out scene, in time order.
    fn handed_notes(&self, scene: &WrittenScene<'a>, track: &str) -> Rendered<Vec<NoteEvent>> {
        let chain = self.chains_of(scene, track)?;
        let mut named: Vec<&ChainStep> = Vec::new();
        for step in chain.iter() {
            if step.kind == GeneratorKind::Hocket
                && !named.iter().any(|found| found.name == step.name)
            {
                named.push(step);
            }
        }
        let mut handed = Vec::new();
        for step in named {
            let dealt = self.notes_dealt(scene, step)?;
            if let Some((_, notes)) = dealt.iter().find(|(name, _)| name == track) {
                handed.extend(notes.iter().copied());
            }
        }
        handed.sort_by_key(|note| (note.start, note.end, note.midi_number, note.velocity));
        Ok(handed)
    }

    /// What a Hocket deals out in a written-out scene: each turn, the source's notes that start together, going round the
    /// tracks naming it from the first, carrying on from the scenes before in its run as its Restart says.
    fn notes_dealt(&self, scene: &WrittenScene<'a>, step: &ChainStep) -> Rendered<HocketParts> {
        if let Some(found) = self.clip_cache.hocket_parts(scene.number, &step.name) {
            return Ok(found);
        }
        let source = step
            .settings
            .get(file_format::MatrixSetting::SOURCE)
            .filter(|source| !source.is_null())
            .map(Data::as_written)
            .unwrap_or_default();
        let restart = step.restart();
        let mut dealt: HocketParts = Vec::new();
        let pool = self.pool(scene, &step.name, &source)?;
        if !pool.is_empty() && self.plays_source(scene, &source) {
            let mut turn = 0;
            let start = self.run_start(scene, restart);
            for written in &self.scenes[start..(scene.number - 1) as usize] {
                if !self.pool(written, &step.name, &source)?.is_empty()
                    && self.plays_source(written, &source)
                {
                    turn += self.source_turns(written, &source)?.len();
                }
            }
            for notes in self.source_turns(scene, &source)? {
                let taker = &pool[turn % pool.len()];
                match dealt.iter_mut().find(|(name, _)| name == taker) {
                    Some((_, held)) => held.extend(notes),
                    None => dealt.push((taker.clone(), notes)),
                }
                turn += 1;
            }
        }
        self.clip_cache
            .cache_hocket_parts(scene.number, &step.name, dealt.clone());
        Ok(dealt)
    }

    /// The tracks of the song whose clips name a generator in a written-out scene, but the source.
    fn pool(&self, scene: &WrittenScene<'a>, name: &str, source: &str) -> Rendered<Vec<String>> {
        let mut pool = Vec::new();
        for track in self.song.track_names() {
            if track != source
                && self
                    .chains_of(scene, track)?
                    .iter()
                    .any(|step| step.name == name)
            {
                pool.push(track.to_string());
            }
        }
        Ok(pool)
    }

    fn plays_source(&self, scene: &WrittenScene<'_>, source: &str) -> bool {
        self.song.track(source).is_some() && scene.scene.clip_slot(source).is_some()
    }

    /// A source track's notes in a written-out scene, where the grid puts them, in turns of the notes that start together.
    fn source_turns(
        &self,
        scene: &WrittenScene<'a>,
        source: &str,
    ) -> Rendered<Vec<Vec<NoteEvent>>> {
        let Some(clip) = self.realized_clip(scene, source)? else {
            return Ok(Vec::new());
        };
        let clip = FinishedClip::untimed(clip);
        let (mut notes, _) = crate::timing::timed_events(&clip, clip.scale.as_ref())?;
        notes.sort_by_key(|note| (note.start, note.end, note.midi_number, note.velocity));
        let mut turns: Vec<(Rational, Vec<NoteEvent>)> = Vec::new();
        for note in notes {
            match turns.last_mut() {
                Some((start, held)) if *start == note.start => held.push(note),
                _ => turns.push((note.start, vec![note])),
            }
        }
        Ok(turns.into_iter().map(|(_, notes)| notes).collect())
    }

    /// How a clip strums its chords at its scene's tempo, from the last Accompaniment that strums among those its chains name, or None.
    fn strum_plan(&self, scene: &WrittenScene<'a>, track: &str) -> Rendered<Option<StrumPlan>> {
        let mut found = None;
        for step in self.chains_of(scene, track)?.iter() {
            if step.kind == GeneratorKind::Accompaniment {
                if let Some(values) = strum_values(&step.settings) {
                    found = Some((values, step.restart()));
                }
            }
        }
        let Some((strum, restart)) = found else {
            return Ok(None);
        };
        let tempo = self.scene_tempo(scene);
        let gap = milliseconds_as_whole_notes(strum.spread, tempo);
        let start = self.run_start(scene, restart);
        let chords_before = self.scenes[start..(scene.number - 1) as usize]
            .iter()
            .map(|written| self.clip_cache.chord_count(written.number, track))
            .sum();
        Ok(Some(StrumPlan {
            direction: strum.direction,
            gap,
            fade: strum.fade,
            loose_timing: strum.loose_timing,
            upstroke_count: strum.upstroke_count,
            beat: self.time_signature.beat_length(),
            seed: self.strum_seed(scene, track),
            offset: self.run_offset(scene, restart)?,
            chords_before,
        }))
    }

    /// The seed a clip's strum draws its loose timing from: one the render draws once from its own seed, made different for
    /// every scene and track.
    fn strum_seed(&self, scene: &WrittenScene<'_>, track: &str) -> Option<i128> {
        let seed = self.seed? as i128;
        let drawn = MersenneTwister::new(Seed::Whole(seed * SEED_SONG_FACTOR + STRUM_SEED_OFFSET))
            .randrange_to(STRUM_SEEDS);
        let place = self.track_index(track);
        Some(drawn + scene.number as i128 * SEED_SCENE_FACTOR + place * SEED_TRACK_FACTOR)
    }

    /// How much earlier than its note a track's instrument wants each keyswitch, in whole notes at the scene's tempo, or
    /// None for at the same moment.
    fn keyswitch_lead(&self, scene: &WrittenScene<'a>, track: &str) -> Rendered<Option<Rational>> {
        let track = self.track(track)?;
        let milliseconds = self
            .song
            .instrument_of(track)
            .map_or(0, |instrument| instrument.keyswitch_lead());
        if milliseconds == 0 {
            return Ok(None);
        }
        let tempo = self.scene_tempo(scene);
        Ok(Some(milliseconds_as_whole_notes(milliseconds, tempo)))
    }

    /// How a clip's notes are rushed and dragged, from every lit Rush and Drag of the Timing generators its chains name, or
    /// None where there is none.
    fn nudge_plan(&self, scene: &WrittenScene<'a>, track: &str) -> Rendered<Option<NudgePlan>> {
        let mut rows = Vec::new();
        let bar = self.time_signature.bar_length();
        for step in self.chains_of(scene, track)?.iter() {
            if step.kind != GeneratorKind::Timing {
                continue;
            }
            let pattern = self.setlist.pattern(
                &scene
                    .scene
                    .clip_slot(track)
                    .map(|clip| clip.first_pattern_name())
                    .unwrap_or_default(),
            );
            let pattern_step = pattern
                .map(|pattern| self.setlist.pattern_step_size(pattern))
                .unwrap_or(self.setlist.step_size());
            let offset = self.run_offset(scene, step.restart())?;
            rows.extend(MovingRow::of(&step.settings, pattern_step, bar, offset)?);
        }
        Ok((!rows.is_empty()).then_some(NudgePlan { rows }))
    }

    /// A track's clip in a scene, with its groove, strum, nudge, hands and keyswitch lead on it, or None where the
    /// track plays nothing there.
    fn finished_clip(
        &self,
        scene: &WrittenScene<'a>,
        track: &str,
    ) -> Rendered<Option<FinishedClip>> {
        let Some(clip) = self.realized_clip(scene, track)? else {
            return Ok(None);
        };
        // The timing stands beside the clip, never on it, so that generators, grabs and lengths never see it.
        let groove = self.groove_at(scene, track)?;
        let strum = self.strum_plan(scene, track)?;
        self.clip_cache
            .cache_chord_count(scene.number, track, chords_in(&clip));
        let nudge = self.nudge_plan(scene, track)?;
        let handed = self.handed_notes(scene, track)?;
        let keyswitch_lead = if clip.keyswitches.is_empty() {
            None
        } else {
            self.keyswitch_lead(scene, track)?
        };
        let timing = ClipTiming {
            groove,
            nudge,
            strum,
            handed,
            keyswitch_lead,
            glides: Glides::of(self.glides_on(track)),
        };
        Ok(Some(FinishedClip::timed(clip, timing)))
    }

    /// Whether a track's instrument has Glide on, so that its glided steps run on into the next note.
    pub(crate) fn glides_on(&self, track: &str) -> bool {
        self.song
            .track_instrument(track)
            .is_some_and(Instrument::glides)
    }

    /// A track's clip in a scene after its chains, played once a render and shared by every clip that reads it.
    pub fn realized_clip(
        &self,
        scene: &WrittenScene<'a>,
        track: &str,
    ) -> Rendered<Option<Rc<Clip>>> {
        let Some(clip_slot) = scene.scene.clip_slot(track) else {
            return Ok(None);
        };
        if let Some(clip) = self.clip_cache.clip(scene.number, track) {
            return Ok(Some(clip));
        }
        let registers = Registers::Reader {
            place: self.track_place(track),
            timeline: self.draw_timeline(scene)?,
        };
        let clip = Rc::new(
            ClipSlotPlayer::new(self, ClipAt { scene, track }, clip_slot, &registers).play()?,
        );
        self.clip_cache
            .cache_clip(scene.number, track, Rc::clone(&clip));
        Ok(Some(clip))
    }

    /// The refusal of a scene whose draws or length playing it did not find.
    fn cannot_be_played(scene: &WrittenScene<'_>) -> RenderError {
        refused(
            errors::ERR_SCENE_CANNOT_BE_PLAYED,
            &[(fill::SCENE, &scene.describe())],
        )
    }

    /// A track's place in the song, which orders the changes to the draws made at one time.
    fn track_place(&self, track: &str) -> Rational {
        Rational::whole(self.track_index(track))
    }

    /// Where a track stands among the song's tracks, counted from zero, the first's place for a track the song has not.
    fn track_index(&self, track: &str) -> i128 {
        let names = self.song.track_names();
        let found = names.iter().position(|name| *name == track);
        found.unwrap_or(0) as i128
    }

    /// What a track's grab steps take notes from in a written-out scene: the finished clip of the track it grabs, or None
    /// where that track plays nothing there.
    pub fn grab_source(
        &self,
        scene: &WrittenScene<'a>,
        track: &str,
        other: &str,
    ) -> Rendered<Option<GrabSource>> {
        if scene.scene.clip_slot(other).is_none() {
            return Ok(None);
        }
        let mut waiting = self.grabbing.borrow().clone();
        waiting.push(track.to_string());
        if let Some(first) = waiting.iter().position(|name| name == other) {
            let looped = circle_text(&waiting[first..], other);
            return Err(refused(
                errors::ERR_CIRCULAR_GRAB,
                &[
                    (problem_keys::SCENE, &scene.describe()),
                    (ClipSlotSetting::LOOP, &looped),
                ],
            ));
        }
        self.grabbing.borrow_mut().push(track.to_string());
        let clip = self.realized_clip(scene, other);
        self.grabbing.borrow_mut().pop();
        match clip? {
            Some(clip) => Ok(Some(GrabSource::of(&clip)?)),
            None => Ok(None),
        }
    }

    /// The finished clip of a track another one follows in a written-out scene, after its own chains, or None where it
    /// plays nothing there, is no track of the song or is the track that follows; tracks following in a circle refused.
    fn followed_clip(
        &self,
        scene: &WrittenScene<'a>,
        track: &str,
        source: Option<&str>,
    ) -> Rendered<Option<Rc<Clip>>> {
        let Some(source) = source.filter(|source| {
            *source != track
                && self.song.track(source).is_some()
                && scene.scene.clip_slot(source).is_some()
        }) else {
            return Ok(None);
        };
        let mut waiting = self.following.borrow().clone();
        waiting.push((scene.number, track.to_string()));
        if let Some(first) = waiting
            .iter()
            .position(|(number, name)| *number == scene.number && name == source)
        {
            let names: Vec<String> = waiting[first..]
                .iter()
                .map(|(_, name)| name.clone())
                .collect();
            let looped = circle_text(&names, source);
            return Err(refused(
                errors::ERR_CIRCULAR_FOLLOW,
                &[
                    (problem_keys::SCENE, &scene.describe()),
                    (ClipSlotSetting::LOOP, &looped),
                ],
            ));
        }
        self.following
            .borrow_mut()
            .push((scene.number, track.to_string()));
        let clip = self.realized_clip(scene, source);
        self.following.borrow_mut().pop();
        clip
    }

    /// The chords a track followed plays in a written-out scene, after its own chains, or None.
    pub fn chords_followed(
        &self,
        scene: &WrittenScene<'a>,
        track: &str,
        source: Option<&str>,
    ) -> Rendered<Option<ChordSource>> {
        self.followed_clip(scene, track, source)?
            .map(|clip| ChordSource::of(&clip))
            .transpose()
    }

    /// When the tune sounds on the track a musician reads it from, in a written-out scene, or None.
    pub fn tune_heard(
        &self,
        scene: &WrittenScene<'a>,
        track: &str,
        source: Option<&str>,
    ) -> Rendered<Option<TuneSource>> {
        self.followed_clip(scene, track, source)?
            .map(|clip| TuneSource::of(&clip))
            .transpose()
    }

    /// Whether a track's clip in a written-out scene plays a drum pattern.
    pub fn plays_drums(&self, scene: &WrittenScene<'_>, track: &str) -> bool {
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
