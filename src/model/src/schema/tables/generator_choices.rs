// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The choices of a generator's chosen fields, in the order its page lists them, and the names its page shows them by.
//! Constants kept by hand, in the layout a generator first wrote them in.

use crate::file::constants::file_format;
use crate::objects::generators::constants::generators;
use crate::schema::tables::settings::Plain;

/// The choices of the field ArpOrder.
pub static ARP_ORDER_CHOICES: &[Plain] = &[
    Plain::Text(generators::UP),
    Plain::Text(generators::DOWN),
    Plain::Text(generators::UP_DOWN),
    Plain::Text(file_format::StrumDirection::DOWN_UP),
    Plain::Text(file_format::StepDirectionWords::RANDOM),
];

/// The choices of the field DriftPath.
pub static DRIFT_PATH_CHOICES: &[Plain] = &[
    Plain::Text(file_format::StepDirectionWords::FORWARD),
    Plain::Text(file_format::ClipSlotWords::LOOP),
    Plain::Text(file_format::StepDirectionWords::PENDULUM),
    Plain::Text(file_format::StepDirectionWords::BROWNIAN),
];

/// The choices of the field Player.
pub static PLAYER_CHOICES: &[Plain] = &[
    Plain::Text("rhythm guitarist"),
    Plain::Text(generators::BASSIST),
    Plain::Text(generators::DRUMMER),
    Plain::Text("backing piano"),
    Plain::Text("backing organ"),
    Plain::Text("backing synth"),
    Plain::Text("lead guitarist"),
    Plain::Text("lead organ"),
    Plain::Text("lead piano"),
    Plain::Text("lead synth"),
    Plain::Text("answering player"),
    Plain::Text("backup singers"),
    Plain::Text("horn section"),
    Plain::Text("string section"),
    Plain::Text(generators::PERCUSSIONIST),
];

/// The choices of the field Activity.
pub static ACTIVITY_CHOICES: &[Plain] = &[
    Plain::Text(generators::SPARSE),
    Plain::Text(generators::LIGHT),
    Plain::Text("as written"),
    Plain::Text(generators::BUSY),
    Plain::Text("very busy"),
];

/// The choices of the field GivesWay.
pub static GIVES_WAY_CHOICES: &[Plain] = &[
    Plain::Text(generators::NONE),
    Plain::Text(generators::SOME),
    Plain::Text(generators::OFTEN),
    Plain::Text("plays in the gaps"),
];

/// The choices of the field MusicianAccents.
pub static MUSICIAN_ACCENTS_CHOICES: &[Plain] = &[
    Plain::Text(generators::NONE),
    Plain::Text(generators::DOWNBEAT),
    Plain::Text(file_format::ReadyBarWords::BACKBEAT),
    Plain::Text(generators::OFFBEATS),
];

/// The choices of the field MusicianNotes.
pub static MUSICIAN_NOTES_CHOICES: &[Plain] = &[
    Plain::Text("as written"),
    Plain::Text(file_format::ReadyBarWords::HELD),
    Plain::Text(generators::SHORT),
];

/// The choices of the field Range.
pub static RANGE_CHOICES: &[Plain] =
    &[Plain::Text(generators::LOW), Plain::Text("as written"), Plain::Text(generators::HIGH)];

/// The choices of the field Breath.
pub static BREATH_CHOICES: &[Plain] =
    &[Plain::Text(generators::NONE), Plain::Text(generators::QUICK), Plain::Text(generators::DEEP)];

/// The choices of the field RiseAndFall.
pub static RISE_AND_FALL_CHOICES: &[Plain] =
    &[Plain::Text(generators::NONE), Plain::Text("a little"), Plain::Text("a lot")];

/// The choices of the field NoteJoin.
pub static NOTE_JOIN_CHOICES: &[Plain] =
    &[Plain::Text(generators::CHOPPY), Plain::Text("as written"), Plain::Text(generators::FLOWING)];

/// The choices of the field GlideAmount.
pub static GLIDE_AMOUNT_CHOICES: &[Plain] = &[
    Plain::Text("1/256"),
    Plain::Text("1/128"),
    Plain::Text("1/64"),
    Plain::Text("1/32"),
    Plain::Text("1/16"),
];
