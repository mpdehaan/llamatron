// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Real-time playback: a song rendered and laid out as timed MIDI
//! events, launched scene by scene and clip by clip by the player, and sent on time by llamatron-backend, the daemon that
//! holds the MIDI ports, the built-in synths and FluidSynth.

pub mod backend;
pub(crate) mod clip_notes;
pub(crate) mod device_routes;
pub mod heard_inputs;
pub(crate) mod key_moves;
pub(crate) mod key_strokes;
pub mod keyboard;
pub mod keys;
pub(crate) mod latency_measurement;
pub(crate) mod output_meter;
pub(crate) mod play_seeds;
pub mod player;
pub mod preview;
pub(crate) mod relay;
pub(crate) mod scene_round;
pub mod score;
#[cfg(feature = "testing")]
pub(crate) mod sent_events;
pub mod sound_devices;
pub mod sound_output;
#[cfg(feature = "testing")]
pub mod test_clock;
pub mod timeline;
pub mod transport;
