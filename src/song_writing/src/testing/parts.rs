// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every part of a subgenre's declaration, each field and what stands inside it: here its frame, its forms and its
//! levels; the harmony, the tunes, the drums and the players each in a file of their own.

use llamatron_core::editing::word::ClosedSet;
use llamatron_math::constants::units::PAIR;

use super::band_parts::add_players;
use super::constants::{
    BETWEEN_WORDS, ENERGY, ENERGY_CURVES, ENTRY_ORDERS, FASTEST, FORMS, GRID, KEYS, KEY_CHANGE,
    PEAK, PRE_CHORUS_SHARE, SLOWEST, SONG_TYPES, SWING, TEMPO,
};
use super::drum_parts::add_drums;
use super::harmony_parts::add_harmony;
use super::part_list::{path, word_of, PartList, StylePart};
use super::tune_parts::add_tunes;
use crate::chart::SectionKind;
use crate::contrast::PreChorusShare;
use crate::energy::{SectionEnergy, LEAST_ENERGY, MOST_ENERGY};
use crate::form::Form;
use crate::last_chorus::LiftAllowed;
use crate::subgenre::Subgenre;

const PRE_CHORUS_SHARES: [Option<PreChorusShare>; 4] = [
    Some(PreChorusShare::Rare),
    Some(PreChorusShare::Sometimes),
    Some(PreChorusShare::Often),
    Some(PreChorusShare::Usual),
];
const LIFTS: [LiftAllowed; 2] = [LiftAllowed::Never, LiftAllowed::HalfTheSongs];

/// Every part of a subgenre's declaration but its names, each part after the one it stands inside.
pub fn style_parts(style: &'static Subgenre) -> Vec<StylePart> {
    let mut parts = PartList { style, parts: Vec::new() };
    add_frame(&mut parts);
    add_harmony(&mut parts);
    add_tunes(&mut parts);
    add_shape(&mut parts);
    add_levels(&mut parts);
    add_drums(&mut parts);
    add_players(&mut parts);
    parts.parts
}

/// A tempo just under another and one just over it.
fn beside(tempo: i64) -> [i64; PAIR] {
    [tempo - 1, tempo + 1]
}

/// The tempo, the keys, the types of song, the grid, the swing and the rise of the key.
fn add_frame(parts: &mut PartList) {
    let tempo = &parts.style.tempo;
    let (slowest, fastest) = (beside(tempo.slowest), beside(tempo.fastest));
    parts.add_choice(path(&[TEMPO, SLOWEST]), &slowest, |style| &mut style.tempo.slowest);
    parts.add_choice(path(&[TEMPO, FASTEST]), &fastest, |style| &mut style.tempo.fastest);
    parts.add_field_list(KEYS, |key: &&str| (*key).to_string(), |style| Some(&mut style.keys));
    parts.add_field_list(SONG_TYPES, word_of, |style| Some(&mut style.song_types));
    parts.add_choice(path(&[GRID]), ClosedSet::ALL, |style| &mut style.grid);
    parts.add_choice(path(&[SWING]), ClosedSet::ALL, |style| &mut style.swing);
    parts.add_choice(path(&[KEY_CHANGE]), &LIFTS, |style| &mut style.key_change);
}

/// The forms, how often a pre-chorus is added, the energy curves and the orders the players come in by.
fn add_shape(parts: &mut PartList) {
    if parts.style.by_type.pre_chorus_share.is_some() {
        let share = path(&[PRE_CHORUS_SHARE]);
        parts.add_choice(share, &PRE_CHORUS_SHARES, |style| &mut style.by_type.pre_chorus_share);
    }
    parts.add_field_list(ENERGY_CURVES, word_of, |style| Some(&mut style.energy_curves));
    parts.add_field_list(ENTRY_ORDERS, word_of, |style| Some(&mut style.entry_orders));
    parts.add_field_list(FORMS, form_name, |style| Some(&mut style.forms));
}

/// A form by its sections and their bars.
fn form_name(form: &Form) -> String {
    let sections = form.iter().map(|section| format!("{} {}", section.part.word(), section.bars));
    sections.collect::<Vec<String>>().join(BETWEEN_WORDS)
}

/// The level of each kind of section, and of the song's peak.
fn add_levels(parts: &mut PartList) {
    type Level = fn(&mut SectionEnergy) -> &mut i64;
    let levels: &[(&str, Level)] = &[
        (SectionKind::Intro.word(), |energy| &mut energy.intro),
        (SectionKind::Verse.word(), |energy| &mut energy.verse),
        (SectionKind::PreChorus.word(), |energy| &mut energy.pre_chorus),
        (SectionKind::Chorus.word(), |energy| &mut energy.chorus),
        (SectionKind::Bridge.word(), |energy| &mut energy.bridge),
        (SectionKind::Solo.word(), |energy| &mut energy.solo),
        (SectionKind::Ending.word(), |energy| &mut energy.ending),
        (PEAK, |energy| &mut energy.peak),
    ];
    let every: Vec<i64> = (LEAST_ENERGY..=MOST_ENERGY).collect();
    for &(name, level) in levels {
        parts.add_choice(path(&[ENERGY, name]), &every, move |style| level(&mut style.energy));
    }
}
