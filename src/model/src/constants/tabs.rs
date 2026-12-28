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
    MSG_WINDOW_GRID_TAB, MSG_WINDOW_HELP_ABOUT, MSG_WINDOW_HELP_KEYS, MSG_WINDOW_KIT_TAB,
    MSG_WINDOW_ROLL_TAB,
};

use crate::objects::generators::{
    accompaniment, arp, chords, hocket, musician, phrasing, shapes, timing,
};

/// A scene's and a clip's first tab.
pub const SETTINGS: TabName =
    TabName::new("settings", labels::MSG_SETTINGS_TAB).with_icon(Icon::Wrench);
pub const TRACK_SETTINGS: TabName =
    TabName::new("track_settings", labels::MSG_TRACK_SETTINGS_TAB).with_icon(Icon::Wrench);
pub const CC_LANES: TabName =
    TabName::new("cc_lanes", labels::MSG_CC_LANES_TAB).with_icon(Icon::ChartLine);
pub const VELOCITY_RAMPS: TabName =
    TabName::new("velocity_ramps", labels::MSG_VELOCITY_RAMPS_TAB).with_icon(Icon::Gauge);
pub const FADES: TabName = TabName::new("fades", labels::MSG_FADES_TAB).with_icon(Icon::Volume);
pub const TEMPO_RAMPS: TabName =
    TabName::new("tempo_ramps", labels::MSG_TEMPO_RAMPS_TAB).with_icon(Icon::SimpleGauge);
pub const SHAPES: TabName = TabName::new("shapes", labels::MSG_SHAPES_TAB).with_icon(Icon::Curve);
pub const RESET_DRAWS: TabName =
    TabName::new("reset_draws", labels::MSG_RESET_DRAWS_TAB).with_icon(Icon::RotateLeft);
pub const SONG: TabName = TabName::new("song", labels::MSG_SONG_TAB).with_icon(Icon::Music);
pub const SET: TabName = TabName::new("set", labels::MSG_SET_TAB).with_icon(Icon::FolderOpen);
pub const GLOBAL: TabName = TabName::new("global", labels::MSG_GLOBAL_TAB).with_icon(Icon::Globe);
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
pub const HOCKET: TabName = TabName::new("hocket", hocket::MSG_LABEL).with_icon(Icon::PeopleArrows);
pub const MUSICIAN: TabName =
    TabName::new("musician", musician::MSG_TAB_LABEL).with_icon(Icon::Person);
pub const PHRASING: TabName =
    TabName::new("phrasing", phrasing::MSG_TAB_LABEL).with_icon(Icon::Paragraph);
pub const SHAPES_GENERATOR: TabName =
    TabName::new("shapes_generator", shapes::MSG_LABEL).with_icon(Icon::Curve);
pub const TIMING: TabName = TabName::new("timing", timing::MSG_TAB_LABEL).with_icon(Icon::Clock);

/// The tab that is a list: a track's, a scene's and a clip's More Generators.
pub const MORE_GENERATORS: TabName =
    TabName::new("more_generators", labels::MSG_USER_TAB).with_icon(Icon::Ellipsis);

/// The tabs of a pattern's page that draw it, before its own Details.
pub const KIT: TabName = TabName::new("kit", MSG_WINDOW_KIT_TAB).with_icon(Icon::Steelpan);
pub const ROLL: TabName = TabName::new("roll", MSG_WINDOW_ROLL_TAB).with_icon(Icon::Keyboard);
pub const GRID: TabName = TabName::new("grid", MSG_WINDOW_GRID_TAB).with_icon(Icon::Grid);

/// The one tab a scale's page places its settings on, and the one a draw's does.
pub const SCALE: TabName = TabName::new("scale", labels::PageName::SCALE);
pub const DRAW: TabName = TabName::new("draw", labels::PageName::DRAW);

/// Help's two tabs: the keys list and About.
pub const HELP_KEYS: TabName = TabName::new("help_keys", MSG_WINDOW_HELP_KEYS);
pub const ABOUT: TabName = TabName::new("about", MSG_WINDOW_HELP_ABOUT);
