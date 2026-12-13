// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The mixers page: a tab for each of the song's submixers and one for its master, each with its Volume, its Character,
//! what plays into it and its effects.

#[cfg(test)]
mod tests;

use llamatron_session::playback::instrument_sound::Sound;
use llamatron_strings::synths;
use llamatron_synthesis::mixers::{MixerPlace, CHARACTER, MUTE, SUBMIXERS, VOLUME};

use crate::fields::field::Field;
use crate::fields::field_builder::{setting_field, TargetContext};
use crate::fields::field_page::{FieldPageContent, Node};
use crate::fields::tab_box::{FieldTab, TabBox};
use crate::keybindings::{KeyClass, MixersPage as Keys};
use crate::page_core::page::{HasKeyClass, Identity};
use crate::pages::set::instrument::wiring::Wiring;
use crate::pages::set::instrument::InstrumentEditor;
use crate::prelude::*;
use crate::screen::themes::{self, Color};

/// How many of a submixer's instruments its Plays names before it counts the rest.
const PLAYS_NAMED: usize = 3;

#[derive(Clone)]
pub(crate) struct MixersPage;

impl MixersPage {
    fn tabs(app: &App) -> Vec<FieldTab> {
        let mut tabs: Vec<FieldTab> =
            (0..SUBMIXERS).map(|index| mixer_tab(app, MixerPlace::Submixer(index))).collect();
        tabs.push(mixer_tab(app, MixerPlace::Master));
        tabs
    }
}

/// A mixer's tab: its Volume, a submixer's Mute, its Character and the Character's settings that act on it, what plays
/// into it, and its effects' boxes.
fn mixer_tab(app: &App, mixer: MixerPlace) -> FieldTab {
    let context = TargetContext { app, target: &mixer };
    let mut top = vec![setting_field(VOLUME.id(), &context)];
    if let MixerPlace::Submixer(_) = mixer {
        top.push(setting_field(MUTE.id(), &context));
    }
    top.push(setting_field(CHARACTER.id(), &context));
    top.extend(InstrumentEditor::held_open_fields(app, mixer));
    let label = match mixer {
        MixerPlace::Submixer(index) => {
            let number = index + 1;
            top.push(plays_field(app, number));
            named(synths::MSG_MIXER_TAB, &[(fill::NUMBER, number.into())])
        }
        MixerPlace::Master => synths::MSG_MASTER_TAB.to_string(),
    };
    let sound = Sound::of_synth(app.session.document.song().mixer(mixer).sound());
    let columns =
        InstrumentEditor::mixer_effect_columns(app, mixer, &sound, &mut Wiring::of_mixer());
    let mut tab = FieldTab::new(&label, columns);
    tab.top = top;
    tab
}

/// What plays into a submixer, counted from 1: its instruments by their tracks' names, the first few named and the
/// rest counted.
fn plays_field(app: &App, submixer: usize) -> Field {
    let tracks = app.session.document.song().tracks_in_submixer(submixer as i64);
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

impl HasKeyClass for MixersPage {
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

impl FieldPageContent for MixersPage {
    fn form(&self, app: &App) -> Vec<Node> {
        vec![Node::TabBox(TabBox {
            label: labels::MSG_TABS_LABEL.to_string(),
            tabs: MixersPage::tabs(app),
        })]
    }
}
