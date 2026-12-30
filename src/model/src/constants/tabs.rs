// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tabs of the set's objects' pages, each named once: the tabs the objects place their own settings on, the
//! generators' tabs, the tabs that are lists, the tabs that draw a pattern, a track's page's two sides, and Help's
//! tabs; each tab drawn with an icon declares it here.

use llamatron_core::editing::icon::Icon;
use llamatron_core::editing::tab_name::TabName;
use llamatron_strings::labels;
use llamatron_strings::text::window::{
    MSG_WINDOW_HELP_ABOUT, MSG_WINDOW_HELP_KEYS, MSG_WINDOW_KIT_TAB, MSG_WINDOW_ROLL_TAB,
};

use crate::objects::generators::{accompaniment, arp, chords, phrasing, timing};

/// A scene's and a clip's first tab.
pub const SETTINGS: TabName =
    TabName::new("settings", labels::MSG_SETTINGS_TAB).with_icon(Icon::Wrench);
pub const TRACK_SETTINGS: TabName =
    TabName::new("track_settings", labels::MSG_TRACK_SETTINGS_TAB).with_icon(Icon::Wrench);
pub const CC_LANES: TabName =
    TabName::new("cc_lanes", labels::MSG_CC_LANES_TAB).with_icon(Icon::ChartLine);
/// The one tab of a scene's and a clip's window Fades.
pub const FADES: TabName = TabName::new("fades", labels::MSG_FADES_TAB).with_icon(Icon::Volume);
pub const RESET_DRAWS: TabName =
    TabName::new("reset_draws", labels::MSG_RESET_DRAWS_TAB).with_icon(Icon::RotateLeft);
pub const SET_INFO: TabName =
    TabName::new("set_info", labels::MSG_SET_INFO_TAB).with_icon(Icon::FolderOpen);
pub const SET_DEFAULTS: TabName =
    TabName::new("set_defaults", labels::MSG_SET_DEFAULTS_TAB).with_icon(Icon::Wrench);
pub const SONG_INFO: TabName =
    TabName::new("song_info", labels::MSG_SONG_INFO_TAB).with_icon(Icon::Music);
pub const SONG_SETTINGS: TabName =
    TabName::new("song_settings", labels::MSG_SONG_SETTINGS_TAB).with_icon(Icon::Wrench);
pub const AUDIO: TabName = TabName::new("audio", labels::MSG_AUDIO_TAB).with_icon(Icon::Volume);
pub const MIDI_INPUT: TabName =
    TabName::new("midi_input", labels::MSG_MIDI_TAB).with_icon(Icon::MidiPort);
pub const DETAILS: TabName =
    TabName::new("details", labels::MSG_DETAILS_TAB).with_icon(Icon::Wrench);

/// The tab of what makes an instrument's sound where the built-in synth does not, each called by its engine.
pub const FLUIDSYNTH: TabName = TabName::new("fluidsynth", labels::MSG_FLUIDSYNTH_ENGINE_HEADING);
pub const PLUGIN: TabName = TabName::new("plugin", labels::MSG_PLUGIN_LABEL);
pub const MIDI: TabName = TabName::new("midi", labels::MSG_MIDI_ENGINE);
pub const OTHER_TRACK: TabName =
    TabName::new("other_track", labels::MSG_OTHER_TRACK_ENGINE_HEADING);

/// Each kind of generator's tab.
pub const ACCOMPANIMENT: TabName =
    TabName::new("accompaniment", accompaniment::MSG_TAB_LABEL).with_icon(Icon::Guitar);
pub const ARP: TabName = TabName::new("arp", arp::MSG_TAB_LABEL).with_icon(Icon::TrendUp);
pub const CHORDS: TabName = TabName::new("chords", chords::MSG_TAB_LABEL).with_icon(Icon::Layers);
pub const PHRASING: TabName =
    TabName::new("phrasing", phrasing::MSG_TAB_LABEL).with_icon(Icon::Paragraph);
pub const TIMING: TabName = TabName::new("timing", timing::MSG_TAB_LABEL).with_icon(Icon::Clock);

/// The tab of a pattern's page that draws it, before its own Details: a kit's, and any other pattern's.
pub const KIT: TabName = TabName::new("kit", MSG_WINDOW_KIT_TAB).with_icon(Icon::Steelpan);
pub const ROLL: TabName = TabName::new("roll", MSG_WINDOW_ROLL_TAB).with_icon(Icon::Keyboard);

/// The tabs of the window of a note, in their order.
pub const NOTE_CHORD: TabName =
    TabName::new("note_chord", labels::MSG_CHORD_SECTION_NAME).with_icon(Icon::Layers);
pub const NOTE_VELOCITY: TabName =
    TabName::new("note_velocity", labels::MSG_VELOCITY_SECTION_NAME).with_icon(Icon::Gauge);
pub const NOTE_TIMING: TabName =
    TabName::new("note_timing", labels::MSG_TIMING_SECTION_NAME).with_icon(Icon::Clock);
pub const NOTE_KEYSWITCH: TabName =
    TabName::new("note_keyswitch", labels::MSG_KEYSWITCH_SECTION_NAME).with_icon(Icon::Key);
pub const NOTE_CCS: TabName =
    TabName::new("note_ccs", labels::MSG_CCS_SECTION_NAME).with_icon(Icon::ChartLine);
pub const NOTE_DRAWS: TabName =
    TabName::new("note_draws", labels::MSG_DRAWS_SECTION_NAME).with_icon(Icon::Dice);
pub const NOTE_ADVANCED: TabName =
    TabName::new("note_advanced", labels::MSG_ADVANCED_SECTION_NAME).with_icon(Icon::Hand);

/// The one tab a scale's page places its settings on, and the one a draw's does.
pub const SCALE: TabName = TabName::new("scale", labels::PageName::SCALE);
pub const DRAW: TabName = TabName::new("draw", labels::PageName::DRAW);

/// Help's two tabs: the keys list and About.
pub const HELP_KEYS: TabName = TabName::new("help_keys", MSG_WINDOW_HELP_KEYS);
pub const ABOUT: TabName = TabName::new("about", MSG_WINDOW_HELP_ABOUT);
