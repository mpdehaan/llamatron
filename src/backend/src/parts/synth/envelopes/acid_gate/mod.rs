// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The acid gate: the acid bass's envelopes, its accent swelling the amp and sweeping the filter through a capacitor;
//! on its Modded circuit the classic modifications' sweep, decays and soft attack are its own.

mod sound;

use llamatron_names::{part_values, spec};

pub use self::sound::*;
use super::texts;
use crate::parts::{
    Condition, Control, Layout, LayoutItem, Offers, Part, Preset, Read, Setting, Unit,
};

pub static CIRCUIT: Setting = Setting::new(
    part_values::CIRCUIT,
    texts::MSG_CIRCUIT,
    Control::choice(
        &[spec::STOCK, part_values::MODDED],
        &texts::MSG_ACID_GATE_CIRCUIT_NAMES,
    ),
    Preset::Text(spec::STOCK),
);
pub static ACCENT: Setting = Setting::percent(spec::ACCENT, texts::MSG_ACCENT, 60);
pub static ACCENT_THRESHOLD: Setting = Setting::new(
    spec::ACCENT_THRESHOLD,
    texts::MSG_ACCENT_THRESHOLD,
    Control::bounded(1, 127, texts::MSG_ACID_GATE_ACCENT_THRESHOLD_UNIT),
    Preset::Whole(110),
);
pub static ACCENT_SWEEP: Setting =
    Setting::percent(spec::ACCENT_SWEEP, texts::MSG_ACCENT_SWEEP, 50);
pub static ACCENT_DECAY: Setting = Setting {
    read: Read::Seconds,
    ..Setting::new(
        spec::ACCENT_DECAY,
        texts::MSG_ACCENT_DECAY,
        Control::gauge(30, 1000, Unit::Milliseconds),
        Preset::Whole(200),
    )
};
pub static AMP_DECAY: Setting = Setting {
    read: Read::Seconds,
    ..Setting::new(
        spec::AMP_DECAY,
        texts::MSG_AMP_DECAY,
        Control::gauge(200, 8000, Unit::Milliseconds),
        Preset::Whole(1500),
    )
};
pub static SOFT_ATTACK: Setting = Setting {
    read: Read::SecondsFromTenths,
    ..Setting::new(
        spec::SOFT_ATTACK,
        texts::MSG_SOFT_ATTACK,
        Control::gauge(3, 300, Unit::TenthMilliseconds),
        Preset::Whole(30),
    )
};

pub static ACID_GATE: Part = Part {
    name: spec::ACID_GATE,
    shown_name: texts::MSG_ACID_GATE_NAME,
    settings: &[
        &CIRCUIT,
        &ACCENT,
        &ACCENT_THRESHOLD,
        &ACCENT_SWEEP,
        &ACCENT_DECAY,
        &AMP_DECAY,
        &SOFT_ATTACK,
    ],
    layout: Layout::Items(&[
        LayoutItem::Setting(&CIRCUIT),
        LayoutItem::Setting(&ACCENT),
        LayoutItem::Setting(&ACCENT_THRESHOLD),
        // The classic modifications show only on the Modded circuit; on Stock the circuit's own values play.
        LayoutItem::When(
            Condition::Is(part_values::CIRCUIT, part_values::MODDED),
            &ACCENT_SWEEP,
        ),
        LayoutItem::When(
            Condition::Is(part_values::CIRCUIT, part_values::MODDED),
            &ACCENT_DECAY,
        ),
        LayoutItem::When(
            Condition::Is(part_values::CIRCUIT, part_values::MODDED),
            &AMP_DECAY,
        ),
        LayoutItem::When(
            Condition::Is(part_values::CIRCUIT, part_values::MODDED),
            &SOFT_ATTACK,
        ),
    ]),
    starts_on: &[],
    changes: &[],
    offers: Offers::NOTHING,
    unhooks: &[],
};
