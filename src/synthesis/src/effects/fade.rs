// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Bypass's fade: an effect turned off or on fades out or in over a few milliseconds, as a mixing desk's switch does,
//! rather than cutting off at once (3605 A); and a chunk played through an effect, blended with what came in by the
//! fade's level.

use llamatron_math::constants::units::PAIR;

use super::Effect;

/// How long a fade from heard whole to silent takes, in seconds.
const FADE_SECONDS: f64 = 0.01;
/// How many samples of a chunk are played through a fading effect at a time: as many as the backend's longest span,
/// so that an effect that is given each span whole, as a plugin is, is given it whole while it fades too.
const FADE_PIECE: usize = 1024;

/// The smooth step's factors, `3g^2 - 2g^3`.
const SMOOTH_SQUARE: f32 = 3.0;
const SMOOTH_CUBE: f32 = 2.0;

/// Whether an effect is heard, as its Bypass says, or passed by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Hearing {
    Heard,
    PassedBy,
}

impl Hearing {
    /// How far a fade toward it goes: all the way in, or all the way out.
    fn level(self) -> f32 {
        match self {
            Hearing::Heard => 1.0,
            Hearing::PassedBy => 0.0,
        }
    }
}

/// How far an effect's Bypass fade has gone, from 0 (passed by) to 1 (heard whole), and where it is going. The level
/// heard follows an S-curve of how far it has gone, which starts and ends without a corner, since a corner in a slow
/// tone's level is itself heard as a tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BypassFade {
    level: f32,
    target: f32,
    step: f32,
    /// Whether its effect, passed by before, is still catching up, so that it is not faded in yet.
    is_waiting: bool,
}

/// The level heard at how far a fade has gone, from 0 to 1: the smooth step, flat at both ends.
fn heard(gone: f32) -> f32 {
    gone * gone * (SMOOTH_SQUARE - SMOOTH_CUBE * gone)
}

impl BypassFade {
    /// An effect heard whole or passed by, as it is set, from the start.
    pub(crate) fn new(hearing: Hearing, rate: f64) -> BypassFade {
        let level = hearing.level();
        let step = (1.0 / (FADE_SECONDS * rate)) as f32;
        BypassFade { level, target: level, step, is_waiting: false }
    }

    /// Fade toward being heard whole or passed by, from where it is.
    pub(crate) fn turn(&mut self, hearing: Hearing) {
        self.target = hearing.level();
    }

    /// Passed by at once, to fade in from silence.
    pub(crate) fn silence(&mut self) {
        (self.level, self.target) = (0.0, 0.0);
    }

    /// Go on from where another fade has reached.
    pub(crate) fn carry(&mut self, from: &BypassFade) {
        self.level = from.level;
    }

    /// Whether it is passed by and has faded out.
    pub(crate) fn is_silent(&self) -> bool {
        self.level == 0.0 && self.target == 0.0
    }

    /// Whether it is heard whole and has faded in.
    fn is_whole(&self) -> bool {
        self.level == 1.0 && self.target == 1.0
    }

    /// Wait to fade its effect in while the effect is catching up.
    fn wait_for(&mut self, effect: &Effect) {
        self.is_waiting = effect.is_catching_up();
    }

    /// The level of each sample of a piece, moving toward its target, but no higher while it waits.
    fn levels(&mut self, levels: &mut [f32]) {
        let target = match self.is_waiting {
            true => self.target.min(self.level),
            false => self.target,
        };
        for level in levels.iter_mut() {
            self.level = if self.level < target {
                (self.level + self.step).min(target)
            } else {
                (self.level - self.step).max(target)
            };
            *level = heard(self.level);
        }
    }
}

/// What came in, blended with what an effect made of it by each sample's level.
fn blend(dry: &[f32], wet: &mut [f32], levels: &[f32]) {
    for ((wet, dry), level) in wet.iter_mut().zip(dry).zip(levels) {
        *wet = dry + (*wet - dry) * level;
    }
}

/// A chunk of one side through an effect, by its fade.
pub(crate) fn play_mono(effect: &mut Effect, fade: &mut BypassFade, buffer: &mut [f32]) {
    if fade.is_silent() {
        return effect.pass_mono_by(buffer);
    }
    if fade.is_whole() {
        return effect.apply(buffer);
    }
    fade.wait_for(effect);
    let (mut dry, mut levels) = ([0.0; FADE_PIECE], [0.0; FADE_PIECE]);
    let mut other_dry = [0.0; FADE_PIECE];
    for piece in buffer.chunks_mut(FADE_PIECE) {
        let (dry, levels) = (&mut dry[..piece.len()], &mut levels[..piece.len()]);
        dry.copy_from_slice(piece);
        fade.levels(levels);
        effect.apply(piece);
        effect.delay_dry(dry, &mut other_dry[..piece.len()]);
        blend(dry, piece, levels);
    }
}

/// A chunk of both sides through a stereo effect, by its fade.
pub(crate) fn play_stereo(
    effect: &mut Effect,
    fade: &mut BypassFade,
    left: &mut [f32],
    right: &mut [f32],
) {
    if fade.is_silent() {
        return effect.pass_by(left, right);
    }
    fade.wait_for(effect);
    play_both(fade, left, right, |[left, right], dry| {
        effect.apply_stereo(left, right);
        if let Some([left, right]) = dry {
            effect.delay_dry(left, right);
        }
    });
}

/// A chunk of both sides each through its own copy of an effect that is not stereo, by their one fade.
pub(crate) fn play_sides(
    effects: (&mut Effect, &mut Effect),
    fade: &mut BypassFade,
    left: &mut [f32],
    right: &mut [f32],
) {
    if fade.is_silent() {
        return;
    }
    let (left_effect, right_effect) = effects;
    play_both(fade, left, right, |[left, right], _| {
        left_effect.apply(left);
        right_effect.apply(right);
    });
}

/// Both sides of a chunk.
type Sides<'a> = [&'a mut [f32]; PAIR];

/// A chunk of both sides through what plays them, given what came in too where it is blended with it by a fade.
fn play_both(
    fade: &mut BypassFade,
    left: &mut [f32],
    right: &mut [f32],
    mut play: impl FnMut(Sides<'_>, Option<Sides<'_>>),
) {
    if fade.is_whole() {
        return play([left, right], None);
    }
    let (mut dry_left, mut dry_right) = ([0.0; FADE_PIECE], [0.0; FADE_PIECE]);
    let mut levels = [0.0; FADE_PIECE];
    for (left, right) in left.chunks_mut(FADE_PIECE).zip(right.chunks_mut(FADE_PIECE)) {
        let length = left.len();
        let (dry_left, dry_right) = (&mut dry_left[..length], &mut dry_right[..length]);
        dry_left.copy_from_slice(left);
        dry_right.copy_from_slice(right);
        let levels = &mut levels[..length];
        fade.levels(levels);
        play([&mut *left, &mut *right], Some([&mut *dry_left, &mut *dry_right]));
        blend(dry_left, left, levels);
        blend(dry_right, right, levels);
    }
}
