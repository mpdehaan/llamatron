// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.


pub const ERR_INVALID_NAME: &str = "a name must be text, got {name!r}";
pub const ERR_INVALID_SECTION: &str = "a section must start at 0 or later and end after it starts, got {start} to {end}";
pub const ERR_CLIP_SLOT_EXPECTED_SETTINGS: &str = "expected clip settings, got {data!r}";
pub const ERR_NO_GRAB_TRACK: &str = "grab_track: no track has the id ({track})";
pub const ERR_NO_OTHER_TRACK: &str = "track: no track has the id ({track})";
pub const ERR_NO_FOLLOWED_TRACK: &str = "no track has the id ({track})";
pub const ERR_BAD_REPEAT: &str = "repeat must be an integer from {lowest} to {highest}, got {value!r}";
pub const ERR_LOOP_NOT_TRUE_OR_FALSE: &str = "loop must be true or false, got {value!r}";
pub const ERR_LAUNCH_TOGETHER_NOT_TRUE_OR_FALSE: &str = "launch_together must be true or false, got {value!r}";
pub const ERR_NEEDS_PATTERN: &str = "needs a pattern";
pub const ERR_NOT_PATTERN_NAMES: &str = "patterns must be a list of at least 1 pattern name, got {value!r}";
pub const ERR_PATTERNS_DRUMS_AND_NOTES: &str = "patterns of different kinds cannot share a clip";
pub const ERR_CLIP_SLOT_NO_SUCH_PATTERN: &str = "no pattern called ({name})";
pub const ERR_NOT_GENERATOR_NAMES: &str = "expected a list of generators by name, got {value!r}";
pub const ERR_MORPH_NEEDS_BOTH: &str = "a morph needs both morph_to and morph_style";
pub const ERR_MORPH_TOO_FEW_REPEATS: &str = "a morph needs a repeat of {lowest} or more";
pub const ERR_BAD_MORPH_STYLE: &str = "morph_style must be one of: {choices}, got {value!r}";
pub const ERR_BAD_FOLLOW_ACTION: &str = "follow_action must be one of: {choices}, got {value!r}";
pub const ERR_BAD_SECTION: &str = "section must be one of: {choices}, got {value!r}";
pub const ERR_BAD_LIVE_RESPONSIVENESS: &str = "live_responsiveness must be one of: {choices}, got {value!r}";
pub const ERR_EXPECTED_ITEMS: &str = "expected a list, each item with a name, got {value!r}";
pub const ERR_ITEM_NEEDS_NAME: &str = "each item needs a name, got {value!r}";
pub const ERR_NAMED_TWICE: &str = "two items are called ({name})";
pub const ERR_NO_SUCH_KIND: &str = "generator ({name}): kind must be one of: {kinds}, got {value!r}";
pub const ERR_NO_GENERATOR_CALLED: &str = "no generator called ({name})";
pub const ERR_EXPECTED_NAMES: &str = "expected a list of generators, each as {{ name: x }}, got {value!r}";
pub const ERR_AT: &str = "{where}: {problem}";
pub const ERR_BAD_WRITTEN_LENGTH: &str = "expected an integer or a fraction such as 1/8, got {value!r}";
pub const ERR_LENGTH_TOO_LONG: &str = "a length can be at most {most}, got {value!r}";
pub const ERR_EXPECTED_NUMBER: &str = "expected a number, got {value!r}";
pub const ERR_EXPECTED_NUMBER_LIKE: &str = "expected a number such as 2 or 1/8, got {value!r}";
pub const ERR_BAD_TIME: &str = "expected a length such as 1/8 or a count of bars such as 2 bars, got {value!r}";
pub const ERR_LENGTH_NOT_POSITIVE: &str = "a length must be more than zero, got {value!r}";
pub const ERR_NOT_A_CHOICE: &str = "{name} must be one of: {choices}, got {value!r}";
/// A Mod Matrix route's source, via or destination that the matrix cannot read.
pub const ERR_NOT_READ_BY_MATRIX: &str = "{name} must be something the Mod Matrix reads, got {value!r}";
pub const ERR_ROOT_IN_BASS_NOT_TRUE_OR_FALSE: &str = "root_in_bass must be true or false, got {value!r}";
pub const ERR_VOICE_LEADING_NOT_TRUE_OR_FALSE: &str = "voice_leading must be true or false, got {value!r}";
pub const ERR_NOTE_ON_TOP_NOT_TRUE_OR_FALSE: &str = "note_on_top must be true or false, got {value!r}";
pub const ERR_LET_RING_NOT_TRUE_OR_FALSE: &str = "let_ring must be true or false, got {value!r}";
pub const ERR_SHAPE_NOT_TRUE_OR_FALSE: &str = "shape must be true or false, got {value!r}";
pub const ERR_STROKES_NOT_TRUE_OR_FALSE: &str = "strokes must be true or false, got {value!r}";
pub const ERR_BAD_GUITAR_BAR: &str = "{name} must be a list of 1 to {most} strokes, each one of: {choices}, got {value!r}";
pub const ERR_BAD_GUITAR_ACCENTS: &str = "{name} must be a list of at most {most} accents, each true or false, got {value!r}";
pub const ERR_BAD_STEP_ROW: &str = "{name} must be a list of 1 to {most} steps, each true or false, got {value!r}";
pub const ERR_BAD_GM_SOUND: &str = "gm_sound must be an integer from {lowest} to {highest}, got {value!r}";
pub const ERR_BAD_PAN: &str = "pan must be an integer from {lowest} to {highest}, got {value!r}";
pub const ERR_BAD_MIXER: &str = "mixer must be an integer from {lowest} to {highest}, got {value!r}";
pub const ERR_GLIDES_NOT_TRUE_OR_FALSE: &str = "glides must be true or false, got {value!r}";
pub const ERR_NOT_INVERSION: &str = "an inversion must be one of: {choices}";
pub const ERR_INVERSION_ON_DRUMS: &str = "a drum pattern cannot hold inversions, since it has no chords";
pub const ERR_NOT_DOUBLING: &str = "a doubling must be one of: {choices}";
pub const ERR_DOUBLING_ON_DRUMS: &str = "a drum pattern cannot hold doublings, since it has no chords";
pub const ERR_NOT_OMISSION: &str = "an omission must be one of: {choices}";
pub const ERR_OMISSION_ON_DRUMS: &str = "a drum pattern cannot hold omissions, since it has no chords";
pub const ERR_NOT_BASS_NOTE: &str = "a bass note must be one of: {choices}";
pub const ERR_BASS_NOTE_ON_DRUMS: &str = "a drum pattern cannot hold bass notes, since it has no chords";
pub const ERR_NOT_TENSIONS: &str = "tensions must be a list of some of: {choices}, each once";
pub const ERR_TENSION_ON_DRUMS: &str = "a drum pattern cannot hold tensions, since it has no chords";
pub const ERR_NOT_KEYSWITCHES: &str = "keyswitches must be a list of some of: {choices}, each once";
pub const ERR_NOT_CHORD_SCALE: &str = "a chord scale must be one of: {choices}";
pub const ERR_CHORD_SCALE_ON_DRUMS: &str = "a drum pattern cannot hold a chord scale, since it has no scale";
pub const ERR_BAD_PROGRESSION_CHORDS: &str = "chords must be a list of 1 to {most} degrees from {lowest} to {highest}, got {value!r}";
pub const ERR_BAD_PROGRESSION_TENSIONS: &str = "{name} must be a list as long as the chords, each a list of some of {choices} or nothing, got {value!r}";
pub const ERR_BAD_PROGRESSION_ROW: &str = "{name} must be a list as long as the chords, each {choices} or nothing, got {value!r}";
pub const ERR_BAD_TEMPO_PERCENT: &str = "a percentage of a tempo must be a number from {lowest} to {highest}, got {value!r}";
pub const ERR_NOT_SETTINGS: &str = "expected settings by name, got {value!r}";
pub const ERR_KIT_VOICES_SHORT: &str = "a kit must list {count} voices, got {value}";
pub const ERR_ROUTE_TO_ABSENT_PART: &str = "a Mod Matrix route must name what its instrument has";
pub const ERR_MIXERS_NOT_LIST: &str = "mixers must be a list of settings by name, got {value!r}";
pub const ERR_EXPECTED_ROOT_AND_TYPE: &str = "expected a root and a type, got {data!r}";
pub const ERR_EXPECTED_ROOT_NOTE: &str = "expected a root note such as F or Bb, got {root!r}";
pub const ERR_UNKNOWN_SCALE_TYPE: &str = "unknown scale type ({kind}), expected one of: {names}";
pub const ERR_PATTERN_EXPECTED_SETTINGS: &str = "expected pattern settings";
pub const ERR_BAD_STEPS: &str = "steps must be an integer of {lowest} or more, got {value!r}";
pub const ERR_KIT_VOICE_EXPECTED: &str = "expected a kit voice with its sound, got {data!r}";
pub const ERR_CLIP_NEEDS_A_PATTERN: &str = "a clip plays at least 1 pattern";
pub const ERR_BAD_PATTERN_ORDER: &str = "pattern order must be one of: {choices}, got {value!r}";
pub const ERR_BAD_DIRECTION: &str = "direction must be one of: {choices}, got {value!r}";
pub const ERR_BAD_FADE_APPLY: &str = "apply must be one of: {choices}, got {value!r}";
pub const ERR_ROW_WRONG_LENGTH: &str = "{row} must be a list of {steps} values, got {value!r}";
pub const ERR_TOGGLE_IS_NULL: &str = "{row} must be true or false, got null";
pub const ERR_BAD_STEP_VALUE: &str = "{row} {problem}, got {value!r}";
pub const ERR_PATTERN_NO_SUCH_STEP: &str = "no step {step} in a pattern of {steps} steps";
pub const ERR_PATTERN_NOT_AN_ORDER: &str = "expected every step of the pattern once, got {order!r}";
pub const ERR_NOT_NOTE_LETTER: &str = "in a drum pattern, must be a note letter from A to G";
pub const ERR_NOT_DEGREE: &str = "must be a scale degree of {lowest} or more";
pub const ERR_NOT_ACCIDENTAL: &str = "must be # or b";
pub const ERR_NOT_GATE_MODIFIER: &str = "must be d for dotted or t for triplet";
pub const ERR_CHORD_ON_DRUMS: &str = "is not used in a drum pattern";
pub const ERR_REGISTER_NOTE_ON_DRUMS: &str = "cannot move notes in a drum pattern, so it can only be 0";
pub const ERR_NOT_REGISTER_USE: &str = "must be 1 to add the draw, -1 to subtract it, or 0";
pub const ERR_NOT_CHORD: &str = "must be one of: {symbols}";
pub const ERR_NOT_IN_RANGE: &str = "must be an integer from {lowest} to {highest}";
pub const ERR_PATTERN_NOT_TRUE_OR_FALSE: &str = "must be true or false";
pub const ERR_BAD_VALUE: &str = "{name} must be an integer from {lowest} to {highest}, got {value!r}";
pub const ERR_BAD_NUMBER: &str = "{name} must be a number from {lowest} to {highest}, got {value!r}";
pub const ERR_NOT_TRUE_OR_FALSE: &str = "{name} must be true or false, got {value!r}";
pub const ERR_NOT_TEXT_VALUE: &str = "{name} must be text, got {value!r}";
pub const ERR_NOT_BASE64_VALUE: &str = "{name} must be bytes written as base64, got {value!r}";
pub const ERR_NOT_A_LIST_OF_PLACES: &str = "{name} must be a list, each place blank or a value, got {value!r}";
pub const ERR_NOT_LINES_OF_TEXT: &str = "{name} must be a list of lines of text, got {value!r}";
/// A line of a pattern's Words that Speech cannot read, its line counted from 1 before the reading's refusal.
pub const ERR_WORDS_LINE: &str = "line {number}, {value}";
pub const ERR_SCENE_EXPECTED_SETTINGS: &str = "expected scene settings";
/// A value of another kind than its setting holds, handed to the setting's row.
pub const ERR_WRONG_KIND_OF_VALUE: &str = "expected a value of the setting's own kind";
pub const ERR_NO_SUCH_TRACK: &str = "no track has the id ({track})";
pub const ERR_NO_SUCH_SCENE: &str = "no scene has the id ({scene})";
pub const ERR_ITEM_NEEDS_ID: &str = "each item needs an id, a whole number from 1, got {value!r}";
pub const ERR_ID_TWICE: &str = "two items have the id ({id})";
pub const ERR_BAD_CLIP_ENTRY: &str = "each clip needs its scene's id, its track's id and its settings, got {value!r}";
pub const ERR_SCENE_NO_SUCH_SCALE: &str = "no scale called ({scale})";
pub const ERR_BAD_RESET_DRAWS: &str = "reset_draws must be a list of draws from: {names}, got {value!r}";
pub const ERR_NAME_NOT_TEXT: &str = "name must be text, got {value!r}";
pub const ERR_NOT_A_SETLIST: &str = "expected the set's settings at the top of the file";
pub const ERR_NOT_A_SONG: &str = "expected a song's settings, got {value!r}";
pub const ERR_NOT_TEXT: &str = "{name} must be text, got {value!r}";
pub const ERR_SONG_BAD_VERSION: &str = "version must be three integers separated by dots, such as 1.0.2, got {value!r}";
pub const ERR_PROTECTED_NOT_TRUE_OR_FALSE: &str = "protected must be true or false, got {value!r}";
pub const ERR_BAD_DEFAULT_FOLLOW_ACTION: &str = "default_follow_action must be one of: {choices}, got {value!r}";
pub const ERR_SONG_NO_SUCH_SCALE: &str = "scale: no scale called ({scale})";
pub const ERR_SONG_NO_SUCH_GROOVE: &str = "groove: no groove called ({name})";
pub const ERR_SONG_NO_SUCH_PREVIEW_INSTRUMENT: &str = "preview_instrument: no track has the id ({track})";
pub const ERR_DRAWS_NOT_NAMED: &str = "draws: expected draws from: {names}, each with its settings";
pub const ERR_DRAW_EXPECTED_SETTINGS: &str = "expected draw settings, got {data!r}";
pub const ERR_BAD_DRAW_SLOTS: &str = "slots must be a list of {fewest} to {most} integers or blanks, got {value!r}";
pub const ERR_BAD_DRAW_DIRECTION: &str = "direction must be one of: {choices}, got {value!r}";
pub const ERR_SONG_BAD_WIZARD: &str = "wizard must be a mapping of settings, got {value!r}";
pub const ERR_TRACK_EXPECTED_SETTINGS: &str = "expected track settings, got {data!r}";
pub const ERR_GROOVE_EXPECTED_SETTINGS: &str = "expected groove settings, got {data!r}";
pub const ERR_BAD_GROOVE_CELLS: &str = "cells must be a list of {fewest} to {most} integers from {lowest} to {highest}, got {value!r}";
pub const ERR_FACTORY_GROOVE_NAME: &str = "a groove cannot be called ({name}), which is a factory groove, expected a name that is not one of: {names}";
pub const ERR_GROOVE_NOT_NAME_OR_FALSE: &str = "groove must be the name of a groove or false, got {value!r}";
pub const ERR_NO_SUCH_GROOVE: &str = "no groove called ({name})";
pub const ERR_INSTRUMENT_EXPECTED_SETTINGS: &str = "expected instrument settings, got {data!r}";
pub const ERR_DEVICE_NOT_TEXT: &str = "device must be the name of a MIDI device, got {value!r}";
pub const ERR_PLUGIN_NOT_TEXT: &str = "plugin must be the name of a VST3 plugin, got {value!r}";
pub const ERR_PLUGIN_CLASS_NOT_TEXT: &str = "plugin_class must be 32 hexadecimal digits, got {value!r}";
pub const ERR_BAD_DEFAULT_VELOCITY: &str = "default_velocity must be an integer from {lowest} to {highest}, got {value!r}";
pub const ERR_BAD_ACCENT: &str = "accent must be an integer from {lowest} to {highest}, got {value!r}";
pub const ERR_BAD_KEYSWITCH_LEAD: &str = "keyswitch_lead must be an integer from {lowest} to {highest}, got {value!r}";
pub const ERR_BAD_KEYSWITCHES: &str = "keyswitches must be a list of {most} slots, each blank or a name and a note, got {value!r}";
pub const ERR_INSTRUMENT_USED_BY_TRACK: &str = "track ({name}) uses the instrument of this track";
pub const ERR_NO_OTHER_INSTRUMENT: &str = "no other track has an instrument of its own to use";
pub const ERR_FLUIDSYNTH_LIMIT_TITLE: &str = "FluidSynth Limit Reached";
pub const ERR_FLUIDSYNTH_TRACKS_FULL: &str = "FluidSynth can be used on at most {most} melodic tracks";
pub const ERR_REAL_TIME_NOT_TRUE_OR_FALSE: &str = "real_time must be true or false, got {value!r}";
pub const ERR_AUDIO_OUTPUT_NOT_TEXT: &str = "audio_output must be the name of a sound output, got {value!r}";
pub const ERR_BAD_AUDIO_OUTPUT_PAIR: &str = "audio_output_pair must be an integer from {lowest} to {highest}, got {value!r}";
pub const ERR_BAD_AUDIO_OUTPUT_BUFFER: &str = "audio_output_buffer must be one of: {choices}, got {value!r}";
pub const ERR_MIDI_INPUT_NOT_TEXT: &str = "midi_input must be the name of a MIDI input, got {value!r}";
pub const ERR_BAD_MIDI_INPUT_CHANNEL: &str = "midi_input_channel must be an integer from {lowest} to {highest}, got {value!r}";
pub const ERR_BAD_MIDI_RECORDING: &str = "midi_recording must be one of: {choices}, got {value!r}";
pub const ERR_AUDITION_NOTES_NOT_TRUE_OR_FALSE: &str = "audition_notes must be true or false, got {value!r}";
pub const ERR_CHORDS_ENABLED_NOT_TRUE_OR_FALSE: &str = "chords_enabled must be true or false, got {value!r}";
pub const ERR_BAD_AUDITION_VELOCITY: &str = "audition_velocity must be an integer from {lowest} to {highest}, got {value!r}";
pub const ERR_NOT_GLOBAL_SETTINGS: &str = "expected the global settings at the top of the file";
pub const ERR_NO_HOME_FOLDER: &str = "the global settings are not saved: no home folder is set";
pub const ERR_TRACK_NOT_TRUE_OR_FALSE: &str = "{name} must be true or false, got {value!r}";
pub const ERR_BAD_LENGTH: &str = "a length must be a positive fraction of a whole note, got {value!r}";
pub const ERR_BAD_VELOCITY: &str = "velocity must be an integer from {lowest} to {highest}, got {value!r}";
pub const ERR_BAD_NOTE_NAME: &str = "unknown note name ({value})";
pub const ERR_NOTE_BAD_OCTAVE: &str = "an octave must be an integer from {lowest} to {highest}, got {value!r}";
pub const ERR_OUTSIDE_MIDI: &str = "{name} is outside the MIDI range: its number would be {number}";
pub const ERR_CANT_PLAY: &str = "{where}: {problem}";
pub const ERR_WHERE_PATTERN: &str = "pattern ({name})";
pub const ERR_WHERE_ITEM: &str = "{kind} ({name})";
pub const ERR_NO_SCALE: &str = "{where}: it uses scale degrees, but {scene} and the song have no scale";
pub const ERR_RENDERER_EVERY_CLIP_LOOPS: &str = "{scene}: every clip loops, so the scene needs at least one non-looping clip";
pub const ERR_CIRCULAR_FOLLOW: &str = "{scene}: the tracks follow each other's chords in a circle ({loop}), so take FollowChords off one of these clips";
pub const ERR_CIRCULAR_GRAB: &str = "{scene}: the grabs go round in a circle ({loop}), so remove the grab track from one of these clips";
pub const ERR_BAD_TIME_SIGNATURE: &str = "time signature must be beats over a note value such as 6/8, with {lowest} to {highest} beats over one of: {units}, got ({value})";
pub const ERR_BAD_GROUPING: &str = "grouping must be groups of 2 and 3 beats joined by +, such as 2+2+3, got ({value})";
pub const ERR_LAST_SCENE_SHOWN: &str = "A song needs at least one scene, so the last one cannot be deleted.";
pub const ERR_TRACK_PLAYING_SHOWN: &str = "A track with clips cannot be deleted while the song plays. Stop it first, with Space on the corner or Ctrl+T.";
pub const ERR_NO_OTHER_TRACKS_TITLE: &str = "No other tracks";
pub const ERR_ADD_ANOTHER_TRACK: &str = "Add another track to grab notes from, on Arrange.";
pub const ERR_NO_OTHER_PATTERNS_TITLE: &str = "No other patterns";
pub const ERR_ADD_ANOTHER_PATTERN: &str = "Add another pattern of the same kind to morph to, on the Patterns page.";
pub const ERR_NO_INSTRUMENTS_TITLE: &str = "No instruments";
pub const ERR_ADD_INSTRUMENT_FIRST: &str = "Every track's Engine is Off, or has no device. Choose an Engine on a track's Instrument page, from Arrange.";
pub const ERR_CANT_PLAY_TITLE: &str = "Cannot play";
pub const ERR_NO_TRACK_HAS_A_DEVICE: &str = "No track plays through an instrument with a device. Choose a device for an instrument on a track's Instrument page.";
pub const ERR_NO_SUCH_MIDI_INPUT: &str = "no MIDI input called ({name})";
pub const ERR_DEVICE_NOT_CONNECTED: &str = "The device of instrument ({instrument}), ({device}), is not connected. Choose another on the track's Instrument page.";
pub const ERR_FLUIDSYNTH_NOT_INSTALLED: &str = "Some tracks play through FluidSynth, which is not installed. Run sh user_scripts/install_fluidsynth.sh in the llamatron folder to install it.";
pub const ERR_PREVIEW_DEVICE_NOT_CONNECTED: &str = "the device of instrument ({name}), ({device}), is not connected, so nothing plays";
pub const ERR_PREVIEW_FLUIDSYNTH_NOT_INSTALLED: &str = "instrument ({name}) plays through FluidSynth, which is not installed, so nothing plays";
pub const ERR_CIRCULAR_GRAB_TITLE: &str = "Circular grab";
pub const ERR_GRAB_CIRCLE: &str = "Circular track-grab reference: {circle}.";
pub const ERR_REMOVE_OTHER_GRAB: &str = "Remove the grab from another clip in this scene first.";
pub const ERR_LOOP_SCENES_TITLE: &str = "Scene loop errors";
pub const ERR_LOOP_SCENES_INTRO: &str = "The following scenes have too many loops and need at least one non-looping clip:";
pub const ERR_LAST_SONG: &str = "the set needs at least one song";
pub const ERR_FILE_PROTECTED: &str = "{path} is protected, so it cannot be written over";
pub const ERR_CANT_DELETE_TITLE: &str = "Cannot delete";
pub const ERR_STILL_USED: &str = "{what} is still used, so change these first:";
pub const ERR_AND_MORE: &str = "... and {count} more";
pub const ERR_EMPTY_NAME: &str = "a name cannot be empty";
pub const ERR_NAME_IN_USE: &str = "the name ({name}) is already in use";
/// A name the program keeps for one of its own, such as the heading of the patterns in no group (3403 A).
pub const ERR_NAME_RESERVED: &str = "the name ({name}) is reserved";
pub const ERR_NAME_TOO_LONG: &str = "a name must be at most {most} characters, not {count}";
pub const ERR_GROUP_COPY_NAME_TOO_LONG: &str = "the copy ({name}) would be longer than {most} characters";
pub const ERR_TYPED_NOT_AN_INTEGER: &str = "({text}) is not an integer";
pub const ERR_CANT_SAVE_TITLE: &str = "Cannot save";
pub const ERR_CANT_SAVE: &str = "{path}: {error}";
pub const ERR_LAST_SONG_SHOWN: &str = "the set needs at least one song, so the last one cannot be deleted";
pub const ERR_NOT_A_LENGTH: &str = "({text}) is not an integer or a fraction such as 1/8";
pub const ERR_LENGTH_OUT_OF_RANGE: &str = "a length must be more than 0 and at most {most}";
pub const ERR_NOTHING_AFTER: &str = "there are no steps after this one to reverse";
pub const ERR_NOTHING_BEFORE: &str = "there are no steps before this one to reverse";
pub const ERR_NOTHING_TO_PIVOT: &str = "there are no other steps to pivot around this one";
pub const ERR_ONE_STEP: &str = "a pattern of one step cannot be rearranged";
pub const ERR_MANIPULATION_TOO_MANY_STEPS: &str = "the pattern would have {steps} steps, and {most} is the most";
pub const ERR_PATTERN_CANNOT_INTERLEAVE: &str = "a pattern takes steps only from one of its kind, drum or melodic, and holds no more steps than a pattern may";
pub const ERR_MANIPULATION_NUMBER_OUT_OF_RANGE: &str = "the number must be from {low} to {high}";
pub const ERR_INVERT_NEEDS_A_NOTE: &str = "the melody is inverted around a note, on a melodic pattern";
pub const ERR_INVERT_OUT_OF_RANGE: &str = "a note would leave the octaves a pattern may hold";
pub const ERR_MANIPULATION_NO_SCALE: &str = "the pattern has no scale";
pub const ERR_VOICE_LEADING_NEEDS_CHORDS: &str = "voice leading needs at least 2 chords";
pub const ERR_NOTHING_TO_CROP: &str = "there are no steps after this one to remove";
pub const ERR_NO_OTHER_PATTERNS: &str = "there are no other patterns to load";
pub const ERR_TOP_OF_SCALE: &str = "top of {scale}: change the octave on the Octave row";
pub const ERR_BOTTOM_OF_SCALE: &str = "bottom of {scale}: change the octave on the Octave row";
pub const ERR_NO_NOTE_HERE: &str = "no note under the cursor";
pub const ERR_NOTHING_TO_SPLIT: &str = "the knife splits a note at one of its held steps";
pub const ERR_NO_NOTE_ON_STEP: &str = "no note on this step";
pub const ERR_NO_ROOM_AFTER: &str = "no room after the note";
pub const ERR_NOTE_IS_ONE_STEP: &str = "the drag stops at one step";
pub const ERR_SENDER_DID_NOT_START: &str = "real-time playback could not start: a MIDI port or the sound card could not be opened";
pub const ERR_SENDER_COULD_NOT_START: &str = "real-time playback could not start: {problem}";
pub const ERR_NO_OUTPUT_CALLED: &str = "no sound output device called ({name})";
pub const ERR_NO_DEFAULT_OUTPUT: &str = "no sound output device";
/// Why nothing plays where the audio output chosen does not have the outputs chosen.
pub const ERR_OUTPUT_PAIR_MISSING: &str = "Outputs {name} are not connected: {device}. Choose others in the global settings.";
pub const ERR_PLAYBACK_ENDED: &str = "Playback ended unexpectedly, which is a bug. Playing again starts it afresh.";
pub const ERR_OUTPUT_LOST_TITLE: &str = "The sound output has gone";
pub const ERR_OUTPUT_LOST: &str = "Playing again opens the output the system uses now.";
/// How many tracks a WAV export would leave silent, one and more.
pub static ERR_TRACKS_NOT_EXPORTED: &[&str] = &[
    "{count} track cannot be exported: FluidSynth is not installed",
    "{count} tracks cannot be exported: FluidSynth is not installed",
];
/// How many tracks of a set cannot play without FluidSynth, or through a device that is not set up or not connected, one
/// and more.
pub static ERR_TRACKS_NEED_SETUP: &[&str] = &[
    "{count} track cannot play: MIDI device ({{device}}) is not set up",
    "{count} tracks cannot play: MIDI device ({{device}}) is not set up",
];
pub static ERR_TRACKS_NEED_FLUIDSYNTH: &[&str] = &[
    "{count} track cannot play: FluidSynth is not installed",
    "{count} tracks cannot play: FluidSynth is not installed",
];
pub static ERR_TRACKS_NEED_DEVICE: &[&str] = &[
    "{count} track cannot play: MIDI device ({{device}}) is not connected",
    "{count} tracks cannot play: MIDI device ({{device}}) is not connected",
];
pub const ERR_WAV_EXPORT_RUNNING: &str = "a WAV export is already running";
pub const ERR_WAV_SILENCED: &str = "the output was silenced because the mix was far too loud, so no file was written";
/// Why a song recorded in real time was not written.
pub const ERR_WAV_SOUND_LOST: &str = "Sound was lost in all {count} recordings, so no file was written";
pub const ERR_WAV_OUTPUT_LOST: &str = "The sound output has gone, so no file was written";
/// How many notes a WAV export would leave out, one and more.
pub static ERR_WAV_NOTES_MISSING: &[&str] = &[
    "{count} note would be missing from the WAV file, because too many notes sound at once, so no file was written",
    "{count} notes would be missing from the WAV file, because too many notes sound at once, so no file was written",
];
pub const ERR_WAV_SYNTH_FAILED: &str = "a synth stopped working during the export and would be silent in the WAV file, so no file was written";
pub const ERR_NO_FLUIDSYNTH_TRACKS: &str = "no track plays through Sampled (FluidSynth) or Synth, so the WAV export would be silent: choose Sampled (FluidSynth) or Synth on a track's Instrument page";
pub const ERR_MIDI_NO_NOTES: &str = "the MIDI file plays no notes";
pub const ERR_SYNTH_DAEMON_RENDER_FAILED: &str = "the built-in synths could not render the Synth tracks: {answer}";
pub const ERR_BAD_SOUND_ENGINE: &str = "sound_engine must be one of: {choices}, got {value!r}";
pub const ERR_BAD_TRACK_TYPE: &str = "track_type must be one of: {choices}, got {value!r}";
pub const ERR_INSTRUMENT_PLAYS_NOTHING: &str = "instrument ({name}) plays nothing: switch on its MIDI or its Synth";
pub const ERR_BAD_LATENCY: &str = "latency must be a whole number of milliseconds from {lowest} to {highest}, got {value!r}";
pub const ERR_PREVIEW_KEEPS_ITS_NAME: &str = "a preview pattern goes by its instrument's name, and cannot be renamed or split";
pub const ERR_MORPH_LENGTHS_DIFFER: &str = "a morph's patterns last {total} and {other}";
pub const ERR_NO_SUCH_SCALE_TYPE: &str = "no scale type called {kind}";
pub const ERR_NO_SUCH_CHORD_SYMBOL: &str = "no chord called {symbol}";
pub const ERR_SHIFTED_NOTE_LEAVES_MIDI_RANGE: &str = "{name} moved {shift} half steps leaves the MIDI range";
pub const ERR_SCENE_CANNOT_BE_PLAYED: &str = "{scene} cannot be played";
pub const ERR_NO_SUCH_GENERATOR_OF_KIND: &str = "no {kind} generator called ({name})";
pub const ERR_GENERATOR_HAS_NO_SETTING: &str = "a {kind} generator has no setting called ({name})";
pub const ERR_NOTE_ABOVE_LEAVES_MIDI_RANGE: &str = "a note {above} half steps above {root} leaves the MIDI range";
pub const ERR_DEGREE_LEAVES_MIDI_RANGE: &str = "degree {degree} of the scale leaves the MIDI range";
pub const ERR_MOVED_NOTE_LEAVES_MIDI_RANGE: &str = "a note moved {steps} half steps leaves the MIDI range";
pub const ERR_YAML_PROBLEM_AT_LINE: &str = "{problem} at line {line}";
pub const ERR_YAML_END_WITH_NOTHING_OPEN: &str = "an end with nothing open";
pub const ERR_YAML_ALIAS_TO_NO_ANCHOR: &str = "an alias to no anchor";
pub const ERR_VOICING_NOTE_NOT_IN_CHORD: &str = "a voicing holds a note the chord has not";
pub const ERR_NOTHING_TO_EXPORT: &str = "there is nothing to export yet, because the song needs a track and a scene";
pub const ERR_CANT_EXPORT_TITLE: &str = "Cannot export";
pub const ERR_CANT_IMPORT_TITLE: &str = "Cannot import";
pub const ERR_CANT_READ_MIDI: &str = "The file {file} cannot be read as MIDI: {problem}.";
pub const ERR_SAMPLE_FORMAT_NOT_PLAYED: &str = "the device's sample format {format} is not one the daemon plays";
pub const ERR_POSITION_HAS_NO_LENGTH: &str = "a position has no length and the clip no note length";
pub const ERR_CLIP_PATTERN_MISSING: &str = "a clip's pattern is missing";
pub const ERR_PHRASING_LINES_TOO_SHORT: &str = "a Phrasing's lines must last a bar or more";
pub const ERR_ARPEGGIATED_NOTE_LEAVES_MIDI_RANGE: &str = "an arpeggiated note leaves the MIDI range";
pub const ERR_GUITAR_NOTE_LEAVES_MIDI_RANGE: &str = "a guitar's note leaves the MIDI range";
pub const ERR_CHORD_NOTE_LEAVES_MIDI_RANGE: &str = "a chord's note leaves the MIDI range";
pub const ERR_BORROWED_NOTE_LEAVES_MIDI_RANGE: &str = "a borrowed note leaves the MIDI range";
pub const ERR_MIDI_FILE_ENDS_EARLY: &str = "the file ends early";
pub const ERR_MIDI_RUNNING_STATUS_ALONE: &str = "running status with no status before";
pub const ERR_MIDI_HEADER_NOT_FOUND: &str = "MThd not found";
pub const ERR_MIDI_NO_TICKS: &str = "its header gives a beat no ticks";
pub const ERR_MIDI_TIMED_IN_FRAMES: &str = "it is timed in frames, not in beats";
pub const ERR_MIDI_LENGTH_TOO_LONG: &str = "a length takes more than four bytes";
pub const ERR_MIDI_TOO_MANY_BARS: &str = "it lasts more than {most} bars";
