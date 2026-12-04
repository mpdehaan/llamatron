// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The mixers page: a tab for each of the song's submixers and one for its master, each with its Volume, its Character,
//! what plays into it and its effects.

#[cfg(test)]
mod tests;

use llamatron_backend::mixers::{MIXER_EFFECT_BLOCKS, SUBMIXERS};
use llamatron_backend::parts::synth::amp;
use llamatron_model::schema::tables::limits::MAX_PERCENT;
use llamatron_names::{fill, spec};
use llamatron_strings::{labels, marks, named, synths};

use crate::fields::field::Field;
use crate::fields::field_page::{Form, Node};
use crate::fields::gauges::gauge;
use crate::fields::tab_box::{Tab, TabBox};
use crate::keybindings::{KeyClass, MixersPage as Keys};
use crate::page_core::app::App;
use crate::page_core::page::{Identity, Named};
use crate::pages::set::instrument::mixer_ref::MixerRef;
use crate::pages::set::instrument::values::{sorted_by_name, type_choice};
use crate::pages::set::instrument::wiring::{Wiring, Write};
use crate::pages::set::instrument::InstrumentEditor;
use crate::playback::instrument_sound::Sound;
use crate::screen::themes::{self, Color};
use crate::widgets::controls::horizontal_gauge::{Growth, HorizontalGauge, GAUGE_CELLS};

/// How many of a submixer's instruments its Plays names before it counts the rest.
const PLAYS_NAMED: usize = 3;

#[derive(Clone)]
pub struct MixersPage;

impl MixersPage {
    fn tabs(app: &App) -> Vec<Tab> {
        let mut tabs: Vec<Tab> = (0..SUBMIXERS)
            .map(|index| mixer_tab(app, MixerRef::Submixer(index)))
            .collect();
        tabs.push(mixer_tab(app, MixerRef::Master));
        tabs
    }
}

/// A mixer's tab: its Volume, its Character and the Character's settings, what plays into it, and its effects' boxes.
fn mixer_tab(app: &App, mixer: MixerRef) -> Tab {
    let sound = mixer.sound(app);
    let mut wiring = Wiring::of_mixer(mixer);
    let mut top = vec![volume_field(&sound, &mut wiring)];
    if let MixerRef::Submixer(_) = mixer {
        top.push(mute_field(&sound, &mut wiring));
    }
    top.extend(character_fields(&sound, &mut wiring));
    let label = match mixer {
        MixerRef::Submixer(index) => {
            let number = index + 1;
            top.push(plays_field(app, number));
            named(synths::MSG_MIXER_TAB, &[(fill::NUMBER, number.into())])
        }
        MixerRef::Master => synths::MSG_MASTER_TAB.to_string(),
    };
    let blocks = MIXER_EFFECT_BLOCKS;
    let columns = InstrumentEditor::effect_columns(&sound, &mut wiring, blocks);
    let mut tab = Tab::new(&label, columns);
    tab.top = top;
    tab
}

/// The mixer's Volume, from silent to as loud as what reaches it.
fn volume_field(sound: &Sound, wiring: &mut Wiring) -> Field {
    let volume = HorizontalGauge {
        number: sound.value(spec::VOLUME).as_i64().unwrap_or(MAX_PERCENT),
        lowest: 0,
        highest: MAX_PERCENT,
        cells: GAUGE_CELLS,
        unit: synths::MSG_SOUND_PERCENT_SHOWN,
        growth: Growth::Even,
        divisor: 1,
    };
    wiring.connected(
        Write::Sound(spec::VOLUME),
        gauge(synths::MSG_VOLUME_LABEL, &volume),
    )
}

/// A submixer's Mute, which silences everything that plays into it; off by default.
fn mute_field(sound: &Sound, wiring: &mut Wiring) -> Field {
    let muted = sound.value(spec::MUTE).is_true();
    wiring.connected(
        Write::Sound(spec::MUTE),
        Field::toggle(labels::MSG_MUTE_LABEL, muted),
    )
}

/// The Character, an Amp type held open over everything the mixer plays, and those of its settings that act on it.
fn character_fields(sound: &Sound, wiring: &mut Wiring) -> Vec<Field> {
    let kind = sound.part_type(spec::AMP);
    let types = sorted_by_name(amp::character_types());
    let mut fields = vec![wiring.connected(
        Write::PartType(spec::AMP),
        type_choice(synths::MSG_CHARACTER_LABEL, types, &kind),
    )];
    for setting in amp::held_open_settings(&kind) {
        fields.extend(InstrumentEditor::part_fields(
            setting,
            sound,
            spec::AMP,
            wiring,
        ));
    }
    fields
}

/// What plays into a submixer, counted from 1: its instruments by their tracks' names, the first few named and the
/// rest counted.
fn plays_field(app: &App, submixer: usize) -> Field {
    let tracks = app.document.song().tracks_in_submixer(submixer as i64);
    let named_tracks = tracks[..tracks.len().min(PLAYS_NAMED)].join(synths::MSG_PLAYS_SEPARATOR);
    let shown = match tracks.len() {
        0 => marks::MSG_NONE_SHOWN.to_string(),
        count if count <= PLAYS_NAMED => named_tracks,
        count => named(
            synths::MSG_PLAYS_MORE,
            &[
                (fill::NAMES, named_tracks.as_str().into()),
                (fill::COUNT, (count - PLAYS_NAMED).into()),
            ],
        ),
    };
    Field::fixed(synths::MSG_PLAYS_LABEL, &shown)
}

impl Named for MixersPage {
    fn name(&self) -> &'static str {
        "MixersPage"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Identity for MixersPage {
    fn crumbs(&self, _app: &App) -> Vec<String> {
        vec![labels::Crumb::MIXERS.to_string()]
    }

    fn theme(&self) -> Option<Color> {
        Some(themes::MIXERS)
    }
}

impl Form for MixersPage {
    fn form(&self, app: &App) -> Vec<Node> {
        vec![Node::TabBox(TabBox {
            label: labels::MSG_TABS_LABEL.to_string(),
            tabs: MixersPage::tabs(app),
        })]
    }
}
