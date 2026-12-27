// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the Guitar's hands play a string: what Played with, Hardness and Pick position make of a note's start, what a
//! note's techniques add, and what letting a note go does, each as the string's three operations (a pluck, a contact,
//! a change of length) or a move of its pitch.
//!
//! A plectrum is a narrow, stiff contact whose low-pass opens with Hardness and with velocity; a fingertip a wide, soft
//! one. Either lands on a string that sounds a few milliseconds before its note and rests there, damping what it
//! touches, until the pluck lets the string go. A tap drives the string onto its fret from the clearance above it (the
//! notes' section 3.4), with no pick. On a bass every pluck pulls the string as far again as its mode's table says. A
//! slap is the thumb striking the lower half of the strings near the end of the neck, a pop a finger pulling one of the
//! higher strings away and letting it snap back, both onto the frets, which a slapped string touches; a muted thumb is a
//! wide, soft pluck with the palm resting on the strings. A note marked Slap or Pop on a bass is slapped or popped
//! whatever Played with says, and a note marked Tap is tapped. A note marked Legato on a sounding string is slurred to
//! its fret, unpicked: a hammer-on up the neck, a pull-off down it. A harmonic, natural or pinched, is a light touch
//! over a node after the pick. A fretless's fingertip and fingerboard touch every stopped string.

use super::board::{BoardFeel, StopContacts};
use super::modal::{HandContact, HandRest, ModalString, StringPluck, FINGERTIP_REST, PICK_REST};
use super::settings::PlayedWith;
use super::{text, LONGEST_BEND, MOST_BEND_CENTS, SHORTEST_BEND};
use crate::dsp::{CENTS_A_SEMITONE, MILLISECONDS_A_SECOND};
use crate::synth::note_details::{LanePlace, NoteStyle, Techniques};
use crate::synth::oscillators::{type_move, PlacedNote, TIME_OCTAVES};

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
/// A plectrum's low-pass in hertz: its least, and how much Hardness opens it; how much of it velocity sets.
const PICK_CUTOFF: f64 = 3_000.0;
const PICK_HARDNESS_CUTOFF: f64 = 6_000.0;
const PICK_VELOCITY_SHARE: f64 = 0.4;
/// A fingertip's low-pass in hertz, likewise, and how much of it velocity sets.
const FINGER_CUTOFF: f64 = 800.0;
const FINGER_HARDNESS_CUTOFF: f64 = 1_700.0;
const FINGER_VELOCITY_SHARE: f64 = 0.3;
/// How far a pick and a fingertip pull the string, in meters: the least, and how much more at full velocity.
const PICK_HEIGHT: f64 = 0.0004;
const PICK_VELOCITY_HEIGHT: f64 = 0.0016;
const FINGER_HEIGHT: f64 = 0.0004;
const FINGER_VELOCITY_HEIGHT: f64 = 0.0014;
/// The clearance between the string and a fret, in meters: at the nut, and how much more each fret up.
const CLEARANCE: f64 = 0.0003;
const CLEARANCE_A_FRET: f64 = 0.0001;
/// How far a tap drives the string past the clearance's share, as a share of it: the least, and how much more at full
/// velocity; and its low-pass in hertz at no velocity, which velocity doubles at most.
const TAP_DRIVE: f64 = 0.8;
const TAP_VELOCITY_DRIVE: f64 = 1.2;
const TAP_CUTOFF: f64 = 1_800.0;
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

/// How the hands play: what plays the string, where and how hard, as the Guitar's settings set them, in meters and
/// shares; how far a pluck pulls, as a multiple of a guitar's; how many strings there are; what touches a stopped
/// string in front of the fingertip on a fretless, none where it is fretted; its mode's techniques in slot order; and
/// whether every note is palm-muted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GuitarHands {
    pub(crate) played_with: PlayedWith,
    pub(crate) pick_position: f64,
    pub(crate) hardness: f64,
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
    /// whole note, where it has Palm mute, every note is palm-muted or it is played with a muted thumb; a dead note,
    /// the fretting hand lying along the string, every partial damped within about 50 ms so that no pitch survives the
    /// pick's click and thump (the notes' 5.2); and a harmonic, a finger touching the string lightly over the node of
    /// a partial for a moment after the pick, so that only that partial and its multiples go on (the notes' 5.3).
    pub(crate) fn strike(
        &self,
        string: &mut ModalString,
        note: &PlacedNote,
        harmonic: Option<usize>,
    ) {
        let (fret, velocity) = (note.place.position(), note.velocity);
        let played_with = self.played_with_on(note.techniques);
        string.set_board(self.board_at(fret, played_with));
        match played_with {
            _ if self.is_slurred(note, string) => self.slur(string, fret, velocity),
            PlayedWith::Tapping => self.tap(string, fret, velocity),
            PlayedWith::Slap if self.is_popped(note.place, note.techniques) => {
                self.pop(string, fret, velocity);
            }
            PlayedWith::Slap => self.slap(string, fret, velocity),
            PlayedWith::Plectrum | PlayedWith::Fingers | PlayedWith::MutedThumb => {
                self.pick(string, fret, &self.pluck_at(velocity));
            }
        }
        if self.is_palm_muted(note) {
            string.touch(HandContact::PalmMute(self.palm_mute_depth), None);
        }
        if self.has(note.techniques, GuitarTechnique::DeadNote) {
            string.touch(HandContact::Lifted, None);
        }
        if let Some(partial) = harmonic {
            let place = string.length() / partial as f64;
            let node = HandContact::Rest { place, width: FINGERTIP_REST.width };
            string.touch(node, Some((HARMONIC_TOUCH_SECONDS * string.rate()) as u32));
        }
    }

    /// How the hand that plays a note of a style rests on its string before it lets the string go: a pick, or a
    /// fingertip, a muted thumb or a popping finger; none for a tapping finger or a slapping thumb, which strike, for a
    /// note slurred or slid into, which no hand plucks, and for a note with no place.
    pub(crate) fn rest_of(&self, style: &NoteStyle) -> Option<HandRest> {
        let place = style.place?;
        if style.slid || self.has(style.techniques, GuitarTechnique::Legato) {
            return None;
        }
        match self.played_with_on(style.techniques) {
            PlayedWith::Plectrum => Some(PICK_REST),
            PlayedWith::Fingers | PlayedWith::MutedThumb => Some(FINGERTIP_REST),
            PlayedWith::Slap => self.is_popped(place, style.techniques).then_some(FINGERTIP_REST),
            PlayedWith::Tapping => None,
        }
    }

    /// Land the hand that plays a note of a style on its string where it sounds, to rest there for so many samples: at
    /// the place the note is plucked at, and in place of the same hand's rest where it has landed for the note before.
    pub(crate) fn land(&self, string: &mut ModalString, style: &NoteStyle, samples: u32) {
        let Some(HandRest { width, .. }) = self.rest_of(style) else { return };
        if samples == 0 || !string.is_sounding() {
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

    /// Slur a sounding string to a fret: a hammer-on, the fretting finger coming down on a higher fret, the string
    /// going on vibrating at its new length, unpicked; or a pull-off, the finger leaving its fret sideways and plucking
    /// the string lightly there as it goes, the string sounding the lower fret (the notes' 5.4 and 5.5). The finger's
    /// knock on the fret is left out (4160 A).
    fn slur(&self, string: &mut ModalString, fret: i64, velocity: f64) {
        string.untouch(|_| true);
        let (left, left_length) = (string.fret(), string.length());
        if fret != left {
            string.change_length(fret);
        }
        if fret < left {
            string.pluck(&StringPluck {
                place: left_length,
                height: (PULL_OFF_HEIGHT + PULL_OFF_VELOCITY_HEIGHT * velocity) * self.pull,
                cutoff: FINGER_CUTOFF + FINGER_HARDNESS_CUTOFF * self.hardness,
                width: FINGERTIP_REST.width,
            });
        }
    }

    /// Whether a note is palm-muted: marked Palm mute, every note palm-muted, or played with a muted thumb.
    fn is_palm_muted(&self, note: &PlacedNote) -> bool {
        note.techniques.has(PALM_MUTE)
            || self.always_palm_mute
            || self.played_with == PlayedWith::MutedThumb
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

    /// Let a note go: the fretting finger lifts and its string falls silent.
    pub(crate) fn release(&self, string: &mut ModalString) {
        string.touch(HandContact::Lifted, None);
        string.lift_fingertip();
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

    /// Pick a string: the pick or finger that rested on it lets it go, stopped at the fret, as the pluck pulled it.
    fn pick(&self, string: &mut ModalString, fret: i64, pluck: &StringPluck) {
        self.prepare(string, fret);
        string.pluck(pluck);
    }

    /// Pop a string: a slapping hand's finger pulls it away from the frets and lets it snap back.
    fn pop(&self, string: &mut ModalString, fret: i64, velocity: f64) {
        self.prepare(string, fret);
        string.pluck(&self.pop_at(velocity));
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
    fn prepare(&self, string: &mut ModalString, fret: i64) {
        string.untouch(|_| true);
        if string.fret() != fret {
            string.change_length(fret);
        }
    }

    /// The pluck the pick, the fingertip or the thumb makes at Pick position at a velocity: its pull, low-pass and
    /// width.
    fn pluck_at(&self, velocity: f64) -> StringPluck {
        let place = self.pick_position;
        let finger_cutoff = |least: f64, opened: f64| {
            (least + opened * self.hardness)
                * (1.0 - FINGER_VELOCITY_SHARE + FINGER_VELOCITY_SHARE * velocity)
        };
        let finger_height = (FINGER_HEIGHT + FINGER_VELOCITY_HEIGHT * velocity) * self.pull;
        match self.played_with {
            PlayedWith::Fingers | PlayedWith::Slap => StringPluck {
                place,
                height: finger_height,
                cutoff: finger_cutoff(FINGER_CUTOFF, FINGER_HARDNESS_CUTOFF),
                width: FINGERTIP_REST.width,
            },
            PlayedWith::MutedThumb => StringPluck {
                place,
                height: finger_height,
                cutoff: finger_cutoff(THUMB_CUTOFF, THUMB_HARDNESS_CUTOFF),
                width: THUMB_WIDTH,
            },
            PlayedWith::Plectrum | PlayedWith::Tapping => StringPluck {
                place,
                height: (PICK_HEIGHT + PICK_VELOCITY_HEIGHT * velocity) * self.pull,
                cutoff: (PICK_CUTOFF + PICK_HARDNESS_CUTOFF * self.hardness)
                    * (1.0 - PICK_VELOCITY_SHARE + PICK_VELOCITY_SHARE * velocity),
                width: PICK_WIDTH,
            },
        }
    }

    /// The pluck a popping finger makes near the end of the neck at a velocity: pulled far and let snap back.
    fn pop_at(&self, velocity: f64) -> StringPluck {
        StringPluck {
            place: POP_PLACE,
            height: POP_HEIGHT + POP_VELOCITY_HEIGHT * velocity,
            cutoff: POP_CUTOFF + POP_HARDNESS_CUTOFF * self.hardness,
            width: POP_WIDTH,
        }
    }

    /// Tap a string: a finger drives it onto the fret, the string stopped there.
    fn tap(&self, string: &mut ModalString, fret: i64, velocity: f64) {
        string.untouch(|_| true);
        if string.fret() != fret {
            string.change_length(fret);
        }
        let clearance = CLEARANCE + CLEARANCE_A_FRET * fret as f64;
        let height = clearance * (TAP_DRIVE + TAP_VELOCITY_DRIVE * velocity);
        string.drive_end(height, TAP_CUTOFF * (1.0 + velocity));
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use llamatron_core::data::Data;
    use llamatron_core::editing::edited::SavedObject as _;

    use super::super::electric::{PickupPlaces, PickupSelection, PickupType};
    use super::super::fingering::{OpenTuning, MOST_STRINGS};
    use super::super::settings::GuitarOscillators;
    use super::super::strings::{strung, GuitarBody, StringSet};
    use super::*;
    use crate::dsp::testing::RATE;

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
        hands.pick(&mut string, 0, &hands.pluck_at(TOUCH));
        (hands, string)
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
