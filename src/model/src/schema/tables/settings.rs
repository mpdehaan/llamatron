// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What every setting of the set file may hold: a table an object, a line a setting, with how its value is checked
//! and what is said of a wrong one.

use llamatron_names::file_format::AccompanimentStyle;
use llamatron_names::{file_format, generator_names, midi, morph_styles, spec};
use llamatron_strings::errors;

use crate::schema::tables::{defaults, limits};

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
    Flag {
        error: &'static str,
    },
    Text {
        error: &'static str,
    },
    WholeNumber {
        lowest: Option<i64>,
        highest: Option<i64>,
        error: &'static str,
    },
    /// default None means LEFT_OUT, the setting left out of the file.
    Choice {
        choices: &'static [Plain],
        default: Option<Plain>,
        error: &'static str,
    },
    TimeLength {
        most: (i64, i64),
        blank_allowed: bool,
    },
    Checked {
        check: Check,
        arguments: &'static [Plain],
        needs_song: bool,
        nearest: Option<Nearest>,
    },
}

/// One setting of an object of the set file: its name there, and what its value may be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Setting {
    pub name: &'static str,
    pub described: Described,
}

impl Setting {
    /// A setting that is true or false, with what is said of any other value.
    pub const fn flag(name: &'static str, error: &'static str) -> Setting {
        let described = Described::Flag { error };
        Setting { name, described }
    }

    /// A setting that is text, with what is said of any other value.
    pub const fn text(name: &'static str, error: &'static str) -> Setting {
        let described = Described::Text { error };
        Setting { name, described }
    }

    /// A setting that is a whole number between its ends, with what is said of any other value.
    pub const fn whole(
        name: &'static str,
        lowest: i64,
        highest: i64,
        error: &'static str,
    ) -> Setting {
        let described = Described::WholeNumber {
            lowest: Some(lowest),
            highest: Some(highest),
            error,
        };
        Setting { name, described }
    }

    /// A setting that is one of its choices and is left out of the file where nothing is chosen, with what is said
    /// of any other value.
    pub const fn choice(
        name: &'static str,
        choices: &'static [Plain],
        error: &'static str,
    ) -> Setting {
        let described = Described::Choice {
            choices,
            default: None,
            error,
        };
        Setting { name, described }
    }

    /// A setting held to a check of its own, which needs nothing of the song.
    pub const fn checked(name: &'static str, check: Check) -> Setting {
        let described = Described::Checked {
            check,
            arguments: &[],
            needs_song: false,
            nearest: None,
        };
        Setting { name, described }
    }

    /// A setting held to a check of its own that reads the song, such as a name that must be one of its tracks.
    pub const fn checked_in_song(name: &'static str, check: Check) -> Setting {
        let described = Described::Checked {
            check,
            arguments: &[],
            needs_song: true,
            nearest: None,
        };
        Setting { name, described }
    }
}

/// What a setting's value is checked for, each named for what it checks; Anything is never refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    ArpOffsets,
    Sound,
    BuiltIns,
    ChainNames,
    Name,
    Number,
    TimeLength,
    TimeSignature,
    ProgressionChords,
    ProgressionRow,
    TensionsRow,
    GrabTrackName,
    PatternName,
    PatternNames,
    ClipScaleName,
    Statements,
    DrawSlots,
    DriftRoot,
    DriftScaleName,
    GrooveCells,
    GrooveChoice,
    GuitarAccents,
    GuitarBar,
    Keyswitches,
    InstrumentPreview,
    MusicianBySection,
    ScaleKind,
    ScaleRoot,
    SceneScaleName,
    SceneName,
    TempoPercent,
    Version,
    Anything,
    SongGrooveName,
    PreviewInstrument,
    SongScaleName,
    WizardChoices,
    Glide,
    StepRow,
    CcNumbers,
    ResetDraws,
    Mixer,
    Mixers,
}

/// Every function that finds a wrong value's nearest allowed one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nearest {
    ArpOffsets,
    GrooveCells,
    TempoPercent,
}

pub static CHAIN: &[Setting] = &[];

pub static CLIP_SLOT: &[Setting] = &[
    Setting::checked(file_format::ClipSlotSetting::NAME, Check::Name),
    Setting::checked_in_song(file_format::ClipSlotSetting::PATTERNS, Check::PatternNames),
    Setting::checked_in_song(file_format::ClipSlotSetting::CHAINS, Check::ChainNames),
    Setting::flag(
        file_format::ClipSlotSetting::LOOP,
        errors::ERR_LOOP_NOT_TRUE_OR_FALSE,
    ),
    Setting {
        name: file_format::ClipSlotSetting::PATTERN_ORDER,
        described: Described::Choice {
            choices: &[
                Plain::Text(file_format::PatternOrder::FORWARD),
                Plain::Text(file_format::PatternOrder::REVERSE_A),
                Plain::Text(file_format::PatternOrder::REVERSE_B),
                Plain::Text(file_format::PatternOrder::ALTERNATE),
                Plain::Text(file_format::PatternOrder::PENDULUM),
                Plain::Text(file_format::PatternOrder::RANDOM),
                Plain::Text(file_format::PatternOrder::FIRST_THEN_RANDOM),
            ],
            default: Some(Plain::Text(file_format::PatternOrder::FORWARD)),
            error: errors::ERR_BAD_PATTERN_ORDER,
        },
    },
    Setting::whole(
        file_format::ClipSlotSetting::REPEAT,
        1,
        limits::MAX_CLIP_REPEAT,
        errors::ERR_BAD_REPEAT,
    ),
    Setting::choice(
        file_format::ClipSlotSetting::DIRECTION,
        &[
            Plain::Text(file_format::Direction::FORWARD),
            Plain::Text(file_format::Direction::REVERSE_A),
            Plain::Text(file_format::Direction::REVERSE_B),
            Plain::Text(file_format::Direction::ALTERNATE),
            Plain::Text(file_format::Direction::PENDULUM),
            Plain::Text(file_format::Direction::RANDOM),
            Plain::Text(file_format::Direction::BROWNIAN),
            Plain::Text(file_format::Direction::EITHERWAY),
        ],
        errors::ERR_BAD_DIRECTION,
    ),
    Setting::checked_in_song(file_format::ClipSlotSetting::MORPH_TO, Check::PatternName),
    Setting {
        name: file_format::ClipSlotSetting::MORPH_STYLE,
        described: Described::Choice {
            choices: &[
                Plain::Text(morph_styles::LEFT),
                Plain::Text(morph_styles::MIDDLE),
                Plain::Text(morph_styles::RIGHT),
            ],
            default: Some(Plain::Text(defaults::DEFAULT_MORPH_STYLE)),
            error: errors::ERR_BAD_MORPH_STYLE,
        },
    },
    Setting::checked_in_song(
        file_format::ClipSlotSetting::GRAB_TRACK,
        Check::GrabTrackName,
    ),
    Setting::choice(
        file_format::ClipSlotSetting::FOLLOW_ACTION,
        &[
            Plain::Text(file_format::FollowAction::WITH_SCENE),
            Plain::Text(file_format::FollowAction::NEXT),
            Plain::Text(file_format::FollowAction::OFF),
        ],
        errors::ERR_BAD_FOLLOW_ACTION,
    ),
    Setting::checked_in_song(file_format::ClipSlotSetting::SCALE, Check::ClipScaleName),
    Setting::whole(
        file_format::TrackSetting::VELOCITY,
        limits::MIN_VELOCITY_PERCENT,
        limits::MAX_VELOCITY_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::VelocitySetting::IN_START,
        limits::MIN_VELOCITY_PERCENT,
        limits::MAX_VELOCITY_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::VelocitySetting::IN_END,
        limits::MIN_VELOCITY_PERCENT,
        limits::MAX_VELOCITY_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::VelocitySetting::IN_OVER,
        limits::MIN_RAMP_BARS,
        limits::MAX_RAMP_BARS,
        errors::ERR_BAD_RAMP_BARS,
    ),
    Setting::whole(
        file_format::VelocitySetting::OUT_START,
        limits::MIN_VELOCITY_PERCENT,
        limits::MAX_VELOCITY_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::VelocitySetting::OUT_END,
        limits::MIN_VELOCITY_PERCENT,
        limits::MAX_VELOCITY_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::VelocitySetting::OUT_OVER,
        limits::MIN_RAMP_BARS,
        limits::MAX_RAMP_BARS,
        errors::ERR_BAD_RAMP_BARS,
    ),
    Setting::whole(
        file_format::ClipSlotSetting::DENSITY_START,
        0,
        limits::MAX_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::ClipSlotSetting::DENSITY_END,
        0,
        limits::MAX_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::checked(
        file_format::ClipSlotSetting::DENSITY_OVER,
        Check::TimeLength,
    ),
    Setting::choice(
        file_format::ClipSlotSetting::DENSITY_THEN,
        &[
            Plain::Text(file_format::ShapeThen::HOLD),
            Plain::Text(file_format::ShapeThen::REPEAT),
            Plain::Text(file_format::ShapeThen::BOUNCE),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::whole(
        file_format::ClipSlotSetting::ARTICULATE_START,
        limits::MIN_ARTICULATE,
        limits::MAX_ARTICULATE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::ClipSlotSetting::ARTICULATE_END,
        limits::MIN_ARTICULATE,
        limits::MAX_ARTICULATE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::checked(
        file_format::ClipSlotSetting::ARTICULATE_OVER,
        Check::TimeLength,
    ),
    Setting::choice(
        file_format::ClipSlotSetting::ARTICULATE_THEN,
        &[
            Plain::Text(file_format::ShapeThen::HOLD),
            Plain::Text(file_format::ShapeThen::REPEAT),
            Plain::Text(file_format::ShapeThen::BOUNCE),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::checked(file_format::ClipSlotSetting::BUILT_IN, Check::BuiltIns),
    Setting::checked(file_format::ClipSlotSetting::RESET_DRAWS, Check::ResetDraws),
];

pub static DRAW: &[Setting] = &[
    Setting::choice(
        file_format::DrawSetting::DIRECTION,
        &[
            Plain::Text(file_format::Direction::FORWARD),
            Plain::Text(file_format::Direction::REVERSE_A),
            Plain::Text(file_format::Direction::REVERSE_B),
            Plain::Text(file_format::Direction::ALTERNATE),
            Plain::Text(file_format::Direction::PENDULUM),
            Plain::Text(file_format::Direction::RANDOM),
            Plain::Text(file_format::Direction::BROWNIAN),
            Plain::Text(file_format::Direction::EITHERWAY),
            Plain::Text(file_format::DrawDirection::SERIAL),
            Plain::Text(file_format::DrawDirection::ANY),
        ],
        errors::ERR_BAD_DRAW_DIRECTION,
    ),
    Setting::checked(file_format::DrawSetting::SLOTS, Check::DrawSlots),
    Setting::whole(
        file_format::DrawSetting::VALUE_MIN,
        limits::MIN_DRAW_VALUE,
        limits::MAX_DRAW_VALUE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::DrawSetting::VALUE_MAX,
        limits::MIN_DRAW_VALUE,
        limits::MAX_DRAW_VALUE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::flag(
        file_format::DrawSetting::CONDITIONS_REDRAW,
        errors::ERR_DRAW_CONDITIONS_REDRAW_NOT_TRUE_OR_FALSE,
    ),
];

pub static GROOVE: &[Setting] = &[
    Setting {
        name: file_format::GrooveSetting::CELLS,
        described: Described::Checked {
            check: Check::GrooveCells,
            arguments: &[],
            needs_song: false,
            nearest: Some(Nearest::GrooveCells),
        },
    },
    Setting {
        name: file_format::GrooveSetting::CELL_LENGTH,
        described: Described::TimeLength {
            most: (1, 1),
            blank_allowed: false,
        },
    },
];

pub static INSTRUMENT: &[Setting] = &[
    Setting::text(
        file_format::InstrumentSetting::DEVICE,
        errors::ERR_DEVICE_NOT_TEXT,
    ),
    Setting::whole(
        file_format::InstrumentSetting::CHANNEL,
        midi::MIN_CHANNEL,
        midi::MAX_CHANNEL,
        errors::ERR_BAD_CHANNEL,
    ),
    Setting::whole(
        file_format::InstrumentSetting::GM_SOUND,
        limits::MIN_GM_SOUND,
        limits::MAX_GM_SOUND,
        errors::ERR_BAD_GM_SOUND,
    ),
    Setting::whole(
        file_format::InstrumentSetting::PAN,
        limits::MIN_PAN,
        limits::MAX_PAN,
        errors::ERR_BAD_PAN,
    ),
    Setting::whole(
        file_format::InstrumentSetting::MIXER,
        limits::FIRST_SUBMIXER,
        limits::SUBMIXERS,
        errors::ERR_BAD_MIXER,
    ),
    Setting::flag(
        file_format::InstrumentSetting::GLIDES,
        errors::ERR_GLIDES_NOT_TRUE_OR_FALSE,
    ),
    Setting::checked(
        file_format::InstrumentSetting::KEYSWITCHES,
        Check::Keyswitches,
    ),
    Setting::whole(
        file_format::InstrumentSetting::KEYSWITCH_LEAD,
        limits::MIN_KEYSWITCH_LEAD,
        limits::MAX_KEYSWITCH_LEAD,
        errors::ERR_BAD_KEYSWITCH_LEAD,
    ),
    Setting::whole(
        file_format::InstrumentSetting::DEFAULT_VELOCITY,
        midi::MIN_VELOCITY,
        midi::MAX_VELOCITY,
        errors::ERR_BAD_DEFAULT_VELOCITY,
    ),
    Setting::whole(
        file_format::InstrumentSetting::ACCENT,
        0,
        midi::MAX_VELOCITY,
        errors::ERR_BAD_ACCENT,
    ),
    Setting::whole(
        file_format::InstrumentSetting::VELOCITY,
        limits::MIN_VELOCITY_PERCENT,
        limits::MAX_VELOCITY_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::choice(
        file_format::InstrumentSetting::KIND,
        &[
            Plain::Text(file_format::InstrumentKind::OFF),
            Plain::Text(file_format::InstrumentKind::MIDI),
            Plain::Text(file_format::InstrumentKind::BUILT_IN),
            Plain::Text(file_format::InstrumentKind::OTHER_TRACK),
        ],
        errors::ERR_BAD_INSTRUMENT_KIND,
    ),
    Setting::text(file_format::InstrumentSetting::TRACK, errors::ERR_NOT_TEXT),
    Setting::whole(
        file_format::InstrumentSetting::LATENCY,
        limits::MIN_INSTRUMENT_LATENCY,
        limits::MAX_INSTRUMENT_LATENCY,
        errors::ERR_BAD_LATENCY,
    ),
    Setting::checked(file_format::InstrumentSetting::SOUND, Check::Sound),
    Setting::checked(
        file_format::InstrumentSetting::PREVIEW,
        Check::InstrumentPreview,
    ),
    Setting::checked(
        file_format::InstrumentSetting::PREVIEW_SCALE,
        Check::InstrumentPreview,
    ),
    Setting::choice(
        file_format::InstrumentSetting::ROLE,
        &[
            Plain::Text(file_format::InstrumentRole::NORMAL),
            Plain::Text(file_format::InstrumentRole::PERCUSSION),
        ],
        errors::ERR_BAD_INSTRUMENT_ROLE,
    ),
];

pub static NAMED_SCALE: &[Setting] = &[
    Setting::checked(file_format::ScaleSetting::ROOT, Check::ScaleRoot),
    Setting::checked(file_format::ScaleSetting::TYPE, Check::ScaleKind),
];

pub static PATTERN: &[Setting] = &[
    Setting {
        name: file_format::PatternSetting::STEP_SIZE,
        described: Described::TimeLength {
            most: (4, 1),
            blank_allowed: false,
        },
    },
    Setting::checked(
        file_format::PatternSetting::TIME_SIGNATURE,
        Check::TimeSignature,
    ),
    Setting {
        name: file_format::PatternSetting::ENTRY_SIZE,
        described: Described::TimeLength {
            most: (4, 1),
            blank_allowed: false,
        },
    },
    Setting::flag(
        file_format::PatternSetting::DRUM,
        errors::ERR_DRUM_NOT_TRUE_OR_FALSE,
    ),
    Setting::flag(
        file_format::PatternSetting::KIT,
        errors::ERR_KIT_NOT_TRUE_OR_FALSE,
    ),
    Setting::choice(
        file_format::PatternSetting::DIRECTION,
        &[
            Plain::Text(file_format::Direction::FORWARD),
            Plain::Text(file_format::Direction::REVERSE_A),
            Plain::Text(file_format::Direction::REVERSE_B),
            Plain::Text(file_format::Direction::ALTERNATE),
            Plain::Text(file_format::Direction::PENDULUM),
            Plain::Text(file_format::Direction::RANDOM),
            Plain::Text(file_format::Direction::BROWNIAN),
            Plain::Text(file_format::Direction::EITHERWAY),
        ],
        errors::ERR_BAD_DIRECTION,
    ),
    Setting::text(file_format::PatternSetting::GROUP, errors::ERR_NOT_TEXT),
    Setting::whole(
        file_format::PatternSetting::SCALE_LENGTH,
        limits::MIN_SCALE_LENGTH,
        limits::MAX_SCALE_LENGTH,
        errors::ERR_BAD_VALUE,
    ),
];

pub static SCENE: &[Setting] = &[
    Setting::checked(file_format::SceneSetting::NAME, Check::SceneName),
    Setting::choice(
        file_format::SceneSetting::SECTION,
        &[
            Plain::Text(file_format::SectionKind::INTRO),
            Plain::Text(file_format::SectionKind::VERSE),
            Plain::Text(file_format::SectionKind::PRE_CHORUS),
            Plain::Text(file_format::SectionKind::CHORUS),
            Plain::Text(file_format::SectionKind::POST_CHORUS),
            Plain::Text(file_format::SectionKind::BRIDGE),
            Plain::Text(file_format::SectionKind::SOLO),
            Plain::Text(file_format::SectionKind::BREAKDOWN),
            Plain::Text(file_format::SectionKind::BUILD),
            Plain::Text(file_format::SectionKind::DROP),
            Plain::Text(file_format::SectionKind::GROOVE),
            Plain::Text(file_format::SectionKind::INTERLUDE),
            Plain::Text(file_format::SectionKind::THEME),
            Plain::Text(file_format::SectionKind::VARIATION),
            Plain::Text(file_format::SectionKind::DEVELOPMENT),
            Plain::Text(file_format::SectionKind::ENDING),
        ],
        errors::ERR_BAD_SECTION,
    ),
    Setting::whole(
        file_format::SceneSetting::REPEAT,
        1,
        limits::MAX_SCENE_REPEAT,
        errors::ERR_BAD_REPEAT,
    ),
    Setting::checked_in_song(file_format::SceneSetting::SCALE, Check::SceneScaleName),
    Setting {
        name: file_format::SceneSetting::TEMPO,
        described: Described::Checked {
            check: Check::TempoPercent,
            arguments: &[],
            needs_song: false,
            nearest: Some(Nearest::TempoPercent),
        },
    },
    Setting {
        name: file_format::SceneSetting::TEMPO_IN_START,
        described: Described::Checked {
            check: Check::TempoPercent,
            arguments: &[],
            needs_song: false,
            nearest: Some(Nearest::TempoPercent),
        },
    },
    Setting {
        name: file_format::SceneSetting::TEMPO_IN_END,
        described: Described::Checked {
            check: Check::TempoPercent,
            arguments: &[],
            needs_song: false,
            nearest: Some(Nearest::TempoPercent),
        },
    },
    Setting::whole(
        file_format::SceneSetting::TEMPO_IN_OVER,
        limits::MIN_RAMP_BARS,
        limits::MAX_RAMP_BARS,
        errors::ERR_BAD_RAMP_BARS,
    ),
    Setting {
        name: file_format::SceneSetting::TEMPO_OUT_START,
        described: Described::Checked {
            check: Check::TempoPercent,
            arguments: &[],
            needs_song: false,
            nearest: Some(Nearest::TempoPercent),
        },
    },
    Setting {
        name: file_format::SceneSetting::TEMPO_OUT_END,
        described: Described::Checked {
            check: Check::TempoPercent,
            arguments: &[],
            needs_song: false,
            nearest: Some(Nearest::TempoPercent),
        },
    },
    Setting::whole(
        file_format::SceneSetting::TEMPO_OUT_OVER,
        limits::MIN_RAMP_BARS,
        limits::MAX_RAMP_BARS,
        errors::ERR_BAD_RAMP_BARS,
    ),
    Setting::checked(file_format::SceneSetting::RESET_DRAWS, Check::ResetDraws),
    Setting::checked_in_song(file_format::SceneSetting::GROOVE, Check::GrooveChoice),
    Setting::flag(
        file_format::SceneSetting::LAUNCH_TOGETHER,
        errors::ERR_LAUNCH_TOGETHER_NOT_TRUE_OR_FALSE,
    ),
    Setting::checked_in_song(file_format::SceneSetting::CHAINS, Check::ChainNames),
    Setting::whole(
        file_format::TrackSetting::VELOCITY,
        limits::MIN_VELOCITY_PERCENT,
        limits::MAX_VELOCITY_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::VelocitySetting::IN_START,
        limits::MIN_VELOCITY_PERCENT,
        limits::MAX_VELOCITY_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::VelocitySetting::IN_END,
        limits::MIN_VELOCITY_PERCENT,
        limits::MAX_VELOCITY_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::VelocitySetting::IN_OVER,
        limits::MIN_RAMP_BARS,
        limits::MAX_RAMP_BARS,
        errors::ERR_BAD_RAMP_BARS,
    ),
    Setting::whole(
        file_format::VelocitySetting::OUT_START,
        limits::MIN_VELOCITY_PERCENT,
        limits::MAX_VELOCITY_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::VelocitySetting::OUT_END,
        limits::MIN_VELOCITY_PERCENT,
        limits::MAX_VELOCITY_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::VelocitySetting::OUT_OVER,
        limits::MIN_RAMP_BARS,
        limits::MAX_RAMP_BARS,
        errors::ERR_BAD_RAMP_BARS,
    ),
    Setting::whole(
        file_format::SceneSetting::DENSITY_START,
        0,
        limits::MAX_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::SceneSetting::DENSITY_END,
        0,
        limits::MAX_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::checked(file_format::SceneSetting::DENSITY_OVER, Check::TimeLength),
    Setting::choice(
        file_format::SceneSetting::DENSITY_THEN,
        &[
            Plain::Text(file_format::ShapeThen::HOLD),
            Plain::Text(file_format::ShapeThen::REPEAT),
            Plain::Text(file_format::ShapeThen::BOUNCE),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::whole(
        file_format::SceneSetting::ARTICULATE_START,
        limits::MIN_ARTICULATE,
        limits::MAX_ARTICULATE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::SceneSetting::ARTICULATE_END,
        limits::MIN_ARTICULATE,
        limits::MAX_ARTICULATE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::checked(
        file_format::SceneSetting::ARTICULATE_OVER,
        Check::TimeLength,
    ),
    Setting::choice(
        file_format::SceneSetting::ARTICULATE_THEN,
        &[
            Plain::Text(file_format::ShapeThen::HOLD),
            Plain::Text(file_format::ShapeThen::REPEAT),
            Plain::Text(file_format::ShapeThen::BOUNCE),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
];

pub static SETLIST: &[Setting] = &[
    Setting::checked(file_format::SetlistSetting::VERSION, Check::Version),
    Setting::text(file_format::SetlistSetting::TITLE, errors::ERR_NOT_TEXT),
    Setting::text(file_format::SetlistSetting::AUTHOR, errors::ERR_NOT_TEXT),
    Setting::text(
        file_format::SetlistSetting::DESCRIPTION,
        errors::ERR_NOT_TEXT,
    ),
    Setting::text(file_format::SetlistSetting::NOTES, errors::ERR_NOT_TEXT),
    Setting {
        name: file_format::SetlistSetting::STEP_SIZE,
        described: Described::TimeLength {
            most: (4, 1),
            blank_allowed: false,
        },
    },
    Setting::whole(
        file_format::SetlistSetting::DEFAULT_OCTAVE,
        limits::MIN_OCTAVE,
        limits::MAX_OCTAVE,
        errors::ERR_NOTE_BAD_OCTAVE,
    ),
    Setting::whole(
        file_format::SetlistSetting::DEFAULT_DRUM_OCTAVE,
        limits::MIN_OCTAVE,
        limits::MAX_OCTAVE,
        errors::ERR_NOTE_BAD_OCTAVE,
    ),
    Setting::choice(
        file_format::SetlistSetting::OCTAVE_LABELS,
        &[
            Plain::Text(file_format::OctaveLabels::LIVE),
            Plain::Text(file_format::OctaveLabels::LLAMATRON),
        ],
        errors::ERR_SONG_BAD_OCTAVE_LABELS,
    ),
    Setting::choice(
        file_format::SetlistSetting::DEFAULT_FOLLOW_ACTION,
        &[
            Plain::Text(file_format::FollowAction::WITH_SCENE),
            Plain::Text(file_format::FollowAction::NEXT),
            Plain::Text(file_format::FollowAction::OFF),
        ],
        errors::ERR_BAD_DEFAULT_FOLLOW_ACTION,
    ),
    Setting::flag(
        file_format::SetlistSetting::REAL_TIME,
        errors::ERR_REAL_TIME_NOT_TRUE_OR_FALSE,
    ),
    Setting::checked(file_format::SetlistSetting::VISUALIZER, Check::Anything),
    Setting::checked(
        file_format::SetlistSetting::HIDDEN_VISUALIZERS,
        Check::Anything,
    ),
    Setting::checked(
        file_format::SetlistSetting::GENERATOR_ORDER,
        Check::Anything,
    ),
    Setting::flag(
        file_format::SetlistSetting::PROTECTED,
        errors::ERR_PROTECTED_NOT_TRUE_OR_FALSE,
    ),
];

pub static SONG: &[Setting] = &[
    Setting::checked(file_format::SongSetting::TEMPO, Check::Number),
    Setting::checked(
        file_format::SongSetting::TIME_SIGNATURE,
        Check::TimeSignature,
    ),
    Setting {
        name: file_format::SongSetting::ENTRY_SIZE,
        described: Described::TimeLength {
            most: (4, 1),
            blank_allowed: true,
        },
    },
    Setting::checked_in_song(file_format::SongSetting::SCALE, Check::SongScaleName),
    Setting::checked_in_song(file_format::SongSetting::GROOVE, Check::SongGrooveName),
    Setting::checked(file_format::SongSetting::GENRE, Check::Anything),
    Setting::checked(file_format::SongSetting::SUBGENRE, Check::Anything),
    Setting::choice(
        file_format::SongSetting::LIVE_RESPONSIVENESS,
        &[
            Plain::Text(file_format::LiveResponsiveness::NEXT_BAR),
            Plain::Text(file_format::LiveResponsiveness::CLIP_RESTART),
            Plain::Text(file_format::LiveResponsiveness::ASAP),
        ],
        errors::ERR_BAD_LIVE_RESPONSIVENESS,
    ),
    Setting::checked(file_format::SongSetting::VISUALIZER, Check::Anything),
    Setting::checked_in_song(
        file_format::SongSetting::PREVIEW_INSTRUMENT,
        Check::PreviewInstrument,
    ),
    Setting::checked(file_format::SongSetting::WIZARD, Check::WizardChoices),
    Setting::checked(file_format::SongSetting::MIXERS, Check::Mixers),
    Setting::checked(file_format::SongSetting::MASTER, Check::Mixer),
];

pub static TRACK: &[Setting] = &[
    Setting::flag(
        file_format::TrackSetting::DRUM,
        errors::ERR_TRACK_NOT_TRUE_OR_FALSE,
    ),
    Setting::flag(
        file_format::TrackSetting::KIT,
        errors::ERR_TRACK_NOT_TRUE_OR_FALSE,
    ),
    Setting::flag(
        file_format::TrackSetting::MUTE,
        errors::ERR_TRACK_NOT_TRUE_OR_FALSE,
    ),
    Setting::flag(
        file_format::TrackSetting::SOLO,
        errors::ERR_TRACK_NOT_TRUE_OR_FALSE,
    ),
    Setting::whole(
        file_format::TrackSetting::TRANSPOSE,
        -limits::MAX_TRANSPOSE,
        limits::MAX_TRANSPOSE,
        errors::ERR_BAD_TRANSPOSE,
    ),
    Setting::whole(
        file_format::TrackSetting::LOWEST_OCTAVE,
        limits::MIN_OCTAVE,
        limits::MAX_OCTAVE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::TrackSetting::HIGHEST_OCTAVE,
        limits::MIN_OCTAVE,
        limits::MAX_OCTAVE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::checked(file_format::TrackSetting::CC, Check::CcNumbers),
    Setting::checked_in_song(file_format::TrackSetting::GROOVE, Check::GrooveChoice),
    Setting::whole(
        file_format::TrackSetting::DEFAULT_VELOCITY,
        midi::MIN_VELOCITY,
        midi::MAX_VELOCITY,
        errors::ERR_BAD_DEFAULT_VELOCITY,
    ),
    Setting::whole(
        file_format::TrackSetting::ACCENT,
        0,
        midi::MAX_VELOCITY,
        errors::ERR_BAD_ACCENT,
    ),
    Setting::whole(
        file_format::TrackSetting::VELOCITY,
        limits::MIN_VELOCITY_PERCENT,
        limits::MAX_VELOCITY_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::checked_in_song(file_format::TrackSetting::CHAINS, Check::ChainNames),
    Setting::checked(file_format::TrackSetting::BUILT_IN, Check::BuiltIns),
];

pub static ARP_SETTINGS: &[Setting] = &[
    Setting::flag(
        file_format::GENERATOR_ENABLED,
        errors::ERR_GENERATOR_ENABLED_NOT_TRUE_OR_FALSE,
    ),
    Setting::checked(generator_names::STEP, Check::TimeLength),
    Setting::choice(
        generator_names::ORDER,
        &[
            Plain::Text(file_format::ChipDirection::DOWN),
            Plain::Text(file_format::StrumDirection::DOWN_UP),
            Plain::Text(file_format::Direction::RANDOM),
            Plain::Text(file_format::ChipDirection::UP),
            Plain::Text(generator_names::UP_DOWN),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::whole(
        generator_names::OCTAVE_RANGE,
        1,
        limits::MAX_OCTAVE_RANGE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::choice(
        generator_names::OCTAVE_JUMP,
        &[
            Plain::Text(generator_names::AFTER_CHORD),
            Plain::Text(generator_names::AFTER_EACH_NOTE),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting {
        name: generator_names::OFFSETS,
        described: Described::Checked {
            check: Check::ArpOffsets,
            arguments: &[],
            needs_song: false,
            nearest: Some(Nearest::ArpOffsets),
        },
    },
    Setting::choice(
        file_format::GENERATOR_RESTART,
        &[
            Plain::Text(file_format::Restart::EveryClip.word()),
            Plain::Text(file_format::Restart::OnNewScene.word()),
            Plain::Text(file_format::Restart::WholeSong.word()),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
];

pub static CHORDS_SETTINGS: &[Setting] = &[
    Setting::flag(
        file_format::GENERATOR_ENABLED,
        errors::ERR_GENERATOR_ENABLED_NOT_TRUE_OR_FALSE,
    ),
    Setting::choice(
        file_format::PartSetting::MODE,
        &[
            Plain::Text(generator_names::VOICING),
            Plain::Text(generator_names::PROGRESSION),
            Plain::Text(generator_names::FOLLOW_PROGRESSION),
            Plain::Text(generator_names::AUTO_CHORD),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::checked(generator_names::EVERY, Check::TimeLength),
    Setting::checked(generator_names::CHORDS, Check::ProgressionChords),
    Setting {
        name: generator_names::ACCIDENTALS,
        described: Described::Checked {
            check: Check::ProgressionRow,
            arguments: &[
                Plain::List(&[
                    Plain::Text(file_format::Accidental::SHARP),
                    Plain::Text(file_format::Accidental::FLAT),
                ]),
                Plain::Text(generator_names::ACCIDENTALS),
            ],
            needs_song: false,
            nearest: None,
        },
    },
    Setting {
        name: generator_names::INVERSIONS,
        described: Described::Checked {
            check: Check::ProgressionRow,
            arguments: &[
                Plain::List(&[Plain::Whole(1), Plain::Whole(2)]),
                Plain::Text(generator_names::INVERSIONS),
            ],
            needs_song: false,
            nearest: None,
        },
    },
    Setting {
        name: file_format::Section::SCALES,
        described: Described::Checked {
            check: Check::ProgressionRow,
            arguments: &[
                Plain::List(&[
                    Plain::Text(file_format::ScaleKind::ALTERED),
                    Plain::Text(file_format::ScaleKind::AUGMENTED),
                    Plain::Text(file_format::ScaleKind::BEBOP_DOMINANT),
                    Plain::Text(file_format::ScaleKind::BEBOP_MAJOR),
                    Plain::Text(file_format::ScaleKind::BLUES),
                    Plain::Text(file_format::ScaleKind::CHROMATIC),
                    Plain::Text(file_format::ScaleKind::DORIAN),
                    Plain::Text(file_format::ScaleKind::DORIAN_FLAT2),
                    Plain::Text(file_format::ScaleKind::DOUBLE_HARMONIC),
                    Plain::Text(file_format::ScaleKind::EGYPTIAN),
                    Plain::Text(file_format::ScaleKind::ENIGMATIC),
                    Plain::Text(file_format::ScaleKind::HALF_WHOLE_DIMINISHED),
                    Plain::Text(file_format::ScaleKind::HARMONIC_MAJOR),
                    Plain::Text(file_format::ScaleKind::HARMONIC_MINOR),
                    Plain::Text(file_format::ScaleKind::HIRAJOSHI),
                    Plain::Text(file_format::ScaleKind::HUNGARIAN_MAJOR),
                    Plain::Text(file_format::ScaleKind::HUNGARIAN_MINOR),
                    Plain::Text(file_format::ScaleKind::IN_SEN),
                    Plain::Text(file_format::ScaleKind::IWATO),
                    Plain::Text(file_format::ScaleKind::KUMOI),
                    Plain::Text(file_format::ScaleKind::LOCRIAN),
                    Plain::Text(file_format::ScaleKind::LOCRIAN_NATURAL2),
                    Plain::Text(file_format::ScaleKind::LYDIAN),
                    Plain::Text(file_format::ScaleKind::LYDIAN_AUGMENTED),
                    Plain::Text(file_format::ScaleKind::LYDIAN_DOMINANT),
                    Plain::Text(file_format::ScaleKind::MAJOR),
                    Plain::Text(file_format::ScaleKind::MAJOR),
                    Plain::Text(file_format::ScaleKind::MAJOR_BLUES),
                    Plain::Text(file_format::ScaleKind::MAJOR_PENTATONIC),
                    Plain::Text(file_format::ScaleKind::MARWA),
                    Plain::Text(file_format::ScaleKind::MELODIC_MINOR),
                    Plain::Text(file_format::ScaleKind::MINOR),
                    Plain::Text(file_format::ScaleKind::MINOR),
                    Plain::Text(file_format::ScaleKind::MINOR),
                    Plain::Text(file_format::ScaleKind::MINOR_PENTATONIC),
                    Plain::Text(file_format::ScaleKind::MIXOLYDIAN),
                    Plain::Text(file_format::ScaleKind::MIXOLYDIAN_FLAT6),
                    Plain::Text(file_format::ScaleKind::NEAPOLITAN_MAJOR),
                    Plain::Text(file_format::ScaleKind::NEAPOLITAN_MINOR),
                    Plain::Text(file_format::ScaleKind::PERSIAN),
                    Plain::Text(file_format::ScaleKind::PHRYGIAN),
                    Plain::Text(file_format::ScaleKind::PHRYGIAN_DOMINANT),
                    Plain::Text(file_format::ScaleKind::PROMETHEUS),
                    Plain::Text(file_format::ScaleKind::PURVI),
                    Plain::Text(file_format::ScaleKind::RYUKYU),
                    Plain::Text(file_format::ScaleKind::TODI),
                    Plain::Text(file_format::ScaleKind::UKRAINIAN_DORIAN),
                    Plain::Text(file_format::ScaleKind::WHOLE_HALF_DIMINISHED),
                    Plain::Text(file_format::ScaleKind::WHOLE_TONE),
                    Plain::Text(file_format::ScaleKind::YO),
                ]),
                Plain::Text(file_format::Section::SCALES),
            ],
            needs_song: false,
            nearest: None,
        },
    },
    Setting {
        name: generator_names::QUALITIES,
        described: Described::Checked {
            check: Check::ProgressionRow,
            arguments: &[
                Plain::List(&[
                    Plain::Text(file_format::ChordSymbol::MAJOR),
                    Plain::Text(file_format::ChordSymbol::MINOR),
                    Plain::Text(file_format::ChordSymbol::SUS2),
                    Plain::Text(file_format::ChordSymbol::SUS4),
                    Plain::Text(file_format::ChordSymbol::DIMINISHED),
                    Plain::Text(file_format::ChordSymbol::AUGMENTED),
                    Plain::Text(file_format::ChordSymbol::POWER),
                    Plain::Text(file_format::ChordSymbol::MAJOR6),
                    Plain::Text(file_format::ChordSymbol::MINOR6),
                    Plain::Text(file_format::ChordSymbol::DOMINANT7),
                    Plain::Text(file_format::ChordSymbol::MAJOR7),
                    Plain::Text(file_format::ChordSymbol::MINOR7),
                    Plain::Text(file_format::ChordSymbol::MINOR_MAJOR7),
                    Plain::Text(file_format::ChordSymbol::DIMINISHED7),
                    Plain::Text(file_format::ChordSymbol::HALF_DIMINISHED7),
                    Plain::Text(file_format::ChordSymbol::AUGMENTED7),
                    Plain::Text(file_format::ChordSymbol::AUGMENTED_MAJOR7),
                    Plain::Text(file_format::ChordSymbol::DOMINANT7_SUS4),
                    Plain::Text(file_format::ChordSymbol::ADD9),
                    Plain::Text(file_format::ChordSymbol::MINOR_ADD9),
                    Plain::Text(file_format::ChordSymbol::DOMINANT9),
                    Plain::Text(file_format::ChordSymbol::MAJOR9),
                    Plain::Text(file_format::ChordSymbol::MINOR9),
                    Plain::Text(file_format::ChordSymbol::DOMINANT11),
                    Plain::Text(file_format::ChordSymbol::MAJOR11),
                    Plain::Text(file_format::ChordSymbol::MINOR11),
                    Plain::Text(file_format::ChordSymbol::DOMINANT13),
                    Plain::Text(file_format::ChordSymbol::MAJOR13),
                    Plain::Text(file_format::ChordSymbol::MINOR13),
                ]),
                Plain::Text(generator_names::QUALITIES),
            ],
            needs_song: false,
            nearest: None,
        },
    },
    Setting::checked(generator_names::TENSIONS, Check::TensionsRow),
    Setting::text(generator_names::CHORDS_FROM, errors::ERR_NOT_TEXT),
    Setting::choice(
        file_format::Row::CHORD,
        &[
            Plain::Text(generator_names::FROM_SCALE),
            Plain::Text(file_format::Quality::MAJOR),
            Plain::Text(file_format::NamedProgression::MINOR),
            Plain::Text(file_format::Quality::AUGMENTED),
            Plain::Text(file_format::Quality::DIMINISHED),
            Plain::Text(generator_names::POWER),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::flag(
        generator_names::NOTE_ON_TOP,
        errors::ERR_NOTE_ON_TOP_NOT_TRUE_OR_FALSE,
    ),
    Setting::flag(
        generator_names::VOICE_LEADING,
        errors::ERR_VOICE_LEADING_NOT_TRUE_OR_FALSE,
    ),
    Setting::whole(
        file_format::TrackSetting::LOWEST_OCTAVE,
        limits::MIN_OCTAVE,
        limits::MAX_OCTAVE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::TrackSetting::HIGHEST_OCTAVE,
        limits::MIN_OCTAVE,
        limits::MAX_OCTAVE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::flag(
        generator_names::ROOT_IN_BASS,
        errors::ERR_ROOT_IN_BASS_NOT_TRUE_OR_FALSE,
    ),
    Setting::choice(
        file_format::GENERATOR_RESTART,
        &[
            Plain::Text(file_format::Restart::EveryClip.word()),
            Plain::Text(file_format::Restart::OnNewScene.word()),
            Plain::Text(file_format::Restart::WholeSong.word()),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
];

pub static DRIFT_SETTINGS: &[Setting] = &[
    Setting::flag(
        file_format::GENERATOR_ENABLED,
        errors::ERR_GENERATOR_ENABLED_NOT_TRUE_OR_FALSE,
    ),
    Setting::checked(generator_names::EVERY, Check::TimeLength),
    Setting::whole(
        generator_names::STEPS_TO_B,
        1,
        limits::MAX_DRIFT_STEPS,
        errors::ERR_BAD_VALUE,
    ),
    Setting::choice(
        file_format::ClipSlotSetting::DIRECTION,
        &[
            Plain::Text(file_format::DriftDirection::FORWARD),
            Plain::Text(file_format::DriftDirection::LOOP),
            Plain::Text(file_format::DriftDirection::PENDULUM),
            Plain::Text(file_format::DriftDirection::BROWNIAN),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::whole(
        generator_names::A_VELOCITY,
        -midi::MAX_VELOCITY,
        midi::MAX_VELOCITY,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        generator_names::A_PROBABILITY,
        -limits::MAX_PERCENT,
        limits::MAX_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        generator_names::A_DEGREE,
        -limits::MAX_DRIFT_DEGREE,
        limits::MAX_DRIFT_DEGREE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        generator_names::A_DEGREE_RANDOM,
        0,
        limits::MAX_DRIFT_DEGREE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::checked(generator_names::A_SCALE, Check::DriftScaleName),
    Setting::whole(
        generator_names::A_SCALE_PROBABILITY,
        limits::MIN_PROBABILITY,
        limits::MAX_PROBABILITY,
        errors::ERR_BAD_VALUE,
    ),
    Setting::checked(generator_names::A_ROOT, Check::DriftRoot),
    Setting::whole(
        generator_names::A_ROOT_PROBABILITY,
        limits::MIN_PROBABILITY,
        limits::MAX_PROBABILITY,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        generator_names::B_VELOCITY,
        -midi::MAX_VELOCITY,
        midi::MAX_VELOCITY,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        generator_names::B_PROBABILITY,
        -limits::MAX_PERCENT,
        limits::MAX_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        generator_names::B_DEGREE,
        -limits::MAX_DRIFT_DEGREE,
        limits::MAX_DRIFT_DEGREE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        generator_names::B_DEGREE_RANDOM,
        0,
        limits::MAX_DRIFT_DEGREE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::checked(generator_names::B_SCALE, Check::DriftScaleName),
    Setting::whole(
        generator_names::B_SCALE_PROBABILITY,
        limits::MIN_PROBABILITY,
        limits::MAX_PROBABILITY,
        errors::ERR_BAD_VALUE,
    ),
    Setting::checked(generator_names::B_ROOT, Check::DriftRoot),
    Setting::whole(
        generator_names::B_ROOT_PROBABILITY,
        limits::MIN_PROBABILITY,
        limits::MAX_PROBABILITY,
        errors::ERR_BAD_VALUE,
    ),
    Setting::choice(
        file_format::GENERATOR_RESTART,
        &[
            Plain::Text(file_format::Restart::EveryClip.word()),
            Plain::Text(file_format::Restart::OnNewScene.word()),
            Plain::Text(file_format::Restart::WholeSong.word()),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
];

/// Every style an Accompaniment in keys/band mode plays, in the order of their words.
pub static ACCOMPANIMENT_STYLES: [Plain; 17] = [
    Plain::Text(AccompanimentStyle::AlbertiBass.word()),
    Plain::Text(AccompanimentStyle::ArpeggioDown.word()),
    Plain::Text(AccompanimentStyle::ArpeggioUp.word()),
    Plain::Text(AccompanimentStyle::ArpeggioUpAndDown.word()),
    Plain::Text(AccompanimentStyle::BalladQuarterChords.word()),
    Plain::Text(AccompanimentStyle::BlockChords.word()),
    Plain::Text(AccompanimentStyle::BoomChick.word()),
    Plain::Text(AccompanimentStyle::HammeredEighths.word()),
    Plain::Text(AccompanimentStyle::OctaveBass.word()),
    Plain::Text(AccompanimentStyle::OomPah.word()),
    Plain::Text(AccompanimentStyle::Ostinato.word()),
    Plain::Text(AccompanimentStyle::PumpingEighths.word()),
    Plain::Text(AccompanimentStyle::RockingBrokenChord.word()),
    Plain::Text(AccompanimentStyle::ShellVoicing.word()),
    Plain::Text(AccompanimentStyle::Stride.word()),
    Plain::Text(AccompanimentStyle::TwoFeel.word()),
    Plain::Text(AccompanimentStyle::WalkingBass.word()),
];

pub static ACCOMPANIMENT_SETTINGS: &[Setting] = &[
    Setting::flag(
        file_format::GENERATOR_ENABLED,
        errors::ERR_GENERATOR_ENABLED_NOT_TRUE_OR_FALSE,
    ),
    Setting::choice(
        file_format::AccompanimentSetting::MODE,
        &[
            Plain::Text(generator_names::GUITAR),
            Plain::Text(generator_names::KEYS_BAND),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::choice(
        file_format::AccompanimentSetting::GUITAR_MODE,
        &[
            Plain::Text(generator_names::GUITAR),
            Plain::Text(generator_names::STRUM),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::choice(
        file_format::AccompanimentSetting::STYLE,
        &ACCOMPANIMENT_STYLES,
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::text(generator_names::CHORDS_FROM, errors::ERR_NOT_TEXT),
    Setting::choice(
        file_format::AccompanimentSetting::DIRECTION,
        &[
            Plain::Text(file_format::StrumDirection::BY_THE_BEAT),
            Plain::Text(file_format::StrumDirection::DOWN),
            Plain::Text(file_format::StrumDirection::UP),
            Plain::Text(file_format::StrumDirection::DOWN_UP),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::flag(
        file_format::AccompanimentSetting::SHAPE,
        errors::ERR_SHAPE_NOT_TRUE_OR_FALSE,
    ),
    Setting::choice(
        file_format::AccompanimentSetting::TUNING,
        &[
            Plain::Text(file_format::Tuning::STANDARD),
            Plain::Text(file_format::Tuning::DROP_D),
            Plain::Text(file_format::Tuning::OPEN_G),
            Plain::Text(file_format::Tuning::OPEN_D),
            Plain::Text(file_format::Tuning::DADGAD),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::whole(
        file_format::AccompanimentSetting::POSITION,
        0,
        limits::MAX_FRET,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::AccompanimentSetting::CAPO,
        0,
        limits::MAX_FRET,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::AccompanimentSetting::STRINGS,
        limits::MIN_GUITAR_STRINGS,
        limits::MAX_GUITAR_STRINGS,
        errors::ERR_BAD_VALUE,
    ),
    Setting::choice(
        file_format::AccompanimentSetting::SINGLE_NOTES,
        &[
            Plain::Text(file_format::SingleNotes::LEAVE),
            Plain::Text(file_format::SingleNotes::POWER_CHORD),
            Plain::Text(file_format::SingleNotes::SCALE_CHORD),
            Plain::Text(file_format::SingleNotes::OCTAVE),
            Plain::Text(file_format::SingleNotes::THIRD_ABOVE),
            Plain::Text(file_format::SingleNotes::DOUBLE_STOP),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::choice(
        file_format::AccompanimentSetting::COLOR,
        &[
            Plain::Text(file_format::ChordColor::AS_WRITTEN),
            Plain::Text(file_format::ChordColor::ADD_9),
            Plain::Text(file_format::ChordColor::SUS_2),
            Plain::Text(file_format::ChordColor::SUS_4),
            Plain::Text(file_format::ChordColor::NO_THIRD),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::flag(
        file_format::AccompanimentSetting::STROKES,
        errors::ERR_STROKES_NOT_TRUE_OR_FALSE,
    ),
    Setting::checked(file_format::AccompanimentSetting::BAR, Check::GuitarBar),
    Setting::checked(
        file_format::AccompanimentSetting::ACCENTS,
        Check::GuitarAccents,
    ),
    Setting::checked(file_format::AccompanimentSetting::CELL, Check::TimeLength),
    Setting::flag(
        file_format::AccompanimentSetting::LET_RING,
        errors::ERR_LET_RING_NOT_TRUE_OR_FALSE,
    ),
    Setting::whole(
        file_format::AccompanimentSetting::SPREAD,
        0,
        limits::MAX_STRUM_SPREAD,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::AccompanimentSetting::FADE,
        0,
        limits::MAX_STRUM_FADE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::AccompanimentSetting::LOOSE_TIMING,
        0,
        limits::MAX_LOOSE_TIMING,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::AccompanimentSetting::UPSTROKE,
        0,
        limits::MAX_GUITAR_STRINGS,
        errors::ERR_BAD_VALUE,
    ),
    Setting::choice(
        file_format::AccompanimentSetting::APPROACH,
        &[
            Plain::Text(file_format::Approach::OFF),
            Plain::Text(file_format::Approach::FROM_BELOW),
            Plain::Text(file_format::Approach::FROM_ABOVE),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::choice(
        file_format::AccompanimentSetting::RESTART,
        &[
            Plain::Text(file_format::Restart::EveryClip.word()),
            Plain::Text(file_format::Restart::OnNewScene.word()),
            Plain::Text(file_format::Restart::WholeSong.word()),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
];

pub static HOCKET_SETTINGS: &[Setting] = &[
    Setting::flag(
        file_format::GENERATOR_ENABLED,
        errors::ERR_GENERATOR_ENABLED_NOT_TRUE_OR_FALSE,
    ),
    Setting::text(file_format::MatrixSetting::SOURCE, errors::ERR_NOT_TEXT),
    Setting::choice(
        file_format::GENERATOR_RESTART,
        &[
            Plain::Text(file_format::Restart::EveryClip.word()),
            Plain::Text(file_format::Restart::OnNewScene.word()),
            Plain::Text(file_format::Restart::WholeSong.word()),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
];

pub static MUSICIAN_SETTINGS: &[Setting] = &[
    Setting::flag(
        file_format::GENERATOR_ENABLED,
        errors::ERR_GENERATOR_ENABLED_NOT_TRUE_OR_FALSE,
    ),
    Setting::choice(
        file_format::TrackSetting::INSTRUMENT,
        &[
            Plain::Text(generator_names::RHYTHM_GUITARIST),
            Plain::Text(generator_names::BASSIST),
            Plain::Text(generator_names::DRUMMER),
            Plain::Text(generator_names::BACKING_PIANO),
            Plain::Text(generator_names::BACKING_ORGAN),
            Plain::Text(generator_names::BACKING_SYNTH),
            Plain::Text(generator_names::LEAD_GUITARIST),
            Plain::Text(generator_names::LEAD_ORGAN),
            Plain::Text(generator_names::LEAD_PIANO),
            Plain::Text(generator_names::LEAD_SYNTH),
            Plain::Text(generator_names::ANSWERING_PLAYER),
            Plain::Text(generator_names::BACKUP_SINGERS),
            Plain::Text(generator_names::HORN_SECTION),
            Plain::Text(generator_names::STRING_SECTION),
            Plain::Text(generator_names::PERCUSSIONIST),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::text(generator_names::CHORDS_FROM, errors::ERR_NOT_TEXT),
    Setting::text(generator_names::TUNE_FROM, errors::ERR_NOT_TEXT),
    Setting::choice(
        generator_names::ACTIVITY,
        &[
            Plain::Text(generator_names::SPARSE),
            Plain::Text(generator_names::LIGHT),
            Plain::Text(generator_names::AS_WRITTEN),
            Plain::Text(generator_names::BUSY),
            Plain::Text(generator_names::VERY_BUSY),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::whole(
        generator_names::LOUDNESS,
        -limits::MAX_LOUDNESS,
        limits::MAX_LOUDNESS,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        generator_names::LOOSENESS,
        0,
        limits::MAX_LOOSENESS,
        errors::ERR_BAD_VALUE,
    ),
    Setting::choice(
        generator_names::GIVES_WAY,
        &[
            Plain::Text(generator_names::NONE),
            Plain::Text(generator_names::SOME),
            Plain::Text(generator_names::OFTEN),
            Plain::Text(generator_names::PLAYS_IN_THE_GAPS),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::choice(
        file_format::AccompanimentSetting::ACCENTS,
        &[
            Plain::Text(file_format::MatrixSource::NONE),
            Plain::Text(generator_names::DOWNBEAT),
            Plain::Text(file_format::ReadyBar::BACKBEAT),
            Plain::Text(generator_names::OFFBEATS),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::choice(
        file_format::SetlistSetting::NOTES,
        &[
            Plain::Text(generator_names::AS_WRITTEN),
            Plain::Text(generator_names::HELD),
            Plain::Text(generator_names::SHORT),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::choice(
        spec::RANGE,
        &[
            Plain::Text(generator_names::LOW),
            Plain::Text(generator_names::AS_WRITTEN),
            Plain::Text(generator_names::HIGH),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::checked(generator_names::BY_SECTION, Check::MusicianBySection),
];

pub static PHRASING_SETTINGS: &[Setting] = &[
    Setting::flag(
        file_format::GENERATOR_ENABLED,
        errors::ERR_GENERATOR_ENABLED_NOT_TRUE_OR_FALSE,
    ),
    Setting::choice(
        generator_names::LINE_BARS,
        &[Plain::Whole(1), Plain::Whole(2), Plain::Whole(4)],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::choice(
        generator_names::BREATH,
        &[
            Plain::Text(generator_names::NONE),
            Plain::Text(generator_names::QUICK),
            Plain::Text(generator_names::DEEP),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::choice(
        generator_names::RISE_AND_FALL,
        &[
            Plain::Text(generator_names::NONE),
            Plain::Text(generator_names::A_LITTLE),
            Plain::Text(generator_names::A_LOT),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::choice(
        file_format::SetlistSetting::NOTES,
        &[
            Plain::Text(generator_names::CHOPPY),
            Plain::Text(generator_names::AS_WRITTEN),
            Plain::Text(generator_names::FLOWING),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
];

pub static SHAPES_SETTINGS: &[Setting] = &[
    Setting::flag(
        file_format::GENERATOR_ENABLED,
        errors::ERR_GENERATOR_ENABLED_NOT_TRUE_OR_FALSE,
    ),
    Setting::whole(
        file_format::SceneSetting::DENSITY_START,
        0,
        limits::MAX_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::SceneSetting::DENSITY_END,
        0,
        limits::MAX_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::checked(file_format::SceneSetting::DENSITY_OVER, Check::TimeLength),
    Setting::choice(
        file_format::SceneSetting::DENSITY_THEN,
        &[
            Plain::Text(file_format::ShapeThen::HOLD),
            Plain::Text(file_format::ShapeThen::REPEAT),
            Plain::Text(file_format::ShapeThen::BOUNCE),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::whole(
        generator_names::SWELL_START,
        limits::MIN_VELOCITY_PERCENT,
        limits::MAX_VELOCITY_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        generator_names::SWELL_END,
        limits::MIN_VELOCITY_PERCENT,
        limits::MAX_VELOCITY_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::checked(generator_names::SWELL_OVER, Check::TimeLength),
    Setting::choice(
        generator_names::SWELL_THEN,
        &[
            Plain::Text(file_format::ShapeThen::HOLD),
            Plain::Text(file_format::ShapeThen::REPEAT),
            Plain::Text(file_format::ShapeThen::BOUNCE),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::whole(
        file_format::SceneSetting::ARTICULATE_START,
        limits::MIN_ARTICULATE,
        limits::MAX_ARTICULATE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::SceneSetting::ARTICULATE_END,
        limits::MIN_ARTICULATE,
        limits::MAX_ARTICULATE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::checked(
        file_format::SceneSetting::ARTICULATE_OVER,
        Check::TimeLength,
    ),
    Setting::choice(
        file_format::SceneSetting::ARTICULATE_THEN,
        &[
            Plain::Text(file_format::ShapeThen::HOLD),
            Plain::Text(file_format::ShapeThen::REPEAT),
            Plain::Text(file_format::ShapeThen::BOUNCE),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::whole(
        generator_names::SWELL_ACCENT,
        0,
        limits::MAX_SWELL_ACCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::choice(
        file_format::GENERATOR_RESTART,
        &[
            Plain::Text(file_format::Restart::EveryClip.word()),
            Plain::Text(file_format::Restart::OnNewScene.word()),
            Plain::Text(file_format::Restart::WholeSong.word()),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
];

pub static TIMING_SETTINGS: &[Setting] = &[
    Setting::flag(
        file_format::GENERATOR_ENABLED,
        errors::ERR_GENERATOR_ENABLED_NOT_TRUE_OR_FALSE,
    ),
    Setting::checked(generator_names::RUSH_STEPS, Check::StepRow),
    Setting::checked(generator_names::RUSH_STEP, Check::TimeLength),
    Setting::whole(
        generator_names::RUSH_AMOUNT,
        0,
        limits::MAX_TIMING_AMOUNT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::checked(generator_names::DRAG_STEPS, Check::StepRow),
    Setting::checked(generator_names::DRAG_STEP, Check::TimeLength),
    Setting::whole(
        generator_names::DRAG_AMOUNT,
        0,
        limits::MAX_TIMING_AMOUNT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::checked(generator_names::SHORTEN_STEPS, Check::StepRow),
    Setting::checked(generator_names::SHORTEN_STEP, Check::TimeLength),
    Setting::whole(
        generator_names::SHORTEN_AMOUNT,
        limits::MIN_SHORTEN,
        limits::MAX_SHORTEN,
        errors::ERR_BAD_VALUE,
    ),
    Setting::checked(generator_names::GLIDE_STEPS, Check::StepRow),
    Setting::checked(generator_names::GLIDE_STEP, Check::TimeLength),
    Setting::checked(generator_names::GLIDE_AMOUNT, Check::Glide),
    Setting::choice(
        file_format::GENERATOR_RESTART,
        &[
            Plain::Text(file_format::Restart::EveryClip.word()),
            Plain::Text(file_format::Restart::OnNewScene.word()),
            Plain::Text(file_format::Restart::WholeSong.word()),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
];
