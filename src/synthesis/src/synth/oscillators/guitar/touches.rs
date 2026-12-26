// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the Guitar's hands play a string: what Played with, Hardness and Pick position make of a note's start, what a
//! note's techniques add, and what letting a note go does, each as the string's three operations (a pluck, a contact,
//! a change of length) or a move of its pitch.
//!
//! A plectrum is a narrow, stiff contact whose low-pass opens with Hardness and with velocity; a fingertip a wide, soft
//! one. Before each pluck the pick rests on a sounding string for a few milliseconds, damping what it touches. A tap
//! drives the string onto its fret from the clearance above it (the notes' section 3.4), with no pick.

use super::modal::{HandContact, ModalString, StringPluck};
use super::settings::PlayedWith;
use super::text;
use crate::synth::note_details::Techniques;
use crate::synth::oscillators::PlacedNote;

/// The Guitar's techniques by name, in the order of the keyswitch slots that choose them, most common first.
pub(crate) static TECHNIQUES: &[&str] = &[
    text::MSG_PALM_MUTE,
    text::MSG_LEGATO,
    text::MSG_BEND,
    text::MSG_VIBRATO,
    text::MSG_DEAD_NOTE,
    text::MSG_HARMONIC,
    text::MSG_SQUEAL,
    text::MSG_TAP,
    text::MSG_BAR_VIBRATO,
    text::MSG_BAR_DIP,
];
/// The places in that list of the techniques the Guitar plays: Palm mute the first, Bend the third.
pub const PALM_MUTE: usize = 0;
pub const BEND: usize = 2;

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
    /// How far a bent note is raised a time after it starts, in semitones, rising as a raised cosine.
    pub(crate) fn raised_at(&self, seconds: f64) -> f64 {
        let along = (seconds / self.seconds).clamp(0.0, 1.0);
        self.semitones * (RAISED_MIDDLE - RAISED_SWING * (std::f64::consts::PI * along).cos())
    }
}

/// Whether a note's techniques keep it off an open string, as a bend, which only a fretted string can make.
pub(crate) fn needs_a_fret(techniques: Techniques) -> bool {
    techniques.has(BEND)
}

/// A plectrum's width and a fingertip's, in meters.
const PICK_WIDTH: f64 = 0.002;
const FINGER_WIDTH: f64 = 0.010;
/// The width a resting pick and a resting fingertip touch.
const PICK_REST_WIDTH: f64 = 0.003;
/// How long a pick and a fingertip rest on the string before they let go, in seconds.
const PICK_REST_SECONDS: f64 = 0.008;
const FINGER_REST_SECONDS: f64 = 0.020;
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

/// How the hands play: what plays the string, where and how hard, as the Guitar's settings set them, in meters and
/// shares.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GuitarHands {
    pub(crate) played_with: PlayedWith,
    pub(crate) pick_position: f64,
    pub(crate) hardness: f64,
    pub(crate) palm_mute_depth: f64,
    pub(crate) rate: f64,
}

impl GuitarHands {
    /// Start a note on a string at its place's fret and its velocity, with its techniques: palm-muted, the picking
    /// hand's edge resting on the string by the bridge for the whole note, where it has Palm mute.
    pub(crate) fn strike(&self, string: &mut ModalString, note: &PlacedNote) {
        let (fret, velocity) = (note.place.position(), note.velocity);
        match self.played_with {
            PlayedWith::Tapping => self.tap(string, fret, velocity),
            PlayedWith::Plectrum | PlayedWith::Fingers => self.pick(string, fret, velocity),
        }
        if note.techniques.has(PALM_MUTE) {
            string.touch(HandContact::PalmMute(self.palm_mute_depth), None);
        }
    }

    /// Let a note go: the fretting finger lifts and its string falls silent.
    pub(crate) fn release(&self, string: &mut ModalString) {
        string.touch(HandContact::Lifted, None);
    }

    /// Pick a string: the pick rests on it for a moment where it sounds, the string is stopped at the fret, and the
    /// pick pulls it and lets go.
    fn pick(&self, string: &mut ModalString, fret: i64, velocity: f64) {
        string.untouch(|_| true);
        if string.is_sounding() {
            let (width, seconds) = match self.played_with {
                PlayedWith::Fingers => (FINGER_WIDTH, FINGER_REST_SECONDS),
                PlayedWith::Plectrum | PlayedWith::Tapping => (PICK_REST_WIDTH, PICK_REST_SECONDS),
            };
            let rest = HandContact::Rest { place: self.pick_position, width };
            string.touch(rest, Some((seconds * self.rate) as u32));
        }
        if string.fret() != fret {
            string.change_length(fret);
        }
        string.pluck(&self.pluck_at(velocity));
    }

    /// The pluck the pick or the fingertip makes at Pick position at a velocity: its pull, low-pass and width.
    fn pluck_at(&self, velocity: f64) -> StringPluck {
        let place = self.pick_position;
        match self.played_with {
            PlayedWith::Fingers => StringPluck {
                place,
                height: FINGER_HEIGHT + FINGER_VELOCITY_HEIGHT * velocity,
                cutoff: (FINGER_CUTOFF + FINGER_HARDNESS_CUTOFF * self.hardness)
                    * (1.0 - FINGER_VELOCITY_SHARE + FINGER_VELOCITY_SHARE * velocity),
                width: FINGER_WIDTH,
            },
            PlayedWith::Plectrum | PlayedWith::Tapping => StringPluck {
                place,
                height: PICK_HEIGHT + PICK_VELOCITY_HEIGHT * velocity,
                cutoff: (PICK_CUTOFF + PICK_HARDNESS_CUTOFF * self.hardness)
                    * (1.0 - PICK_VELOCITY_SHARE + PICK_VELOCITY_SHARE * velocity),
                width: PICK_WIDTH,
            },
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
