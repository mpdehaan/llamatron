// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.

pub const MSG_NO_SCALE: &str = "no scale";
pub const MSG_CHORD_NOT_RECOGNIZED: &str = "chord not recognized";
pub const MSG_PATTERN_AT_MOST_STEPS: &str = "pattern is at its most steps ({steps})";
pub const MSG_QUIT_WITHOUT_SAVING_TITLE: &str = "Quit without saving?";
pub const MSG_DELETE_SCENE_QUESTION: &str = "Delete scene ({name})?";
pub const MSG_DELETE_TRACK_QUESTION: &str = "Delete track ({name})?";
pub const MSG_GRABBERS_STOP: &str = "{count} clip(s) that grab from it will stop grabbing.";
pub const MSG_PATTERN_FOR_CLIP_TITLE: &str = "Pattern for this clip";
pub const MSG_NEW_PATTERN_CHOICE: &str = "(new pattern)";
pub const MSG_PASTED_WITHOUT_GRAB: &str =
    "pasted without its grab from {track}, which would go round in a circle here";
pub const MSG_SCENE_SCALE_TITLE: &str = "Scene scale";
pub const MSG_CLIP_SCALE_TITLE: &str = "Clip scale";
pub const MSG_CONVERTED: &str = "converted from an older format";
pub const MSG_USE_SCENE: &str = "scene {number} ({name})";
pub const MSG_USE_SONG_SCENE: &str = "song {song}, {scene}";
pub const MSG_USE_SONG_SCENE_TRACK: &str = "song {song}, {scene}, track {track}";
pub const MSG_USE_SONG: &str = "song {name}";
pub const MSG_USE_SONG_TRACK: &str = "song {song}, track {track}";
pub const MSG_FRACTURE_TITLE: &str = "Uniqueify patterns in indicated clips ({count})?";
pub const MSG_FRACTURED: &str = "fractured: {count} patterns copied";
pub const MSG_NOTHING_TO_FRACTURE: &str = "every clip already has its own pattern";
pub const MSG_ADD_GENERATOR_TITLE: &str = "Add a generator";
pub const MSG_DELETE_QUESTION: &str = "Delete {what}?";
pub const MSG_RESET_QUESTION: &str = "Reset {what}?";
pub const MSG_USED_IN: &str = "Used in {uses}";
pub const MSG_DELETE_GROUP_QUESTION: &str = "DELETE Pattern Group ({name})?";
pub static MSG_GROUP_USED_IN_CLIPS: &[&str] =
    &["Warning: patterns are used in {count} clip", "Warning: patterns are used in {count} clips"];
pub const MSG_ALSO_DELETES_CLIPS: &str = "This also deletes its {count} clip(s).";
pub const MSG_SONG_SCALE_TITLE: &str = "Song scale";
pub const MSG_UNSAVED_TITLE: &str = "Continue without saving?";
pub const MSG_UNSAVED_CONTINUE: &str = "This set has unsaved changes, which will be lost.";
pub const MSG_STARTED_NEW: &str = "started a new set";
pub const MSG_SAVED: &str = "saved {path}";
pub const MSG_FILE_UNCHANGED: &str = "no changes to save: {path} is up to date";
pub const MSG_EXPORTED: &str = "exported {kind} to {path}";
pub const MSG_EXPORT_CANCELLED: &str = "export cancelled";
/// The title of the dialog of an export under way, and the line over its bar: what the export does, how much of its
/// sound is made, and how much there is.
pub const MSG_EXPORT_TITLE: &str = "Export {kind}";
pub const MSG_EXPORT_LINE: &str = "{action}  {clock} / {length}";
/// What an export that plays the song in the program does, and one that records MIDI devices, by their names.
pub const MSG_EXPORTING: &str = "Exporting";
pub const MSG_RECORDING_DEVICES: &str = "Recording {names}";
pub const MSG_OVERWRITE_FILE_TITLE: &str = "Overwrite the file?";
pub const MSG_FILE_IS_THERE: &str = "{path} is there already.";
pub const MSG_FILE_CHANGED_ELSEWHERE_TITLE: &str = "Write over the changed file?";
pub const MSG_FILE_CHANGED_ELSEWHERE_QUESTION: &str =
    "{path} has changed since it was opened or saved here.";
pub const MSG_PROTECTED_TITLE: &str = "Protected set";
pub const MSG_PROTECTED_EXPLAINED: &str =
    "{path} is protected, so it is not written over. Protected on the Set tab turns that off.";
pub const MSG_PROTECTED_SAVE_COPY_QUESTION: &str = "Save a copy under another name?";
pub const MSG_PROTECTED_CHOOSE_ANOTHER_NAME: &str = "Choose another name for the copy.";
pub const MSG_RENAME_SONG_PROMPT: &str = "Rename song ({name})";
pub const MSG_RENAME_TRACK_PROMPT: &str = "Rename track ({name})";
pub const MSG_RENAME_VOICE_PROMPT: &str = "Rename voice ({name})";
pub const MSG_RENAME_SCENE_PROMPT: &str = "Rename scene ({name})";
pub const MSG_RENAME_CLIP_PROMPT: &str = "Rename clip ({name})";
pub const MSG_NEW_PATTERN_PROMPT: &str = "New pattern";
pub const MSG_NEW_GROUP_PROMPT: &str = "New group";
pub const MSG_NEW_SONG_PROMPT: &str = "New song";
pub const MSG_RENAME_GROUP_PROMPT: &str = "Rename group ({name})";
pub const MSG_GROUP_TITLE: &str = "Group";
pub const MSG_RENAME_GENERATOR_PROMPT: &str = "Rename {label} ({{name}})";
pub const MSG_COPIED_TO: &str = "copied to {name}";
pub const MSG_NEW_GENERATOR_KIND_TITLE: &str = "New generator: choose type";
pub const MSG_RENAME_SCALE_PROMPT: &str = "Rename scale ({name})";
pub const MSG_ROOT_TITLE: &str = "Root note";
pub const MSG_KIND_TITLE: &str = "Kind of {root} scale";
pub const MSG_SCALE_USES_NOTE: &str = "  Used by {uses}.";
pub const MSG_SCALE_UNUSED_NOTE: &str = "  Not used.";
pub static MSG_SONGS_COUNTED: &[&str] = &["{count} song", "{count} songs"];
pub static MSG_SCENES_COUNTED: &[&str] = &["{count} scene", "{count} scenes"];
pub static MSG_TRACKS_COUNTED: &[&str] = &["{count} track", "{count} tracks"];
pub static MSG_CLIPS_COUNTED: &[&str] = &["{count} clip", "{count} clips"];
pub const MSG_LIST_JOIN: &str = ", ";
pub const MSG_LIST_LAST_JOIN: &str = " and ";
/// Between the lines of a text printed on the terminal.
pub const MSG_LINE_JOIN: &str = "\n";
pub const MSG_SCALE_NOTES_DETAIL: &str = "{root} {kind}: {notes}";
pub const MSG_GATE_PROMPT: &str = "Gate";
pub const MSG_DESCRIBE_EMPTY: &str = "Step {step}: empty";
pub const MSG_HIT_VELOCITY_TITLE: &str = "Velocity";
pub const MSG_HIT_CHANCE_TITLE: &str = "Chance, in percent";
pub const MSG_DESCRIBE_TIED: &str = "Step {step}: tie, holding the note before it";
pub const MSG_DESCRIBE_NOTE: &str = "Step {step}: {sound}{under}{gate}{chord}";
/// The chord that another track plays under a step, where the step's note is one of its notes.
pub const MSG_DESCRIBE_CHORD_UNDER: &str = ", in the chord {chord}";
pub const MSG_DESCRIBE_GATE: &str = ", gate {gate}";
pub const MSG_DESCRIBE_CHORD: &str = ", chord {chord}";
pub const MSG_KEYSWITCH_DIALOG_TITLE: &str = "Keyswitches: step {step}";
pub const MSG_KEYSWITCH_MAP_TITLE: &str = "Keyswitch Map: {instrument}";
pub const MSG_KEYSWITCH_NAME_PROMPT: &str = "Name of slot {slot} (blank for none)";
pub const MSG_KEYSWITCH_NOTE_TITLE: &str = "Note of slot {slot}";
pub const MSG_KEYSWITCH_NOTE_NAMED_TITLE: &str = "Note of slot {slot}: {name}";
pub const MSG_KEYSWITCH_PICKED_NOTE: &str = "Note    {note}";
pub const MSG_KEYSWITCH_PICKED_OCTAVE: &str = "Octave  {octave}";
pub const MSG_KEYSWITCH_LEAD_PROMPT: &str =
    "Keyswitch lead in milliseconds ({lowest} to {highest})";
pub const MSG_LISTENING_TO_INSTRUMENT: &str = "listening to ({name}); L stops";
/// The dialog that asks which MIDI CC a Mod Matrix slot reads.
pub const MSG_MIDI_CC_TITLE: &str = "MIDI CC";
pub const MSG_LATENCY_PROMPT: &str = "Latency in milliseconds ({lowest} to {highest})";
pub const MSG_KEYSWITCH_SEVERAL_INSTRUMENTS: &str =
    "This pattern plays on more than one instrument.";
pub const MSG_KEYSWITCH_NO_INSTRUMENT: &str = "No instrument plays this pattern.";
pub const MSG_GRABBED_SOUND: &str = "the grabbed note";
pub const MSG_DESCRIBE_GATE_OVERRIDDEN: &str = " (the ties after it override it)";
pub const MSG_IN_SCALE: &str = " in {scale}";
pub const MSG_DEGREE_WITHOUT_SCALE: &str = "degree {degree}, no scale";
pub const MSG_MANIPULATE_TITLE: &str = "Manipulate";
pub const MSG_INTERLEAVE_CHOICE_TITLE: &str = "Choose pattern to interleave";
pub const MSG_SPLICE_CHOICE_TITLE: &str = "Choose pattern to splice";
pub const MSG_SPLICE_BEFORE_CHOICE_TITLE: &str = "Choose pattern to splice before";
pub const MSG_SPLICE_AT_CURSOR_CHOICE_TITLE: &str = "Choose pattern to splice at cursor";
pub const MSG_CLEAR_EVERY_PROMPT: &str = "Clear every how many steps";
pub const MSG_HUMANIZE_PROMPT: &str = "Humanize velocity by at most";
pub const MSG_SPLIT_PROMPT: &str = "Steps in each new pattern";
pub const MSG_SPLIT_TITLE: &str = "Split";
pub const MSG_SPLIT_CREATED: &str = "Created {count} patterns: {names}.";
pub const MSG_SPLIT_CREATED_MANY: &str = "Created {count} patterns: {names} and {more} more.";
pub const MSG_ROLL_LEFT_PROMPT: &str = "Roll left how many steps";
pub const MSG_ROLL_RIGHT_PROMPT: &str = "Roll right how many steps";
pub const MSG_NEW_DRUM_TRACK_TITLE: &str = "New drum track";
pub const MSG_NUMBER_PROMPT: &str = "{row} ({low} to {high})";
pub const MSG_LOAD_OVER_CHOICE_TITLE: &str = "Load over {name}";
pub const MSG_LOAD_OVER_QUESTION: &str = "Replace everything in ({name}) with a copy of ({other})?";
pub const MSG_STEPS_PROMPT: &str = "Number of steps";
pub static MSG_SHORTEN_QUESTION: &[&str] =
    &["Remove 1 step that holds an item?", "Remove {count} steps that hold items?"];
pub const MSG_RENAME_PATTERN_PROMPT: &str = "Rename pattern ({name})";
pub const MSG_CHORD_DIALOG_TITLE: &str = "Chord: {where}";
pub const MSG_CHORD_OF_STEP: &str = "step {step} of {pattern}";
pub const MSG_QUALITY_SINGLE_NOTE: &str = "(single note)";
pub const MSG_SCALE_NOT_BORROWED: &str = "(the clip's own)";
pub const MSG_CHORD_SENTENCE: &str = "In {scale}, the chord on {degree} is {name}.";
pub const MSG_CHORD_OWN_SENTENCE: &str = "In {scale}, the clip's own, the chord is {name}.";
pub const MSG_NOTE_SENTENCE: &str = "In {scale}, the note on {degree} is {name}.";
pub const MSG_CHORD_NOTES: &str = "Notes: {notes}";
pub const MSG_DOUBLED_SENTENCE: &str = "Doubled: {doubled}.";
pub const MSG_CHORD_NO_SCALE_KNOWN: &str = "No scale is known here, so the chord has no name yet.";
pub const MSG_RENAME_GROOVE_PROMPT: &str = "Rename groove ({name})";
pub const MSG_GM_SOUND_TITLE: &str = "General MIDI sound";
pub const MSG_CHANNEL_PROMPT: &str = "Channel ({lowest} to {highest})";
pub const MSG_CLIP_ON_TRACK: &str = "clip ({name}) on track ({track})";
pub const MSG_PLAYING_FROM: &str = "playing from {scene}";
pub const MSG_PLAYING_CLIP: &str = "playing {clip} on its own";
pub const MSG_LOOPING: &str = "looping ({what})";
pub const MSG_LISTENING: &str = "listening to ({name}) through track ({track})";
pub const MSG_LISTENING_IN_SCALE: &str = "listening to ({name}) in {scale}";
pub const MSG_LISTENING_TO_PATTERN: &str = "listening to ({name})";
pub const MSG_STARTS_AT_NEXT_BAR: &str = "{what} starts at the next bar";
pub const MSG_STOPPED: &str = "stopped";
pub const MSG_LIVE_EDIT_NOT_HEARD: &str = "the edit cannot be heard while playing: {problem}";
/// What the status line says of a plugin picked or played: an effect where a synth is wanted, one that cannot be
/// loaded, one built for Intel on a Mac without Rosetta, and one whose process stopped by itself (3990 A).
pub const MSG_PLUGIN_IS_AN_EFFECT: &str =
    "Instrument requires a synth plugin ({name} is an effect)";
pub const MSG_PLUGIN_IS_A_SYNTH: &str = "Effect requires an effect plugin ({name} is a synth)";
pub const MSG_PLUGIN_NOT_LOADED: &str = "Plugin cannot be loaded ({name})";
pub const MSG_PLUGIN_REQUIRES_ROSETTA: &str = "{name} requires Rosetta";
pub const MSG_PLUGIN_STOPPED: &str = "Plugin stopped ({name} on {track})";
/// The title of a plugin's own window: its track's name and the plugin's.
pub const MSG_PLUGIN_WINDOW_TITLE: &str = "{track}: {name}";
pub const MSG_LIVE_EDIT_NEEDS_A_DEVICE: &str =
    "the edit plays through a MIDI device not open yet, so it is heard from the next launch";
pub const MSG_SILENCED: &str = "silenced {channels} channels on {devices} devices";
pub const MSG_OUTPUT_SILENCED: &str =
    "the output was silenced because the mix was far too loud: Ctrl+T brings it back";
/// What the status says at a play while the chosen audio output is not connected.
pub const MSG_AUDIO_OUTPUT_MISSING: &str =
    "Audio output is not connected: {device}. Playing through the system default.";
pub const MSG_NOTHING_TO_SILENCE: &str = "no instrument has a connected device to silence";
pub const MSG_GROOVE_NOTE: &str = "  Each cell is {cell} of a whole note. An amount is a percentage of a cell: + plays late, - plays early.";
pub const MSG_GROOVE_REPEATS_NOTE: &str = "  The row repeats from the start of each scene, and a note takes the amount of the cell its time falls in.";
pub const MSG_FACTORY_GROOVE_NOTE: &str = "Factory grooves are immutable, copies can be edited";
pub const MSG_SONG_GROOVE_TITLE: &str = "Song groove";
pub const MSG_PREVIEW_INSTRUMENT_TITLE: &str = "Default Preview Instrument";
pub const MSG_SCENE_GROOVE_TITLE: &str = "Scene groove";
pub const MSG_TRACK_GROOVE_TITLE: &str = "Track groove";
pub const MSG_COPY_SCENE_TITLE: &str = "Copy scene ({name})";
pub const MSG_COPY_TRACK_TITLE: &str = "Copy track ({name})";
/// What separates the clauses of one line, such as why each of two files could not be read.
pub const MSG_CLAUSE_JOIN: &str = "; ";
pub const MSG_PASTE_TRACK_AMONG_ITS_KIND: &str = "a track pastes only among tracks of its kind";
pub const MSG_PATTERN_KIND_REFUSED: &str = "{pattern} patterns cannot be applied to {track} tracks";
pub const MSG_LOW_UP_DOUBLING_SAID: &str = "the lowest note again an octave up";
pub const MSG_ALL_UP_DOUBLING_SAID: &str = "every note again an octave up";
pub const MSG_ALL_DOWN_DOUBLING_SAID: &str = "every note again an octave down";
pub const MSG_TOP_DOWN_DOUBLING_SAID: &str = "the top note again an octave down";
