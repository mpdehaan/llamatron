// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Playing a track's clip in a scene: its patterns, laid end to end, passed
//! through repeat times, or for a looping clip as many times as fill its scene, cut where the scene ends.

use std::cell::OnceCell;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format;
use llamatron_model::file::constants::file_format::GeneratorKind;
use llamatron_model::objects::choices::ramp::RampPair;
use llamatron_model::objects::clip::{self, ClipSlot};
use llamatron_model::objects::generators::chords::{self, ChordsMode};
use llamatron_model::objects::generators::CHORDS_FROM;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::pattern::{Pattern, STEP_SIZE};
use llamatron_model::objects::{scene, track};
use llamatron_model::values::note::DEFAULT_OCTAVE;
use llamatron_model::values::scale::Scale;
use llamatron_strings::errors;
use llamatron_synthesis::synth::oscillators::speech::SpeechCue;

use crate::chord_source::ChordSource;
use crate::clip::{Clip, ControlChange, Glides};
use crate::clip_loudness::ClipVelocity;
use crate::error::{refused, RenderError, Rendered};
use crate::fades::{ClipFade, ClipSpan, FadePair};
use crate::generators::accompaniment::guitar::{ChordedGuitar, Guitar, GuitarPlace};
use crate::generators::accompaniment::keys_band::KeysBand;
use crate::generators::accompaniment::Technique;
use crate::generators::arp::Arp;
use crate::generators::chords::ChordsPlan;
use crate::generators::phrasing::Phrasing;
use crate::generators::timing::TimingGenerator;
use crate::generators::{Generator, GeneratorContext};
use crate::keyswitch::{switch_notes, SwitchNote, SwitchedSlots};
use crate::morph::{morph_controls, Blend};
use crate::order::{SeededRandom, StepPlaces};
use crate::pattern_player::{Pass, PassCall, PassUse, PatternPlayer, PatternPlayerContext};
use crate::pattern_plays::{PatternPlay, PatternPlays};
use crate::realizer::generator_steps::GeneratorStep;
use crate::realizer::{ClipLocation, SceneRepeat, SongRealizer};
use crate::registers::DrawAccess;
use crate::said_lines::{count_said, line_cues, Cueing, LineCue, PassCounts, WordsLines};
use crate::sound::Playable;
use crate::timing::note_starts;

const PROBABILITY_SEED: &str = "{seed}/{scene}/{track}";
const STEP_ORDER_SEED: &str = "{seed}/{scene}/{track}/direction";
const MORPH_STEP_ORDER_SEED: &str = "{seed}/{scene}/{track}/morph direction";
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
        found.ok_or_else(|| RenderError::Refused(errors::ERR_CLIP_PATTERN_MISSING.to_string()))
    }

    /// The clip's patterns as they play, before its generators.
    fn play_patterns_written(&self) -> Rendered<PlayedPatterns> {
        let setlist = self.realizer.setlist();
        let track = self.realizer.track(self.track)?;
        let scale = self.clip_scale()?;
        // A clip played to count its draws grabs nothing and runs through no generator, neither of which changes what its
        // steps draw or how long it lasts.
        let is_grabbing = !self.registers.is_counting();
        let grab_track = self.clip_slot.own(&clip::GRAB_TRACK).filter(|_| is_grabbing);
        let grab = match grab_track {
            Some(other) => self.realizer.grab_source(self.scene, self.track, other)?,
            None => None,
        };
        let player = PatternPlayer::new(PatternPlayerContext {
            setlist,
            song: self.realizer.song(),
            track,
            scene: self.scene,
            scale_name: self.scale_name(),
            pattern_cache: self.realizer.pattern_cache(),
        })
        .grabbing(scale, grab);
        let looping = self.clip_slot.get(&clip::LOOP);
        let fill = if looping { Some(self.realizer.scene_length(self.scene)?) } else { None };
        let passes = self.play_passes(&player, scale, fill)?;
        Ok(PlayedPatterns { passes, scale, fill })
    }

    /// The clip after its Chords generator and none of its other generators.
    pub(crate) fn play_through_chords(&self) -> Rendered<Clip> {
        let PlayedPatterns { passes, fill, .. } = self.play_patterns_written()?;
        let is_chords = |kind: &GeneratorKind| *kind == GeneratorKind::Chords;
        let clip = self.through_generators(passes.clip, is_chords)?;
        Ok(Clip { sounds: finished_sounds(&clip, fill)?, ..clip })
    }

    /// The finished clip.
    pub(crate) fn play(&self) -> Rendered<Clip> {
        let counting = self.registers.is_counting();
        let PlayedPatterns { passes, scale, fill } = self.play_patterns_written()?;
        let PlayedPasses { clip, keyswitches: switched, plays } = passes;
        let controls = clip.controls.clone();
        let clip = if counting { clip } else { self.through_generators(clip, |_| true)? };
        // A looping clip is cut where its scene ends; one that doesn't loop sends all it played.
        let end = match fill {
            Some(fill) => fill,
            None => clip.total_length()?,
        };
        let clip = if counting { clip } else { self.with_velocity(clip, end)? };
        let sounds = finished_sounds(&clip, fill)?;
        let controls = self.sent_controls(&controls, end)?;
        let keyswitches = self.switch_notes(&switched, end)?;
        let fades = match counting {
            true => Vec::new(),
            false => self.fades(&scene::VOLUME_FADE, end)?.concat(),
        };
        let mut finished = Clip {
            sounds,
            scale,
            length: None,
            note_length: None,
            controls,
            keyswitches,
            fades,
            plays,
            lines: Vec::new(),
        };
        if !counting {
            finished.lines = self.line_cues(&finished, end)?;
        }
        Ok(finished)
    }

    /// The pieces of Words each pass of the clip says, as the track's sound cues them, the count going on from those
    /// the track said in the scene's plays before this one since the scene was launched; none where the track's sound
    /// says no Words.
    fn line_cues(&self, clip: &Clip, clip_end: Rational) -> Rendered<Vec<LineCue>> {
        let Some(speech) = self.instrument()?.filter(|found| found.says_words()) else {
            return Ok(Vec::new());
        };
        let setlist = self.realizer.setlist();
        let cue = Sound::of(speech).speech_cue();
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
            count_said(&mut before, &earlier.plays.played, &earlier.lines);
        }
        let cueing = Cueing { cue, note_starts, before };
        Ok(line_cues(&clip.plays.played, clip_end, words_of, &cueing))
    }

    /// The fades that a scene and a clip declare of one thing, in and out, as the clip plays them: its scene's across the
    /// scene's whole play, every repeat together, and its own across all it plays, each fade's bars the song's.
    fn fades(
        &self,
        declared: &RampPair<WholeKind>,
        clip_end: Rational,
    ) -> Rendered<Vec<Vec<ClipFade>>> {
        let bar = self.realizer.time_signature().bar_length();
        let scene = FadePair::of(self.scene.scene, declared, bar);
        let own = FadePair::of(self.clip_slot, declared, bar);
        let scene_play = self.scene_play()?;
        let clip_play = ClipSpan { start: Rational::ZERO, end: clip_end };
        let scene_fades = scene.across(scene_play, scene_play.end.max(clip_end));
        Ok(vec![scene_fades, own.across(clip_play, clip_end)])
    }

    /// Where the scene's whole play, every repeat together, starts and ends, from the clip's start.
    fn scene_play(&self) -> Rendered<ClipSpan> {
        let before = self.realizer.time_since_launch(self.scene)?;
        let length = self.realizer.launch_length(self.scene)?;
        Ok(ClipSpan { start: Rational::ZERO - before, end: length - before })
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

    /// The clip after each of its generators that is of a kind to run, in order; a generator that moves pitches leaves a
    /// drum pattern alone, since moving a drum note changes the drum.
    fn through_generators(
        &self,
        clip: Clip,
        is_run: impl Fn(&GeneratorKind) -> bool,
    ) -> Rendered<Clip> {
        let steps = self.realizer.generator_steps(self.scene, self.track)?;
        if steps.is_empty() || clip.total_length()? == Rational::ZERO {
            return Ok(clip);
        }
        let mut clip = clip;
        // Each step is counted along all of the clip's generators for its seed, whether or not it runs.
        for (index, step) in steps.iter().enumerate().filter(|(_, step)| is_run(&step.kind)) {
            // A Chords leaves a drum pattern alone, since moving a drum note changes the drum.
            if step.kind == GeneratorKind::Chords
                && self.realizer.plays_drums(self.scene, self.track)
            {
                continue;
            }
            if let Some(generator) = self.generator_of(step, index)? {
                clip = generator.generate(&clip)?;
            }
        }
        Ok(clip)
    }

    /// The generator a step of the clip's generators runs, made from its settings, its seed along the clip's generators, and
    /// what it follows; None for a kind that does not run as a step.
    fn generator_of(&self, step: &GeneratorStep, index: usize) -> Rendered<Option<Generator>> {
        let bar = self.realizer.time_signature().bar_length();
        let generator = match step.kind {
            GeneratorKind::Chords => {
                let settings = ChordsPlan::of(&step.settings);
                let followed = match step.settings.get(&chords::MODE) {
                    ChordsMode::FollowProgression => self.realizer.chords_followed(
                        self.scene,
                        self.track,
                        settings.chords_from(),
                    )?,
                    _ => None,
                };
                Generator::Chords(settings.make_generator(followed))
            }
            GeneratorKind::Accompaniment => self.accompaniment_of(step, index)?,
            GeneratorKind::Phrasing => Generator::Phrasing(Phrasing::of(&step.settings, bar)?),
            GeneratorKind::Timing(part) => {
                let glides = Glides::of(self.realizer.glides_on(self.track));
                let lengths = (self.pattern_step()?, bar);
                TimingGenerator::of(&step.settings, part, glides, lengths)
                    .map_or(Generator::Unchanged, Generator::Timing)
            }
            GeneratorKind::Arp => {
                let seed =
                    self.realizer.generator_step_seed(self.scene, self.track, index as i128)?;
                let place = GeneratorContext {
                    bar,
                    beat: self.realizer.time_signature().beat_length(),
                    seed,
                };
                Generator::Arp(Box::new(Arp::of(&step.settings, self.pattern_step()?, &place)?))
            }
        };
        Ok(Some(generator))
    }

    /// An Accompaniment step's generator, as its Mode says: a guitar; nothing that changes the notes for one that
    /// strums, since the chords are strummed at the very end; or the keys/band figures, over the chords the track
    /// Chords from names unless the clip plays drums.
    fn accompaniment_of(&self, step: &GeneratorStep, index: usize) -> Rendered<Generator> {
        let signature = self.realizer.time_signature();
        let generator = match Technique::of(&step.settings) {
            Technique::Strum => Generator::Unchanged,
            Technique::Guitar => self.guitar_of(step, index)?,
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

    /// An Accompaniment step's guitar, with its seed along the clip's generators, over the chords the track Chords from
    /// names unless the clip plays drums.
    fn guitar_of(&self, step: &GeneratorStep, index: usize) -> Rendered<Generator> {
        let seed = self.realizer.generator_step_seed(self.scene, self.track, index as i128)?;
        let placer = self.clip_slot.note_placer(self.realizer.track(self.track)?);
        let place = GuitarPlace {
            bar_length: self.realizer.time_signature().bar_length(),
            tempo: self.tempo(),
            seed,
            instrument: placer.map(|placer| placer.hand()),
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

    /// The clip, which plays until a time, with its notes as loud as the clip, its scene and its track play them.
    fn with_velocity(&self, clip: Clip, clip_end: Rational) -> Rendered<Clip> {
        let velocity = ClipVelocity {
            levels: vec![
                self.realizer.track(self.track)?.own(&track::VELOCITY),
                self.scene.scene.own(&scene::VELOCITY),
                self.clip_slot.own(&clip::VELOCITY),
            ],
            fades: self.fades(&scene::VELOCITY_FADE, clip_end)?,
        };
        if velocity.is_as_written() {
            return Ok(clip);
        }
        let sounds = velocity.applied_to(&clip.resolved_sounds()?);
        Ok(Clip { sounds, ..clip })
    }

    /// The scene's tempo, or the song's where the scene sets none.
    fn tempo(&self) -> llamatron_math::Number {
        llamatron_math::Number::Exact(self.realizer.scene_tempo(self.scene))
    }

    /// The step size of the pattern the clip plays.
    pub(crate) fn pattern_step(&self) -> Rendered<Rational> {
        Ok(self.first_pattern()?.get(&STEP_SIZE))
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
        let octave = pattern.first_octave().unwrap_or(DEFAULT_OCTAVE);
        Ok(Some(named.scale_at(octave)?))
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

    /// The seed of the choices of a step order: the clip's own, and another for each round of a looping scene, so that an
    /// order that chooses its steps does not make the same choices in every round.
    fn order_seed(&self, template: &str, round: usize) -> Option<String> {
        let seed = self.seed_for(template)?;
        Some(if round == 0 { seed } else { format!("{seed}/{round}") })
    }

    /// What the clip plays before any generators: its repeats, or enough passes to fill a length, cut there.
    fn play_passes(
        &self,
        player: &PatternPlayer<'_>,
        scale: Option<Scale>,
        fill: Option<Rational>,
    ) -> Rendered<PlayedPasses> {
        let mut rolls = SeededRandom::new(self.seed_for(PROBABILITY_SEED));
        let starts = self.realizer.order_places(self.scene, self.track)?;
        let choices = |template| SeededRandom::new(self.order_seed(template, starts.round));
        let mut places = StepPlaces::new(choices(STEP_ORDER_SEED), starts.played.clone());
        let names = self.clip_slot.pass_pattern_names();
        let mut target_places =
            StepPlaces::new(choices(MORPH_STEP_ORDER_SEED), starts.aimed.clone());
        let repeat = self.clip_slot.get(&clip::REPEAT);
        let mut so_far = ClipSoFar::default();
        let mut plays = PatternPlays::default();
        let mut place = 0;
        loop {
            let going = match fill {
                None => place < repeat,
                Some(fill) => so_far.length < fill,
            };
            if !going {
                break;
            }
            let start = so_far.length;
            let mut passing = PassTools {
                player,
                rolls: &mut rolls,
                places: &mut places,
                plays: &mut plays.played,
            };
            let played = self.play_patterns(&mut passing, &names, start)?;
            let mut aiming = PassTools {
                player,
                rolls: &mut rolls,
                places: &mut target_places,
                plays: &mut plays.aimed,
            };
            let morph = MorphPosition { place: place % repeat, repeat, scale, start };
            let played = self.morphed(played, &mut aiming, &morph)?;
            if played.length == Rational::ZERO {
                break;
            }
            // Ties at the start of this pass hold the note the passes so far ended with.
            so_far.hold_ties(played.tied_from_before);
            so_far.add(played);
            place += 1;
        }
        let clip = Clip::of(so_far.sounds, scale).with_controls(so_far.controls);
        let clip = match fill {
            Some(fill) if fill != Rational::ZERO => clip.section(Rational::ZERO, fill)?,
            _ => clip,
        };
        let plays = match fill {
            Some(fill) => plays.cut_at(fill),
            None => plays,
        };
        Ok(PlayedPasses { clip, keyswitches: so_far.keyswitches, plays })
    }

    /// A pass part way through the clip's morph into its target: the target, which continues from pass to pass where it
    /// was, comes in further each repeat, from none of it on the first to all on the last. A pass with no positions is left
    /// as it played.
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
        // A morph needs two repeats or more, which the file is refused without; one repeat has no pass to morph across.
        if played.sounds.is_empty() || repeat < clip::MIN_MORPH_REPEAT {
            return Ok(played);
        }
        let mode = self.clip_slot.get(&clip::MORPH_STYLE);
        let target_call = PassCall {
            pattern_name: &target_name,
            start,
            registers: self.registers,
            pass_use: PassUse::Target,
        };
        let aimed = player.play_pass(&target_call, aiming.rolls, aiming.places)?;
        aiming.plays.push(PatternPlay::new(&target_name, start, &aimed));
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
        names: &[String],
        start: Rational,
    ) -> Rendered<Pass> {
        let player = passing.player;
        if names.len() == 1 {
            let call = PassCall {
                pattern_name: &names[0],
                start,
                registers: self.registers,
                pass_use: PassUse::Played,
            };
            let played = player.play_pass(&call, passing.rolls, passing.places)?;
            passing.plays.push(PatternPlay::new(&names[0], start, &played));
            return Ok(played);
        }
        let mut so_far = ClipSoFar::default();
        let mut tied_from_before = Rational::ZERO;
        for (place, name) in names.iter().enumerate() {
            let call = PassCall {
                pattern_name: name,
                start: start + so_far.length,
                registers: self.registers,
                pass_use: PassUse::Played,
            };
            let played = player.play_pass(&call, passing.rolls, passing.places)?;
            passing.plays.push(PatternPlay::new(name, call.start, &played));
            // The first pattern's ties belong to whatever played before the whole pass; a later one's hold the note
            // the patterns so far ended with.
            if place == 0 {
                tied_from_before = played.tied_from_before;
            } else {
                so_far.hold_ties(played.tied_from_before);
            }
            so_far.add(played);
        }
        Ok(Pass {
            sounds: so_far.sounds,
            tied_from_before,
            length: so_far.length,
            silence_after_gate: so_far.silence_after_gate,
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
    plays: PatternPlays,
}

/// A clip's patterns played, the scale they play in, and the length of its scene where the clip loops to fill it.
struct PlayedPatterns {
    passes: PlayedPasses,
    scale: Option<Scale>,
    fill: Option<Rational>,
}

/// What plays a pass: the pattern player, the draws of its steps' Probability, where each pattern's walk through its
/// steps is, and the plays so far, to which it adds its own.
struct PassTools<'p, 'd> {
    player: &'d PatternPlayer<'p>,
    rolls: &'d mut SeededRandom,
    places: &'d mut StepPlaces,
    plays: &'d mut Vec<PatternPlay>,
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
/// where its pass starts, their length, and the silence a short Gate leaves at the end of the last.
#[derive(Default)]
struct ClipSoFar {
    sounds: Vec<Playable>,
    controls: Vec<ControlChange>,
    keyswitches: Vec<SwitchedSlots>,
    length: Rational,
    silence_after_gate: Rational,
}

impl ClipSoFar {
    /// The note of the last step before the passes end, whatever its Gate, and its keyswitch, last for the ties a new
    /// pass starts with; a pass that starts with none changes nothing.
    fn hold_ties(&mut self, tied: Rational) {
        if tied > Rational::ZERO {
            let silence = self.silence_after_gate;
            self.sounds = tied_on(std::mem::take(&mut self.sounds), tied, silence);
            held_on(&mut self.keyswitches, self.length - silence, tied + silence);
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
        self.silence_after_gate = played.silence_after_gate;
    }
}

/// The sounds a clip finishes with: a looping clip's cut where its scene ends, and the whole of what any other clip played.
fn finished_sounds(clip: &Clip, fill: Option<Rational>) -> Rendered<Vec<Playable>> {
    let Some(fill) = fill else {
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
/// means nothing sounds, unless it is the silence the last note's short Gate leaves, or the rest of a pass of ties after
/// a held note that sounds through it.
fn tied_on(mut sounds: Vec<Playable>, extra: Rational, silence: Rational) -> Vec<Playable> {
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
        Playable::Rest(_) => return held_through_rests(sounds, extra, silence),
        _ => return sounds,
    };
    let end = sounds.len() - 1;
    sounds[end] = held;
    sounds
}

/// A clip's sounds that end in rests with the note before the rests lasting through them and for extra longer, where the
/// rests are the silence its short Gate leaves, or where it sounds through them already.
fn held_through_rests(
    mut sounds: Vec<Playable>,
    extra: Rational,
    silence: Rational,
) -> Vec<Playable> {
    let mut first_rest = sounds.len();
    let mut resting = Rational::ZERO;
    while first_rest > 0 && sounds[first_rest - 1].is_rest() {
        first_rest -= 1;
        resting = resting + sounds[first_rest].place();
    }
    if first_rest == 0 {
        return sounds;
    }
    let lengthened = match &sounds[first_rest - 1] {
        Playable::Held { length, sound } if sound.place() == *length + resting => {
            Playable::held(sound.lasting(Some(sound.place() + extra)), *length)
        }
        last @ (Playable::Note(_) | Playable::Chord { .. }) if resting == silence => {
            Playable::held(last.lasting(Some(last.place() + silence + extra)), last.place())
        }
        _ => return sounds,
    };
    sounds[first_rest - 1] = lengthened;
    sounds
}

/// A keyswitch still held where the passes so far ended, lengthened by the ties a new pass starts with, as its note is.
fn held_on(switched: &mut [SwitchedSlots], end: Rational, tied: Rational) {
    if let Some(last) = switched.last_mut().filter(|last| last.end == end) {
        last.end = end + tied;
    }
}
