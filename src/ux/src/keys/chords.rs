// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The keys the window's actions are pressed with, each by the tracker's name for it and as the tracker shows it.

use llamatron_strings::text::legends::KeyName;

use crate::keys::constants::{
    B, CTRL_O, CTRL_S, CTRL_T, CTRL_Y, CTRL_Z, D, E, ESCAPE, F, F1, F3, G, H, I, K, L, M, O, P,
    PERIOD, R, S, SPACE, TAB, W, X,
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

pub const KEY_ESCAPE: KeyChord = chord(ESCAPE, KeyName::ESCAPE);
pub const KEY_F1: KeyChord = chord(F1, KeyName::F1);
pub const KEY_F3: KeyChord = chord(F3, KeyName::F3);
pub const KEY_SPACE: KeyChord = chord(SPACE, KeyName::SPACE);
pub const KEY_TAB: KeyChord = chord(TAB, KeyName::TAB);
pub const KEY_CTRL_O: KeyChord = chord(CTRL_O, KeyName::CTRL_O);
pub const KEY_CTRL_S: KeyChord = chord(CTRL_S, KeyName::CTRL_S);
pub const KEY_CTRL_T: KeyChord = chord(CTRL_T, KeyName::CTRL_T);
pub const KEY_CTRL_Y: KeyChord = chord(CTRL_Y, KeyName::CTRL_Y);
pub const KEY_CTRL_Z: KeyChord = chord(CTRL_Z, KeyName::CTRL_Z);
pub const KEY_B: KeyChord = chord(B, KeyName::B);
pub const KEY_D: KeyChord = chord(D, KeyName::D);
pub const KEY_E: KeyChord = chord(E, KeyName::E);
pub const KEY_F: KeyChord = chord(F, KeyName::F);
pub const KEY_G: KeyChord = chord(G, KeyName::G);
pub const KEY_H: KeyChord = chord(H, KeyName::H);
pub const KEY_I: KeyChord = chord(I, KeyName::I);
pub const KEY_K: KeyChord = chord(K, KeyName::K);
pub const KEY_L: KeyChord = chord(L, KeyName::L);
pub const KEY_M: KeyChord = chord(M, KeyName::M);
pub const KEY_O: KeyChord = chord(O, KeyName::O);
pub const KEY_P: KeyChord = chord(P, KeyName::P);
pub const KEY_R: KeyChord = chord(R, KeyName::R);
pub const KEY_S: KeyChord = chord(S, KeyName::S);
pub const KEY_W: KeyChord = chord(W, KeyName::W);
pub const KEY_X: KeyChord = chord(X, KeyName::X);
pub const KEY_PERIOD: KeyChord = chord(PERIOD, KeyName::PERIOD);
