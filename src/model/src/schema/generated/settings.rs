// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.



/// A choice's value, or a setting's captured argument: text, a whole number, or a list of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Plain {
    Text(&'static str),
    Whole(i64),
    Float(f64),
    Flag(bool),
    Null,
    List(&'static [Plain]),
}

/// One setting's description.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Described {
    Flag { error: &'static str },
    Text { error: &'static str },
    WholeNumber { lowest: Option<i64>, highest: Option<i64>, error: &'static str },
    /// default None means LEFT_OUT, the setting left out of the file.
    Choice { choices: &'static [Plain], default: Option<Plain>, error: &'static str },
    TimeLength { most: (i64, i64), blank_allowed: bool },
    Checked { check: Check, arguments: &'static [Plain], needs_song: bool, nearest: Option<Nearest> },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Setting {
    pub name: &'static str,
    pub described: Described,
}

/// Every check function a setting names; the Rust port matches each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    ArpModelCheckArpOffsets,
    BuiltInSoundCheckSound,
    BuiltInsCheckBuiltIns,
    ChainCheckChainNames,
    ChecksCheckName,
    ChecksNumber,
    ChecksTimeLength,
    ChecksTimeSignature,
    ChordsModelCheckProgressionChords,
    ChordsModelRowOfCheck,
    ChordsModelTensionsRow,
    ClipSlotCheckGrabTrackName,
    ClipSlotCheckPatternName,
    ClipSlotCheckPatternNames,
    ClipSlotCheckScaleName,
    ConditionsStatementsSettingCheck,
    DrawCheckSlots,
    DriftModelCheckRoot,
    DriftModelCheckScaleName,
    GrooveCheckCells,
    GrooveCheckGrooveChoice,
    GuitarifyModelCheckGuitarAccents,
    GuitarifyModelCheckGuitarBar,
    InstrumentCheckKeyswitches,
    InstrumentCheckPreview,
    MusicianModelCheckMusicianBySection,
    NamedScaleCheckKind,
    NamedScaleCheckRoot,
    SceneCheckScaleName,
    SceneCheckSceneName,
    SceneCheckTempoPercent,
    SetlistCheckVersion,
    SetlistNeverRefused,
    SongCheckGrooveName,
    SongCheckPreviewInstrument,
    SongCheckScaleName,
    SongCheckWizardChoices,
    SongNeverRefused,
    TimingModelCheckGlide,
    TimingStepRowCheckStepRow,
    TrackCheckCcNumbers,
    TrackCheckInstrumentName,
    TraitsCheckResetDraws,
}

/// Every function that finds a wrong value's nearest allowed one.
use llamatron_names::spec;
use llamatron_names::words;
use llamatron_names::file_format;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nearest {
    ArpModelNearestOffsets,
    GrooveNearestCells,
    SceneNearestTempoPercent,
}

pub static CHAIN: &[Setting] = &[
];

pub static CLIP_SLOT: &[Setting] = &[
    Setting { name: file_format::FileLayout::NAME, described: Described::Checked { check: Check::ChecksCheckName, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::Section::PATTERNS, described: Described::Checked { check: Check::ClipSlotCheckPatternNames, arguments: &[], needs_song: true, nearest: None } },
    Setting { name: file_format::Section::CHAINS, described: Described::Checked { check: Check::ChainCheckChainNames, arguments: &[], needs_song: true, nearest: None } },
    Setting { name: file_format::ClipSlotSetting::LOOP, described: Described::Flag { error: "loop must be true or false, got {value!r}" } },
    Setting { name: file_format::ClipSlotSetting::PATTERN_ORDER, described: Described::Choice { choices: &[Plain::Text(file_format::Direction::FORWARD), Plain::Text(file_format::Direction::REVERSE_A), Plain::Text(file_format::Direction::REVERSE_B), Plain::Text(file_format::Direction::ALTERNATE), Plain::Text(file_format::Direction::PENDULUM), Plain::Text(file_format::Direction::RANDOM), Plain::Text(file_format::PatternOrder::FIRST_THEN_RANDOM)], default: Some(Plain::Text(file_format::Direction::FORWARD)), error: "pattern order must be one of: {choices}, got {value!r}" } },
    Setting { name: file_format::SceneSetting::REPEAT, described: Described::WholeNumber { lowest: Some(1), highest: Some(9999), error: "repeat must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::ClipSlotSetting::DIRECTION, described: Described::Choice { choices: &[Plain::Text(file_format::Direction::FORWARD), Plain::Text(file_format::Direction::REVERSE_A), Plain::Text(file_format::Direction::REVERSE_B), Plain::Text(file_format::Direction::ALTERNATE), Plain::Text(file_format::Direction::PENDULUM), Plain::Text(file_format::Direction::RANDOM), Plain::Text(file_format::Direction::BROWNIAN), Plain::Text(file_format::Direction::EITHERWAY)], default: None, error: "direction must be one of: {choices}, got {value!r}" } },
    Setting { name: file_format::ClipSlotSetting::MORPH_TO, described: Described::Checked { check: Check::ClipSlotCheckPatternName, arguments: &[], needs_song: true, nearest: None } },
    Setting { name: file_format::ClipSlotSetting::MORPH_STYLE, described: Described::Choice { choices: &[Plain::Text(words::LEFT), Plain::Text(words::MIDDLE), Plain::Text(words::RIGHT)], default: Some(Plain::Text(words::LEFT)), error: "morph_style must be one of: {choices}, got {value!r}" } },
    Setting { name: file_format::ClipSlotSetting::GRAB_TRACK, described: Described::Checked { check: Check::ClipSlotCheckGrabTrackName, arguments: &[], needs_song: true, nearest: None } },
    Setting { name: file_format::ClipSlotSetting::FOLLOW_ACTION, described: Described::Choice { choices: &[Plain::Text(file_format::FollowAction::WITH_SCENE), Plain::Text(file_format::FollowAction::NEXT), Plain::Text(file_format::InstrumentKind::OFF)], default: None, error: "follow_action must be one of: {choices}, got {value!r}" } },
    Setting { name: file_format::SongSetting::SCALE, described: Described::Checked { check: Check::ClipSlotCheckScaleName, arguments: &[], needs_song: true, nearest: None } },
    Setting { name: file_format::TrackSetting::VELOCITY, described: Described::WholeNumber { lowest: Some(0), highest: Some(200), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::VelocitySetting::IN_START, described: Described::WholeNumber { lowest: Some(0), highest: Some(200), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::VelocitySetting::IN_END, described: Described::WholeNumber { lowest: Some(0), highest: Some(200), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::VelocitySetting::IN_OVER, described: Described::WholeNumber { lowest: Some(1), highest: Some(9999), error: "a ramp's bars must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::VelocitySetting::OUT_START, described: Described::WholeNumber { lowest: Some(0), highest: Some(200), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::VelocitySetting::OUT_END, described: Described::WholeNumber { lowest: Some(0), highest: Some(200), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::VelocitySetting::OUT_OVER, described: Described::WholeNumber { lowest: Some(1), highest: Some(9999), error: "a ramp's bars must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::SceneSetting::DENSITY_START, described: Described::WholeNumber { lowest: Some(0), highest: Some(100), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::SceneSetting::DENSITY_END, described: Described::WholeNumber { lowest: Some(0), highest: Some(100), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::SceneSetting::DENSITY_OVER, described: Described::Checked { check: Check::ChecksTimeLength, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::SceneSetting::DENSITY_THEN, described: Described::Choice { choices: &[Plain::Text(file_format::PartSetting::HOLD), Plain::Text(file_format::SceneSetting::REPEAT), Plain::Text(file_format::ShapeThen::BOUNCE)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
    Setting { name: file_format::SceneSetting::ARTICULATE_START, described: Described::WholeNumber { lowest: Some(10), highest: Some(200), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::SceneSetting::ARTICULATE_END, described: Described::WholeNumber { lowest: Some(10), highest: Some(200), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::SceneSetting::ARTICULATE_OVER, described: Described::Checked { check: Check::ChecksTimeLength, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::SceneSetting::ARTICULATE_THEN, described: Described::Choice { choices: &[Plain::Text(file_format::PartSetting::HOLD), Plain::Text(file_format::SceneSetting::REPEAT), Plain::Text(file_format::ShapeThen::BOUNCE)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
    Setting { name: file_format::TrackSetting::BUILT_IN, described: Described::Checked { check: Check::BuiltInsCheckBuiltIns, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::SceneSetting::RESET_DRAWS, described: Described::Checked { check: Check::TraitsCheckResetDraws, arguments: &[], needs_song: false, nearest: None } },
];

pub static DRAW: &[Setting] = &[
    Setting { name: file_format::ClipSlotSetting::DIRECTION, described: Described::Choice { choices: &[Plain::Text(file_format::Direction::FORWARD), Plain::Text(file_format::Direction::REVERSE_A), Plain::Text(file_format::Direction::REVERSE_B), Plain::Text(file_format::Direction::ALTERNATE), Plain::Text(file_format::Direction::PENDULUM), Plain::Text(file_format::Direction::RANDOM), Plain::Text(file_format::Direction::BROWNIAN), Plain::Text(file_format::Direction::EITHERWAY), Plain::Text(file_format::DrawDirection::SERIAL), Plain::Text(file_format::DrawDirection::ANY)], default: None, error: "direction must be one of: {choices}, got {value!r}" } },
    Setting { name: file_format::DrawSetting::SLOTS, described: Described::Checked { check: Check::DrawCheckSlots, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::DrawSetting::VALUE_MIN, described: Described::WholeNumber { lowest: Some(-99), highest: Some(99), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::DrawSetting::VALUE_MAX, described: Described::WholeNumber { lowest: Some(-99), highest: Some(99), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::DrawSetting::CONDITIONS_REDRAW, described: Described::Flag { error: "conditions_redraw must be true or false, got {value!r}" } },
];

pub static GROOVE: &[Setting] = &[
    Setting { name: file_format::GrooveSetting::CELLS, described: Described::Checked { check: Check::GrooveCheckCells, arguments: &[], needs_song: false, nearest: Some(Nearest::GrooveNearestCells) } },
    Setting { name: file_format::GrooveSetting::CELL_LENGTH, described: Described::TimeLength { most: (1, 1), blank_allowed: false } },
];

pub static INSTRUMENT: &[Setting] = &[
    Setting { name: file_format::InstrumentSetting::DEVICE, described: Described::Text { error: "device must be the name of a MIDI output port, got {value!r}" } },
    Setting { name: file_format::InstrumentSetting::CHANNEL, described: Described::WholeNumber { lowest: Some(1), highest: Some(16), error: "channel must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::InstrumentSetting::GM_SOUND, described: Described::WholeNumber { lowest: Some(1), highest: Some(128), error: "gm_sound must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::InstrumentSetting::PAN, described: Described::WholeNumber { lowest: Some(0), highest: Some(100), error: "pan must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::InstrumentSetting::KEYSWITCHES, described: Described::Checked { check: Check::InstrumentCheckKeyswitches, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::InstrumentSetting::KEYSWITCH_LEAD, described: Described::WholeNumber { lowest: Some(0), highest: Some(500), error: "keyswitch_lead must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::TrackSetting::DEFAULT_VELOCITY, described: Described::WholeNumber { lowest: Some(1), highest: Some(127), error: "default_velocity must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::TrackSetting::ACCENT, described: Described::WholeNumber { lowest: Some(0), highest: Some(127), error: "accent must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::TrackSetting::VELOCITY, described: Described::WholeNumber { lowest: Some(0), highest: Some(200), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::FileLayout::KIND, described: Described::Choice { choices: &[Plain::Text(file_format::InstrumentKind::OFF), Plain::Text(file_format::InstrumentKind::MIDI), Plain::Text(file_format::TrackSetting::BUILT_IN)], default: None, error: "kind must be one of: {choices}, got {value!r}" } },
    Setting { name: file_format::InstrumentSetting::LATENCY, described: Described::WholeNumber { lowest: Some(0), highest: Some(500), error: "latency must be a whole number of milliseconds from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::InstrumentSetting::SOUND, described: Described::Checked { check: Check::BuiltInSoundCheckSound, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::InstrumentSetting::PREVIEW, described: Described::Checked { check: Check::InstrumentCheckPreview, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::InstrumentSetting::ROLE, described: Described::Choice { choices: &[Plain::Text(file_format::InstrumentRole::NORMAL), Plain::Text(file_format::InstrumentRole::PERCUSSION)], default: None, error: "role must be one of: {choices}, got {value!r}" } },
];

pub static NAMED_SCALE: &[Setting] = &[
    Setting { name: file_format::ScaleSetting::ROOT, described: Described::Checked { check: Check::NamedScaleCheckRoot, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::ScaleSetting::TYPE, described: Described::Checked { check: Check::NamedScaleCheckKind, arguments: &[], needs_song: false, nearest: None } },
];

pub static PATTERN: &[Setting] = &[
    Setting { name: file_format::SetlistSetting::STEP_SIZE, described: Described::TimeLength { most: (4, 1), blank_allowed: false } },
    Setting { name: file_format::SongSetting::TIME_SIGNATURE, described: Described::Checked { check: Check::ChecksTimeSignature, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::SongSetting::ENTRY_SIZE, described: Described::TimeLength { most: (4, 1), blank_allowed: false } },
    Setting { name: file_format::TrackSetting::DRUM, described: Described::Flag { error: "drum must be true or false, got {value!r}" } },
    Setting { name: file_format::ClipSlotSetting::DIRECTION, described: Described::Choice { choices: &[Plain::Text(file_format::Direction::FORWARD), Plain::Text(file_format::Direction::REVERSE_A), Plain::Text(file_format::Direction::REVERSE_B), Plain::Text(file_format::Direction::ALTERNATE), Plain::Text(file_format::Direction::PENDULUM), Plain::Text(file_format::Direction::RANDOM), Plain::Text(file_format::Direction::BROWNIAN), Plain::Text(file_format::Direction::EITHERWAY)], default: None, error: "direction must be one of: {choices}, got {value!r}" } },
    Setting { name: file_format::PatternSetting::GROUP, described: Described::Text { error: "{name} must be text, got {value!r}" } },
    Setting { name: file_format::PatternSetting::SCALE_LENGTH, described: Described::WholeNumber { lowest: Some(5), highest: Some(12), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
];

pub static SCENE: &[Setting] = &[
    Setting { name: file_format::FileLayout::NAME, described: Described::Checked { check: Check::SceneCheckSceneName, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::SceneSetting::SECTION, described: Described::Choice { choices: &[Plain::Text(file_format::SectionKind::INTRO), Plain::Text(file_format::SectionKind::VERSE), Plain::Text("pre-chorus"), Plain::Text(file_format::SectionKind::CHORUS), Plain::Text("post-chorus"), Plain::Text(file_format::SectionKind::BRIDGE), Plain::Text(file_format::TrackSetting::SOLO), Plain::Text(file_format::SectionKind::BREAKDOWN), Plain::Text(file_format::SectionKind::BUILD), Plain::Text(file_format::SectionKind::DROP), Plain::Text(file_format::SongSetting::GROOVE), Plain::Text(file_format::SectionKind::INTERLUDE), Plain::Text(file_format::SectionKind::THEME), Plain::Text(file_format::SectionKind::VARIATION), Plain::Text(file_format::SectionKind::DEVELOPMENT), Plain::Text(file_format::SectionKind::ENDING)], default: None, error: "section must be one of: {choices}, got {value!r}" } },
    Setting { name: file_format::SceneSetting::REPEAT, described: Described::WholeNumber { lowest: Some(1), highest: Some(999), error: "repeat must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::SongSetting::SCALE, described: Described::Checked { check: Check::SceneCheckScaleName, arguments: &[], needs_song: true, nearest: None } },
    Setting { name: file_format::SongSetting::TEMPO, described: Described::Checked { check: Check::SceneCheckTempoPercent, arguments: &[], needs_song: false, nearest: Some(Nearest::SceneNearestTempoPercent) } },
    Setting { name: file_format::SceneSetting::TEMPO_IN_START, described: Described::Checked { check: Check::SceneCheckTempoPercent, arguments: &[], needs_song: false, nearest: Some(Nearest::SceneNearestTempoPercent) } },
    Setting { name: file_format::SceneSetting::TEMPO_IN_END, described: Described::Checked { check: Check::SceneCheckTempoPercent, arguments: &[], needs_song: false, nearest: Some(Nearest::SceneNearestTempoPercent) } },
    Setting { name: file_format::SceneSetting::TEMPO_IN_OVER, described: Described::WholeNumber { lowest: Some(1), highest: Some(9999), error: "a ramp's bars must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::SceneSetting::TEMPO_OUT_START, described: Described::Checked { check: Check::SceneCheckTempoPercent, arguments: &[], needs_song: false, nearest: Some(Nearest::SceneNearestTempoPercent) } },
    Setting { name: file_format::SceneSetting::TEMPO_OUT_END, described: Described::Checked { check: Check::SceneCheckTempoPercent, arguments: &[], needs_song: false, nearest: Some(Nearest::SceneNearestTempoPercent) } },
    Setting { name: file_format::SceneSetting::TEMPO_OUT_OVER, described: Described::WholeNumber { lowest: Some(1), highest: Some(9999), error: "a ramp's bars must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::SceneSetting::RESET_DRAWS, described: Described::Checked { check: Check::TraitsCheckResetDraws, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::SongSetting::GROOVE, described: Described::Checked { check: Check::GrooveCheckGrooveChoice, arguments: &[], needs_song: true, nearest: None } },
    Setting { name: file_format::SceneSetting::LAUNCH_TOGETHER, described: Described::Flag { error: "launch_together must be true or false, got {value!r}" } },
    Setting { name: file_format::Section::CHAINS, described: Described::Checked { check: Check::ChainCheckChainNames, arguments: &[], needs_song: true, nearest: None } },
    Setting { name: file_format::TrackSetting::VELOCITY, described: Described::WholeNumber { lowest: Some(0), highest: Some(200), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::VelocitySetting::IN_START, described: Described::WholeNumber { lowest: Some(0), highest: Some(200), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::VelocitySetting::IN_END, described: Described::WholeNumber { lowest: Some(0), highest: Some(200), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::VelocitySetting::IN_OVER, described: Described::WholeNumber { lowest: Some(1), highest: Some(9999), error: "a ramp's bars must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::VelocitySetting::OUT_START, described: Described::WholeNumber { lowest: Some(0), highest: Some(200), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::VelocitySetting::OUT_END, described: Described::WholeNumber { lowest: Some(0), highest: Some(200), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::VelocitySetting::OUT_OVER, described: Described::WholeNumber { lowest: Some(1), highest: Some(9999), error: "a ramp's bars must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::SceneSetting::DENSITY_START, described: Described::WholeNumber { lowest: Some(0), highest: Some(100), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::SceneSetting::DENSITY_END, described: Described::WholeNumber { lowest: Some(0), highest: Some(100), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::SceneSetting::DENSITY_OVER, described: Described::Checked { check: Check::ChecksTimeLength, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::SceneSetting::DENSITY_THEN, described: Described::Choice { choices: &[Plain::Text(file_format::PartSetting::HOLD), Plain::Text(file_format::SceneSetting::REPEAT), Plain::Text(file_format::ShapeThen::BOUNCE)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
    Setting { name: file_format::SceneSetting::ARTICULATE_START, described: Described::WholeNumber { lowest: Some(10), highest: Some(200), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::SceneSetting::ARTICULATE_END, described: Described::WholeNumber { lowest: Some(10), highest: Some(200), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::SceneSetting::ARTICULATE_OVER, described: Described::Checked { check: Check::ChecksTimeLength, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::SceneSetting::ARTICULATE_THEN, described: Described::Choice { choices: &[Plain::Text(file_format::PartSetting::HOLD), Plain::Text(file_format::SceneSetting::REPEAT), Plain::Text(file_format::ShapeThen::BOUNCE)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
];

pub static SETLIST: &[Setting] = &[
    Setting { name: file_format::SetlistSetting::VERSION, described: Described::Checked { check: Check::SetlistCheckVersion, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::SetlistSetting::TITLE, described: Described::Text { error: "{name} must be text, got {value!r}" } },
    Setting { name: file_format::SetlistSetting::AUTHOR, described: Described::Text { error: "{name} must be text, got {value!r}" } },
    Setting { name: file_format::SetlistSetting::DESCRIPTION, described: Described::Text { error: "{name} must be text, got {value!r}" } },
    Setting { name: file_format::SetlistSetting::NOTES, described: Described::Text { error: "{name} must be text, got {value!r}" } },
    Setting { name: file_format::SetlistSetting::STEP_SIZE, described: Described::TimeLength { most: (4, 1), blank_allowed: false } },
    Setting { name: file_format::SetlistSetting::DEFAULT_OCTAVE, described: Described::WholeNumber { lowest: Some(0), highest: Some(10), error: "an octave must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::SetlistSetting::DEFAULT_DRUM_OCTAVE, described: Described::WholeNumber { lowest: Some(0), highest: Some(10), error: "an octave must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::SetlistSetting::OCTAVE_LABELS, described: Described::Choice { choices: &[Plain::Text(file_format::OctaveLabels::LIVE), Plain::Text(file_format::OctaveLabels::LLAMATRON)], default: None, error: "expected one of: {choices}, got {value!r}" } },
    Setting { name: file_format::SetlistSetting::DEFAULT_FOLLOW_ACTION, described: Described::Choice { choices: &[Plain::Text(file_format::FollowAction::WITH_SCENE), Plain::Text(file_format::FollowAction::NEXT), Plain::Text(file_format::InstrumentKind::OFF)], default: None, error: "default_follow_action must be one of: {choices}, got {value!r}" } },
    Setting { name: file_format::SetlistSetting::REAL_TIME, described: Described::Flag { error: "real_time must be true or false, got {value!r}" } },
    Setting { name: file_format::SetlistSetting::VISUALIZER, described: Described::Checked { check: Check::SetlistNeverRefused, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::SetlistSetting::HIDDEN_VISUALIZERS, described: Described::Checked { check: Check::SetlistNeverRefused, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::SetlistSetting::GENERATOR_ORDER, described: Described::Checked { check: Check::SetlistNeverRefused, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::SetlistSetting::PROTECTED, described: Described::Flag { error: "protected must be true or false, got {value!r}" } },
];

pub static SONG: &[Setting] = &[
    Setting { name: file_format::SongSetting::TEMPO, described: Described::Checked { check: Check::ChecksNumber, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::SongSetting::TIME_SIGNATURE, described: Described::Checked { check: Check::ChecksTimeSignature, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::SongSetting::ENTRY_SIZE, described: Described::TimeLength { most: (4, 1), blank_allowed: true } },
    Setting { name: file_format::SongSetting::SCALE, described: Described::Checked { check: Check::SongCheckScaleName, arguments: &[], needs_song: true, nearest: None } },
    Setting { name: file_format::SongSetting::GROOVE, described: Described::Checked { check: Check::SongCheckGrooveName, arguments: &[], needs_song: true, nearest: None } },
    Setting { name: file_format::SongSetting::GENRE, described: Described::Checked { check: Check::SongNeverRefused, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::SongSetting::SUBGENRE, described: Described::Checked { check: Check::SongNeverRefused, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::SongSetting::VARIANT, described: Described::Checked { check: Check::SongNeverRefused, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::SongSetting::LIVE_RESPONSIVENESS, described: Described::Choice { choices: &[Plain::Text(file_format::LiveResponsiveness::NEXT_BAR), Plain::Text(file_format::LiveResponsiveness::CLIP_RESTART), Plain::Text(file_format::LiveResponsiveness::ASAP)], default: None, error: "live_responsiveness must be one of: {choices}, got {value!r}" } },
    Setting { name: file_format::SetlistSetting::VISUALIZER, described: Described::Checked { check: Check::SongNeverRefused, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::SongSetting::PREVIEW_INSTRUMENT, described: Described::Checked { check: Check::SongCheckPreviewInstrument, arguments: &[], needs_song: true, nearest: None } },
    Setting { name: file_format::SongSetting::WIZARD, described: Described::Checked { check: Check::SongCheckWizardChoices, arguments: &[], needs_song: false, nearest: None } },
];

pub static TRACK: &[Setting] = &[
    Setting { name: file_format::TrackSetting::DRUM, described: Described::Flag { error: "{name} must be true or false, got {value!r}" } },
    Setting { name: file_format::TrackSetting::MUTE, described: Described::Flag { error: "{name} must be true or false, got {value!r}" } },
    Setting { name: file_format::TrackSetting::SOLO, described: Described::Flag { error: "{name} must be true or false, got {value!r}" } },
    Setting { name: file_format::TrackSetting::TRANSPOSE, described: Described::WholeNumber { lowest: Some(-24), highest: Some(24), error: "transpose must be an integer from -{most} to {most}, got {value!r}" } },
    Setting { name: file_format::TrackSetting::LOWEST_OCTAVE, described: Described::WholeNumber { lowest: Some(0), highest: Some(10), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::TrackSetting::HIGHEST_OCTAVE, described: Described::WholeNumber { lowest: Some(0), highest: Some(10), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::TrackSetting::CC, described: Described::Checked { check: Check::TrackCheckCcNumbers, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::SongSetting::GROOVE, described: Described::Checked { check: Check::GrooveCheckGrooveChoice, arguments: &[], needs_song: true, nearest: None } },
    Setting { name: file_format::TrackSetting::INSTRUMENT, described: Described::Checked { check: Check::TrackCheckInstrumentName, arguments: &[], needs_song: true, nearest: None } },
    Setting { name: file_format::TrackSetting::DEFAULT_VELOCITY, described: Described::WholeNumber { lowest: Some(1), highest: Some(127), error: "default_velocity must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::TrackSetting::ACCENT, described: Described::WholeNumber { lowest: Some(0), highest: Some(127), error: "accent must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::TrackSetting::VELOCITY, described: Described::WholeNumber { lowest: Some(0), highest: Some(200), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::Section::CHAINS, described: Described::Checked { check: Check::ChainCheckChainNames, arguments: &[], needs_song: true, nearest: None } },
    Setting { name: file_format::TrackSetting::BUILT_IN, described: Described::Checked { check: Check::BuiltInsCheckBuiltIns, arguments: &[], needs_song: false, nearest: None } },
];

pub static ARP_PLUGIN: &[Setting] = &[
    Setting { name: file_format::GENERATOR_ENABLED, described: Described::Flag { error: "enabled must be true or false, got {value!r}" } },
    Setting { name: words::STEP, described: Described::Checked { check: Check::ChecksTimeLength, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: words::ORDER, described: Described::Choice { choices: &[Plain::Text(file_format::ChipDirection::DOWN), Plain::Text(file_format::StrumDirection::DOWN_UP), Plain::Text(file_format::Direction::RANDOM), Plain::Text(file_format::ChipDirection::UP), Plain::Text(words::UP_DOWN)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
    Setting { name: words::OCTAVE_RANGE, described: Described::WholeNumber { lowest: Some(1), highest: Some(4), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: words::OCTAVE_JUMP, described: Described::Choice { choices: &[Plain::Text(words::AFTER_CHORD), Plain::Text(words::AFTER_EACH_NOTE)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
    Setting { name: words::OFFSETS, described: Described::Checked { check: Check::ArpModelCheckArpOffsets, arguments: &[], needs_song: false, nearest: Some(Nearest::ArpModelNearestOffsets) } },
    Setting { name: file_format::LfoSetting::RESTART, described: Described::Choice { choices: &[Plain::Text(file_format::Restart::EVERY_CLIP), Plain::Text(file_format::Restart::ON_NEW_SCENE), Plain::Text(file_format::Restart::WHOLE_SONG)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
];

pub static CHORDS_PLUGIN: &[Setting] = &[
    Setting { name: file_format::GENERATOR_ENABLED, described: Described::Flag { error: "enabled must be true or false, got {value!r}" } },
    Setting { name: file_format::PartSetting::MODE, described: Described::Choice { choices: &[Plain::Text(words::VOICING), Plain::Text(words::PROGRESSION), Plain::Text(words::FOLLOW_PROGRESSION), Plain::Text(words::AUTO_CHORD)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
    Setting { name: words::EVERY, described: Described::Checked { check: Check::ChecksTimeLength, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: words::CHORDS, described: Described::Checked { check: Check::ChordsModelCheckProgressionChords, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: words::ACCIDENTALS, described: Described::Checked { check: Check::ChordsModelRowOfCheck, arguments: &[Plain::List(&[Plain::Text("#"), Plain::Text(file_format::Accidental::FLAT)]), Plain::Text(words::ACCIDENTALS)], needs_song: false, nearest: None } },
    Setting { name: words::INVERSIONS, described: Described::Checked { check: Check::ChordsModelRowOfCheck, arguments: &[Plain::List(&[Plain::Whole(1), Plain::Whole(2)]), Plain::Text(words::INVERSIONS)], needs_song: false, nearest: None } },
    Setting { name: file_format::Section::SCALES, described: Described::Checked { check: Check::ChordsModelRowOfCheck, arguments: &[Plain::List(&[Plain::Text(file_format::ScaleKind::ALTERED), Plain::Text(file_format::Quality::AUGMENTED), Plain::Text(file_format::ScaleKind::BEBOP_DOMINANT), Plain::Text(file_format::ScaleKind::BEBOP_MAJOR), Plain::Text(file_format::ScaleKind::BLUES), Plain::Text(file_format::ScaleKind::CHROMATIC), Plain::Text(file_format::ScaleKind::DORIAN), Plain::Text(file_format::ScaleKind::DORIAN_FLAT2), Plain::Text(file_format::ScaleKind::DOUBLE_HARMONIC), Plain::Text(file_format::ScaleKind::EGYPTIAN), Plain::Text(file_format::ScaleKind::ENIGMATIC), Plain::Text(file_format::ScaleKind::HALF_WHOLE_DIMINISHED), Plain::Text(file_format::ScaleKind::HARMONIC_MAJOR), Plain::Text(file_format::ScaleKind::HARMONIC_MINOR), Plain::Text(file_format::ScaleKind::HIRAJOSHI), Plain::Text(file_format::ScaleKind::HUNGARIAN_MAJOR), Plain::Text(file_format::ScaleKind::HUNGARIAN_MINOR), Plain::Text(file_format::ScaleKind::IN_SEN), Plain::Text(file_format::ScaleKind::IWATO), Plain::Text(file_format::ScaleKind::KUMOI), Plain::Text(file_format::ScaleKind::LOCRIAN), Plain::Text(file_format::ScaleKind::LOCRIAN_NATURAL2), Plain::Text(file_format::ScaleKind::LYDIAN), Plain::Text(file_format::ScaleKind::LYDIAN_AUGMENTED), Plain::Text(file_format::ScaleKind::LYDIAN_DOMINANT), Plain::Text(file_format::Quality::MAJOR), Plain::Text(file_format::Quality::MAJOR), Plain::Text(file_format::ScaleKind::MAJOR_BLUES), Plain::Text(file_format::ScaleKind::MAJOR_PENTATONIC), Plain::Text(file_format::ScaleKind::MARWA), Plain::Text(file_format::ScaleKind::MELODIC_MINOR), Plain::Text(file_format::NamedProgression::MINOR), Plain::Text(file_format::NamedProgression::MINOR), Plain::Text(file_format::NamedProgression::MINOR), Plain::Text(file_format::ScaleKind::MINOR_PENTATONIC), Plain::Text(file_format::ScaleKind::MIXOLYDIAN), Plain::Text(file_format::ScaleKind::MIXOLYDIAN_FLAT6), Plain::Text(file_format::ScaleKind::NEAPOLITAN_MAJOR), Plain::Text(file_format::ScaleKind::NEAPOLITAN_MINOR), Plain::Text(file_format::ScaleKind::PERSIAN), Plain::Text(file_format::ScaleKind::PHRYGIAN), Plain::Text(file_format::ScaleKind::PHRYGIAN_DOMINANT), Plain::Text(file_format::ScaleKind::PROMETHEUS), Plain::Text(file_format::ScaleKind::PURVI), Plain::Text(file_format::ScaleKind::RYUKYU), Plain::Text(file_format::ScaleKind::TODI), Plain::Text(file_format::ScaleKind::UKRAINIAN_DORIAN), Plain::Text(file_format::ScaleKind::WHOLE_HALF_DIMINISHED), Plain::Text(file_format::ScaleKind::WHOLE_TONE), Plain::Text(file_format::ScaleKind::YO)]), Plain::Text(file_format::Section::SCALES)], needs_song: false, nearest: None } },
    Setting { name: words::QUALITIES, described: Described::Checked { check: Check::ChordsModelRowOfCheck, arguments: &[Plain::List(&[Plain::Text("M"), Plain::Text(file_format::ChordSymbol::MINOR), Plain::Text(file_format::ChordSymbol::SUS2), Plain::Text(file_format::ChordSymbol::SUS4), Plain::Text(file_format::ChordSymbol::DIMINISHED), Plain::Text(file_format::ChordSymbol::AUGMENTED), Plain::Text(file_format::ChordSymbol::POWER), Plain::Text("M6"), Plain::Text(file_format::ChordSymbol::MINOR6), Plain::Text(file_format::ChordSymbol::DOMINANT7), Plain::Text("M7"), Plain::Text(file_format::ChordSymbol::MINOR7), Plain::Text("mM7"), Plain::Text(file_format::ChordSymbol::DIMINISHED7), Plain::Text(file_format::ChordSymbol::HALF_DIMINISHED7), Plain::Text(file_format::ChordSymbol::AUGMENTED7), Plain::Text("augM7"), Plain::Text("7sus4"), Plain::Text(file_format::ChordSymbol::ADD9), Plain::Text(file_format::ChordSymbol::MINOR_ADD9), Plain::Text(file_format::ChordSymbol::DOMINANT9), Plain::Text("M9"), Plain::Text(file_format::ChordSymbol::MINOR9), Plain::Text(file_format::ChordSymbol::DOMINANT11), Plain::Text("M11"), Plain::Text(file_format::ChordSymbol::MINOR11), Plain::Text(file_format::ChordSymbol::DOMINANT13), Plain::Text("M13"), Plain::Text(file_format::ChordSymbol::MINOR13)]), Plain::Text(words::QUALITIES)], needs_song: false, nearest: None } },
    Setting { name: words::TENSIONS, described: Described::Checked { check: Check::ChordsModelTensionsRow, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: words::CHORDS_FROM, described: Described::Text { error: "{name} must be text, got {value!r}" } },
    Setting { name: file_format::Row::CHORD, described: Described::Choice { choices: &[Plain::Text(words::FROM_SCALE), Plain::Text(file_format::Quality::MAJOR), Plain::Text(file_format::NamedProgression::MINOR), Plain::Text(file_format::Quality::AUGMENTED), Plain::Text(file_format::Quality::DIMINISHED), Plain::Text(words::POWER)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
    Setting { name: words::NOTE_ON_TOP, described: Described::Flag { error: "note_on_top must be true or false, got {value!r}" } },
    Setting { name: words::VOICE_LEADING, described: Described::Flag { error: "voice_leading must be true or false, got {value!r}" } },
    Setting { name: file_format::TrackSetting::LOWEST_OCTAVE, described: Described::WholeNumber { lowest: Some(0), highest: Some(10), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::TrackSetting::HIGHEST_OCTAVE, described: Described::WholeNumber { lowest: Some(0), highest: Some(10), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: words::ROOT_IN_BASS, described: Described::Flag { error: "root_in_bass must be true or false, got {value!r}" } },
    Setting { name: file_format::LfoSetting::RESTART, described: Described::Choice { choices: &[Plain::Text(file_format::Restart::EVERY_CLIP), Plain::Text(file_format::Restart::ON_NEW_SCENE), Plain::Text(file_format::Restart::WHOLE_SONG)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
];

pub static DRIFT_PLUGIN: &[Setting] = &[
    Setting { name: file_format::GENERATOR_ENABLED, described: Described::Flag { error: "enabled must be true or false, got {value!r}" } },
    Setting { name: words::EVERY, described: Described::Checked { check: Check::ChecksTimeLength, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: words::STEPS_TO_B, described: Described::WholeNumber { lowest: Some(1), highest: Some(999), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::ClipSlotSetting::DIRECTION, described: Described::Choice { choices: &[Plain::Text(file_format::Direction::FORWARD), Plain::Text(file_format::ClipSlotSetting::LOOP), Plain::Text(file_format::Direction::PENDULUM), Plain::Text(file_format::Direction::BROWNIAN)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
    Setting { name: words::A_VELOCITY, described: Described::WholeNumber { lowest: Some(-127), highest: Some(127), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: words::A_PROBABILITY, described: Described::WholeNumber { lowest: Some(-100), highest: Some(100), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: words::A_DEGREE, described: Described::WholeNumber { lowest: Some(-7), highest: Some(7), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: words::A_DEGREE_RANDOM, described: Described::WholeNumber { lowest: Some(0), highest: Some(7), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: words::A_SCALE, described: Described::Checked { check: Check::DriftModelCheckScaleName, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: words::A_SCALE_PROBABILITY, described: Described::WholeNumber { lowest: Some(0), highest: Some(100), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: words::A_ROOT, described: Described::Checked { check: Check::DriftModelCheckRoot, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: words::A_ROOT_PROBABILITY, described: Described::WholeNumber { lowest: Some(0), highest: Some(100), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: words::B_VELOCITY, described: Described::WholeNumber { lowest: Some(-127), highest: Some(127), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: words::B_PROBABILITY, described: Described::WholeNumber { lowest: Some(-100), highest: Some(100), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: words::B_DEGREE, described: Described::WholeNumber { lowest: Some(-7), highest: Some(7), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: words::B_DEGREE_RANDOM, described: Described::WholeNumber { lowest: Some(0), highest: Some(7), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: words::B_SCALE, described: Described::Checked { check: Check::DriftModelCheckScaleName, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: words::B_SCALE_PROBABILITY, described: Described::WholeNumber { lowest: Some(0), highest: Some(100), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: words::B_ROOT, described: Described::Checked { check: Check::DriftModelCheckRoot, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: words::B_ROOT_PROBABILITY, described: Described::WholeNumber { lowest: Some(0), highest: Some(100), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::LfoSetting::RESTART, described: Described::Choice { choices: &[Plain::Text(file_format::Restart::EVERY_CLIP), Plain::Text(file_format::Restart::ON_NEW_SCENE), Plain::Text(file_format::Restart::WHOLE_SONG)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
];

pub static GUITARIFY_PLUGIN: &[Setting] = &[
    Setting { name: file_format::GENERATOR_ENABLED, described: Described::Flag { error: "enabled must be true or false, got {value!r}" } },
    Setting { name: file_format::PartSetting::MODE, described: Described::Choice { choices: &[Plain::Text(words::GUITAR), Plain::Text(words::STRUM)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
    Setting { name: file_format::ClipSlotSetting::DIRECTION, described: Described::Choice { choices: &[Plain::Text(file_format::StrumDirection::BY_THE_BEAT), Plain::Text(file_format::ChipDirection::DOWN), Plain::Text(file_format::ChipDirection::UP), Plain::Text(file_format::StrumDirection::DOWN_UP)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
    Setting { name: file_format::LfoSetting::SHAPE, described: Described::Flag { error: "shape must be true or false, got {value!r}" } },
    Setting { name: file_format::PartSetting::TUNING, described: Described::Choice { choices: &[Plain::Text(file_format::Tuning::STANDARD), Plain::Text(file_format::Tuning::DROP_D), Plain::Text(file_format::Tuning::OPEN_G), Plain::Text(file_format::Tuning::OPEN_D), Plain::Text(file_format::Tuning::DADGAD)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
    Setting { name: file_format::GuitarifySetting::POSITION, described: Described::WholeNumber { lowest: Some(0), highest: Some(12), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::GuitarifySetting::CAPO, described: Described::WholeNumber { lowest: Some(0), highest: Some(12), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::GuitarifySetting::STRINGS, described: Described::WholeNumber { lowest: Some(3), highest: Some(6), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::GuitarifySetting::SINGLE_NOTES, described: Described::Choice { choices: &[Plain::Text(file_format::SingleNotes::LEAVE), Plain::Text(file_format::SingleNotes::POWER_CHORD), Plain::Text(file_format::SingleNotes::SCALE_CHORD), Plain::Text(file_format::Row::OCTAVE), Plain::Text(file_format::SingleNotes::THIRD_ABOVE), Plain::Text(file_format::SingleNotes::DOUBLE_STOP)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
    Setting { name: file_format::GuitarifySetting::COLOR, described: Described::Choice { choices: &[Plain::Text(file_format::ChordColor::AS_WRITTEN), Plain::Text(file_format::ChordColor::ADD_9), Plain::Text(file_format::ChordColor::SUS_2), Plain::Text(file_format::ChordColor::SUS_4), Plain::Text(file_format::ChordColor::NO_THIRD)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
    Setting { name: file_format::GuitarifySetting::STROKES, described: Described::Flag { error: "strokes must be true or false, got {value!r}" } },
    Setting { name: file_format::GuitarifySetting::BAR, described: Described::Checked { check: Check::GuitarifyModelCheckGuitarBar, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::GuitarifySetting::ACCENTS, described: Described::Checked { check: Check::GuitarifyModelCheckGuitarAccents, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::GuitarifySetting::CELL, described: Described::Checked { check: Check::ChecksTimeLength, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::GuitarifySetting::LET_RING, described: Described::Flag { error: "let_ring must be true or false, got {value!r}" } },
    Setting { name: file_format::GuitarifySetting::SPREAD, described: Described::WholeNumber { lowest: Some(0), highest: Some(60), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::GuitarifySetting::FADE, described: Described::WholeNumber { lowest: Some(0), highest: Some(50), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::GuitarifySetting::LOOSE_TIMING, described: Described::WholeNumber { lowest: Some(0), highest: Some(50), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::GuitarifySetting::UPSTROKE, described: Described::WholeNumber { lowest: Some(0), highest: Some(6), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::GuitarifySetting::APPROACH, described: Described::Choice { choices: &[Plain::Text(file_format::InstrumentKind::OFF), Plain::Text(file_format::Approach::FROM_BELOW), Plain::Text(file_format::Approach::FROM_ABOVE)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
    Setting { name: file_format::LfoSetting::RESTART, described: Described::Choice { choices: &[Plain::Text(file_format::Restart::EVERY_CLIP), Plain::Text(file_format::Restart::ON_NEW_SCENE), Plain::Text(file_format::Restart::WHOLE_SONG)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
];

pub static HOCKET_PLUGIN: &[Setting] = &[
    Setting { name: file_format::GENERATOR_ENABLED, described: Described::Flag { error: "enabled must be true or false, got {value!r}" } },
    Setting { name: file_format::MatrixSetting::SOURCE, described: Described::Text { error: "{name} must be text, got {value!r}" } },
    Setting { name: file_format::LfoSetting::RESTART, described: Described::Choice { choices: &[Plain::Text(file_format::Restart::EVERY_CLIP), Plain::Text(file_format::Restart::ON_NEW_SCENE), Plain::Text(file_format::Restart::WHOLE_SONG)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
];

pub static MUSICIAN_PLUGIN: &[Setting] = &[
    Setting { name: file_format::GENERATOR_ENABLED, described: Described::Flag { error: "enabled must be true or false, got {value!r}" } },
    Setting { name: file_format::TrackSetting::INSTRUMENT, described: Described::Choice { choices: &[Plain::Text("rhythm guitarist"), Plain::Text(words::BASSIST), Plain::Text(words::DRUMMER), Plain::Text("backing piano"), Plain::Text("backing organ"), Plain::Text("backing synth"), Plain::Text("lead guitarist"), Plain::Text("lead organ"), Plain::Text("lead piano"), Plain::Text("lead synth"), Plain::Text("answering player"), Plain::Text("backup singers"), Plain::Text("horn section"), Plain::Text("string section"), Plain::Text(words::PERCUSSIONIST)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
    Setting { name: words::CHORDS_FROM, described: Described::Text { error: "{name} must be text, got {value!r}" } },
    Setting { name: words::TUNE_FROM, described: Described::Text { error: "{name} must be text, got {value!r}" } },
    Setting { name: words::ACTIVITY, described: Described::Choice { choices: &[Plain::Text(words::SPARSE), Plain::Text(words::LIGHT), Plain::Text("as written"), Plain::Text(words::BUSY), Plain::Text("very busy")], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
    Setting { name: words::LOUDNESS, described: Described::WholeNumber { lowest: Some(-3), highest: Some(3), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: words::LOOSENESS, described: Described::WholeNumber { lowest: Some(0), highest: Some(3), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: words::GIVES_WAY, described: Described::Choice { choices: &[Plain::Text(file_format::MatrixSource::NONE), Plain::Text(words::SOME), Plain::Text(words::OFTEN), Plain::Text("plays in the gaps")], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
    Setting { name: file_format::GuitarifySetting::ACCENTS, described: Described::Choice { choices: &[Plain::Text(file_format::MatrixSource::NONE), Plain::Text(words::DOWNBEAT), Plain::Text(file_format::ReadyBar::BACKBEAT), Plain::Text(words::OFFBEATS)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
    Setting { name: file_format::SetlistSetting::NOTES, described: Described::Choice { choices: &[Plain::Text("as written"), Plain::Text(file_format::ReadyBar::HELD), Plain::Text(file_format::Noise::SHORT)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
    Setting { name: spec::RANGE, described: Described::Choice { choices: &[Plain::Text(file_format::FilterMode::LOW), Plain::Text("as written"), Plain::Text(file_format::FilterMode::HIGH)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
    Setting { name: words::BY_SECTION, described: Described::Checked { check: Check::MusicianModelCheckMusicianBySection, arguments: &[], needs_song: false, nearest: None } },
];

pub static PHRASING_PLUGIN: &[Setting] = &[
    Setting { name: file_format::GENERATOR_ENABLED, described: Described::Flag { error: "enabled must be true or false, got {value!r}" } },
    Setting { name: words::LINE_BARS, described: Described::Choice { choices: &[Plain::Whole(1), Plain::Whole(2), Plain::Whole(4)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
    Setting { name: words::BREATH, described: Described::Choice { choices: &[Plain::Text(file_format::MatrixSource::NONE), Plain::Text(words::QUICK), Plain::Text(words::DEEP)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
    Setting { name: words::RISE_AND_FALL, described: Described::Choice { choices: &[Plain::Text(file_format::MatrixSource::NONE), Plain::Text("a little"), Plain::Text("a lot")], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
    Setting { name: file_format::SetlistSetting::NOTES, described: Described::Choice { choices: &[Plain::Text(words::CHOPPY), Plain::Text("as written"), Plain::Text(words::FLOWING)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
];

pub static SHAPES_PLUGIN: &[Setting] = &[
    Setting { name: file_format::GENERATOR_ENABLED, described: Described::Flag { error: "enabled must be true or false, got {value!r}" } },
    Setting { name: file_format::SceneSetting::DENSITY_START, described: Described::WholeNumber { lowest: Some(0), highest: Some(100), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::SceneSetting::DENSITY_END, described: Described::WholeNumber { lowest: Some(0), highest: Some(100), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::SceneSetting::DENSITY_OVER, described: Described::Checked { check: Check::ChecksTimeLength, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::SceneSetting::DENSITY_THEN, described: Described::Choice { choices: &[Plain::Text(file_format::PartSetting::HOLD), Plain::Text(file_format::SceneSetting::REPEAT), Plain::Text(file_format::ShapeThen::BOUNCE)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
    Setting { name: words::SWELL_START, described: Described::WholeNumber { lowest: Some(0), highest: Some(200), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: words::SWELL_END, described: Described::WholeNumber { lowest: Some(0), highest: Some(200), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: words::SWELL_OVER, described: Described::Checked { check: Check::ChecksTimeLength, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: words::SWELL_THEN, described: Described::Choice { choices: &[Plain::Text(file_format::PartSetting::HOLD), Plain::Text(file_format::SceneSetting::REPEAT), Plain::Text(file_format::ShapeThen::BOUNCE)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
    Setting { name: file_format::SceneSetting::ARTICULATE_START, described: Described::WholeNumber { lowest: Some(10), highest: Some(200), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::SceneSetting::ARTICULATE_END, described: Described::WholeNumber { lowest: Some(10), highest: Some(200), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::SceneSetting::ARTICULATE_OVER, described: Described::Checked { check: Check::ChecksTimeLength, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::SceneSetting::ARTICULATE_THEN, described: Described::Choice { choices: &[Plain::Text(file_format::PartSetting::HOLD), Plain::Text(file_format::SceneSetting::REPEAT), Plain::Text(file_format::ShapeThen::BOUNCE)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
    Setting { name: words::SWELL_ACCENT, described: Described::WholeNumber { lowest: Some(0), highest: Some(50), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: file_format::LfoSetting::RESTART, described: Described::Choice { choices: &[Plain::Text(file_format::Restart::EVERY_CLIP), Plain::Text(file_format::Restart::ON_NEW_SCENE), Plain::Text(file_format::Restart::WHOLE_SONG)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
];

pub static TIMING_PLUGIN: &[Setting] = &[
    Setting { name: file_format::GENERATOR_ENABLED, described: Described::Flag { error: "enabled must be true or false, got {value!r}" } },
    Setting { name: words::RUSH_STEPS, described: Described::Checked { check: Check::TimingStepRowCheckStepRow, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: words::RUSH_STEP, described: Described::Checked { check: Check::ChecksTimeLength, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: words::RUSH_AMOUNT, described: Described::WholeNumber { lowest: Some(0), highest: Some(50), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: words::DRAG_STEPS, described: Described::Checked { check: Check::TimingStepRowCheckStepRow, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: words::DRAG_STEP, described: Described::Checked { check: Check::ChecksTimeLength, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: words::DRAG_AMOUNT, described: Described::WholeNumber { lowest: Some(0), highest: Some(50), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: words::SHORTEN_STEPS, described: Described::Checked { check: Check::TimingStepRowCheckStepRow, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: words::SHORTEN_STEP, described: Described::Checked { check: Check::ChecksTimeLength, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: words::SHORTEN_AMOUNT, described: Described::WholeNumber { lowest: Some(10), highest: Some(95), error: "{name} must be an integer from {lowest} to {highest}, got {value!r}" } },
    Setting { name: words::GLIDE_STEPS, described: Described::Checked { check: Check::TimingStepRowCheckStepRow, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: words::GLIDE_STEP, described: Described::Checked { check: Check::ChecksTimeLength, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: words::GLIDE_AMOUNT, described: Described::Checked { check: Check::TimingModelCheckGlide, arguments: &[], needs_song: false, nearest: None } },
    Setting { name: file_format::LfoSetting::RESTART, described: Described::Choice { choices: &[Plain::Text(file_format::Restart::EVERY_CLIP), Plain::Text(file_format::Restart::ON_NEW_SCENE), Plain::Text(file_format::Restart::WHOLE_SONG)], default: None, error: "{name} must be one of: {choices}, got {value!r}" } },
];
