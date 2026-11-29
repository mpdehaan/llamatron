// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The labels the pages show beside their fields and over their columns; the song wizard's are in song_wizard.rs and
//! the built-in synths' in synths.rs.


pub static DRAW_NOTE_ROWS: &[(&str, &str)] = &[("AD", file_format::Row::AD_NOTE), ("BD", file_format::Row::BD_NOTE), ("CD", file_format::Row::CD_NOTE), ("DD", file_format::Row::DD_NOTE), ("ED", file_format::Row::ED_NOTE), ("FD", file_format::Row::FD_NOTE), ("GD", file_format::Row::GD_NOTE), ("HD", file_format::Row::HD_NOTE)];
pub static DRAW_RESET_ROWS: &[(&str, &str)] = &[("AD", file_format::Row::AD_RESET), ("BD", file_format::Row::BD_RESET), ("CD", file_format::Row::CD_RESET), ("DD", file_format::Row::DD_RESET), ("ED", file_format::Row::ED_RESET), ("FD", file_format::Row::FD_RESET), ("GD", file_format::Row::GD_RESET), ("HD", file_format::Row::HD_RESET)];
pub static DRAW_VELOCITY_ROWS: &[(&str, &str)] = &[("AD", file_format::Row::AD_VELOCITY), ("BD", file_format::Row::BD_VELOCITY), ("CD", file_format::Row::CD_VELOCITY), ("DD", file_format::Row::DD_VELOCITY), ("ED", file_format::Row::ED_VELOCITY), ("FD", file_format::Row::FD_VELOCITY), ("GD", file_format::Row::GD_VELOCITY), ("HD", file_format::Row::HD_VELOCITY)];
pub static STATEMENT_ROWS: &[(&str, &[&str])] = &[(file_format::StepStatement::STOP, &[file_format::Row::STOP_C1, file_format::Row::STOP_C2, file_format::Row::STOP_C3, file_format::Row::STOP_C4, file_format::Row::STOP_C5]), (file_format::LfoSetting::RESTART, &[file_format::Row::RESTART_C1, file_format::Row::RESTART_C2, file_format::Row::RESTART_C3, file_format::Row::RESTART_C4, file_format::Row::RESTART_C5]), (file_format::TrackSetting::MUTE, &[file_format::Row::MUTE_C1, file_format::Row::MUTE_C2, file_format::Row::MUTE_C3, file_format::Row::MUTE_C4, file_format::Row::MUTE_C5])];
pub static MSG_QUIT_BUTTONS: &[&str] = &["Quit without saving", "Save, then Quit", "CANCEL"];
pub const MSG_OK_BUTTON: &str = "OK";
pub static MSG_OK_CANCEL_BUTTONS: &[&str] = &["OK", "CANCEL"];
pub static MSG_CONFIRM_BUTTONS: &[&str] = &["YES", "NO"];
pub const MSG_STATEMENT_IGNORED: &str = "ignored";
pub const MSG_STATEMENT_REGISTER_TITLE: &str = "Draw";
pub const MSG_STATEMENT_OPERATOR_TITLE: &str = "Operator";
pub const MSG_STATEMENT_VALUE_TITLE: &str = "Value";
pub const MSG_STATEMENT_COMPARISON_TITLE: &str = "Comparison";
pub const MSG_STATEMENT_NUMBER_CHOICE: &str = "number";
pub const MSG_STATEMENT_LINE_LABEL: &str = " ";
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
pub const MSG_PATTERN_LABEL: &str = "Pattern";
pub const MSG_LOOP_LABEL: &str = "Loop";
pub const MSG_DIRECTION_LABEL: &str = "Step direction";
pub const MSG_MORPH_TO_LABEL: &str = "Morph to";
pub const MSG_MORPH_DIRECTION_LABEL: &str = "Morph direction";
pub const MSG_GRAB_TRACK_LABEL: &str = "Grab track";
pub const MSG_INSTRUMENT_LABEL: &str = "Instrument";
pub const MSG_LISTEN_LABEL: &str = "Listen";
pub const MSG_STOP_LISTENING_LABEL: &str = "Stop";
pub const MSG_FOLLOW_ACTION_LABEL: &str = "Follow action";
pub const MSG_DEFAULT_FOLLOW_ACTION_LABEL: &str = "Follow action";
pub static MSG_FOLLOW_ACTION_NAMES: &[(&str, &str)] = &[(file_format::FollowAction::WITH_SCENE, "With Scene"), (file_format::FollowAction::NEXT, "Next"), (file_format::InstrumentKind::OFF, "Off")];
pub const MSG_LAUNCH_TOGETHER_LABEL: &str = "Launch together";
pub const MSG_SCENE_SECTION_LABEL: &str = "Section";
pub const MSG_NO_FILE_CRUMB: &str = "(unsaved)";
pub const MSG_EDITING_CAPTION: &str = "EDITING {what}: {name}";
pub static MSG_CAPTION_WORDS: &[(&str, &str)] = &[(file_format::Section::SONGS, spec::SONG), (file_format::Section::PATTERNS, file_format::ClipSlotSetting::PATTERN), (file_format::Section::CHAINS, file_format::FileLayout::CHAIN), (file_format::Section::SCALES, file_format::SongSetting::SCALE), (file_format::Section::GROOVES, file_format::SongSetting::GROOVE), (file_format::Section::INSTRUMENTS, file_format::TrackSetting::INSTRUMENT), (file_format::Section::TRACKS, file_format::FileLayout::TRACK)];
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
pub const MSG_OPENED_ITEM_CRUMB: &str = "{word}: {name}";
pub struct PageName;

impl PageName {
    pub const FILE: &'static str = "File/Global";
    pub const SONGS: &'static str = "Songs";
    pub const WIZARD: &'static str = "Wizard";
    pub const PATTERNS: &'static str = "Patterns";
    pub const GENERATORS: &'static str = "Generators";
    pub const SCALES: &'static str = "Scales";
    pub const GROOVES: &'static str = "Grooves";
    pub const INSTRUMENTS: &'static str = "Instruments";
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
    pub const INSTRUMENTS: &'static str = "INSTRUMENTS";
    pub const DRAWS: &'static str = "DRAWS";
    pub const ARRANGE: &'static str = "ARRANGE";
    pub const EXPORT: &'static str = "EXPORT";
    pub const PDF: &'static str = "PDF";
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
    pub const GENERATOR: &'static str = "GENERATOR";
    pub const ORDER: &'static str = "ORDER";
    pub const COUNTS: &'static str = "COUNTS";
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
    pub const SELECT_CHAIN: &'static str = "SELECT CHAIN";
    pub const SELECT_GROOVE: &'static str = "SELECT GROOVE";
    pub const SELECT_INSTRUMENT: &'static str = "SELECT INSTRUMENT";
    pub const SELECT_ANY_GENERATOR: &'static str = "SELECT GENERATOR";
    pub const SELECT_FILE: &'static str = "SELECT FILE";
}

pub const MSG_GENRE_LABEL: &str = "Genre";
pub const MSG_SUBGENRE_LABEL: &str = "Subgenre";
pub const MSG_VARIANT_LABEL: &str = "Variant";
pub const MSG_LIVE_RESPONSIVENESS_LABEL: &str = "Live response";
pub const MSG_PREVIEW_INSTRUMENT_LABEL: &str = "Preview instrument";
pub const MSG_PREVIEW_INSTRUMENT_UNSET: &str = "(General MIDI piano)";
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
pub const MSG_GLOBAL_TAB: &str = "Global";
pub const MSG_GENERAL_HEADING: &str = "General";
pub const MSG_DEFAULTS_HEADING: &str = "Defaults";
pub const MSG_TRACK_INSTRUMENT_DEFAULT_LABEL: &str = "Track Inst. Default";
pub static MSG_TRACK_INSTRUMENT_DEFAULT_NAMES: &[(&str, &str)] = &[(words::FLUIDSYNTH, "Sampled (FluidSynth)"), (file_format::TrackSetting::BUILT_IN, "LlamaSynth"), (words::EXTERNAL_MIDI, "External MIDI")];
pub const MSG_HIDE_VISUALIZERS_LABEL: &str = "Hide Visualizers";
pub const MSG_PROTECTED_LABEL: &str = "Protected";
pub static MSG_OCTAVE_LABEL_NAMES: &[(&str, &str)] = &[(file_format::OctaveLabels::LIVE, "Live (middle C is C3)"), (file_format::OctaveLabels::LLAMATRON, "llamatron (middle C is C5)")];
pub const MSG_DESCRIPTION_LABEL: &str = "Description";
pub const MSG_NOTES_LABEL: &str = "Notes";
pub static MSG_EXPORT_CATEGORIES: &[&str] = &["Ableton Live set", "MIDI …", "WAV", "PDF …"];
pub const MSG_MIDI_EXPORT_HEADING: &str = "MIDI";
pub const MSG_PACKET_HEADING: &str = "PACKET, one PDF of the pages ticked";
pub static MSG_PACKET_PAGE_NAMES: &[&str] = &["Piano roll", "Chord changes", "Chord chart", "Chord sequence"];
pub const MSG_PDF_CHORDS_LABEL: &str = "Chords";
pub static MSG_CHORD_LEVEL_NAMES: &[&str] = &["Triads", "Sevenths", "As played"];
pub const MSG_PDF_TRACK: &str = "TRACK";
pub const MSG_PDF_ROLE: &str = "ROLE";
pub const MSG_PDF_IN: &str = "IN";
pub static MSG_TRACK_ROLE_NAMES: &[&str] = &[words::LEAD, words::HARMONY, words::PAD, file_format::Row::BASS, words::COUNTER, spec::DRUMS];
pub const MSG_NO_ROLE: &str = "silent";
pub const MSG_EXPORT_DIRECTORY: &str = "Export directory: {directory}   writes {files}";
pub const MSG_NO_FILES: &str = "nothing";
pub const MSG_REPLACES_FILES: &str = ", replacing {count}";
pub static MSG_PDF_EXPORT_BUTTONS: &[&str] = &["Export", "CANCEL"];
pub static MSG_MIDI_EXPORT_CHOICES: &[&str] = &["Stems, a file for each track", "Multitrack, one file", "Clips, a file for each clip", "General MIDI, one file with sounds"];
pub static MSG_NOTES_BUTTONS: &[&str] = &["Save", "CANCEL"];
pub const MSG_DRUM_KIND: &str = "drum";
pub const MSG_GROUP_HEADING: &str = "{mark} {name} ({count})";
pub const MSG_UNGROUPED: &str = "Ungrouped";
pub const MSG_NEW_GROUP_TAB: &str = "+ New";
pub const MSG_SCALE_LENGTH_LABEL: &str = "Scale length";
pub const MSG_DRUM_PATTERN_LABEL: &str = "Drum pattern";
pub static MSG_NEW_PATTERN_BUTTONS: &[&str] = &["OK", "CANCEL"];
pub const MSG_NEW_GROUP_BUTTON: &str = "[ New Pattern Group ]";
pub const MSG_NOTES_KIND: &str = "notes";
pub const MSG_CHAIN_LABEL: &str = "Chain";
pub const MSG_EVERY_LABEL: &str = "Every";
pub const MSG_STEPS_TO_B_LABEL: &str = "Steps to B";
pub const MSG_DRIFT_DIRECTION_LABEL: &str = "Direction";
pub static MSG_DRIFT_VALUE_LABELS: &[(&str, &str)] = &[(file_format::TrackSetting::VELOCITY, "Vel+="), (file_format::Row::PROBABILITY, "Prob ±"), (file_format::Row::DEGREE, "Degree +"), (file_format::DriftValue::DEGREE_RANDOM, "Degree random"), (file_format::SongSetting::SCALE, "Scale"), (file_format::DriftValue::SCALE_PROBABILITY, "Scale prob"), (file_format::ScaleSetting::ROOT, "Root"), (file_format::DriftValue::ROOT_PROBABILITY, "Root prob")];
pub static MSG_SHAPE_NAMES: &[(&str, &str)] = &[(file_format::Shape::DENSITY, "Density"), (file_format::Shape::SWELL, "Swell"), (file_format::Shape::ARTICULATE, "Articulate")];
pub static MSG_SHAPE_FIELD_LABELS: &[(&str, &str)] = &[(file_format::RampPart::START, "{shape} start"), (file_format::RampPart::END, "{shape} end"), (file_format::RampPart::OVER, "{shape} over"), (file_format::ShapePart::THEN, "{shape} then")];
pub static MSG_SHAPE_PART_LABELS: &[(&str, &str)] = &[(file_format::RampPart::START, "Start"), (file_format::RampPart::END, "End"), (file_format::RampPart::OVER, "Over"), (file_format::ShapePart::THEN, "Then")];
pub const MSG_WHOLE_SPAN: &str = "(whole)";
pub const MSG_CHORDS_FROM_LABEL: &str = "Chords from";
pub const MSG_MUSICIAN_INSTRUMENT_LABEL: &str = "Instrument";
pub const MSG_TUNE_FROM_LABEL: &str = "Tune from";
pub const MSG_MUSICIAN_ACTIVITY_LABEL: &str = "Activity";
pub const MSG_MUSICIAN_LOUDNESS_LABEL: &str = "Loudness";
pub const MSG_MUSICIAN_LOOSENESS_LABEL: &str = "Looseness";
pub const MSG_MUSICIAN_GIVES_WAY_LABEL: &str = "Gives way";
pub const MSG_MUSICIAN_ACCENTS_LABEL: &str = "Accents";
pub const MSG_MUSICIAN_NOTES_LABEL: &str = "Notes";
pub const MSG_MUSICIAN_RANGE_LABEL: &str = "Range";
pub const MSG_MUSICIAN_PLAYS_LABEL: &str = "Plays";
pub const MSG_MUSICIAN_PLAYED_LABEL: &str = "Played";
pub const MSG_MUSICIAN_INSTRUMENT_CHOICE: &str = "(instrument)";
pub const MSG_GUITAR_SHAPE_LABEL: &str = "Shape chords";
pub const MSG_GUITAR_TUNING_LABEL: &str = "Tuning";
pub const MSG_GUITAR_POSITION_LABEL: &str = "Position";
pub const MSG_GUITAR_CAPO_LABEL: &str = "Capo";
pub const MSG_GUITAR_STRINGS_LABEL: &str = "Strings";
pub const MSG_GUITAR_SINGLE_NOTES_LABEL: &str = "Single notes";
pub const MSG_GUITAR_STROKES_LABEL: &str = "Play strokes";
pub const MSG_GUITAR_BAR_LABEL: &str = "Bar";
pub const MSG_GUITAR_LET_RING_LABEL: &str = "Let ring";
pub const MSG_GUITAR_SPREAD_LABEL: &str = "Spread";
pub const MSG_GUITAR_FADE_LABEL: &str = "Fade";
pub const MSG_GUITAR_LOOSE_TIMING_LABEL: &str = "Loose timing";
pub const MSG_GUITAR_UPSTROKE_LABEL: &str = "Upstroke strings";
pub static MSG_GUITAR_TUNING_NAMES: &[(&str, &str)] = &[(file_format::Tuning::STANDARD, file_format::Tuning::STANDARD), (file_format::Tuning::DROP_D, "drop D"), (file_format::Tuning::OPEN_G, "open G"), (file_format::Tuning::OPEN_D, "open D"), (file_format::Tuning::DADGAD, "DADGAD")];
pub static MSG_GUITAR_SINGLE_NOTES_NAMES: &[(&str, &str)] = &[(file_format::SingleNotes::LEAVE, file_format::SingleNotes::LEAVE), (file_format::SingleNotes::POWER_CHORD, "power chord"), (file_format::SingleNotes::SCALE_CHORD, "scale chord"), (file_format::Row::OCTAVE, file_format::Row::OCTAVE), (file_format::SingleNotes::THIRD_ABOVE, "third above"), (file_format::SingleNotes::DOUBLE_STOP, "double stop")];
pub const MSG_GUITAR_COLOR_LABEL: &str = "Color";
pub static MSG_GUITAR_COLOR_NAMES: &[(&str, &str)] = &[(file_format::ChordColor::AS_WRITTEN, "as written"), (file_format::ChordColor::ADD_9, "add 9"), (file_format::ChordColor::SUS_2, "sus 2"), (file_format::ChordColor::SUS_4, "sus 4"), (file_format::ChordColor::NO_THIRD, "no third")];
pub const MSG_GUITAR_APPROACH_LABEL: &str = "Approach";
pub static MSG_GUITAR_APPROACH_NAMES: &[(&str, &str)] = &[(file_format::InstrumentKind::OFF, file_format::InstrumentKind::OFF), (file_format::Approach::FROM_BELOW, "from below"), (file_format::Approach::FROM_ABOVE, "from above")];
pub static MSG_GUITAR_STROKE_NAMES: &[(&str, &str)] = &[(file_format::Stroke::NOTHING, file_format::Stroke::NOTHING), (file_format::ChipDirection::DOWN, file_format::ChipDirection::DOWN), (file_format::ChipDirection::UP, file_format::ChipDirection::UP), (file_format::TrackSetting::MUTE, file_format::TrackSetting::MUTE), (file_format::Stroke::STAB, file_format::Stroke::STAB), (file_format::Row::BASS, file_format::Row::BASS), (file_format::Stroke::MUTED_BASS, "muted bass"), (file_format::Stroke::ALT_BASS, "alt bass"), (file_format::Stroke::SQUEAL, file_format::Stroke::SQUEAL), (file_format::Stroke::STRING_1, "string 1"), (file_format::Stroke::STRING_2, "string 2"), (file_format::Stroke::STRING_3, "string 3"), (file_format::Stroke::STRING_4, "string 4")];
pub static MSG_READY_BAR_NAMES: &[(&str, &str)] = &[(file_format::ReadyBar::FOLK_STRUM, "folk strum"), (file_format::ReadyBar::BOOM_CHICK, "boom-chick"), (file_format::ReadyBar::TRAVIS_PICK, "travis pick"), (file_format::ReadyBar::CROSSPICK, file_format::ReadyBar::CROSSPICK), (file_format::ReadyBar::FOUR_TO_THE_BAR, "four to the bar"), (file_format::ReadyBar::BACKBEAT, file_format::ReadyBar::BACKBEAT), (file_format::ReadyBar::BOOGIE, file_format::ReadyBar::BOOGIE), (file_format::ReadyBar::SHUFFLE, file_format::ReadyBar::SHUFFLE), (file_format::ReadyBar::SCRATCH, file_format::ReadyBar::SCRATCH), (file_format::Doubling::ALL_DOWN, "all down"), (file_format::ReadyBar::ARENA, file_format::ReadyBar::ARENA), (file_format::ReadyBar::CHUG, file_format::ReadyBar::CHUG), (file_format::ReadyBar::GALLOP, file_format::ReadyBar::GALLOP), (file_format::ReadyBar::THRASH, file_format::ReadyBar::THRASH), (file_format::ReadyBar::TREMOLO, file_format::ReadyBar::TREMOLO), (file_format::ReadyBar::CHIME, file_format::ReadyBar::CHIME), (file_format::ReadyBar::ROLL_UP, "roll up"), (file_format::ReadyBar::ROLL_DOWN, "roll down"), (file_format::ReadyBar::HELD, file_format::ReadyBar::HELD), (file_format::ReadyBar::SKANK, file_format::ReadyBar::SKANK), (file_format::ReadyBar::DISCO, file_format::ReadyBar::DISCO), (file_format::ReadyBar::PEDAL_RIFF, "pedal riff"), (file_format::ReadyBar::POWER_GROOVE, "power groove"), (file_format::ReadyBar::FIVE_BEAT, "five beat"), (file_format::ReadyBar::STRUM_AND_CLICK, "strum and click"), (file_format::ReadyBar::SLOW_PICK, "slow pick"), (file_format::ReadyBar::FOUR_STOMPS, "four stomps")];
pub const MSG_OWN_BAR: &str = "custom";
pub const MSG_STROKE_ROW_LABEL: &str = "Stroke";
pub const MSG_ACCENT_ROW_LABEL: &str = "Accent";
pub const MSG_READY_BARS_TITLE: &str = "Ready-made bar";
pub const MSG_SOURCE_TRACK_LABEL: &str = "Source track";
pub const MSG_ROOT_IN_BASS_LABEL: &str = "Keep the root in the bass";
pub const MSG_TABS_LABEL: &str = "Tabs";
pub const MSG_SETTINGS_TAB: &str = "Settings";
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
pub const MSG_BUILT_IN_WORD: &str = "built-in";
pub const MSG_ENABLED_LABEL: &str = "Enabled";
pub const MSG_RESTART_LABEL: &str = "Restart";
pub const MSG_STEP_NUMBER_ROW_LABEL: &str = "Step";
pub static MSG_RESTART_NAMES: &[(&str, &str)] = &[(file_format::Restart::EVERY_CLIP, "every clip"), (file_format::Restart::ON_NEW_SCENE, "on new scene"), (file_format::Restart::WHOLE_SONG, "whole song")];
pub const MSG_CHORDS_LABEL: &str = "Chords";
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
pub const MSG_DRUM_LABEL: &str = "Drum";
pub const MSG_DRUM_TRACK_KIND: &str = "Drum";
pub const MSG_MELODIC_TRACK_KIND: &str = "Melodic";
pub const MSG_MUTE_LABEL: &str = "Mute";
pub const MSG_TRANSPOSE_LABEL: &str = "Transpose";
pub const MSG_LOWEST_OCTAVE_LABEL: &str = "Lowest octave";
pub const MSG_HIGHEST_OCTAVE_LABEL: &str = "Highest octave";
pub const MSG_CC_LABEL: &str = "CC {number}";
pub const MSG_STEP_LABEL: &str = "Step";
pub const MSG_ORDER_LABEL: &str = "Order";
pub const MSG_OCTAVE_RANGE_LABEL: &str = "Octave range";
pub const MSG_OCTAVE_JUMP_LABEL: &str = "Octave jump";
pub const MSG_OFFSETS_LABEL: &str = "Offsets";
pub const MSG_STEP_ROW_LABEL: &str = " Step";
pub const MSG_OFFSET_ROW_LABEL: &str = " Offset";
pub const MSG_ROOT_LABEL: &str = "Root";
pub const MSG_KIND_LABEL: &str = "Kind";
pub static MSG_SHORT_SCALE_NAMES: &[(&str, &str)] = &[(file_format::ScaleKind::WHOLE_HALF_DIMINISHED, "whole half dim"), (file_format::ScaleKind::HALF_WHOLE_DIMINISHED, "half whole dim"), (file_format::ScaleKind::LYDIAN_DOMINANT, "lydian dom"), (file_format::ScaleKind::BEBOP_DOMINANT, "bebop dom"), (file_format::ScaleKind::PHRYGIAN_DOMINANT, "phrygian dom")];
pub const MSG_DRAW_NOTE_LABEL: &str = "Note+={name}";
pub const MSG_DRAW_VELOCITY_LABEL: &str = "Vel+={name}";
pub const MSG_DRAW_RESET_LABEL: &str = "Reset {name}";
pub static MSG_COPY_PATTERNS_CHOICES: &[&str] = &["the same patterns", "copies of the patterns"];
pub const MSG_DRAW_DIRECTION_LABEL: &str = "Direction";
pub const MSG_DRAW_SLOTS_LABEL: &str = "Slots";
pub const MSG_DRAW_VALUE_MIN_LABEL: &str = "Value Min";
pub const MSG_DRAW_VALUE_MAX_LABEL: &str = "Value Max";
pub const MSG_DRAW_CONDITIONS_REDRAW_LABEL: &str = "Conditions redraw";
pub const MSG_DRAW_STRIP_LABEL: &str = "Strip";
pub const MSG_PICKER_CONSTANT_HEADING: &str = "--Constant--";
pub const MSG_PICKER_DRAWS_HEADING: &str = "--Draws--";
pub const MSG_DRAW_STRIP_SLOT_ROW: &str = "slot";
pub const MSG_DRAW_STRIP_VALUE_ROW: &str = "value";
pub const MSG_STATEMENT_ROW_LABEL: &str = "c{place}";
pub static MSG_ROW_LABELS: &[(&str, &str)] = &[(file_format::Row::DEGREE, "Degree"), (file_format::Row::GATE, "Gate"), (file_format::Row::DOT, "Dot"), (file_format::Row::ACCIDENTAL, "#/b"), (file_format::Row::OCTAVE, "Octave"), (file_format::Row::CHORD, "Chord"), (file_format::Row::INVERSION, "Inversion"), (file_format::Row::DOUBLE, "Double"), (file_format::Row::OMIT, "Omit"), (file_format::Row::BASS, "Bass"), (file_format::Row::BASS_OCTAVE, "Bass Octave"), (file_format::Row::TENSION, "Tension"), (file_format::Row::CHORD_SCALE, "Scale"), (file_format::TrackSetting::VELOCITY, "Velocity"), (file_format::TrackSetting::ACCENT, "Accent"), (file_format::Row::PROBABILITY, "Probability"), (file_format::Row::GLIDE, "Glide"), (file_format::Row::TIE, "Tie"), (file_format::Row::RATCHET, "Ratchet"), (file_format::Row::RATCHET_OFFSET, "Ratchet Offset"), (file_format::Row::GRAB, "Grab"), (file_format::Row::KEYSWITCH, "Keyswitch"), (file_format::Row::CC1, "CC 1"), (file_format::Row::CC2, "CC 2"), (file_format::Row::CC3, "CC 3"), (file_format::Row::CC4, "CC 4"), (file_format::Row::SLIDE, "Slide"), (file_format::Row::AD_NOTE, "Note+=AD"), (file_format::Row::BD_NOTE, "Note+=BD"), (file_format::Row::CD_NOTE, "Note+=CD"), (file_format::Row::DD_NOTE, "Note+=DD"), (file_format::Row::ED_NOTE, "Note+=ED"), (file_format::Row::FD_NOTE, "Note+=FD"), (file_format::Row::GD_NOTE, "Note+=GD"), (file_format::Row::HD_NOTE, "Note+=HD"), (file_format::Row::AD_VELOCITY, "Vel+=AD"), (file_format::Row::BD_VELOCITY, "Vel+=BD"), (file_format::Row::CD_VELOCITY, "Vel+=CD"), (file_format::Row::DD_VELOCITY, "Vel+=DD"), (file_format::Row::ED_VELOCITY, "Vel+=ED"), (file_format::Row::FD_VELOCITY, "Vel+=FD"), (file_format::Row::GD_VELOCITY, "Vel+=GD"), (file_format::Row::HD_VELOCITY, "Vel+=HD"), (file_format::Row::AD_RESET, "Reset AD"), (file_format::Row::BD_RESET, "Reset BD"), (file_format::Row::CD_RESET, "Reset CD"), (file_format::Row::DD_RESET, "Reset DD"), (file_format::Row::ED_RESET, "Reset ED"), (file_format::Row::FD_RESET, "Reset FD"), (file_format::Row::GD_RESET, "Reset GD"), (file_format::Row::HD_RESET, "Reset HD"), (file_format::Row::STOP_C1, words::C1), (file_format::Row::STOP_C2, words::C2), (file_format::Row::STOP_C3, words::C3), (file_format::Row::STOP_C4, words::C4), (file_format::Row::STOP_C5, words::C5), (file_format::Row::RESTART_C1, words::C1), (file_format::Row::RESTART_C2, words::C2), (file_format::Row::RESTART_C3, words::C3), (file_format::Row::RESTART_C4, words::C4), (file_format::Row::RESTART_C5, words::C5), (file_format::Row::MUTE_C1, words::C1), (file_format::Row::MUTE_C2, words::C2), (file_format::Row::MUTE_C3, words::C3), (file_format::Row::MUTE_C4, words::C4), (file_format::Row::MUTE_C5, words::C5)];
pub static MSG_SECTION_NAMES: &[(&str, &str)] = &[(words::BASICS, "Basics"), (words::CHORD_SECTION, "Chord"), (words::TIMING, "Timing"), (words::KEYSWITCH_SECTION, "Keyswitch"), (words::ADVANCED, "Advanced"), (file_format::TrackSetting::CC, "CCs"), (words::DRAW_APPLY, "Use Draws"), (words::STOP_WHEN, "Stop When"), (words::RESTART_WHEN, "Restart When"), (words::MUTE_WHEN, "Mute When")];
pub const MSG_SECTION_LABEL: &str = "{mark} {name}";
pub static MSG_SECTION_HINTS: &[(&str, &str)] = &[(words::ADVANCED, "Advanced: Grab plays the Grab track's last note"), (file_format::TrackSetting::CC, "CCs: the track sets each row's CC number"), (words::DRAW_APPLY, "Use Draws: Note+= and Vel+= add (+) or subtract (-) a draw's next value"), (words::STOP_WHEN, "Stop When: the clip is done at a step whose statement is true"), (words::RESTART_WHEN, "Restart When: the pattern starts over at a step whose statement is true"), (words::MUTE_WHEN, "Mute When: a step whose statement is true does not sound")];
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

pub static MSG_MUNGE_CHOICES: &[&str] = &["reverse after (cursor)", "reverse before (cursor)", "reverse all", "pivot (cursor)", "randomize all", "copy before to end (cursor)", "copy after to end (cursor)", "copy before to start (cursor)", "copy after to start (cursor)", "randomize after (cursor)", "randomize before (cursor)", "clear all except pitch", "clear conditions", "roll left (N)", "roll right (N)", "clear chords", words::MIRROR, "interleave (pattern)", "smooth CCs", "smooth velocity", "splice after (pattern)", "splice before (pattern)", "split into new patterns (N)", "splice (pattern, cursor)", "roll left (cursor)", "roll right (cursor)", "join repeated notes", "divide long notes", "randomize rhythm", "randomize pitches", "reverse pitches", "clear every Nth step (N)", "crop (cursor)", "humanize velocity (N)", "invert melody (cursor)", "apply voice leading (no octave shift)", "apply voice leading (octave shift)"];
pub const MSG_PATTERN_DIRECTION_OPTION: &str = "from pattern";
pub static MSG_DOUBLINGS: &[(&str, &str)] = &[(file_format::Doubling::LOW_UP, "low +8"), (file_format::Doubling::ALL_UP, "all +8"), (file_format::Doubling::ALL_DOWN, "all -8"), (file_format::Doubling::TOP_DOWN, "top -8")];
pub static MSG_CHORD_NAMES: &[(&str, &str)] = &[("+P8", file_format::Row::OCTAVE), ("+m3", "minor 3rd"), ("+M3", "major 3rd"), ("+P4", "perfect 4th"), ("+m6", "minor 6th"), ("+M6", "major 6th"), ("M", file_format::Quality::MAJOR), (file_format::ChordSymbol::MINOR, file_format::NamedProgression::MINOR), (file_format::ChordSymbol::DIMINISHED, file_format::Quality::DIMINISHED), (file_format::ChordSymbol::AUGMENTED, file_format::Quality::AUGMENTED), (file_format::ChordSymbol::SUS2, file_format::ChordSymbol::SUS2), (file_format::ChordSymbol::SUS4, file_format::ChordSymbol::SUS4), (file_format::ChordSymbol::POWER, "power chord"), ("M6", "six chord"), (file_format::ChordSymbol::MINOR6, "minor six chord"), (file_format::ChordSymbol::DOMINANT7, "dominant seven"), ("M7", "major seven"), (file_format::ChordSymbol::MINOR7, "minor seven"), ("mM7", "minor-maj seven"), (file_format::ChordSymbol::DIMINISHED7, "dim seven"), (file_format::ChordSymbol::HALF_DIMINISHED7, "half-diminished"), (file_format::ChordSymbol::AUGMENTED7, "augmented seven"), ("augM7", "aug major seven"), ("7sus4", "seven sus4"), (file_format::ChordSymbol::ADD9, "add nine"), (file_format::ChordSymbol::MINOR_ADD9, "minor add nine"), (file_format::ChordSymbol::DOMINANT9, "dominant nine"), ("M9", "major nine"), (file_format::ChordSymbol::MINOR9, "minor nine"), (file_format::ChordSymbol::DOMINANT11, "dominant eleven"), ("M11", "major eleven"), (file_format::ChordSymbol::MINOR11, "minor eleven"), (file_format::ChordSymbol::DOMINANT13, "dom. thirteen"), ("M13", "major thirteen"), (file_format::ChordSymbol::MINOR13, "minor thirteen"), ("5", "root and fifth from the scale"), ("3", "triad from the scale"), ("7", "seventh from the scale"), ("9", "ninth from the scale"), ("11", "eleventh from the scale"), ("13", "thirteenth from the scale")];
pub const MSG_CELL_ROW_LABEL: &str = " Cell";
pub const MSG_AMOUNT_ROW_LABEL: &str = " Amount";
pub const MSG_GROOVE_LABEL: &str = "Groove";
pub const MSG_GROOVE_OFF_OPTION: &str = "(off: no groove here, whatever else chooses one)";
pub const MSG_SCALE_CATEGORY_COMMON: &str = "Common";
pub const MSG_SCALE_CATEGORY_MODES: &str = "Modes";
pub const MSG_SCALE_CATEGORY_HARMONIC_AND_MELODIC: &str = "Harm. & Melodic";
pub const MSG_SCALE_CATEGORY_PENTATONIC_AND_BLUES: &str = "Pent. & Blues";
pub const MSG_SCALE_CATEGORY_SYMMETRIC: &str = "Symmetric";
pub const MSG_SCALE_CATEGORY_JAZZ: &str = "Jazz";
pub const MSG_SCALE_CATEGORY_MIDDLE_EAST_AND_EUROPE: &str = "Mid-East/Europe";
pub const MSG_SCALE_CATEGORY_EAST_ASIA: &str = "East Asia";
pub const MSG_SCALE_CATEGORY_INDIA: &str = "India";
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
pub static MSG_ENGINE_KIND_NAMES: &[(&str, &str)] = &[(file_format::InstrumentKind::OFF, "Off"), (file_format::InstrumentKind::MIDI, "MIDI"), (words::FLUIDSYNTH, "Sampled (FluidSynth)"), (words::LLAMASYNTH, "LlamaSynth")];
pub static MSG_ROLE_NAMES: &[(&str, &str)] = &[(file_format::InstrumentRole::NORMAL, "Normal"), (file_format::InstrumentRole::PERCUSSION, "Percussion")];
pub static MSG_FILTER_SHARING_NAMES: &[(&str, &str)] = &[(file_format::FilterSharing::PER_NOTE, "Per note"), (file_format::FilterSharing::SHARED, "Shared")];
pub static MSG_PART_NAMES: &[(&str, &str)] = &[(file_format::SoundSetting::OSCILLATORS, "Osc"), (file_format::SoundPart::ENV1, "Env 1"), (file_format::SoundPart::ENV2, "Env 2"), (file_format::SoundPart::ENV3, "Env 3"), (file_format::SoundSetting::FILTER, "Filter"), (file_format::MatrixDestination::AMP, "Amp")];
pub static MSG_PART_HEADINGS: &[(&str, &str)] = &[(file_format::SoundSetting::OSCILLATORS, "Oscillators"), (file_format::SoundPart::ENV1, "Env 1 (amp)"), (file_format::SoundPart::ENV2, "Env 2 (filter)"), (file_format::SoundPart::ENV3, "Env 3"), (file_format::SoundSetting::FILTER, "Filter"), (file_format::MatrixDestination::AMP, "Amp")];
pub static MSG_PART_SETTING_NAMES: &[(&str, &str)] = &[(file_format::PartSetting::RESPONSE, "Response"), (spec::BLEED, "Bleed"), (spec::AMP_CHARACTER, "Character"), (spec::OSC1_SPEED, "Osc 1 speed"), (spec::OSC1_RATE, "Osc 1 rate"), (spec::OSC2_SPEED, "Osc 2 speed"), (spec::OSC2_RATE, "Osc 2 rate"), (spec::OSC3_SPEED, "Osc 3 speed"), (spec::OSC3_RATE, "Osc 3 rate"), (spec::MODEL, "Model"), (spec::CHARACTER, "Character"), (spec::OSC1_RANGE, "Osc 1 range"), (spec::OSC1_WAVE, "Osc 1 wave"), (spec::OSC1_SHAPE, "Osc 1 shape"), (spec::OSC1_TUNE, "Osc 1 tune"), (spec::OSC1_FINE, "Osc 1 fine"), (spec::OSC1_MIX, "Osc 1 mix"), (spec::OSC1_SUB, "Osc 1 sub"), (spec::OSC1_ON, "Osc 1 on"), (spec::OSC2_RANGE, "Osc 2 range"), (spec::OSC2_WAVE, "Osc 2 wave"), (spec::OSC2_SHAPE, "Osc 2 shape"), (spec::OSC2_TUNE, "Osc 2 tune"), (spec::OSC2_FINE, "Osc 2 fine"), (spec::OSC2_MIX, "Osc 2 mix"), (spec::OSC2_SUB, "Osc 2 sub"), (spec::OSC2_ON, "Osc 2 on"), (spec::OSC3_RANGE, "Osc 3 range"), (spec::OSC3_WAVE, "Osc 3 wave"), (spec::OSC3_SHAPE, "Osc 3 shape"), (spec::OSC3_TUNE, "Osc 3 tune"), (spec::OSC3_FINE, "Osc 3 fine"), (spec::OSC3_MIX, "Osc 3 mix"), (spec::OSC3_SUB, "Osc 3 sub"), (spec::OSC3_ON, "Osc 3 on"), (spec::NOISE_LEVEL, "Noise"), (file_format::Modulation::RING, "Ring"), (spec::TUNE_SNAP, "Snap"), (spec::DRIFT, "Drift"), (spec::FEEDBACK_ON, "Feedback"), (spec::FEEDBACK, "Feedback amount"), (words::CIRCUIT, "Circuit"), (words::SLIDE_TIME, "Slide time"), (spec::FILTER_FM, "Filter FM"), (file_format::PartSetting::WAVE, "Wave"), (file_format::PartSetting::PULSE_WIDTH, "Pulse width"), (spec::RING_ON, "Ring"), (spec::SYNC_ON, "Sync"), (file_format::MatrixDestination::DETUNE, "Detune"), (spec::FINE, "Fine"), (file_format::PartSetting::INTERVAL, "Interval"), (file_format::PartSetting::ARPEGGIO, "Arpeggio"), (file_format::PartSetting::CHIP_VOICE, "Voice"), (file_format::PartSetting::DUTY, "Duty"), (file_format::PartSetting::WAVE_SHAPE, "Wave shape"), (file_format::PartSetting::NOISE, "Noise"), (file_format::PartSetting::SWEEP_PACE, "Sweep pace"), (file_format::PartSetting::SWEEP_DIRECTION, "Sweep goes"), (file_format::PartSetting::SWEEP_STEP, "Sweep step"), (file_format::PartSetting::ACID_WAVE, "Wave"), (file_format::PartSetting::TUNING, "Tuning"), (file_format::PartSetting::MACHINE, "Machine"), (file_format::PartSetting::CHOKE, "Choke"), (file_format::PartSetting::OVERLAP, "Overlap"), (file_format::PartSetting::ATTACK, "Attack"), (file_format::PartSetting::ATTACK_CURVE, "Curve"), (file_format::PartSetting::HOLD, "Hold"), (file_format::PartSetting::DECAY, "Decay"), (file_format::PartSetting::SNAP, "Snap"), (file_format::PartSetting::SUSTAIN, "Sustain"), (file_format::PartSetting::RELEASE, "Release"), (file_format::PartSetting::TRIGGER, "Trigger"), (file_format::PartSetting::TRIGGER_TIME, "Trigger time"), (file_format::PartSetting::MEMORY, "Memory"), (file_format::PartSetting::AGE, "Age"), (file_format::PartSetting::STABILITY, "Stability"), (file_format::TrackSetting::ACCENT, "Accent level"), (file_format::PartSetting::ACCENT_THRESHOLD, "Accent at"), (file_format::PartSetting::ACCENT_SWEEP, "Accent sweep"), (file_format::PartSetting::ACCENT_DECAY, "Accent decay"), (file_format::PartSetting::AMP_DECAY, "Amp decay"), (file_format::PartSetting::SOFT_ATTACK, "Soft attack"), (file_format::PartSetting::START_LEVEL, "Start level"), (file_format::PartSetting::LEVEL_PACE, "Level pace"), (file_format::PartSetting::LEVEL_DIRECTION, "Level goes"), (file_format::PartSetting::CUTOFF, "Cutoff"), (file_format::PartSetting::RESONANCE, "Resonance"), (file_format::PartSetting::SLOPE, "Slope"), (file_format::PartSetting::MODE, "Mode"), (file_format::PartSetting::ENV_AMOUNT, "Env amount"), (file_format::PartSetting::KEY_TRACK, "Key track"), (file_format::PartSetting::DRIVE, "Drive"), (spec::BASS_COMPENSATION, "Bass comp"), (file_format::PartSetting::GATE_MODE, "Mode"), (file_format::PartSetting::OPEN, "Open"), (file_format::PartSetting::SIGNAL, "Signal"), (file_format::PartSetting::PING_TIME, "Ping time")];
pub static MSG_OSCILLATOR_TYPE_NAMES: &[(&str, &str)] = &[(file_format::OscillatorType::BASIC, "Basic"), (file_format::OscillatorType::ASHEVILLE, "Asheville"), (file_format::OscillatorType::SID, "SID"), (file_format::OscillatorType::POCKET, "Pocket"), (file_format::OscillatorType::ACID, "Oh3"), (file_format::TrackSetting::DRUM, "MechaDrum")];
pub static MSG_ENVELOPE_TYPE_NAMES: &[(&str, &str)] = &[(file_format::EnvelopeType::ADSR, "ADSR"), (file_format::EnvelopeType::AR, "AR"), (file_format::EnvelopeType::ASR, "ASR"), (file_format::EnvelopeType::SID_ADSR, "SID ADSR"), (file_format::EnvelopeType::VACTROL, "Vactrol"), (file_format::EnvelopeType::ACID_GATE, "Acid gate"), (file_format::EnvelopeType::CHIP_STEPS, "Chip steps")];
pub static MSG_VACTROL_CELL_NAMES: &[(&str, &str)] = &[(file_format::VactrolCell::FAST, "Fast"), (file_format::VactrolCell::CLASSIC, "Classic"), (file_format::VactrolCell::SLOW, "Slow"), (file_format::VactrolCell::LAZY, "Lazy")];
pub static MSG_VACTROL_LIGHT_NAMES: &[(&str, &str)] = &[(file_format::VactrolLight::STRIKE, "Strike"), (file_format::Row::GATE, "Gate")];
pub static MSG_SLOPE_NAMES: &[(i64, &str)] = &[(6, "6 dB"), (12, "12 dB"), (18, "18 dB"), (24, "24 dB")];
pub static MSG_GATE_MODE_NAMES: &[(&str, &str)] = &[(file_format::GateMode::VCA, "VCA"), (file_format::GateMode::LOWPASS, "Lowpass"), (file_format::GateMode::BOTH, "Both")];
pub static MSG_GATE_INPUT_NAMES: &[(&str, &str)] = &[(file_format::GateInput::OSCILLATOR, "Oscillator"), (file_format::GateInput::PING, "Ping"), (file_format::GateMode::BOTH, "Both")];
pub static MSG_MATRIX_SOURCE_NAMES: &[(&str, &str)] = &[(file_format::MatrixSource::NONE, "(none)"), (file_format::SoundPart::ENV1, "Env 1"), (file_format::SoundPart::ENV2, "Env 2"), (file_format::SoundPart::ENV3, "Env 3"), (file_format::MatrixSource::LFO1, "Mod 1"), (file_format::MatrixSource::LFO2, "Mod 2"), (file_format::MatrixSource::LFO3, "Mod 3"), (file_format::MatrixSource::LFO4, "Mod 4"), (spec::LFO1_SLOW_X, "Mod 1 / Slow X"), (spec::LFO1_SLOW_Y, "Mod 1 / Slow Y"), (spec::LFO1_SLOW_Z, "Mod 1 / Slow Z"), (spec::LFO1_SLOWER_X, "Mod 1 / Slower X"), (spec::LFO1_SLOWER_Y, "Mod 1 / Slower Y"), (spec::LFO1_SLOWER_Z, "Mod 1 / Slower Z"), (spec::LFO1_SLOWEST_X, "Mod 1 / Slowest X"), (spec::LFO1_SLOWEST_Y, "Mod 1 / Slowest Y"), (spec::LFO1_SLOWEST_Z, "Mod 1 / Slowest Z"), (spec::LFO2_SLOW_X, "Mod 2 / Slow X"), (spec::LFO2_SLOW_Y, "Mod 2 / Slow Y"), (spec::LFO2_SLOW_Z, "Mod 2 / Slow Z"), (spec::LFO2_SLOWER_X, "Mod 2 / Slower X"), (spec::LFO2_SLOWER_Y, "Mod 2 / Slower Y"), (spec::LFO2_SLOWER_Z, "Mod 2 / Slower Z"), (spec::LFO2_SLOWEST_X, "Mod 2 / Slowest X"), (spec::LFO2_SLOWEST_Y, "Mod 2 / Slowest Y"), (spec::LFO2_SLOWEST_Z, "Mod 2 / Slowest Z"), (spec::LFO3_SLOW_X, "Mod 3 / Slow X"), (spec::LFO3_SLOW_Y, "Mod 3 / Slow Y"), (spec::LFO3_SLOW_Z, "Mod 3 / Slow Z"), (spec::LFO3_SLOWER_X, "Mod 3 / Slower X"), (spec::LFO3_SLOWER_Y, "Mod 3 / Slower Y"), (spec::LFO3_SLOWER_Z, "Mod 3 / Slower Z"), (spec::LFO3_SLOWEST_X, "Mod 3 / Slowest X"), (spec::LFO3_SLOWEST_Y, "Mod 3 / Slowest Y"), (spec::LFO3_SLOWEST_Z, "Mod 3 / Slowest Z"), (spec::LFO4_SLOW_X, "Mod 4 / Slow X"), (spec::LFO4_SLOW_Y, "Mod 4 / Slow Y"), (spec::LFO4_SLOW_Z, "Mod 4 / Slow Z"), (spec::LFO4_SLOWER_X, "Mod 4 / Slower X"), (spec::LFO4_SLOWER_Y, "Mod 4 / Slower Y"), (spec::LFO4_SLOWER_Z, "Mod 4 / Slower Z"), (spec::LFO4_SLOWEST_X, "Mod 4 / Slowest X"), (spec::LFO4_SLOWEST_Y, "Mod 4 / Slowest Y"), (spec::LFO4_SLOWEST_Z, "Mod 4 / Slowest Z"), (file_format::TrackSetting::VELOCITY, "Velocity"), (file_format::Direction::RANDOM, "Per Note S&H"), (spec::OSC, "Osc 1"), (spec::OSC1, "Osc 1"), (spec::OSC2, "Osc 2"), (spec::OSC3, "Osc 3")];
pub static MSG_MATRIX_DESTINATION_NAMES: &[(&str, &str)] = &[(file_format::MatrixSource::NONE, "(none)"), (file_format::MatrixDestination::PITCH, "Osc / Pitch"), (file_format::PartSetting::PULSE_WIDTH, "Osc / Pulse Width"), (file_format::MatrixDestination::DETUNE, "Osc / Detune"), (spec::FINE, "Osc / Fine"), (file_format::PartSetting::INTERVAL, "Osc / Interval"), (spec::OSC1_PITCH, "Osc 1 / Pitch"), (spec::OSC1_PULSE_WIDTH, "Osc 1 / Pulse Width"), (spec::OSC1_DETUNE, "Osc 1 / Detune"), (spec::OSC1_FINE, "Osc 1 / Fine"), (spec::OSC2_PITCH, "Osc 2 / Pitch"), (spec::OSC2_PULSE_WIDTH, "Osc 2 / Pulse Width"), (spec::OSC2_DETUNE, "Osc 2 / Detune"), (spec::OSC2_FINE, "Osc 2 / Fine"), (spec::OSC3_PITCH, "Osc 3 / Pitch"), (spec::OSC3_PULSE_WIDTH, "Osc 3 / Pulse Width"), (spec::OSC3_DETUNE, "Osc 3 / Detune"), (spec::OSC3_FINE, "Osc 3 / Fine"), (file_format::PartSetting::CUTOFF, "Filter / Cutoff"), (file_format::PartSetting::RESONANCE, "Filter / Resonance"), (file_format::MatrixDestination::AMP, "Amp / Level"), (spec::LFO1_RATE, "Mod 1 / Rate"), (spec::LFO2_RATE, "Mod 2 / Rate"), (spec::LFO3_RATE, "Mod 3 / Rate"), (spec::LFO4_RATE, "Mod 4 / Rate"), (spec::LFO1_SLOW, "Mod 1 / A"), (spec::LFO1_SLOWER, "Mod 1 / B"), (spec::LFO2_SLOW, "Mod 2 / A"), (spec::LFO2_SLOWER, "Mod 2 / B"), (spec::LFO3_SLOW, "Mod 3 / A"), (spec::LFO3_SLOWER, "Mod 3 / B"), (spec::LFO4_SLOW, "Mod 4 / A"), (spec::LFO4_SLOWER, "Mod 4 / B")];
pub static MSG_POLARITY_NAMES: &[(&str, &str)] = &[(spec::BIPOLAR, "Bipolar"), (spec::UNIPOLAR, "Unipolar")];
pub static MSG_SLOT_SHOWN_LABELS: &[(&str, &str)] = &[("Slot {number} polarity", "Polarity"), ("Slot {number} source", "Source"), ("Slot {number} via", "Via"), ("Slot {number} moves", "Moves"), ("Slot {number} amount", "Amount")];
pub static MSG_KNOB_LABELS: &[&str] = &["Pitch", "Decay", "Color", "Shape", "Sweep"];
pub static MSG_DELAY_MODE_NAMES: &[(&str, &str)] = &[(spec::DIGITAL, "Digital"), (spec::ANALOG, "Analog")];
pub static MSG_FEEDBACK_FROM_NAMES: &[(&str, &str)] = &[("1", "Tap 1"), ("2", "Tap 2"), ("3", "Tap 3"), ("4", "Tap 4")];
pub static MSG_TIME_CHANGE_NAMES: &[(&str, &str)] = &[(file_format::GuitarifySetting::FADE, "Fade"), (file_format::Row::GLIDE, "Glide")];
/// The divisions of the beat a synced MultiTap tap may take, as written and as shown.
pub static MSG_DELAY_DIVISION_NAMES: &[(&str, &str)] = &[("1/32", "1/32"), ("1/16t", "1/16t"), ("1/16", "1/16"), ("1/16d", "1/16d"), ("1/8t", "1/8t"), ("1/8", "1/8"), ("1/8d", "1/8d"), ("1/4t", "1/4t"), ("1/4", "1/4"), ("1/4d", "1/4d"), ("1/2", "1/2"), ("1/2d", "1/2d"), ("1/1", "1/1")];
pub const MSG_BITS_LABEL: &str = "Bits";
pub const MSG_RATE_LABEL: &str = "Rate";
pub const MSG_CURVE_LABEL: &str = "Curve";
pub const MSG_AMOUNT_LABEL: &str = "Amount";
/// The labels of Asheville's oscillator columns, beneath each column's heading.
use llamatron_names::spec;
use llamatron_names::words;
use llamatron_names::file_format;
pub static MSG_ASHEVILLE_COLUMN_LABELS: &[(&str, &str)] = &[(spec::SPEED, "Speed"), (file_format::EffectSetting::RATE, "Rate"), (spec::RANGE, "Range"), (file_format::PartSetting::WAVE, "Wave"), (file_format::LfoSetting::SHAPE, "Shape"), (spec::TUNE, "Tune"), (spec::FINE, "Fine"), (file_format::EffectSetting::MIX, "Mix"), (spec::SUB, "Sub"), (file_format::LfoSetting::ON, "On")];
pub static MSG_LFO_DIVISION_NAMES: &[(&str, &str)] = &[
    ("16/1", "16 bars"),
    ("8/1", "8 bars"),
    ("4/1", "4 bars"),
    ("2/1", "2 bars"),
    ("1/1", "1 bar"),
    ("1/2", "1/2"),
    ("1/2d", "1/2 dotted"),
    ("1/2t", "1/2 triplet"),
    ("1/4", "1/4"),
    ("1/4d", "1/4 dotted"),
    ("1/4t", "1/4 triplet"),
    ("1/8", "1/8"),
    ("1/8d", "1/8 dotted"),
    ("1/8t", "1/8 triplet"),
    ("1/16", "1/16"),
    ("1/16d", "1/16 dotted"),
    ("1/16t", "1/16 triplet"),
    ("1/32", "1/32"),
    ("1/32d", "1/32 dotted"),
    ("1/32t", "1/32 triplet"),
    ("1/64", "1/64"),
    ("1/64d", "1/64 dotted"),
    ("1/64t", "1/64 triplet"),
];
pub static MSG_LFO_SPEED_NAMES: &[(&str, &str)] = &[(file_format::FilterMode::LOW, "Low"), (spec::MEDIUM, "Medium"), (file_format::FilterMode::HIGH, "High"), (spec::VERY_HIGH, "Very High")];
pub static MSG_LFO_RESTART_NAMES: &[(&str, &str)] = &[(spec::EACH_NOTE, "Each note"), (spec::EACH_SCENE, "Each scene"), (spec::ON_PLAY, "On play"), (spec::NEVER, "Never")];
pub static MSG_LFO_SHOWN_LABELS: &[(&str, &str)] = &[("LFO {number} on", "On"), ("LFO {number} type", "Type"), ("LFO {number} slow", "A"), ("LFO {number} slower", "B"), ("LFO {number} slow speed", "Slow speed"), ("LFO {number} slower speed", "Slower speed"), ("LFO {number} slowest speed", "Slowest speed"), ("LFO {number} sync", "Sync"), ("LFO {number} fade in", "Fade in"), ("LFO {number} division", "Rate"), ("LFO {number} shape", "Shape"), ("LFO {number} speed", "Speed"), ("LFO {number} rate", "Rate"), ("LFO {number} ratio", "Rate"), ("LFO {number} key", "Key"), ("LFO {number} restart", "Restart")];
pub static MSG_EFFECT_SHOWN_LABELS: &[(&str, &str)] = &[("FX {number} bits", "Bits"), ("FX {number} dither", "Dither"), ("FX {number} rate", "Rate"), ("FX {number} curve", "Curve"), ("FX {number} amount", "Amount"), ("FX {number} bass", "Bass"), ("FX {number} treble", "Treble"), ("FX {number} sync", "Sync"), ("FX {number} feedback", "Feedback"), ("FX {number} feedback from", "Feedback from"), ("FX {number} tone", "Tone"), ("FX {number} low cut", "Low cut"), ("FX {number} time change", "Time change"), ("FX {number} mode", "Mode"), ("FX {number} darkness", "Darkness"), ("FX {number} noise", "Noise"), ("FX {number} drive", "Drive"), ("FX {number} wow", "Wow"), ("FX {number} flutter", "Flutter"), ("FX {number} mix", "Mix")];
pub static MSG_ENGINE_NAMES: &[(&str, &str)] = &[(file_format::OscillatorType::BASIC, "Basic"), (file_format::OscillatorType::ASHEVILLE, "Asheville"), (file_format::TrackSetting::DRUM, "MechaDrum"), (file_format::OscillatorType::SID, "SID"), (file_format::OscillatorType::POCKET, "Pocket"), (file_format::SoundEngine::OH3, "Oh3")];
pub static MSG_WAVEFORM_NAMES: &[(&str, &str)] = &[(file_format::InstrumentKind::OFF, "Off"), (file_format::AcidWave::SQUARE, "Square"), (file_format::AcidWave::SAW, "Saw"), (file_format::Waveform::SINE, "Sine"), (file_format::Waveform::TRIANGLE, "Triangle"), (file_format::Waveform::PULSE, "Pulse")];
pub static MSG_DRUM_MACHINE_NAMES: &[(&str, &str)] = &[(file_format::DrumMachine::KICK, "Kick"), (file_format::DrumMachine::HARD_KICK, "Hard Kick"), (file_format::DrumMachine::SYNTH_KICK, "Synth Kick"), (file_format::DrumMachine::SNARE, "Snare"), (file_format::DrumMachine::CLAP, "Clap"), (file_format::DrumMachine::RIM, "Rim"), (file_format::DrumMachine::HATS, "Hats"), (file_format::DrumMachine::COWBELL, "Cowbell"), (file_format::DrumMachine::ACOUSTIC_TOM, "Acoustic Tom"), (file_format::DrumMachine::KARPLUS_DRUM, "Karplus Drum")];
pub static MSG_SID_WAVE_NAMES: &[(&str, &str)] = &[(file_format::Waveform::TRIANGLE, "Triangle"), (file_format::AcidWave::SAW, "Saw"), (file_format::Waveform::PULSE, "Pulse"), (file_format::PartSetting::NOISE, "Noise")];
pub static MSG_MODULATION_NAMES: &[(&str, &str)] = &[(file_format::InstrumentKind::OFF, "Off"), (file_format::Modulation::RING, "Ring"), (file_format::Modulation::SYNC, "Sync")];
pub static MSG_CHIP_VOICE_NAMES: &[(&str, &str)] = &[(file_format::Waveform::PULSE, "Pulse"), (file_format::PartSetting::WAVE, "Wave"), (file_format::PartSetting::NOISE, "Noise")];
pub static MSG_DUTY_NAMES: &[(&str, &str)] = &[(file_format::Duty::EIGHTH, "12.5%"), (file_format::Duty::QUARTER, "25%"), (file_format::Duty::HALF, "50%"), (file_format::Duty::THREE_QUARTERS, "75%")];
pub static MSG_CHIP_DIRECTION_NAMES: &[(&str, &str)] = &[(file_format::ChipDirection::DOWN, "Down"), (file_format::ChipDirection::UP, "Up")];
pub static MSG_WAVE_SHAPE_NAMES: &[(&str, &str)] = &[(file_format::Waveform::TRIANGLE, "Triangle"), (file_format::AcidWave::SAW, "Saw"), (file_format::AcidWave::SQUARE, "Square"), (file_format::Waveform::SINE, "Sine"), (file_format::WaveShape::ORGAN, "Organ")];
pub static MSG_NOISE_NAMES: &[(&str, &str)] = &[(file_format::Noise::LONG, "Long"), (file_format::Noise::SHORT, "Short")];
pub static MSG_EFFECT_NAMES: &[(&str, &str)] = &[(file_format::MatrixSource::NONE, "(empty)"), (file_format::Effect::BAX, "Bax"), (file_format::Effect::BITCRUSH, "Bitcrush"), (file_format::PartSetting::DRIVE, "Drive"), (file_format::Effect::MULTITAP, "MultiTap")];
pub static MSG_FILTER_TYPE_NAMES: &[(&str, &str)] = &[(file_format::MatrixSource::NONE, "(none)"), (file_format::FilterType::LADDER, "Ladder"), (file_format::FilterType::MULTIMODE, "Multimode"), (file_format::FilterType::SALLEN_KEY, "Sallen-Key"), (file_format::FilterType::DIODE, "Diode"), (file_format::FilterType::OTA, "OTA"), (file_format::FilterType::LOW_PASS_GATE, "Low-pass gate")];
pub static MSG_LFO_TYPE_NAMES: &[(&str, &str)] = &[(spec::LFO, "LFO"), (spec::SNAIL, "Snail")];
pub static MSG_LFO_SHAPE_NAMES: &[(&str, &str)] = &[(file_format::Waveform::SINE, "Sine"), (file_format::Waveform::TRIANGLE, "Triangle"), (file_format::LfoShape::SAW_UP, "Saw up"), (file_format::LfoShape::SAW_DOWN, "Saw down"), (file_format::AcidWave::SQUARE, "Square"), (file_format::LfoShape::SAMPLE_AND_HOLD, "Sample & Hold"), (spec::SMOOTH_RANDOM, "Smooth random")];
pub static MSG_ACID_WAVE_NAMES: &[(&str, &str)] = &[(file_format::AcidWave::SAW, "Saw"), (file_format::AcidWave::SQUARE, "Square")];
pub static MSG_FILTER_MODE_NAMES: &[(&str, &str)] = &[(file_format::FilterMode::LOW, "Low-pass"), (file_format::FilterMode::BAND, "Band-pass"), (file_format::FilterMode::HIGH, "High-pass"), (file_format::FilterMode::NOTCH, "Notch")];
pub static MSG_CURVE_NAMES: &[(&str, &str)] = &[(file_format::Curve::SOFT, "Soft"), (file_format::Curve::WARM, "Warm"), (file_format::Curve::HARD, "Hard"), (file_format::Curve::FOLD, "Fold"), (file_format::Curve::WRAP, "Wrap")];
pub const MSG_DEFAULT_VELOCITY_LABEL: &str = "Default velocity";
pub static MSG_WIZARD_START_NAMES: &[(&str, &str)] = &[("new from last", "New song, from last settings"), ("new from scratch", "New song, from scratch"), ("replace from last", "Replace song, from last settings"), ("replace from scratch", "Replace song, from scratch")];
pub static MSG_WIZARD_FILLS_COME: &[&str] = &[spec::NEVER, "each section", "every 4 bars", "every 2 bars"];
pub static MSG_WIZARD_MELODY_WAY_LABELS: &[(&str, &str)] = &[(words::BUSY, "Busy"), (spec::RANGE, "Range"), (words::REPEATS, "Repeats")];
pub const MSG_NEW_RIFF_TITLE: &str = "New Riff for {player}";
pub static MSG_NEW_RIFF_LABELS: &[(&str, &str)] = &[(words::BARS, "Bars"), (file_format::SetlistSetting::NOTES, "Made of"), ("with chords", "Follows chords"), (words::BETWEEN, "Gaps")];
pub static MSG_NEW_RIFF_VALUES: &[(&str, &str)] = &[("1", "1"), ("2", "2"), ("single notes", file_format::SetlistSetting::NOTES), ("chords on the accents", "notes and chords"), ("muted roots", "muted roots"), (words::RESTS, words::SILENCE)];
pub static MSG_NEW_RIFF_BUTTONS: &[&str] = &["Write Riff", "CANCEL"];
pub static MSG_WIZARD_BODY_GAUGE_LABELS: &[(&str, &str)] = &[(words::SAMENESS, "Sameness"), (words::SPACE, "Space"), (words::LIFT, "Lift"), (words::RESOLVE, "Resolve"), (words::CALL_AND_ANSWER, "Call and answer")];
pub static MSG_WIZARD_HOOK_GAUGE_LABELS: &[(&str, &str)] = &[(words::CATCHINESS, "Catchiness"), (words::SIMPLICITY, "Simplicity"), (words::LEAP, "Leap"), (words::HEIGHT, "Height"), (file_format::PartSetting::HOLD, "Hold"), (file_format::ShapeThen::BOUNCE, "Bounce")];
pub static MSG_WIZARD_DYNAMICS_SAID: &[(i64, &str)] = &[(0, words::FLAT), (1, spec::NARROW), (2, spec::NARROW), (3, words::GENTLE), (4, words::GENTLE), (5, "as written"), (6, words::LIVELY), (7, words::LIVELY), (8, spec::WIDE), (9, spec::WIDE), (10, words::WIDEST)];
pub static MSG_WIZARD_LEVEL_LABELS: &[(&str, &str)] = &[(words::GHOST, "Ghost note"), (file_format::Curve::SOFT, "Soft"), (file_format::InstrumentRole::NORMAL, "Normal"), (file_format::TrackSetting::ACCENT, "Accent")];
pub static MSG_WIZARD_REACTS_SAID: &[(i64, &str)] = &[(1, file_format::Operator::EVEN), (2, file_format::Operator::EVEN), (3, words::STEADY), (4, words::STEADY), (5, "as the band"), (6, words::LIVELY), (7, words::LIVELY), (8, words::DRAMATIC), (9, words::DRAMATIC), (10, words::DRAMATIC)];
pub static MSG_WIZARD_SECTION_OWN_LABELS: &[(&str, &str)] = &[(file_format::LfoSetting::SHAPE, "Shape"), (words::RISES, "Rises"), (words::ENERGY, "Energy"), (words::LEAVES, "Leaves with"), (words::SETUP, "Setup"), (words::CHORDS, "Chords"), (file_format::SongSetting::TEMPO, "Tempo"), (words::TEMPO_END, "Tempo at end"), (file_format::ScaleSetting::ROOT, "Key"), (file_format::ScaleSetting::TYPE, "Scale"), (words::FADES, "Fades")];
pub static MSG_WIZARD_SECTION_ORIGINS: &[(&str, &str)] = &[(file_format::LfoSetting::SHAPE, "from genre"), (words::RISES, "from plan"), (words::ENERGY, "from plan"), (words::LEAVES, "from plan"), (words::SETUP, "from plan"), (words::CHORDS, "from progression"), (file_format::SongSetting::TEMPO, "from song"), (words::TEMPO_END, "from song"), (file_format::ScaleSetting::ROOT, "from song"), (file_format::ScaleSetting::TYPE, "from song"), (words::FADES, "from genre")];
pub static MSG_WIZARD_FADE_LABELS: &[(&str, &[(&str, &str)])] = &[(file_format::RampWay::IN, &[(words::FADES, "Fade in"), (words::FADE_LEVEL, "Fade from"), (words::FADE_OVER, "Fade over")]), (file_format::RampWay::OUT, &[(words::FADES, "Fade out"), (words::FADE_LEVEL, "Fade to"), (words::FADE_OVER, "Fade over")])];
pub static MSG_WIZARD_FORM_QUESTION_TITLES: &[(&str, &str)] = &[("verses first", "Verses before the first chorus"), ("pre-choruses", "Pre-chorus"), (file_format::SectionKind::BRIDGE, "Bridge"), (words::SOLOS, "Solos"), ("drum solo", "Drum solo"), ("last choruses", "Choruses at the end")];
pub static MSG_WIZARD_ROW_LABELS: &[(&str, &str)] = &[(words::LENGTHS, "Lengths"), (words::LOUDNESS, "Loudness"), (words::ARTICULATION, "Articulation")];
pub static MSG_WIZARD_PLAYER_GAUGE_LABELS: &[(&str, &str)] = &[(file_format::SetlistSetting::NOTES, "Notes"), (words::VARIETY, "Variety"), (words::TOUCH, "Touch"), (words::TIMING, "Loose timing"), (words::FILLS, "Fill size"), (words::STRUMMING, "Strumming"), (spec::RANGE, "Range")];
pub static MSG_WIZARD_TAB_OWN_ROWS: &[(&str, &str)] = &[("Band", "Members"), ("Composition", "Summary"), ("Form", "Shape")];
pub static MSG_WIZARD_SCALE_TYPE_NAMES: &[(&str, &str)] = &[(file_format::Quality::MAJOR, "Major"), (file_format::NamedProgression::MINOR, "Minor")];
pub const MSG_LISTED_GENERATOR: &str = "{kind} ({name})";
pub const MSG_GENERATORS_FIELD_LABEL: &str = "Generators";
