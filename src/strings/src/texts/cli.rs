// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


pub const MSG_CLI_WROTE: &str = "wrote {target} output for song ({song}) to {path}";
pub const MSG_HELP_DESCRIPTION: &str = "Open the tracker, or with --to, turn the songs of a set file into Ableton Live sets or MIDI files.";
pub const MSG_HELP_SET: &str = "the set file to open, or to read with --to";
pub const MSG_HELP_TO: &str = "write the songs instead of opening the tracker, each as an Ableton Live set (ableton, the default), one MIDI file of every track (midi), a MIDI file per track (stems), a MIDI file per clip (cliptree) or one General MIDI file, each track on its own channel with its instrument's sound (gm)";
pub const MSG_HELP_SONG: &str = "write only this song of the set (default: every song)";
pub const MSG_HELP_OUT: &str = "the directory to write to, as files named <set>_<song> (default: beside the set)";
pub const MSG_HELP_TEMPLATE: &str = "the Live set to build from (default: the one installed with llamatron)";
pub const MSG_HELP_REPLACE: &str = "replace each song's earlier output, so you can regenerate and listen";
pub const MSG_HELP_WIZARD: &str = "make a song from a song file, the song wizard's choices written down, write its set to --out or beside the song file, and open it; --seed gives the seed in place of the file's";
pub const MSG_HELP_BATCH: &str = "with --wizard, write the set and stop, without opening it";
pub const MSG_CLI_MADE_SONG: &str = "made the song and wrote its set to {path}";
pub const MSG_HELP_SEED: &str = "with --wizard, the seed of the song wizard's choices in place of the file's, which makes another song";
pub const MSG_HELP_FORCE: &str = "export a set that holds values that cannot be used, with each one changed to the nearest allowed value; the set file is not changed";
pub const MSG_HELP_AUTOPLAY: &str = "open on Arrange and play the song from the top, as Space on the corner does; the set needs instruments on its tracks";
pub const MSG_HELP_AUTOPLAY_QUIT: &str = "as --autoplay, and quit once the song has ended";
pub const MSG_HELP_FOR_RECORDING: &str = "open on the splash, leave the save mark off the header, and refuse a song that would wait on a looping clip forever, for the demo recorder (development/scripts/record_demo.py)";
pub const MSG_HELP_MAX_SECONDS: &str = "quit after this many seconds whatever is playing, which the demo recorder passes as its time limit";
pub const MSG_HELP_BATCH_VIDEO: &str = "record a batch video: the title on black, Arrange with READY, then the clips and the visualizer --visualizer names by turns, every ten seconds, filling a frame whose pulse changes at each scene, fading to black at the end; needs --visualizer";
pub const MSG_HELP_NO_ALTERNATE: &str = "with --batch-video, show the visualizer alone in the frame rather than alternating it with the clips";
pub const MSG_HELP_VISUALIZER: &str = "open Arrange playing the song with this visualizer mode over the clips, as the demo recorder and development/scripts/preview_visualizer.sh do";
pub const MSG_CLI_WOULD_CHANGE: &str = "would change {change}";
pub const MSG_CLI_CHANGED: &str = "changed {change}";
pub const MSG_CLI_USAGE: &str = "usage: llamatron [SET] [--to ableton|midi|stems|cliptree|gm|wav] [--song NAME] [--out DIRECTORY] [--replace] [--force] [--template LIVE_SET]\n       llamatron SET [--autoplay] [--autoplay-quit-when-finished] [--visualizer MODE] [--details] [--max-seconds SECONDS] [--launch-for-recording] [--interactive]";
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
pub const MSG_WAV_EXPORT_USAGE: &str = "usage: wav_export SET OUT.wav";
pub const MSG_TOUR_STOP_DIFFERS: &str = "stop {stop}: dirty {dirty}, differs from clean in {places}";
