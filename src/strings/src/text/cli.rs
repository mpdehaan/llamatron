// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


pub const MSG_CLI_WROTE: &str = "wrote {target} output for song ({song}) to {path}";
pub const MSG_CLI_WOULD_CHANGE: &str = "would change {change}";
pub const MSG_CLI_CHANGED: &str = "changed {change}";
pub const MSG_CLI_USAGE: &str = "usage: llamatron [SET] [--to ableton|midi|stems|cliptree|gm|wav] [--song NAME] [--out DIRECTORY] [--replace] [--force] [--template LIVE_SET]\n       llamatron SET [--autoplay] [--autoplay-quit-when-finished] [--visualizer MODE] [--details] [--max-seconds SECONDS] [--launch-for-recording] [--interactive] [--midi-port TEXT [--track-assign CHANNELS] [--list-routes]] [--sound-output NAME]\n       llamatron --list-midi-ports | --list-visualizers";
pub const ERR_CLI_NO_SONG: &str = "no song called ({name}) in {path}";
pub const ERR_CLI_UNKNOWN_KIND: &str = "unknown export ({kind}), expected one of: {kinds}";
pub const ERR_CLI_NEEDS_A_SET: &str = "--to needs a set file to read";
pub const ERR_CLI_UNKNOWN_OPTION: &str = "unknown option ({option})";
pub const ERR_CLI_NOT_WITH_TO: &str = "{options} does not work with --to, which exports instead of opening the tracker";
pub const ERR_CLI_ONLY_WITH_TO: &str = "{options} only works with --to";
pub const ERR_CLI_LAUNCH_NEEDS_SET: &str = "the launch options need a set file to play";
pub const ERR_CLI_UNKNOWN_VISUALIZER: &str = "unknown visualizer ({mode}), expected one of: {modes}";
pub const ERR_CLI_NEEDS_SECONDS: &str = "--max-seconds needs a number of seconds, got {value}";
pub const MSG_CLI_PROBLEM: &str = "llamatron: {problem}";
pub const MSG_CLI_VISUALIZER_LINE: &str = "{mode}\t{name}";
pub const MSG_CLI_PORT_FOUND: &str = "MIDI goes out of ({device})";
pub const MSG_CLI_TRACK_ROUTED: &str = "  track ({track}) plays through (RECORDER {number}) on channel {number}";
pub const MSG_CLI_TRACK_KEPT: &str = "  track ({track}) keeps its own instrument ({device})";
pub const MSG_CLI_TRACK_SILENT: &str = "  track ({track}) has no instrument and stays silent";
pub const MSG_WAV_EXPORT_USAGE: &str = "usage: wav_export SET OUT.wav";
