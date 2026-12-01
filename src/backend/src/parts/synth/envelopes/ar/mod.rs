// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The AR: an attack and a release alone, the note falling at once, played by the ADSR's sound.

use llamatron_names::spec;

use super::{texts, ATTACK_CURVE};
use crate::parts::{Layout, Offers, Part, Setting};

pub static ATTACK: Setting = Setting::time(spec::ATTACK, texts::MSG_ATTACK, 5);
pub static RELEASE: Setting = Setting::time(spec::RELEASE, texts::MSG_RELEASE, 200);

pub static AR: Part = Part {
    name: spec::AR,
    shown_name: texts::MSG_AR_NAME,
    settings: &[&ATTACK, &ATTACK_CURVE, &RELEASE],
    layout: Layout::InOrder,
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
