// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys the window's actions are pressed with, each by the tracker's name for it and as the tracker shows it.

use llamatron_strings::text::legends::KeyName;

use crate::keys::constants::{
    A, B, CTRL_O, CTRL_S, CTRL_T, CTRL_Y, CTRL_Z, D, E, ENTER, ESCAPE, F, F1, F3, G, H, I,
    ICON_DIGITS, J, K, L, LEFT_BRACKET, M, O, P, PERIOD, R, RIGHT_BRACKET, S, SHIFT_TAB, SPACE,
    TAB, W, X,
};

/// A key an action is pressed with: its name in the tracker's key tables, and the name a person reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyChord {
    pub name: &'static str,
    pub shown: &'static str,
}

const fn chord(name: &'static str, shown: &'static str) -> KeyChord {
    KeyChord { name, shown }
}

impl KeyChord {
    pub const ESCAPE: KeyChord = chord(ESCAPE, KeyName::ESCAPE);
    pub const F1: KeyChord = chord(F1, KeyName::F1);
    pub const F3: KeyChord = chord(F3, KeyName::F3);
    pub const SPACE: KeyChord = chord(SPACE, KeyName::SPACE);
    pub const ENTER: KeyChord = chord(ENTER, KeyName::ENTER);
    pub const TAB: KeyChord = chord(TAB, KeyName::TAB);
    pub const SHIFT_TAB: KeyChord = chord(SHIFT_TAB, KeyName::SHIFT_TAB);
    pub const CTRL_O: KeyChord = chord(CTRL_O, KeyName::CTRL_O);
    pub const CTRL_S: KeyChord = chord(CTRL_S, KeyName::CTRL_S);
    pub const CTRL_T: KeyChord = chord(CTRL_T, KeyName::CTRL_T);
    pub const CTRL_Y: KeyChord = chord(CTRL_Y, KeyName::CTRL_Y);
    pub const CTRL_Z: KeyChord = chord(CTRL_Z, KeyName::CTRL_Z);
    pub const A: KeyChord = chord(A, KeyName::A);
    pub const B: KeyChord = chord(B, KeyName::B);
    pub const D: KeyChord = chord(D, KeyName::D);
    pub const E: KeyChord = chord(E, KeyName::E);
    pub const F: KeyChord = chord(F, KeyName::F);
    pub const G: KeyChord = chord(G, KeyName::G);
    pub const H: KeyChord = chord(H, KeyName::H);
    pub const I: KeyChord = chord(I, KeyName::I);
    pub const K: KeyChord = chord(K, KeyName::K);
    pub const L: KeyChord = chord(L, KeyName::L);
    pub const M: KeyChord = chord(M, KeyName::M);
    pub const O: KeyChord = chord(O, KeyName::O);
    pub const P: KeyChord = chord(P, KeyName::P);
    pub const R: KeyChord = chord(R, KeyName::R);
    pub const S: KeyChord = chord(S, KeyName::S);
    pub const W: KeyChord = chord(W, KeyName::W);
    pub const X: KeyChord = chord(X, KeyName::X);
    pub const PERIOD: KeyChord = chord(PERIOD, KeyName::PERIOD);
    pub const J: KeyChord = chord(J, KeyName::J);
    pub const LEFT_BRACKET: KeyChord = chord(LEFT_BRACKET, KeyName::LEFT_BRACKET);
    pub const RIGHT_BRACKET: KeyChord = chord(RIGHT_BRACKET, KeyName::RIGHT_BRACKET);
    /// The digits choosing the sidebar's mode icons, shown together once.
    pub const ICON_DIGITS: [KeyChord; 8] = [
        chord(ICON_DIGITS[0], KeyName::ONE_TO_EIGHT),
        chord(ICON_DIGITS[1], KeyName::ONE_TO_EIGHT),
        chord(ICON_DIGITS[2], KeyName::ONE_TO_EIGHT),
        chord(ICON_DIGITS[3], KeyName::ONE_TO_EIGHT),
        chord(ICON_DIGITS[4], KeyName::ONE_TO_EIGHT),
        chord(ICON_DIGITS[5], KeyName::ONE_TO_EIGHT),
        chord(ICON_DIGITS[6], KeyName::ONE_TO_EIGHT),
        chord(ICON_DIGITS[7], KeyName::ONE_TO_EIGHT),
    ];
}
