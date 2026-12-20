// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Playing a track's clip in a scene: its patterns, laid end to end, passed
//! through repeat times, or for a looping clip as many times as fill its scene, cut where the scene ends.

use std::cell::OnceCell;
use std::collections::HashMap;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format;
use llamatron_model::file::constants::file_format::{GeneratorKind, GeneratorRestart, ShapeWords};
use llamatron_model::objects::clip::settings::MAX_CLIP_REPEAT;
use llamatron_model::objects::clip::{self, ClipSlot};
use llamatron_model::objects::generators::chords::{self, ChordsMode};
use llamatron_model::objects::generators::musician::TUNE_FROM;
use llamatron_model::objects::generators::shapes::SWELL_ACCENT;
use llamatron_model::objects::generators::{GeneratorSettings, CHORDS_FROM, RESTART};
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::pattern::{Pattern, TIME_SIGNATURE};
use llamatron_model::objects::{scene, setlist, track};
use llamatron_model::values::scale::Scale;
use llamatron_strings::errors;
use llamatron_synthesis::synth::oscillators::speech::SpeechCue;

use crate::chord_source::ChordSource;
use crate::clip::{Clip, ControlChange};
use crate::error::{refused, Rendered};
use crate::fades::{pattern_fades, ClipFade, ClipSpan, FadePair, PatternFades};
use crate::generators::accompaniment::guitar::{ChordedGuitar, Guitar, GuitarPlace};
use crate::generators::accompaniment::keys_band::KeysBand;
use crate::generators::accompaniment::Technique;
use crate::generators::arp::Arp;
use crate::generators::chords::{ChordsPlan, Continuation};
use crate::generators::musician::{Musician, MusicianContext};
use crate::generators::phrasing::Phrasing;
use crate::generators::timing::TimingGenerator;
use crate::generators::{Generator, GeneratorContext};
use crate::keyswitch::{switch_notes, SwitchNote, SwitchedSlots};
use crate::morph::{morph_controls, Blend};
use crate::order::{ordered_patterns, SeededRandom, StepOrder};
use crate::pattern_player::{Pass, PassCall, PassUse, PatternPlayer, PatternPlayerContext};
use crate::pattern_plays::{PatternPlay, PatternPlays};
use crate::realizer::generator_steps::{GeneratorRunId, GeneratorStep};
use crate::realizer::{ClipLocation, SceneRepeat, SongRealizer};
use crate::registers::{draw_place, DrawAccess};
use crate::said_lines::{count_said, line_cues, Cueing, LineCue, PassCounts, WordsLines};
use crate::shapes::{
    shape_values, ClipLoudness, ClipShapes, PlacedRamp, PlacedShape, PlacedVelocity, ShapeParts,
    StoredLoudness, PLACED_SHAPES, SHAPES,
};
use crate::sound::Playable;
use crate::timing::note_starts;

const PROBABILITY_SEED: &str = "{seed}/{scene}/{track}";
const DIRECTION_SEED: &str = "{seed}/{scene}/{track}/direction";
const PATTERN_ORDER_SEED: &str = "{seed}/{scene}/{track}/pattern order";
const MORPH_DIRECTION_SEED: &str = "{seed}/{scene}/{track}/morph direction";
/// A morph's amount on its last repeat: all of the target.
const FULL_MORPH: i128 = 100;

pub(crate) struct ClipSlotPlayer<'r, 'a> {
    realizer: &'r SongRealizer<'a>,
    scene: &'r SceneRepeat<'a>,
    track: TrackId,
    clip_slot: &'a ClipSlot,
    // How the clip's steps meet the draws: counting what they draw, or reading the scene's timeline.
    registers: &'r DrawAccess,
    // The track's instrument and the first pattern the clip plays, each found in the set the first time it is asked
    // for and cached while the clip is played, or None where the set has none.
    instrument: OnceCell<Option<&'a Instrument>>,
    first_pattern: OnceCell<Option<&'a Pattern>>,
}

impl<'r, 'a> ClipSlotPlayer<'r, 'a> {
    pub(crate) fn new(
        realizer: &'r SongRealizer<'a>,
        at: ClipLocation<'r, 'a>,
        clip_slot: &'a ClipSlot,
        registers: &'r DrawAccess,
    ) -> ClipSlotPlayer<'r, 'a> {
        ClipSlotPlayer {
            realizer,
            scene: at.scene,
            track: at.track,
            clip_slot,
            registers,
            instrument: OnceCell::new(),
            first_pattern: OnceCell::new(),
        }
    }

    /// The track's instrument, or None where it names none the set has.
    fn instrument(&self) -> Rendered<Option<&'a Instrument>> {
        if let Some(found) = self.instrument.get() {
            return Ok(*found);
        }
        let track = self.realizer.track(self.track)?;
        let song = self.realizer.song();
        let found = song.instrument_of(track);
        Ok(*self.instrument.get_or_init(|| found))
    }

    /// The first pattern the clip plays, refused where the set has none of its name.
    fn first_pattern(&self) -> Rendered<&'a Pattern> {
        let setlist = self.realizer.setlist();
        let found = self
            .first_pattern
            .get_or_init(|| setlist.pattern(&self.clip_slot.first_pattern_name()));
        found.ok_or_else(|| {
            crate::error::RenderError::Refused(errors::ERR_CLIP_PATTERN_MISSING.to_string())
        })
    }

    /// The finished clip.
    pub(crate) fn play(&self) -> Rendered<Clip> {
        let setlist = self.realizer.setlist();
        let track = self.realizer.track(self.track)?;
        let scale = self.clip_scale()?;
        let counting = self.registers.is_counting();
        let resets = draw_places(&self.clip_slot.get(&clip::RESET_DRAWS));
        if !resets.is_empty() && self.scene.first_play {
            self.registers.as_clip_starts(&resets);
        }
        // A clip played to count its draws grabs nothing, hears no drift, and runs through no generator or shape, none of which
        // changes what its steps draw or how long it lasts.
        let grab_track = self.clip_slot.own(&clip::GRAB_TRACK).filter(|_| !counting);
        let grab = match grab_track {
            Some(other) => self.realizer.grab_source(self.scene, self.track, other)?,
            None => None,
        };
        let player = PatternPlayer::new(PatternPlayerContext {
            setlist,
            song: self.realizer.song(),
            track,
            scene_number: self.scene.number,
            scale_name: self.scale_name(),
            pattern_cache: self.realizer.pattern_cache(),
        })
        .grabbing(scale, grab)
        .hearing(if counting { None } else { self.realizer.hearing(self.scene, self.track)? })
        .redrawing(self.realizer.redrawing());
        // A looping clip that a step of its pattern can stop is never cut to its scene nor made to fill it.
        let looping = self.realizer.fills_its_scene(self.scene, self.track);
        let fill = if looping { Some(self.realizer.scene_length(self.scene)?) } else { None };
        let PlayedPasses { clip, keyswitches: switched, plays } =
            self.play_passes(&player, scale, fill)?;
        let controls = clip.controls.clone();
        let clip = if counting { clip } else { self.shaped(self.through_generators(clip)?)? };
        let sounds = finished_sounds(&clip, looping, fill)?;
        // A looping clip is cut where its scene ends; one that doesn't loop sends all it played.
        let end = match fill {
            Some(fill) => fill,
            None => clip.total_length()?,
        };
        let controls = self.sent_controls(&controls, end)?;
        let keyswitches = self.switch_notes(&switched, end)?;
        let fades = if counting { Vec::new() } else { self.fades(&plays, end)? };
        // A clip carries its pattern's own time signature, if it has one, for the bars a DAW draws.
        let signature = self.first_pattern()?.own(&TIME_SIGNATURE);
        let mut finished = Clip {
            name: Some(self.clip_slot.display_name()),
            sounds,
            scale,
            length: None,
            note_length: None,
            looping,
            time_signature: signature,
            controls,
            keyswitches,
            fades,
            plays: PatternPlays(plays),
            lines: Vec::new(),
        };
        if !counting {
            finished.lines = self.line_cues(&finished, end)?;
        }
        Ok(finished)
    }

    /// The pieces of Words each pass of the clip says, as the track's sound cues them, the count going on from those
    /// the track said in the scene's plays before this one since the scene was launched.
    fn line_cues(&self, clip: &Clip, clip_end: Rational) -> Rendered<Vec<LineCue>> {
        let setlist = self.realizer.setlist();
        let cue =
            self.instrument()?.map_or(SpeechCue::EachPass, |found| Sound::of(found).speech_cue());
        let note_starts = match cue {
            SpeechCue::EachPass => Vec::new(),
            SpeechCue::EachNote => note_starts(clip)?,
        };
        let words_of = |name: &str| WordsLines {
            first: setlist.first_words_line(name, cue),
            count: setlist.words_line_count(name, cue),
        };
        let mut before = PassCounts::new();
        for earlier in self.realizer.clips_since_launch(self.scene, self.track)? {
            count_said(&mut before, &earlier.plays.0, &earlier.lines);
        }
        let cueing = Cueing { cue, note_starts, before };
        Ok(line_cues(&clip.plays.0, clip_end, words_of, &cueing))
    }

    /// The fades the clip plays with: its scene's across the scene's whole play, every repeat together, and those of
    /// the patterns it plays, each fade's bars the song's.
    fn fades(&self, plays: &[PatternPlay], clip_end: Rational) -> Rendered<Vec<ClipFade>> {
        let bar = self.realizer.time_signature().bar_length();
        let scene = FadePair::of(self.scene.scene, &scene::FADE_IN, &scene::FADE_OUT, bar);
        let play = self.scene_play(clip_end)?;
        let mut fades = scene.across(play, play.end.max(clip_end));
        let setlist = self.realizer.setlist();
        let of_pattern =
            |name: &str| setlist.pattern(name).map(|found| PatternFades::of(found, bar));
        fades.extend(pattern_fades(plays, of_pattern));
        Ok(fades)
    }

    /// Where the scene's whole play, every repeat together, starts and ends, from the clip's start.
    fn scene_play(&self, clip_length: Rational) -> Rendered<ClipSpan> {
        let whole_scene = Some(GeneratorRestart::OnNewScene);
        let before = self.realizer.run_offset(self.scene, whole_scene)?;
        let span = self.realizer.run_span(self.scene, whole_scene, clip_length)?;
        Ok(ClipSpan { start: Rational::ZERO - before, end: span - before })
    }

    /// The keyswitch notes the clip sends before it ends, in time order: each slot's note in the track's instrument, cut at
    /// the clip's end. A track with no instrument, or one playing through FluidSynth, which would sound each as a note,
    /// sends none; the notes are the instrument's as written, which no scale, transposing or generator reaches.
    fn switch_notes(&self, switched: &[SwitchedSlots], end: Rational) -> Rendered<Vec<SwitchNote>> {
        if switched.is_empty() {
            return Ok(Vec::new());
        }
        Ok(match self.instrument()? {
            Some(instrument) if !instrument.uses_fluidsynth() => {
                switch_notes(switched, &instrument.keyswitch_notes(), end)
            }
            _ => Vec::new(),
        })
    }

    /// The CC values the track sends before the clip ends, each lane turned into the track's CC number; a lane the track
    /// has no number for sends nothing.
    fn sent_controls(
        &self,
        controls: &[ControlChange],
        end: Rational,
    ) -> Rendered<Vec<ControlChange>> {
        let track = self.realizer.track(self.track)?;
        let numbers = track.get(&track::CC);
        Ok(controls
            .iter()
            .filter(|control| control.time < end)
            .filter_map(|control| {
                numbers
                    .get(control.number as usize)
                    .copied()
                    .flatten()
                    .map(|number| ControlChange { number, ..*control })
            })
            .collect())
    }

    /// The clip after each generator of its generators, in order; a generator that moves pitches leaves a drum pattern alone,
    /// since moving a drum note changes the drum.
    fn through_generators(&self, clip: Clip) -> Rendered<Clip> {
        let steps = self.realizer.generator_steps(self.scene, self.track)?;
        if steps.is_empty() || clip.total_length()? == Rational::ZERO {
            return Ok(clip);
        }
        let mut clip = clip;
        let mut times: HashMap<(GeneratorKind, String), i64> = HashMap::new();
        // Each step is counted along all of the clip's generators for its seed, whether or not it runs.
        for (index, step) in steps.iter().enumerate() {
            // A progression and a Follow Chords leave a drum pattern alone, since moving a drum note changes the drum.
            if step.kind == GeneratorKind::Chords
                && self.realizer.plays_drums(self.scene, self.track)
            {
                continue;
            }
            let run = (step.kind, step.name.clone());
            let times_before = times.get(&run).copied().unwrap_or(0);
            let key = GeneratorRunId { kind: step.kind, name: step.name.clone(), times_before };
            let Some(mut generator) = self.generator_of(step, index, &key)? else {
                continue;
            };
            times.insert(run, times_before + 1);
            clip = generator.generate(&clip)?;
            self.realizer.cache_end_state(self.clip_at(), key, generator.end_state());
        }
        Ok(clip)
    }

    /// The generator a step of the clip's generators runs, made from its settings: where it carries on from, its seed along
    /// the clip's generators, and what it follows; None for a kind that does not run as a step.
    fn generator_of(
        &self,
        step: &GeneratorStep,
        index: usize,
        key: &GeneratorRunId,
    ) -> Rendered<Option<Generator>> {
        let bar = self.realizer.time_signature().bar_length();
        let generator = match step.kind {
            GeneratorKind::Chords => {
                let settings = ChordsPlan::of(&step.settings);
                let restart = settings.restart();
                let continuation = self.realizer.continuation(self.clip_at(), key, restart)?;
                let followed = match step.settings.get(&chords::MODE) {
                    ChordsMode::FollowProgression => self.realizer.chords_followed(
                        self.scene,
                        self.track,
                        settings.chords_from(),
                    )?,
                    _ => None,
                };
                Generator::Chords(settings.make_generator(bar, &continuation, followed))
            }
            GeneratorKind::Accompaniment => self.accompaniment_of(step, index, key)?,
            GeneratorKind::Musician => self.musician_of(step, index, bar)?,
            GeneratorKind::Phrasing => Generator::Phrasing(Phrasing::of(&step.settings, bar)?),
            GeneratorKind::Timing => {
                let continuation = self.continuation_of(step, key)?;
                let timing = TimingGenerator::of(
                    &step.settings,
                    self.pattern_step()?,
                    bar,
                    continuation.offset,
                )?;
                if self.realizer.glides_on(self.track) {
                    Generator::Timing(timing)
                } else {
                    Generator::Timing(timing.without_glide())
                }
            }
            // A shape works on the finished clip, a Hocket deals its notes out as the clip is finished and a drift is
            // heard by the clip's steps: none of them runs as a step of the clip's generators.
            GeneratorKind::Shapes | GeneratorKind::Hocket | GeneratorKind::Drift => {
                return Ok(None)
            }
            GeneratorKind::Arp => {
                let seed =
                    self.realizer.generator_step_seed(self.scene, self.track, index as i128)?;
                let continuation = self.continuation_of(step, key)?;
                let place = GeneratorContext {
                    bar,
                    beat: self.realizer.time_signature().beat_length(),
                    seed,
                };
                Generator::Arp(Box::new(Arp::of(
                    &step.settings,
                    self.pattern_step()?,
                    &place,
                    continuation.state,
                )?))
            }
        };
        Ok(Some(generator))
    }

    /// An Accompaniment step's generator, as its Mode says: a guitar; nothing that changes the notes for one that
    /// strums, since the chords are strummed at the very end; or the keys/band figures, over the chords the track
    /// Chords from names unless the clip plays drums.
    fn accompaniment_of(
        &self,
        step: &GeneratorStep,
        index: usize,
        key: &GeneratorRunId,
    ) -> Rendered<Generator> {
        let signature = self.realizer.time_signature();
        let generator = match Technique::of(&step.settings) {
            Technique::Strum => Generator::Unchanged,
            Technique::Guitar => self.guitar_of(step, index, key)?,
            Technique::KeysBand => {
                let place = GeneratorContext {
                    bar: signature.bar_length(),
                    beat: signature.beat_length(),
                    seed: None,
                };
                let chords = self.chords_named_by(step)?;
                Generator::KeysBand(KeysBand::of(&step.settings, &place, chords))
            }
        };
        Ok(generator)
    }

    /// An Accompaniment step's guitar, with its seed along the clip's generators and where it carries on from, over the
    /// chords the track Chords from names unless the clip plays drums.
    fn guitar_of(
        &self,
        step: &GeneratorStep,
        index: usize,
        key: &GeneratorRunId,
    ) -> Rendered<Generator> {
        let seed = self.realizer.generator_step_seed(self.scene, self.track, index as i128)?;
        let continuation = self.continuation_of(step, key)?;
        let place = GuitarPlace {
            bar_length: self.realizer.time_signature().bar_length(),
            tempo: self.tempo(),
            seed,
            offset: continuation.offset,
        };
        let guitar = Guitar::of(&step.settings, &place)?;
        Ok(Generator::Guitar(ChordedGuitar { guitar, chords: self.chords_named_by(step)? }))
    }

    /// The chords of the track a step's Chords from names, or None where it names none or the clip plays drums.
    fn chords_named_by(&self, step: &GeneratorStep) -> Rendered<Option<ChordSource>> {
        if self.realizer.plays_drums(self.scene, self.track) {
            return Ok(None);
        }
        let chords_from = step.settings.own(&CHORDS_FROM);
        self.realizer.chords_followed(self.scene, self.track, chords_from)
    }

    /// A Musician step's generator: its section, the chords it follows unless it plays drums, the tune it hears, and its
    /// seed along the clip's generators.
    fn musician_of(
        &self,
        step: &GeneratorStep,
        index: usize,
        bar: Rational,
    ) -> Rendered<Generator> {
        let chords_from = step.settings.own(&CHORDS_FROM);
        let tune_from = step.settings.own(&TUNE_FROM);
        let chords = match self.realizer.plays_drums(self.scene, self.track) {
            true => None,
            false => self.realizer.chords_followed(self.scene, self.track, chords_from)?,
        };
        let surroundings = MusicianContext {
            section: self.scene.scene.own(&scene::SECTION).map(|kind| kind.word().to_string()),
            chords,
            tune: self.realizer.tune_heard(self.scene, self.track, tune_from)?,
        };
        let seed = self.realizer.generator_step_seed(self.scene, self.track, index as i128)?;
        let place =
            GeneratorContext { bar, beat: self.realizer.time_signature().beat_length(), seed };
        Ok(Generator::Musician(Box::new(Musician::of(&step.settings, &place, surroundings))))
    }

    /// The clip being played, by where it is.
    fn clip_at(&self) -> ClipLocation<'r, 'a> {
        ClipLocation { scene: self.scene, track: self.track }
    }

    /// Where a step of the clip's generators carries on from, as its Restart setting says.
    fn continuation_of(
        &self,
        step: &GeneratorStep,
        key: &GeneratorRunId,
    ) -> Rendered<Continuation> {
        self.realizer.continuation(self.clip_at(), key, step.restart())
    }

    /// The clip with its Density, Swell and Articulate laid over it, the last Shapes generator of each its generators name, else
    /// the clip's own Density or Articulate, else its scene's; and with how loud the clip and its scene play.
    fn shaped(&self, clip: Clip) -> Rendered<Clip> {
        let signature = self.realizer.time_signature();
        let bar = signature.bar_length();
        let mut named: HashMap<&str, GeneratorSettings> = HashMap::new();
        for step in self.realizer.generator_steps(self.scene, self.track)?.iter() {
            if step.kind != GeneratorKind::Shapes {
                continue;
            }
            for shape in SHAPES {
                if shape_values(ShapeParts::of(&step.settings, shape, bar), 0).is_some() {
                    named.insert(shape, step.settings.clone());
                }
            }
        }
        let clip_length = clip.total_length()?;
        let scene_length = self.realizer.scene_length(self.scene)?;
        let mut placed: HashMap<&str, PlacedShape> = HashMap::new();
        for shape in SHAPES {
            if let Some(settings) = named.get(shape) {
                let accent = match *shape {
                    ShapeWords::SWELL => settings.get(&SWELL_ACCENT),
                    _ => 0,
                };
                let restart = settings.own(&RESTART);
                let span = self.realizer.run_span(self.scene, restart, clip_length)?;
                let offset = self.realizer.run_offset(self.scene, restart)?;
                if let Some(values) = shape_values(ShapeParts::of(settings, shape, bar), accent) {
                    placed.insert(shape, PlacedShape { values, span, offset });
                }
            } else if PLACED_SHAPES.contains(shape) {
                if let Some(values) = shape_values(ShapeParts::of(self.clip_slot, shape, bar), 0) {
                    placed.insert(shape, PlacedShape::from_the_start(values, clip_length));
                } else if let Some(values) =
                    shape_values(ShapeParts::of(self.scene.scene, shape, bar), 0)
                {
                    placed.insert(shape, PlacedShape::from_the_start(values, scene_length));
                }
            }
        }
        let velocity = self.placed_velocity(clip_length, scene_length, bar)?;
        if placed.is_empty() && velocity.is_none() {
            return Ok(clip);
        }
        let reshaping = ClipShapes {
            density: placed.remove(ShapeWords::DENSITY),
            swell: placed.remove(ShapeWords::SWELL),
            articulate: placed.remove(ShapeWords::ARTICULATE),
            velocity,
            span: clip_length,
            bar,
            beat: signature.beat_length(),
        };
        let sounds = reshaping.reshaped(&clip.resolved_sounds()?);
        Ok(Clip { sounds, ..clip })
    }

    /// How loud the clip plays over its time, or None where every note plays as written: a ramp whose bars the scene gives
    /// counted across the scene's whole play, every repeat together, and one whose bars the clip gives over the clip's own.
    fn placed_velocity(
        &self,
        clip_length: Rational,
        scene_length: Rational,
        bar: Rational,
    ) -> Rendered<Option<PlacedVelocity>> {
        let track = self.realizer.track(self.track)?;
        let percent = |value: i64| Rational::whole(i128::from(value));
        let velocity = ClipLoudness::of(
            &StoredLoudness::of(self.scene.scene, bar),
            &StoredLoudness::of(self.clip_slot, bar),
            track.own(&track::VELOCITY).map(percent),
        );
        if velocity.changes_nothing() {
            return Ok(None);
        }
        let scene_play = self.scene_play(clip_length)?;
        let ramp_in = velocity.ramp_in.map(|ramp| PlacedRamp {
            start: ramp.start,
            end: ramp.end,
            span: ramp.over,
            begins: if ramp.of_clip { Rational::ZERO } else { scene_play.start },
        });
        let ramp_out = match velocity.ramp_out {
            None => None,
            Some(ramp) => {
                let end = if !ramp.of_clip {
                    scene_play.end
                } else if self.clip_slot.get(&clip::LOOP) {
                    scene_length
                } else {
                    clip_length
                };
                Some(PlacedRamp {
                    start: ramp.start,
                    end: ramp.end,
                    span: ramp.over,
                    begins: end - ramp.over,
                })
            }
        };
        Ok(Some(PlacedVelocity { level: velocity.level, ramp_in, ramp_out }))
    }

    /// The scene's tempo, or the song's where the scene sets none.
    fn tempo(&self) -> llamatron_math::Number {
        llamatron_math::Number::Exact(self.realizer.scene_tempo(self.scene))
    }

    /// The step size of the pattern the clip plays.
    pub(crate) fn pattern_step(&self) -> Rendered<Rational> {
        let setlist = self.realizer.setlist();
        Ok(setlist.pattern_step_size(self.first_pattern()?))
    }

    /// The scale the clip plays in: its own, or else its scene's, which is the song's when the scene has none.
    fn scale_name(&self) -> Option<String> {
        self.clip_slot.own(&clip::SCALE).or_else(|| self.scene.scale_name.clone())
    }

    /// The clip's scale rooted at the octave of the first note its pattern plays, or None where nothing gives it one.
    fn clip_scale(&self) -> Rendered<Option<Scale>> {
        let Some(name) = self.scale_name() else {
            return Ok(None);
        };
        let setlist = self.realizer.setlist();
        let named = setlist.named_scale(&name).ok_or_else(|| {
            refused(errors::ERR_SCENE_NO_SUCH_SCALE, &[(file_format::SongWords::SCALE, &name)])
        })?;
        let pattern = self.first_pattern()?;
        let octave = pattern.first_octave().unwrap_or(setlist.get(&setlist::DEFAULT_OCTAVE));
        named
            .scale_at(octave)
            .map(Some)
            .map_err(|problem| crate::error::RenderError::Refused(problem.into_message()))
    }

    fn seed_for(&self, template: &str) -> Option<String> {
        let seed = self.realizer.seed()?;
        Some(
            template
                .replace("{seed}", &seed.to_string())
                .replace("{scene}", &self.scene.number.to_string())
                .replace("{track}", &self.realizer.song().track_name(self.track)),
        )
    }

    /// What the clip plays before any generators: its repeats, or enough passes to fill a length, cut there.
    fn play_passes(
        &self,
        player: &PatternPlayer<'_>,
        scale: Option<Scale>,
        fill: Option<Rational>,
    ) -> Rendered<PlayedPasses> {
        let mut rolls = SeededRandom::new(self.seed_for(PROBABILITY_SEED));
        let mut order = StepOrder::new(SeededRandom::new(self.seed_for(DIRECTION_SEED)));
        let mut pattern_rolls = SeededRandom::new(self.seed_for(PATTERN_ORDER_SEED));
        let mut target_order =
            StepOrder::new(SeededRandom::new(self.seed_for(MORPH_DIRECTION_SEED)));
        let repeat = self.clip_slot.get(&clip::REPEAT);
        // A looping clip that a step of its pattern can stop plays until the step's statement holds, giving up after the
        // most passes a clip can repeat.
        let most = if fill.is_none() && self.clip_slot.get(&clip::LOOP) {
            MAX_CLIP_REPEAT
        } else {
            repeat
        };
        let mut so_far = ClipSoFar::default();
        let mut plays = Vec::new();
        let mut place = 0;
        loop {
            let going = match fill {
                None => place < most,
                Some(fill) => so_far.length < fill,
            };
            if !going {
                break;
            }
            let names = ordered_patterns(
                &self.clip_slot.get(&clip::PATTERNS),
                self.clip_slot.own(&clip::PATTERN_ORDER).map(ClosedSet::word),
                place,
                &mut pattern_rolls,
            );
            let start = so_far.length;
            let pass = PassPatterns { names, start };
            let mut passing = PassTools { player, rolls: &mut rolls, order: &mut order };
            let played = self.play_patterns(&mut passing, &pass, &mut plays)?;
            let mut aiming = PassTools { player, rolls: &mut rolls, order: &mut target_order };
            let morph = MorphPosition { place: place % repeat, repeat, scale, start };
            let played = self.morphed(played, &mut aiming, &morph)?;
            if played.length == Rational::ZERO {
                break;
            }
            // Ties at the start of this pass hold the note the passes so far ended with.
            so_far.hold_ties(played.tied_from_before);
            let done = played.done;
            so_far.add(played);
            place += 1;
            if done {
                break;
            }
        }
        let clip = Clip::of(so_far.sounds, scale).with_controls(so_far.controls);
        let clip = match fill {
            Some(fill) if fill != Rational::ZERO => clip.section(Rational::ZERO, fill)?,
            _ => clip,
        };
        if let Some(fill) = fill {
            plays.retain(|play: &PatternPlay| play.place.start < fill);
            for play in &mut plays {
                play.place.end = play.place.end.min(fill);
            }
        }
        Ok(PlayedPasses { clip, keyswitches: so_far.keyswitches, plays })
    }

    /// A pass part way through the clip's morph into its target: the target, played in the clip's direction or its own and
    /// keeping its place from pass to pass, comes in further each repeat, from none of it on the first to all on the last. A
    /// pass a statement cut short, or one with no positions, is left as it played.
    fn morphed(
        &self,
        played: Pass,
        aiming: &mut PassTools<'_, '_>,
        morph: &MorphPosition,
    ) -> Rendered<Pass> {
        let MorphPosition { place, repeat, scale, start } = *morph;
        let player = aiming.player;
        let Some(target_name) = self.clip_slot.own(&clip::MORPH_TO) else {
            return Ok(played);
        };
        let mut length = Rational::ZERO;
        for name in self.clip_slot.get(&clip::PATTERNS) {
            length = length + player.pattern_length(player.pattern(&name)?);
        }
        // A morph needs two repeats or more, which the file holds it to; one repeat has no pass to morph across.
        if played.length != length || played.sounds.is_empty() || repeat < clip::MIN_MORPH_REPEAT {
            return Ok(played);
        }
        let mode = self.clip_slot.get(&clip::MORPH_STYLE);
        let direction = self.clip_slot.own(&clip::DIRECTION);
        let target_call = PassCall {
            pattern_name: &target_name,
            direction,
            start,
            registers: self.registers,
            pass_use: PassUse::Target,
        };
        let aimed = player.play_pass(&target_call, aiming.rolls, aiming.order)?;
        let target =
            Clip::of(aimed.sounds, scale).with_controls(aimed.controls).looped_to(played.length)?;
        let clip = Clip::of(played.sounds.clone(), scale).with_controls(played.controls.clone());
        let amount =
            Rational::new(place as i128, (repeat - 1) as i128) * Rational::whole(FULL_MORPH);
        let blend = Blend { target: &target, amount, mode };
        let (start, end) = blend.region(&clip)?;
        let controls = morph_controls(&clip, &target, start, end)?;
        let sounds = Clip::of(blend.sounds(&clip)?, scale).played_sounds()?;
        Ok(Pass { sounds, controls, ..played })
    }

    /// One pass through the clip's patterns in the order given, each played whole after the one before, and where each
    /// played added to the plays so far.
    fn play_patterns(
        &self,
        passing: &mut PassTools<'_, '_>,
        pass: &PassPatterns,
        plays: &mut Vec<PatternPlay>,
    ) -> Rendered<Pass> {
        let (names, start) = (&pass.names, pass.start);
        let player = passing.player;
        let direction = self.clip_slot.own(&clip::DIRECTION);
        let place_of = |name: &str, start: Rational, played: &Pass| PatternPlay {
            name: name.to_string(),
            place: ClipSpan { start, end: start + played.length },
            steps: played.steps.clone(),
        };
        if names.len() == 1 {
            let call = PassCall {
                pattern_name: &names[0],
                direction,
                start,
                registers: self.registers,
                pass_use: PassUse::Played,
            };
            let played = player.play_pass(&call, passing.rolls, passing.order)?;
            plays.push(place_of(&names[0], start, &played));
            return Ok(played);
        }
        let mut so_far = ClipSoFar::default();
        let mut tied_from_before = Rational::ZERO;
        let mut done = false;
        for (place, name) in names.iter().enumerate() {
            let call = PassCall {
                pattern_name: name,
                direction,
                start: start + so_far.length,
                registers: self.registers,
                pass_use: PassUse::Played,
            };
            let played = player.play_pass(&call, passing.rolls, passing.order)?;
            plays.push(place_of(name, call.start, &played));
            // The first pattern's ties belong to whatever played before the whole pass; a later one's hold the note
            // the patterns so far ended with.
            if place == 0 {
                tied_from_before = played.tied_from_before;
            } else {
                so_far.hold_ties(played.tied_from_before);
            }
            let (length, stopped) = (played.length, played.done);
            so_far.add(played);
            if stopped || length != player.pattern_length(player.pattern(name)?) {
                done = stopped;
                break;
            }
        }
        Ok(Pass {
            sounds: so_far.sounds,
            tied_from_before,
            length: so_far.length,
            done,
            controls: so_far.controls,
            keyswitches: so_far.keyswitches,
            steps: Vec::new(),
        })
    }
}

/// What a clip's passes played: the clip, the keyswitch slots its steps chose, and each time a pattern played in it.
struct PlayedPasses {
    clip: Clip,
    keyswitches: Vec<SwitchedSlots>,
    plays: Vec<PatternPlay>,
}

/// One pass's patterns, in the order they play, and where the pass starts in the clip.
struct PassPatterns {
    names: Vec<String>,
    start: Rational,
}

/// What plays a pass: the pattern player, the draws of its steps' Probability, and the order it walks its steps in.
struct PassTools<'p, 'd> {
    player: &'d PatternPlayer<'p>,
    rolls: &'d mut SeededRandom,
    order: &'d mut StepOrder,
}

/// Where a pass stands in the clip's morph: its place among the clip's repeats and how many there are, the clip's
/// scale, and when the pass starts.
struct MorphPosition {
    place: i64,
    repeat: i64,
    scale: Option<Scale>,
    start: Rational,
}

/// What the passes played so far add up to: their sounds end to end, their controls and keyswitches each moved to
/// where its pass starts, and their length.
#[derive(Default)]
struct ClipSoFar {
    sounds: Vec<Playable>,
    controls: Vec<ControlChange>,
    keyswitches: Vec<SwitchedSlots>,
    length: Rational,
}

impl ClipSoFar {
    /// The note still sounding where the passes end, and a keyswitch held there, last for the ties a new pass starts
    /// with; a pass that starts with none changes nothing.
    fn hold_ties(&mut self, tied: Rational) {
        if tied > Rational::ZERO {
            self.sounds = tied_on(std::mem::take(&mut self.sounds), tied);
            held_on(&mut self.keyswitches, self.length, tied);
        }
    }

    /// A pass added after the passes so far.
    fn add(&mut self, played: Pass) {
        let start = self.length;
        self.sounds.extend(played.sounds);
        let controls = played.controls.iter();
        self.controls.extend(controls.map(|control| control.moved_by(start)));
        let keyswitches = played.keyswitches.iter();
        self.keyswitches.extend(keyswitches.map(|slots| slots.moved_by(start)));
        self.length = start + played.length;
    }
}

/// The sounds a clip finishes with: a looping clip's cut where its scene ends, and the whole of what any other clip played.
fn finished_sounds(clip: &Clip, looping: bool, fill: Option<Rational>) -> Rendered<Vec<Playable>> {
    let Some(fill) = fill.filter(|_| looping) else {
        return clip.played_sounds();
    };
    if fill <= Rational::ZERO {
        return Ok(Vec::new());
    }
    if clip.total_length()? == fill {
        return clip.played_sounds();
    }
    Ok(clip.section(Rational::ZERO, fill)?.sounds)
}

/// A clip's sounds with the note still sounding at their end held for extra longer, for ties that follow; a rest at the end
/// means nothing sounds, unless it is the rest of a pass of ties after a held note that sounds through it.
fn tied_on(mut sounds: Vec<Playable>, extra: Rational) -> Vec<Playable> {
    let Some(last) = sounds.last().cloned() else {
        return sounds;
    };
    let place = last.place();
    let held = match &last {
        Playable::Note(_) | Playable::Chord { .. } => {
            Playable::held(last.lasting(Some(place + extra)), place)
        }
        Playable::Held { sound, .. } if place <= sound.place() => {
            Playable::held(sound.lasting(Some(sound.place() + extra)), place)
        }
        Playable::Rest(_) => return held_through_rests(sounds, extra),
        _ => return sounds,
    };
    let end = sounds.len() - 1;
    sounds[end] = held;
    sounds
}

fn held_through_rests(mut sounds: Vec<Playable>, extra: Rational) -> Vec<Playable> {
    let mut first_rest = sounds.len();
    let mut resting = Rational::ZERO;
    while first_rest > 0 && sounds[first_rest - 1].is_rest() {
        first_rest -= 1;
        resting = resting + sounds[first_rest].place();
    }
    if first_rest == 0 {
        return sounds;
    }
    let Playable::Held { length, sound } = &sounds[first_rest - 1] else {
        return sounds;
    };
    if sound.place() != *length + resting {
        return sounds;
    }
    sounds[first_rest - 1] = Playable::held(sound.lasting(Some(sound.place() + extra)), *length);
    sounds
}

/// The places of the draws named, each once, in order.
pub(crate) fn draw_places(names: &[String]) -> Vec<usize> {
    let mut places: Vec<usize> = names.iter().filter_map(|name| draw_place(name)).collect();
    places.sort();
    places.dedup();
    places
}

/// A keyswitch still held where the passes so far ended, lengthened by the ties a new pass starts with, as its note is.
fn held_on(switched: &mut [SwitchedSlots], end: Rational, tied: Rational) {
    if let Some(last) = switched.last_mut().filter(|last| last.end == end) {
        last.end = end + tied;
    }
}
