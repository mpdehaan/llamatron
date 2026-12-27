// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names and numbers of VST3 that the program hosting a plugin uses.

/// The functions a VST3 bundle exports on macOS.
pub(crate) const BUNDLE_ENTRY: &str = "bundleEntry";
pub(crate) const BUNDLE_EXIT: &str = "bundleExit";
pub(crate) const GET_PLUGIN_FACTORY: &str = "GetPluginFactory";
/// What separates a class's sub-categories in its factory's info.
pub(crate) const SUB_CATEGORY_SEPARATOR: char = '|';
/// The yes-or-no answers macOS's calls are given: an event waited for is taken off the queue; a window's drawing is not
/// put off; a window is not released when closed, since its owner releases it.
pub(crate) const TAKES_EVENT: bool = true;
pub(crate) const PUTS_OFF_DRAWING: bool = false;
pub(crate) const RELEASED_WHEN_CLOSED: bool = false;
/// How long the main thread waits for a window's event before it looks for the backend's commands again.
pub(crate) const EVENT_WAIT_SECONDS: f64 = 0.01;
/// The name the host gives a plugin that asks.
pub(crate) const HOST_NAME: &str = "llamatron";
/// The most note events, parameters changed and points of one parameter in a span: its messages, and a note off for
/// every note that all notes off ends.
pub(crate) const MOST_NOTE_EVENTS: usize = llamatron_plugin_host::shared_block::MOST_SPAN_EVENTS
    + llamatron_midi::CHANNELS * llamatron_midi::NOTE_NUMBERS;
pub(crate) const MOST_PARAMETER_QUEUES: usize = MOST_EDITS_A_SPAN + 64;
pub(crate) const MOST_POINTS: usize = 64;
/// The most parameters edited in the plugin's window whose values one span passes on, and the most parameters that may
/// be edited there while it is loaded.
pub(crate) const MOST_EDITS_A_SPAN: usize = 64;
pub(crate) const MOST_EDITED_PARAMETERS: usize = 8192;
/// MIDI's channels, and the controllers a plugin may map: MIDI's 128, then VST3's channel pressure and pitch bend.
pub(crate) const MIDI_CHANNELS: i16 = llamatron_midi::CHANNELS as i16;
pub(crate) const MAPPED_CONTROLLERS: usize = 130;
/// A pitch bend's high byte is seven bits up, and its top value.
pub(crate) const SEVEN_BITS: u16 = 7;
pub(crate) const PITCH_BEND_TOP: u16 = 16_383;
