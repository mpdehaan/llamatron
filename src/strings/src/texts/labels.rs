// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The labels the pages show beside their fields and over their columns; the song wizard's are in song_wizard.rs and
//! the built-in synths' in synths.rs.


pub static DRAW_NOTE_ROWS: &[(&str, &str)] = &[("AD", file_format::Row::AD_NOTE), ("BD", file_format::Row::BD_NOTE), ("CD", file_format::Row::CD_NOTE), ("DD", file_format::Row::DD_NOTE), ("ED", file_format::Row::ED_NOTE), ("FD", file_format::Row::FD_NOTE), ("GD", file_format::Row::GD_NOTE), ("HD", file_format::Row::HD_NOTE)];
pub static DRAW_RESET_ROWS: &[(&str, &str)] = &[("AD", file_format::Row::AD_RESET), ("BD", file_format::Row::BD_RESET), ("CD", file_format::Row::CD_RESET), ("DD", file_format::Row::DD_RESET), ("ED", file_format::Row::ED_RESET), ("FD", file_format::Row::FD_RESET), ("GD", file_format::Row::GD_RESET), ("HD", file_format::Row::HD_RESET)];
pub static DRAW_VELOCITY_ROWS: &[(&str, &str)] = &[("AD", file_format::Row::AD_VELOCITY), ("BD", file_format::Row::BD_VELOCITY), ("CD", file_format::Row::CD_VELOCITY), ("DD", file_format::Row::DD_VELOCITY), ("ED", file_format::Row::ED_VELOCITY), ("FD", file_format::Row::FD_VELOCITY), ("GD", file_format::Row::GD_VELOCITY), ("HD", file_format::Row::HD_VELOCITY)];
pub static STATEMENT_ROWS: &[(&str, &[&str])] = &[(file_format::StepStatement::STOP, &[file_format::Row::STOP_C1, file_format::Row::STOP_C2, file_format::Row::STOP_C3, file_format::Row::STOP_C4, file_format::Row::STOP_C5]), (file_format::LfoSetting::RESTART, &[file_format::Row::RESTART_C1, file_format::Row::RESTART_C2, file_format::Row::RESTART_C3, file_format::Row::RESTART_C4, file_format::Row::RESTART_C5]), (file_format::TrackSetting::MUTE, &[file_format::Row::MUTE_C1, file_format::Row::MUTE_C2, file_format::Row::MUTE_C3, file_format::Row::MUTE_C4, file_format::Row::MUTE_C5])];
/// Each visualizer mode by its name in a file, with its name on screen.
pub static MSG_VISUALIZER_MODE_NAMES: &[(&str, &str)] = &[
    (visualizer_names::LAVA_LAMP, "Lava lamp"),
    (visualizer_names::PIANO_ROLL, "Piano roll"),
    (visualizer_names::SPECTRUM, "Spectrum"),
    (visualizer_names::LLAMAS, "Llamas"),
    (visualizer_names::HYPERCUBE, "Hypercube"),
    (visualizer_names::PIPES, "Pipes"),
    (visualizer_names::PLASMA, "Plasma"),
    (visualizer_names::MAZE, "Maze"),
    (visualizer_names::MYSTIFY, "Mystify"),
    (visualizer_names::LASER_LLAMA, "Laser Llama"),
    (visualizer_names::MANDELBROT, "Mandelbrot"),
    (visualizer_names::DIGITAL_RAIN, "Digital rain"),
    (visualizer_names::CYCLE, "Cycle"),
];
pub static MSG_QUIT_BUTTONS: &[&str] = &["Quit without saving", "Save, then Quit", "CANCEL"];
pub const MSG_OK_BUTTON: &str = "OK";
pub static MSG_OK_CANCEL_BUTTONS: &[&str] = &["OK", "CANCEL"];
pub static MSG_CONFIRM_BUTTONS: &[&str] = &["YES", "NO"];
pub const MSG_RESET_LABEL: &str = "Reset {name}";
pub const MSG_SONG_OPTION: &str = "(song)";
pub const MSG_SCENE_OPTION: &str = "from scene";
pub const MSG_NAME_LABEL: &str = "Name";
pub const MSG_SCALE_LABEL: &str = "Scale";
pub const MSG_TEMPO_LABEL: &str = "Tempo";
pub const MSG_TIME_SIGNATURE_LABEL: &str = "Time signature";
pub const MSG_ENTRY_SIZE_LABEL: &str = "Entry size";
pub static MSG_RAMP_HEADINGS: &[(&str, &str)] = &[(file_format::RampWay::IN, "Ramp In"), (file_format::RampWay::OUT, "Ramp Out")];
pub static MSG_RAMP_PART_LABELS: &[(&str, &str)] = &[(file_format::RampPart::START, "Start"), (file_format::RampPart::END, "End"), (file_format::RampPart::OVER, "Over")];
pub static MSG_TEMPO_RAMP_LABELS: &[(&[&str], &str)] = &[(&[file_format::RampWay::IN, file_format::RampPart::START], "Tempo in start"), (&[file_format::RampWay::IN, file_format::RampPart::END], "Tempo in end"), (&[file_format::RampWay::IN, file_format::RampPart::OVER], "Tempo in over"), (&[file_format::RampWay::OUT, file_format::RampPart::START], "Tempo out start"), (&[file_format::RampWay::OUT, file_format::RampPart::END], "Tempo out end"), (&[file_format::RampWay::OUT, file_format::RampPart::OVER], "Tempo out over")];
pub const MSG_VELOCITY_PERCENT_LABEL: &str = "Velocity";
pub static MSG_VELOCITY_RAMP_LABELS: &[(&[&str], &str)] = &[(&[file_format::RampWay::IN, file_format::RampPart::START], "Velocity in start"), (&[file_format::RampWay::IN, file_format::RampPart::END], "Velocity in end"), (&[file_format::RampWay::IN, file_format::RampPart::OVER], "Velocity in over"), (&[file_format::RampWay::OUT, file_format::RampPart::START], "Velocity out start"), (&[file_format::RampWay::OUT, file_format::RampPart::END], "Velocity out end"), (&[file_format::RampWay::OUT, file_format::RampPart::OVER], "Velocity out over")];
pub const MSG_REPEAT_LABEL: &str = "Repeat";
pub const MSG_PATTERNS_LABEL: &str = "Patterns";
pub const MSG_PATTERN_ORDER_LABEL: &str = "Pattern order";
pub const MSG_ADD_PATTERN_TITLE: &str = "Add Pattern";
pub static MSG_ADD_PATTERN_CHOICES: &[&str] = &["Choose an existing pattern", "New pattern"];
pub static MSG_PATTERN_ORDER_NAMES: &[(&str, &str)] = &[(file_format::Direction::FORWARD, file_format::Direction::FORWARD), (file_format::Direction::REVERSE_A, "reverse a"), (file_format::Direction::REVERSE_B, "reverse b"), (file_format::Direction::ALTERNATE, file_format::Direction::ALTERNATE), (file_format::Direction::PENDULUM, file_format::Direction::PENDULUM), (file_format::Direction::RANDOM, file_format::Direction::RANDOM), (file_format::PatternOrder::FIRST_THEN_RANDOM, "first, then random")];
pub const MSG_LOOP_LABEL: &str = "Loop";
pub const MSG_DIRECTION_LABEL: &str = "Step direction";
pub const MSG_MORPH_TO_LABEL: &str = "Morph to";
pub const MSG_MORPH_DIRECTION_LABEL: &str = "Morph direction";
pub const MSG_GRAB_TRACK_LABEL: &str = "Grab track";
pub const MSG_LISTEN_LABEL: &str = "Listen";
pub const MSG_STOP_LISTENING_LABEL: &str = "Stop";
pub const MSG_FOLLOW_ACTION_LABEL: &str = "Follow action";
pub const MSG_DEFAULT_FOLLOW_ACTION_LABEL: &str = "Follow action";
pub static MSG_FOLLOW_ACTION_NAMES: &[(&str, &str)] = &[(file_format::FollowAction::WITH_SCENE, "With Scene"), (file_format::FollowAction::NEXT, "Next"), (file_format::InstrumentKind::OFF, "Off")];
pub const MSG_LAUNCH_TOGETHER_LABEL: &str = "Launch together";
pub const MSG_SCENE_SECTION_LABEL: &str = "Section";
pub const MSG_NO_FILE_CRUMB: &str = "(unsaved)";
pub const MSG_EDITING_CAPTION: &str = "EDITING {what}: {name}";
/// A generator built into a track or a clip, which has no name: what holds it, its name, and the generator's kind.
pub const MSG_EDITING_BUILT_IN_CAPTION: &str = "EDITING {kind} {name} {what}";
pub const MSG_TRACK_CAPTION_NAME: &str = "({name})";
pub static MSG_CAPTION_WORDS: &[(&str, &str)] = &[(file_format::Section::SONGS, spec::SONG), (file_format::Section::PATTERNS, file_format::ClipSlotSetting::PATTERN), (file_format::Section::CHAINS, file_format::FileLayout::CHAIN), (file_format::Section::SCALES, file_format::SongSetting::SCALE), (file_format::Section::GROOVES, file_format::SongSetting::GROOVE), (file_format::TrackSetting::INSTRUMENT, file_format::TrackSetting::INSTRUMENT),(file_format::Section::TRACKS, file_format::FileLayout::TRACK)];
pub const MSG_SCENE_CAPTION_WORD: &str = "scene";
pub const MSG_CLIP_CAPTION_WORD: &str = "clip";
pub const MSG_CLIP_CAPTION_NAME: &str = "({scene}, {track})";
pub const MSG_SET_CRUMB: &str = "set: {file}";
pub const MSG_SONG_CRUMB: &str = "song: {song}";
pub const MSG_CLIP_CRUMB: &str = "clip: ({scene}, {track})";
pub const MSG_SCENE_CRUMB: &str = "scene: {name}";
pub const MSG_TRACK_CRUMB: &str = "track: {name}";
pub const MSG_PATTERN_CRUMB: &str = "pattern: {name}";
pub const MSG_PREVIEW_PATTERN_CRUMB: &str = "preview pattern";
pub const MSG_ITEM_CRUMB: &str = "{name}";
pub struct PageName;

impl PageName {
    pub const FILE: &'static str = "File/Global";
    pub const SONGS: &'static str = "Songs";
    pub const WIZARD: &'static str = "Wizard";
    pub const PATTERNS: &'static str = "Patterns";
    pub const GENERATORS: &'static str = "Generators";
    pub const SCALES: &'static str = "Scales";
    pub const GROOVES: &'static str = "Grooves";
    pub const MIXERS: &'static str = "Mixers";
    pub const DRAWS: &'static str = "Draws";
    pub const ARRANGE: &'static str = "Arrange";
    pub const SAVE: &'static str = "Save";
    pub const OPEN: &'static str = "Open";
    pub const EXPORT: &'static str = "Export";
    pub const IMPORT: &'static str = "Load MIDI";
    pub const UNDO: &'static str = "Undo";
    pub const REDO: &'static str = "Redo";
    pub const QUIT: &'static str = "Quit";
    pub const HELP: &'static str = "Help";
    pub const ABOUT: &'static str = "About";
}

pub struct Crumb;

impl Crumb {
    pub const MAIN_SCREEN: &'static str = "MAIN SCREEN";
    pub const FILE: &'static str = "FILE/GLOBAL";
    pub const SONGS: &'static str = "SONGS";
    pub const WIZARD: &'static str = "SONG WIZARD";
    pub const NOTES: &'static str = "NOTES";
    pub const OPEN: &'static str = "OPEN";
    pub const IMPORT_MIDI: &'static str = "IMPORT MIDI";
    pub const PATTERNS: &'static str = "PATTERNS";
    pub const GENERATORS: &'static str = "GENERATORS";
    pub const CHORDS: &'static str = "CHORDS";
    pub const VOICE_LEADING: &'static str = "VOICE LEADING";
    pub const STEPS: &'static str = "STEPS";
    pub const STROKES: &'static str = "STROKES";
    pub const OFFSETS: &'static str = "OFFSETS";
    pub const SCALES: &'static str = "SCALES";
    pub const GROOVES: &'static str = "GROOVES";
    pub const MIXERS: &'static str = "MIXERS";
    pub const DRAWS: &'static str = "DRAWS";
    pub const ARRANGE: &'static str = "ARRANGE";
    pub const EXPORT: &'static str = "EXPORT";
}

pub static MSG_DIRECTION_NAMES: &[(&str, &str)] = &[(file_format::Direction::FORWARD, "first step to last"), (file_format::Direction::REVERSE_A, "step 1, then backward from the last"), (file_format::Direction::REVERSE_B, "last step to first"), (file_format::Direction::ALTERNATE, "forward, then reverse"), (file_format::Direction::PENDULUM, "forward and back without repeating the ends"), (file_format::Direction::RANDOM, "any step"), (file_format::Direction::BROWNIAN, "on 50%, back 25%, stay 25%"), (file_format::Direction::EITHERWAY, "on or back, 50% each")];
pub struct Column;

impl Column {
    pub const NAME: &'static str = "NAME";
    pub const NOTE: &'static str = "NOTE";
    pub const TYPE: &'static str = "TYPE";
    pub const SELECT_QUALITY: &'static str = "SELECT QUALITY";
    pub const INVERSION: &'static str = "INV.";
    pub const DOUBLE: &'static str = "DOUBLE";
    pub const TENSIONS: &'static str = "TENS.";
    pub const BORROW_SCALE: &'static str = "BORROW FROM SCALE";
    pub const STEPS: &'static str = "STEPS";
    pub const TRACKS: &'static str = "TRACKS";
    pub const TIME: &'static str = "TIME";
    pub const USED: &'static str = "USED";
    pub const KIND: &'static str = "KIND";
    pub const SCALE: &'static str = "SCALE";
    pub const CURRENT: &'static str = "CURRENT";
    pub const TEMPO: &'static str = "TEMPO";
    pub const SCENES: &'static str = "SCENES";
    pub const NOTES: &'static str = "NOTES";
    pub const STEP: &'static str = "STEP";
    pub const ORDER: &'static str = "ORDER";
    pub const CHAIN: &'static str = "CHAIN";
    pub const EVERY: &'static str = "EVERY";
    pub const RANGE: &'static str = "RANGE";
    pub const SOURCE: &'static str = "SOURCE";
    pub const SPREAD: &'static str = "SPREAD";
    pub const RHYTHM: &'static str = "RHYTHM";
    pub const CHORDS: &'static str = "CHORDS";
    pub const DIRECTION: &'static str = "DIRECTION";
    pub const CELLS: &'static str = "CELLS";
    pub const CELL: &'static str = "CELL";
    pub const FROM: &'static str = "FROM";
    pub const DEVICE: &'static str = "DEVICE";
    pub const CHANNEL: &'static str = "CH";
    pub const SELECT_PATTERN: &'static str = "SELECT PATTERN";
    pub const SELECT_SONG: &'static str = "SELECT SONG";
    pub const SELECT_SCALE: &'static str = "SELECT SCALE";
    pub const SELECT_GROOVE: &'static str = "SELECT GROOVE";
    pub const SELECT_ANY_GENERATOR: &'static str = "SELECT GENERATOR";
    pub const SELECT_FILE: &'static str = "SELECT FILE";
}

pub const MSG_GENRE_LABEL: &str = "Genre";
pub const MSG_SUBGENRE_LABEL: &str = "Subgenre";
pub const MSG_LIVE_RESPONSIVENESS_LABEL: &str = "Live response";
pub const MSG_PREVIEW_INSTRUMENT_LABEL: &str = "Default Preview Instrument";
pub const MSG_PREVIEW_INSTRUMENT_UNSET: &str = "(Basic)";
pub static MSG_LIVE_RESPONSIVENESS_NAMES: &[(&str, &str)] = &[(file_format::LiveResponsiveness::NEXT_BAR, "next bar"), (file_format::LiveResponsiveness::CLIP_RESTART, "clip restart"), (file_format::LiveResponsiveness::ASAP, "ASAP")];
pub const MSG_TITLE_LABEL: &str = "Title";
pub const MSG_AUTHOR_LABEL: &str = "Author";
pub const MSG_STEP_SIZE_LABEL: &str = "Step size";
pub const MSG_DEFAULT_OCTAVE_LABEL: &str = "Octave";
pub const MSG_DEFAULT_DRUM_OCTAVE_LABEL: &str = "Drum octave";
pub const MSG_OCTAVE_LABELS_LABEL: &str = "Octave labels";
pub const MSG_VISUALIZER_LABEL: &str = "Visualizer";
pub const MSG_SETS_VISUALIZER_CHOICE: &str = "from set";
pub const MSG_NEW_SET_BUTTON: &str = "New";
pub const MSG_SAVE_AS_BUTTON: &str = "Save As";
pub const MSG_FILE_TAB: &str = "File";
pub const MSG_SONG_TAB: &str = "Song";
/// The song wizard's page: its tabs, its fields, its buttons and what its summary shows.
pub const MSG_WIZARD_GENRE_TAB: &str = "Genre";
pub const MSG_WIZARD_COMPOSITION_TAB: &str = "Composition";
pub const MSG_WIZARD_APPLY_TAB: &str = "Apply";
pub const MSG_WIZARD_CAPTION: &str = "NEW SONG WIZARD: {name}";
pub const MSG_WIZARD_KEY_LABEL: &str = "Key";
pub const MSG_WIZARD_FORM_LABEL: &str = "Form";
pub const MSG_WIZARD_KEY_SHOWN: &str = "{root} {kind}";
pub const MSG_WIZARD_TEMPO_RANGE: &str = "the subgenre's tempo: {lowest} to {highest}";
pub const MSG_WIZARD_ANOTHER_TAKE_BUTTON: &str = "Another Take";
pub const MSG_WIZARD_APPLY_BUTTON: &str = "Apply";
pub const MSG_WIZARD_FORM_TAB: &str = "Form";
pub const MSG_WIZARD_BAND_TAB: &str = "Band";
/// The nodes of the song wizard's trees, and the headings of their panels.
pub const MSG_WIZARD_SONG_NODE: &str = "Song";
pub const MSG_WIZARD_BAND_NODE: &str = "Band";
pub const MSG_WIZARD_DRUMS_NODE: &str = "drums";
pub const MSG_WIZARD_CHORDS_NODE: &str = "Chords";
pub const MSG_WIZARD_MAIN_IDEA_NODE: &str = "Main idea";
pub const MSG_WIZARD_SECTION_NODE: &str = "{part}-{number}";
pub const MSG_WIZARD_MELODY_NODE: &str = "{part} melody";
pub const MSG_WIZARD_STATEMENT_NODE: &str = "{part} statement";
pub const MSG_WIZARD_GENRE_HEADING: &str = "GENRE";
pub const MSG_WIZARD_SONG_HEADING: &str = "THE SONG";
pub const MSG_WIZARD_BAND_HEADING: &str = "THE BAND";
pub const MSG_WIZARD_APPLY_HEADING: &str = "APPLY";
/// The song wizard's fields.
pub const MSG_WIZARD_ARC_LABEL: &str = "Arc";
pub const MSG_WIZARD_CONTRAST_LABEL: &str = "Contrast";
/// The song panel's choices of the kind of song, the key change and the four strengths of contrast, and each choice's
/// name.
pub const MSG_WIZARD_KIND_OF_SONG_LABEL: &str = "Kind";
pub const MSG_WIZARD_KEY_CHANGE_LABEL: &str = "Key change";
pub const MSG_WIZARD_HEIGHT_LABEL: &str = "Height";
pub const MSG_WIZARD_BUSYNESS_LABEL: &str = "Busyness";
pub const MSG_WIZARD_LONG_NOTES_LABEL: &str = "Long notes";
pub const MSG_WIZARD_BAND_CONTRAST_LABEL: &str = "Band";
pub const MSG_WIZARD_KIND_CONTRASTING: &str = "verse and chorus";
pub const MSG_WIZARD_KIND_ONE_LOOP: &str = "one loop";
pub const MSG_WIZARD_KIND_REFRAIN: &str = "refrain";
pub const MSG_WIZARD_KIND_TWELVE_BAR: &str = "twelve-bar";
pub const MSG_WIZARD_KIND_GROOVE: &str = "groove";
pub const MSG_WIZARD_KIND_BUILD_AND_DROP: &str = "build and drop";
pub const MSG_WIZARD_KIND_TERRACE: &str = "terraced layers";
pub const MSG_WIZARD_KIND_DRIFT: &str = "drift";
pub const MSG_WIZARD_KEY_RISES: &str = "up a whole step";
pub const MSG_WIZARD_KEY_KEPT: &str = "none";
pub const MSG_WIZARD_STRENGTH_NONE: &str = "none";
pub const MSG_WIZARD_STRENGTH_SLIGHT: &str = "slight";
pub const MSG_WIZARD_STRENGTH_CLEAR: &str = "clear";
pub const MSG_WIZARD_STRENGTH_STRONG: &str = "strong";
pub const MSG_WIZARD_BARS_LABEL: &str = "Bars";
pub const MSG_WIZARD_CHORDS_LABEL: &str = "Chords";
/// A bar of a section's Chords row, and one chord the bar may take: its numeral and its chord in the song's key.
pub const MSG_WIZARD_CHORD_BAR_LABEL: &str = "Bar {bar}";
pub const MSG_WIZARD_CHORD_CHOICE: &str = "{degree}  ({chord})";
pub const MSG_WIZARD_ENERGY_LABEL: &str = "Energy";
pub const MSG_WIZARD_WHO_PLAYS_LABEL: &str = "Who plays";
pub const MSG_WIZARD_TYPE_LABEL: &str = "Type";
pub const MSG_WIZARD_SOUND_LABEL: &str = "Sound";
pub const MSG_WIZARD_SONG_LABEL: &str = "Song";
pub const MSG_WIZARD_LENGTH_LABEL: &str = "Length";
pub const MSG_WIZARD_BAND_LABEL: &str = "Band";
/// The arcs a song's Energy can take, as the Arc field names them.
pub const MSG_WIZARD_ARC_RISING_IN_STEPS: &str = "rising in steps";
pub const MSG_WIZARD_ARC_ONE_LONG_CLIMB: &str = "one long climb";
pub const MSG_WIZARD_ARC_BIG_START: &str = "big start, drop to the verse";
pub const MSG_WIZARD_ARC_LOUD_CHORUSES: &str = "loud choruses, quiet verses";
pub const MSG_WIZARD_ARC_PLAYER_EACH_SECTION: &str = "a player added each section";
pub const MSG_WIZARD_ARC_BUILD_AND_DROP_TWICE: &str = "build and drop, twice";
pub const MSG_WIZARD_ARC_ONE_LONG_BREAKDOWN: &str = "one long breakdown";
pub const MSG_WIZARD_ARC_PEAK_AND_QUIET_CLOSE: &str = "a peak and a quiet close";
pub const MSG_WIZARD_ARC_SWELL_AND_FADE: &str = "a swell and a fade";
pub const MSG_WIZARD_ARC_LEVEL: &str = "level";
/// The kinds of player, as the Type field names them.
pub const MSG_WIZARD_TYPE_ANCHORS: &str = "anchoring";
pub const MSG_WIZARD_TYPE_BUSY: &str = "syncopated";
pub const MSG_WIZARD_TYPE_MELODIC: &str = "melodic";
pub const MSG_WIZARD_TYPE_LEAVES_MOST_OUT: &str = "sparse";
pub const MSG_WIZARD_TYPE_SHOWS_OFF: &str = "virtuosic";
/// The jobs of a band's players, as the Band panel lists them.
pub const MSG_WIZARD_JOB_CHORDS: &str = "the chords";
pub const MSG_WIZARD_JOB_COLOR: &str = "a color";
pub const MSG_WIZARD_JOB_LEAD: &str = "the answer";
pub const MSG_WIZARD_JOB_VOICES: &str = "the backing voices";
pub const MSG_WIZARD_JOB_BASS: &str = "the bass";
pub const MSG_WIZARD_JOB_TIME: &str = "the time";
/// The lines under the song wizard's panels, which sum up what a panel's node holds.
pub const MSG_WIZARD_SONG_SUMMARY: &str = "{count} sections, {bars} bars, {time}";
pub const MSG_WIZARD_PEAK_SUMMARY: &str = "the peak: {name}";
pub const MSG_WIZARD_BAND_SUMMARY: &str = "{count} players: {what}";
pub const MSG_WIZARD_JOB_SUMMARY: &str = "job: {what}";
pub const MSG_WIZARD_STATES_SUMMARY: &str = "states by Energy: {what}";
pub const MSG_WIZARD_STATE_ENTRY: &str = "{state} {number}";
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
/// How the band enters a section on the Form tab, and each way's name (252 A).
pub const MSG_WIZARD_ENTERS_WITH_LABEL: &str = "Enters with";
/// Whether a section fades on the Form tab, and each fade's name.
pub const MSG_WIZARD_FADES_LABEL: &str = "Fades";
pub const MSG_WIZARD_FADE_NONE: &str = "none";
pub const MSG_WIZARD_FADE_IN: &str = "fade-in";
pub const MSG_WIZARD_FADE_OUT: &str = "fade-out";
pub const MSG_WIZARD_ENTRY_STRAIGHT_IN: &str = "straight in";
pub const MSG_WIZARD_ENTRY_ONE_BEAT: &str = "one-beat fill";
pub const MSG_WIZARD_ENTRY_TWO_BEAT: &str = "two-beat fill";
pub const MSG_WIZARD_ENTRY_ONE_BAR: &str = "one-bar fill";
pub const MSG_WIZARD_ENTRY_STOP: &str = "stop";
pub const MSG_WIZARD_ENTRY_BUILD: &str = "build";
/// A returning verse's changes on the Form tab, and each change's name.
pub const MSG_WIZARD_CHANGE_LABEL: &str = "Change";
pub const MSG_WIZARD_SECOND_CHANGE_LABEL: &str = "Second change";
pub const MSG_WIZARD_CHANGE_PICKUPS: &str = "pickups";
pub const MSG_WIZARD_CHANGE_SPLIT: &str = "split note";
pub const MSG_WIZARD_CHANGE_JOINED: &str = "joined notes";
pub const MSG_WIZARD_CHANGE_FILLS: &str = "lead fills";
pub const MSG_WIZARD_CHANGE_HALF: &str = "half its length";
pub const MSG_WIZARD_CHANGE_NONE: &str = "none";
pub const MSG_WIZARD_DRUMS_PLAIN: &str = "steady";
pub const MSG_WIZARD_DRUMS_BUILD: &str = "build";
pub const MSG_WIZARD_DRUMS_DROP_THEN_BUILD: &str = "drop, then build";
pub const MSG_WIZARD_DRUMS_HALF_TIME: &str = "half-time";
pub const MSG_WIZARD_DRUMS_LAYERED: &str = "layered entry";
pub const MSG_WIZARD_DRUMS_SOLO_STAGES: &str = "solo stages";
pub const MSG_WIZARD_SWING_LABEL: &str = "Swing";
pub const MSG_WIZARD_FEEL_LABEL: &str = "Feel";
pub const MSG_WIZARD_FILLS_LABEL: &str = "Fills";
pub const MSG_WIZARD_GRID_EIGHTHS: &str = "eighths";
pub const MSG_WIZARD_GRID_SIXTEENTHS: &str = "sixteenths";
pub const MSG_WIZARD_GRID_TRIPLETS: &str = "triplets";
pub const MSG_WIZARD_STRAIGHT: &str = "straight";
pub const MSG_WIZARD_FEEL_ON_THE_BEAT: &str = "on the beat";
pub const MSG_WIZARD_FEEL_LAID_BACK: &str = "behind the beat";
pub const MSG_WIZARD_FEEL_PUSHED: &str = "ahead of the beat";
pub const MSG_WIZARD_FEEL_SNARE_BEHIND: &str = "snare behind the beat";
pub const MSG_WIZARD_FILLS_DOWN_THE_KIT: &str = "descending toms";
pub const MSG_WIZARD_FILLS_SNARE_ALONE: &str = "snare, one beat";
pub const MSG_WIZARD_FILLS_KICK_GOES_ON: &str = "over steady kick";
pub const MSG_WIZARD_FILLS_TAMBOURINE_GOES_ON: &str = "over steady tambourine";
pub const MSG_WIZARD_FILLS_BEAT_OF_SILENCE: &str = "silent beat";
pub const MSG_WIZARD_KIT_TRACK_SUMMARY: &str = "plays the kit's sound";
pub const MSG_WIZARD_THROUGH_KIT_SUMMARY: &str = "plays through the {track} track's kit";
pub const MSG_WIZARD_TUNE_SUMMARY: &str = "written by the wizard: {count} notes over {bars} bars";
pub const MSG_WIZARD_MAIN_IDEA_SUMMARY: &str = "{count} notes: the song's hook";
pub const MSG_WIZARD_CHORDS_SUMMARY: &str = "{part}: {what}";
pub const MSG_WIZARD_GENRE_SHOWN: &str = "{name}, {kind}";
pub const MSG_WIZARD_PLAYER_SOUND: &str = "{name}: {sound}";
pub const MSG_WIZARD_LIST_JOIN: &str = ", ";
pub const MSG_WIZARD_CHORD_JOIN: &str = "  ";
pub const MSG_WIZARD_FORM_SPACE_JOIN: &str = " ";
pub const MSG_WIZARD_APPLY_REMARK: &str = "writes the song as one undo step, then shows Arrange";
/// The Composition tab's nodes, choices and reports: each chain node's panel, and the line nodes under the chorus and
/// the verse.
pub const MSG_WIZARD_CHORUS_NODE: &str = "Chorus";
pub const MSG_WIZARD_WITH_BAND_BUTTON: &str = "Listen With Band";
pub const MSG_WIZARD_EDIT_NOTES_BUTTON: &str = "Edit Notes";
pub const MSG_WIZARD_VERSE_NODE: &str = "Verse";
pub const MSG_WIZARD_PRE_CHORUS_NODE: &str = "Pre-chorus";
pub const MSG_WIZARD_LINE_NODE: &str = "line {number}";
pub const MSG_WIZARD_WRITER_LABEL: &str = "Writer";
pub const MSG_WIZARD_LINE_PLAN_LABEL: &str = "Line plan";
pub const MSG_WIZARD_THREAD_LABEL: &str = "Shared with verse";
pub const MSG_WIZARD_WRITER_STOCK_FIGURES: &str = "stock figures";
pub const MSG_WIZARD_WRITER_EXPECTATION: &str = "expectation";
pub const MSG_WIZARD_WRITER_MIXED: &str = "both, mixed";
pub const MSG_WIZARD_PLAN_OUT_AND_BACK: &str = "out and back";
pub const MSG_WIZARD_PLAN_HOOK_EVERY_LINE: &str = "every line";
pub const MSG_WIZARD_PLAN_THREE_HOOKS: &str = "three hooks";
pub const MSG_WIZARD_PLAN_ASK_AND_ANSWER: &str = "ask, answer";
pub const MSG_WIZARD_PLAN_HOOK_AND_ANSWER: &str = "hook, answer";
pub const MSG_WIZARD_PLAN_TWO_PAIRS: &str = "two pairs";
pub const MSG_WIZARD_PLAN_BUILD_TO_HOOK: &str = "build to hook";
pub const MSG_WIZARD_PLAN_CHANT: &str = "chant";
pub const MSG_WIZARD_PLAN_ENDS_ON_REFRAIN: &str = "refrain last";
pub const MSG_WIZARD_PLAN_REFRAIN_TWICE: &str = "refrain twice";
pub const MSG_WIZARD_PLAN_LINE_AND_ANSWER: &str = "line, answer";
pub const MSG_WIZARD_PLAN_ONE_LINE_TURNS: &str = "turning line";
pub const MSG_WIZARD_PLAN_CELL_CELL_RUN: &str = "cells, run";
pub const MSG_WIZARD_PLAN_CLIMBING_STEPS: &str = "steps up";
pub const MSG_WIZARD_PLAN_LONG_NOTES_RISE: &str = "long notes";
pub const MSG_WIZARD_PLAN_ONE_NOTE_BUILDS: &str = "one note";
pub const MSG_WIZARD_PLAN_LINE_RAISED: &str = "line, raised";
pub const MSG_WIZARD_THREAD_NONE: &str = "none";
pub const MSG_WIZARD_THREAD_RHYTHM_ECHO: &str = "rhythm echo";
pub const MSG_WIZARD_THREAD_OPPOSITE_SHAPE: &str = "opposite";
pub const MSG_WIZARD_THREAD_FIGURE_THINNER: &str = "thinner hook";
pub const MSG_WIZARD_ROLE_HOOK: &str = "the hook";
pub const MSG_WIZARD_ROLE_FROM_HOOK: &str = "from the hook";
pub const MSG_WIZARD_ROLE_ANSWER: &str = "an answer";
pub const MSG_WIZARD_ROLE_ANSWER_AGAIN: &str = "the answer again";
pub const MSG_WIZARD_ROLE_FROM_ANSWER: &str = "from the answer";
pub const MSG_WIZARD_ROLE_HIGHER: &str = "a higher line";
pub const MSG_WIZARD_ROLE_HIGHER_AGAIN: &str = "the higher line again";
pub const MSG_WIZARD_ROLE_BUILD: &str = "a building line";
pub const MSG_WIZARD_ROLE_FROM_BUILD: &str = "from the building line";
pub const MSG_WIZARD_ROLE_CHANT: &str = "the chant";
pub const MSG_WIZARD_ROLE_CHANT_TURNED: &str = "the chant, turned";
pub const MSG_WIZARD_ROLE_CLOSING: &str = "a closing line";
pub const MSG_WIZARD_OPERATION_EXACT: &str = "the same";
pub const MSG_WIZARD_OPERATION_SEQUENCE: &str = "moved onto its chords";
pub const MSG_WIZARD_OPERATION_SEQUENCE_UP: &str = "moved up onto its chords";
pub const MSG_WIZARD_OPERATION_STAY_PUT: &str = "staying put";
pub const MSG_WIZARD_OPERATION_NEW_NOTES: &str = "new notes, same rhythm";
pub const MSG_WIZARD_OPERATION_NEW_TAIL: &str = "a new second bar";
pub const MSG_WIZARD_OPERATION_PEAK_LIFT: &str = "its peak lifted";
pub const MSG_WIZARD_OPERATION_CUT_SHORT: &str = "cut short, climbing";
pub const MSG_WIZARD_OPERATION_HELD_LONGER: &str = "its last note held";
pub const MSG_WIZARD_OPERATION_OCTAVE_UP: &str = "an octave up";
pub const MSG_WIZARD_ENDING_OPEN: &str = "open";
pub const MSG_WIZARD_ENDING_HALF: &str = "half";
pub const MSG_WIZARD_ENDING_CLOSED: &str = "closed";
pub const MSG_WIZARD_LINE_SUMMARY: &str = "line {number}: {what}, ends {ending}";
pub const MSG_WIZARD_MADE_BY: &str = "{what} ({how})";
pub const MSG_WIZARD_WRITTEN_BY_WIZARD: &str = "written by the wizard";
pub const MSG_WIZARD_WRITTEN_BY_HAND: &str = "written by hand";
pub const MSG_WIZARD_AGAINST_CHORUS: &str = "against the chorus:";
pub const MSG_WIZARD_VERSE_HIGHEST: &str = "highest note {count} steps under the chorus's";
pub const MSG_WIZARD_VERSE_BUSIER: &str = "{number} notes a bar, the chorus's {other}";
pub const MSG_WIZARD_VERSE_HAND_OFF: &str = "hands off a step from the chorus's first strong note";
pub const MSG_WIZARD_VERSE_ENDS_HALF: &str = "ends half, the pre-chorus handing off";
pub const MSG_WIZARD_PRE_CHORUS_HAND_OFF: &str = "hands off {count} steps under the chorus's first strong note";
pub const MSG_WIZARD_PRE_CHORUS_COMMON_NOTE: &str = "hands off on the chorus's first strong note, held over";
pub const MSG_WIZARD_PRE_CHORUS_ABOVE: &str = "hands off a step over the chorus's first strong note";
pub const MSG_WIZARD_CHORUS_AFTER: &str = "the chorus after it: {what}";
/// What the line under the wizard's tab box says beside the keys that turn its tabs.
pub const MSG_WIZARD_BACK: &str = "< Back";
pub const MSG_WIZARD_NEXT: &str = "Next >";
pub const MSG_GENERAL_HEADING: &str = "General";
pub const MSG_DEFAULTS_HEADING: &str = "Defaults";
pub const MSG_HIDE_VISUALIZERS_LABEL: &str = "Hide Visualizers";
pub const MSG_PROTECTED_LABEL: &str = "Protected";
pub static MSG_OCTAVE_LABEL_NAMES: &[(&str, &str)] = &[(file_format::OctaveLabels::LIVE, "Live (middle C is C3)"), (file_format::OctaveLabels::LLAMATRON, "llamatron (middle C is C5)")];
pub const MSG_DESCRIPTION_LABEL: &str = "Description";
pub const MSG_NOTES_LABEL: &str = "Notes";
pub static MSG_EXPORT_CATEGORIES: &[&str] = &["Ableton Live set", "MIDI …", "WAV", "PDF …"];
pub const MSG_MIDI_EXPORT_HEADING: &str = "MIDI";
pub static MSG_MIDI_EXPORT_CHOICES: &[&str] = &["Stems, a file for each track", "Multitrack, one file", "Clips, a file for each clip", "General MIDI, one file with sounds"];
pub static MSG_NOTES_BUTTONS: &[&str] = &["Save", "CANCEL"];
pub const MSG_NORMAL_KIND: &str = "Normal";
pub const MSG_DRUM_KIND: &str = "Drum (Single Voice)";
pub const MSG_KIT_KIND: &str = "Kit";
pub const MSG_DRUM_KIND_COLUMN: &str = "drum";
pub const MSG_KIT_KIND_COLUMN: &str = "kit";
pub const MSG_KIT_PATTERN_CAPTION: &str = "EDITING KIT PATTERN: {name}   {count} voices";
pub static MSG_KIT_VOICE_NAMES: &[&str] = &["Kick", "Kick 2", "Snare", "Karplus", "Low tom", "Mid tom", "High tom", "Closed hat", "Open hat", "Rim", "Clap", "Cowbell"];
pub const MSG_CHANCE_LANE: &str = "Chance";
pub const MSG_UNGROUPED: &str = "Ungrouped";
pub const MSG_NEW_GROUP_TAB: &str = "+ New";
pub const MSG_SCALE_LENGTH_LABEL: &str = "Scale length";
pub static MSG_NEW_PATTERN_BUTTONS: &[&str] = &["OK", "CANCEL"];
pub const MSG_NEW_GROUP_BUTTON: &str = "[ New Pattern Group ]";
pub const MSG_NORMAL_KIND_COLUMN: &str = "normal";
pub const MSG_CHAIN_LABEL: &str = "Chain";
pub static MSG_DRIFT_VALUE_LABELS: &[(&str, &str)] = &[(file_format::TrackSetting::VELOCITY, "Vel+="), (file_format::Row::PROBABILITY, "Prob ±"), (file_format::Row::DEGREE, "Degree +"), (file_format::DriftValue::DEGREE_RANDOM, "Degree random"), (file_format::SongSetting::SCALE, "Scale"), (file_format::DriftValue::SCALE_PROBABILITY, "Scale prob"), (file_format::ScaleSetting::ROOT, "Root"), (file_format::DriftValue::ROOT_PROBABILITY, "Root prob")];
pub static MSG_SHAPE_NAMES: &[(&str, &str)] = &[(file_format::Shape::DENSITY, "Density"), (file_format::Shape::SWELL, "Swell"), (file_format::Shape::ARTICULATE, "Articulate")];
pub static MSG_SHAPE_FIELD_LABELS: &[(&str, &str)] = &[(file_format::RampPart::START, "{shape} start"), (file_format::RampPart::END, "{shape} end"), (file_format::RampPart::OVER, "{shape} over"), (file_format::ShapePart::THEN, "{shape} then")];
pub static MSG_SHAPE_PART_LABELS: &[(&str, &str)] = &[(file_format::RampPart::START, "Start"), (file_format::RampPart::END, "End"), (file_format::RampPart::OVER, "Over"), (file_format::ShapePart::THEN, "Then")];
pub const MSG_WHOLE_SPAN: &str = "(whole)";
pub static MSG_GUITAR_STROKE_NAMES: &[(&str, &str)] = &[(file_format::Stroke::NOTHING, file_format::Stroke::NOTHING), (file_format::ChipDirection::DOWN, file_format::ChipDirection::DOWN), (file_format::ChipDirection::UP, file_format::ChipDirection::UP), (file_format::TrackSetting::MUTE, file_format::TrackSetting::MUTE), (file_format::Stroke::STAB, file_format::Stroke::STAB), (file_format::Row::BASS, file_format::Row::BASS), (file_format::Stroke::MUTED_BASS, "muted bass"), (file_format::Stroke::ALT_BASS, "alt bass"), (file_format::Stroke::SQUEAL, file_format::Stroke::SQUEAL), (file_format::Stroke::STRING_1, "string 1"), (file_format::Stroke::STRING_2, "string 2"), (file_format::Stroke::STRING_3, "string 3"), (file_format::Stroke::STRING_4, "string 4")];
pub static MSG_READY_BAR_NAMES: &[(&str, &str)] = &[(file_format::ReadyBar::FOLK_STRUM, "folk strum"), (file_format::ReadyBar::BOOM_CHICK, "boom-chick"), (file_format::ReadyBar::TRAVIS_PICK, "travis pick"), (file_format::ReadyBar::CROSSPICK, file_format::ReadyBar::CROSSPICK), (file_format::ReadyBar::FOUR_TO_THE_BAR, "four to the bar"), (file_format::ReadyBar::BACKBEAT, file_format::ReadyBar::BACKBEAT), (file_format::ReadyBar::BOOGIE, file_format::ReadyBar::BOOGIE), (file_format::ReadyBar::SHUFFLE, file_format::ReadyBar::SHUFFLE), (file_format::ReadyBar::SCRATCH, file_format::ReadyBar::SCRATCH), (file_format::Doubling::ALL_DOWN, "all down"), (file_format::ReadyBar::ARENA, file_format::ReadyBar::ARENA), (file_format::ReadyBar::CHUG, file_format::ReadyBar::CHUG), (file_format::ReadyBar::GALLOP, file_format::ReadyBar::GALLOP), (file_format::ReadyBar::THRASH, file_format::ReadyBar::THRASH), (file_format::ReadyBar::TREMOLO, file_format::ReadyBar::TREMOLO), (file_format::ReadyBar::CHIME, file_format::ReadyBar::CHIME), (file_format::ReadyBar::ROLL_UP, "roll up"), (file_format::ReadyBar::ROLL_DOWN, "roll down"), (file_format::ReadyBar::HELD, file_format::ReadyBar::HELD), (file_format::ReadyBar::SKANK, file_format::ReadyBar::SKANK), (file_format::ReadyBar::DISCO, file_format::ReadyBar::DISCO), (file_format::ReadyBar::PEDAL_RIFF, "pedal riff"), (file_format::ReadyBar::POWER_GROOVE, "power groove"), (file_format::ReadyBar::FIVE_BEAT, "five beat"), (file_format::ReadyBar::STRUM_AND_CLICK, "strum and click"), (file_format::ReadyBar::SLOW_PICK, "slow pick"), (file_format::ReadyBar::FOUR_STOMPS, "four stomps")];
pub const MSG_OWN_BAR: &str = "custom";
pub const MSG_STROKE_ROW_LABEL: &str = "Stroke";
pub const MSG_ACCENT_ROW_LABEL: &str = "Accent";
pub const MSG_READY_BARS_TITLE: &str = "Ready-made bar";
pub const MSG_TABS_LABEL: &str = "Tabs";
pub const MSG_SETTINGS_TAB: &str = "Settings";
pub const MSG_TRACK_SETTINGS_TAB: &str = "Track Settings";
pub const MSG_USER_TAB: &str = "More Generators";
pub const MSG_SHAPES_TAB: &str = "Shapes";
pub const MSG_VELOCITY_TAB: &str = "Velocity";
pub const MSG_ORDER_HEADING: &str = "Order";
pub const MSG_NOTES_HEADING: &str = "Notes";
pub const MSG_PLAYING_HEADING: &str = "Playing";
pub const MSG_RESET_DRAWS_TAB: &str = "Reset Draws";
pub const MSG_NO_DRAWS_CONFIGURED: &str = "No draws configured";
pub const MSG_CC_LANES_TAB: &str = "MIDI CCs";
pub const MSG_TEMPO_RAMPS_TAB: &str = "Tempo Ramps";
pub const MSG_ROUTING_HEADING: &str = "Routing";
pub const MSG_ENABLED_LABEL: &str = "Enabled";
pub const MSG_RESTART_LABEL: &str = "Restart";
pub const MSG_STEP_NUMBER_ROW_LABEL: &str = "Step";
pub static MSG_RESTART_NAMES: &[(&str, &str)] = &[(file_format::Restart::EveryClip.word(), "every clip"), (file_format::Restart::OnNewScene.word(), "on new scene"), (file_format::Restart::WholeSong.word(), "whole song")];
pub const MSG_CHORD_ROW_LABEL: &str = "Chord";
pub const MSG_NUMERAL_ROW_LABEL: &str = "Degree";
pub const MSG_CHORD_NAME_ROW_LABEL: &str = "Name";
pub const MSG_PROGRESSION_ACCIDENTAL_ROW_LABEL: &str = "#/b";
pub const MSG_INVERSION_ROW_LABEL: &str = "Inv.";
pub const MSG_PROGRESSION_SCALE_ROW_LABEL: &str = "Scale";
pub const MSG_PROGRESSION_QUALITY_ROW_LABEL: &str = "Quality";
pub const MSG_PROGRESSION_TENSIONS_ROW_LABEL: &str = "Tens.";
pub static MSG_PROGRESSION_GROUPS: &[&str] = &["Pop and rock", "Blues, jazz, folk and more"];
pub static MSG_PROGRESSION_NAMES: &[(&str, &str)] = &[(file_format::NamedProgression::POP, "Pop"), (file_format::NamedProgression::FIFTIES, "Fifties"), (file_format::NamedProgression::SAD_POP, "Sad pop"), (file_format::NamedProgression::EPIC, "Epic"), (file_format::NamedProgression::HOPEFUL, "Hopeful"), (file_format::NamedProgression::ROCK, "Rock"), (file_format::NamedProgression::MIXOLYDIAN_ROCK, "Mixolydian rock"), (file_format::NamedProgression::POWER_BALLAD, "Power ballad"), (file_format::NamedProgression::GRUNGE, "Grunge"), (file_format::NamedProgression::PUNK, "Punk"), (file_format::NamedProgression::ROYAL_ROAD, "Royal road"), (file_format::NamedProgression::HIP_HOP_LOOP, "Hip hop loop"), (file_format::NamedProgression::TWELVE_BAR_BLUES, "Twelve-bar blues"), (file_format::NamedProgression::QUICK_CHANGE_BLUES, "Quick-change blues"), (file_format::NamedProgression::EIGHT_BAR_BLUES, "Eight-bar blues"), (file_format::NamedProgression::JAZZ_TURNAROUND, "Jazz turnaround"), (file_format::NamedProgression::LONG_TURNAROUND, "Long turnaround"), (file_format::NamedProgression::CIRCLE_OF_FIFTHS, "Circle of fifths"), (file_format::NamedProgression::RHYTHM_CHANGES, "Rhythm changes"), (file_format::NamedProgression::FOLK, "Folk, country"), (file_format::NamedProgression::GOSPEL, "Gospel"), (file_format::NamedProgression::PACHELBEL, "Pachelbel"), (file_format::NamedProgression::ANDALUSIAN, "Andalusian"), (file_format::NamedProgression::MINOR, "Minor")];
pub static MSG_TIME_NAMES: &[(&str, &str)] = &[("1/24", "1/16 triplet"), ("3/32", "dotted 1/16"), ("1/12", "1/8 triplet"), ("3/16", "dotted 1/8"), ("1/6", "1/4 triplet")];
pub const MSG_ACCENT_LABEL: &str = "Accent";
pub const MSG_MUTE_LABEL: &str = "Mute";
pub const MSG_TRANSPOSE_LABEL: &str = "Transpose";
pub const MSG_LOWEST_OCTAVE_LABEL: &str = "Lowest octave";
pub const MSG_HIGHEST_OCTAVE_LABEL: &str = "Highest octave";
pub const MSG_CC_LABEL: &str = "CC {number}";
pub const MSG_OCTAVE_JUMP_LABEL: &str = "Octave jump";
pub const MSG_OFFSETS_LABEL: &str = "Offsets";
pub const MSG_STEP_ROW_LABEL: &str = " Step";
pub const MSG_OFFSET_ROW_LABEL: &str = " Offset";
pub const MSG_ROOT_LABEL: &str = "Root";
pub const MSG_KIND_LABEL: &str = "Kind";
pub static MSG_SHORT_SCALE_NAMES: &[(&str, &str)] = &[(file_format::ScaleKind::WHOLE_HALF_DIMINISHED, "whole half dim"), (file_format::ScaleKind::HALF_WHOLE_DIMINISHED, "half whole dim"), (file_format::ScaleKind::LYDIAN_DOMINANT, "lydian dom"), (file_format::ScaleKind::BEBOP_DOMINANT, "bebop dom"), (file_format::ScaleKind::PHRYGIAN_DOMINANT, "phrygian dom")];
pub static MSG_COPY_PATTERNS_CHOICES: &[&str] = &["the same patterns", "copies of the patterns"];
pub const MSG_DRAW_DIRECTION_LABEL: &str = "Direction";
pub const MSG_DRAW_SLOTS_LABEL: &str = "Slots";
pub const MSG_DRAW_VALUE_MIN_LABEL: &str = "Value Min";
pub const MSG_DRAW_VALUE_MAX_LABEL: &str = "Value Max";
pub const MSG_DRAW_CONDITIONS_REDRAW_LABEL: &str = "Conditions redraw";
pub const MSG_DRAW_STRIP_LABEL: &str = "Strip";
pub const MSG_DRAW_STRIP_SLOT_ROW: &str = "slot";
pub const MSG_DRAW_STRIP_VALUE_ROW: &str = "value";
pub static MSG_ROW_LABELS: &[(&str, &str)] = &[(file_format::Row::DEGREE, "Degree"), (file_format::Row::GATE, "Gate"), (file_format::Row::DOT, "Dot"), (file_format::Row::ACCIDENTAL, "#/b"), (file_format::Row::OCTAVE, "Octave"), (file_format::Row::CHORD, "Chord"), (file_format::Row::INVERSION, "Inversion"), (file_format::Row::DOUBLE, "Double"), (file_format::Row::OMIT, "Omit"), (file_format::Row::BASS, "Bass"), (file_format::Row::BASS_OCTAVE, "Bass Octave"), (file_format::Row::TENSION, "Tension"), (file_format::Row::CHORD_SCALE, "Scale"), (file_format::TrackSetting::VELOCITY, "Velocity"), (file_format::TrackSetting::ACCENT, "Accent"), (file_format::Row::PROBABILITY, "Probability"), (file_format::Row::GLIDE, "Glide"), (file_format::Row::TIE, "Tie"), (file_format::Row::RATCHET, "Ratchet"), (file_format::Row::RATCHET_OFFSET, "Ratchet Offset"), (file_format::Row::GRAB, "Grab"), (file_format::Row::KEYSWITCH, "Keyswitch"), (file_format::Row::CC1, "CC 1"), (file_format::Row::CC2, "CC 2"), (file_format::Row::CC3, "CC 3"), (file_format::Row::CC4, "CC 4"), (file_format::Row::SLIDE, "Slide"), (file_format::Row::AD_NOTE, "Note+=AD"), (file_format::Row::BD_NOTE, "Note+=BD"), (file_format::Row::CD_NOTE, "Note+=CD"), (file_format::Row::DD_NOTE, "Note+=DD"), (file_format::Row::ED_NOTE, "Note+=ED"), (file_format::Row::FD_NOTE, "Note+=FD"), (file_format::Row::GD_NOTE, "Note+=GD"), (file_format::Row::HD_NOTE, "Note+=HD"), (file_format::Row::AD_VELOCITY, "Vel+=AD"), (file_format::Row::BD_VELOCITY, "Vel+=BD"), (file_format::Row::CD_VELOCITY, "Vel+=CD"), (file_format::Row::DD_VELOCITY, "Vel+=DD"), (file_format::Row::ED_VELOCITY, "Vel+=ED"), (file_format::Row::FD_VELOCITY, "Vel+=FD"), (file_format::Row::GD_VELOCITY, "Vel+=GD"), (file_format::Row::HD_VELOCITY, "Vel+=HD"), (file_format::Row::AD_RESET, "Reset AD"), (file_format::Row::BD_RESET, "Reset BD"), (file_format::Row::CD_RESET, "Reset CD"), (file_format::Row::DD_RESET, "Reset DD"), (file_format::Row::ED_RESET, "Reset ED"), (file_format::Row::FD_RESET, "Reset FD"), (file_format::Row::GD_RESET, "Reset GD"), (file_format::Row::HD_RESET, "Reset HD"), (file_format::Row::STOP_C1, label_keys::C1), (file_format::Row::STOP_C2, label_keys::C2), (file_format::Row::STOP_C3, label_keys::C3), (file_format::Row::STOP_C4, label_keys::C4), (file_format::Row::STOP_C5, label_keys::C5), (file_format::Row::RESTART_C1, label_keys::C1), (file_format::Row::RESTART_C2, label_keys::C2), (file_format::Row::RESTART_C3, label_keys::C3), (file_format::Row::RESTART_C4, label_keys::C4), (file_format::Row::RESTART_C5, label_keys::C5), (file_format::Row::MUTE_C1, label_keys::C1), (file_format::Row::MUTE_C2, label_keys::C2), (file_format::Row::MUTE_C3, label_keys::C3), (file_format::Row::MUTE_C4, label_keys::C4), (file_format::Row::MUTE_C5, label_keys::C5)];
pub static MSG_SECTION_NAMES: &[(&str, &str)] = &[(page_names::BASICS, "Basics"), (page_names::CHORD_SECTION, "Chord"), (generator_names::TIMING, "Timing"), (page_names::KEYSWITCH_SECTION, "Keyswitch"), (page_names::ADVANCED, "Advanced"), (file_format::TrackSetting::CC, "CCs"), (page_names::DRAW_APPLY, "Use Draws"), (page_names::STOP_WHEN, "Stop When"), (page_names::RESTART_WHEN, "Restart When"), (page_names::MUTE_WHEN, "Mute When")];
pub const MSG_SECTION_LABEL: &str = "{mark} {name}";
pub static MSG_SECTION_HINTS: &[(&str, &str)] = &[(page_names::ADVANCED, "Advanced: Grab plays the Grab track's last note"), (file_format::TrackSetting::CC, "CCs: the track sets each row's CC number"), (page_names::DRAW_APPLY, "Use Draws: Note+= and Vel+= add (+) or subtract (-) a draw's next value"), (page_names::STOP_WHEN, "Stop When: the clip is done at a step whose statement is true"), (page_names::RESTART_WHEN, "Restart When: the pattern starts over at a step whose statement is true"), (page_names::MUTE_WHEN, "Mute When: a step whose statement is true does not sound")];
pub const MSG_SCALE_HEADER: &str = "Scale {scale}";
pub const MSG_NO_SCALE_NEEDED: &str = "no scale needed";
pub const MSG_SEVERAL_SCALES: &str = "Scale varies by scene";
pub const MSG_WRITTEN_FOR: &str = "{scale}, written for {length}";
pub const MSG_SONG_ENTRY_SIZE_CHOICE: &str = "(the song's)";
pub const MSG_ROLL_ROW_LABEL: &str = "{note:<4} {degree}";
pub const MSG_STEP_HEADING: &str = " Step";
pub const MSG_CC_ROW_LABEL: &str = "{label} ({number})";
pub static MSG_DOT_NAMES: &[(&str, &str)] = &[(file_format::GateModifier::DOTTED, " dotted"), (file_format::GateModifier::TRIPLET, " triplet")];
pub struct MungeGroup;

impl MungeGroup {
    pub const CLEAR: &'static str = "Clear";
    pub const COPY: &'static str = "Copy";
    pub const OTHER_PATTERNS: &'static str = "Other Patterns";
    pub const PITCH: &'static str = "Pitch";
    pub const REORDER: &'static str = "Reorder";
    pub const RHYTHM: &'static str = "Rhythm";
    pub const ROLL: &'static str = "Roll";
    pub const VELOCITY_AND_CCS: &'static str = "Velocity and CCs";
}

pub static MSG_MUNGE_CHOICES: &[&str] = &["reverse after (cursor)", "reverse before (cursor)", "reverse all", "pivot (cursor)", "randomize all", "copy before to end (cursor)", "copy after to end (cursor)", "copy before to start (cursor)", "copy after to start (cursor)", "randomize after (cursor)", "randomize before (cursor)", "clear all except pitch", "clear conditions", "roll left (N)", "roll right (N)", "clear chords", edit_names::MIRROR, "interleave (pattern)", "smooth CCs", "smooth velocity", "splice after (pattern)", "splice before (pattern)", "split into new patterns (N)", "splice (pattern, cursor)", "roll left (cursor)", "roll right (cursor)", "join repeated notes", "divide long notes", "randomize rhythm", "randomize pitches", "reverse pitches", "clear every Nth step (N)", "crop (cursor)", "humanize velocity (N)", "invert melody (cursor)", "apply voice leading (no octave shift)", "apply voice leading (octave shift)"];
pub const MSG_PATTERN_DIRECTION_OPTION: &str = "from pattern";
pub static MSG_DOUBLINGS: &[(&str, &str)] = &[(file_format::Doubling::LOW_UP, "low +8"), (file_format::Doubling::ALL_UP, "all +8"), (file_format::Doubling::ALL_DOWN, "all -8"), (file_format::Doubling::TOP_DOWN, "top -8")];
pub static MSG_CHORD_NAMES: &[(&str, &str)] = &[("+P8", file_format::Row::OCTAVE), ("+m3", "minor 3rd"), ("+M3", "major 3rd"), ("+P4", "perfect 4th"), ("+m6", "minor 6th"), ("+M6", "major 6th"), ("M", file_format::Quality::MAJOR), (file_format::ChordSymbol::MINOR, file_format::NamedProgression::MINOR), (file_format::ChordSymbol::DIMINISHED, file_format::Quality::DIMINISHED), (file_format::ChordSymbol::AUGMENTED, file_format::Quality::AUGMENTED), (file_format::ChordSymbol::SUS2, file_format::ChordSymbol::SUS2), (file_format::ChordSymbol::SUS4, file_format::ChordSymbol::SUS4), (file_format::ChordSymbol::POWER, "power chord"), ("M6", "six chord"), (file_format::ChordSymbol::MINOR6, "minor six chord"), (file_format::ChordSymbol::DOMINANT7, "dominant seven"), ("M7", "major seven"), (file_format::ChordSymbol::MINOR7, "minor seven"), ("mM7", "minor-maj seven"), (file_format::ChordSymbol::DIMINISHED7, "dim seven"), (file_format::ChordSymbol::HALF_DIMINISHED7, "half-diminished"), (file_format::ChordSymbol::AUGMENTED7, "augmented seven"), ("augM7", "aug major seven"), ("7sus4", "seven sus4"), (file_format::ChordSymbol::ADD9, "add nine"), (file_format::ChordSymbol::MINOR_ADD9, "minor add nine"), (file_format::ChordSymbol::DOMINANT9, "dominant nine"), ("M9", "major nine"), (file_format::ChordSymbol::MINOR9, "minor nine"), (file_format::ChordSymbol::DOMINANT11, "dominant eleven"), ("M11", "major eleven"), (file_format::ChordSymbol::MINOR11, "minor eleven"), (file_format::ChordSymbol::DOMINANT13, "dom. thirteen"), ("M13", "major thirteen"), (file_format::ChordSymbol::MINOR13, "minor thirteen"), ("5", "root and fifth from the scale"), ("3", "triad from the scale"), ("7", "seventh from the scale"), ("9", "ninth from the scale"), ("11", "eleventh from the scale"), ("13", "thirteenth from the scale")];
pub const MSG_CELL_ROW_LABEL: &str = " Cell";
pub const MSG_AMOUNT_ROW_LABEL: &str = " Amount";
pub const MSG_GROOVE_LABEL: &str = "Groove";
pub const MSG_GROOVE_OFF_OPTION: &str = "(off: no groove here, whatever else chooses one)";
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
/// The engines an instrument may be played by, as the Engine tab shows them.
pub static MSG_ENGINE_KIND_NAMES: &[(&str, &str)] = &[(file_format::InstrumentKind::OFF, "Off"), (file_format::InstrumentKind::MIDI, "MIDI"), (page_names::FLUIDSYNTH, "Sampled (FluidSynth)"), (page_names::BUILT_IN_SYNTH, "Synth"), (file_format::InstrumentKind::OTHER_TRACK, "Use from other track")];
/// The heading over the Settings tab's column of what an instrument's Engine adds; Off adds nothing and has none.
pub static MSG_ENGINE_HEADINGS: &[(&str, &str)] = &[(file_format::InstrumentKind::MIDI, "MIDI"), (page_names::FLUIDSYNTH, "FLUIDSYNTH"), (page_names::BUILT_IN_SYNTH, "SYNTH"), (file_format::InstrumentKind::OTHER_TRACK, "OTHER TRACK")];
pub const MSG_SIDES_LABEL: &str = "Sides";
pub const MSG_TRACK_SIDE: &str = "Track";
pub const MSG_INSTRUMENT_SIDE: &str = "Instrument";
pub static MSG_FILTER_SHARING_NAMES: &[(&str, &str)] = &[(file_format::FilterSharing::PER_NOTE, "Per note"), (file_format::FilterSharing::SHARED, "Shared")];
pub static MSG_GLIDE_SHAPE_NAMES: &[(&str, &str)] = &[(file_format::GlideShape::FIXED_LOG, "fixed log"), (file_format::GlideShape::FIXED_LINEAR, "fixed linear"), (file_format::GlideShape::LINEAR, "linear")];
pub static MSG_PART_NAMES: &[(&str, &str)] = &[(file_format::SoundSetting::OSCILLATORS, "Osc"), (file_format::SoundPart::ENV1, "Env 1"), (file_format::SoundPart::ENV2, "Env 2"), (file_format::SoundPart::ENV3, "Env 3"), (file_format::SoundSetting::FILTER, "Filter"), (file_format::MatrixDestination::AMP, "Amp")];
pub static MSG_PART_HEADINGS: &[(&str, &str)] = &[(file_format::SoundSetting::OSCILLATORS, "Oscillators"), (file_format::SoundPart::ENV1, "Env 1 (amp)"), (file_format::SoundPart::ENV2, "Env 2 (filter)"), (file_format::SoundPart::ENV3, "Env 3"), (file_format::SoundSetting::FILTER, "Filter"), (file_format::MatrixDestination::AMP, "Amp")];
pub static MSG_MATRIX_SOURCE_NAMES: &[(&str, &str)] = &[(file_format::MatrixSource::NONE, "(none)"), (file_format::SoundPart::ENV1, "Env 1"), (file_format::SoundPart::ENV2, "Env 2"), (file_format::SoundPart::ENV3, "Env 3"), (file_format::MatrixSource::LFO1, "Mod 1"), (file_format::MatrixSource::LFO2, "Mod 2"), (file_format::MatrixSource::LFO3, "Mod 3"), (file_format::MatrixSource::LFO4, "Mod 4"), (spec::LFO1_SLOW_X, "Mod 1 / Slow X"), (spec::LFO1_SLOW_Y, "Mod 1 / Slow Y"), (spec::LFO1_SLOW_Z, "Mod 1 / Slow Z"), (spec::LFO1_SLOWER_X, "Mod 1 / Slower X"), (spec::LFO1_SLOWER_Y, "Mod 1 / Slower Y"), (spec::LFO1_SLOWER_Z, "Mod 1 / Slower Z"), (spec::LFO1_SLOWEST_X, "Mod 1 / Slowest X"), (spec::LFO1_SLOWEST_Y, "Mod 1 / Slowest Y"), (spec::LFO1_SLOWEST_Z, "Mod 1 / Slowest Z"), (spec::LFO2_SLOW_X, "Mod 2 / Slow X"), (spec::LFO2_SLOW_Y, "Mod 2 / Slow Y"), (spec::LFO2_SLOW_Z, "Mod 2 / Slow Z"), (spec::LFO2_SLOWER_X, "Mod 2 / Slower X"), (spec::LFO2_SLOWER_Y, "Mod 2 / Slower Y"), (spec::LFO2_SLOWER_Z, "Mod 2 / Slower Z"), (spec::LFO2_SLOWEST_X, "Mod 2 / Slowest X"), (spec::LFO2_SLOWEST_Y, "Mod 2 / Slowest Y"), (spec::LFO2_SLOWEST_Z, "Mod 2 / Slowest Z"), (spec::LFO3_SLOW_X, "Mod 3 / Slow X"), (spec::LFO3_SLOW_Y, "Mod 3 / Slow Y"), (spec::LFO3_SLOW_Z, "Mod 3 / Slow Z"), (spec::LFO3_SLOWER_X, "Mod 3 / Slower X"), (spec::LFO3_SLOWER_Y, "Mod 3 / Slower Y"), (spec::LFO3_SLOWER_Z, "Mod 3 / Slower Z"), (spec::LFO3_SLOWEST_X, "Mod 3 / Slowest X"), (spec::LFO3_SLOWEST_Y, "Mod 3 / Slowest Y"), (spec::LFO3_SLOWEST_Z, "Mod 3 / Slowest Z"), (spec::LFO4_SLOW_X, "Mod 4 / Slow X"), (spec::LFO4_SLOW_Y, "Mod 4 / Slow Y"), (spec::LFO4_SLOW_Z, "Mod 4 / Slow Z"), (spec::LFO4_SLOWER_X, "Mod 4 / Slower X"), (spec::LFO4_SLOWER_Y, "Mod 4 / Slower Y"), (spec::LFO4_SLOWER_Z, "Mod 4 / Slower Z"), (spec::LFO4_SLOWEST_X, "Mod 4 / Slowest X"), (spec::LFO4_SLOWEST_Y, "Mod 4 / Slowest Y"), (spec::LFO4_SLOWEST_Z, "Mod 4 / Slowest Z"), (file_format::TrackSetting::VELOCITY, "Velocity"), (file_format::Direction::RANDOM, "Per Note S&H"), (spec::OSC, "Osc 1"), (spec::OSC1, "Osc 1"), (spec::OSC2, "Osc 2"), (spec::OSC3, "Osc 3")];
pub static MSG_MATRIX_DESTINATION_NAMES: &[(&str, &str)] = &[(file_format::MatrixSource::NONE, "(none)"), (file_format::MatrixDestination::PITCH, "Osc / Pitch"), (file_format::PartSetting::PULSE_WIDTH, "Osc / Pulse Width"), (file_format::MatrixDestination::DETUNE, "Osc / Detune"), (spec::FINE, "Osc / Fine"), (file_format::PartSetting::INTERVAL, "Osc / Interval"), (spec::LEVEL, "Osc / Level"), (spec::OSC1_PITCH, "Osc 1 / Pitch"), (spec::OSC1_PULSE_WIDTH, "Osc 1 / Pulse Width"), (spec::OSC1_DETUNE, "Osc 1 / Detune"), (spec::OSC1_FINE, "Osc 1 / Fine"), (spec::OSC1_MIX, "Osc 1 / Mix"), (spec::OSC2_PITCH, "Osc 2 / Pitch"), (spec::OSC2_PULSE_WIDTH, "Osc 2 / Pulse Width"), (spec::OSC2_DETUNE, "Osc 2 / Detune"), (spec::OSC2_FINE, "Osc 2 / Fine"), (spec::OSC2_MIX, "Osc 2 / Mix"), (spec::OSC3_PITCH, "Osc 3 / Pitch"), (spec::OSC3_PULSE_WIDTH, "Osc 3 / Pulse Width"), (spec::OSC3_DETUNE, "Osc 3 / Detune"), (spec::OSC3_FINE, "Osc 3 / Fine"), (spec::OSC3_MIX, "Osc 3 / Mix"), (spec::TONE, "Osc / Tone"), (spec::DRIVEN_BY, "Osc / Driven by"), (spec::FOLD_OVER, "Osc / Fold-over"), (spec::BLUR, "Osc / Blur"), (spec::SHRED, "Osc / Shred"), (spec::LOW_PASS, "Osc / Low pass"), (spec::ENVELOPE, "Osc / Envelope"), (spec::ENV_MOD, "Osc / Env Mod"), (spec::OCTAVE_UP, "Osc / Octave up"), (spec::OCTAVE_DOWN, "Osc / Octave down"), (spec::SUB, "Osc / Sub"), (spec::DRIVE, "Osc / Drive"), (spec::HARMONICS, "Osc / Harmonics"), (spec::SPREAD, "Osc / Spread"), (spec::MORPH, "Osc / Morph"), (spec::FOLD, "Osc / Fold"), (spec::ATTACK, "Osc / Attack"), (spec::HOLD, "Osc / Hold"), (spec::DECAY, "Osc / Decay"), (spec::CURVE, "Osc / Curve"), (spec::BEND, "Osc / Bend"), (spec::BEND_TIME, "Osc / Bend time"), (spec::GRAIN, "Osc / Grain"), (file_format::PartSetting::CUTOFF, "Filter / Cutoff"), (file_format::PartSetting::RESONANCE, "Filter / Resonance"), (file_format::MatrixDestination::AMP, "Amp / Level"), (spec::LFO1_RATE, "Mod 1 / Rate"), (spec::LFO2_RATE, "Mod 2 / Rate"), (spec::LFO3_RATE, "Mod 3 / Rate"), (spec::LFO4_RATE, "Mod 4 / Rate"), (spec::LFO1_SLOW, "Mod 1 / A"), (spec::LFO1_SLOWER, "Mod 1 / B"), (spec::LFO2_SLOW, "Mod 2 / A"), (spec::LFO2_SLOWER, "Mod 2 / B"), (spec::LFO3_SLOW, "Mod 3 / A"), (spec::LFO3_SLOWER, "Mod 3 / B"), (spec::LFO4_SLOW, "Mod 4 / A"), (spec::LFO4_SLOWER, "Mod 4 / B"), (spec::FX1_SPEED, "FX 1 / Speed"), (spec::FX2_SPEED, "FX 2 / Speed"), (spec::FX3_SPEED, "FX 3 / Speed"), (spec::FX4_SPEED, "FX 4 / Speed"), (spec::FX1_LOW_BOOST, "FX 1 / Low Boost"), (spec::FX1_LOW_ATTEN, "FX 1 / Low Atten"), (spec::FX1_HIGH_BOOST, "FX 1 / High Boost"), (spec::FX1_BANDWIDTH, "FX 1 / Bandwidth"), (spec::FX1_HIGH_ATTEN, "FX 1 / High Atten"), (spec::FX2_LOW_BOOST, "FX 2 / Low Boost"), (spec::FX2_LOW_ATTEN, "FX 2 / Low Atten"), (spec::FX2_HIGH_BOOST, "FX 2 / High Boost"), (spec::FX2_BANDWIDTH, "FX 2 / Bandwidth"), (spec::FX2_HIGH_ATTEN, "FX 2 / High Atten"), (spec::FX3_LOW_BOOST, "FX 3 / Low Boost"), (spec::FX3_LOW_ATTEN, "FX 3 / Low Atten"), (spec::FX3_HIGH_BOOST, "FX 3 / High Boost"), (spec::FX3_BANDWIDTH, "FX 3 / Bandwidth"), (spec::FX3_HIGH_ATTEN, "FX 3 / High Atten"), (spec::FX4_LOW_BOOST, "FX 4 / Low Boost"), (spec::FX4_LOW_ATTEN, "FX 4 / Low Atten"), (spec::FX4_HIGH_BOOST, "FX 4 / High Boost"), (spec::FX4_BANDWIDTH, "FX 4 / Bandwidth"), (spec::FX4_HIGH_ATTEN, "FX 4 / High Atten"), (spec::FX1_LOW_FREQ, "FX 1 / Low Freq"), (spec::FX1_HIGH_FREQ, "FX 1 / High Freq"), (spec::FX1_SHELF, "FX 1 / Shelf"), (spec::FX1_LOW_GAIN, "FX 1 / Low Gain"), (spec::FX1_HIGH_GAIN, "FX 1 / High Gain"), (spec::FX1_TILT, "FX 1 / Tilt"), (spec::FX1_PIVOT, "FX 1 / Pivot"), (spec::FX2_LOW_FREQ, "FX 2 / Low Freq"), (spec::FX2_HIGH_FREQ, "FX 2 / High Freq"), (spec::FX2_SHELF, "FX 2 / Shelf"), (spec::FX2_LOW_GAIN, "FX 2 / Low Gain"), (spec::FX2_HIGH_GAIN, "FX 2 / High Gain"), (spec::FX2_TILT, "FX 2 / Tilt"), (spec::FX2_PIVOT, "FX 2 / Pivot"), (spec::FX3_LOW_FREQ, "FX 3 / Low Freq"), (spec::FX3_HIGH_FREQ, "FX 3 / High Freq"), (spec::FX3_SHELF, "FX 3 / Shelf"), (spec::FX3_LOW_GAIN, "FX 3 / Low Gain"), (spec::FX3_HIGH_GAIN, "FX 3 / High Gain"), (spec::FX3_TILT, "FX 3 / Tilt"), (spec::FX3_PIVOT, "FX 3 / Pivot"), (spec::FX4_LOW_FREQ, "FX 4 / Low Freq"), (spec::FX4_HIGH_FREQ, "FX 4 / High Freq"), (spec::FX4_SHELF, "FX 4 / Shelf"), (spec::FX4_LOW_GAIN, "FX 4 / Low Gain"), (spec::FX4_HIGH_GAIN, "FX 4 / High Gain"), (spec::FX4_TILT, "FX 4 / Tilt"), (spec::FX4_PIVOT, "FX 4 / Pivot")];
/// The labels of Asheville's oscillator columns, beneath each column's heading.
use llamatron_names::{
    edit_names, file_format, generator_names, label_keys, page_names, spec, visualizer_names,
};
pub static MSG_LFO_SHOWN_LABELS: &[(&str, &str)] = &[("LFO {number} on", "On"), ("LFO {number} type", "Type"), ("LFO {number} slow", "A"), ("LFO {number} slower", "B"), ("LFO {number} slow speed", "Slow speed"), ("LFO {number} slower speed", "Slower speed"), ("LFO {number} slowest speed", "Slowest speed"), ("LFO {number} sync", "Sync"), ("LFO {number} fade in", "Fade in"), ("LFO {number} division", "Rate"), ("LFO {number} shape", "Shape"), ("LFO {number} speed", "Speed"), ("LFO {number} rate", "Rate"), ("LFO {number} ratio", "Rate"), ("LFO {number} key", "Key"), ("LFO {number} restart", "Restart")];
pub static MSG_SID_WAVE_NAMES: &[(&str, &str)] = &[(file_format::Waveform::TRIANGLE, "Triangle"), (file_format::AcidWave::SAW, "Saw"), (file_format::Waveform::PULSE, "Pulse"), (file_format::PartSetting::NOISE, "Noise")];
pub const MSG_DEFAULT_VELOCITY_LABEL: &str = "Default velocity";
pub const MSG_LISTED_GENERATOR: &str = "{kind} ({name})";
pub const MSG_GENERATORS_FIELD_LABEL: &str = "Generators";
