// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


pub static MSG_DRUM_NAMES: &[(i64, &str)] = &[(35, "acoustic kick"), (36, "kick"), (37, "side stick"), (38, "snare"), (39, "clap"), (40, "electric snare"), (41, "low floor tom"), (42, "closed hat"), (43, "high floor tom"), (44, "pedal hat"), (45, "low tom"), (46, "open hat"), (47, "low mid tom"), (48, "high mid tom"), (49, "crash"), (50, "high tom"), (51, "ride"), (52, "china"), (53, "ride bell"), (54, "tambourine"), (55, "splash"), (56, "cowbell"), (57, "second crash"), (58, "vibraslap"), (59, "second ride"), (60, "high bongo"), (61, "low bongo"), (62, "muted high conga"), (63, "open high conga"), (64, "low conga"), (65, "high timbale"), (66, "low timbale"), (67, "high agogo"), (68, "low agogo"), (69, "cabasa"), (70, "maracas"), (71, "short whistle"), (72, "long whistle"), (73, "short guiro"), (74, "long guiro"), (75, "claves"), (76, "high wood block"), (77, "low wood block"), (78, "muted cuica"), (79, "open cuica"), (80, "muted triangle"), (81, "open triangle")];
pub const MSG_WARN_MOVED: &str = "{count} notes were moved to the nearest step.";
pub const MSG_WARN_SWUNG: &str = "{count} notes were moved to the nearest step. They sit a little off the steps, as a swing, a groove or a live performance plays them, and the import makes no groove yet.";
pub const MSG_WARN_GLIDED: &str = "{count} notes slurred into the next note have Glide, which runs each one on into the next as a monosynth slides, a little more or less than the file holds it.";
pub const MSG_WARN_LENGTHS_CHANGED: &str = "{count} notes are held for whole steps, being longer than a gate can be.";
pub const MSG_WARN_TOO_LOW: &str = "{count} notes were left out, too low to write as a degree.";
pub const MSG_WARN_TEMPOS_MOVED: &str = "{count} tempo changes were moved to where a scene could start.";
pub const MSG_WARN_UNENDED: &str = "{count} notes the file never ended are held to the end of their track.";
pub const MSG_WARN_SILENT: &str = "{count} melodic tracks have their Engine set to Off, since FluidSynth plays at most {most}.";
pub const MSG_WARN_LEFT_OUT:&str = "{count} pitch bend and aftertouch messages were left out, which llamatron cannot send.";
pub const MSG_WARN_CONTROLS_LEFT_OUT: &str = "{count} CC messages were left out, of CC {numbers}, since a track has four CC lanes.";
pub const MSG_WARN_CONTROLS_NO_NOTES: &str = "{count} CC messages were left out, sent on a channel that plays no notes.";
pub const MSG_WARN_CONTROLS_OFF: &str = "{count} CC messages were left out, with Import CCs off.";
pub const MSG_WARN_CONTROLS_MOVED: &str = "{count} CC messages fell between steps, and are sent on a step or lost to a later one.";
pub const MSG_IMPORT_TITLE: &str = "Import MIDI file";
pub const MSG_IMPORT_FOUND: &str = "found: {tracks} tracks, {bars} bars, {time_signature}, {tempo} BPM, {keys}";
pub const MSG_IMPORT_KEYS_JOIN: &str = " then ";
pub const MSG_IMPORT_MORE_KEYS: &str = "{first} then {count} more keys";
pub const MSG_IMPORT_MAKES: &str = "makes {tracks} tracks, {patterns} patterns, {scenes} scenes";
pub const MSG_IMPORT_MAKES_LONG: &str = "makes {tracks} tracks, {patterns} patterns ({long} longer than {longest} steps), {scenes} scenes";
pub const MSG_IMPORT_SHARED: &str = "{count} patterns the set has already";
pub const MSG_IMPORT_SONG_NAME: &str = "Song name";
pub const MSG_IMPORT_LONGEST: &str = "Longest pattern";
pub const MSG_IMPORT_UNIQUE_NAMES: &str = "Use unique names";
pub const MSG_IMPORT_CHORDS: &str = "Chords";
pub const MSG_IMPORT_CONTROLS: &str = "Import CCs";
pub const MSG_IMPORT_STEP_SIZE: &str = "Step size";
pub const MSG_IMPORT_STEPS: &str = "{count} steps";
pub const MSG_IMPORT_AS_CHORDS: &str = "as chords";
pub const MSG_IMPORT_AS_TRACKS: &str = "as extra tracks";
pub const MSG_IMPORT_AUTO_STEP: &str = "auto ({size})";
pub static MSG_IMPORT_BUTTONS: &[&str] = &["Import", "CANCEL"];
pub const MSG_IMPORT_SONG_PROMPT: &str = "Song name";
pub const MSG_IMPORTED_TITLE: &str = "Import complete";
pub const MSG_IMPORTED_SONG: &str = "Song imported as ({name}), with {tracks} tracks, {patterns} new patterns and {scenes} scenes.";
pub const MSG_IMPORTED_WARNINGS: &str = "It gave these warnings:";
pub const MSG_IMPORTED_BUTTON: &str = "OK";
pub const MSG_IMPORTED: &str = "imported song ({name}): {tracks} tracks, {patterns} patterns, {scenes} scenes";
pub const MSG_IMPORTED_TRACK_NAME: &str = "track {number}";
pub const MSG_IMPORTED_PERCUSSION_NAME: &str = "perc {number}";
pub const MSG_IMPORTED_TREBLE_NAME: &str = "{name} treble";
pub const MSG_IMPORTED_BASS_NAME: &str = "{name} bass";
pub const MSG_IMPORTED_SCENE_BAR: &str = "bar {first}";
pub const MSG_IMPORTED_SCENE_BARS: &str = "bars {first}-{last}";
