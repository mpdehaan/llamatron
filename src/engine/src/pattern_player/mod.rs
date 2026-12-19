// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Playing one pass through a pattern, step by step, into notes, chords and rests.
//!
//! Every step takes its step size. A step that plays sounds for its gate, which can run past later steps but not past the
//! end of the pass. A tied step plays nothing and keeps the note before it sounding to the tied step's end, whatever its
//! gate. Ties at the very start of a pass are left for whoever joins the passes, who lengthens the note the pass before
//! ended with.

pub(crate) mod chords;
mod kit;
mod pass;
pub(crate) mod step_values;
pub(crate) mod ties;
mod words;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::Rational;
use llamatron_midi::{MAX_VELOCITY, MIN_VELOCITY};
use llamatron_model::constants::problem_keys;
use llamatron_model::file::constants::file_format::SCALE_CHORDS;
use llamatron_model::fundamentals::fixed_chords::fixed_chord;
use llamatron_model::objects::choices::step_direction::StepDirection;
use llamatron_model::objects::pattern::rows::{
    DEFAULT_PROBABILITY, DEFAULT_RATCHET, MAX_GATE, MAX_PROBABILITY, MIN_PROBABILITY,
};
use llamatron_model::objects::pattern::{Pattern, DIRECTION, WORDS};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::Song;
use llamatron_model::objects::track::{self, Track};
use llamatron_model::schema::validation::written_length;
use llamatron_model::values::note::{Spelling, MAX_OCTAVE, MIN_OCTAVE};
use llamatron_model::values::scale::Scale;
use llamatron_model::values::tables::note::SHARP_NAMES;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::text::fill;
use llamatron_strings::utils::pairs::lookup;
use llamatron_strings::{errors, named};

use crate::clip::ControlChange;
use crate::drift::{SongDrifts, StepEffects};
use crate::error::{refused, Rendered};
use crate::grab_source::GrabSource;
use crate::keyswitch::SwitchedSlots;
use crate::order::{SeededRandom, StepOrder};
use crate::pattern_player::chords::{RootedScale, ScaleAsked, ScalePlace};
use crate::pattern_player::kit::{HitAdditions, KitNotes};
use crate::pattern_player::pass::{PassPlan, PassSoFar, StepEnd, StepNow};
use crate::pattern_player::step_values::{PatternSteps, StepValues};
use crate::pattern_player::ties::{cut_short, in_sequence};
use crate::pattern_player::words::{mark_words_lines, WordsLines};
use crate::pattern_plays::{played_steps, PlayedStep};
use crate::registers::{DrawAccess, StepDraws};
use crate::render_cache::PatternCache;
use crate::sound::{along_scale, NoteGlide, NoteRangeError, NoteSound, Playable, ScaleNote};
use crate::units::DRAW_COUNT;

/// How many octaves away a moved note may go to find one that fits the MIDI range.
const MAX_OCTAVE_CHANGE: i64 = 10;

/// One pass through a pattern: its sounds, how long the ties at its start last, and how long the pass lasts.
#[derive(Clone, Debug)]
pub(crate) struct Pass {
    pub(crate) sounds: Vec<Playable>,
    pub(crate) tied_from_before: Rational,
    pub(crate) length: Rational,
    pub(crate) done: bool,
    pub(crate) controls: Vec<ControlChange>,
    /// The keyswitch slots its steps' notes are played with, in time order, which no morph or generator touches.
    pub(crate) keyswitches: Vec<SwitchedSlots>,
    /// The steps one pattern's pass played, in the order it played them; none for a pass of several patterns, whose
    /// patterns' plays hold theirs.
    pub(crate) steps: Vec<PlayedStep>,
}

/// What a step plays with, worked out once a step: its values, the length of each of its slices, its velocity and
/// octave, whether its pattern is a drum's, and where it is in the song, for messages.
#[derive(Clone, Copy)]
struct StepInputs<'a> {
    values: &'a StepValues,
    length: Rational,
    velocity: i64,
    octave: i64,
    drum: bool,
    where_: &'a str,
    effects: &'a StepEffects,
}

/// What a pass through a pattern is for: one the clip plays, which grabs and changes the registers, or the target a
/// morph aims at, which does neither.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum PassUse {
    Played,
    Target,
}

/// What a clip asks of one pass through a pattern: the pattern by name, the direction it overrides the pattern's
/// with, where the pass starts in the clip, the registers its statements read, and what the pass is for.
#[derive(Clone, Copy)]
pub(crate) struct PassCall<'a> {
    pub(crate) pattern_name: &'a str,
    pub(crate) direction: Option<StepDirection>,
    pub(crate) start: Rational,
    pub(crate) registers: &'a DrawAccess,
    pub(crate) pass_use: PassUse,
}

/// What a pass hands one step: its values, its gate, whether its pattern is a drum's and the octave it plays in where
/// it names none, where it is in the song, the velocity and the degrees the draws add, the note a grab took, whether a
/// statement lets it be heard, and whether the pass only counts its slices.
#[derive(Clone, Copy)]
struct StepCall<'a> {
    values: &'a StepValues,
    length: Rational,
    drum: bool,
    default_octave: i64,
    where_: &'a str,
    effects: &'a StepEffects,
    velocity_added: i64,
    note_moved: i64,
    grabbed: Option<i64>,
    heard: bool,
    counting: bool,
}

/// What changes from one slice of a ratcheted step to the next: whether it glides into what follows, and how far it
/// is moved.
#[derive(Clone, Copy)]
struct Slice {
    glide: NoteGlide,
    shift: i64,
}

/// A pattern a clip plays, with what every pass through it needs of the set: read the first time the clip plays the
/// pattern and cached for its other passes, since the set does not change while a clip is played.
struct PlayedPattern {
    name: String,
    steps: Rc<PatternSteps>,
    step_length: Rational,
    pass_length: Rational,
    /// The direction the pattern's steps are played in where the clip names none.
    direction: StepDirection,
    drum: bool,
    /// The octave a step plays in where it names none.
    default_octave: i64,
    /// The pattern's lines of Words among every line a sound holds, which its notes take in turn.
    words: WordsLines,
}

/// Plays a track's patterns in one scene, a pass at a time.
pub(crate) struct PatternPlayer<'a> {
    setlist: &'a Setlist,
    scene_number: i64,
    scale_name: Option<String>,
    transpose: i64,
    default_velocity: i64,
    accent: i64,
    kit_notes: KitNotes,
    // The clip's scale, rooted at its octave, which a grabbed note moves along and builds its chord in.
    clip_scale: Option<Scale>,
    // What the clip's grab steps take notes from, or None for a clip that grabs nothing.
    grab: Option<GrabSource>,
    // The drifts the clip hears, or None.
    hearing: Option<ClipDrifts>,
    // The scales the clip's steps asked for so far, each rooted at an octave.
    rooted: RefCell<Vec<RootedScale>>,
    // The patterns the clip has played so far.
    played: RefCell<Vec<Rc<PlayedPattern>>>,
    // How many notes the clip's scale has, once a step has asked.
    scale_size: Cell<Option<i64>>,
    // Which of the song's draws a statement reading them draws from.
    redrawing: [bool; DRAW_COUNT],
    // The render's cache of its patterns' steps.
    pattern_cache: Rc<PatternCache>,
}

/// The drifts a clip hears: the song's play of them, the ones its generators name, where each one's clock starts, and where the
/// clip's scene starts from the song's top.
pub(crate) struct ClipDrifts {
    pub(crate) drift: Rc<RefCell<SongDrifts>>,
    pub(crate) names: Vec<String>,
    pub(crate) origins: Vec<(String, Rational)>,
    pub(crate) scene_start: Rational,
}

/// What a pattern player is made for: the set, the song and the track whose patterns it plays, and the scene's number
/// and the name of the scale the scene's clip plays in.
pub(crate) struct PatternPlayerContext<'a, 's> {
    pub(crate) setlist: &'a Setlist,
    pub(crate) song: &'s Song,
    pub(crate) track: &'s Track,
    pub(crate) scene_number: i64,
    pub(crate) scale_name: Option<String>,
    /// The render's cache of its patterns' steps, which every clip's player shares.
    pub(crate) pattern_cache: Rc<PatternCache>,
}

/// A drum step's note at an octave, named by its letter and accidental, moved some half steps.
fn drum_sound(
    play: &StepInputs<'_>,
    slice: Slice,
    octave: i64,
) -> Result<Playable, NoteRangeError> {
    let StepInputs { values, length, velocity, .. } = *play;
    let Slice { glide, shift } = slice;
    let letter = values.degree.as_ref().map(Data::as_written).unwrap_or_default();
    let name = format!("{letter}{}", values.accidental_written());
    let spelling = Spelling { name: &name, octave };
    let note = Playable::named_note(spelling, Some(length), velocity, glide)?;
    if shift == 0 {
        return Ok(Playable::Note(note));
    }
    note.half_step(shift).map(Playable::Note).ok_or_else(|| {
        llamatron_strings::out_of_line(|| {
            NoteRangeError(named(
                errors::ERR_SHIFTED_NOTE_LEAVES_MIDI_RANGE,
                &[
                    (fill::NAME, (name).to_string().into()),
                    (fill::SHIFT, (shift).to_string().into()),
                ],
            ))
        })
    })
}

/// How long a step's note sounds: its gate, or one step, made dotted or a triplet by its Dot row.
fn gate_of(values: &StepValues, step_length: Rational) -> Rational {
    let gate = values
        .gate
        .as_ref()
        .and_then(|gate| written_length(gate, Rational::whole(MAX_GATE as i128)).ok())
        .map(llamatron_math::Number::Exact)
        .map(crate::sound::exact_length)
        .unwrap_or(step_length);
    match values.dot {
        None => gate,
        Some(dot) => gate * dot.multiplier(),
    }
}

/// A step's slices as its probability plays them, each a rest where its roll fails.
fn played_by_chance(
    slices: Vec<Playable>,
    probability: Option<i64>,
    added: i64,
    rolls: &mut SeededRandom,
) -> Vec<Playable> {
    let mut probability = probability.unwrap_or(DEFAULT_PROBABILITY);
    if added != 0 {
        probability = (probability + added).clamp(MIN_PROBABILITY, MAX_PROBABILITY);
    }
    if probability >= MAX_PROBABILITY {
        return slices;
    }
    slices
        .into_iter()
        .map(|piece| {
            if rolls.random() * (MAX_PROBABILITY as f64) < probability as f64 {
                piece
            } else {
                Playable::Rest(piece.place())
            }
        })
        .collect()
}

impl<'a> PatternPlayer<'a> {
    pub(crate) fn new(played: PatternPlayerContext<'a, '_>) -> PatternPlayer<'a> {
        let PatternPlayerContext { setlist, song, track, scene_number, scale_name, pattern_cache } =
            played;
        PatternPlayer {
            clip_scale: None,
            grab: None,
            hearing: None,
            rooted: RefCell::new(Vec::new()),
            played: RefCell::new(Vec::new()),
            scale_size: Cell::new(None),
            redrawing: [false; DRAW_COUNT],
            pattern_cache,
            setlist,
            scene_number,
            scale_name,
            transpose: track.transpose(),
            default_velocity: song.default_velocity_of(Some(track.id())),
            accent: track.get(&track::ACCENT),
            kit_notes: KitNotes::of(song, track),
        }
    }

    /// The player with the clip's scale and what its grab steps take notes from.
    pub(crate) fn grabbing(
        self,
        clip_scale: Option<Scale>,
        grab: Option<GrabSource>,
    ) -> PatternPlayer<'a> {
        PatternPlayer { clip_scale, grab, ..self }
    }

    /// The player knowing which of the song's draws redraw in conditions.
    pub(crate) fn redrawing(self, redrawing: [bool; DRAW_COUNT]) -> PatternPlayer<'a> {
        PatternPlayer { redrawing, ..self }
    }

    /// Whether any step's statement reads a draw that redraws in conditions.
    fn redraws_in_statements(&self, values: &[StepValues]) -> bool {
        values.iter().any(|step| {
            step.statements
                .iter()
                .flatten()
                .any(|statement| statement.draws_read().iter().any(|name| self.redrawing[*name]))
        })
    }

    /// The player hearing the drifts its clip's generators name.
    pub(crate) fn hearing(self, hearing: Option<ClipDrifts>) -> PatternPlayer<'a> {
        PatternPlayer { hearing, ..self }
    }

    pub(crate) fn pattern(&self, name: &str) -> Rendered<&'a Pattern> {
        self.setlist
            .pattern(name)
            .ok_or_else(|| refused(errors::ERR_CLIP_SLOT_NO_SUCH_PATTERN, &[(fill::NAME, &name)]))
    }

    /// A pattern's steps as a pass plays them: worked out the first time a pass plays the pattern in the render, and
    /// shared after.
    fn pattern_steps(&self, name: &str, pattern: &Pattern) -> Rendered<Rc<PatternSteps>> {
        if let Some(cached) = self.pattern_cache.steps.get(name) {
            return Ok(cached);
        }
        let steps = Rc::new(PatternSteps::of(pattern)?);
        self.pattern_cache.steps.put(name.to_string(), Rc::clone(&steps));
        Ok(steps)
    }

    /// A pattern as the clip's passes play it: found in the set and measured the first time, and cached for the clip.
    fn played_pattern(&self, name: &str) -> Rendered<Rc<PlayedPattern>> {
        let cache = self.played.borrow();
        if let Some(found) = cache.iter().find(|played| played.name == name) {
            return Ok(Rc::clone(found));
        }
        drop(cache);
        let pattern = self.pattern(name)?;
        let played = Rc::new(PlayedPattern {
            name: name.to_string(),
            step_length: self.setlist.pattern_step_size(pattern),
            pass_length: self.pattern_length(pattern),
            steps: self.pattern_steps(name, pattern)?,
            direction: pattern.get(&DIRECTION),
            drum: pattern.is_drum(),
            default_octave: self.setlist.pattern_default_octave(pattern),
            words: WordsLines {
                first: self.setlist.first_words_line(name),
                count: pattern.get(&WORDS).len(),
            },
        });
        self.played.borrow_mut().push(Rc::clone(&played));
        Ok(played)
    }

    /// How long one pass through a pattern lasts.
    pub(crate) fn pattern_length(&self, pattern: &Pattern) -> Rational {
        self.setlist.pattern_length(pattern)
    }

    /// What one step does to the song's draws: the draws it resets, then those its rows use and those its statements
    /// read that redraw in conditions, each once.
    fn draws_of(&self, step: &StepValues) -> StepDraws {
        let mut drawn = step.draws_used();
        for statement in step.statements.iter().flatten() {
            drawn.extend(statement.draws_read().into_iter().filter(|name| self.redrawing[*name]));
        }
        drawn.sort();
        drawn.dedup();
        StepDraws { resets: step.draws_reset(), drawn }
    }

    /// One pass through a pattern, its steps in the pattern's direction unless the call's direction overrides it,
    /// starting where the call says in the clip, where a grab step looks.
    pub(crate) fn play_pass(
        &self,
        call: &PassCall<'_>,
        rolls: &mut SeededRandom,
        order: &mut StepOrder,
    ) -> Rendered<Pass> {
        let PassCall { pattern_name, direction, start, registers, pass_use } = *call;
        let pattern = self.played_pattern(pattern_name)?;
        let step_length = pattern.step_length;
        let pass_length = pattern.pass_length;
        let where_ = named(errors::ERR_WHERE_PATTERN, &[(fill::NAME, pattern_name.into())]);
        let pattern_steps = &pattern.steps;
        let direction = direction.unwrap_or(pattern.direction);
        let steps = order.next_steps(
            &crate::constants::name_templates::step_order_seed(pattern_name),
            pattern_steps.values.len(),
            direction,
        );
        // Only a pass the clip plays grabs and changes the registers; the pass a morph aims at does neither.
        let played = pass_use == PassUse::Played;
        let draws = played && pattern_steps.uses_draws;
        let plan = PassPlan {
            start,
            registers,
            steps: pattern_steps,
            step_draws: self.step_draws(pattern_steps, played),
            step_length,
            pass_length,
            drum: pattern.drum,
            default_octave: pattern.default_octave,
            where_: &where_,
            played,
            draws,
            uses_registers: pattern_steps.has_statements || draws,
            counting: registers.is_counting(),
        };
        let mut so_far = PassSoFar::new(rolls);
        // Where a step's statement cut the pass short, if one did, and whether it ended the clip or only started the
        // pattern over.
        let mut cut: Option<(usize, StepEnd)> = None;
        for (slot, ordered) in steps.iter().enumerate() {
            let end = self.play_step(&plan, &mut so_far, plan.step_now(slot, ordered.step))?;
            if !matches!(end, StepEnd::GoesOn) {
                cut = Some((slot, end));
                break;
            }
        }
        let mut sounds = in_sequence(&so_far.sounding, pass_length, step_length);
        mark_words_lines(&mut sounds, pattern.words);
        let played = Pass {
            sounds,
            tied_from_before: step_length * Rational::whole(so_far.leading_ties as i128),
            length: pass_length,
            done: false,
            controls: so_far.controls,
            keyswitches: so_far.keyswitches,
            steps: played_steps(&steps, step_length),
        };
        match cut {
            Some((slot, end)) => {
                let stops = matches!(end, StepEnd::Stops);
                cut_short(played, step_length * Rational::whole(slot as i128), stops)
            }
            None => Ok(played),
        }
    }

    /// What each step of a pattern draws, for a pass the clip plays whose steps draw: the draws its rows use and those
    /// its statements read that redraw in conditions.
    fn step_draws(&self, steps: &PatternSteps, played: bool) -> Option<Vec<StepDraws>> {
        let values = &steps.values;
        let drawing = played && (steps.uses_draws || self.redraws_in_statements(values));
        drawing.then(|| values.iter().map(|step| self.draws_of(step)).collect())
    }

    /// One step of a pass: its draws taken and its statements read, in the order stop, restart, mute, before it changes
    /// anything; then its CC values, and its tie, its silence or its sounds.
    // Kept inside the pass's loop: as a call a step, the render measured 0.7 ms in 36 slower; inline, the same.
    #[inline(always)]
    fn play_step(
        &self,
        plan: &PassPlan<'_>,
        so_far: &mut PassSoFar<'_>,
        now: StepNow<'_>,
    ) -> Rendered<StepEnd> {
        let values = now.values;
        plan.take_draws(&now);
        if let Some(cut) = plan.cut_by(&now) {
            return Ok(cut);
        }
        let muted = plan.is_muted(&now);
        let current = plan.draws_at(&now);
        so_far.add_controls(&now);
        if values.tie {
            so_far.hold_tie(&now, now.time + plan.step_length);
            return Ok(StepEnd::GoesOn);
        }
        let grabbing = self.grab.as_ref().filter(|_| plan.played && values.grab);
        let grabbed = grabbing.and_then(|source| source.note_at(now.moment));
        // A step with no note of its own can still grab one; with nothing to grab yet, it's silence, like an empty step.
        if values.degree.is_none() && grabbed.is_none() {
            so_far.tied_to = None;
            if !values.hits.is_empty() && !muted {
                self.play_hits(plan, so_far, &now);
            }
            return Ok(StepEnd::GoesOn);
        }
        so_far.tied_to = Some(so_far.sounding.len());
        let added = plan.added_by_draws(values, &current);
        let effects = self.effects_at(now.moment);
        let accent = if values.accent { self.accent } else { 0 };
        let gate = gate_of(values, plan.step_length).min(plan.pass_length - now.time);
        so_far.switch_on(&now, gate);
        let step_call = StepCall {
            values,
            length: gate,
            drum: plan.drum,
            default_octave: plan.default_octave,
            where_: plan.where_,
            effects: &effects,
            velocity_added: accent + added.velocity + effects.velocity,
            note_moved: added.note,
            grabbed,
            heard: !muted,
            counting: plan.counting,
        };
        let step_sound = self.step(&step_call, so_far.rolls)?;
        so_far.sounding.push((now.time, step_sound));
        Ok(StepEnd::GoesOn)
    }

    /// A kit's hits on a step, which last the step.
    fn play_hits(&self, plan: &PassPlan<'_>, so_far: &mut PassSoFar<'_>, now: &StepNow<'_>) {
        let effects = self.effects_at(now.moment);
        let play = HitAdditions {
            length: plan.step_length.min(plan.pass_length - now.time),
            default_velocity: self.default_velocity,
            accent: self.accent,
            velocity_added: effects.velocity,
            counting: plan.counting,
        };
        let hits = &now.values.hits;
        if let Some(sound) = self.kit_notes.sound(hits, &play, so_far.rolls) {
            so_far.sounding.push((now.time, vec![sound]));
        }
    }

    /// What the drifts the clip hears do to a step at a moment of the clip, or nothing for a clip that hears none.
    fn effects_at(&self, moment: Rational) -> StepEffects {
        let Some(hearing) = &self.hearing else {
            return StepEffects::default();
        };
        let mut drift = hearing.drift.borrow_mut();
        drift.effects(&hearing.names, hearing.scene_start + moment, &hearing.origins)
    }

    /// What one step plays, lasting its gate, as more than one sound if it ratchets.
    fn step(&self, call: &StepCall<'_>, rolls: &mut SeededRandom) -> Rendered<Vec<Playable>> {
        let StepCall {
            values,
            length,
            drum,
            default_octave,
            where_,
            effects,
            velocity_added,
            note_moved,
            grabbed,
            heard,
            counting,
        } = *call;
        let octave = values.octave.unwrap_or(default_octave);
        let velocity = (values.velocity.unwrap_or(self.default_velocity) + velocity_added)
            .clamp(MIN_VELOCITY, MAX_VELOCITY);
        let ratchet = values.ratchet.filter(|ratchet| *ratchet != 0).unwrap_or(DEFAULT_RATCHET);
        let offset = values.ratchet_offset.unwrap_or(0);
        let transpose = if drum { 0 } else { self.transpose };
        let slice_length = length / Rational::whole(ratchet as i128);
        // A drift the clip hears moves its notes along the scale, but no drum's.
        let moved = note_moved + if drum { 0 } else { effects.degree };
        let play =
            StepInputs { values, length: slice_length, velocity, octave, drum, where_, effects };
        let mut slices = Vec::new();
        for place in 0..ratchet {
            let shift = transpose + moved + place * offset;
            // Only the last slice glides into what follows the step.
            let glide = if values.glide && place == ratchet - 1 {
                NoteGlide::IntoNext
            } else {
                NoteGlide::Off
            };
            let slice = Slice { glide, shift };
            let mut sound = match grabbed {
                Some(number) => self.grabbed_sound(&play, number, slice)?,
                None => self.sound(&play, slice)?,
            };
            // Most steps play one note as it is, so only a step with chord rows is voiced.
            if values.is_voiced() {
                let place = ScalePlace { octave, shift, effects };
                sound = self.voiced(sound, values, place)?;
            }
            slices.push(sound);
        }
        // A step whose statement mutes it isn't heard, so a ratchet sounds all its slices or none; counting plays every slice.
        if !heard {
            return Ok(slices.iter().map(|piece| Playable::Rest(piece.place())).collect());
        }
        if counting {
            return Ok(slices);
        }
        Ok(played_by_chance(slices, values.probability, effects.probability, rolls))
    }

    /// A grabbed note, moved along the clip's scale, or by half steps for drums, with the step's chord built on it; a note
    /// moved outside the MIDI range stays where it was grabbed, and a chord's note that would is left out.
    fn grabbed_sound(
        &self,
        play: &StepInputs<'_>,
        number: i64,
        slice: Slice,
    ) -> Rendered<Playable> {
        let StepInputs { values, length, velocity, drum, where_, .. } = *play;
        let Slice { glide, shift } = slice;
        let chord = values.chord.as_deref();
        let note = NoteSound {
            length: Some(length),
            midi: number,
            velocity,
            glide,
            name: SHARP_NAMES[number.rem_euclid(HALF_STEPS_PER_OCTAVE) as usize],
            words_line: None,
        };
        let scale = if drum { None } else { self.clip_scale.as_ref() };
        let root = along_scale(note, shift, scale).unwrap_or(note);
        let Some(symbol) = chord.filter(|_| !drum) else {
            return Ok(Playable::Note(root));
        };
        let (scale, moves): (Option<&Scale>, Vec<i64>) = match fixed_chord(symbol) {
            Some(shape) => (None, shape.to_vec()),
            None => {
                let Some(scale) = self.clip_scale.as_ref() else {
                    return Err(refused(
                        errors::ERR_NO_SCALE,
                        &[
                            (problem_keys::WHERE, &where_),
                            (problem_keys::SCENE, &self.scene_number),
                        ],
                    ));
                };
                let above =
                    lookup(SCALE_CHORDS, &symbol).map(|above| above.to_vec()).unwrap_or_default();
                (Some(scale), above.into_iter().filter(|above| *above != 0).collect())
            }
        };
        let mut notes = vec![root];
        for step in moves {
            if let Ok(moved) = along_scale(root, step, scale) {
                notes.push(moved);
            }
        }
        if notes.len() == 1 {
            return Ok(Playable::Note(root));
        }
        Ok(Playable::chord(notes))
    }

    /// A step's note or chord, moved by scale degrees or, for drums, half steps; a note moved outside the MIDI range goes
    /// to the nearest octave that fits.
    fn sound(&self, play: &StepInputs<'_>, slice: Slice) -> Rendered<Playable> {
        let StepInputs { octave, drum, where_, .. } = *play;
        let size = self.notes_per_octave(drum)?;
        let (octaves, shift) = (slice.shift.div_euclid(size), slice.shift.rem_euclid(size));
        let octave = (octave + octaves).clamp(MIN_OCTAVE, MAX_OCTAVE);
        let within_octave = Slice { shift, ..slice };
        let attempt = |at_octave: i64| -> Rendered<Result<Playable, NoteRangeError>> {
            if drum {
                Ok(drum_sound(play, within_octave, at_octave))
            } else {
                self.degree_sound(play, within_octave, at_octave)
            }
        };
        let problem = match attempt(octave)? {
            Ok(sound) => return Ok(sound),
            Err(problem) => problem,
        };
        if shift != 0 || octaves != 0 {
            // The nearest octaves first, below before above.
            let changes = (1..=MAX_OCTAVE_CHANGE).flat_map(|size| [-size, size]);
            for change in changes {
                if let Ok(sound) = attempt(octave + change)? {
                    return Ok(sound);
                }
            }
        }
        Err(refused(
            errors::ERR_CANT_PLAY,
            &[(problem_keys::WHERE, &where_), (problem_keys::PROBLEM, &problem.0)],
        ))
    }

    /// A step's note or chord of the scale at an octave; the outer error refuses the set, the inner is a note that does
    /// not fit.
    fn degree_sound(
        &self,
        play: &StepInputs<'_>,
        slice: Slice,
        octave: i64,
    ) -> Rendered<Result<Playable, NoteRangeError>> {
        let StepInputs { values, length, velocity, where_, effects, .. } = *play;
        let Slice { glide, shift } = slice;
        let Some(scale_name) = &self.scale_name else {
            return Err(refused(
                errors::ERR_NO_SCALE,
                &[(problem_keys::WHERE, &where_), (problem_keys::SCENE, &self.scene_number)],
            ));
        };
        let asked = ScaleAsked { name: scale_name, octave, kind: values.chord_scale.as_ref() };
        let scale: Scale = match self.scale_at(&asked, effects)? {
            Ok(scale) => scale,
            Err(problem) => return Ok(Err(NoteRangeError(problem.into_message()))),
        };
        let half_steps = values.accidental_half_steps();
        let degree = values.degree.as_ref().and_then(Data::as_i64).unwrap_or(0);
        let at = |degree: i64| {
            ScaleNote::new(degree, shift, half_steps, velocity)
                .with_length(Some(length))
                .with_glide(glide)
                .sound_in(&scale)
        };
        let symbol = values.chord.as_deref();
        if let Some(symbol) = symbol.filter(|symbol| fixed_chord(symbol).is_none()) {
            // A chord of scale notes: the step's degree and the scale degrees above it that a symbol like 7 names.
            let Some((_, above)) = SCALE_CHORDS.iter().find(|(found, _)| *found == symbol) else {
                return Err(refused(errors::ERR_NO_SUCH_CHORD_SYMBOL, &[(fill::SYMBOL, &symbol)]));
            };
            let notes: Result<Vec<NoteSound>, NoteRangeError> =
                above.iter().map(|above| at(degree + above)).collect();
            return Ok(notes.map(Playable::chord));
        }
        let root = match at(degree) {
            Ok(root) => root,
            Err(problem) => return Ok(Err(problem)),
        };
        Ok(match symbol.and_then(fixed_chord) {
            None => Ok(Playable::Note(root)),
            Some(shape) => Playable::chord_above(root, shape),
        })
    }
}
