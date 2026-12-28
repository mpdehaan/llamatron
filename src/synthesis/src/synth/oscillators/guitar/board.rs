// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What touches a string in front of its stop, each sample: a fretless's fingertip, a spring and a damper pressing the
//! string, and the fingerboard under it; or the frets under a slapped string; and what a hand's noise rubs it with. The
//! board and the frets are one-sided springs, each acting on a short patch of the string, that push only where the
//! string is in them.
//!
//! The lumped contacts on a string's partials: M. van Walstijn, J. Bridges and S. Mehes, "A real-time synthesis
//! oriented tanpura model", Proc. DAFx-16, 2016, section 3 (the partials' two-value update, a patch's weight on each
//! partial, its equation 20, and the one-sided spring's step in closed form, from its equation 48), as the notes'
//! FRETLESS_BASS.md works them out in its section 5.4; several patches solved in turn until their forces settle, and a
//! loss while the string is in the board, are that chapter's. The string's phasors (`modal.rs`) are the same
//! resonators as the two-value update: each sample the phasors turn freely, the patches' forces are found from that
//! free step, and the displacement they add is set back on the phasors as the two-value update would set it.

use std::f64::consts::PI;

use super::modal::MOST_PARTIALS;
use crate::dsp::{OCTAVE, SEMITONES_AN_OCTAVE};
use crate::FULL_PERCENT;

/// How near a patch's width times a wavenumber is to pi for its weight to take its limit there.
const NEAR_PI: f64 = 1e-6;

/// The most patches touching a string: the fingertip and three of the board, or three frets, and a hand's noise.
const MOST_PATCHES: usize = 5;
/// The fingertip's middle in front of the stop and its width, in meters, its spring in newtons a meter, its damper in
/// newton seconds a meter, its steady press in newtons, and how long the press takes to come and go, in seconds.
const FINGERTIP_FROM_STOP: f64 = 0.004;
const FINGERTIP_WIDTH: f64 = 0.008;
const FINGERTIP_SPRING: f64 = 2_000.0;
const FINGERTIP_DAMPER: f64 = 3.0;
const FINGERTIP_PRESS: f64 = 1.5;
const PRESS_SECONDS: f64 = 0.020;
/// What the firm part of a fingertip adds to every partial's decay, in nepers a second.
pub(crate) const FINGERTIP_LOSS: f64 = 0.7;
/// The fingerboard's three patches in front of the stop: each middle and width, in meters.
const BOARD_PATCHES: [(f64, f64); 3] = [(0.004, 0.008), (0.014, 0.012), (0.060, 0.080)];
/// How far under the string the board and the frets' tops are at the bridge, in meters.
const BOARD_DROP: f64 = 0.003;
/// How many frets in front of the stop a slapped string strikes, and a fret's width, in meters.
const FRETS_STRUCK: usize = 3;
const FRET_WIDTH: f64 = 0.002;
/// The width of what rubs the string in a hand's noise, a pick's edge or the top of a fingertip, in meters.
const DRIVEN_WIDTH: f64 = 0.002;
/// The soft board the user chose, a spring a meter of board in newtons a meter a meter, and its loss's time in seconds;
/// the hard board of the twangy files; and the frets, hard.
const SOFT_BOARD: f64 = 3.0e7;
const SOFT_BOARD_LOSS: f64 = 1.0e-4;
const HARD_BOARD: f64 = 1.0e9;
const HARD_BOARD_LOSS: f64 = 3.0e-6;
/// Where Mwah starts, in percent: the gentle contact the user chose, a share of 0.35 of the string's swing toward the
/// board on the soft board; above it the board hardens toward the twangy files at 100.
pub(crate) const GENTLE_MWAH: i64 = 35;
const GENTLE_SHARE: f64 = 0.35;
/// What the board under a fretless string takes of a note alone, in decibels: how loud the note is over its first half
/// second beside the same with no board, by Mwah, a row each, and by fret, a column each. The board pushes on one side
/// of the string's swing only, which no closed form gives: these are read from the notes played, at velocity 100, the
/// mean of the four round-wound strings of a bass plucked 140 mm from the bridge, where the fretless presets pluck.
const LOSS_MWAHS: [f64; 7] = [0.0, 15.0, 35.0, 50.0, 65.0, 80.0, 100.0];
const LOSS_FRETS: [f64; 8] = [1.0, 3.0, 5.0, 7.0, 9.0, 12.0, 17.0, 22.0];
const BOARD_LOSS_DECIBELS: [[f64; LOSS_FRETS.len()]; LOSS_MWAHS.len()] = [
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    [-3.9, -2.9, -2.0, -1.2, -0.4, 0.0, 0.0, 0.0],
    [-5.5, -4.8, -4.0, -3.1, -2.1, -0.9, 0.0, 0.0],
    [-6.1, -5.7, -5.1, -4.3, -3.5, -2.1, -0.2, 0.0],
    [-6.4, -6.2, -5.6, -5.0, -4.3, -3.1, -1.2, 0.0],
    [-6.7, -6.6, -6.2, -5.8, -5.1, -4.9, -3.2, 0.0],
];
/// The most turns the patches are solved in, and the change of a patch's step below which they have settled, in meters.
const MOST_TURNS: usize = 40;
const SETTLED: f64 = 1e-13;

/// What the board takes of a note at a fret of a fretless string at a Mwah in percent, in decibels, straight lines
/// between the frets and the Mwahs it was read at: nothing of an open string.
pub(crate) fn board_loss(mwah: f64, fret: i64) -> f64 {
    if fret <= 0 {
        return 0.0;
    }
    let at_fret = |row: [f64; LOSS_FRETS.len()]| value_between(&LOSS_FRETS, &row, fret as f64);
    value_between(&LOSS_MWAHS, &BOARD_LOSS_DECIBELS.map(at_fret), mwah)
}

/// The value at a place on the straight lines between values read at places in rising order, the first and the last
/// going on past them.
fn value_between(places: &[f64], values: &[f64], at: f64) -> f64 {
    let after = places.partition_point(|place| *place < at).clamp(1, places.len() - 1);
    let (from, to) = (places[after - 1], places[after]);
    let share = ((at - from) / (to - from)).clamp(0.0, 1.0);
    values[after - 1] + (values[after] - values[after - 1]) * share
}

/// What a patch is: a spring and a damper, as a fingertip; a one-sided spring with a loss, as the board or a fret, its
/// spring for the patch in newtons a meter and its loss's time in seconds; or a force given each sample, as a hand's
/// noise.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum PatchKind {
    #[default]
    Fingertip,
    OneSided {
        spring: f64,
        loss_seconds: f64,
    },
    Driven,
}

/// One patch: its kind, its middle in front of the stop and its width, in meters, and how much of the string's swing
/// points at it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct ContactPatch {
    kind: PatchKind,
    from_stop: f64,
    width: f64,
    facing: f64,
}

/// How a board feels: the share of the string's swing that points at it, its spring a meter in newtons a meter a
/// meter, and its loss's time in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BoardFeel {
    share: f64,
    spring: f64,
    loss_seconds: f64,
}

impl BoardFeel {
    /// The fingerboard at a Mwah from 0 to 1: none at 0, the fingertip alone; the soft board, its share rising with
    /// Mwah, up to the gentle contact; above it the board hardening toward the twangy files at 1.
    pub(crate) fn from_mwah(mwah: f64) -> Option<BoardFeel> {
        if mwah <= 0.0 {
            return None;
        }
        let gentle = GENTLE_MWAH as f64 / FULL_PERCENT as f64;
        let harder = ((mwah - gentle) / (1.0 - gentle)).clamp(0.0, 1.0);
        let between = |soft: f64, hard: f64| soft * (hard / soft).powf(harder);
        let rising = GENTLE_SHARE * mwah / gentle;
        let share =
            if mwah <= gentle { rising } else { GENTLE_SHARE + (1.0 - GENTLE_SHARE) * harder };
        Some(BoardFeel {
            share,
            spring: between(SOFT_BOARD, HARD_BOARD),
            loss_seconds: between(SOFT_BOARD_LOSS, HARD_BOARD_LOSS),
        })
    }

    /// The frets under a slapped string: hard, the whole swing pointing at them.
    pub(crate) const FRETS: BoardFeel =
        BoardFeel { share: 1.0, spring: HARD_BOARD, loss_seconds: HARD_BOARD_LOSS };
}

/// What the string's partials are now, as the string's refresh worked them out: its length, its mass a meter, the
/// sample rate, and each partial's frequency, decay, and the weights its velocity is heard by.
pub(crate) struct PartialsNow<'a> {
    pub(crate) length: f64,
    pub(crate) mass: f64,
    pub(crate) rate: f64,
    pub(crate) frequency: &'a [f64],
    pub(crate) decay: &'a [f64],
    pub(crate) heard: (&'a [f32], &'a [f32]),
}

/// The patches touching one string, what each partial does under them, and their forces and press as they are now.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StopContacts {
    patches: [ContactPatch; MOST_PATCHES],
    count: usize,
    is_frets: bool,
    length: f64,
    rate: f64,
    /// Each patch's weight on each partial, and how far a newton on the string moves each partial in one sample.
    weights: [[f64; MOST_PARTIALS]; MOST_PATCHES],
    moves: [f64; MOST_PARTIALS],
    /// What a move of a partial's displacement does to its phasor's other half, and to what the pickups hear.
    turns: [f64; MOST_PARTIALS],
    heard: [f64; MOST_PARTIALS],
    /// How far a newton on one patch moves another, its sums over the partials.
    reach: [[f64; MOST_PATCHES]; MOST_PATCHES],
    forces: [f64; MOST_PATCHES],
    /// How far the fingertip's press has come, from 0 to 1, and whether it is coming or going.
    pressed: f64,
    is_pressing: bool,
}

impl Default for StopContacts {
    fn default() -> StopContacts {
        StopContacts {
            patches: [ContactPatch::default(); MOST_PATCHES],
            count: 0,
            is_frets: false,
            length: 1.0,
            rate: 1.0,
            weights: [[0.0; MOST_PARTIALS]; MOST_PATCHES],
            moves: [0.0; MOST_PARTIALS],
            turns: [0.0; MOST_PARTIALS],
            heard: [0.0; MOST_PARTIALS],
            reach: [[0.0; MOST_PATCHES]; MOST_PATCHES],
            forces: [0.0; MOST_PATCHES],
            pressed: 0.0,
            is_pressing: false,
        }
    }
}

/// A patch's weight on the partial of wavenumber `k`: a raised cosine of unit area at a place from the bridge, of a
/// width (van Walstijn and others, equation 20).
fn patch_weight(k: f64, place: f64, width: f64) -> f64 {
    let reach = k * width;
    if (reach - PI).abs() < NEAR_PI {
        return PI / QUADRATIC * (k * place).sin();
    }
    PI * PI * (k * place).sin() * (reach / 2.0).cos() / (PI * PI - reach * reach)
}

/// The `4` of a quadratic's discriminant, `b^2 - 4 a c`, which the closed forms below are written with.
const QUADRATIC: f64 = 4.0;
/// The two-value update's `1 + a + b` is this over `1 + 2 R W + R^2`.
const UPDATE_SUM: f64 = 4.0;
/// A raised cosine's middle and swing, by which the fingertip's press comes and goes.
const RAISED_MIDDLE: f64 = 0.5;
const RAISED_SWING: f64 = 0.5;

/// The string's step at a patch: where the string is at it, the step arriving there from the free turn and the
/// other patches' forces, and how far a newton on the patch moves it there in one sample.
#[derive(Clone, Copy, Debug, PartialEq)]
struct PatchStep {
    at: f64,
    arriving: f64,
    own: f64,
}

/// A one-sided spring's step in closed form: the free step, how deep the string is in it, and its stiffness's share of
/// the patch's own reach; the step the string takes with its force.
fn one_sided_step(free: f64, depth: f64, stiffness: f64) -> f64 {
    let opposed = -free;
    if depth <= 0.0 {
        if opposed <= -depth {
            return free;
        }
        let root =
            (opposed * opposed - QUADRATIC * stiffness * depth * (opposed + depth)).max(0.0).sqrt();
        return (2.0 * stiffness * depth - opposed - root) / (2.0 * (1.0 + stiffness));
    }
    if opposed >= depth * (stiffness - 1.0) {
        return (2.0 * stiffness * depth - opposed) / (1.0 + stiffness);
    }
    (-opposed + (opposed * opposed + QUADRATIC * stiffness * depth * depth).sqrt()) / 2.0
}

impl StopContacts {
    /// A fretless's fingertip, and the fingerboard where it feels like anything.
    pub(crate) fn fingerboard(feel: Option<BoardFeel>) -> StopContacts {
        let mut board = StopContacts::default();
        board.add(ContactPatch {
            kind: PatchKind::Fingertip,
            from_stop: FINGERTIP_FROM_STOP,
            width: FINGERTIP_WIDTH,
            facing: 1.0,
        });
        if let Some(feel) = feel {
            for (from_stop, width) in BOARD_PATCHES {
                board.add(StopContacts::one_sided(feel, from_stop, width));
            }
        }
        board.is_pressing = true;
        board
    }

    /// The frets in front of a slapped string's stop, placed as its length is worked out.
    pub(crate) fn frets() -> StopContacts {
        let mut board = StopContacts { is_frets: true, ..StopContacts::default() };
        for _ in 0..FRETS_STRUCK {
            board.add(StopContacts::one_sided(BoardFeel::FRETS, 0.0, FRET_WIDTH));
        }
        board
    }

    /// A one-sided patch of a feel, at a place in front of the stop and of a width.
    fn one_sided(feel: BoardFeel, from_stop: f64, width: f64) -> ContactPatch {
        let spring = feel.spring * width;
        let kind = PatchKind::OneSided { spring, loss_seconds: feel.loss_seconds };
        ContactPatch { kind, from_stop, width, facing: feel.share }
    }

    /// The same with one more patch.
    fn add(&mut self, patch: ContactPatch) {
        self.patches[self.count] = patch;
        self.count += 1;
    }

    /// Drive the string at a place in front of the stop by a force given each sample, in place of any before.
    pub(crate) fn drive_at(&mut self, from_stop: f64) {
        self.end_drive();
        self.add(ContactPatch {
            kind: PatchKind::Driven,
            from_stop,
            width: DRIVEN_WIDTH,
            facing: 1.0,
        });
    }

    /// The force that drives the string for the next sample, in newtons; nothing where nothing drives it.
    pub(crate) fn drive(&mut self, force: f64) {
        if let Some(patch) = self.driven() {
            self.forces[patch] = force;
        }
    }

    /// Drive the string no more.
    pub(crate) fn end_drive(&mut self) {
        if let Some(patch) = self.driven() {
            self.forces[patch] = 0.0;
            self.count = patch;
        }
    }

    /// The place of the patch that drives the string among its patches, always their last; none where nothing does.
    fn driven(&self) -> Option<usize> {
        let last = self.count.checked_sub(1)?;
        (self.patches[last].kind == PatchKind::Driven).then_some(last)
    }

    /// Whether anything touches the string.
    pub(crate) fn is_touching(&self) -> bool {
        self.count > 0
    }

    /// Whether the string can swing onto a board or frets under it.
    pub(crate) fn has_board(&self) -> bool {
        let is_solid = |patch: &ContactPatch| matches!(patch.kind, PatchKind::OneSided { .. });
        self.patches[..self.count].iter().any(is_solid)
    }

    /// Whether a fingertip stops the string.
    pub(crate) fn has_fingertip(&self) -> bool {
        self.count > 0 && self.patches[0].kind == PatchKind::Fingertip
    }

    /// How much faster the fingertip's damper makes the partial of wavenumber `k` fall, in nepers a second, on a string
    /// of a mass a meter: none where no fingertip stops it.
    pub(crate) fn fingertip_loss(&self, k: f64, mass: f64) -> f64 {
        if !self.has_fingertip() {
            return 0.0;
        }
        let ContactPatch { from_stop, width, facing, .. } = self.patches[0];
        let weight = facing * patch_weight(k, self.length - from_stop, width);
        FINGERTIP_DAMPER * weight * weight / (mass * self.length)
    }

    /// The fingertip lifts its press, as a note is let go.
    pub(crate) fn lift(&mut self) {
        self.is_pressing = false;
    }

    /// The fingertip presses again, as a note slides on from the note before.
    pub(crate) fn lower(&mut self) {
        self.is_pressing = true;
    }

    /// Every force let go, as the string falls silent.
    pub(crate) fn rest(&mut self) {
        self.forces = [0.0; MOST_PATCHES];
    }

    /// Work out each patch's weights and reach for the partials as they are now: the frets placed at the length.
    pub(crate) fn refresh(&mut self, now: &PartialsNow<'_>) {
        self.length = now.length;
        self.rate = now.rate;
        if self.is_frets {
            for (fret, patch) in self.patches[..FRETS_STRUCK].iter_mut().enumerate() {
                patch.from_stop =
                    now.length * (1.0 - OCTAVE.powf(-((fret + 1) as f64) / SEMITONES_AN_OCTAVE));
            }
        }
        let step = 1.0 / now.rate;
        let count = now.frequency.len();
        for n in 0..count {
            let k = (n + 1) as f64 * PI / now.length;
            let omega = 2.0 * PI * now.frequency[n];
            let shrink = (-now.decay[n] * step).exp();
            let (cosine, sine) = ((omega * step).cos(), (omega * step).sin());
            let whole = 1.0 + 2.0 * shrink * cosine + shrink * shrink;
            self.moves[n] = step * step / (now.mass * now.length) * whole / UPDATE_SUM;
            self.turns[n] = -(1.0 + shrink * cosine) / (shrink * sine);
            self.heard[n] = f64::from(now.heard.0[n]) + f64::from(now.heard.1[n]) * self.turns[n];
            for (patch, weights) in self.patches[..self.count].iter().zip(&mut self.weights) {
                let place = now.length - patch.from_stop;
                weights[n] = patch.facing * patch_weight(k, place, patch.width);
            }
        }
        for one in 0..self.count {
            for other in 0..self.count {
                self.reach[one][other] = (0..count)
                    .map(|n| self.weights[one][n] * self.weights[other][n] * self.moves[n])
                    .sum();
            }
        }
    }

    /// The fingertip's press now, in newtons, its raised cosine moved one sample on.
    fn press(&mut self) -> f64 {
        if !self.has_fingertip() {
            return 0.0;
        }
        let along = 1.0 / (PRESS_SECONDS * self.rate);
        let toward = if self.is_pressing { 1.0 } else { 0.0 };
        self.pressed += (toward - self.pressed).clamp(-along, along);
        let raised = RAISED_MIDDLE - RAISED_SWING * (PI * self.pressed).cos();
        FINGERTIP_PRESS * self.patches[0].facing * raised
    }

    /// One sample of the patches on a string whose phasors have just turned freely from their displacements before:
    /// the forces found from that free step, their displacement added to each partial's phasor; what the pickups hear
    /// of it.
    pub(crate) fn push(&mut self, before: &[f32], re: &mut [f32], im: &mut [f32]) -> f64 {
        let count = before.len();
        let press = self.press();
        let mut at = [0.0; MOST_PATCHES];
        let mut free = [0.0; MOST_PATCHES];
        for n in 0..count {
            let pressed = -self.moves[n] * self.weights[0][n] * press;
            let step = f64::from(re[n]) - f64::from(before[n]) + pressed;
            for patch in 0..self.count {
                at[patch] += self.weights[patch][n] * f64::from(before[n]);
                free[patch] += self.weights[patch][n] * step;
            }
        }
        self.settle(&at, &free);
        let mut heard = 0.0;
        for n in 0..count {
            let mut moved = -self.moves[n] * self.weights[0][n] * press;
            for patch in 0..self.count {
                moved += self.moves[n] * self.weights[patch][n] * self.forces[patch];
            }
            re[n] += moved as f32;
            im[n] += (moved * self.turns[n]) as f32;
            heard += self.heard[n] * moved;
        }
        heard
    }

    /// Each patch's force solved in turn, from where the string is at it and its free step there, until they settle.
    fn settle(&mut self, at: &[f64; MOST_PATCHES], free: &[f64; MOST_PATCHES]) {
        for _ in 0..MOST_TURNS {
            let mut largest: f64 = 0.0;
            for patch in 0..self.count {
                let others: f64 = (0..self.count)
                    .filter(|other| *other != patch)
                    .map(|other| self.reach[patch][other] * self.forces[other])
                    .sum();
                let arriving = free[patch] + others;
                let own = self.reach[patch][patch];
                if own <= 0.0 || self.patches[patch].kind == PatchKind::Driven {
                    continue;
                }
                let force = self.force_of(patch, PatchStep { at: at[patch], arriving, own });
                largest = largest.max((force - self.forces[patch]).abs() * own);
                self.forces[patch] = force;
            }
            if largest < SETTLED {
                break;
            }
        }
    }

    /// The force of a patch on the string, from the string's step there.
    fn force_of(&self, patch: usize, step_there: PatchStep) -> f64 {
        let PatchStep { at, arriving, own } = step_there;
        let step = 1.0 / self.rate;
        match self.patches[patch].kind {
            PatchKind::Driven => self.forces[patch],
            PatchKind::Fingertip => {
                let resistance = FINGERTIP_SPRING / 2.0 + FINGERTIP_DAMPER / step;
                (-FINGERTIP_SPRING * at - resistance * arriving) / (1.0 + resistance * own)
            }
            PatchKind::OneSided { spring, loss_seconds } => {
                let depth = -BOARD_DROP * self.patches[patch].from_stop / self.length - at;
                let lossy = if depth > 0.0 {
                    1.0 / (1.0 + own * spring * loss_seconds / step)
                } else {
                    1.0
                };
                let taken = one_sided_step(arriving * lossy, depth, own * lossy * spring / 2.0);
                (taken - arriving) / own
            }
        }
    }
}
