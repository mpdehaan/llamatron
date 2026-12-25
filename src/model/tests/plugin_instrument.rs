// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument that plays through a VST3 synth: a plugin that has loaded put on it, starting from the plugin's own
//! state; the state its plugin gives saved as one block shared by every copy (3957 A), only while it plays that plugin;
//! and a saved state read back from the file's text as the same bytes.

use std::sync::Arc;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::instrument::{
    Instrument, SavedPluginState, COMPONENT_STATE, CONTROLLER_STATE, PLUGIN, PLUGIN_CLASS,
    SOUND_ENGINE,
};

/// A plugin's name and its class's 32 hexadecimal digits, and another plugin's name.
const NAME: &str = "Test Synth";
const CLASS: &str = "00112233445566778899AABBCCDDEEFF";
const OTHER: &str = "Other Synth";
/// Blocks of a plugin's state: the first saved, one saved over it, and another plugin's.
const FIRST_COMPONENT: [u8; 3] = [1, 2, 3];
const FIRST_CONTROLLER: [u8; 1] = [4];
const NEWER_COMPONENT: [u8; 2] = [9, 9];
const OTHER_PLUGINS: [u8; 1] = [7];

/// An instrument on a plugin that has loaded, with a saved state of its own.
fn on_plugin() -> Instrument {
    let mut instrument = Instrument::off();
    assert!(instrument.use_plugin(NAME, CLASS).is_ok(), "the plugin is taken");
    instrument.save_plugin_state(&state_of(NAME, &FIRST_COMPONENT, &FIRST_CONTROLLER));
    instrument
}

/// The state a plugin, by its name, gives in two blocks.
fn state_of(plugin: &str, component: &[u8], controller: &[u8]) -> SavedPluginState {
    let (component, controller) = (Arc::from(component), Arc::from(controller));
    SavedPluginState { plugin: plugin.to_string(), component, controller }
}

/// A plugin put on an instrument plays through it by its name and class, from the plugin's own starting state.
#[test]
fn a_plugin_put_on_an_instrument_plays_from_its_own_starting_state() {
    let mut instrument = on_plugin();
    assert!(instrument.use_plugin(OTHER, CLASS).is_ok(), "the plugin is taken");
    assert_eq!(instrument.get(&SOUND_ENGINE), SoundEngine::Plugin);
    assert_eq!(instrument.own(&PLUGIN).as_deref(), Some(OTHER));
    assert_eq!(instrument.own(&PLUGIN_CLASS).as_deref(), Some(CLASS));
    assert_eq!(instrument.own(&COMPONENT_STATE), None, "the old plugin's state is let go");
    assert_eq!(instrument.own(&CONTROLLER_STATE), None);
}

/// A plugin's state is saved as the very block it gave, shared, while the instrument plays that plugin; another
/// plugin's state changes nothing.
#[test]
fn a_plugins_state_is_saved_shared_only_while_it_plays_that_plugin() {
    let mut instrument = on_plugin();
    let newer = state_of(NAME, &NEWER_COMPONENT, &[]);
    instrument.save_plugin_state(&newer);
    let saved = instrument.own(&COMPONENT_STATE);
    assert!(saved.is_some_and(|saved| Arc::ptr_eq(&saved, &newer.component)), "one block, shared");
    assert_eq!(instrument.own(&CONTROLLER_STATE), None, "an empty block is left out");
    let before = instrument.clone();
    instrument.save_plugin_state(&state_of(OTHER, &OTHER_PLUGINS, &OTHER_PLUGINS));
    assert_eq!(instrument, before, "another plugin's state is not saved");
}

/// A saved state is written in the file as text and read back as the same bytes.
#[test]
fn a_saved_state_reads_back_from_the_file_as_the_same_bytes() {
    let instrument = on_plugin();
    let read = Instrument::from_data(&instrument.to_data()).ok();
    let state = |instrument: &Instrument| {
        (instrument.own(&COMPONENT_STATE), instrument.own(&CONTROLLER_STATE))
    };
    assert_eq!(read.as_ref().map(state), Some(state(&instrument)));
}
