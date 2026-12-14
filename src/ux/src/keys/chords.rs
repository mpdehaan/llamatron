// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys the window's actions are pressed with, each by the tracker's name for it and as the tracker shows it.

use llamatron_strings::text::legends::KeyName;

use crate::keys::constants::{
    A, B, BACKSPACE, C, CTRL_O, CTRL_S, CTRL_T, CTRL_Y, CTRL_Z, D, DOWN, E, ENTER, ESCAPE, F, F1,
    F3, G, H, I, ICON_DIGITS, J, K, L, LEFT_BRACKET, M, N, O, P, PERIOD, R, RIGHT_BRACKET, S,
    SPACE, TAB, UP, V, W, X,
};

/// A key an action is pressed with: its name in the tracker's key tables, and the name a person reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UiKeyChord {
    pub name: &'static str,
    pub shown: &'static str,
}

const fn chord(name: &'static str, shown: &'static str) -> UiKeyChord {
    UiKeyChord { name, shown }
}

impl UiKeyChord {
    pub const ESCAPE: UiKeyChord = chord(ESCAPE, KeyName::ESCAPE);
    pub const F1: UiKeyChord = chord(F1, KeyName::F1);
    pub const F3: UiKeyChord = chord(F3, KeyName::F3);
    pub const SPACE: UiKeyChord = chord(SPACE, KeyName::SPACE);
    pub const ENTER: UiKeyChord = chord(ENTER, KeyName::ENTER);
    pub const TAB: UiKeyChord = chord(TAB, KeyName::TAB);
    pub const CTRL_O: UiKeyChord = chord(CTRL_O, KeyName::CTRL_O);
    pub const CTRL_S: UiKeyChord = chord(CTRL_S, KeyName::CTRL_S);
    pub const CTRL_T: UiKeyChord = chord(CTRL_T, KeyName::CTRL_T);
    pub const CTRL_Y: UiKeyChord = chord(CTRL_Y, KeyName::CTRL_Y);
    pub const CTRL_Z: UiKeyChord = chord(CTRL_Z, KeyName::CTRL_Z);
    pub const A: UiKeyChord = chord(A, KeyName::A);
    pub const B: UiKeyChord = chord(B, KeyName::B);
    pub const D: UiKeyChord = chord(D, KeyName::D);
    pub const E: UiKeyChord = chord(E, KeyName::E);
    pub const F: UiKeyChord = chord(F, KeyName::F);
    pub const G: UiKeyChord = chord(G, KeyName::G);
    pub const H: UiKeyChord = chord(H, KeyName::H);
    pub const I: UiKeyChord = chord(I, KeyName::I);
    pub const K: UiKeyChord = chord(K, KeyName::K);
    pub const L: UiKeyChord = chord(L, KeyName::L);
    pub const M: UiKeyChord = chord(M, KeyName::M);
    pub const O: UiKeyChord = chord(O, KeyName::O);
    pub const P: UiKeyChord = chord(P, KeyName::P);
    pub const R: UiKeyChord = chord(R, KeyName::R);
    pub const S: UiKeyChord = chord(S, KeyName::S);
    pub const W: UiKeyChord = chord(W, KeyName::W);
    pub const X: UiKeyChord = chord(X, KeyName::X);
    pub const PERIOD: UiKeyChord = chord(PERIOD, KeyName::PERIOD);
    pub const J: UiKeyChord = chord(J, KeyName::J);
    pub const LEFT_BRACKET: UiKeyChord = chord(LEFT_BRACKET, KeyName::LEFT_BRACKET);
    pub const RIGHT_BRACKET: UiKeyChord = chord(RIGHT_BRACKET, KeyName::RIGHT_BRACKET);
    pub const N: UiKeyChord = chord(N, KeyName::N);
    pub const C: UiKeyChord = chord(C, KeyName::C);
    pub const BACKSPACE: UiKeyChord = chord(BACKSPACE, KeyName::BACKSPACE);
    /// Up and Down, shown together once, as a row carried in a list is.
    pub const UP: UiKeyChord = chord(UP, KeyName::UP_DOWN);
    pub const DOWN: UiKeyChord = chord(DOWN, KeyName::UP_DOWN);
    /// ENTER, ESC and M, which each drop a row carried in a list, shown together once.
    pub const DROP_ENTER: UiKeyChord = chord(ENTER, KeyName::ENTER_ESC_M);
    pub const DROP_ESCAPE: UiKeyChord = chord(ESCAPE, KeyName::ENTER_ESC_M);
    pub const DROP_M: UiKeyChord = chord(M, KeyName::ENTER_ESC_M);
    pub const V: UiKeyChord = chord(V, KeyName::V);
    /// The digits choosing the sidebar's mode icons, shown together once.
    pub const ICON_DIGITS: [UiKeyChord; 6] = [
        chord(ICON_DIGITS[0], KeyName::ONE_TO_SIX),
        chord(ICON_DIGITS[1], KeyName::ONE_TO_SIX),
        chord(ICON_DIGITS[2], KeyName::ONE_TO_SIX),
        chord(ICON_DIGITS[3], KeyName::ONE_TO_SIX),
        chord(ICON_DIGITS[4], KeyName::ONE_TO_SIX),
        chord(ICON_DIGITS[5], KeyName::ONE_TO_SIX),
    ];
}
