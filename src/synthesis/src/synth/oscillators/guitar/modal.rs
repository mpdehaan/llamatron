// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One string by modal synthesis: a damped rotating phasor for each partial below 10 kHz, the string's length at its
//! fret, the hands touching it, its pitch, and the three operations every way of playing is made of: a force at a
//! place (a pluck), a damping at a place (a contact), and a change of length.
//!
//! The stiff, damped string's equation and its modes: J. Bensa, S. Bilbao, R. Kronland-Martinet and J. O. Smith, "The
//! simulation of piano string vibration", J. Acoust. Soc. Am. 114(2), 2003.
//!
//! Each partial `n` of a length `L` is `u_n(t) sin(k_n x)` with `k_n = n pi / L`; its phasor turns by
//! `e^{(-sigma_n + i omega_n) / rate}` each sample, `sigma_n` its decay (`strings.rs`, plus each contact's) and
//! `omega_n` its frequency. A pluck adds the triangle of the string pulled at a place to the partials' displacements,
//! through the contact's low-pass and its width. A change of length projects the vibrating part's shape and velocity on
//! the new length's sines, the straight line through the fret's displacement taken away first so that nothing jumps at
//! the fret (4151). A contact damps each partial by its overlap with the partial's shape, never faster than a wave
//! reaches the hand and returns, `2 f_1 ln(1 / rho)` (4153). The rise in pitch of a string swung far (its tension
//! raised by its stretch) follows the partials' amplitudes: `f sqrt(1 + E A / (2 T L) * L / 4 * sum k_n^2 |u_n|^2)`.
//! Partials turn in 32 bits, eight at a time; their rotations are worked out again only where the pitch moves (4155).

use std::f64::consts::{LN_2, PI};

use llamatron_math::constants::units::PAIR;

use super::board::{PartialsNow, StopContacts, FINGERTIP_LOSS};
use super::electric::{sinc, PickupPlaces};
use super::strings::{StringPhysics, SCALE};
use crate::dsp::{CENTS_A_SEMITONE, SEMITONES_AN_OCTAVE, SQUARED};
use crate::synth::oscillators::frequency_of;

/// The most partials a string has, and the highest frequency one may have.
pub(crate) const MOST_PARTIALS: usize = 128;
const HIGHEST_PARTIAL: f64 = 10_000.0;
/// The highest share of the sample rate a partial may have.
const HIGHEST_SHARE: f64 = 0.45;
/// How many partials turn together.
const LANES: usize = 8;
/// The most hands and fingers touching a string at once.
const MOST_CONTACTS: usize = 4;
/// Below this, every partial of a string is silent.
const SILENT: f32 = 1e-9;
/// The least change of the pitch that works out the rotations again: 0.05 cents.
const PITCH_STEP: f64 = 0.05 / CENTS_A_SEMITONE;
/// A palm resting at full depth raises the pitch by 0.17 percent, pressing the string down at the bridge.
const PALM_PITCH_RISE: f64 = 0.0017;
/// How a palm mute damps: its width in meters at no depth and the more it widens at full; how long its fundamental
/// lasts at no depth and at full, in seconds to 60 dB; and how much of a wave it returns at no depth and at full.
const PALM_WIDTH: f64 = 0.010;
const PALM_WIDENS: f64 = 0.020;
const PALM_RING_LIGHT: f64 = 0.8;
const PALM_RING_DEEP: f64 = 0.12;
const PALM_RETURN_LIGHT: f64 = 0.7;
const PALM_RETURN_DEEP: f64 = 0.25;
/// Nepers in 60 dB.
const SIXTY_DECIBELS: f64 = 6.908;
/// How strongly a resting pick or fingertip damps, and how much of a wave it returns.
const REST_STRENGTH: f64 = 3.0e4;
const REST_RETURN: f64 = 0.5;

/// How a hand rests on a string before it plucks it: the width it touches, in meters, and how long it rests at the most
/// and at the least, in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct HandRest {
    pub(crate) width: f64,
    pub(crate) seconds: f64,
    pub(crate) least_seconds: f64,
}

/// A pick's rest and a fingertip's.
pub(crate) const PICK_REST: HandRest =
    HandRest { width: 0.003, seconds: 0.008, least_seconds: 0.002 };
pub(crate) const FINGERTIP_REST: HandRest =
    HandRest { width: 0.010, seconds: 0.010, least_seconds: 0.004 };
/// The share of the time since the string was last struck that a hand rests on it, since a hand that strikes it many
/// times a second touches it for less time.
const REST_SHARE: f64 = 0.04;

impl HandRest {
    /// How long the hand rests on a string struck some seconds ago, in seconds.
    pub(crate) fn seconds_after(self, since: f64) -> f64 {
        (REST_SHARE * since).clamp(self.least_seconds, self.seconds)
    }
}

/// How long a hand lying along the string takes to silence it, in seconds to 60 dB, and how much of a wave it returns.
const LIFTED_SECONDS: f64 = 0.05;
const LIFTED_RETURN: f64 = 0.2;
/// How long the first partial of a set's lowest string sounds under a loosened fingertip, in seconds to 60 dB; how much
/// faster than it the partials shorter than the fingertip fall, as a share; the fingertip's width, in meters; and how
/// much of a wave a loosened fingertip, or a hand laid across the string, returns.
const LOOSENED_SECONDS: f64 = 0.2;
const HIGH_TIMES: f64 = 2.0;
const FINGER_WIDTH: f64 = 0.012;
const FINGER_RETURN: f64 = 0.3;
/// Where a hand is laid across an open string to stop it, as a share of its length from the bridge, where its low
/// partials all move, and the hand's width, in meters.
const MUTE_SHARE: f64 = 0.25;
const MUTE_WIDTH: f64 = 0.08;
/// A string swinging in its partials is stretched by `L / 4` of `sum k_n^2 |u_n|^2`: the mean of a squared cosine over
/// its length, a half, times the half of the stretch's first order.
const STRETCH_DIVISOR: f64 = 4.0;

/// A pluck: the place the string is pulled at and the height it is pulled to, both in meters, and the contact's
/// low-pass cutoff in hertz and its width in meters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct StringPluck {
    pub(crate) place: f64,
    pub(crate) height: f64,
    pub(crate) cutoff: f64,
    pub(crate) width: f64,
}

impl StringPluck {
    /// Where on a length of a string it is, its own width from either end or more.
    pub(crate) fn place_on(&self, length: f64) -> f64 {
        self.place.clamp(self.width, length - self.width)
    }
}

/// What touches a string, damping it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum HandContact {
    /// The picking hand's edge over the bridge, at a depth from 0 to 1.
    PalmMute(f64),
    /// The pick or a fingertip resting at a place, of a width, both in meters, before it lets go.
    Rest { place: f64, width: f64 },
    /// The fretting finger loosened by a share from 0 to 1, so that soft skin ends the string in place of the fret.
    Loosened { eased: f64 },
    /// A hand laid across an open string, by a share from 0 to 1.
    Muted { eased: f64 },
    /// A hand lying along the string: every partial damped.
    Lifted,
}

impl HandContact {
    /// How the hand stops a string stopped at a fret, by a share from 0 to 1: the finger that frets it loosened, or, on
    /// an open string, a hand laid across it.
    pub(crate) fn stopping(fret: i64, eased: f64) -> HandContact {
        if fret > 0 {
            HandContact::Loosened { eased }
        } else {
            HandContact::Muted { eased }
        }
    }

    /// How fast it damps a partial of wavenumber `k` on a length `l` of a string, before the most a wave allows, and
    /// how much of a wave it returns.
    fn damping(self, k: f64, l: f64, string: &StringPhysics) -> (f64, f64) {
        let loosened = string.touch_share * SIXTY_DECIBELS / LOOSENED_SECONDS;
        match self {
            HandContact::PalmMute(depth) => {
                let width = PALM_WIDTH + PALM_WIDENS * depth;
                let shape = |k: f64| (width / l) * (1.0 - sinc(2.0 * k * width));
                let lasts = PALM_RING_LIGHT + (PALM_RING_DEEP - PALM_RING_LIGHT) * depth;
                let strength = SIXTY_DECIBELS / lasts / shape(PI / l);
                let returned = PALM_RETURN_LIGHT + (PALM_RETURN_DEEP - PALM_RETURN_LIGHT) * depth;
                (strength * shape(k), returned)
            }
            HandContact::Rest { place, width } => {
                (REST_STRENGTH * 2.0 * width / l * (k * place).sin().powi(SQUARED), REST_RETURN)
            }
            HandContact::Loosened { eased } => {
                let shorter = 1.0 - sinc(2.0 * k * FINGER_WIDTH);
                (eased * loosened * (1.0 + HIGH_TIMES * shorter), FINGER_RETURN)
            }
            HandContact::Muted { eased } => {
                let shape = 1.0 - sinc(k * MUTE_WIDTH) * (2.0 * k * MUTE_SHARE * l).cos();
                (eased * loosened * shape, FINGER_RETURN)
            }
            HandContact::Lifted => (SIXTY_DECIBELS / LIFTED_SECONDS, LIFTED_RETURN),
        }
    }

    /// Whether another contact is one of the same kind.
    fn is_like(self, other: &HandContact) -> bool {
        std::mem::discriminant(&self) == std::mem::discriminant(other)
    }
}

/// A contact, and how many samples it has left, or none for one that stays until taken away.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Touching {
    contact: HandContact,
    samples_left: Option<u32>,
}

/// The wavenumber `k_n = n pi / L` of partial `n`, counted from 0, on a length.
fn wavenumber(length: f64, n: usize) -> f64 {
    (n + 1) as f64 * PI / length
}

/// The sign `(-1)^(n + 1)` of partial `n`, counted from 0.
fn alternating(n: usize) -> f64 {
    if n.is_multiple_of(PAIR) {
        -1.0
    } else {
        1.0
    }
}

/// The partials of the straight line from the bridge, at 0, to 1 at the fret's end: `2 (-1)^(n+1) / (n pi)`, n from 1.
fn line_partial(n: usize) -> f64 {
    -2.0 * alternating(n) / ((n + 1) as f64 * PI)
}

/// The shape of a string at one moment: each partial's displacement in meters and velocity in meters a second.
struct StringShape {
    displacement: [f64; MOST_PARTIALS],
    velocity: [f64; MOST_PARTIALS],
}

impl StringShape {
    /// The shape of a string at rest.
    fn new() -> StringShape {
        StringShape { displacement: [0.0; MOST_PARTIALS], velocity: [0.0; MOST_PARTIALS] }
    }
}

/// A stroke that comes to a string part by part, already so far into its sound as it comes: each partial's phasor, how
/// many equal parts it comes in, and how many of them are still to come.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ComingStroke {
    re: [f32; MOST_PARTIALS],
    im: [f32; MOST_PARTIALS],
    parts: u32,
    parts_left: u32,
}

impl ComingStroke {
    /// Whether the last of its parts has come.
    pub(crate) fn has_come(&self) -> bool {
        self.parts_left == 0
    }
}

/// One partial as the pickups hear it: its frequency in hertz, how fast it falls, in nepers a second, and the greatest
/// velocity it has, in meters a second, at their weight.
#[derive(Clone, Copy, Debug)]
pub(crate) struct HeardPartial {
    pub(crate) frequency: f64,
    pub(crate) decay: f64,
    pub(crate) velocity: f64,
}

/// One string as it vibrates.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ModalString {
    physics: StringPhysics,
    pickups: PickupPlaces,
    rate: f64,
    fret: i64,
    length: f64,
    count: usize,
    re: [f32; MOST_PARTIALS],
    im: [f32; MOST_PARTIALS],
    rotate_re: [f32; MOST_PARTIALS],
    rotate_im: [f32; MOST_PARTIALS],
    out_re: [f32; MOST_PARTIALS],
    out_im: [f32; MOST_PARTIALS],
    frequency: [f64; MOST_PARTIALS],
    decay: [f64; MOST_PARTIALS],
    contacts: [Option<Touching>; MOST_CONTACTS],
    /// What touches it in front of its stop: a fretless's fingertip and board, or the frets under a slap.
    board: StopContacts,
    /// Whether the finger that stops it is still on it.
    has_finger: bool,
    /// What the note on it is multiplied by where the pickups hear it.
    note_level: f64,
    /// Semitones the pitch is moved from the fret's: a bend, a vibrato, the Mod Matrix.
    moved: f64,
    /// The pitch rise of the string's swing, as a share.
    sag: f64,
    /// The pitch the rotations were last worked out for, in semitones.
    pitch: f64,
}

impl Default for ModalString {
    fn default() -> ModalString {
        ModalString {
            physics: StringPhysics::default(),
            pickups: PickupPlaces::default(),
            rate: 1.0,
            fret: 0,
            length: SCALE,
            count: 0,
            re: [0.0; MOST_PARTIALS],
            im: [0.0; MOST_PARTIALS],
            rotate_re: [0.0; MOST_PARTIALS],
            rotate_im: [0.0; MOST_PARTIALS],
            out_re: [0.0; MOST_PARTIALS],
            out_im: [0.0; MOST_PARTIALS],
            frequency: [0.0; MOST_PARTIALS],
            decay: [0.0; MOST_PARTIALS],
            contacts: [None; MOST_CONTACTS],
            board: StopContacts::default(),
            has_finger: false,
            note_level: 1.0,
            moved: 0.0,
            sag: 1.0,
            pitch: 0.0,
        }
    }
}

impl ModalString {
    /// A string at rest, open, of its physics, heard by its pickups, at a sample rate.
    pub(crate) fn new(physics: StringPhysics, pickups: PickupPlaces, rate: f64) -> ModalString {
        let mut string = ModalString { physics, pickups, rate, ..ModalString::default() };
        string.stop_at(0);
        string.refresh();
        string
    }

    /// The same string vibrating as it is, with other physics and pickups.
    pub(crate) fn restring(&mut self, physics: StringPhysics, pickups: PickupPlaces) {
        self.physics = physics;
        self.pickups = pickups;
        self.refresh();
    }

    /// Give the string what its next note is multiplied by where the pickups hear it.
    pub(crate) fn set_note_level(&mut self, level: f64) {
        if level != self.note_level {
            self.note_level = level;
            self.refresh();
        }
    }

    /// The sample rate it was made at.
    pub(crate) fn rate(&self) -> f64 {
        self.rate
    }

    /// The fret it is stopped at.
    pub(crate) fn fret(&self) -> i64 {
        self.fret
    }

    /// Whether the finger that stops it is still on it, so that a note at a lower fret is that finger leaving it.
    pub(crate) fn has_finger(&self) -> bool {
        self.has_finger
    }

    /// A finger stops it, as a note starts on it.
    pub(crate) fn put_finger(&mut self) {
        self.has_finger = true;
    }

    /// The finger that stopped it has left it.
    pub(crate) fn take_finger_away(&mut self) {
        self.has_finger = false;
    }

    /// The length that vibrates, from the bridge to its stop, in meters.
    pub(crate) fn length(&self) -> f64 {
        self.length
    }

    /// The length from the bridge to a fret, in meters.
    pub(crate) fn length_at(&self, fret: i64) -> f64 {
        self.physics.length_at(fret)
    }

    /// Whether it can swing onto a board or frets under it.
    pub(crate) fn is_over_board(&self) -> bool {
        self.board.has_board()
    }

    /// Whether any partial still moves fast enough to be heard: its velocity's size, which the pickups hear, above
    /// silence, so that a high partial, fast for its small swing, still counts.
    pub(crate) fn is_sounding(&self) -> bool {
        (0..self.count).any(|n| {
            let omega = 2.0 * PI * self.frequency[n];
            let (re, im) = (f64::from(self.re[n]).abs(), f64::from(self.im[n]).abs());
            re * (self.decay[n] + omega) + im * omega > f64::from(SILENT)
        })
    }

    /// Each partial as the pickups hear it now, falling as fast as its own loss, its contacts and a fingertip's damper
    /// make it.
    pub(crate) fn heard_partials(&self) -> impl Iterator<Item = HeardPartial> + '_ {
        (0..self.count).map(|n| {
            let size = |re: f32, im: f32| f64::from(re).hypot(f64::from(im));
            let k = wavenumber(self.length, n);
            HeardPartial {
                frequency: self.frequency[n],
                decay: self.decay[n] + self.board.fingertip_loss(k, self.physics.mass),
                velocity: size(self.re[n], self.im[n]) * size(self.out_re[n], self.out_im[n]),
            }
        })
    }

    /// Whether it does not move at all.
    fn is_still(&self) -> bool {
        self.re.iter().chain(&self.im).all(|part| *part == 0.0)
    }

    /// The energy of its motion, which the pickups hear: the sum over its partials of the square of each one's greatest
    /// speed, the same wherever in its cycle a partial is.
    #[cfg(test)]
    pub(crate) fn energy(&self) -> f64 {
        (0..self.count)
            .map(|n| {
                let omega = 2.0 * PI * self.frequency[n];
                let (re, im) = (f64::from(self.re[n]), f64::from(self.im[n]));
                (re * re + im * im) * omega * omega
            })
            .sum()
    }

    /// The energy of the difference between its motion and another string's.
    #[cfg(test)]
    pub(crate) fn energy_apart(&self, other: &ModalString) -> f64 {
        let mut difference = *self;
        for n in 0..self.count {
            difference.re[n] -= other.re[n];
            difference.im[n] -= other.im[n];
        }
        difference.energy()
    }

    /// The pitch its fret and its moves sound, in semitones.
    pub(crate) fn sounded_pitch(&self) -> f64 {
        self.physics.open_pitch + self.fret as f64 + self.moved
    }

    /// The fret and length it is stopped at, and so how many partials it has.
    fn stop_at(&mut self, fret: i64) {
        self.fret = fret;
        self.length = self.physics.length_at(fret);
        let first = frequency_of(self.sounded_pitch());
        let highest = HIGHEST_PARTIAL.min(HIGHEST_SHARE * self.rate);
        let b = self.physics.inharmonicity(self.length);
        let partial = |n: usize| {
            (n + 1) as f64 * first * ((1.0 + b * ((n + 1) as f64).powi(SQUARED)) / (1.0 + b)).sqrt()
        };
        self.count = (0..MOST_PARTIALS).take_while(|n| partial(*n) < highest).count().max(1);
    }

    /// How much faster than its own loss the contacts damp a partial, each no faster than a wave reaches the hand
    /// and returns.
    fn contact_decay(&self, n: usize) -> f64 {
        let (k, l) = (wavenumber(self.length, n), self.length);
        let first = frequency_of(self.sounded_pitch());
        self.contacts.iter().flatten().fold(0.0, |total, touching| {
            let (rate, returned) = touching.contact.damping(k, l, &self.physics);
            let most = 2.0 * first * (1.0 / returned).ln();
            total + rate * most / (rate + most)
        })
    }

    /// How much a resting palm raises the pitch, as a share.
    fn palm_rise(&self) -> f64 {
        self.contacts.iter().flatten().fold(1.0, |most: f64, touching| match touching.contact {
            HandContact::PalmMute(depth) => most.max(1.0 + PALM_PITCH_RISE * depth),
            _ => most,
        })
    }

    /// Work out every partial's frequency, decay, weight at the pickups and rotation, for its length, its contacts and
    /// its pitch.
    pub(crate) fn refresh(&mut self) {
        // The phasors' meaning depends on each partial's decay and frequency, so the string's shape and speed are read
        // before the change and set again after it: else what the pickups hear jumps in one sample, a click.
        let shape = self.shape();
        let pitch = self.sounded_pitch();
        self.pitch = pitch;
        let first = frequency_of(pitch) * self.sag * self.palm_rise();
        let b = self.physics.inharmonicity(self.length);
        let is_stopped = self.fret > 0;
        let is_fingered = is_stopped && self.board.has_fingertip();
        let is_fretted = is_stopped && !is_fingered;
        let fingertip = if is_fingered { FINGERTIP_LOSS } else { 0.0 };
        let level = self.physics.level * self.note_level;
        for n in 0..MOST_PARTIALS {
            if n >= self.count {
                self.rotate_re[n] = 0.0;
                self.rotate_im[n] = 0.0;
                self.out_re[n] = 0.0;
                self.out_im[n] = 0.0;
                continue;
            }
            let number = (n + 1) as f64;
            let frequency = number * first * ((1.0 + b * number * number) / (1.0 + b)).sqrt();
            let decay = self.physics.natural_decay(frequency, first, is_fretted)
                + self.contact_decay(n)
                + fingertip;
            let heard = self.pickups.weight(wavenumber(self.length, n)) * level;
            let omega = 2.0 * PI * frequency;
            let turn = (-decay / self.rate).exp();
            self.frequency[n] = frequency;
            self.decay[n] = decay;
            self.rotate_re[n] = (turn * (omega / self.rate).cos()) as f32;
            self.rotate_im[n] = (turn * (omega / self.rate).sin()) as f32;
            self.out_re[n] = (-heard * decay) as f32;
            self.out_im[n] = (-heard * omega) as f32;
        }
        self.set_shape(&shape);
        if self.board.is_touching() {
            let count = self.count;
            self.board.refresh(&PartialsNow {
                length: self.length,
                mass: self.physics.mass,
                rate: self.rate,
                frequency: &self.frequency[..count],
                decay: &self.decay[..count],
                heard: (&self.out_re[..count], &self.out_im[..count]),
            });
        }
    }

    /// Touch the string in front of its stop with a board, or with nothing.
    pub(crate) fn set_board(&mut self, board: StopContacts) {
        let was_touching = self.board.is_touching();
        self.board = board;
        if was_touching || board.is_touching() {
            self.refresh();
        }
    }

    /// Drive the string at a place, in meters from the bridge, by a force given each sample.
    pub(crate) fn drive_at(&mut self, place: f64) {
        self.board.drive_at((self.length - place).max(0.0));
        self.refresh();
    }

    /// The force that drives the string for the next sample, in newtons.
    pub(crate) fn drive(&mut self, force: f64) {
        self.board.drive(force);
    }

    /// Drive the string no more.
    pub(crate) fn end_drive(&mut self) {
        self.board.end_drive();
        self.refresh();
    }

    /// The physics of the string.
    pub(crate) fn physics(&self) -> &StringPhysics {
        &self.physics
    }

    /// The fingertip on a fretless string lifts its press, as its note is let go.
    pub(crate) fn lift_fingertip(&mut self) {
        self.board.lift();
    }

    /// The fingertip on a fretless string presses again, as a note slides on from the note before.
    pub(crate) fn lower_fingertip(&mut self) {
        self.board.lower();
    }

    /// Its shape now.
    fn shape(&self) -> StringShape {
        let mut shape = StringShape::new();
        for n in 0..self.count {
            let omega = 2.0 * PI * self.frequency[n];
            let (re, im) = (f64::from(self.re[n]), f64::from(self.im[n]));
            shape.displacement[n] = re;
            shape.velocity[n] = -self.decay[n] * re - omega * im;
        }
        shape
    }

    /// Set the partials to a shape, once their frequencies and decays are known.
    fn set_shape(&mut self, shape: &StringShape) {
        for n in 0..MOST_PARTIALS {
            if n >= self.count {
                self.re[n] = 0.0;
                self.im[n] = 0.0;
                continue;
            }
            let omega = 2.0 * PI * self.frequency[n];
            let displacement = shape.displacement[n];
            self.re[n] = displacement as f32;
            self.im[n] = (-(shape.velocity[n] + self.decay[n] * displacement) / omega) as f32;
        }
    }

    /// Take from the string what a stroke has added to the same string as it rings without it, so that it rings as that
    /// one does, and give the stroke, to come back in so many parts (`add_part`), as it is some seconds after it was
    /// made.
    pub(crate) fn take_stroke(
        &mut self,
        ringing: &ModalString,
        seconds: f64,
        parts: u32,
    ) -> ComingStroke {
        let (mut stroke, rung) = (self.shape(), ringing.shape());
        for n in 0..self.count {
            stroke.displacement[n] -= rung.displacement[n];
            stroke.velocity[n] -= rung.velocity[n];
        }
        self.set_shape(&stroke);
        self.advance(seconds);
        let coming = ComingStroke { re: self.re, im: self.im, parts, parts_left: parts };
        self.set_shape(&rung);
        coming
    }

    /// Move every partial on by some seconds at once: turned by its frequency and fallen by its decay.
    fn advance(&mut self, seconds: f64) {
        for n in 0..self.count {
            let left = (-self.decay[n] * seconds).exp();
            let (sine, cosine) = (2.0 * PI * self.frequency[n] * seconds).sin_cos();
            let (re, im) = (f64::from(self.re[n]), f64::from(self.im[n]));
            self.re[n] = (left * (re * cosine - im * sine)) as f32;
            self.im[n] = (left * (re * sine + im * cosine)) as f32;
        }
    }

    /// Turn a coming stroke by a sample with the string, and add one of its parts to it, where one is still to come.
    pub(crate) fn add_part(&mut self, stroke: &mut ComingStroke) {
        if stroke.has_come() {
            return;
        }
        stroke.parts_left -= 1;
        let share = 1.0 / stroke.parts as f32;
        for n in 0..self.count {
            let (re, im) = (stroke.re[n], stroke.im[n]);
            stroke.re[n] = re * self.rotate_re[n] - im * self.rotate_im[n];
            stroke.im[n] = re * self.rotate_im[n] + im * self.rotate_re[n];
            self.re[n] += share * stroke.re[n];
            self.im[n] += share * stroke.im[n];
        }
    }

    /// Touch the string with a contact, for a number of samples or until taken away; where every place is taken, the
    /// oldest gives way.
    pub(crate) fn touch(&mut self, contact: HandContact, samples: Option<u32>) {
        let touching = Touching { contact, samples_left: samples };
        match self.contacts.iter_mut().find(|place| place.is_none()) {
            Some(place) => *place = Some(touching),
            None => {
                self.contacts.rotate_left(1);
                self.contacts[MOST_CONTACTS - 1] = Some(touching);
            }
        }
        self.refresh();
    }

    /// Touch the string with a contact until taken away, in place of the one of its kind where it has one, as a finger
    /// that presses on moves.
    pub(crate) fn ease(&mut self, contact: HandContact) {
        let is_its_kind = |touching: &&mut Touching| contact.is_like(&touching.contact);
        match self.contacts.iter_mut().flatten().find(is_its_kind) {
            Some(touching) => {
                touching.contact = contact;
                self.refresh();
            }
            None => self.touch(contact, None),
        }
    }

    /// Take away every contact a test picks.
    pub(crate) fn untouch(&mut self, picks: impl Fn(&HandContact) -> bool) {
        for place in &mut self.contacts {
            if place.is_some_and(|touching| picks(&touching.contact)) {
                *place = None;
            }
        }
        self.refresh();
    }

    /// Move the pitch from its fret's by semitones, working the rotations out again where it moved enough.
    pub(crate) fn move_pitch(&mut self, semitones: f64) {
        self.moved = semitones;
        if (self.sounded_pitch() - self.pitch).abs() > PITCH_STEP {
            self.refresh();
        }
    }

    /// Go on through a span of samples: contacts that end are taken away, the pitch follows the string's swing, and
    /// a string fallen silent is set to rest.
    pub(crate) fn follow(&mut self, samples: u32) {
        let mut is_changed = false;
        for place in &mut self.contacts {
            let Some(touching) = place.as_mut() else { continue };
            let Some(left) = touching.samples_left.as_mut() else { continue };
            *left = left.saturating_sub(samples);
            if *left == 0 {
                *place = None;
                is_changed = true;
            }
        }
        let sag = self.sag_now();
        if (sag / self.sag).ln().abs() > PITCH_STEP / SEMITONES_AN_OCTAVE * LN_2 {
            self.sag = sag;
            is_changed = true;
        }
        if is_changed {
            self.refresh();
        }
        if !self.is_sounding() {
            self.re = [0.0; MOST_PARTIALS];
            self.im = [0.0; MOST_PARTIALS];
            self.board.rest();
        }
    }

    /// The pitch rise of the string's swing now, as a share.
    fn sag_now(&self) -> f64 {
        let stretch: f64 = (0..self.count)
            .map(|n| {
                let k = wavenumber(self.length, n);
                let (re, im) = (f64::from(self.re[n]), f64::from(self.im[n]));
                k * k * (re * re + im * im)
            })
            .sum();
        let p = &self.physics;
        (1.0 + p.stretch_stiffness() / (2.0 * p.tension * self.length)
            * (self.length / STRETCH_DIVISOR)
            * stretch)
            .sqrt()
    }

    /// Partial `n` of the triangle of a string pulled to a height of 1 at a place, the string straight on both sides.
    fn triangle_partial(&self, n: usize, place: f64) -> f64 {
        let (l, number) = (self.length, (n + 1) as f64);
        2.0 * l * l * (wavenumber(l, n) * place).sin()
            / (number * number * PI * PI * place * (l - place))
    }

    /// How much of partial `n` passes through the low-pass, of order two, and the width of what touches the string.
    fn contact_share(&self, n: usize, pluck: &StringPluck) -> f64 {
        1.0 / (1.0 + (self.frequency[n] / pluck.cutoff).powi(SQUARED))
            * sinc(wavenumber(self.length, n) * pluck.width / 2.0)
    }

    /// How much of partial `n` a contact feels at its place, and so gives it.
    fn felt_share(&self, n: usize, pluck: &StringPluck) -> f64 {
        let place = pluck.place_on(self.length);
        (wavenumber(self.length, n) * place).sin() * self.contact_share(n, pluck)
    }

    /// The speed of a shape that a contact feels at its place.
    fn felt_speed(&self, shape: &StringShape, pluck: &StringPluck) -> f64 {
        (0..self.count).map(|n| self.felt_share(n, pluck) * shape.velocity[n]).sum()
    }

    /// Take away the speed of the piece of string that a contact touches, as much as the contact feels of it, and leave
    /// the rest of the string as it moves.
    fn stop_under(&self, shape: &mut StringShape, pluck: &StringPluck) {
        let speed = self.felt_speed(shape, pluck);
        let whole: f64 = (0..self.count).map(|n| self.felt_share(n, pluck).powi(SQUARED)).sum();
        for n in 0..self.count {
            shape.velocity[n] -= self.felt_share(n, pluck) * speed / whole;
        }
    }

    /// A pluck: the string pulled into a triangle at a place, to a height, and let go, through the contact's low-pass, of
    /// order two, and its width.
    pub(crate) fn pluck(&mut self, pluck: &StringPluck) {
        let mut shape = self.shape();
        let place = pluck.place_on(self.length);
        for n in 0..self.count {
            shape.displacement[n] +=
                pluck.height * self.triangle_partial(n, place) * self.contact_share(n, pluck);
        }
        self.set_shape(&shape);
    }

    /// A strike: a force over an instant at a place, of a width, taking the speed of the piece of string that it touches
    /// and setting it moving at a speed in meters a second, through the contact's low-pass, of order two, as a thumb slaps
    /// it.
    pub(crate) fn strike(&mut self, pluck: &StringPluck) {
        let mut shape = self.shape();
        self.stop_under(&mut shape, pluck);
        let given = pluck.height * 2.0 * pluck.width / self.length;
        for n in 0..self.count {
            shape.velocity[n] += given * self.felt_share(n, pluck);
        }
        self.set_shape(&shape);
    }

    /// The end at the fret knocked on the fret at once, by a height: the straight line from the bridge to that height,
    /// taken away through the finger's low-pass, of order four.
    pub(crate) fn drive_end(&mut self, height: f64, cutoff: f64) {
        let mut shape = self.shape();
        for n in 0..self.count {
            let contact = 1.0 / (1.0 + (self.frequency[n] / cutoff).powi(SQUARED)).powi(SQUARED);
            shape.displacement[n] += height * line_partial(n) * contact;
        }
        self.set_shape(&shape);
    }

    /// The end at the fret brought down onto the fret by a finger that travels so far, in meters, over so many seconds:
    /// the straight line from the bridge to where the end was, whole for a partial that turns slowly against that time,
    /// and for a faster one only the speed that the string had as it stopped on the fret, `1 / sqrt(1 + (2 pi f t)^2)` of
    /// it, through the fingertip's low-pass, of order two.
    pub(crate) fn land_end(&mut self, travel: f64, seconds: f64, cutoff: f64) {
        let mut shape = self.shape();
        for n in 0..self.count {
            let frequency = self.frequency[n];
            let contact = 1.0 / (1.0 + (frequency / cutoff).powi(SQUARED));
            let moved = 1.0 / (1.0 + (2.0 * PI * frequency * seconds).powi(SQUARED)).sqrt();
            shape.displacement[n] += travel * line_partial(n) * moved * contact;
        }
        self.set_shape(&shape);
    }

    /// Stop the string at a new fret at once, the part that still vibrates projecting its shape and velocity on the
    /// new length's sines, and give where its motion had the new end, in meters from rest: none where it gets longer.
    /// Shorter: `c_m = (2/L2) sum q_n (-1)^m b_m sin(a_n L2) / (a_n^2 - b_m^2)`, the straight line through the end's
    /// displacement taken away first. Longer: the old shape on `[0, L1]` and rest past it, `c_m = (2/L2) sum q_n (-1)^n
    /// a_n sin(b_m L1) / (b_m^2 - a_n^2)`.
    pub(crate) fn change_length(&mut self, fret: i64) -> f64 {
        let old = self.shape();
        let (l1, old_count) = (self.length, self.count);
        self.stop_at(fret);
        self.refresh();
        if self.is_still() {
            return 0.0;
        }
        let l2 = self.length;
        let is_shorter = l2 < l1;
        let (mut end_displacement, mut end_velocity) = (0.0, 0.0);
        if is_shorter {
            for n in 0..old_count {
                let sine = (wavenumber(l1, n) * l2).sin();
                end_displacement += old.displacement[n] * sine;
                end_velocity += old.velocity[n] * sine;
            }
        }
        let mut new = StringShape::new();
        for m in 0..self.count {
            let b = wavenumber(l2, m);
            let (mut displacement, mut velocity) = (0.0, 0.0);
            for n in 0..old_count {
                let a = wavenumber(l1, n);
                let overlap = if (a - b).abs() < f64::EPSILON * b {
                    l1.min(l2) / 2.0
                } else if is_shorter {
                    alternating(m) * b * (a * l2).sin() / (a * a - b * b)
                } else {
                    alternating(n) * a * (b * l1).sin() / (b * b - a * a)
                };
                displacement += old.displacement[n] * overlap;
                velocity += old.velocity[n] * overlap;
            }
            new.displacement[m] = 2.0 / l2 * displacement - end_displacement * line_partial(m);
            new.velocity[m] = 2.0 / l2 * velocity - end_velocity * line_partial(m);
        }
        self.set_shape(&new);
        end_displacement
    }

    /// The string's next sample: every partial turned by one sample, then pushed by what touches it in front of its
    /// stop, the pickups' sum of their velocities.
    #[inline]
    pub(crate) fn next(&mut self) -> f64 {
        if !self.board.is_touching() {
            return self.turn();
        }
        let before = self.re;
        let free = self.turn();
        let count = self.count;
        free + self.board.push(&before[..count], &mut self.re[..count], &mut self.im[..count])
    }

    /// Every partial turned freely by one sample, the pickups' sum of their velocities.
    #[inline]
    fn turn(&mut self) -> f64 {
        let used = self.count.div_ceil(LANES) * LANES;
        let mut sum = [0.0f32; LANES];
        let (re, _) = self.re[..used].as_chunks_mut::<LANES>();
        let (im, _) = self.im[..used].as_chunks_mut::<LANES>();
        let (turns_re, _) = self.rotate_re[..used].as_chunks::<LANES>();
        let (turns_im, _) = self.rotate_im[..used].as_chunks::<LANES>();
        let (outs_re, _) = self.out_re[..used].as_chunks::<LANES>();
        let (outs_im, _) = self.out_im[..used].as_chunks::<LANES>();
        let partials = re.iter_mut().zip(im.iter_mut());
        let turns = turns_re.iter().zip(turns_im);
        let outs = outs_re.iter().zip(outs_im);
        for (((re, im), (turn_re, turn_im)), (out_re, out_im)) in partials.zip(turns).zip(outs) {
            for lane in 0..LANES {
                let (x, y) = (re[lane], im[lane]);
                let turned_re = x * turn_re[lane] - y * turn_im[lane];
                let turned_im = x * turn_im[lane] + y * turn_re[lane];
                re[lane] = turned_re;
                im[lane] = turned_im;
                sum[lane] += turned_re * out_re[lane] + turned_im * out_im[lane];
            }
        }
        f64::from(sum.iter().sum::<f32>())
    }
}

#[cfg(test)]
mod tests {
    use super::super::electric::{PickupSelection, PickupType};
    use super::super::fingering::{OpenTuning, MOST_STRINGS};
    use super::super::strings::{strung, GuitarBody, StringSet};
    use super::*;
    use crate::dsp::testing::sharpest_corner;

    const RATE: f64 = 48_000.0;
    const G_STRING: usize = 3;
    /// How long the string rings before it is touched, and how long before that its steps are read, in samples.
    const RUNG: usize = 2_400;
    const READ_BEFORE: usize = 240;
    /// A soft fingertip's pluck 90 mm from the bridge, pulling the string 1 mm, its low-pass at 300 Hz so that the
    /// fundamental is most of the sound and the sample-to-sample steps before a touch are as small as a sine's.
    const PICKED: StringPluck =
        StringPluck { place: 0.09, height: 0.001, cutoff: 300.0, width: 0.010 };

    /// The open G string, picked near the bridge.
    fn plucked() -> ModalString {
        let physics = strung(StringSet::Regular, GuitarBody::Solid, OpenTuning::Standard)[G_STRING];
        let pickups = PickupPlaces::new(
            PickupSelection::Neck,
            PickupType::SingleCoil,
            G_STRING,
            MOST_STRINGS,
        );
        let mut string = ModalString::new(physics, pickups, RATE);
        string.pluck(&PICKED);
        string
    }

    /// The moments a touch is tried at, after RUNG samples, an eighth of the G string's cycle apart, so that one falls
    /// where the string is swung farthest.
    const MOMENTS: usize = 8;
    const MOMENTS_APART: usize = 31;

    /// The change from one sample to the next across a touch made after some samples, as a share of the largest change
    /// over the READ_BEFORE samples before it.
    fn step_across(rung: usize, touch: &impl Fn(&mut ModalString)) -> f64 {
        let mut string = plucked();
        let samples: Vec<f64> = (0..rung).map(|_| string.next()).collect();
        let before = samples[rung - READ_BEFORE..]
            .windows(PAIR)
            .map(|pair| (pair[1] - pair[0]).abs())
            .fold(0.0, f64::max);
        touch(&mut string);
        (string.next() - samples[rung - 1]).abs() / before
    }

    /// The largest step across a touch, over the moments it is tried at, as a share of the steps before it.
    fn largest_step_across(touch: impl Fn(&mut ModalString)) -> f64 {
        (0..MOMENTS)
            .map(|moment| step_across(RUNG + moment * MOMENTS_APART, &touch))
            .fold(0.0, f64::max)
    }

    #[test]
    fn a_string_driven_by_no_force_sounds_as_one_that_nothing_touches() {
        let (mut driven, mut alone) = (plucked(), plucked());
        driven.drive_at(PICKED.place);
        for sample in 0..RUNG {
            driven.drive(0.0);
            let (driven, alone) = (driven.next() as f32, alone.next() as f32);
            assert_eq!(driven, alone, "at sample {sample}");
        }
    }

    #[test]
    fn a_finger_lifted_from_a_ringing_string_makes_no_click() {
        let share = largest_step_across(|string| string.touch(HandContact::Lifted, None));
        assert!(share <= 1.0, "the step across the lift is {share} of the largest before it");
    }

    #[test]
    fn a_hand_put_on_a_ringing_string_and_taken_off_makes_no_click() {
        for (rest, moment) in [PICK_REST, FINGERTIP_REST]
            .into_iter()
            .flat_map(|rest| (0..MOMENTS).map(move |moment| (rest, moment)))
        {
            let mut string = plucked();
            let landed = RUNG + moment * MOMENTS_APART;
            let mut samples: Vec<f64> = (0..landed).map(|_| string.next()).collect();
            let own = sharpest_corner(&samples[landed - READ_BEFORE..]);
            let contact = HandContact::Rest { place: PICKED.place, width: rest.width };
            string.touch(contact, None);
            samples.extend((0..(rest.seconds * RATE) as usize).map(|_| string.next()));
            string.untouch(|_| true);
            samples.extend((0..READ_BEFORE).map(|_| string.next()));
            let sharpest = sharpest_corner(&samples[landed - 1..]);
            assert!(sharpest <= own, "{rest:?} at {landed}: {sharpest} against {own}");
        }
    }

    /// The plucked string after it has rung for RUNG samples and a number of MOMENTS_APART more.
    fn rung(moment: usize) -> ModalString {
        let mut string = plucked();
        for _ in 0..RUNG + moment * MOMENTS_APART {
            string.next();
        }
        string
    }

    /// The open string at rest.
    fn silent() -> ModalString {
        let mut string = plucked();
        string.set_shape(&StringShape {
            displacement: [0.0; MOST_PARTIALS],
            velocity: [0.0; MOST_PARTIALS],
        });
        string
    }

    /// The fret a finger lands on, how high the string is over it, in meters, how fast the finger moves, in meters a
    /// second, and its low-pass, in hertz.
    const LANDS_AT: i64 = 5;
    const LANDS_FROM: f64 = 0.0009;
    const LANDING_SPEED: f64 = 3.5;
    const LANDING_CUTOFF: f64 = 5_000.0;
    /// How much more than the motion it gives a string at rest a finger may add to a string that moves, as a multiple of
    /// the root of its energy, since two motions in step add before they are squared.
    const MOST_GIVEN: f64 = 1.01;

    #[test]
    fn a_finger_that_lands_gives_a_moving_string_no_more_than_it_gives_one_at_rest() {
        let land = |string: &mut ModalString, travel: f64| {
            string.land_end(travel, travel / LANDING_SPEED, LANDING_CUTOFF);
        };
        // The root of the energy the string has after the finger lands, as a share of the most that it may be.
        let share_of_most = |moment: usize| {
            let mut string = rung(moment);
            let before = string.energy();
            let travel = (LANDS_FROM + string.change_length(LANDS_AT)).max(0.0);
            land(&mut string, travel);
            let mut alone = silent();
            alone.change_length(LANDS_AT);
            land(&mut alone, travel);
            string.energy().sqrt() / (before.sqrt() + MOST_GIVEN * alone.energy().sqrt())
        };
        let shares: Vec<f64> = (0..MOMENTS).map(share_of_most).collect();
        assert!(shares.iter().all(|share| *share <= 1.0), "{shares:?}");
    }

    /// A thumb's slap, 10 meters a second toward the frets.
    const SLAPPED: StringPluck =
        StringPluck { place: 0.26, height: -10.0, cutoff: 6_000.0, width: 0.020 };

    /// How near two displacements are the same, in meters, and two speeds, in meters a second: a millionth of a
    /// millimeter, above the rounding of a partial's 32 bits.
    const SAME: f64 = 1e-9;

    #[test]
    fn a_pluck_bends_a_moving_string_by_as_much_as_one_at_rest_and_takes_none_of_its_speed() {
        let mut alone = silent();
        alone.pluck(&PICKED);
        for moment in 0..MOMENTS {
            let mut string = rung(moment);
            let before = string.shape();
            string.pluck(&PICKED);
            for n in 0..string.count {
                let bent = string.shape().displacement[n] - before.displacement[n];
                let bends = alone.shape().displacement[n];
                assert!((bent - bends).abs() <= SAME, "moment {moment}, partial {n}: {bent}");
                let sped = string.shape().velocity[n] - before.velocity[n];
                let turned = SAME * 2.0 * PI * string.frequency[n];
                assert!(sped.abs() <= turned, "moment {moment}, partial {n}: sped {sped}");
            }
        }
    }

    #[test]
    fn a_strike_takes_the_speed_of_the_string_under_it_and_gives_a_moving_string_its_own() {
        let mut alone = silent();
        alone.strike(&SLAPPED);
        let given = alone.felt_speed(&alone.shape(), &SLAPPED);
        let least_apart = 0.001;
        for moment in 0..MOMENTS {
            let mut string = rung(moment);
            let (before, mut stopped) = (string.energy(), string.shape());
            string.stop_under(&mut stopped, &SLAPPED);
            let left = string.felt_speed(&stopped, &SLAPPED);
            assert!(left.abs() <= SAME, "moment {moment}: {left} left");
            string.set_shape(&stopped);
            assert!(string.energy() <= before, "moment {moment}: {} of {before}", string.energy());
            let mut struck = rung(moment);
            struck.strike(&SLAPPED);
            let share = struck.felt_speed(&struck.shape(), &SLAPPED) / given;
            assert!((share - 1.0).abs() <= least_apart, "moment {moment}: {share} of the strike");
        }
    }

    #[test]
    fn a_bend_starting_on_a_ringing_string_makes_no_click() {
        let semitone = 1.0;
        let share = largest_step_across(|string| string.move_pitch(semitone));
        assert!(share <= 1.0, "the step across the bend is {share} of the largest before it");
    }
}
