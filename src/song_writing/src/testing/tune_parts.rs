// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The parts of a subgenre's declaration its tunes are written by: the melody method, the phrase structures, the link
//! to the verse, the pre-chorus's tune, the solo, the riff and the contrast.

use llamatron_core::editing::word::ClosedSet;

use super::constants::{
    CHORUS_STRUCTURES, CONTRAST, INSTRUMENTATION, LINK_TO_VERSE, MELODY_METHOD, NOTE_DENSITY,
    PRE_CHORUS_TUNE, REFRAIN_STRUCTURES, REGISTER, RIFF, RIFF_KIND, RIFF_PLAYER, SOLO,
    SUSTAINED_NOTES, TWELVE_BAR_FORMS, VERSE_STRUCTURES,
};
use super::part_list::{change, path, word_of, Change, PartList};
use crate::contrast::{ContrastStrengths, Strength};
use crate::genres::SUBGENRES;
use crate::pre_chorus_tune::PreChorusStyle;
use crate::riff::{RiffKind, RiffStyle};
use crate::solo::SoloStyle;
use crate::subgenre::ChorusPresets;
use crate::verse_tune::VerseLink;

const SOLO_STYLES: [SoloStyle; 5] =
    [SoloStyle::Rock, SoloStyle::Blues, SoloStyle::Pop, SoloStyle::Ballad, SoloStyle::Soul];
const RIFF_KINDS: [RiffKind; 4] =
    [RiffKind::GuitarRiff, RiffKind::KeyboardFigure, RiffKind::BassGroove, RiffKind::OctaveBass];

/// One of the four strengths of the contrast between verse and chorus.
type ContrastStrength = fn(&mut ContrastStrengths) -> &mut Strength;
const STRENGTHS: [(&str, ContrastStrength); 4] = [
    (REGISTER, |contrast| &mut contrast.register),
    (NOTE_DENSITY, |contrast| &mut contrast.note_density),
    (SUSTAINED_NOTES, |contrast| &mut contrast.sustained_notes),
    (INSTRUMENTATION, |contrast| &mut contrast.instrumentation),
];

pub(super) fn add_tunes(parts: &mut PartList) {
    let method = path(&[MELODY_METHOD]);
    parts.add_choice(method, ClosedSet::ALL, |style| &mut style.melody_method);
    parts.add_field_list(REFRAIN_STRUCTURES, word_of, |style| {
        style.by_type.refrain_structures.as_mut()
    });
    let form_name = |form: &_| format!("{form:?}");
    parts.add_field_list(TWELVE_BAR_FORMS, form_name, |style| {
        style.by_type.twelve_bar_forms.as_mut()
    });
    parts.add_choice(path(&[SOLO]), &SOLO_STYLES, |style| &mut style.solo);
    if let Some(chorus) = &parts.style.by_type.chorus {
        add_chorus(parts, chorus);
    }
    add_riff(parts);
    for (name, strength) in STRENGTHS {
        let part = path(&[CONTRAST, name]);
        parts.add_choice(part, ClosedSet::ALL, move |style| strength(&mut style.contrast));
    }
}

type PreChorusTune = Option<&'static PreChorusStyle>;

fn is_the_same_tune(one: PreChorusTune, other: PreChorusTune) -> bool {
    match (one, other) {
        (Some(one), Some(other)) => std::ptr::eq(one, other),
        (one, other) => one.is_none() && other.is_none(),
    }
}

/// What a subgenre could say otherwise of its choruses.
fn change_chorus(changed: impl Fn(&mut ChorusPresets) + Send + Sync + 'static) -> Change {
    change(move |style| {
        if let Some(chorus) = &mut style.by_type.chorus {
            changed(chorus);
        }
    })
}

/// The structures of the choruses and their verses, the link between the two, and how the tune of a pre-chorus is
/// written, as other subgenres have it.
fn add_chorus(parts: &mut PartList, own: &ChorusPresets) {
    parts.add_field_list(CHORUS_STRUCTURES, word_of, |style| {
        style.by_type.chorus.as_mut().map(|chorus| &mut chorus.structures)
    });
    parts.add_field_list(VERSE_STRUCTURES, word_of, |style| {
        style.by_type.chorus.as_mut().map(|chorus| &mut chorus.verse_structures)
    });
    let links = VerseLink::ALL.iter().copied().filter(|link| *link != own.verse_link);
    let links = links.map(|link| change_chorus(move |chorus| chorus.verse_link = link));
    parts.add(path(&[LINK_TO_VERSE]), links.collect());
    let choruses = SUBGENRES.iter().filter_map(|other| other.by_type.chorus.as_ref());
    let tunes = choruses.map(|chorus| chorus.pre_chorus_tune);
    let others = tunes.filter(|other| !is_the_same_tune(*other, own.pre_chorus_tune));
    let changes = others.map(|tune| change_chorus(move |chorus| chorus.pre_chorus_tune = tune));
    parts.add(path(&[PRE_CHORUS_TUNE]), changes.collect());
}

/// The riff, as other subgenres have it, and its kind and its player where there is one.
fn add_riff(parts: &mut PartList) {
    let riffs: Vec<Option<RiffStyle>> = SUBGENRES.iter().map(|style| style.riff).collect();
    parts.add_choice(path(&[RIFF]), &riffs, |style| &mut style.riff);
    let Some(riff) = parts.style.riff else {
        return;
    };
    let another = |riff: RiffStyle| change(move |style| style.riff = Some(riff));
    let kinds = RIFF_KINDS.into_iter().filter(|kind| *kind != riff.kind);
    let kinds = kinds.map(|kind| another(RiffStyle { kind, ..riff }));
    parts.add(path(&[RIFF, RIFF_KIND]), kinds.collect());
    let roles =
        parts.style.players.iter().map(|player| player.role).filter(|role| *role != riff.role);
    let roles = roles.map(|role| another(RiffStyle { role, ..riff }));
    parts.add(path(&[RIFF, RIFF_PLAYER]), roles.collect());
}
