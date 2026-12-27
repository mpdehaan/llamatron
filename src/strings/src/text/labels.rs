// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The labels the pages show beside their fields and over their columns; the song wizard's are in song_wizard.rs and
//! the built-in synths' in synths.rs.


pub const MSG_WITH_SCENE_ACTION: &str = "With Scene";
pub const MSG_NEXT_ACTION: &str = "Next";
pub const MSG_OFF_ACTION: &str = "Off";
pub const MSG_NEXT_BAR_RESPONSE: &str = "next bar";
pub const MSG_CLIP_RESTART_RESPONSE: &str = "clip restart";
pub const MSG_ASAP_RESPONSE: &str = "ASAP";
pub const MSG_FORWARD_ORDER: &str = "forward";
pub const MSG_REVERSE_A_ORDER: &str = "reverse a";
pub const MSG_REVERSE_B_ORDER: &str = "reverse b";
pub const MSG_ALTERNATE_ORDER: &str = "alternate";
pub const MSG_PENDULUM_ORDER: &str = "pendulum";
pub const MSG_RANDOM_ORDER: &str = "random";
pub const MSG_FIRST_THEN_RANDOM_ORDER: &str = "first, then random";
pub const MSG_FORWARD_DIRECTION: &str = "forward";
pub const MSG_FORWARD_DIRECTION_SAID: &str = "first step to last";
pub const MSG_REVERSE_A_DIRECTION: &str = "reverse a";
pub const MSG_REVERSE_A_DIRECTION_SAID: &str = "step 1, then backward from the last";
pub const MSG_REVERSE_B_DIRECTION: &str = "reverse b";
pub const MSG_REVERSE_B_DIRECTION_SAID: &str = "last step to first";
pub const MSG_ALTERNATE_DIRECTION: &str = "alternate";
pub const MSG_ALTERNATE_DIRECTION_SAID: &str = "forward, then reverse";
pub const MSG_PENDULUM_DIRECTION: &str = "pendulum";
pub const MSG_PENDULUM_DIRECTION_SAID: &str = "forward and back without repeating the ends";
pub const MSG_RANDOM_DIRECTION: &str = "random";
pub const MSG_RANDOM_DIRECTION_SAID: &str = "any step";
pub const MSG_BROWNIAN_DIRECTION: &str = "brownian";
pub const MSG_BROWNIAN_DIRECTION_SAID: &str = "on 50%, back 25%, stay 25%";
pub const MSG_EITHERWAY_DIRECTION: &str = "eitherway";
pub const MSG_EITHERWAY_DIRECTION_SAID: &str = "on or back, 50% each";
pub const MSG_QUIT_WITHOUT_SAVING_BUTTON: &str = "Quit without saving";
pub const MSG_SAVE_THEN_QUIT_BUTTON: &str = "Save, then Quit";
pub const MSG_YES_BUTTON: &str = "YES";
pub const MSG_NO_BUTTON: &str = "NO";
pub const MSG_RESET_LABEL: &str = "Reset {name}";
pub const MSG_SONG_OPTION: &str = "(song)";
pub const MSG_SCENE_OPTION: &str = "from scene";
pub const MSG_NAME_LABEL: &str = "Name";
/// A dialog's choice among its rows and the text typed in its box, each shown under the dialog's title.
pub const MSG_CHOICE_LABEL: &str = "Choice";
pub const MSG_TEXT_LABEL: &str = "Text";
pub const MSG_SCALE_LABEL: &str = "Scale";
pub const MSG_TEMPO_LABEL: &str = "Tempo";
pub const MSG_TIME_SIGNATURE_LABEL: &str = "Time signature";
pub const MSG_GROUPING_LABEL: &str = "Grouping";
pub const MSG_ENTRY_SIZE_LABEL: &str = "Entry size";
pub const MSG_VELOCITY_PERCENT_LABEL: &str = "Velocity";
/// Each part of a scene's tempo ramps and of a clip's or scene's velocity ramps.
pub const MSG_TEMPO_IN_START_LABEL: &str = "Tempo in start";
pub const MSG_TEMPO_IN_END_LABEL: &str = "Tempo in end";
pub const MSG_TEMPO_IN_OVER_LABEL: &str = "Tempo in over";
pub const MSG_TEMPO_OUT_START_LABEL: &str = "Tempo out start";
pub const MSG_TEMPO_OUT_END_LABEL: &str = "Tempo out end";
pub const MSG_TEMPO_OUT_OVER_LABEL: &str = "Tempo out over";
pub const MSG_VELOCITY_IN_START_LABEL: &str = "Velocity in start";
pub const MSG_VELOCITY_IN_END_LABEL: &str = "Velocity in end";
pub const MSG_VELOCITY_IN_OVER_LABEL: &str = "Velocity in over";
pub const MSG_VELOCITY_OUT_START_LABEL: &str = "Velocity out start";
pub const MSG_VELOCITY_OUT_END_LABEL: &str = "Velocity out end";
pub const MSG_VELOCITY_OUT_OVER_LABEL: &str = "Velocity out over";
pub const MSG_REPEAT_LABEL: &str = "Repeat";
pub const MSG_PATTERNS_LABEL: &str = "Patterns";
pub const MSG_PATTERN_ORDER_LABEL: &str = "Pattern order";
pub const MSG_ADD_PATTERN_TITLE: &str = "Add Pattern";
pub const MSG_EXISTING_PATTERN_CHOICE: &str = "Choose an existing pattern";
pub const MSG_NEW_PATTERN_SOURCE_CHOICE: &str = "New pattern";
pub const MSG_LOOP_LABEL: &str = "Loop";
pub const MSG_DIRECTION_LABEL: &str = "Step direction";
pub const MSG_WORDS_LABEL: &str = "Words";
pub const MSG_WORDS_REMARK: &str = "* Speech synth only";
/// The line a new pattern's Words say.
pub const MSG_DEFAULT_WORDS: &str = "test 1 2 3 4";
pub const MSG_MORPH_TO_LABEL: &str = "Morph to";
pub const MSG_MORPH_DIRECTION_LABEL: &str = "Morph direction";
pub const MSG_GRAB_TRACK_LABEL: &str = "Grab track";
pub const MSG_FOLLOW_ACTION_LABEL: &str = "Follow action";
pub const MSG_DEFAULT_FOLLOW_ACTION_LABEL: &str = "Follow action";
pub const MSG_LAUNCH_TOGETHER_LABEL: &str = "Launch together";
pub const MSG_SCENE_SECTION_LABEL: &str = "Section";
pub const MSG_NO_FILE_CRUMB: &str = "(unsaved set)";
pub struct PageName;

impl PageName {
    pub const SONGS: &'static str = "Songs";
    pub const PATTERNS: &'static str = "Patterns";
    pub const GENERATORS: &'static str = "Generators";
    pub const SCALES: &'static str = "Scales";
    pub const GROOVES: &'static str = "Grooves";
    pub const MIXERS: &'static str = "Mixers";
    pub const DRAWS: &'static str = "Draws";
    pub const INSTRUMENT: &'static str = "Instrument";
    pub const TRACK: &'static str = "Track";
    pub const PATTERN: &'static str = "Pattern";
    pub const CLIP: &'static str = "Clip";
    pub const SCENE: &'static str = "Scene";
    pub const SONG: &'static str = "Song";
    pub const SCALE: &'static str = "Scale";
    pub const GROOVE: &'static str = "Groove";
    pub const DRAW: &'static str = "Draw";
    pub const GENERATOR: &'static str = "Generator";
    pub const SAVE: &'static str = "Save";
    pub const OPEN: &'static str = "Open";
    pub const EXPORT: &'static str = "Export";
    pub const QUIT: &'static str = "Quit";
}

pub struct Crumb;

impl Crumb {
    pub const MIXERS: &'static str = "MIXERS";
}

pub struct ColumnHeadings;

impl ColumnHeadings {
    pub const NAME: &'static str = "NAME";
    pub const NOTE: &'static str = "NOTE";
    pub const TYPE: &'static str = "TYPE";
    pub const SELECT_QUALITY: &'static str = "SELECT QUALITY";
    pub const INVERSION: &'static str = "INV.";
    pub const DOUBLE: &'static str = "DOUBLE";
    pub const TENSIONS: &'static str = "TENS.";
    pub const BORROW_SCALE: &'static str = "BORROW FROM SCALE";
    pub const STEPS: &'static str = "STEPS";
    pub const TIME: &'static str = "TIME";
    pub const USED: &'static str = "USED";
    pub const KIND: &'static str = "KIND";
    pub const SCALE: &'static str = "SCALE";
    pub const NOTES: &'static str = "NOTES";
    pub const CELLS: &'static str = "CELLS";
    pub const CELL: &'static str = "CELL";
    pub const FROM: &'static str = "FROM";
    pub const SELECT_PATTERN: &'static str = "SELECT PATTERN";
    pub const SELECT_SCALE: &'static str = "SELECT SCALE";
    pub const SELECT_GROOVE: &'static str = "SELECT GROOVE";
    pub const SELECT_ANY_GENERATOR: &'static str = "SELECT GENERATOR";
}

pub const MSG_GENRE_LABEL: &str = "Genre";
pub const MSG_SUBGENRE_LABEL: &str = "Subgenre";
pub const MSG_LIVE_RESPONSIVENESS_LABEL: &str = "Live response";
pub const MSG_PREVIEW_INSTRUMENT_LABEL: &str = "Default Preview Instrument";
pub const MSG_PREVIEW_INSTRUMENT_UNSET: &str = "(Basic)";
pub const MSG_TITLE_LABEL: &str = "Title";
pub const MSG_AUTHOR_LABEL: &str = "Author";
pub const MSG_STEP_SIZE_LABEL: &str = "Step size";
pub const MSG_DEFAULT_OCTAVE_LABEL: &str = "Octave";
pub const MSG_DEFAULT_DRUM_OCTAVE_LABEL: &str = "Drum octave";
pub const MSG_NEW_SET_BUTTON: &str = "New";
pub const MSG_SAVE_AS_BUTTON: &str = "Save As";
pub const MSG_SET_TAB: &str = "Set";
pub const MSG_GLOBAL_TAB: &str = "Global";
pub const MSG_SONG_TAB: &str = "Song";
/// The Song tab's choice of the song that Arrange and Draws edit.
pub const MSG_ACTIVE_SONG_LABEL: &str = "Active song";
/// The song wizard's page: its tabs, its fields, its buttons and what its summary shows.
pub const MSG_WIZARD_GENRE_TAB: &str = "Genre";
pub const MSG_WIZARD_COMPOSITION_TAB: &str = "Composition";
pub const MSG_WIZARD_APPLY_TAB: &str = "Apply";
pub const MSG_WIZARD_CAPTION: &str = "NEW SONG WIZARD:";
pub const MSG_WIZARD_KEY_LABEL: &str = "Key";
pub const MSG_WIZARD_KEY_SHOWN: &str = "{root} {kind}";
pub const MSG_WIZARD_TEMPO_RANGE: &str = "Range: {lowest} to {highest}";
pub const MSG_WIZARD_ANOTHER_TAKE_BUTTON: &str = "Another Take";
pub const MSG_WIZARD_FORM_TAB: &str = "Form";
pub const MSG_WIZARD_BAND_TAB: &str = "Band";
/// The nodes of the song wizard's trees, and the headings of their panels.
pub const MSG_WIZARD_SONG_NODE: &str = "Song";
pub const MSG_WIZARD_BAND_LABEL: &str = "Band";
pub const MSG_WIZARD_DRUMS_NODE: &str = "drums";
pub const MSG_WIZARD_CHORDS_NODE: &str = "Chords";
pub const MSG_WIZARD_HOOK_NODE: &str = "Hook";
pub const MSG_WIZARD_MELODY_NODE: &str = "{part} melody";
pub const MSG_WIZARD_STATEMENT_NODE: &str = "{part} statement";
pub const MSG_WIZARD_GENRE_HEADING: &str = "GENRE";
pub const MSG_WIZARD_SONG_HEADING: &str = "SONG";
pub const MSG_WIZARD_BAND_HEADING: &str = "BAND";
/// The headings of the song panel's groups of rows.
pub const MSG_WIZARD_SONG_STRUCTURE_HEADING: &str = "Song structure";
pub const MSG_WIZARD_SONG_ENERGY_HEADING: &str = "Energy";
pub const MSG_WIZARD_VERSE_AGAINST_CHORUS_HEADING: &str = "Verse against chorus";
pub const MSG_WIZARD_ARRANGEMENT_HEADING: &str = "Arrangement";
/// The song wizard's fields.
pub const MSG_WIZARD_ENERGY_CURVE_LABEL: &str = "Energy curve";
pub const MSG_WIZARD_CONTRAST_LABEL: &str = "Contrast";
/// The song panel's choices of the type of song, the key change and the four strengths of contrast, with each choice's
/// name.
pub const MSG_WIZARD_SONG_TYPE_LABEL: &str = "Song type";
pub const MSG_WIZARD_KEY_CHANGE_LABEL: &str = "Key change";
pub const MSG_WIZARD_REGISTER_LABEL: &str = "Register";
pub const MSG_WIZARD_NOTE_DENSITY_LABEL: &str = "Note density";
pub const MSG_WIZARD_SUSTAINED_NOTES_LABEL: &str = "Sustained notes";
pub const MSG_WIZARD_INSTRUMENTATION_LABEL: &str = "Instrumentation";
pub const MSG_WIZARD_SONG_TYPE_VERSE_AND_CHORUS: &str = "verse and chorus";
pub const MSG_WIZARD_SONG_TYPE_ONE_PROGRESSION: &str = "verse and chorus, one progression";
pub const MSG_WIZARD_SONG_TYPE_VERSE_AND_REFRAIN: &str = "verse and refrain";
pub const MSG_WIZARD_SONG_TYPE_TWELVE_BAR: &str = "twelve-bar";
pub const MSG_WIZARD_SONG_TYPE_GROOVE: &str = "groove";
pub const MSG_WIZARD_SONG_TYPE_BUILD_AND_DROP: &str = "build and drop";
pub const MSG_WIZARD_SONG_TYPE_STEADY_LAYERS: &str = "steady layers";
pub const MSG_WIZARD_SONG_TYPE_EVOLVING_LOOPS: &str = "evolving loops";
pub const MSG_WIZARD_KEY_RISES: &str = "up a whole step";
pub const MSG_WIZARD_KEY_KEPT: &str = "none";
pub const MSG_WIZARD_STRENGTH_NONE: &str = "none";
pub const MSG_WIZARD_STRENGTH_LOW: &str = "low";
pub const MSG_WIZARD_STRENGTH_MEDIUM: &str = "medium";
pub const MSG_WIZARD_STRENGTH_HIGH: &str = "high";
pub const MSG_WIZARD_BARS_LABEL: &str = "Bars";
pub const MSG_WIZARD_CHORDS_LABEL: &str = "Chords";
/// A bar of a section's Chords row, and one chord the bar may take: its numeral and its chord in the song's key.
pub const MSG_WIZARD_CHORD_BAR_LABEL: &str = "Bar {bar}";
pub const MSG_WIZARD_CHORD_CHOICE: &str = "{degree}  ({chord})";
pub const MSG_WIZARD_ENERGY_LABEL: &str = "Energy";
pub const MSG_WIZARD_PLAYERS_HEADING: &str = "PLAYERS";
/// The headings of the Form tab's list of sections.
pub const MSG_WIZARD_SECTION_HEADING: &str = "SECTION";
pub const MSG_WIZARD_BARS_HEADING: &str = "BARS";
pub const MSG_WIZARD_ENERGY_HEADING: &str = "ENERGY";
/// The Energy each of a player's parts starts at, and the heading over them.
pub const MSG_WIZARD_STARTS_HEADING: &str = "Levels start at";
pub const MSG_WIZARD_QUIET_START_LABEL: &str = "Quiet energy";
pub const MSG_WIZARD_MAIN_START_LABEL: &str = "Main energy";
pub const MSG_WIZARD_STRONG_START_LABEL: &str = "Strong energy";
pub const MSG_WIZARD_PEAK_START_LABEL: &str = "Peak energy";
pub const MSG_WIZARD_TYPE_LABEL: &str = "Type";
pub const MSG_WIZARD_SOUND_LABEL: &str = "Sound";
pub const MSG_WIZARD_SONG_LABEL: &str = "Song";
pub const MSG_WIZARD_LENGTH_LABEL: &str = "Length";
/// The energy curves a song's Energy can take, as the Energy curve field names them.
pub const MSG_WIZARD_ENERGY_CURVE_STEPPED_RISE: &str = "stepped rise";
pub const MSG_WIZARD_ENERGY_CURVE_GRADUAL_BUILD: &str = "gradual build";
pub const MSG_WIZARD_ENERGY_CURVE_STRONG_OPENING: &str = "strong opening";
pub const MSG_WIZARD_ENERGY_CURVE_HIGH_ENERGY_CHORUSES: &str = "high-energy choruses";
pub const MSG_WIZARD_ENERGY_CURVE_LAYERED_BUILD: &str = "layered build";
pub const MSG_WIZARD_ENERGY_CURVE_TWO_DROPS: &str = "two drops";
pub const MSG_WIZARD_ENERGY_CURVE_EXTENDED_BREAKDOWN: &str = "extended breakdown";
pub const MSG_WIZARD_ENERGY_CURVE_PEAK_AND_QUIET_ENDING: &str = "peak, quiet ending";
pub const MSG_WIZARD_ENERGY_CURVE_SWELL_AND_FADE: &str = "swell and fade";
pub const MSG_WIZARD_ENERGY_CURVE_STEADY: &str = "steady";
/// The rows of a player's and the drummer's traits, each with a row for every level of the band.
pub const MSG_WIZARD_PART_LABEL: &str = "Part";
/// The order a song's players come in by, and the directions a section's Energy takes inside it.
pub const MSG_WIZARD_ENTRY_ORDER_LABEL: &str = "Entry order";
pub const MSG_WIZARD_ENTRY_CHORDS_BASS_DRUMS: &str = "chords, bass, drums";
pub const MSG_WIZARD_ENTRY_CHORDS_DRUMS_BASS: &str = "chords, drums, bass";
pub const MSG_WIZARD_ENTRY_DRUMS_BASS_CHORDS: &str = "drums, bass, chords";
pub const MSG_WIZARD_ENTRY_BASS_DRUMS_CHORDS: &str = "bass, drums, chords";
pub const MSG_WIZARD_DIRECTION_LABEL: &str = "Direction";
pub const MSG_WIZARD_DIRECTION_STEADY: &str = "steady";
pub const MSG_WIZARD_DIRECTION_RISING: &str = "rising";
pub const MSG_WIZARD_DIRECTION_FALLING: &str = "falling";
pub const MSG_WIZARD_QUIET_PART_LABEL: &str = "Quiet part";
pub const MSG_WIZARD_STRONG_PART_LABEL: &str = "Strong part";
pub const MSG_WIZARD_PEAK_PART_LABEL: &str = "Peak part";
pub const MSG_WIZARD_RESPONSE_LABEL: &str = "Response";
pub const MSG_WIZARD_QUIET_RESPONSE_LABEL: &str = "Quiet response";
pub const MSG_WIZARD_STRONG_RESPONSE_LABEL: &str = "Strong response";
pub const MSG_WIZARD_PEAK_RESPONSE_LABEL: &str = "Peak response";
pub const MSG_WIZARD_VOICING_LABEL: &str = "Voicing";
pub const MSG_WIZARD_QUIET_VOICING_LABEL: &str = "Quiet voicing";
pub const MSG_WIZARD_STRONG_VOICING_LABEL: &str = "Strong voicing";
pub const MSG_WIZARD_PEAK_VOICING_LABEL: &str = "Peak voicing";
pub const MSG_WIZARD_KICK_LABEL: &str = "Kick";
pub const MSG_WIZARD_QUIET_KICK_LABEL: &str = "Quiet kick";
pub const MSG_WIZARD_STRONG_KICK_LABEL: &str = "Strong kick";
pub const MSG_WIZARD_PEAK_KICK_LABEL: &str = "Peak kick";
pub const MSG_WIZARD_SNARE_LABEL: &str = "Snare";
pub const MSG_WIZARD_QUIET_SNARE_LABEL: &str = "Quiet snare";
pub const MSG_WIZARD_STRONG_SNARE_LABEL: &str = "Strong snare";
pub const MSG_WIZARD_PEAK_SNARE_LABEL: &str = "Peak snare";
pub const MSG_WIZARD_CYMBALS_LABEL: &str = "Cymbals";
pub const MSG_WIZARD_QUIET_CYMBALS_LABEL: &str = "Quiet cymbals";
pub const MSG_WIZARD_STRONG_CYMBALS_LABEL: &str = "Strong cymbals";
pub const MSG_WIZARD_PEAK_CYMBALS_LABEL: &str = "Peak cymbals";
pub const MSG_WIZARD_PERCUSSION_LABEL: &str = "Percussion";
pub const MSG_WIZARD_QUIET_PERCUSSION_LABEL: &str = "Quiet percussion";
pub const MSG_WIZARD_STRONG_PERCUSSION_LABEL: &str = "Strong percussion";
pub const MSG_WIZARD_PEAK_PERCUSSION_LABEL: &str = "Peak percussion";
pub const MSG_WIZARD_STRUM_LABEL: &str = "Strum";
/// The rhythm a trait's row plays, and the title of the list of a row's traits or of a trait's rhythms.
pub const MSG_WIZARD_RHYTHM_LABEL: &str = "Rhythm";
pub const MSG_WIZARD_LIST_TITLE: &str = "{label} ({name})";
/// The line under a level's row: the sections that play it, or that none does.
pub const MSG_WIZARD_LAST_CHORUS: &str = "last chorus";
pub const MSG_WIZARD_LEVEL_NOT_USED: &str = "not used in this song";
/// Why a trait or a rhythm cannot be chosen on the song's Grid.
pub const MSG_WIZARD_REQUIRES_EIGHTH_GRID: &str = "requires eighth grid";
pub const MSG_WIZARD_REQUIRES_SIXTEENTH_GRID: &str = "requires sixteenth grid";
pub const MSG_WIZARD_REQUIRES_TRIPLET_GRID: &str = "requires triplet grid";
/// The kinds of player, as the Type field names them.
pub const MSG_WIZARD_TYPE_ANCHORS: &str = "anchoring";
pub const MSG_WIZARD_TYPE_BUSY: &str = "syncopated";
pub const MSG_WIZARD_TYPE_MELODIC: &str = "melodic";
pub const MSG_WIZARD_TYPE_LEAVES_MOST_OUT: &str = "sparse";
pub const MSG_WIZARD_TYPE_SHOWS_OFF: &str = "virtuosic";
/// The roles of a band's players, as the Band panel lists them.
pub const MSG_WIZARD_ROLE_LABEL: &str = "Role";
pub const MSG_WIZARD_PLAYER_ROLE_CHORDS: &str = "chords";
pub const MSG_WIZARD_PLAYER_ROLE_TEXTURE: &str = "texture";
pub const MSG_WIZARD_PLAYER_ROLE_LEAD_FILLS: &str = "lead fills";
pub const MSG_WIZARD_PLAYER_ROLE_BACKING_HARMONY: &str = "backing harmony";
pub const MSG_WIZARD_PLAYER_ROLE_BASS: &str = "bass";
/// The lines under the song wizard's panels, which sum up what a panel's node holds.
pub const MSG_WIZARD_SONG_SUMMARY: &str = "{count} sections, {bars} bars, {time}";
pub const MSG_WIZARD_PEAK_SUMMARY: &str = "peak: {name}";
pub const MSG_WIZARD_BAND_SUMMARY: &str = "{count} players: {what}";
pub const MSG_WIZARD_DRUMS_SUMMARY: &str = "{count} tracks: {what}";
/// The drummer's choices on the Drums panel, and each choice's name.
pub const MSG_WIZARD_GRID_LABEL: &str = "Grid";
/// How the lead doubles the last chorus, and each way's name.
pub const MSG_WIZARD_LAST_CHORUS_LABEL: &str = "Last chorus";
pub const MSG_WIZARD_DOUBLE_BELOW: &str = "octave below";
pub const MSG_WIZARD_DOUBLE_ABOVE: &str = "octave above";
pub const MSG_WIZARD_DOUBLE_OFF: &str = "own part";
/// A section's drums on the Form tab, and each shape's name.
pub const MSG_WIZARD_SECTION_DRUMS_LABEL: &str = "Drums";
/// The transition into a section on the Form tab, and each transition's name (252 A).
pub const MSG_WIZARD_TRANSITION_LABEL: &str = "Transition";
/// Whether a section fades on the Form tab, and each fade's name.
pub const MSG_WIZARD_FADES_LABEL: &str = "Fades";
pub const MSG_WIZARD_FADE_NONE: &str = "none";
pub const MSG_WIZARD_FADE_IN: &str = "fade-in";
pub const MSG_WIZARD_FADE_OUT: &str = "fade-out";
pub const MSG_WIZARD_TRANSITION_DIRECT: &str = "direct";
pub const MSG_WIZARD_TRANSITION_ONE_BEAT: &str = "one-beat fill";
pub const MSG_WIZARD_TRANSITION_TWO_BEAT: &str = "two-beat fill";
pub const MSG_WIZARD_TRANSITION_ONE_BAR: &str = "one-bar fill";
pub const MSG_WIZARD_TRANSITION_STOP: &str = "stop";
pub const MSG_WIZARD_TRANSITION_BUILD: &str = "build";
/// A returning verse's variations on the Form tab, and each variation's name.
pub const MSG_WIZARD_VARIATION_LABEL: &str = "Variation";
pub const MSG_WIZARD_SECOND_VARIATION_LABEL: &str = "Second variation";
pub const MSG_WIZARD_VARIATION_PICKUPS: &str = "pickups";
pub const MSG_WIZARD_VARIATION_SPLIT_NOTES: &str = "split notes";
pub const MSG_WIZARD_VARIATION_JOINED_NOTES: &str = "joined notes";
pub const MSG_WIZARD_VARIATION_LEAD_FILLS: &str = "lead fills";
pub const MSG_WIZARD_VARIATION_HALF_LENGTH: &str = "half length";
pub const MSG_WIZARD_VARIATION_NONE: &str = "none";
pub const MSG_WIZARD_DRUMS_PLAIN: &str = "steady";
pub const MSG_WIZARD_DRUMS_BUILD: &str = "build";
pub const MSG_WIZARD_DRUMS_DROP_THEN_BUILD: &str = "drop, then build";
pub const MSG_WIZARD_DRUMS_HALF_TIME: &str = "half-time";
pub const MSG_WIZARD_DRUMS_STAGGERED_ENTRY: &str = "staggered entry";
pub const MSG_WIZARD_DRUMS_SOLO_STAGES: &str = "solo stages";
pub const MSG_WIZARD_SWING_LABEL: &str = "Swing";
pub const MSG_WIZARD_FEEL_LABEL: &str = "Feel";
pub const MSG_WIZARD_FILLS_LABEL: &str = "Fills";
pub const MSG_WIZARD_GRID_EIGHTHS: &str = "eighths";
pub const MSG_WIZARD_GRID_SIXTEENTHS: &str = "sixteenths";
pub const MSG_WIZARD_GRID_TRIPLETS: &str = "triplets";
pub const MSG_WIZARD_STRAIGHT: &str = "straight";
pub const MSG_WIZARD_KIT_TRACK_SUMMARY: &str = "plays the kit's sound";
pub const MSG_WIZARD_THROUGH_KIT_SUMMARY: &str = "plays through the {track} track's kit";
pub const MSG_WIZARD_TUNE_SUMMARY: &str = "written by the wizard: {count} notes over {bars} bars";
pub const MSG_WIZARD_MAIN_IDEA_SUMMARY: &str = "{count} notes: the song's hook";
pub const MSG_WIZARD_CHORDS_SUMMARY: &str = "{part}: {what}";
pub const MSG_WIZARD_GENRE_SHOWN: &str = "{name}, {kind}";
pub const MSG_WIZARD_CHORD_JOIN: &str = "  ";
/// The Composition tab's nodes, choices and reports: each chain node's panel, and the line nodes under the chorus and
/// the verse.
pub const MSG_WIZARD_CHORUS_NODE: &str = "Chorus";
pub const MSG_WIZARD_WITH_BAND_BUTTON: &str = "Listen With Band";
pub const MSG_WIZARD_EDIT_NOTES_BUTTON: &str = "Edit Notes";
pub const MSG_WIZARD_VERSE_NODE: &str = "Verse";
pub const MSG_WIZARD_PRE_CHORUS_NODE: &str = "Pre-chorus";
pub const MSG_WIZARD_LINE_NODE: &str = "line {number}";
pub const MSG_WIZARD_MELODY_METHOD_LABEL: &str = "Melody method";
pub const MSG_WIZARD_PHRASE_STRUCTURE_LABEL: &str = "Phrase structure";
pub const MSG_WIZARD_VERSE_LINK_LABEL: &str = "Link to verse";
pub const MSG_WIZARD_MELODY_METHOD_PHRASE_BASED: &str = "phrase-based";
pub const MSG_WIZARD_MELODY_METHOD_NOTE_BY_NOTE: &str = "note by note";
pub const MSG_WIZARD_MELODY_METHOD_MIXED: &str = "mixed";
pub const MSG_WIZARD_STRUCTURE_AABA: &str = "AABA";
pub const MSG_WIZARD_STRUCTURE_AAAA: &str = "AAAA";
pub const MSG_WIZARD_STRUCTURE_AAAB: &str = "AAAB";
pub const MSG_WIZARD_STRUCTURE_ABAB: &str = "ABAB";
pub const MSG_WIZARD_STRUCTURE_ABAC: &str = "ABAC";
pub const MSG_WIZARD_STRUCTURE_AABB: &str = "AABB";
pub const MSG_WIZARD_STRUCTURE_BUILD_TO_HOOK: &str = "build to hook";
pub const MSG_WIZARD_STRUCTURE_CHANT: &str = "chant";
pub const MSG_WIZARD_STRUCTURE_ENDS_ON_REFRAIN: &str = "ends on refrain";
pub const MSG_WIZARD_STRUCTURE_ALTERNATING_REFRAIN: &str = "alternating refrain";
pub const MSG_WIZARD_STRUCTURE_AAAA_VARIED_ENDING: &str = "AAAA, varied ending";
pub const MSG_WIZARD_STRUCTURE_SHORT_SHORT_LONG: &str = "short, short, long";
pub const MSG_WIZARD_STRUCTURE_RISING_STEPS: &str = "rising steps";
pub const MSG_WIZARD_STRUCTURE_RISING_LONG_NOTES: &str = "rising long notes";
pub const MSG_WIZARD_STRUCTURE_REPEATED_NOTE: &str = "repeated note";
pub const MSG_WIZARD_STRUCTURE_RISING_PHRASE: &str = "rising phrase";
pub const MSG_WIZARD_VERSE_LINK_NONE: &str = "none";
pub const MSG_WIZARD_VERSE_LINK_SHARED_RHYTHM: &str = "shared rhythm";
pub const MSG_WIZARD_VERSE_LINK_INVERTED_CONTOUR: &str = "inverted contour";
pub const MSG_WIZARD_VERSE_LINK_SIMPLIFIED_HOOK: &str = "simplified hook";
pub const MSG_WIZARD_LINE_ROLE_HOOK: &str = "hook";
pub const MSG_WIZARD_LINE_ROLE_BASED_ON_HOOK: &str = "based on the hook";
pub const MSG_WIZARD_LINE_ROLE_ANSWER: &str = "answer";
pub const MSG_WIZARD_LINE_ROLE_ANSWER_REPEATED: &str = "answer repeated";
pub const MSG_WIZARD_LINE_ROLE_BASED_ON_ANSWER: &str = "based on the answer";
pub const MSG_WIZARD_LINE_ROLE_HIGHER: &str = "higher phrase";
pub const MSG_WIZARD_LINE_ROLE_HIGHER_REPEATED: &str = "higher phrase repeated";
pub const MSG_WIZARD_LINE_ROLE_BUILDING: &str = "building phrase";
pub const MSG_WIZARD_LINE_ROLE_BASED_ON_BUILDING: &str = "based on the building phrase";
pub const MSG_WIZARD_LINE_ROLE_CHANT: &str = "chant";
pub const MSG_WIZARD_LINE_ROLE_CHANT_VARIED: &str = "chant, varied";
pub const MSG_WIZARD_LINE_ROLE_CLOSING: &str = "closing phrase";
pub const MSG_WIZARD_OPERATION_REPEATED: &str = "repeated";
pub const MSG_WIZARD_OPERATION_TRANSPOSED: &str = "transposed to its chords";
pub const MSG_WIZARD_OPERATION_TRANSPOSED_UP: &str = "transposed up to its chords";
pub const MSG_WIZARD_OPERATION_SAME_NOTES: &str = "same notes where possible";
pub const MSG_WIZARD_OPERATION_NEW_NOTES: &str = "new notes, same rhythm";
pub const MSG_WIZARD_OPERATION_NEW_SECOND_BAR: &str = "new second bar";
pub const MSG_WIZARD_OPERATION_HIGHER_PEAK: &str = "higher peak";
pub const MSG_WIZARD_OPERATION_SHORTENED: &str = "shortened, rising";
pub const MSG_WIZARD_OPERATION_LONGER_LAST_NOTE: &str = "longer last note";
pub const MSG_WIZARD_OPERATION_OCTAVE_HIGHER: &str = "one octave higher";
pub const MSG_WIZARD_ENDING_UNRESOLVED: &str = "unresolved";
pub const MSG_WIZARD_ENDING_PARTLY_RESOLVED: &str = "partly resolved";
pub const MSG_WIZARD_ENDING_RESOLVED: &str = "resolved";
pub const MSG_WIZARD_LINE_SUMMARY: &str = "line {number}: {what}, ends {ending}";
pub const MSG_WIZARD_MADE_BY: &str = "{what} ({how})";
pub const MSG_WIZARD_WRITTEN_BY_WIZARD: &str = "written by the wizard";
pub const MSG_WIZARD_WRITTEN_BY_HAND: &str = "written by hand";
/// What the line under the wizard's tab box says beside the keys that turn its tabs.
pub const MSG_GENERAL_HEADING: &str = "General";
pub const MSG_DEFAULTS_HEADING: &str = "Defaults";
pub const MSG_PROTECTED_LABEL: &str = "Protected";
pub const MSG_DESCRIPTION_LABEL: &str = "Description";

/// Each kind of export as the Export menu names it.
pub struct ExportLabel;

impl ExportLabel {
    pub const LIVE_SET: &'static str = "Ableton Live set";
    pub const STEMS: &'static str = "Stems, a file for each track";
    pub const MULTITRACK: &'static str = "Multitrack, one file";
    pub const CLIPS: &'static str = "Clips, a file for each clip";
    pub const GENERAL_MIDI: &'static str = "General MIDI, one file with sounds";
    pub const WAV: &'static str = "WAV";
}

/// Each kind of export as the status names what an export wrote (2708 A).
pub struct ExportWord;

impl ExportWord {
    pub const LIVE_SET: &'static str = "Live set";
    pub const STEMS: &'static str = "stems";
    pub const MULTITRACK: &'static str = "MIDI file";
    pub const CLIPS: &'static str = "clips";
    pub const GENERAL_MIDI: &'static str = "General MIDI file";
    pub const WAV: &'static str = "WAV file";
}
pub const MSG_MELODIC_KIND: &str = "Melodic";
pub const MSG_DRUM_VOICE_KIND: &str = "Drum voice";
pub const MSG_DRUM_KIT_KIND: &str = "Drum kit";
/// The drum voice and drum kit kinds together, as a sentence names the tracks the drum tracks' `+` adds.
pub const MSG_DRUM_KINDS: &str = "drum";
pub const MSG_CHANCE_LANE: &str = "Chance";
pub const MSG_WHOLE_SPAN: &str = "(whole)";
pub const MSG_OWN_BAR: &str = "custom";
pub const MSG_SETTINGS_TAB: &str = "Settings";
/// The tab of a pattern's page that holds its name, its size and its settings.
pub const MSG_DETAILS_TAB: &str = "Details";
pub const MSG_TRACK_SETTINGS_TAB: &str = "Track Settings";
pub const MSG_USER_TAB: &str = "More Generators";
pub const MSG_SHAPES_TAB: &str = "Shapes";
pub const MSG_VELOCITY_RAMPS_TAB: &str = "Velocity Ramps";
/// What each tab of a scene, a clip and a track but its Settings does, as its first box tells a person.
pub const MSG_SCENE_VELOCITY_RAMPS_INFO: &str =
    "Changes how hard notes play at the start and end of the scene.";
pub const MSG_CLIP_VELOCITY_RAMPS_INFO: &str =
    "Changes how hard notes play at the start and end of the clip.";
pub const MSG_SCENE_FADES_INFO: &str =
    "Turns the volume up or down at the start and end of the scene.";
pub const MSG_SCENE_TEMPO_RAMPS_INFO: &str =
    "Speeds up or slows down the start and end of the scene.";
pub const MSG_SCENE_SHAPES_INFO: &str = "Changes note density and length over the scene.";
pub const MSG_CLIP_SHAPES_INFO: &str = "Changes note density and length over the clip.";
pub const MSG_SCENE_RESET_DRAWS_INFO: &str = "Restarts the chosen draws when the scene starts.";
pub const MSG_CLIP_RESET_DRAWS_INFO: &str = "Restarts the chosen draws when the clip starts.";
pub const MSG_SCENE_GENERATORS_INFO: &str =
    "Runs generators on all clips in the scene, after those of the clip.";
pub const MSG_CLIP_GENERATORS_INFO: &str =
    "Runs generators on the clip, after those on the other tabs.";
pub const MSG_TRACK_GENERATORS_INFO: &str =
    "Runs generators on all clips in the track, after those of the scene.";
pub const MSG_TRACK_CC_LANES_INFO: &str = "Sets the CC numbers that patterns send.";
pub const MSG_ORDER_HEADING: &str = "Order";
pub const MSG_NOTES_HEADING: &str = "Notes";
pub const MSG_PLAYING_HEADING: &str = "Playing";
pub const MSG_TIMING_HEADING: &str = "Timing";
pub const MSG_SPEECH_HEADING: &str = "Speech";
pub const MSG_LANES_HEADING: &str = "Lanes";
pub const MSG_DRAWS_HEADING: &str = "Draws";
pub const MSG_SLOTS_HEADING: &str = "Slots";
pub const MSG_SOUND_HEADING: &str = "Sound";
pub const MSG_RESET_DRAWS_TAB: &str = "Reset Draws";
pub const MSG_NO_DRAWS_CONFIGURED: &str = "No draws configured";
pub const MSG_CC_LANES_TAB: &str = "MIDI CCs";
pub const MSG_TEMPO_RAMPS_TAB: &str = "Tempo Ramps";
pub const MSG_FADES_TAB: &str = "Fades";
pub const MSG_ROUTING_HEADING: &str = "Routing";
pub const MSG_ENABLED_LABEL: &str = "Enabled";
pub const MSG_RESTART_LABEL: &str = "Restart";
pub const MSG_EVERY_LABEL: &str = "Every";
pub const MSG_PROGRESSION_ACCIDENTAL_ROW_LABEL: &str = "#/b";
pub const MSG_INVERSION_ROW_LABEL: &str = "Inv.";
pub const MSG_PROGRESSION_SCALE_ROW_LABEL: &str = "Scale";
pub const MSG_PROGRESSION_QUALITY_ROW_LABEL: &str = "Quality";
pub const MSG_PROGRESSION_TENSIONS_ROW_LABEL: &str = "Tens.";
pub const MSG_ACCENT_LABEL: &str = "Accent";
pub const MSG_MUTE_LABEL: &str = "Mute";
/// The settings of a track no page shows as one field: its solo and its built-in generators.
pub const MSG_SOLO_LABEL: &str = "Solo";
pub const MSG_BUILT_INS_LABEL: &str = "Built-in generators";
/// The settings of a song no page shows as one field: its wizard's choices, its submixers and its master mixer.
pub const MSG_WIZARD_CHOICES_LABEL: &str = "Wizard choices";
pub const MSG_MIXERS_LABEL: &str = "Mixers";
pub const MSG_MASTER_LABEL: &str = "Master";
/// The settings of a set no page shows: the version that wrote it, whether it plays in real time, and the Generators
/// page's order.
pub const MSG_VERSION_LABEL: &str = "Version";
pub const MSG_REAL_TIME_LABEL: &str = "Real time";
pub const MSG_GENERATOR_ORDER_LABEL: &str = "Generator order";
pub const MSG_EMPTY_PATTERN_GROUPS_LABEL: &str = "Empty pattern groups";
/// The Global tab's group of where the sound comes out: the device, "System default" where none is chosen, and the pair
/// of its outputs, such as 3 & 4, with what follows a pair that the device does not have.
pub const MSG_AUDIO_OUTPUT_HEADING: &str = "Audio Output";
pub const MSG_SYSTEM_DEFAULT_OUTPUT: &str = "System default";
pub const MSG_OUTPUTS_LABEL: &str = "Outputs";
pub const MSG_OUTPUT_PAIR: &str = "{first} & {other}";
pub const MSG_OUTPUTS_NOT_CONNECTED: &str = "{name} (not connected)";
/// The Global tab's group of what a MIDI keyboard plugged into the computer does: the input it is, the channel it is
/// heard on, whether its keys write into a pattern, whether written notes sound, and how loud its keys sound.
pub const MSG_MIDI_INPUT_HEADING: &str = "MIDI Input";
pub const MSG_AUDITION_VELOCITY_LABEL: &str = "Audition velocity";
/// Audition velocity's value where the keys sound as hard as they are struck.
pub const MSG_KEYBOARD_VELOCITY: &str = "(keyboard)";
pub const MSG_MIDI_RECORDING_LABEL: &str = "Recording";
pub const MSG_AUDITION_NOTES_LABEL: &str = "Audition notes";
pub const MSG_ANY_CHANNEL: &str = "Any";
pub const MSG_RECORDING_OFF: &str = "Off";
pub const MSG_STEP_RECORDING: &str = "Step-Recording";
pub const MSG_CONTINUOUS_STEP_RECORDING: &str = "Step recording (continuous)";
pub const MSG_CHORDS_ENABLED_LABEL: &str = "Chords enabled";
pub const MSG_CURSOR_RECORDING: &str = "Cursor";
pub const MSG_NOT_CONNECTED: &str = "(not connected)";
/// The word the pattern editor's MIDI mark shows after its picture for each way of Recording.
pub const MSG_RECORDING_OFF_MARK: &str = "OFF";
pub const MSG_STEP_RECORDING_MARK: &str = "STEP";
pub const MSG_CONTINUOUS_STEP_RECORDING_MARK: &str = "STEP+";
pub const MSG_CURSOR_RECORDING_MARK: &str = "CURSOR";
/// The headphones mark shows its picture alone, no word after it.
pub const MSG_AUDITION_MARK: &str = "";
pub const MSG_TRANSPOSE_LABEL: &str = "Transpose";
pub const MSG_LOWEST_OCTAVE_LABEL: &str = "Lowest octave";
pub const MSG_HIGHEST_OCTAVE_LABEL: &str = "Highest octave";
pub const MSG_CC_LABEL: &str = "CC {number}";
pub const MSG_ROOT_LABEL: &str = "Root";
pub const MSG_KIND_LABEL: &str = "Kind";
pub static MSG_COPY_PATTERNS_CHOICES: &[&str] = &["the same patterns", "copies of the patterns"];
pub const MSG_DRAW_DIRECTION_LABEL: &str = "Direction";
pub const MSG_DRAW_SLOTS_LABEL: &str = "Slots";
pub const MSG_DRAW_VALUE_MIN_LABEL: &str = "Value Min";
pub const MSG_DRAW_VALUE_MAX_LABEL: &str = "Value Max";
pub const MSG_DRAW_CONDITIONS_REDRAW_LABEL: &str = "Conditions redraw";
pub const MSG_DRAW_STRIP_SLOT_ROW: &str = "slot";
pub const MSG_DRAW_STRIP_VALUE_ROW: &str = "value";
pub const MSG_SECTION_LABEL: &str = "{mark} {name}";
pub const MSG_SEVERAL_SCALES: &str = "varies by scene";
/// The short labels of a pattern's fields over its drawing, where the room is a line's (3391 A).
pub const MSG_STEPS_SHORT_LABEL: &str = "Steps";
pub const MSG_COMPARE_WITH_LABEL: &str = "Compare with";
pub const MSG_TIME_SHORT_LABEL: &str = "Time";
pub const MSG_DIRECTION_SHORT_LABEL: &str = "Direction";
pub const MSG_ENTRY_SHORT_LABEL: &str = "Entry";
pub const MSG_ROLL_ROW_LABEL: &str = "{note:<4} {degree}";
pub const MSG_STEP_HEADING: &str = " Step";
pub const MSG_CC_ROW_LABEL: &str = "{label} ({number})";
/// Each tab of the pattern editor's Munge dialog, by its title.
pub struct MungeTabLabel;

impl MungeTabLabel {
    pub const CLEAR: &'static str = "Clear";
    pub const COPY: &'static str = "Copy";
    pub const RANDOM: &'static str = "Random";
    pub const REVERSE: &'static str = "Reverse";
    pub const ROLL: &'static str = "Roll";
    pub const SHAPE: &'static str = "Shape";
    pub const SPLICE: &'static str = "Splice";
}

/// Each tab of a Chords generator's Pick progression dialog, by its title.
pub struct ProgressionGroupLabel;

impl ProgressionGroupLabel {
    pub const POP_AND_ROCK: &'static str = "Pop and rock";
    pub const BLUES_JAZZ_FOLK_AND_MORE: &'static str = "Blues, jazz, folk and more";
}

/// Each munge's label in the pattern editor's Munge list.
pub struct MungeLabel;

impl MungeLabel {
    pub const REVERSE_AFTER: &'static str = "reverse after (at cursor)";
    pub const REVERSE_BEFORE: &'static str = "reverse before (at cursor)";
    pub const REVERSE: &'static str = "reverse all";
    pub const PIVOT: &'static str = "pivot (at cursor)";
    pub const RANDOMIZE: &'static str = "randomize all";
    pub const COPY_BEFORE_TO_END: &'static str = "copy before to end (at cursor)";
    pub const COPY_AFTER_TO_END: &'static str = "copy after to end (at cursor)";
    pub const COPY_BEFORE_TO_START: &'static str = "copy before to start (at cursor)";
    pub const COPY_AFTER_TO_START: &'static str = "copy after to start (at cursor)";
    pub const RANDOMIZE_AFTER: &'static str = "randomize after (at cursor)";
    pub const RANDOMIZE_BEFORE: &'static str = "randomize before (at cursor)";
    pub const CLEAR_ALL: &'static str = "clear all";
    pub const CLEAR_ALL_BUT_PITCH: &'static str = "clear all except pitch";
    pub const CLEAR_STATEMENTS: &'static str = "clear conditions";
    pub const ROLL_LEFT: &'static str = "roll left (N)";
    pub const ROLL_RIGHT: &'static str = "roll right (N)";
    pub const CLEAR_CHORDS: &'static str = "clear chords";
    pub const MIRROR: &'static str = "mirror";
    pub const INTERLEAVE: &'static str = "interleave (pattern)";
    pub const SMOOTH_CCS: &'static str = "smooth CCs";
    pub const SMOOTH_VELOCITY: &'static str = "smooth velocity";
    pub const SPLICE: &'static str = "splice after (pattern)";
    pub const SPLICE_BEFORE: &'static str = "splice before (pattern)";
    pub const SPLIT: &'static str = "split into new patterns (N)";
    pub const SPLICE_AT_CURSOR: &'static str = "splice (pattern, at cursor)";
    pub const ROLL_LEFT_AT_CURSOR: &'static str = "roll left (at cursor)";
    pub const ROLL_RIGHT_AT_CURSOR: &'static str = "roll right (at cursor)";
    pub const JOIN_NOTES: &'static str = "join repeated notes";
    pub const DIVIDE_NOTES: &'static str = "divide long notes";
    pub const RANDOMIZE_RHYTHM: &'static str = "randomize rhythm";
    pub const RANDOMIZE_PITCHES: &'static str = "randomize pitches";
    pub const REVERSE_PITCHES: &'static str = "reverse pitches";
    pub const CLEAR_EVERY: &'static str = "clear every Nth step (N)";
    pub const CROP: &'static str = "crop (at cursor)";
    pub const HUMANIZE_VELOCITY: &'static str = "humanize velocity (N)";
    pub const INVERT_MELODY: &'static str = "invert melody (at cursor)";
    pub const VOICE_LEADING: &'static str = "apply voice leading (no octave shift)";
    pub const VOICE_LEADING_OCTAVES: &'static str = "apply voice leading (octave shift)";
}
pub const MSG_PATTERN_DIRECTION_OPTION: &str = "from pattern";
pub const MSG_CELL_ROW_LABEL: &str = " Cell";
pub const MSG_AMOUNT_ROW_LABEL: &str = " Amount";
pub const MSG_STEP_NUMBER_ROW_LABEL: &str = "Step";
pub const MSG_GROOVE_LABEL: &str = "Groove";
pub const MSG_GROOVE_OFF_OPTION: &str = "(off: no groove here, whatever else chooses one)";
/// The factory groove that plays straight, as a person reads it wherever it is shown; the file names it "none".
pub const MSG_NO_GROOVE_LABEL: &str = "(no groove)";
pub const MSG_SCALE_PAGE_COMMON: &str = "COMMON";
pub const MSG_SCALE_PAGE_JAZZ_AND_WORLD: &str = "JAZZ & WORLD";
pub const MSG_SCALE_GROUP_MODES: &str = "MODES";
pub const MSG_SCALE_GROUP_MINOR_AND_MAJOR: &str = "MINOR & MAJOR";
pub const MSG_SCALE_GROUP_SYMMETRIC: &str = "SYMMETRIC";
pub const MSG_SCALE_GROUP_PENTATONIC_AND_BLUES: &str = "PENTATONIC & BLUES";
pub const MSG_SCALE_GROUP_MELODIC_MINOR: &str = "MELODIC MINOR";
pub const MSG_SCALE_GROUP_JAZZ: &str = "JAZZ";
pub const MSG_SCALE_GROUP_MIDDLE_EAST_AND_EUROPE: &str = "MIDDLE EAST & EUROPE";
pub const MSG_SCALE_GROUP_EAST_ASIA: &str = "EAST ASIA";
pub const MSG_SCALE_GROUP_INDIA: &str = "INDIA";
pub static MSG_GM_SOUNDS: &[&str] = &["Acoustic Grand Piano", "Bright Acoustic Piano", "Electric Grand Piano", "Honky-tonk Piano", "Electric Piano 1", "Electric Piano 2", "Harpsichord", "Clavinet", "Celesta", "Glockenspiel", "Music Box", "Vibraphone", "Marimba", "Xylophone", "Tubular Bells", "Dulcimer", "Drawbar Organ", "Percussive Organ", "Rock Organ", "Church Organ", "Reed Organ", "Accordion", "Harmonica", "Tango Accordion", "Acoustic Guitar (nylon)", "Acoustic Guitar (steel)", "Electric Guitar (jazz)", "Electric Guitar (clean)", "Electric Guitar (muted)", "Overdriven Guitar", "Distortion Guitar", "Guitar Harmonics", "Acoustic Bass", "Electric Bass (finger)", "Electric Bass (pick)", "Fretless Bass", "Slap Bass 1", "Slap Bass 2", "Synth Bass 1", "Synth Bass 2", "Violin", "Viola", "Cello", "Contrabass", "Tremolo Strings", "Pizzicato Strings", "Orchestral Harp", "Timpani", "String Ensemble 1", "String Ensemble 2", "Synth Strings 1", "Synth Strings 2", "Choir Aahs", "Voice Oohs", "Synth Voice", "Orchestra Hit", "Trumpet", "Trombone", "Tuba", "Muted Trumpet", "French Horn", "Brass Section", "Synth Brass 1", "Synth Brass 2", "Soprano Sax", "Alto Sax", "Tenor Sax", "Baritone Sax", "Oboe", "English Horn", "Bassoon", "Clarinet", "Piccolo", "Flute", "Recorder", "Pan Flute", "Blown Bottle", "Shakuhachi", "Whistle", "Ocarina", "Lead 1 (square)", "Lead 2 (sawtooth)", "Lead 3 (calliope)", "Lead 4 (chiff)", "Lead 5 (charang)", "Lead 6 (voice)", "Lead 7 (fifths)", "Lead 8 (bass and lead)", "Pad 1 (new age)", "Pad 2 (warm)", "Pad 3 (polysynth)", "Pad 4 (choir)", "Pad 5 (bowed)", "Pad 6 (metallic)", "Pad 7 (halo)", "Pad 8 (sweep)", "FX 1 (rain)", "FX 2 (soundtrack)", "FX 3 (crystal)", "FX 4 (atmosphere)", "FX 5 (brightness)", "FX 6 (goblins)", "FX 7 (echoes)", "FX 8 (sci-fi)", "Sitar", "Banjo", "Shamisen", "Koto", "Kalimba", "Bagpipe", "Fiddle", "Shanai", "Tinkle Bell", "Agogo", "Steel Drums", "Woodblock", "Taiko Drum", "Melodic Tom", "Synth Drum", "Reverse Cymbal", "Guitar Fret Noise", "Breath Noise", "Seashore", "Bird Tweet", "Telephone Ring", "Helicopter", "Applause", "Gunshot"];
pub static MSG_GM_FAMILIES: &[&str] = &["Piano", "Chromatic Percussion", "Organ", "Guitar", "Bass", "Strings", "Ensemble", "Brass", "Reed", "Pipe", "Synth Lead", "Synth Pad", "Synth Effects", "Ethnic", "Percussive", "Sound Effects"];
pub const MSG_TRACK_LABEL: &str = "Track";
pub const MSG_DEFAULT_VELOCITY_LABEL: &str = "Default velocity";
/// The settings of an instrument no page shows as one field: its sound and a keyswitch's note.
pub const MSG_INSTRUMENT_SOUND_LABEL: &str = "Sound";
pub const MSG_KEYSWITCH_NOTE_LABEL: &str = "Note";
pub const MSG_LISTED_GENERATOR: &str = "{kind} ({name})";
pub const MSG_GENERATORS_FIELD_LABEL: &str = "Generators";
pub const MSG_EVERY_CLIP_RESTART: &str = "every clip";
pub const MSG_EVERY_CLIP_RESTART_SAID: &str = "starts over with all clips";
pub const MSG_ON_NEW_SCENE_RESTART: &str = "on new scene";
pub const MSG_ON_NEW_SCENE_RESTART_SAID: &str = "starts over with new scenes, not with repeats";
pub const MSG_WHOLE_SONG_RESTART: &str = "whole song";
pub const MSG_WHOLE_SONG_RESTART_SAID: &str = "never starts over";
pub const MSG_NOTHING_STROKE: &str = "nothing";
pub const MSG_DOWN_STROKE: &str = "down";
pub const MSG_UP_STROKE: &str = "up";
pub const MSG_MUTE_STROKE: &str = "mute";
pub const MSG_STAB_STROKE: &str = "stab";
pub const MSG_BASS_STROKE: &str = "bass";
pub const MSG_MUTED_BASS_STROKE: &str = "muted bass";
pub const MSG_ALT_BASS_STROKE: &str = "alt bass";
pub const MSG_SQUEAL_STROKE: &str = "squeal";
pub const MSG_STRING_1_STROKE: &str = "string 1";
pub const MSG_STRING_2_STROKE: &str = "string 2";
pub const MSG_STRING_3_STROKE: &str = "string 3";
pub const MSG_STRING_4_STROKE: &str = "string 4";
pub const MSG_FOLK_STRUM_BAR: &str = "folk strum";
pub const MSG_BOOM_CHICK_BAR: &str = "boom-chick";
pub const MSG_TRAVIS_PICK_BAR: &str = "travis pick";
pub const MSG_CROSSPICK_BAR: &str = "crosspick";
pub const MSG_FOUR_TO_THE_BAR_BAR: &str = "four to the bar";
pub const MSG_BACKBEAT_BAR: &str = "backbeat";
pub const MSG_BACKBEAT_EIGHTHS_BAR: &str = "backbeat eighths";
pub const MSG_SHUFFLE_BAR: &str = "shuffle";
pub const MSG_SCRATCH_BAR: &str = "scratch";
pub const MSG_ALL_DOWN_BAR: &str = "all down";
pub const MSG_ARENA_BAR: &str = "arena";
pub const MSG_CHUG_BAR: &str = "chug";
pub const MSG_GALLOP_BAR: &str = "gallop";
pub const MSG_THRASH_BAR: &str = "thrash";
pub const MSG_TREMOLO_BAR: &str = "tremolo";
pub const MSG_CHIME_BAR: &str = "chime";
pub const MSG_ROLL_UP_BAR: &str = "roll up";
pub const MSG_ROLL_DOWN_BAR: &str = "roll down";
pub const MSG_WHOLE_NOTES_BAR: &str = "whole notes";
pub const MSG_OFFBEAT_STABS_BAR: &str = "offbeat stabs";
pub const MSG_DISCO_BAR: &str = "disco";
pub const MSG_PEDAL_RIFF_BAR: &str = "pedal riff";
pub const MSG_POWER_GROOVE_BAR: &str = "power groove";
pub const MSG_FIVE_BEAT_BAR: &str = "five beat";
pub const MSG_STRUM_AND_CLICK_BAR: &str = "strum and click";
pub const MSG_SLOW_PICK_BAR: &str = "slow pick";
pub const MSG_FOUR_STOMPS_BAR: &str = "four stomps";
pub const MSG_PICK_THEN_STRUM_BAR: &str = "pick, then strum";
pub const MSG_OPEN_G_STRUM: &str = "open G strum";
pub const MSG_OPEN_D_STRUM: &str = "open D strum";
pub const MSG_DADGAD_STRUM: &str = "DADGAD strum";
pub const MSG_SIXTEENTH_TRIPLET_NAME: &str = "1/16 triplet";
pub const MSG_DOTTED_SIXTEENTH_NAME: &str = "dotted 1/16";
pub const MSG_EIGHTH_TRIPLET_NAME: &str = "1/8 triplet";
pub const MSG_DOTTED_EIGHTH_NAME: &str = "dotted 1/8";
pub const MSG_QUARTER_TRIPLET_NAME: &str = "1/4 triplet";
pub const MSG_OFF_ENGINE: &str = "Off";
pub const MSG_MIDI_ENGINE: &str = "MIDI";
pub const MSG_MIDI_ENGINE_HEADING: &str = "MIDI";
pub const MSG_FLUIDSYNTH_ENGINE: &str = "Sampled (FluidSynth)";
pub const MSG_FLUIDSYNTH_ENGINE_HEADING: &str = "FLUIDSYNTH";
pub const MSG_BUILT_IN_SYNTH_ENGINE: &str = "Synth";
pub const MSG_BUILT_IN_SYNTH_ENGINE_HEADING: &str = "SYNTH";
pub const MSG_OTHER_TRACK_ENGINE: &str = "Use from other track";
pub const MSG_OTHER_TRACK_ENGINE_HEADING: &str = "OTHER TRACK";
pub const MSG_PLUGIN_ENGINE: &str = "Plugin (VST3)";
pub const MSG_PLUGIN_ENGINE_HEADING: &str = "PLUGIN";
/// The Plugin field: its label, and a plugin the set names that this computer does not have.
pub const MSG_PLUGIN_LABEL: &str = "Plugin";
pub const MSG_PLUGIN_NOT_INSTALLED: &str = "{name} (not installed)";
/// Why each engine is drawn as its values, or not at all.
pub const MSG_OFF_ENGINE_NOT_DRAWN: &str = "An instrument that is Off has no sound and no settings.";
pub const MSG_MIDI_ENGINE_AS_VALUES: &str =
    "The sound is made outside the program, which knows only the Device and the Channel.";
pub const MSG_FLUIDSYNTH_ENGINE_AS_VALUES: &str =
    "The sound is a recording in the sound font, which the program names and plays but whose samples it does not read.";
pub const MSG_BUILT_IN_SYNTH_ENGINE_NOT_DRAWN: &str = "The built-in synth is drawn by each of its parts.";
pub const MSG_OTHER_TRACK_ENGINE_AS_VALUES: &str =
    "The sound is the other track's, which is drawn on that track's own page.";
pub const MSG_PLUGIN_ENGINE_AS_VALUES: &str =
    "The sound is made by the plugin, whose settings are changed in its own window.";
pub const MSG_LFO_TYPE_SHOWN_LABEL: &str = "Type";
pub const MSG_DEGREE_PATTERN_ROW_LABEL: &str = "Degree";
pub const MSG_GATE_PATTERN_ROW_LABEL: &str = "Gate";
pub const MSG_DOT_PATTERN_ROW_LABEL: &str = "Dot";
pub const MSG_ACCIDENTAL_PATTERN_ROW_LABEL: &str = "#/b";
pub const MSG_OCTAVE_PATTERN_ROW_LABEL: &str = "Octave";
pub const MSG_CHORD_PATTERN_ROW_LABEL: &str = "Chord";
pub const MSG_INVERSION_PATTERN_ROW_LABEL: &str = "Inversion";
pub const MSG_DOUBLE_PATTERN_ROW_LABEL: &str = "Double";
pub const MSG_OMIT_PATTERN_ROW_LABEL: &str = "Omit";
pub const MSG_BASS_PATTERN_ROW_LABEL: &str = "Bass";
pub const MSG_BASS_OCTAVE_PATTERN_ROW_LABEL: &str = "Bass Octave";
pub const MSG_TENSION_PATTERN_ROW_LABEL: &str = "Tension";
pub const MSG_CHORD_SCALE_PATTERN_ROW_LABEL: &str = "Scale";
pub const MSG_VELOCITY_PATTERN_ROW_LABEL: &str = "Velocity";
pub const MSG_ACCENT_PATTERN_ROW_LABEL: &str = "Accent";
pub const MSG_PROBABILITY_PATTERN_ROW_LABEL: &str = "Probability";
pub const MSG_GLIDE_PATTERN_ROW_LABEL: &str = "Glide";
pub const MSG_TIE_PATTERN_ROW_LABEL: &str = "Tie";
pub const MSG_RATCHET_PATTERN_ROW_LABEL: &str = "Ratchet";
pub const MSG_RATCHET_OFFSET_PATTERN_ROW_LABEL: &str = "Ratchet Offset";
pub const MSG_GRAB_PATTERN_ROW_LABEL: &str = "Grab";
pub const MSG_KEYSWITCH_PATTERN_ROW_LABEL: &str = "Keyswitch";
pub const MSG_CC1_PATTERN_ROW_LABEL: &str = "CC 1";
pub const MSG_CC2_PATTERN_ROW_LABEL: &str = "CC 2";
pub const MSG_CC3_PATTERN_ROW_LABEL: &str = "CC 3";
pub const MSG_CC4_PATTERN_ROW_LABEL: &str = "CC 4";
pub const MSG_SLIDE_PATTERN_ROW_LABEL: &str = "Slide";
pub const MSG_AD_NOTE_PATTERN_ROW_LABEL: &str = "Note+=AD";
pub const MSG_BD_NOTE_PATTERN_ROW_LABEL: &str = "Note+=BD";
pub const MSG_CD_NOTE_PATTERN_ROW_LABEL: &str = "Note+=CD";
pub const MSG_DD_NOTE_PATTERN_ROW_LABEL: &str = "Note+=DD";
pub const MSG_ED_NOTE_PATTERN_ROW_LABEL: &str = "Note+=ED";
pub const MSG_FD_NOTE_PATTERN_ROW_LABEL: &str = "Note+=FD";
pub const MSG_GD_NOTE_PATTERN_ROW_LABEL: &str = "Note+=GD";
pub const MSG_HD_NOTE_PATTERN_ROW_LABEL: &str = "Note+=HD";
pub const MSG_AD_VELOCITY_PATTERN_ROW_LABEL: &str = "Vel+=AD";
pub const MSG_BD_VELOCITY_PATTERN_ROW_LABEL: &str = "Vel+=BD";
pub const MSG_CD_VELOCITY_PATTERN_ROW_LABEL: &str = "Vel+=CD";
pub const MSG_DD_VELOCITY_PATTERN_ROW_LABEL: &str = "Vel+=DD";
pub const MSG_ED_VELOCITY_PATTERN_ROW_LABEL: &str = "Vel+=ED";
pub const MSG_FD_VELOCITY_PATTERN_ROW_LABEL: &str = "Vel+=FD";
pub const MSG_GD_VELOCITY_PATTERN_ROW_LABEL: &str = "Vel+=GD";
pub const MSG_HD_VELOCITY_PATTERN_ROW_LABEL: &str = "Vel+=HD";
pub const MSG_AD_RESET_PATTERN_ROW_LABEL: &str = "Reset AD";
pub const MSG_BD_RESET_PATTERN_ROW_LABEL: &str = "Reset BD";
pub const MSG_CD_RESET_PATTERN_ROW_LABEL: &str = "Reset CD";
pub const MSG_DD_RESET_PATTERN_ROW_LABEL: &str = "Reset DD";
pub const MSG_ED_RESET_PATTERN_ROW_LABEL: &str = "Reset ED";
pub const MSG_FD_RESET_PATTERN_ROW_LABEL: &str = "Reset FD";
pub const MSG_GD_RESET_PATTERN_ROW_LABEL: &str = "Reset GD";
pub const MSG_HD_RESET_PATTERN_ROW_LABEL: &str = "Reset HD";
pub const MSG_STOP_C1_PATTERN_ROW_LABEL: &str = "c1";
pub const MSG_STOP_C2_PATTERN_ROW_LABEL: &str = "c2";
pub const MSG_STOP_C3_PATTERN_ROW_LABEL: &str = "c3";
pub const MSG_STOP_C4_PATTERN_ROW_LABEL: &str = "c4";
pub const MSG_STOP_C5_PATTERN_ROW_LABEL: &str = "c5";
pub const MSG_RESTART_C1_PATTERN_ROW_LABEL: &str = "c1";
pub const MSG_RESTART_C2_PATTERN_ROW_LABEL: &str = "c2";
pub const MSG_RESTART_C3_PATTERN_ROW_LABEL: &str = "c3";
pub const MSG_RESTART_C4_PATTERN_ROW_LABEL: &str = "c4";
pub const MSG_RESTART_C5_PATTERN_ROW_LABEL: &str = "c5";
pub const MSG_MUTE_C1_PATTERN_ROW_LABEL: &str = "c1";
pub const MSG_MUTE_C2_PATTERN_ROW_LABEL: &str = "c2";
pub const MSG_MUTE_C3_PATTERN_ROW_LABEL: &str = "c3";
pub const MSG_MUTE_C4_PATTERN_ROW_LABEL: &str = "c4";
pub const MSG_MUTE_C5_PATTERN_ROW_LABEL: &str = "c5";
pub const MSG_DENSITY_SHAPE: &str = "Density";
pub const MSG_SWELL_SHAPE: &str = "Swell";
pub const MSG_ARTICULATE_SHAPE: &str = "Articulate";
pub const MSG_START_SHAPE_PART: &str = "Start";
pub const MSG_END_SHAPE_PART: &str = "End";
pub const MSG_OVER_SHAPE_PART: &str = "Over";
pub const MSG_THEN_SHAPE_PART: &str = "Then";
pub const MSG_DENSITY_START_LABEL: &str = "Density start";
pub const MSG_DENSITY_END_LABEL: &str = "Density end";
pub const MSG_DENSITY_OVER_LABEL: &str = "Density over";
pub const MSG_DENSITY_THEN_LABEL: &str = "Density then";
pub const MSG_SWELL_START_LABEL: &str = "Swell start";
pub const MSG_SWELL_END_LABEL: &str = "Swell end";
pub const MSG_SWELL_OVER_LABEL: &str = "Swell over";
pub const MSG_SWELL_THEN_LABEL: &str = "Swell then";
pub const MSG_ARTICULATE_START_LABEL: &str = "Articulate start";
pub const MSG_ARTICULATE_END_LABEL: &str = "Articulate end";
pub const MSG_ARTICULATE_OVER_LABEL: &str = "Articulate over";
pub const MSG_ARTICULATE_THEN_LABEL: &str = "Articulate then";
pub const MSG_RAMP_IN_HEADING: &str = "Ramp In";
pub const MSG_RAMP_OUT_HEADING: &str = "Ramp Out";
pub const MSG_START_RAMP_PART: &str = "Start";
pub const MSG_END_RAMP_PART: &str = "End";
pub const MSG_OVER_RAMP_PART: &str = "Over";
pub const MSG_APPLY_RAMP_PART: &str = "Apply";
pub const MSG_FADE_IN_HEADING: &str = "Fade In";
pub const MSG_FADE_OUT_HEADING: &str = "Fade Out";
pub const MSG_FADE_IN_START_LABEL: &str = "Fade in start";
pub const MSG_FADE_IN_END_LABEL: &str = "Fade in end";
pub const MSG_FADE_IN_OVER_LABEL: &str = "Fade in over";
pub const MSG_FADE_IN_APPLY_LABEL: &str = "Fade in apply";
pub const MSG_FADE_OUT_START_LABEL: &str = "Fade out start";
pub const MSG_FADE_OUT_END_LABEL: &str = "Fade out end";
pub const MSG_FADE_OUT_OVER_LABEL: &str = "Fade out over";
pub const MSG_FADE_OUT_APPLY_LABEL: &str = "Fade out apply";
pub const MSG_ONCE_FADE_APPLY: &str = "once";
pub const MSG_EACH_TIME_FADE_APPLY: &str = "each time";
pub const MSG_FADES_REMARK: &str = "Fade effects do not apply to MIDI exports or to MIDI devices without an audio input";
pub const MSG_MAJOR_CHORD_SAID: &str = "major";
pub const MSG_MINOR_CHORD_SAID: &str = "minor";
pub const MSG_SUS2_CHORD_SAID: &str = "sus2";
pub const MSG_SUS4_CHORD_SAID: &str = "sus4";
pub const MSG_DIMINISHED_CHORD_SAID: &str = "diminished";
pub const MSG_AUGMENTED_CHORD_SAID: &str = "augmented";
pub const MSG_POWER_CHORD_SAID: &str = "power chord";
pub const MSG_MAJOR6_CHORD_SAID: &str = "six chord";
pub const MSG_MINOR6_CHORD_SAID: &str = "minor six chord";
pub const MSG_DOMINANT7_CHORD_SAID: &str = "dominant seven";
pub const MSG_MAJOR7_CHORD_SAID: &str = "major seven";
pub const MSG_MINOR7_CHORD_SAID: &str = "minor seven";
pub const MSG_MINOR_MAJOR7_CHORD_SAID: &str = "minor-maj seven";
pub const MSG_DIMINISHED7_CHORD_SAID: &str = "dim seven";
pub const MSG_HALF_DIMINISHED7_CHORD_SAID: &str = "half-diminished";
pub const MSG_AUGMENTED7_CHORD_SAID: &str = "augmented seven";
pub const MSG_AUGMENTED_MAJOR7_CHORD_SAID: &str = "aug major seven";
pub const MSG_DOMINANT7_SUS4_CHORD_SAID: &str = "seven sus4";
pub const MSG_ADD9_CHORD_SAID: &str = "add nine";
pub const MSG_MINOR_ADD9_CHORD_SAID: &str = "minor add nine";
pub const MSG_DOMINANT9_CHORD_SAID: &str = "dominant nine";
pub const MSG_MAJOR9_CHORD_SAID: &str = "major nine";
pub const MSG_MINOR9_CHORD_SAID: &str = "minor nine";
pub const MSG_DOMINANT11_CHORD_SAID: &str = "dominant eleven";
pub const MSG_MAJOR11_CHORD_SAID: &str = "major eleven";
pub const MSG_MINOR11_CHORD_SAID: &str = "minor eleven";
pub const MSG_DOMINANT13_CHORD_SAID: &str = "dom. thirteen";
pub const MSG_MAJOR13_CHORD_SAID: &str = "major thirteen";
pub const MSG_MINOR13_CHORD_SAID: &str = "minor thirteen";
pub const MSG_SCALE_FIFTH_CHORD_SAID: &str = "root and fifth from the scale";
pub const MSG_SCALE_TRIAD_CHORD_SAID: &str = "triad from the scale";
pub const MSG_SCALE_SEVENTH_CHORD_SAID: &str = "seventh from the scale";
pub const MSG_SCALE_NINTH_CHORD_SAID: &str = "ninth from the scale";
pub const MSG_SCALE_ELEVENTH_CHORD_SAID: &str = "eleventh from the scale";
pub const MSG_SCALE_THIRTEENTH_CHORD_SAID: &str = "thirteenth from the scale";
pub const MSG_OCTAVE_CHORD_SAID: &str = "octave";
pub const MSG_MINOR_THIRD_CHORD_SAID: &str = "minor 3rd";
pub const MSG_MAJOR_THIRD_CHORD_SAID: &str = "major 3rd";
pub const MSG_FOURTH_CHORD_SAID: &str = "perfect 4th";
pub const MSG_MINOR_SIXTH_CHORD_SAID: &str = "minor 6th";
pub const MSG_MAJOR_SIXTH_CHORD_SAID: &str = "major 6th";
pub const MSG_LOW_UP_DOUBLING: &str = "low +8";
pub const MSG_ALL_UP_DOUBLING: &str = "all +8";
pub const MSG_ALL_DOWN_DOUBLING: &str = "all -8";
pub const MSG_TOP_DOWN_DOUBLING: &str = "top -8";
pub const MSG_DOTTED_DOT_NAME: &str = " dotted";
pub const MSG_TRIPLET_DOT_NAME: &str = " triplet";
pub const MSG_SCALES_ITEM_WORD: &str = "scale";
pub const MSG_PATTERNS_ITEM_WORD: &str = "pattern";
pub const MSG_GROOVES_ITEM_WORD: &str = "groove";
pub const MSG_SONGS_ITEM_WORD: &str = "song";
pub const MSG_TRACKS_ITEM_WORD: &str = "track";
pub const MSG_DRAWS_ITEM_WORD: &str = "draw";
pub const MSG_BASICS_SECTION_NAME: &str = "Basics";
pub const MSG_CHORD_SECTION_NAME: &str = "Chord";
pub const MSG_TIMING_SECTION_NAME: &str = "Timing";
pub const MSG_KEYSWITCH_SECTION_NAME: &str = "Keyswitch";
pub const MSG_ADVANCED_SECTION_NAME: &str = "Advanced";
pub const MSG_CCS_SECTION_NAME: &str = "CCs";
pub const MSG_USE_DRAWS_SECTION_NAME: &str = "Use Draws";
pub const MSG_STOP_WHEN_SECTION_NAME: &str = "Stop When";
pub const MSG_RESTART_WHEN_SECTION_NAME: &str = "Restart When";
pub const MSG_MUTE_WHEN_SECTION_NAME: &str = "Mute When";
pub const MSG_WHOLE_HALF_DIMINISHED_SHORT_NAME: &str = "whole half dim";
pub const MSG_HALF_WHOLE_DIMINISHED_SHORT_NAME: &str = "half whole dim";
pub const MSG_LYDIAN_DOMINANT_SHORT_NAME: &str = "lydian dom";
pub const MSG_BEBOP_DOMINANT_SHORT_NAME: &str = "bebop dom";
pub const MSG_PHRYGIAN_DOMINANT_SHORT_NAME: &str = "phrygian dom";
