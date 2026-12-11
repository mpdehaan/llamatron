// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Shapes as a clip plays: Density
//! thins a finished clip's notes, the strongest places in the bar kept longest; Swell scales their velocity; Articulate
//! their length, each by a percentage ramping from its start to its end over its span, then holding, repeating or bouncing.
//! A dropped note becomes a rest of its length, and a lengthened one is held past its place but never past the track's next
//! note. How loud the clip plays, its velocity stacked on its scene's, track's and instrument's, with a ramp in and out,
//! scales every note besides.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::Rational;
use llamatron_midi::{MAX_VELOCITY, MIN_VELOCITY};
use llamatron_model::file::constants::file_format;
use llamatron_model::file::constants::file_format::ShapeWords;
use llamatron_model::objects::clip::ClipSlot;
use llamatron_model::objects::generators::shapes::ShapesSettings;
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::scene;
use llamatron_model::objects::scene::Scene;
use llamatron_model::schema::tables::defaults::DEFAULT_VELOCITY;
use llamatron_model::schema::validation::BarsOrLength;

use crate::sound::{NoteSound, Playable};
use crate::units::{HALVES, QUARTERS_A_WHOLE_NOTE, UNCHANGED_PERCENT};

const FULL: i128 = 100;
const BAR_START: i64 = 0;
const BAR_MIDDLE: i64 = 1;
const ON_A_BEAT: i64 = 2;
const ON_AN_EIGHTH: i64 = 3;
const ON_A_SIXTEENTH: i64 = 4;
const FINER: i64 = 5;
/// The weakest place a step is accented at: on a beat.
const ACCENTED: i64 = ON_A_BEAT;
/// A bounce's lap there and back, two lengths; and the density, in percent, from which the beats' eighths play, each
/// stronger place playing from a fraction of it.
const THERE_AND_BACK: i128 = 2;
const DENSITY_STEP: i128 = 25;
/// The shapes, in the order a file and a reshaping take them; Density and Articulate a clip or scene may set itself.
pub const SHAPES: &[&str] = &[ShapeWords::DENSITY, ShapeWords::SWELL, ShapeWords::ARTICULATE];
pub const PLACED_SHAPES: &[&str] = &[ShapeWords::DENSITY, ShapeWords::ARTICULATE];

/// One shape as set somewhere: its start and end percentages, its over in whole notes or None for the whole span, its then,
/// and a Swell's accent.
#[derive(Clone, Debug)]
pub struct ShapeValues {
    pub start: Rational,
    pub end: Rational,
    pub over: Option<Rational>,
    pub then: String,
    pub accent: i64,
}

/// A shape where it runs: its values, the span its whole ramp covers, and how far into that span the clip starts.
pub struct PlacedShape {
    pub values: ShapeValues,
    pub span: Rational,
    pub offset: Rational,
}

impl PlacedShape {
    /// A shape running over a span from the span's start.
    pub fn from_the_start(values: ShapeValues, span: Rational) -> PlacedShape {
        PlacedShape { values, span, offset: Rational::ZERO }
    }

    /// The shape's percentage at a time of the clip.
    #[inline]
    fn percent_at(&self, time: Rational) -> Rational {
        percent_at(&self.values, time + self.offset, self.span)
    }
}

/// One shape as an object holds it: its start and end as percentages, how long it takes, and what it does after.
#[derive(Clone, Debug, Default)]
pub struct ShapeParts {
    pub start: Option<Rational>,
    pub end: Option<Rational>,
    pub over: Option<BarsOrLength>,
    pub then: Option<String>,
}

impl ShapeParts {
    /// A Shapes generator's shape of a kind, through the generator's own getters.
    pub fn of_shapes(settings: &GeneratorSettings, shape: &str) -> ShapeParts {
        ShapeParts {
            start: settings.shape_start(shape),
            end: settings.shape_end(shape),
            over: settings.shape_over(shape),
            then: settings.shape_then(shape),
        }
    }

    /// A clip's shape of a kind, through the clip's own getters; blank for a kind a clip does not shape.
    pub fn of_clip(clip: &ClipSlot, shape: &str) -> ShapeParts {
        match shape {
            ShapeWords::DENSITY => ShapeParts {
                start: clip.density_start(),
                end: clip.density_end(),
                over: clip.density_over(),
                then: clip.density_then(),
            },
            ShapeWords::ARTICULATE => ShapeParts {
                start: clip.articulate_start(),
                end: clip.articulate_end(),
                over: clip.articulate_over(),
                then: clip.articulate_then(),
            },
            _ => ShapeParts::default(),
        }
    }

    /// A scene's shape of a kind, through the scene's own getters; blank for a kind a scene does not shape.
    pub fn of_scene(scene: &Scene, shape: &str) -> ShapeParts {
        match shape {
            ShapeWords::DENSITY => ShapeParts {
                start: scene.own(&scene::DENSITY.start).map(|start| Rational::whole(start.into())),
                end: scene.own(&scene::DENSITY.end).map(|end| Rational::whole(end.into())),
                over: scene.own(&scene::DENSITY.over).and_then(|over| over.length()),
                then: scene.own(&scene::DENSITY.then).map(str::to_string),
            },
            ShapeWords::ARTICULATE => ShapeParts {
                start: scene
                    .own(&scene::ARTICULATE.start)
                    .map(|start| Rational::whole(start.into())),
                end: scene.own(&scene::ARTICULATE.end).map(|end| Rational::whole(end.into())),
                over: scene.own(&scene::ARTICULATE.over).and_then(|over| over.length()),
                then: scene.own(&scene::ARTICULATE.then).map(str::to_string),
            },
            _ => ShapeParts::default(),
        }
    }
}

/// A shape's values from its parts, the over a length in whole notes of a bar, or None where both its start and end are
/// blank.
pub fn shape_values(parts: ShapeParts, accent: i64, bar: Rational) -> Option<ShapeValues> {
    if parts.start.is_none() && parts.end.is_none() {
        return None;
    }
    let over = parts.over.map(|over| match over {
        BarsOrLength::Bars(count) => bar * Rational::whole(count as i128),
        BarsOrLength::Length(length) => length,
    });
    Some(ShapeValues {
        start: parts.start.unwrap_or(Rational::whole(UNCHANGED_PERCENT)),
        end: parts.end.unwrap_or(Rational::whole(UNCHANGED_PERCENT)),
        over,
        then: parts.then.unwrap_or(file_format::ShapeThen::HOLD.to_string()),
        accent,
    })
}

/// A shape's percentage at a time from its start, ramping from start to end over its over, or the whole span, then holding,
/// repeating or bouncing.
fn percent_at(values: &ShapeValues, time: Rational, span: Rational) -> Rational {
    let length = values.over.unwrap_or(span);
    if length == Rational::ZERO {
        return values.end;
    }
    let place = time / length;
    let share = match values.then.as_str() {
        file_format::ShapeThen::REPEAT => place - Rational::whole(place.floor()),
        file_format::ShapeThen::BOUNCE => {
            let lap = place
                - Rational::whole(
                    THERE_AND_BACK * (place / Rational::whole(THERE_AND_BACK)).floor(),
                );
            if lap > Rational::whole(1) {
                Rational::whole(THERE_AND_BACK) - lap
            } else {
                lap
            }
        }
        _ => place.min(Rational::whole(1)),
    };
    values.start + (values.end - values.start) * share
}

/// A velocity ramp placed on a clip: the percentages it starts from and reaches, how long it lasts and when it begins, from
/// the clip's start.
#[derive(Clone, Debug)]
pub struct PlacedRamp {
    pub start: Rational,
    pub end: Rational,
    pub span: Rational,
    pub begins: Rational,
}

/// How loud a clip plays over its time: the percentage that holds, and its ramps in and out.
#[derive(Clone, Debug)]
pub struct PlacedVelocity {
    pub level: Rational,
    pub ramp_in: Option<PlacedRamp>,
    pub ramp_out: Option<PlacedRamp>,
}

/// One ramp as written, before it is placed: its ends as percentages of the written velocity, its bars, and whether the bars
/// are the clip's own.
pub struct VelocityRamp {
    pub start: Rational,
    pub end: Rational,
    pub over: Rational,
    pub of_clip: bool,
}

/// A level scaled by a percentage, or kept where there is none.
fn scaled(level: Rational, percent: Option<Rational>) -> Rational {
    match percent {
        None => level,
        Some(percent) => level * percent / Rational::whole(UNCHANGED_PERCENT),
    }
}

/// One loudness ramp as a clip or a scene holds it: its ends as percentages and its bars, each blank where unset, and
/// whether its bars are the clip's own.
#[derive(Clone, Copy, Debug, Default)]
pub struct StoredRampParts {
    pub start: Option<Rational>,
    pub end: Option<Rational>,
    pub over: Option<Rational>,
    pub of_clip: bool,
}

impl StoredRampParts {
    /// The clip's parts where it gives them, else the scene's, part by part; the bars the clip's own where it gives them.
    fn over(&self, scene: &StoredRampParts) -> StoredRampParts {
        StoredRampParts {
            start: self.start.or(scene.start),
            end: self.end.or(scene.end),
            over: self.over.or(scene.over),
            of_clip: self.over.is_some(),
        }
    }

    /// The ramp at a level, or None where it has no bars or neither end.
    fn placed_at(&self, level: Rational) -> Option<VelocityRamp> {
        let over = self.over?;
        if self.start.is_none() && self.end.is_none() {
            return None;
        }
        Some(VelocityRamp {
            start: scaled(level, self.start),
            end: scaled(level, self.end),
            over,
            of_clip: self.of_clip,
        })
    }
}

/// A clip's or a scene's loudness as it holds it: its level and its ramps in and out.
#[derive(Clone, Copy, Debug, Default)]
pub struct StoredLoudness {
    pub level: Option<Rational>,
    pub ramp_in: StoredRampParts,
    pub ramp_out: StoredRampParts,
}

impl StoredLoudness {
    /// A scene's loudness, through its own getters.
    pub fn of_scene(scene: &Scene) -> StoredLoudness {
        let percent = |value: Option<i64>| value.map(|value| Rational::whole(i128::from(value)));
        StoredLoudness {
            level: percent(scene.own(&scene::VELOCITY)),
            ramp_in: StoredRampParts {
                start: percent(scene.own(&scene::VELOCITY_IN.start)),
                end: percent(scene.own(&scene::VELOCITY_IN.end)),
                over: percent(scene.own(&scene::VELOCITY_IN.over)),
                of_clip: false,
            },
            ramp_out: StoredRampParts {
                start: percent(scene.own(&scene::VELOCITY_OUT.start)),
                end: percent(scene.own(&scene::VELOCITY_OUT.end)),
                over: percent(scene.own(&scene::VELOCITY_OUT.over)),
                of_clip: false,
            },
        }
    }

    /// A clip's loudness, through its own getters.
    pub fn of_clip(clip: &ClipSlot) -> StoredLoudness {
        let percent = |value: Option<i64>| value.map(|value| Rational::whole(i128::from(value)));
        StoredLoudness {
            level: percent(clip.velocity_percent()),
            ramp_in: StoredRampParts {
                start: percent(clip.velocity_in_start()),
                end: percent(clip.velocity_in_end()),
                over: percent(clip.velocity_in_over()),
                of_clip: false,
            },
            ramp_out: StoredRampParts {
                start: percent(clip.velocity_out_start()),
                end: percent(clip.velocity_out_end()),
                over: percent(clip.velocity_out_over()),
                of_clip: false,
            },
        }
    }
}

/// How loud a clip plays: its level, and its ramps in and out.
pub struct ClipLoudness {
    pub level: Rational,
    pub ramp_in: Option<VelocityRamp>,
    pub ramp_out: Option<VelocityRamp>,
}

impl ClipLoudness {
    /// How loud a clip plays from its scene's settings, its own, and the outer levels of its instrument and track: the levels
    /// stacking, each a percentage of the others, and a clip's ramp fields winning over its scene's, field by field.
    pub fn of(
        scene: &StoredLoudness,
        clip: &StoredLoudness,
        outer: &[Option<Rational>],
    ) -> ClipLoudness {
        let mut level = Rational::whole(UNCHANGED_PERCENT);
        for share in outer.iter().copied().chain([scene.level, clip.level]) {
            level = scaled(level, share);
        }
        ClipLoudness {
            level,
            ramp_in: clip.ramp_in.over(&scene.ramp_in).placed_at(level),
            ramp_out: clip.ramp_out.over(&scene.ramp_out).placed_at(level),
        }
    }

    pub fn changes_nothing(&self) -> bool {
        self.level == Rational::whole(UNCHANGED_PERCENT)
            && self.ramp_in.is_none()
            && self.ramp_out.is_none()
    }
}

/// The percentage of its written velocity a note plays at, at a time from its clip's start.
fn velocity_percent_at(velocity: &PlacedVelocity, time: Rational) -> Rational {
    if let Some(ramp) = &velocity.ramp_in {
        let place = time - ramp.begins;
        if place < ramp.span {
            return ramp.start + (ramp.end - ramp.start) * place / ramp.span;
        }
    }
    if let Some(ramp) = &velocity.ramp_out {
        let place = time - ramp.begins;
        if place >= Rational::ZERO {
            return ramp.start
                + (ramp.end - ramp.start) * (place / ramp.span).min(Rational::whole(1));
        }
    }
    velocity.level
}

/// How strong a start's place in the bar is, the bar's start the strongest.
fn strength(start: Rational, bar: Rational, beat: Rational) -> i64 {
    let within = start - bar * Rational::whole((start / bar).floor());
    if within == Rational::ZERO {
        return BAR_START;
    }
    if within == bar / Rational::whole(HALVES) {
        return BAR_MIDDLE;
    }
    for (level, unit) in [
        (ON_A_BEAT, beat),
        (ON_AN_EIGHTH, beat / Rational::whole(HALVES)),
        (ON_A_SIXTEENTH, beat / Rational::whole(QUARTERS_A_WHOLE_NOTE)),
    ] {
        if (within / unit).is_whole() {
            return level;
        }
    }
    FINER
}

/// Whether a note at a place of a strength plays at a density: the strongest places keep playing longest.
fn plays_at(density: Rational, level: i64) -> bool {
    let above = match level {
        BAR_START => Rational::ZERO,
        BAR_MIDDLE => Rational::new(DENSITY_STEP, QUARTERS_A_WHOLE_NOTE),
        ON_A_BEAT => Rational::new(DENSITY_STEP, HALVES),
        ON_AN_EIGHTH => Rational::whole(DENSITY_STEP),
        ON_A_SIXTEENTH => Rational::whole(DENSITY_STEP * 2),
        _ => return density >= Rational::whole(FULL),
    };
    density >= Rational::whole(FULL) || density > above
}

/// What shapes a clip's sounds, each shape where it runs or None, with its velocity, over the clip's span.
pub struct ClipShapes {
    pub density: Option<PlacedShape>,
    pub swell: Option<PlacedShape>,
    pub articulate: Option<PlacedShape>,
    pub velocity: Option<PlacedVelocity>,
    pub span: Rational,
    pub bar: Rational,
    pub beat: Rational,
}

impl ClipShapes {
    /// A clip's sounds reshaped, each keeping its place.
    pub fn reshaped(&self, sounds: &[Playable]) -> Vec<Playable> {
        let mut starts = Vec::new();
        let mut now = Rational::ZERO;
        for sound in sounds {
            starts.push(now);
            now = now + sound.place();
        }
        // Where the next sound that is no rest starts, for each sound, or the span's end after the last.
        let mut following = vec![self.span; sounds.len()];
        let mut upcoming = self.span;
        for place in (0..sounds.len()).rev() {
            following[place] = upcoming;
            if !sounds[place].is_rest() {
                upcoming = starts[place];
            }
        }
        let mut result = Vec::new();
        for (place, sound) in sounds.iter().enumerate() {
            if sound.is_rest() {
                result.push(sound.clone());
                continue;
            }
            let time = starts[place];
            let level = strength(time, self.bar, self.beat);
            if let Some(density) = &self.density {
                if !plays_at(density.percent_at(time), level) {
                    result.push(Playable::Rest(sound.place()));
                    continue;
                }
            }
            let mut sound = sound.clone();
            if let Some(swell) = &self.swell {
                let mut scale = swell.percent_at(time);
                if level <= ACCENTED {
                    scale = scale
                        + Rational::whole(swell.values.accent as i128) * scale
                            / Rational::whole(FULL);
                }
                sound = with_velocity(&sound, scale);
            }
            if let Some(velocity) = &self.velocity {
                sound = with_velocity(&sound, velocity_percent_at(velocity, time));
            }
            if let Some(articulate) = &self.articulate {
                let room = following[place] - starts[place];
                result.extend(with_length(&sound, articulate.percent_at(time), room));
                continue;
            }
            result.push(sound);
        }
        result
    }
}

fn scaled_note(note: &NoteSound, scale: Rational) -> NoteSound {
    let velocity = note.velocity.unwrap_or(DEFAULT_VELOCITY);
    let scaled = (Rational::whole(velocity as i128) * scale / Rational::whole(FULL))
        .round()
        .clamp(MIN_VELOCITY as i128, MAX_VELOCITY as i128) as i64;
    NoteSound { velocity: Some(scaled), ..*note }
}

/// A sound with every note's velocity scaled by a percentage, held to the velocities MIDI allows.
fn with_velocity(sound: &Playable, scale: Rational) -> Playable {
    match sound {
        Playable::Note(note) => Playable::Note(scaled_note(note, scale)),
        Playable::Chord { length, notes } => Playable::Chord {
            length: *length,
            notes: notes.iter().map(|note| scaled_note(note, scale)).collect(),
        },
        Playable::Held { length, sound } => {
            Playable::Held { length: *length, sound: Box::new(with_velocity(sound, scale)) }
        }
        Playable::Phrase { length, parts } => Playable::Phrase {
            length: *length,
            parts: parts.iter().map(|part| with_velocity(part, scale)).collect(),
        },
        other => other.clone(),
    }
}

/// The positions a sound becomes when it sounds for a share of its written length, held past its place where longer but
/// never past room, the time until the track's next note.
fn with_length(sound: &Playable, share: Rational, room: Rational) -> Vec<Playable> {
    if let Playable::Phrase { .. } = sound {
        return vec![sound.clone()];
    }
    let played = match sound {
        Playable::Held { sound, .. } => sound.as_ref(),
        other => other,
    };
    let written = match played {
        Playable::Chord { notes, .. } => {
            notes.iter().filter_map(|note| note.length).max().unwrap_or(Rational::ZERO)
        }
        other => other.place(),
    };
    let place = sound.place();
    let wanted = written * (share / Rational::whole(FULL));
    let lasting = if room > Rational::ZERO { wanted.min(room) } else { wanted };
    if lasting == place {
        return vec![played.lasting(Some(lasting))];
    }
    if lasting < place {
        return vec![played.lasting(Some(lasting)), Playable::Rest(place - lasting)];
    }
    vec![Playable::held(played.lasting(Some(lasting)), place)]
}
