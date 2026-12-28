// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the Guitar's hands play a string: what Played with, Hardness and Pick position make of a note's start, what a
//! note's techniques add, and what letting a note go does, each as the string's three operations (a pluck, a contact,
//! a change of length) or a move of its pitch.
//!
//! A plectrum is a narrow, stiff contact whose low-pass opens with Hardness and with velocity; a fingertip a wide, soft
//! one. Either lands on a string that sounds a few milliseconds before its note and rests there, damping what it
//! touches, until the pluck lets the string go at the force it is pulled with, so that a shorter string, which gives
//! less, is pulled less far. A tap is a finger that brings the string down onto its fret from its height above it, at
//! the speed that the velocity gives the finger, with no pick (the notes' section 3.4); a tapped note below the note
//! that its string sounds is the finger there letting the string go, so that it springs from where it was bent over that
//! fret. On a bass every pluck pulls the string as far again as its mode's table says. A slap is the thumb striking the
//! lower half of the strings near the end of the neck, a pop a finger pulling one of the higher strings away and letting
//! it snap back, both onto the frets, which a slapped string touches; a muted thumb is a wide, soft pluck with the palm
//! resting on the strings. A note marked Slap or Pop on a bass is slapped or popped whatever Played with says, and a
//! note marked Tap is tapped. A note marked Legato on a sounding string is slurred to its fret, unpicked: a hammer-on up
//! the neck, which lands as a tap does, a pull-off down it, which flicks the string as it lets it go. A harmonic,
//! natural or pinched, is a light touch over a node after the pick. A fretless's fingertip and fingerboard touch every
//! stopped string.

use std::cmp::Ordering;

use super::board::{BoardFeel, StopContacts};
use super::modal::{HandContact, HandRest, ModalString, StringPluck, FINGERTIP_REST, PICK_REST};
use super::noises::{HandNoise, HandNoises};
use super::settings::PlayedWith;
use super::strings::{StringPhysics, Winding};
use super::strokes::{stroke_notes, ChordSpread, Crossing};
use super::{text, LONGEST_BEND, MOST_BEND_CENTS, SHORTEST_BEND};
use crate::dsp::{decibel_gain, CENTS_A_SEMITONE, MILLISECONDS_A_SECOND};
use crate::synth::note_details::{LanePlace, NoteStyle, NoteToPlace, Techniques};
use crate::synth::oscillators::{free_phase, type_move, PlacedNote, TIME_OCTAVES};

/// A way of playing a note that a step's keyswitch slot chooses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GuitarTechnique {
    PalmMute,
    Legato,
    Bend,
    Vibrato,
    DeadNote,
    Harmonic,
    Squeal,
    Tap,
    BarVibrato,
    BarDip,
    Slap,
    Pop,
}

impl GuitarTechnique {
    /// Its name, as its keyswitch slot shows it.
    pub(crate) fn label(self) -> &'static str {
        match self {
            GuitarTechnique::PalmMute => text::MSG_PALM_MUTE,
            GuitarTechnique::Legato => text::MSG_LEGATO,
            GuitarTechnique::Bend => text::MSG_BEND,
            GuitarTechnique::Vibrato => text::MSG_VIBRATO,
            GuitarTechnique::DeadNote => text::MSG_DEAD_NOTE,
            GuitarTechnique::Harmonic => text::MSG_HARMONIC,
            GuitarTechnique::Squeal => text::MSG_SQUEAL,
            GuitarTechnique::Tap => text::MSG_TAP,
            GuitarTechnique::BarVibrato => text::MSG_BAR_VIBRATO,
            GuitarTechnique::BarDip => text::MSG_BAR_DIP,
            GuitarTechnique::Slap => text::MSG_SLAP_TECHNIQUE,
            GuitarTechnique::Pop => text::MSG_POP,
        }
    }
}

/// The electric guitar's techniques, in the order of the keyswitch slots that choose them, most common first.
pub(crate) static ELECTRIC_TECHNIQUES: &[GuitarTechnique] = &[
    GuitarTechnique::PalmMute,
    GuitarTechnique::Legato,
    GuitarTechnique::Bend,
    GuitarTechnique::Vibrato,
    GuitarTechnique::DeadNote,
    GuitarTechnique::Harmonic,
    GuitarTechnique::Squeal,
    GuitarTechnique::Tap,
    GuitarTechnique::BarVibrato,
    GuitarTechnique::BarDip,
];
/// The bass's techniques in the same slots, Slap and Pop in the slots of Squeal and Bar dip, which a bass has no use
/// for (4406 A).
pub(crate) static BASS_TECHNIQUES: &[GuitarTechnique] = &[
    GuitarTechnique::PalmMute,
    GuitarTechnique::Legato,
    GuitarTechnique::Bend,
    GuitarTechnique::Vibrato,
    GuitarTechnique::DeadNote,
    GuitarTechnique::Harmonic,
    GuitarTechnique::Slap,
    GuitarTechnique::Tap,
    GuitarTechnique::BarVibrato,
    GuitarTechnique::Pop,
];
/// The places in those lists of the techniques every mode plays: Palm mute the first, Bend the third.
pub const PALM_MUTE: usize = 0;
pub const BEND: usize = 2;

/// A mode's techniques in the order of the keyswitch slots that choose them, by which a note's slots are read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TechniqueSlots(&'static [GuitarTechnique]);

impl TechniqueSlots {
    /// The electric guitar's.
    pub const ELECTRIC: TechniqueSlots = TechniqueSlots(ELECTRIC_TECHNIQUES);

    /// The slots of a list of techniques.
    pub(crate) const fn new(techniques: &'static [GuitarTechnique]) -> TechniqueSlots {
        TechniqueSlots(techniques)
    }

    /// The slot of a technique, none where the mode does not play it.
    fn slot(self, technique: GuitarTechnique) -> Option<usize> {
        self.0.iter().position(|own| *own == technique)
    }

    /// Whether a note's slots mark it with a technique.
    pub(crate) fn has(self, marked: Techniques, technique: GuitarTechnique) -> bool {
        self.slot(technique).is_some_and(|slot| marked.has(slot))
    }

    /// The techniques of a note marked with one technique: none where the mode does not play it.
    pub fn marking(self, technique: GuitarTechnique) -> Techniques {
        let none = Techniques::default();
        self.slot(technique).map_or(none, |slot| none.with(slot))
    }

    /// Whether a note's techniques keep it off an open string: a bend, which only a fretted string can make, and a
    /// tap, which drives the string onto a fret.
    pub(crate) fn needs_a_fret(self, marked: Techniques) -> bool {
        self.has(marked, GuitarTechnique::Bend) || self.has(marked, GuitarTechnique::Tap)
    }
}

/// The harmonics a light touch over a node leaves, each by the semitones it sounds above the stopped string and the
/// partial it is: the octave, the octave and a fifth, two octaves and two octaves and a major third, at the twelfth,
/// seventh, fifth and fourth frets of an open string (the notes' 5.3). The pinched harmonic a Squeal makes is the
/// third of them, two octaves above the fret it is played at (4481 B).
const HARMONICS: [(i64, usize); 4] = [(12, 2), (19, 3), (24, 4), (28, 5)];
const SQUEAL_PARTIAL: usize = 4;

/// The partial a harmonic some semitones above its stopped string is, where one is.
pub(crate) fn harmonic_partial(semitones: i64) -> Option<usize> {
    HARMONICS.iter().find(|(above, _)| *above == semitones).map(|(_, partial)| *partial)
}

/// The semitones a harmonic of a partial sounds above its stopped string.
pub(crate) fn harmonic_semitones(partial: usize) -> i64 {
    HARMONICS.iter().find(|(_, own)| *own == partial).map_or(0, |(above, _)| *above)
}

/// The semitones a pinched harmonic sounds above the fret it is played at.
pub fn squeal_semitones() -> i64 {
    harmonic_semitones(SQUEAL_PARTIAL)
}

/// A raised cosine's middle and swing, by which a bend rises smoothly from its start to its top.
const RAISED_MIDDLE: f64 = 0.5;
const RAISED_SWING: f64 = 0.5;

/// How the Bend technique bends a note: up so many semitones, over so many seconds from the note's start, then staying
/// there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Bend {
    pub(crate) semitones: f64,
    pub(crate) seconds: f64,
}

impl Bend {
    /// The bend as the Mod Matrix moves it, each sample of its span: Bend amount by its whole range for a move of one,
    /// limited to its ends; Bend time by TIME_OCTAVES octaves for a move of one, limited to its shortest and longest.
    pub(crate) fn moved_by(&self, of_type: &[f64]) -> Bend {
        let most = MOST_BEND_CENTS as f64 / CENTS_A_SEMITONE;
        let amount = self.semitones + of_type[type_move::BEND] * most;
        let time = self.seconds * (of_type[type_move::BEND_TIME] * TIME_OCTAVES).exp2();
        let seconds = |milliseconds: i64| milliseconds as f64 / MILLISECONDS_A_SECOND;
        Bend {
            semitones: amount.clamp(0.0, most),
            seconds: time.clamp(seconds(SHORTEST_BEND), seconds(LONGEST_BEND)),
        }
    }

    /// How far a bent note is raised a time after it starts, in semitones, rising as a raised cosine.
    pub(crate) fn raised_at(&self, seconds: f64) -> f64 {
        let along = (seconds / self.seconds).clamp(0.0, 1.0);
        self.semitones * (RAISED_MIDDLE - RAISED_SWING * (std::f64::consts::PI * along).cos())
    }
}

/// A fretting finger's vibrato: a small repeated bend above the note, never below it, how far in cents, how many
/// times a second, and when it starts after the note does and how long it takes to come in, in seconds (the notes'
/// 5.8: 4 to 7 times a second, 10 to 50 cents).
const VIBRATO_CENTS: f64 = 30.0;
const VIBRATO_RATE: f64 = 5.5;
/// The vibrato bar's vibrato: the whole bridge tilted, below and above the note, how far each way in cents and how
/// many times a second.
const BAR_VIBRATO_CENTS: f64 = 25.0;
const BAR_VIBRATO_RATE: f64 = 6.0;
/// When either vibrato starts after the note does, and how long it takes to come in, in seconds.
const VIBRATO_FROM: f64 = 0.15;
const VIBRATO_RISE: f64 = 0.2;
/// The vibrato bar's dip: how far the pitch falls, in semitones, when it starts after the note does and how long the
/// fall and the return take together, in seconds.
const BAR_DIP_SEMITONES: f64 = 1.0;
const BAR_DIP_FROM: f64 = 0.05;
const BAR_DIP_SECONDS: f64 = 0.25;

/// The techniques of a note that move its pitch as it sounds: a fretting finger's vibrato, the vibrato bar's vibrato
/// and the bar's dip and return.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct PitchTechniques {
    pub(crate) has_vibrato: bool,
    pub(crate) has_bar_vibrato: bool,
    pub(crate) has_bar_dip: bool,
}

impl PitchTechniques {
    /// The semitones they move a note by a time after it starts, in seconds.
    pub(crate) fn moved_at(self, seconds: f64) -> f64 {
        let since = seconds - VIBRATO_FROM;
        let coming_in = (since / VIBRATO_RISE).clamp(0.0, 1.0);
        let turn = |rate: f64| 2.0 * std::f64::consts::PI * rate * since.max(0.0);
        let mut moved = 0.0;
        if self.has_vibrato {
            let above = RAISED_MIDDLE - RAISED_SWING * turn(VIBRATO_RATE).cos();
            moved += VIBRATO_CENTS / CENTS_A_SEMITONE * coming_in * above;
        }
        if self.has_bar_vibrato {
            moved +=
                BAR_VIBRATO_CENTS / CENTS_A_SEMITONE * coming_in * turn(BAR_VIBRATO_RATE).sin();
        }
        if self.has_bar_dip {
            let along = ((seconds - BAR_DIP_FROM) / BAR_DIP_SECONDS).clamp(0.0, 1.0);
            let down = RAISED_MIDDLE - RAISED_SWING * (2.0 * std::f64::consts::PI * along).cos();
            moved -= BAR_DIP_SEMITONES * down;
        }
        moved
    }
}

/// A plectrum's width, in meters.
const PICK_WIDTH: f64 = 0.002;
/// A plectrum's low-pass in hertz, two straight lines over Hardness: at no Hardness, the Hardness from 0 to 1 where the
/// lines meet, and from there up a base and how much Hardness opens it; and the share of it the softest touch leaves,
/// and how much more a touch at full velocity adds.
const SOFT_PICK_CUTOFF: f64 = 1_000.0;
const PICK_LINES_MEET: f64 = 0.7;
const PICK_CUTOFF: f64 = 3_000.0;
const PICK_HARDNESS_CUTOFF: f64 = 6_000.0;
const PICK_SOFTEST: f64 = 0.15;
const PICK_VELOCITY_SHARE: f64 = 0.97;
/// A fingertip's low-pass in hertz, its least and how much Hardness opens it, and how much of it velocity sets.
const FINGER_CUTOFF: f64 = 800.0;
const FINGER_HARDNESS_CUTOFF: f64 = 1_700.0;
const FINGER_VELOCITY_SHARE: f64 = 0.3;
/// How far a pick and a fingertip pull an open string at full velocity, in meters, and the power of the velocity that the
/// pull, the speed of a finger that lands on a string and what a soft finger gives a sounding one grow with.
const PICK_PULL: f64 = 0.002_376;
const FINGER_PULL: f64 = 0.002_151;
const TOUCH_CURVE: f64 = 1.5;
/// The velocity, from 0 to 1, at which the levels of the sounds are matched, and from which on a finger takes up nothing
/// of what it gives a sounding string.
pub(crate) const REFERENCE_VELOCITY: f64 = 100.0 / 127.0;
/// How much stronger the notes of each kind of soft stroke are than the stroke alone makes them, in decibels.
const PALM_MUTE_RISE: f64 = 6.6;
const TAP_RISE: f64 = 4.9;
const SLUR_RISE: f64 = -2.8;
const SLAP_RISE: f64 = 4.4;

/// A kind of stroke that is softer than one that lets a string ring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SoftStroke {
    /// The string damped by the picking hand's edge.
    PalmMuted,
    /// The string sounded by a tapping hand's finger, which lands on it or lets it go.
    Tapped,
    /// The sounding string hammered on to a higher fret or pulled off to a lower one by the fretting hand.
    Slurred,
    /// The string slapped or popped.
    Slapped,
}

impl SoftStroke {
    /// How much stronger its notes are than the stroke alone makes them, in decibels.
    fn rise_decibels(self) -> f64 {
        match self {
            SoftStroke::PalmMuted => PALM_MUTE_RISE,
            SoftStroke::Tapped => TAP_RISE,
            SoftStroke::Slurred => SLUR_RISE,
            SoftStroke::Slapped => SLAP_RISE,
        }
    }
}

/// How high the strings are above the plane of the frets, in meters: at the bridge, and an open string at the nut.
const SADDLE_HEIGHT: f64 = 0.0027;
const NUT_HEIGHT: f64 = 0.0003;
/// How fast a finger moves as it lands on a string or leaves it at full velocity, in meters a second; and the low-pass
/// of the tip that lands, in hertz, its least and how much Hardness opens it.
const FINGER_SPEED: f64 = 5.0;
const TAP_CUTOFF: f64 = 1_500.0;
const TAP_HARDNESS_CUTOFF: f64 = 5_000.0;
/// How far a finger that taps the fret it is on again lifts before it lands, as a share of the open string's height
/// there.
const RETAP_LIFT: f64 = 0.6;
/// The low-pass of a string that springs from its bend over a fret as a finger lets it go, as a share of how many times
/// a second the finger's speed crosses that bend.
const RELEASE_CORNER: f64 = 0.6;
/// How far a pull-off's fingertip pulls the string as it leaves its fret, in meters: the least, and how much more at
/// full velocity, a third of a fingertip's pluck.
const PULL_OFF_HEIGHT: f64 = 0.00013;
const PULL_OFF_VELOCITY_HEIGHT: f64 = 0.00047;
/// How long a harmonic's finger touches the string over its node after the pick, in seconds (the notes' 5.3: 30 to
/// 100 ms).
const HARMONIC_TOUCH_SECONDS: f64 = 0.06;

/// A thumb's width, in meters; a muted thumb's low-pass in hertz, its least and how much Hardness opens it.
const THUMB_WIDTH: f64 = 0.020;
const THUMB_CUTOFF: f64 = 500.0;
const THUMB_HARDNESS_CUTOFF: f64 = 700.0;
/// Where a slap and a pop strike, in meters from the bridge: near the end of a bass's neck.
const SLAP_PLACE: f64 = 0.26;
const POP_PLACE: f64 = 0.22;
/// A slap's speed toward the frets in meters a second, its least and how much more at full velocity; its low-pass in
/// hertz, its least and how much Hardness opens it.
const SLAP_SPEED: f64 = 4.0;
const SLAP_VELOCITY_SPEED: f64 = 8.0;
const SLAP_CUTOFF: f64 = 4_000.0;
const SLAP_HARDNESS_CUTOFF: f64 = 4_000.0;
/// How far a pop pulls the string away from the frets, in meters, its least and how much more at full velocity; its
/// width in meters, and its low-pass in hertz, its least and how much Hardness opens it.
const POP_HEIGHT: f64 = 0.0025;
const POP_VELOCITY_HEIGHT: f64 = 0.003;
const POP_WIDTH: f64 = 0.008;
const POP_CUTOFF: f64 = 5_000.0;
const POP_HARDNESS_CUTOFF: f64 = 3_000.0;

/// How much nearer the neck a pick's upstroke lands, in meters, and how far it pulls the string, as a share of a
/// downstroke's pull.
const UP_PLACE: f64 = 0.004;
const UP_PULL: f64 = 0.9;
/// How far a stroke lands from the place it aims at, in meters, and how much more or less than its velocity asks it pulls
/// the string, as a share, at the most.
const PLACE_SPREAD: f64 = 0.0025;
const STRENGTH_SPREAD: f64 = 0.07;
/// The nearest the bridge a stroke lands, in meters.
const PLACE_LEAST: f64 = 0.01;
/// The draws from a note's random number, each by its place and the next one's, so that no two are related.
const DRAW_PLACE: usize = 0;
const DRAW_STRENGTH: usize = 2;
const DRAW_LIFT: usize = 4;
/// How long a pick and a thumb take from one string to the next as they cross a chord, in seconds.
const PICK_CROSSING: Crossing = Crossing { gap: 0.007, has_upstrokes: true };
const THUMB_CROSSING: Crossing = Crossing { gap: 0.010, has_upstrokes: false };
/// How hard a string is pulled as a hand crosses a chord, as a share of the string's before it.
const STRUM_FADE: f64 = 0.95;

/// How one stroke differs from the last, each from -1 to 1 and more often near 0: where it lands, how hard it pulls and
/// how slowly the finger that ends its note lets go.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct HandDraw {
    pub(crate) place: f64,
    pub(crate) strength: f64,
    pub(crate) lift: f64,
}

/// A number from -1 to 1 drawn from a note's random number, at a place of its own.
pub(crate) fn drawn(random: f64, place: usize) -> f64 {
    2.0 * free_phase(random, place) - 1.0
}

impl HandDraw {
    /// The draw of a note, each part the mean of two numbers.
    pub(crate) fn of(random: f64) -> HandDraw {
        let mean = |place: usize| f64::midpoint(drawn(random, place), drawn(random, place + 1));
        HandDraw { place: mean(DRAW_PLACE), strength: mean(DRAW_STRENGTH), lift: mean(DRAW_LIFT) }
    }

    /// How much harder than its velocity asks it pulls the string, as a multiple.
    fn pull(self) -> f64 {
        1.0 + STRENGTH_SPREAD * self.strength
    }

    /// Where it lands when it aims at a place, in meters from the bridge.
    fn landing(self, place: f64) -> f64 {
        (place + PLACE_SPREAD * self.place).max(PLACE_LEAST)
    }
}

/// How far a finger's knock on a fret drives the string at full velocity and full noise, in meters, the share of it that
/// the softest finger leaves, and its low-pass in hertz.
const KNOCK_HEIGHT: f64 = 0.000_05;
const KNOCK_SOFTEST: f64 = 0.5;
const KNOCK_CUTOFF: f64 = 6_000.0;
/// The fewest frets the fretting hand moves along a string that make it squeak.
const FEWEST_FRETS_SQUEAKED: i8 = 2;

/// Knock a string on the fret that ends it, as a finger brings it down there: at a share of a full knock, as loud as the
/// hands' noises are now.
pub(crate) fn knock(string: &mut ModalString, noises: &HandNoises, share: f64) {
    if noises.finger > 0.0 && share > 0.0 {
        string.drive_end(KNOCK_HEIGHT * noises.finger * share, KNOCK_CUTOFF);
    }
}

/// How high a string stopped at a fret, the nut where that is 0, is above the plane of the frets at another fret, in
/// meters: on the straight line from the bridge to its stop.
fn height_over(string: &ModalString, stop: i64, fret: i64) -> f64 {
    let along = string.length_at(fret) / string.length_at(stop);
    let at_stop = if stop == 0 { NUT_HEIGHT } else { 0.0 };
    SADDLE_HEIGHT * (1.0 - along) + at_stop * along
}

/// How far a force that pulls an open string to a height at a place pulls it where it is stopped, in meters.
fn let_go_height(open_height: f64, string: &ModalString, place: f64) -> f64 {
    let stiffness = |length: f64| 1.0 / place + 1.0 / (length - place);
    open_height * stiffness(string.length_at(0)) / stiffness(string.length())
}

/// How fast a finger moves as it lands on a string or leaves it at a velocity, in meters a second.
fn finger_speed(velocity: f64) -> f64 {
    FINGER_SPEED * velocity.powf(TOUCH_CURVE)
}

/// How much of the way between a sounding string's height and its fret a finger gives the string as it hammers on or lets
/// go at a velocity, a share: a soft fingertip takes up the rest.
fn travel_share(velocity: f64) -> f64 {
    (velocity / REFERENCE_VELOCITY).powf(TOUCH_CURVE).min(1.0)
}

/// The low-pass of a pick of a Hardness, from 0 to 1, in hertz, before the touch sets its share of it.
fn pick_cutoff(hardness: f64) -> f64 {
    let upper_line = |hardness: f64| PICK_CUTOFF + PICK_HARDNESS_CUTOFF * hardness;
    if hardness >= PICK_LINES_MEET {
        return upper_line(hardness);
    }
    let rise = upper_line(PICK_LINES_MEET) - SOFT_PICK_CUTOFF;
    SOFT_PICK_CUTOFF + rise * hardness / PICK_LINES_MEET
}

/// How the hands play: what plays the string, where and how hard, as the Guitar's settings set them, in meters and
/// shares; whether notes that start together are strummed; how loud the hands' noises are; how far a pluck pulls, as a
/// multiple of a guitar's; how many strings there are; what touches a stopped string in front of the fingertip on a
/// fretless, none where it is fretted; its mode's techniques in slot order; and whether every note is palm-muted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GuitarHands {
    pub(crate) played_with: PlayedWith,
    pub(crate) pick_position: f64,
    pub(crate) hardness: f64,
    pub(crate) strums_chords: bool,
    pub(crate) noises: HandNoises,
    pub(crate) palm_mute_depth: f64,
    pub(crate) pull: f64,
    pub(crate) strings: usize,
    pub(crate) fretless: Option<Option<BoardFeel>>,
    pub(crate) techniques: TechniqueSlots,
    pub(crate) always_palm_mute: bool,
}

impl GuitarHands {
    /// Start a note on a string at its place's fret and its velocity, with its techniques: slurred where it has
    /// Legato and its string sounds; palm-muted, the picking hand's edge resting on the string by the bridge for the
    /// whole note, where it has Palm mute, every note is palm-muted or it is played with a muted thumb; and a dead note,
    /// the fretting hand lying along the string, every partial damped within about 50 ms so that no pitch survives the
    /// pick's click and thump (the notes' 5.2).
    pub(crate) fn strike(&self, string: &mut ModalString, note: &PlacedNote, draw: HandDraw) {
        let (fret, velocity) = (note.place.position(), note.velocity);
        let played_with = self.played_with_on(note.techniques);
        string.set_board(self.board_at(fret, played_with));
        match played_with {
            _ if self.is_slurred(note, string) => self.slur(string, note, draw),
            PlayedWith::Tapping => self.land_finger(string, note),
            PlayedWith::Slap if self.is_popped(note.place, note.techniques) => {
                self.pick(string, fret, &self.pop_at(velocity, draw));
            }
            PlayedWith::Slap => self.slap(string, fret, velocity),
            PlayedWith::Plectrum | PlayedWith::Fingers | PlayedWith::MutedThumb => {
                self.pick(string, fret, &self.pluck_at(note, draw));
            }
        }
        if self.is_palm_muted(note) {
            string.touch(HandContact::PalmMute(self.palm_mute_depth), None);
        }
        if self.has(note.techniques, GuitarTechnique::DeadNote) {
            string.touch(HandContact::Lifted, None);
        }
    }

    /// Touch a string that has just been struck lightly over the node of a partial for a moment, so that only that
    /// partial and its multiples go on: a harmonic (the notes' 5.3).
    pub(crate) fn touch_node(string: &mut ModalString, partial: usize) {
        let place = string.length() / partial as f64;
        let node = HandContact::Rest { place, width: FINGERTIP_REST.width };
        string.touch(node, Some((HARMONIC_TOUCH_SECONDS * string.rate()) as u32));
    }

    /// How the hand that plays a note of a style rests on its string before the note: a pick, or a fingertip, a tapping
    /// one with them, a muted thumb or a popping finger; none for a slapping thumb, which strikes, for a note slurred,
    /// slid into or moved from another string, which no hand starts, and for a note with no place.
    pub(crate) fn rest_of(&self, style: &NoteStyle) -> Option<HandRest> {
        let place = style.place?;
        let is_slurred = self.has(style.techniques, GuitarTechnique::Legato);
        if style.slid || style.moved || is_slurred {
            return None;
        }
        match self.played_with_on(style.techniques) {
            PlayedWith::Plectrum => Some(PICK_REST),
            PlayedWith::Fingers | PlayedWith::MutedThumb | PlayedWith::Tapping => {
                Some(FINGERTIP_REST)
            }
            PlayedWith::Slap => self.is_popped(place, style.techniques).then_some(FINGERTIP_REST),
        }
    }

    /// Bring the hand that plays a note of a style to its string where it sounds, to rest there for so many samples: at
    /// the place the note is plucked at, and in place of the same hand's rest where it has landed for the note before;
    /// for a tap, the finger on the fret that it plays again loosened as it lifts, and nothing at any other fret.
    pub(crate) fn land(&self, string: &mut ModalString, style: &NoteStyle, samples: u32) {
        let Some(HandRest { width, .. }) = self.rest_of(style) else { return };
        if samples == 0 || !string.is_sounding() {
            return;
        }
        if self.is_tapped(style.techniques) {
            if style.place.is_some_and(|place| place.position() == string.fret()) {
                string.touch(HandContact::Loosened { eased: 1.0 }, Some(samples));
            }
            return;
        }
        let place = match self.played_with_on(style.techniques) {
            PlayedWith::Slap => POP_PLACE,
            _ => self.pick_position,
        };
        let rest = HandContact::Rest { place, width };
        string.untouch(|contact| *contact == rest);
        string.touch(rest, Some(samples));
    }

    /// Whether the fretting hand squeaks along a string on its way to a note of a style: where it moves far enough along
    /// a wound string, its noise on.
    pub(crate) fn squeaks(&self, style: &NoteStyle, string: &StringPhysics) -> bool {
        style.shift.abs() >= FEWEST_FRETS_SQUEAKED
            && self.noises.finger > 0.0
            && string.winding().is_some()
    }

    /// The squeak of the fretting finger as it moves so many meters along a string: none on a plain one, or its noise
    /// off.
    pub(crate) fn squeak_over(&self, meters: f64, string: &StringPhysics) -> Option<HandNoise> {
        let Winding { ridges, sharpness, .. } = string.winding()?;
        (self.noises.finger > 0.0).then_some(HandNoise::Squeak { ridges, sharpness, meters })
    }

    /// The scrape of the pick that rests on a string before a note of a style at a velocity: none where no pick plays it
    /// or its noise is off.
    pub(crate) fn scrape(
        &self,
        style: &NoteStyle,
        velocity: f64,
        string: &StringPhysics,
    ) -> Option<HandNoise> {
        let is_picked = self.rest_of(style) == Some(PICK_REST);
        let (cutoff, share) = (pick_cutoff(self.hardness), string.scrape_share());
        let scrape = HandNoise::Scrape { cutoff, share, velocity };
        (is_picked && self.noises.pick > 0.0).then_some(scrape)
    }

    /// The partial of its stopped string a note sounds as a harmonic, where it is one: marked Harmonic and placed
    /// where its pitch is a harmonic of its string's stopped length, or marked Squeal and placed two octaves below its
    /// pitch, where the picking hand's thumb pinches it; none for any other note. The stopped string's pitch is its
    /// open string's and its place's fret.
    pub(crate) fn harmonic(&self, note: &PlacedNote, stopped_pitch: i64) -> Option<usize> {
        let above = note.pitch.round() as i64 - stopped_pitch;
        if self.has(note.techniques, GuitarTechnique::Harmonic) {
            return harmonic_partial(above);
        }
        let is_pinched =
            self.has(note.techniques, GuitarTechnique::Squeal) && above == squeal_semitones();
        is_pinched.then_some(SQUEAL_PARTIAL)
    }

    /// Whether a note is slurred from the note before on its string, not picked: marked Legato, its string sounding.
    fn is_slurred(&self, note: &PlacedNote, string: &ModalString) -> bool {
        self.has(note.techniques, GuitarTechnique::Legato) && string.is_sounding()
    }

    /// Slur a sounding string to a note's fret: a hammer-on, the fretting finger landing on a higher fret; or a pull-off,
    /// the finger leaving its fret sideways and flicking the string as it goes, the string sounding the lower fret (the
    /// notes' 5.4 and 5.5).
    fn slur(&self, string: &mut ModalString, note: &PlacedNote, draw: HandDraw) {
        string.untouch(|_| true);
        match note.place.position().cmp(&string.fret()) {
            Ordering::Greater => self.land_finger(string, note),
            Ordering::Less => {
                let flick = PULL_OFF_HEIGHT + PULL_OFF_VELOCITY_HEIGHT * note.velocity;
                self.release_finger(string, note, flick * self.pull * draw.pull());
            }
            Ordering::Equal => {}
        }
    }

    /// Whether a note at a fret of a string is the finger that stops the sounding string higher up leaving it: that
    /// finger is still on it.
    fn is_finger_leaving(fret: i64, string: &ModalString) -> bool {
        string.is_sounding() && string.has_finger() && fret < string.fret()
    }

    /// The share of a full knock that the finger of a note makes as it brings its string down onto a fret: a tapping
    /// finger's, unless the finger on a higher fret leaves the string for it, and a hammering one's, which comes down
    /// above the fret its sounding string is stopped at; none where no finger strikes a fret, and for a note that moves
    /// from another string, whose knock was made there.
    pub(crate) fn knock_of(&self, note: &PlacedNote, string: &ModalString) -> f64 {
        let fret = note.place.position();
        let is_landing = if self.is_slurred(note, string) {
            fret > string.fret()
        } else {
            self.is_tapped(note.techniques) && !Self::is_finger_leaving(fret, string)
        };
        if is_landing && !note.moved {
            KNOCK_SOFTEST + (1.0 - KNOCK_SOFTEST) * note.velocity
        } else {
            0.0
        }
    }

    /// Whether a tapping finger plays a note of some techniques.
    pub(crate) fn is_tapped(&self, marked: Techniques) -> bool {
        self.played_with_on(marked) == PlayedWith::Tapping
    }

    /// Whether a note is palm-muted: marked Palm mute, every note palm-muted, or played with a muted thumb.
    fn is_palm_muted(&self, note: &PlacedNote) -> bool {
        note.techniques.has(PALM_MUTE)
            || self.always_palm_mute
            || self.played_with == PlayedWith::MutedThumb
    }

    /// Whether a hand moves a string at all to start a note on it: not where the note is slurred to the fret that the
    /// string sounds already.
    pub(crate) fn moves_string(&self, note: &PlacedNote, string: &ModalString) -> bool {
        !(self.is_slurred(note, string) && note.place.position() == string.fret())
    }

    /// The kind of soft stroke that starts a note on a string, a palm mute before any other and a tap before a slur; none
    /// where the string is let ring.
    fn soft_stroke(&self, note: &PlacedNote, string: &ModalString) -> Option<SoftStroke> {
        if self.is_palm_muted(note) {
            Some(SoftStroke::PalmMuted)
        } else if self.is_tapped(note.techniques) {
            Some(SoftStroke::Tapped)
        } else if self.is_slurred(note, string) {
            Some(SoftStroke::Slurred)
        } else {
            let is_slapped = self.played_with_on(note.techniques) == PlayedWith::Slap;
            is_slapped.then_some(SoftStroke::Slapped)
        }
    }

    /// How much stronger a note on a string is than its stroke alone makes it, as a multiple.
    pub(crate) fn rise(&self, note: &PlacedNote, string: &ModalString) -> f64 {
        self.soft_stroke(note, string).map_or(1.0, |stroke| decibel_gain(stroke.rise_decibels()))
    }

    /// Whether a note's techniques mark it with a technique of its mode.
    fn has(&self, marked: Techniques, technique: GuitarTechnique) -> bool {
        self.techniques.has(marked, technique)
    }

    /// The techniques a note is marked with that move its pitch as it sounds.
    pub(crate) fn pitch_techniques(&self, note: &PlacedNote) -> PitchTechniques {
        PitchTechniques {
            has_vibrato: self.has(note.techniques, GuitarTechnique::Vibrato),
            has_bar_vibrato: self.has(note.techniques, GuitarTechnique::BarVibrato),
            has_bar_dip: self.has(note.techniques, GuitarTechnique::BarDip),
        }
    }

    /// What plays a note of some techniques: a slapping hand where they are Slap or Pop, a tapping finger where they
    /// are Tap, else Played with.
    fn played_with_on(&self, marked: Techniques) -> PlayedWith {
        if self.has(marked, GuitarTechnique::Slap) || self.has(marked, GuitarTechnique::Pop) {
            PlayedWith::Slap
        } else if self.has(marked, GuitarTechnique::Tap) {
            PlayedWith::Tapping
        } else {
            self.played_with
        }
    }

    /// How the hand plays the notes of a chord: a pick, a thumb or the fingers one after another, where it strums them;
    /// two hands, tapping or slapping, together.
    pub(crate) fn chord_spread(&self) -> ChordSpread {
        match self.played_with {
            _ if !self.strums_chords => ChordSpread::Together,
            PlayedWith::Plectrum => ChordSpread::Crossed(PICK_CROSSING),
            PlayedWith::MutedThumb => ChordSpread::Crossed(THUMB_CROSSING),
            PlayedWith::Fingers => ChordSpread::Fingered { thumb: THUMB_CROSSING },
            PlayedWith::Tapping | PlayedWith::Slap => ChordSpread::Together,
        }
    }

    /// Every note of a list that has no stroke yet given one, and the notes that start together strummed.
    pub(crate) fn stroke_notes(&self, notes: &mut [NoteToPlace]) {
        stroke_notes(self.chord_spread(), notes, |style| self.is_plucked(style));
    }

    /// Whether a hand plucks a note of a style, so that it can strum it.
    fn is_plucked(&self, style: &NoteStyle) -> bool {
        self.rest_of(style).is_some() && !self.is_tapped(style.techniques)
    }

    /// What touches a string stopped at a fret in front of its stop: a fretless's fingertip and fingerboard where it is
    /// stopped, the frets under a slapped fretted string, else nothing.
    fn board_at(&self, fret: i64, played_with: PlayedWith) -> StopContacts {
        match self.fretless {
            Some(feel) if fret > 0 => StopContacts::fingerboard(feel),
            Some(_) => StopContacts::default(),
            None if played_with == PlayedWith::Slap => StopContacts::frets(),
            None => StopContacts::default(),
        }
    }

    /// Whether a slapping hand pops a note's string rather than slapping it: where the note is marked Pop; where it is
    /// marked Slap, never; else on the higher half of the strings, where the octave above a slapped note lies.
    fn is_popped(&self, place: LanePlace, marked: Techniques) -> bool {
        if self.has(marked, GuitarTechnique::Pop) {
            return true;
        }
        !self.has(marked, GuitarTechnique::Slap) && place.lane() >= self.strings / 2
    }

    /// Pick a string: the pick or finger that rested on it lets it go, stopped at the fret, pulled there by the force that
    /// pulls the open string as far as the pluck says.
    fn pick(&self, string: &mut ModalString, fret: i64, pluck: &StringPluck) {
        self.prepare(string, fret);
        let height = let_go_height(pluck.height, string, pluck.place_on(string.length()));
        string.pluck(&StringPluck { height, ..*pluck });
    }

    /// Slap a string: the thumb strikes it toward the frets near the end of the neck.
    fn slap(&self, string: &mut ModalString, fret: i64, velocity: f64) {
        self.prepare(string, fret);
        string.strike(&StringPluck {
            place: SLAP_PLACE,
            height: -(SLAP_SPEED + SLAP_VELOCITY_SPEED * velocity),
            cutoff: SLAP_CUTOFF + SLAP_HARDNESS_CUTOFF * self.hardness,
            width: THUMB_WIDTH,
        });
    }

    /// Ready a string for a note: every contact taken away, the plucking hand's rest with them, and the string stopped
    /// at the fret.
    pub(crate) fn prepare(&self, string: &mut ModalString, fret: i64) {
        string.untouch(|_| true);
        if string.fret() != fret {
            string.change_length(fret);
        }
    }

    /// The pluck the pick, the fingertip or the thumb makes near Pick position as it plays a note: its pull, low-pass
    /// and width; a pick's upstroke nearer the neck and lighter, and each string that a hand has crossed before leaving
    /// it lighter.
    fn pluck_at(&self, note: &PlacedNote, draw: HandDraw) -> StringPluck {
        let velocity = note.velocity;
        let is_up = note.is_up && self.played_with == PlayedWith::Plectrum;
        let (up_place, up_pull) = if is_up { (UP_PLACE, UP_PULL) } else { (0.0, 1.0) };
        let place = draw.landing(self.pick_position + up_place);
        let faded = STRUM_FADE.powi(i32::from(note.strum.crossed));
        let finger_cutoff = |least: f64, opened: f64| {
            (least + opened * self.hardness)
                * (1.0 - FINGER_VELOCITY_SHARE + FINGER_VELOCITY_SHARE * velocity)
        };
        let touch = velocity.powf(TOUCH_CURVE) * self.pull * draw.pull() * up_pull * faded;
        let pulled = |farthest: f64| farthest * touch;
        match self.played_with {
            PlayedWith::Fingers | PlayedWith::Slap => StringPluck {
                place,
                height: pulled(FINGER_PULL),
                cutoff: finger_cutoff(FINGER_CUTOFF, FINGER_HARDNESS_CUTOFF),
                width: FINGERTIP_REST.width,
            },
            PlayedWith::MutedThumb => StringPluck {
                place,
                height: pulled(FINGER_PULL),
                cutoff: finger_cutoff(THUMB_CUTOFF, THUMB_HARDNESS_CUTOFF),
                width: THUMB_WIDTH,
            },
            PlayedWith::Plectrum | PlayedWith::Tapping => StringPluck {
                place,
                height: pulled(PICK_PULL),
                cutoff: pick_cutoff(self.hardness)
                    * (PICK_SOFTEST + PICK_VELOCITY_SHARE * velocity),
                width: PICK_WIDTH,
            },
        }
    }

    /// The pluck a popping finger makes near the end of the neck at a velocity: a slapping hand's finger pulls the
    /// string far away from the frets and lets it snap back.
    fn pop_at(&self, velocity: f64, draw: HandDraw) -> StringPluck {
        StringPluck {
            place: draw.landing(POP_PLACE),
            height: (POP_HEIGHT + POP_VELOCITY_HEIGHT * velocity) * draw.pull(),
            cutoff: POP_CUTOFF + POP_HARDNESS_CUTOFF * self.hardness,
            width: POP_WIDTH,
        }
    }

    /// Land a finger on a note's fret of a string, as a tap and a hammer-on do. The string's end moves from where the
    /// string is over that fret, its own motion in it, down to the fret, and never up from it, at the finger's speed:
    /// from an open string's height where it is silent; from its height over the fret above its stop where it sounds, of
    /// which a soft finger takes up a part; from as high as the finger lifts where it sounds that same fret. Below its
    /// stop, the finger there lets it go instead, or, where that finger has left it, the new one lands from an open
    /// string's height.
    fn land_finger(&self, string: &mut ModalString, note: &PlacedNote) {
        let fret = note.place.position();
        string.untouch(|_| true);
        if Self::is_finger_leaving(fret, string) {
            return self.release_finger(string, note, 0.0);
        }
        let open_height = height_over(string, 0, fret);
        let travel = if !string.is_sounding() || fret < string.fret() {
            string.change_length(fret);
            open_height
        } else if fret > string.fret() {
            let height = height_over(string, string.fret(), fret) * travel_share(note.velocity);
            (height + string.change_length(fret)).max(0.0)
        } else {
            RETAP_LIFT * open_height
        };
        string.land_end(travel, travel / finger_speed(note.velocity), self.tap_cutoff());
    }

    /// Lift the finger that stops a string, the string stopped at a note's lower fret under it, or open: the string
    /// springs from where it was bent over the fret that is left, flicked so far besides, in meters, or from as far on
    /// the other side where a board or frets are under it, which it would start inside. A finger that lifts softly takes
    /// a part of both from it.
    fn release_finger(&self, string: &mut ModalString, note: &PlacedNote, flick: f64) {
        let fret = note.place.position();
        let left = string.length();
        let share = travel_share(note.velocity);
        let bend = height_over(string, fret, string.fret()) * share;
        string.change_length(fret);
        let depth = bend + flick * share;
        string.pluck(&StringPluck {
            place: left,
            height: if string.is_over_board() { depth } else { -depth },
            cutoff: (RELEASE_CORNER * finger_speed(note.velocity) / bend).min(self.tap_cutoff()),
            width: FINGERTIP_REST.width,
        });
    }

    /// The low-pass of the fingertip that lands on a string, in hertz.
    fn tap_cutoff(&self) -> f64 {
        TAP_CUTOFF + TAP_HARDNESS_CUTOFF * self.hardness
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use llamatron_core::data::Data;
    use llamatron_core::editing::edited::SavedObject as _;
    use llamatron_math::constants::units::PAIR;

    use super::super::electric::{PickupPlaces, PickupSelection, PickupType};
    use super::super::fingering::{OpenTuning, MOST_STRINGS};
    use super::super::settings::GuitarOscillators;
    use super::super::strings::{strung, GuitarBody, StringSet};
    use super::*;
    use crate::dsp::testing::RATE;
    use crate::synth::note_details::PickStroke;

    const LOW_E: usize = 0;
    /// How hard the string is picked, from 0 to 1, and how long before the note the hand lands, in samples.
    const TOUCH: f64 = 0.6;
    const LANDS_BEFORE: u32 = 384;

    /// A plain note on the open low E string.
    fn plain() -> NoteStyle {
        NoteStyle { place: Some(LanePlace::new(0, 0)), ..NoteStyle::NONE }
    }

    /// The Guitar's hands at its defaults, and the open low E string they have picked.
    fn hands_and_string() -> (GuitarHands, ModalString) {
        let hands = GuitarOscillators::from_data(&Data::Map(Vec::new())).hands();
        let physics = strung(StringSet::Regular, GuitarBody::Solid, OpenTuning::Standard)[LOW_E];
        let (selection, kind) = (PickupSelection::Neck, PickupType::SingleCoil);
        let pickups = PickupPlaces::new(selection, kind, LOW_E, MOST_STRINGS);
        let mut string = ModalString::new(physics, pickups, RATE);
        hands.pick(
            &mut string,
            0,
            &hands.pluck_at(&plucked_note(PickStroke::Down), HandDraw::default()),
        );
        (hands, string)
    }

    /// The open low E string plucked by a stroke.
    fn plucked_note(stroke: PickStroke) -> PlacedNote {
        let is_up = stroke == PickStroke::Up;
        PlacedNote { velocity: TOUCH, is_up, ..PlacedNote::default() }
    }

    /// How the hands at the defaults, but for what plays the strings, pluck with a stroke and a draw.
    fn plucked(played_with: PlayedWith, stroke: PickStroke, draw: HandDraw) -> StringPluck {
        let hands = GuitarOscillators::from_data(&Data::Map(Vec::new())).hands();
        GuitarHands { played_with, ..hands }.pluck_at(&plucked_note(stroke), draw)
    }

    /// Both strokes, the downstroke first.
    const STROKES: [PickStroke; PAIR] = [PickStroke::Down, PickStroke::Up];

    /// The least difference between two plucks that counts, as a share.
    const NEAR: f64 = 1e-9;

    #[test]
    fn a_picks_upstroke_lands_nearer_the_neck_and_pulls_less_and_a_fingers_does_not() {
        let none = HandDraw::default();
        let [down, up] = STROKES.map(|stroke| plucked(PlayedWith::Plectrum, stroke, none));
        assert!((up.place - down.place - UP_PLACE).abs() < NEAR, "{down:?}, {up:?}");
        assert!((up.height / down.height - UP_PULL).abs() < NEAR, "{down:?}, {up:?}");
        let fingers = STROKES.map(|stroke| plucked(PlayedWith::Fingers, stroke, none));
        assert_eq!(fingers[0], fingers[1]);
    }

    #[test]
    fn a_draw_moves_where_a_stroke_lands_and_how_hard_it_pulls() {
        let pluck = |draw: HandDraw| plucked(PlayedWith::Plectrum, PickStroke::Down, draw);
        let own = pluck(HandDraw::default());
        let moved = pluck(HandDraw { place: 1.0, strength: 1.0, lift: 0.0 });
        assert!((moved.place - own.place - PLACE_SPREAD).abs() < NEAR, "{own:?}, {moved:?}");
        assert!((moved.height / own.height - 1.0 - STRENGTH_SPREAD).abs() < NEAR, "{moved:?}");
        let nearest = HandDraw { place: -1.0, ..HandDraw::default() }.landing(PLACE_LEAST);
        assert!((nearest - PLACE_LEAST).abs() < NEAR, "{nearest}");
    }

    #[test]
    fn a_notes_draw_repeats_and_differs_from_notes_to_note_around_its_middle() {
        let notes = 1_000;
        let random = |note: i32| f64::from(note) * 2.0 / f64::from(notes) - 1.0;
        let draws: Vec<HandDraw> = (0..notes).map(|note| HandDraw::of(random(note))).collect();
        let first = draws[0];
        assert_eq!(first, HandDraw::of(random(0)));
        assert!(first.place != first.strength && first.strength != first.lift, "{first:?}");
        let farthest = 0.05;
        let parts: &[fn(&HandDraw) -> f64] =
            &[|draw| draw.place, |draw| draw.strength, |draw| draw.lift];
        for part in parts {
            let mean = draws.iter().map(part).sum::<f64>() / f64::from(notes);
            assert!(mean.abs() <= farthest, "the draws' middle is {mean}");
        }
    }

    /// What touches a string.
    fn contacts_of(mut string: ModalString) -> Vec<HandContact> {
        let touching = RefCell::new(Vec::new());
        string.untouch(|contact| {
            touching.borrow_mut().push(*contact);
            false
        });
        touching.into_inner()
    }

    #[test]
    fn a_hand_that_lands_again_for_one_note_rests_once() {
        let (hands, mut string) = hands_and_string();
        let rest = HandContact::Rest { place: hands.pick_position, width: PICK_REST.width };
        for samples in [LANDS_BEFORE, LANDS_BEFORE / 2] {
            hands.land(&mut string, &plain(), samples);
            assert_eq!(contacts_of(string), [rest]);
        }
    }

    #[test]
    fn a_hand_that_lands_leaves_a_harmonics_finger_on_the_string() {
        let (hands, mut string) = hands_and_string();
        let place = string.length() / 2.0;
        let finger = HandContact::Rest { place, width: FINGERTIP_REST.width };
        string.touch(finger, None);
        hands.land(&mut string, &plain(), LANDS_BEFORE);
        let rest = HandContact::Rest { place: hands.pick_position, width: PICK_REST.width };
        assert_eq!(contacts_of(string), [finger, rest]);
    }
}
