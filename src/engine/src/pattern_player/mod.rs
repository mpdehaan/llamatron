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
pub(crate) mod step_values;
pub(crate) mod ties;

use std::cell::RefCell;
use std::rc::Rc;

use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::{Song, Track};
use llamatron_model::schema::checking::written_length;
use llamatron_model::schema::tables::defaults::{DEFAULT_PROBABILITY, DEFAULT_RATCHET};
use llamatron_model::schema::tables::file_format::{Direction, ACCIDENTALS, SCALE_CHORDS};
use llamatron_model::schema::tables::limits::{
    MAX_GATE, MAX_OCTAVE, MAX_PROBABILITY, MIN_OCTAVE, MIN_PROBABILITY,
};
use llamatron_model::values::note::Spelling;
use llamatron_model::values::scale::Scale;
use llamatron_model::values::tables::note::SHARP_NAMES;
use llamatron_names::midi::{MAX_VELOCITY, MIN_VELOCITY};
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;
use llamatron_names::{fill, name_templates, problem_keys};
use llamatron_strings::{errors, named};

use crate::clip::Control;
use crate::drift::{DriftPlay, StepEffects};
use crate::error::{refused, Rendered};
use crate::grab_source::GrabSource;
use crate::keyswitch::SwitchedSlots;
use crate::memory::PatternMemory;
use crate::order::{DrawnWhenAsked, StepOrder};
use crate::pattern_player::chords::{RootedScale, ScaleAsked, ScalePlace};
use crate::pattern_player::step_values::{every_step_values, StepValues};
use crate::pattern_player::ties::{cut_short, in_sequence, tied};
use crate::registers::{holds, Registers};
use crate::sound::{along_scale, scale_sound, NoteSound, OutOfRange, Sound};
use crate::tables::{fixed_chord, gate_modifier};
use crate::units::DRAW_COUNT;

/// How many octaves away a moved note may go to find one that fits the MIDI range.
const MAX_OCTAVE_CHANGE: i64 = 10;

const STOP: usize = 0;

const RESTART: usize = 1;

const MUTE: usize = 2;

/// What one step does to the song's draws, before its statements read the values: the draws it resets, then those it takes.
#[derive(Clone, Debug, Default)]
struct StepDraws {
    resets: Vec<usize>,
    drawn: Vec<usize>,
}

/// One pass through a pattern: its sounds, how long the ties at its start last, and how long the pass lasts.
#[derive(Clone, Debug)]
pub struct Pass {
    pub sounds: Vec<Sound>,
    pub tied_from_before: Rational,
    pub length: Rational,
    pub done: bool,
    pub controls: Vec<Control>,
    /// The keyswitch slots its steps' notes are played with, in time order, which no morph or generator touches.
    pub keyswitches: Vec<SwitchedSlots>,
}

/// What a step plays with, worked out once a step: its values, the length of each of its slices, its velocity and
/// octave, whether its pattern is a drum's, and where it is in the song, for messages.
#[derive(Clone, Copy)]
struct StepPlay<'a> {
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
pub enum PassUse {
    Played,
    Target,
}

/// What a clip asks of one pass through a pattern: the pattern by name, the direction it overrides the pattern's
/// with, where the pass starts in the clip, the registers its statements read, and what the pass is for.
#[derive(Clone, Copy)]
pub struct PassCall<'a> {
    pub pattern_name: &'a str,
    pub direction: Option<&'a str>,
    pub start: Rational,
    pub registers: &'a Registers,
    pub pass_use: PassUse,
}

/// What a pass hands one step: its values, its gate, whether its pattern is a drum's, where it is in the song, the
/// velocity and the degrees the draws add, the note a grab took, whether a statement lets it be heard, and whether the
/// pass only counts its slices.
#[derive(Clone, Copy)]
struct StepCall<'a> {
    values: &'a StepValues,
    length: Rational,
    drum: bool,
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
    glide: bool,
    shift: i64,
}

/// Plays a track's patterns in one scene, a pass at a time.
pub struct PatternPlayer<'a> {
    setlist: &'a Setlist,
    scene_number: i64,
    scale_name: Option<String>,
    transpose: i64,
    default_velocity: i64,
    accent: i64,
    default_octave: i64,
    default_drum_octave: i64,
    // The clip's scale, rooted at its octave, which a grabbed note moves along and builds its chord in.
    clip_scale: Option<Scale>,
    // What the clip's grab steps take notes from, or None for a clip that grabs nothing.
    grab: Option<GrabSource>,
    // The drifts the clip hears, or None.
    hearing: Option<Hearing>,
    // The scales the clip's steps asked for so far, each rooted at an octave.
    rooted: RefCell<Vec<RootedScale>>,
    // Which of the song's draws a statement reading them draws from.
    redrawing: [bool; DRAW_COUNT],
    // What the render keeps of its patterns.
    kept: Rc<PatternMemory>,
}

/// The drifts a clip hears: the song's play of them, the ones its chains name, where each one's clock starts, and where the
/// clip's scene starts from the song's top.
pub struct Hearing {
    pub drift: Rc<RefCell<DriftPlay>>,
    pub names: Vec<String>,
    pub origins: Vec<(String, Rational)>,
    pub scene_start: Rational,
}

/// What a pattern player is made for: the set, the song and the track whose patterns it plays, and the scene's number
/// and the name of the scale the scene's clip plays in.
pub struct Played<'a, 's> {
    pub setlist: &'a Setlist,
    pub song: &'s Song,
    pub track: &'s Track,
    pub scene_number: i64,
    pub scale_name: Option<String>,
    /// What the render keeps of its patterns, which every clip's player shares.
    pub(crate) kept: Rc<PatternMemory>,
}

/// A drum step's note at an octave, named by its letter and accidental, moved some half steps.
fn drum_sound(play: &StepPlay<'_>, slice: Slice, octave: i64) -> Result<Sound, OutOfRange> {
    let StepPlay {
        values,
        length,
        velocity,
        ..
    } = *play;
    let Slice { glide, shift } = slice;
    let letter = values
        .degree
        .as_ref()
        .map(Data::as_written)
        .unwrap_or_default();
    let name = format!("{letter}{}", values.accidental.as_deref().unwrap_or(""));
    let spelling = Spelling {
        name: &name,
        octave,
    };
    let note = Sound::named_note(spelling, Some(length), Some(velocity), glide)?;
    if shift == 0 {
        return Ok(Sound::Note(note));
    }
    note.half_step(shift).map(Sound::Note).ok_or_else(|| {
        llamatron_strings::out_of_line(|| {
            OutOfRange(named(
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
    match values.dot.as_deref().and_then(gate_modifier) {
        None => gate,
        Some(modifier) => gate * modifier,
    }
}

/// A step's slices as its probability plays them, each a rest where its roll fails.
fn played_by_chance(
    slices: Vec<Sound>,
    probability: Option<i64>,
    added: i64,
    rolls: &mut DrawnWhenAsked,
) -> Vec<Sound> {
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
                Sound::Rest(piece.place())
            }
        })
        .collect()
}

impl<'a> PatternPlayer<'a> {
    pub fn new(played: Played<'a, '_>) -> PatternPlayer<'a> {
        let Played {
            setlist,
            song,
            track,
            scene_number,
            scale_name,
            kept,
        } = played;
        PatternPlayer {
            clip_scale: None,
            grab: None,
            hearing: None,
            rooted: RefCell::new(Vec::new()),
            redrawing: [false; DRAW_COUNT],
            kept,
            setlist,
            scene_number,
            scale_name,
            transpose: track.get_transpose(),
            default_velocity: song.default_velocity_of(track, setlist),
            accent: song.accent_of(track, setlist),
            default_octave: setlist.get_default_octave(),
            default_drum_octave: setlist.get_default_drum_octave(),
        }
    }

    /// The player with the clip's scale and what its grab steps take notes from.
    pub fn grabbing(
        self,
        clip_scale: Option<Scale>,
        grab: Option<GrabSource>,
    ) -> PatternPlayer<'a> {
        PatternPlayer {
            clip_scale,
            grab,
            ..self
        }
    }

    /// The player knowing which of the song's draws redraw in conditions.
    pub fn redrawing(self, redrawing: [bool; DRAW_COUNT]) -> PatternPlayer<'a> {
        PatternPlayer { redrawing, ..self }
    }

    /// Whether any step's statement reads a draw that redraws in conditions.
    fn redraws_in_statements(&self, values: &[StepValues]) -> bool {
        values.iter().any(|step| {
            step.statements.iter().flatten().any(|statement| {
                statement
                    .draws_read()
                    .iter()
                    .any(|name| self.redrawing[*name])
            })
        })
    }

    /// The player hearing the drifts its clip's chains name.
    pub fn hearing(self, hearing: Option<Hearing>) -> PatternPlayer<'a> {
        PatternPlayer { hearing, ..self }
    }

    pub fn pattern(&self, name: &str) -> Rendered<&'a Pattern> {
        self.setlist.get_pattern(name).ok_or_else(|| {
            refused(
                errors::ERR_CLIP_SLOT_NO_SUCH_PATTERN,
                &[(fill::NAME, &name)],
            )
        })
    }

    /// A pattern's step values: worked out the first time a pass plays the pattern in the render, and shared after.
    fn step_values(&self, name: &str, pattern: &Pattern) -> Rendered<Rc<Vec<StepValues>>> {
        if let Some(kept) = self.kept.step_values(name) {
            return Ok(kept);
        }
        let values = Rc::new(every_step_values(pattern)?);
        self.kept.keep_step_values(name, Rc::clone(&values));
        Ok(values)
    }

    /// How long one pass through a pattern lasts.
    pub fn pattern_length(&self, pattern: &Pattern) -> Rational {
        self.setlist.pattern_length(pattern)
    }

    /// What one step does to the song's draws: the draws it resets, then those its rows use and those its statements
    /// read that redraw in conditions, each once.
    fn draws_of(&self, step: &StepValues) -> StepDraws {
        let mut drawn = step.draws_used();
        for statement in step.statements.iter().flatten() {
            drawn.extend(
                statement
                    .draws_read()
                    .into_iter()
                    .filter(|name| self.redrawing[*name]),
            );
        }
        drawn.sort();
        drawn.dedup();
        StepDraws {
            resets: step.draws_reset(),
            drawn,
        }
    }

    /// One pass through a pattern, its steps in the pattern's direction unless the call's direction overrides it,
    /// starting where the call says in the clip, where a grab step looks.
    #[expect(
        clippy::too_many_lines,
        reason = "the render's loop over a pass's steps, whose state stays in locals from step to step for speed"
    )]
    pub fn play_pass(
        &self,
        call: &PassCall<'_>,
        rolls: &mut DrawnWhenAsked,
        order: &mut StepOrder,
    ) -> Rendered<Pass> {
        let PassCall {
            pattern_name,
            direction,
            start,
            registers,
            pass_use,
        } = *call;
        // Only a pass the clip plays grabs and changes the registers; the pass a morph aims at does neither.
        let grabs = pass_use == PassUse::Played;
        let changes_registers = pass_use == PassUse::Played;
        let pattern = self.pattern(pattern_name)?;
        let step_length = self.setlist.pattern_step_size(pattern);
        let pass_length = self.pattern_length(pattern);
        let where_ = named(
            errors::ERR_WHERE_PATTERN,
            &[(fill::NAME, pattern_name.into())],
        );
        let values = self.step_values(pattern_name, pattern)?;
        let drum = pattern.is_drum();
        let own_direction = pattern
            .get_direction()
            .unwrap_or(Direction::FORWARD.to_string());
        let direction = direction.map(str::to_string).unwrap_or(own_direction);
        let steps = order.next_steps(
            &name_templates::step_order_seed(pattern_name),
            values.len(),
            &direction,
        );
        let uses_draws = values
            .iter()
            .any(|step| !step.draws_used().is_empty() || !step.draws_reset().is_empty());
        let has_statements = values
            .iter()
            .any(|step| step.statements.iter().any(Option::is_some));
        let draws = changes_registers && uses_draws;
        let uses_registers = has_statements || draws;
        let counting = registers.is_counting();
        // What each step draws: the draws its rows use and those its statements read that redraw in conditions.
        let step_draws: Option<Vec<StepDraws>> = (changes_registers
            && (uses_draws || self.redraws_in_statements(&values)))
        .then(|| values.iter().map(|step| self.draws_of(step)).collect());
        // Where a step's statement cut the pass short, if one did, and whether it ended the clip or only started the pattern over.
        let mut cut_at: Option<usize> = None;
        let mut done = false;
        // What each step that plays sounds: when it starts in the pass, and its pieces, a note or chord for each ratchet.
        let mut sounding: Vec<(Rational, Vec<Sound>)> = Vec::new();
        let mut controls = Vec::new();
        let mut tied_to: Option<usize> = None;
        let mut leading_ties = 0;
        // The keyswitch slots of the steps that play, and which of them the last step left for a tie to lengthen, if any.
        let mut keyswitches: Vec<SwitchedSlots> = Vec::new();
        let mut switch_tied_to: Option<usize> = None;
        for (slot, step) in steps.iter().enumerate() {
            let time = step_length * Rational::whole(slot as i128);
            let moment = start + time;
            let first = slot == 0;
            let values = &values[*step];
            // Every draw the step takes is taken before its statements read the values, the step's one draw from it.
            if let Some(drawing) = step_draws.as_ref().map(|steps| &steps[*step]) {
                if !drawing.drawn.is_empty() || !drawing.resets.is_empty() {
                    registers.before_statements(moment, &drawing.drawn, &drawing.resets, first);
                }
            }
            // A step's statements are read before it changes anything, in the order stop, restart, mute; a morph's target
            // is never cut short, and the first step played never starts the pattern over, which would take no time.
            let statement_holds = |kind: usize| {
                values.statements[kind]
                    .as_ref()
                    .is_some_and(|statement| holds(statement, registers.before_step(moment, first)))
            };
            if changes_registers && statement_holds(STOP) {
                cut_at = Some(slot);
                done = true;
                break;
            }
            if changes_registers && slot > 0 && statement_holds(RESTART) {
                cut_at = Some(slot);
                break;
            }
            let muted = !counting && statement_holds(MUTE);
            let current = if uses_registers {
                registers.at_step(moment)
            } else {
                [0; DRAW_COUNT]
            };
            // A step with no note can send CC values too.
            for (lane, value) in values.cc.iter().enumerate() {
                if let Some(value) = value {
                    controls.push(Control {
                        time,
                        number: lane as i64,
                        value: *value,
                        slide: values.slide,
                    });
                }
            }
            if values.tie {
                let end = time + step_length;
                if let Some(place) = tied_to {
                    sounding[place] = tied(&sounding[place], end);
                }
                if let (Some(_), Some(switch)) = (tied_to, switch_tied_to) {
                    keyswitches[switch].end = end;
                }
                if tied_to.is_none() && slot == leading_ties {
                    leading_ties += 1;
                }
                continue;
            }
            let grabbed = match (&self.grab, grabs && values.grab) {
                (Some(source), true) => source.note_at(start + time),
                _ => None,
            };
            // A step with no note of its own can still grab one; with nothing to grab yet, it's silence, like an empty step.
            if values.degree.is_none() && grabbed.is_none() {
                tied_to = None;
                continue;
            }
            tied_to = Some(sounding.len());
            let mut velocity_added = if values.accent { self.accent } else { 0 };
            let mut note_moved = 0;
            if uses_registers && draws {
                if !drum {
                    note_moved += (0..DRAW_COUNT)
                        .map(|name| current[name] * values.note_adds[name])
                        .sum::<i64>();
                }
                velocity_added += (0..DRAW_COUNT)
                    .map(|name| current[name] * values.velocity_adds[name])
                    .sum::<i64>();
            }
            let mut effects = StepEffects::default();
            if let Some(hearing) = &self.hearing {
                effects = hearing.drift.borrow_mut().effects(
                    &hearing.names,
                    hearing.scene_start + start + time,
                    &hearing.origins,
                );
                velocity_added += effects.velocity;
            }
            let gate = gate_of(values, step_length).min(pass_length - time);
            switch_tied_to = None;
            if !values.keyswitch.is_empty() {
                // A keyswitch lasts as long as its note is written, whatever the note's probability or conditions decide.
                switch_tied_to = Some(keyswitches.len());
                keyswitches.push(SwitchedSlots {
                    start: time,
                    end: time + gate,
                    slots: values.keyswitch.clone(),
                });
            }
            let heard = !muted;
            let step_call = StepCall {
                values,
                length: gate,
                drum,
                where_: &where_,
                effects: &effects,
                velocity_added,
                note_moved,
                grabbed,
                heard,
                counting,
            };
            let step_sound = self.step(&step_call, rolls)?;
            sounding.push((time, step_sound));
        }
        let played = Pass {
            sounds: in_sequence(&sounding, pass_length, step_length),
            tied_from_before: step_length * Rational::whole(leading_ties as i128),
            length: pass_length,
            done: false,
            controls,
            keyswitches,
        };
        match cut_at {
            Some(cut_at) => cut_short(played, step_length * Rational::whole(cut_at as i128), done),
            None => Ok(played),
        }
    }

    /// What one step plays, lasting its gate, as more than one sound if it ratchets.
    fn step(&self, call: &StepCall<'_>, rolls: &mut DrawnWhenAsked) -> Rendered<Vec<Sound>> {
        let StepCall {
            values,
            length,
            drum,
            where_,
            effects,
            velocity_added,
            note_moved,
            grabbed,
            heard,
            counting,
        } = *call;
        let octave = values.octave.unwrap_or(if drum {
            self.default_drum_octave
        } else {
            self.default_octave
        });
        let velocity = (values.velocity.unwrap_or(self.default_velocity) + velocity_added)
            .clamp(MIN_VELOCITY, MAX_VELOCITY);
        let ratchet = values
            .ratchet
            .filter(|ratchet| *ratchet != 0)
            .unwrap_or(DEFAULT_RATCHET);
        let offset = values.ratchet_offset.unwrap_or(0);
        let transpose = if drum { 0 } else { self.transpose };
        let slice_length = length / Rational::whole(ratchet as i128);
        // A drift the clip hears moves its notes along the scale, but no drum's.
        let moved = note_moved + if drum { 0 } else { effects.degree };
        let play = StepPlay {
            values,
            length: slice_length,
            velocity,
            octave,
            drum,
            where_,
            effects,
        };
        let mut slices = Vec::new();
        for place in 0..ratchet {
            let shift = transpose + moved + place * offset;
            // Only the last slice glides into what follows the step.
            let glide = values.glide && place == ratchet - 1;
            let slice = Slice { glide, shift };
            let mut sound = match grabbed {
                Some(number) => self.grabbed_sound(&play, number, slice)?,
                None => self.sound(&play, slice)?,
            };
            // Most steps play one note as it is, so only a step with chord rows is voiced.
            if values.is_voiced() {
                let place = ScalePlace {
                    octave,
                    shift,
                    effects,
                };
                sound = self.voiced(sound, values, place)?;
            }
            slices.push(sound);
        }
        // A step whose statement mutes it isn't heard, so a ratchet sounds all its slices or none; counting plays every slice.
        if !heard {
            return Ok(slices
                .iter()
                .map(|piece| Sound::Rest(piece.place()))
                .collect());
        }
        if counting {
            return Ok(slices);
        }
        Ok(played_by_chance(
            slices,
            values.probability,
            effects.probability,
            rolls,
        ))
    }

    /// A grabbed note, moved along the clip's scale, or by half steps for drums, with the step's chord built on it; a note
    /// moved outside the MIDI range stays where it was grabbed, and a chord's note that would is left out.
    fn grabbed_sound(&self, play: &StepPlay<'_>, number: i64, slice: Slice) -> Rendered<Sound> {
        let StepPlay {
            values,
            length,
            velocity,
            drum,
            where_,
            ..
        } = *play;
        let Slice { glide, shift } = slice;
        let chord = values.chord.as_deref();
        let note = NoteSound {
            length: Some(length),
            midi: number,
            velocity: Some(velocity),
            glide,
            name: SHARP_NAMES[number.rem_euclid(HALF_STEPS_PER_OCTAVE) as usize],
        };
        let scale = if drum { None } else { self.clip_scale.as_ref() };
        let root = along_scale(note, shift, scale).unwrap_or(note);
        let Some(symbol) = chord.filter(|_| !drum) else {
            return Ok(Sound::Note(root));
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
                let above = SCALE_CHORDS
                    .iter()
                    .find(|(found, _)| *found == symbol)
                    .map(|(_, above)| above.to_vec())
                    .unwrap_or_default();
                (
                    Some(scale),
                    above.into_iter().filter(|above| *above != 0).collect(),
                )
            }
        };
        let mut notes = vec![root];
        for step in moves {
            if let Ok(moved) = along_scale(root, step, scale) {
                notes.push(moved);
            }
        }
        if notes.len() == 1 {
            return Ok(Sound::Note(root));
        }
        Ok(Sound::chord(notes))
    }

    /// A step's note or chord, moved by scale degrees or, for drums, half steps; a note moved outside the MIDI range goes
    /// to the nearest octave that fits.
    fn sound(&self, play: &StepPlay<'_>, slice: Slice) -> Rendered<Sound> {
        let StepPlay {
            octave,
            drum,
            where_,
            ..
        } = *play;
        let size = self.notes_per_octave(drum)?;
        let (octaves, shift) = (slice.shift.div_euclid(size), slice.shift.rem_euclid(size));
        let octave = (octave + octaves).clamp(MIN_OCTAVE, MAX_OCTAVE);
        let within_octave = Slice { shift, ..slice };
        let attempt = |at_octave: i64| -> Rendered<Result<Sound, OutOfRange>> {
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
            &[
                (problem_keys::WHERE, &where_),
                (problem_keys::PROBLEM, &problem.0),
            ],
        ))
    }

    /// A step's note or chord of the scale at an octave; the outer error refuses the set, the inner is a note that does
    /// not fit.
    fn degree_sound(
        &self,
        play: &StepPlay<'_>,
        slice: Slice,
        octave: i64,
    ) -> Rendered<Result<Sound, OutOfRange>> {
        let StepPlay {
            values,
            length,
            velocity,
            where_,
            effects,
            ..
        } = *play;
        let Slice { glide, shift } = slice;
        let Some(scale_name) = &self.scale_name else {
            return Err(refused(
                errors::ERR_NO_SCALE,
                &[
                    (problem_keys::WHERE, &where_),
                    (problem_keys::SCENE, &self.scene_number),
                ],
            ));
        };
        let asked = ScaleAsked {
            name: scale_name,
            octave,
            kind: values.chord_scale.as_deref(),
        };
        let scale: Scale = match self.scale_at(&asked, effects)? {
            Ok(scale) => scale,
            Err(problem) => return Ok(Err(OutOfRange(problem.0))),
        };
        let half_steps = values
            .accidental
            .as_deref()
            .and_then(|accidental| ACCIDENTALS.iter().find(|(found, _)| *found == accidental))
            .map(|(_, steps)| *steps)
            .unwrap_or(0);
        let degree = values.degree.as_ref().and_then(Data::as_i64).unwrap_or(0);
        let at = |degree: i64| {
            scale_sound(
                &scale,
                degree,
                shift,
                half_steps,
                Some(length),
                Some(velocity),
                glide,
            )
        };
        let symbol = values.chord.as_deref();
        if let Some(symbol) = symbol.filter(|symbol| fixed_chord(symbol).is_none()) {
            // A chord of scale notes: the step's degree and the scale degrees above it that a symbol like 7 names.
            let Some((_, above)) = SCALE_CHORDS.iter().find(|(found, _)| *found == symbol) else {
                return Err(refused(
                    errors::ERR_NO_SUCH_CHORD_SYMBOL,
                    &[(fill::SYMBOL, &symbol)],
                ));
            };
            let notes: Result<Vec<NoteSound>, OutOfRange> =
                above.iter().map(|above| at(degree + above)).collect();
            return Ok(notes.map(Sound::chord));
        }
        let root = match at(degree) {
            Ok(root) => root,
            Err(problem) => return Ok(Err(problem)),
        };
        Ok(match symbol.and_then(fixed_chord) {
            None => Ok(Sound::Note(root)),
            Some(shape) => Sound::chord_above(root, shape),
        })
    }
}
