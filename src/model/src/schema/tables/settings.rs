// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What every setting of the set file may hold: a table an object, a line a setting, with how its value is checked
//! and what is said of a wrong one.

use llamatron_midi::{MAX_CHANNEL, MAX_VELOCITY, MIN_CHANNEL, MIN_VELOCITY};
use llamatron_music_theory::constants::scales;
use llamatron_strings::errors;

use crate::file::constants::file_format;
use crate::file::constants::file_format::AccompanimentStyle;
use crate::objects::clip::constants::morph_styles;
use crate::objects::generators::constants::generators;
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
        let described =
            Described::WholeNumber { lowest: Some(lowest), highest: Some(highest), error };
        Setting { name, described }
    }

    /// A setting that is one of its choices and is left out of the file where nothing is chosen, with what is said
    /// of any other value.
    pub const fn choice(
        name: &'static str,
        choices: &'static [Plain],
        error: &'static str,
    ) -> Setting {
        let described = Described::Choice { choices, default: None, error };
        Setting { name, described }
    }

    /// A setting held to a check of its own, which needs nothing of the song.
    pub const fn checked(name: &'static str, check: Check) -> Setting {
        let described =
            Described::Checked { check, arguments: &[], needs_song: false, nearest: None };
        Setting { name, described }
    }

    /// A setting held to a check of its own that reads the song, such as a name that must be one of its tracks.
    pub const fn checked_in_song(name: &'static str, check: Check) -> Setting {
        let described =
            Described::Checked { check, arguments: &[], needs_song: true, nearest: None };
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
    KitVoices,
}

pub static CHAIN: &[Setting] = &[];

pub static CLIP_SLOT: &[Setting] = &[
    Setting::checked(file_format::ClipSlotWords::NAME, Check::Name),
    Setting::checked_in_song(file_format::ClipSlotWords::PATTERNS, Check::PatternNames),
    Setting::checked_in_song(file_format::ClipSlotWords::CHAINS, Check::ChainNames),
    Setting::flag(file_format::ClipSlotWords::LOOP, errors::ERR_LOOP_NOT_TRUE_OR_FALSE),
    Setting {
        name: file_format::ClipSlotWords::PATTERN_ORDER,
        described: Described::Choice {
            choices: &[
                Plain::Text(file_format::PatternOrderWords::FORWARD),
                Plain::Text(file_format::PatternOrderWords::REVERSE_A),
                Plain::Text(file_format::PatternOrderWords::REVERSE_B),
                Plain::Text(file_format::PatternOrderWords::ALTERNATE),
                Plain::Text(file_format::PatternOrderWords::PENDULUM),
                Plain::Text(file_format::PatternOrderWords::RANDOM),
                Plain::Text(file_format::PatternOrderWords::FIRST_THEN_RANDOM),
            ],
            default: Some(Plain::Text(file_format::PatternOrderWords::FORWARD)),
            error: errors::ERR_BAD_PATTERN_ORDER,
        },
    },
    Setting::whole(
        file_format::ClipSlotWords::REPEAT,
        1,
        limits::MAX_CLIP_REPEAT,
        errors::ERR_BAD_REPEAT,
    ),
    Setting::choice(
        file_format::ClipSlotWords::DIRECTION,
        &[
            Plain::Text(file_format::StepDirectionWords::FORWARD),
            Plain::Text(file_format::StepDirectionWords::REVERSE_A),
            Plain::Text(file_format::StepDirectionWords::REVERSE_B),
            Plain::Text(file_format::StepDirectionWords::ALTERNATE),
            Plain::Text(file_format::StepDirectionWords::PENDULUM),
            Plain::Text(file_format::StepDirectionWords::RANDOM),
            Plain::Text(file_format::StepDirectionWords::BROWNIAN),
            Plain::Text(file_format::StepDirectionWords::EITHERWAY),
        ],
        errors::ERR_BAD_DIRECTION,
    ),
    Setting::checked_in_song(file_format::ClipSlotWords::MORPH_TO, Check::PatternName),
    Setting {
        name: file_format::ClipSlotWords::MORPH_STYLE,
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
    Setting::checked_in_song(file_format::ClipSlotWords::GRAB_TRACK, Check::GrabTrackName),
    Setting::choice(
        file_format::ClipSlotWords::FOLLOW_ACTION,
        &[
            Plain::Text(file_format::FollowActionWords::WITH_SCENE),
            Plain::Text(file_format::FollowActionWords::NEXT),
            Plain::Text(file_format::FollowActionWords::OFF),
        ],
        errors::ERR_BAD_FOLLOW_ACTION,
    ),
    Setting::checked_in_song(file_format::ClipSlotWords::SCALE, Check::ClipScaleName),
    Setting::whole(
        file_format::TrackWords::VELOCITY,
        limits::MIN_VELOCITY_PERCENT,
        limits::MAX_VELOCITY_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::VelocityWords::IN_START,
        limits::MIN_VELOCITY_PERCENT,
        limits::MAX_VELOCITY_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::VelocityWords::IN_END,
        limits::MIN_VELOCITY_PERCENT,
        limits::MAX_VELOCITY_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::VelocityWords::IN_OVER,
        limits::MIN_RAMP_BARS,
        limits::MAX_RAMP_BARS,
        errors::ERR_BAD_RAMP_BARS,
    ),
    Setting::whole(
        file_format::VelocityWords::OUT_START,
        limits::MIN_VELOCITY_PERCENT,
        limits::MAX_VELOCITY_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::VelocityWords::OUT_END,
        limits::MIN_VELOCITY_PERCENT,
        limits::MAX_VELOCITY_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::VelocityWords::OUT_OVER,
        limits::MIN_RAMP_BARS,
        limits::MAX_RAMP_BARS,
        errors::ERR_BAD_RAMP_BARS,
    ),
    Setting::whole(
        file_format::ClipSlotWords::DENSITY_START,
        0,
        limits::MAX_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::ClipSlotWords::DENSITY_END,
        0,
        limits::MAX_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::checked(file_format::ClipSlotWords::DENSITY_OVER, Check::TimeLength),
    Setting::choice(
        file_format::ClipSlotWords::DENSITY_THEN,
        &[
            Plain::Text(file_format::ShapeThen::HOLD),
            Plain::Text(file_format::ShapeThen::REPEAT),
            Plain::Text(file_format::ShapeThen::BOUNCE),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::whole(
        file_format::ClipSlotWords::ARTICULATE_START,
        limits::MIN_ARTICULATE,
        limits::MAX_ARTICULATE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::ClipSlotWords::ARTICULATE_END,
        limits::MIN_ARTICULATE,
        limits::MAX_ARTICULATE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::checked(file_format::ClipSlotWords::ARTICULATE_OVER, Check::TimeLength),
    Setting::choice(
        file_format::ClipSlotWords::ARTICULATE_THEN,
        &[
            Plain::Text(file_format::ShapeThen::HOLD),
            Plain::Text(file_format::ShapeThen::REPEAT),
            Plain::Text(file_format::ShapeThen::BOUNCE),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::checked(file_format::ClipSlotWords::BUILT_IN, Check::BuiltIns),
    Setting::checked(file_format::ClipSlotWords::RESET_DRAWS, Check::ResetDraws),
];

pub static DRAW: &[Setting] = &[
    Setting::choice(
        file_format::DrawWords::DIRECTION,
        &[
            Plain::Text(file_format::StepDirectionWords::FORWARD),
            Plain::Text(file_format::StepDirectionWords::REVERSE_A),
            Plain::Text(file_format::StepDirectionWords::REVERSE_B),
            Plain::Text(file_format::StepDirectionWords::ALTERNATE),
            Plain::Text(file_format::StepDirectionWords::PENDULUM),
            Plain::Text(file_format::StepDirectionWords::RANDOM),
            Plain::Text(file_format::StepDirectionWords::BROWNIAN),
            Plain::Text(file_format::StepDirectionWords::EITHERWAY),
            Plain::Text(file_format::DrawDirection::SERIAL),
            Plain::Text(file_format::DrawDirection::ANY),
        ],
        errors::ERR_BAD_DRAW_DIRECTION,
    ),
    Setting::checked(file_format::DrawWords::SLOTS, Check::DrawSlots),
    Setting::whole(
        file_format::DrawWords::VALUE_MIN,
        limits::MIN_DRAW_VALUE,
        limits::MAX_DRAW_VALUE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::DrawWords::VALUE_MAX,
        limits::MIN_DRAW_VALUE,
        limits::MAX_DRAW_VALUE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::flag(
        file_format::DrawWords::CONDITIONS_REDRAW,
        errors::ERR_DRAW_CONDITIONS_REDRAW_NOT_TRUE_OR_FALSE,
    ),
];

pub static GROOVE: &[Setting] = &[
    Setting {
        name: file_format::GrooveWords::CELLS,
        described: Described::Checked {
            check: Check::GrooveCells,
            arguments: &[],
            needs_song: false,
            nearest: Some(Nearest::GrooveCells),
        },
    },
    Setting {
        name: file_format::GrooveWords::CELL_LENGTH,
        described: Described::TimeLength { most: (1, 1), blank_allowed: false },
    },
];

pub static INSTRUMENT: &[Setting] = &[
    Setting::text(file_format::InstrumentWords::DEVICE, errors::ERR_DEVICE_NOT_TEXT),
    Setting::whole(
        file_format::InstrumentWords::CHANNEL,
        MIN_CHANNEL,
        MAX_CHANNEL,
        errors::ERR_BAD_CHANNEL,
    ),
    Setting::whole(
        file_format::InstrumentWords::GM_SOUND,
        limits::MIN_GM_SOUND,
        limits::MAX_GM_SOUND,
        errors::ERR_BAD_GM_SOUND,
    ),
    Setting::whole(
        file_format::InstrumentWords::PAN,
        limits::MIN_PAN,
        limits::MAX_PAN,
        errors::ERR_BAD_PAN,
    ),
    Setting::whole(
        file_format::InstrumentWords::MIXER,
        limits::FIRST_SUBMIXER,
        limits::SUBMIXERS,
        errors::ERR_BAD_MIXER,
    ),
    Setting::flag(file_format::InstrumentWords::GLIDES, errors::ERR_GLIDES_NOT_TRUE_OR_FALSE),
    Setting::checked(file_format::InstrumentWords::KEYSWITCHES, Check::Keyswitches),
    Setting::whole(
        file_format::InstrumentWords::KEYSWITCH_LEAD,
        limits::MIN_KEYSWITCH_LEAD,
        limits::MAX_KEYSWITCH_LEAD,
        errors::ERR_BAD_KEYSWITCH_LEAD,
    ),
    Setting::whole(
        file_format::InstrumentWords::DEFAULT_VELOCITY,
        MIN_VELOCITY,
        MAX_VELOCITY,
        errors::ERR_BAD_DEFAULT_VELOCITY,
    ),
    Setting::whole(file_format::InstrumentWords::ACCENT, 0, MAX_VELOCITY, errors::ERR_BAD_ACCENT),
    Setting::whole(
        file_format::InstrumentWords::VELOCITY,
        limits::MIN_VELOCITY_PERCENT,
        limits::MAX_VELOCITY_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::choice(
        file_format::InstrumentWords::KIND,
        &[
            Plain::Text(file_format::InstrumentKind::OFF),
            Plain::Text(file_format::InstrumentKind::MIDI),
            Plain::Text(file_format::InstrumentKind::BUILT_IN),
            Plain::Text(file_format::InstrumentKind::OTHER_TRACK),
        ],
        errors::ERR_BAD_INSTRUMENT_KIND,
    ),
    Setting::text(file_format::InstrumentWords::TRACK, errors::ERR_NOT_TEXT),
    Setting::whole(
        file_format::InstrumentWords::LATENCY,
        limits::MIN_INSTRUMENT_LATENCY,
        limits::MAX_INSTRUMENT_LATENCY,
        errors::ERR_BAD_LATENCY,
    ),
    Setting {
        name: file_format::InstrumentWords::SOUND,
        described: Described::Checked {
            check: Check::Sound,
            arguments: &[],
            needs_song: false,
            nearest: Some(Nearest::KitVoices),
        },
    },
    Setting::checked(file_format::InstrumentWords::PREVIEW, Check::InstrumentPreview),
    Setting::checked(file_format::InstrumentWords::PREVIEW_SCALE, Check::InstrumentPreview),
    Setting::choice(
        file_format::InstrumentWords::ROLE,
        &[
            Plain::Text(file_format::InstrumentRole::NORMAL),
            Plain::Text(file_format::InstrumentRole::PERCUSSION),
        ],
        errors::ERR_BAD_INSTRUMENT_ROLE,
    ),
];

pub static NAMED_SCALE: &[Setting] = &[
    Setting::checked(file_format::ScaleWords::ROOT, Check::ScaleRoot),
    Setting::checked(file_format::ScaleWords::TYPE, Check::ScaleKind),
];

pub static PATTERN: &[Setting] = &[
    Setting {
        name: file_format::PatternWords::STEP_SIZE,
        described: Described::TimeLength { most: (4, 1), blank_allowed: false },
    },
    Setting::checked(file_format::PatternWords::TIME_SIGNATURE, Check::TimeSignature),
    Setting {
        name: file_format::PatternWords::ENTRY_SIZE,
        described: Described::TimeLength { most: (4, 1), blank_allowed: false },
    },
    Setting::flag(file_format::PatternWords::DRUM, errors::ERR_DRUM_NOT_TRUE_OR_FALSE),
    Setting::flag(file_format::PatternWords::KIT, errors::ERR_KIT_NOT_TRUE_OR_FALSE),
    Setting::choice(
        file_format::PatternWords::DIRECTION,
        &[
            Plain::Text(file_format::StepDirectionWords::FORWARD),
            Plain::Text(file_format::StepDirectionWords::REVERSE_A),
            Plain::Text(file_format::StepDirectionWords::REVERSE_B),
            Plain::Text(file_format::StepDirectionWords::ALTERNATE),
            Plain::Text(file_format::StepDirectionWords::PENDULUM),
            Plain::Text(file_format::StepDirectionWords::RANDOM),
            Plain::Text(file_format::StepDirectionWords::BROWNIAN),
            Plain::Text(file_format::StepDirectionWords::EITHERWAY),
        ],
        errors::ERR_BAD_DIRECTION,
    ),
    Setting::text(file_format::PatternWords::GROUP, errors::ERR_NOT_TEXT),
    Setting::whole(
        file_format::PatternWords::SCALE_LENGTH,
        limits::MIN_SCALE_LENGTH,
        limits::MAX_SCALE_LENGTH,
        errors::ERR_BAD_VALUE,
    ),
];

/// The description of a plain text setting, for a key whose own description is not found.
pub static TEXT_DESCRIBED: Described = Described::Text { error: errors::ERR_NOT_TEXT };

pub static SETLIST: &[Setting] = &[
    Setting::checked(file_format::SetlistWords::VERSION, Check::Version),
    Setting::text(file_format::SetlistWords::TITLE, errors::ERR_NOT_TEXT),
    Setting::text(file_format::SetlistWords::AUTHOR, errors::ERR_NOT_TEXT),
    Setting::text(file_format::SetlistWords::DESCRIPTION, errors::ERR_NOT_TEXT),
    Setting::text(file_format::SetlistWords::NOTES, errors::ERR_NOT_TEXT),
    Setting {
        name: file_format::SetlistWords::STEP_SIZE,
        described: Described::TimeLength { most: (4, 1), blank_allowed: false },
    },
    Setting::whole(
        file_format::SetlistWords::DEFAULT_OCTAVE,
        limits::MIN_OCTAVE,
        limits::MAX_OCTAVE,
        errors::ERR_NOTE_BAD_OCTAVE,
    ),
    Setting::whole(
        file_format::SetlistWords::DEFAULT_DRUM_OCTAVE,
        limits::MIN_OCTAVE,
        limits::MAX_OCTAVE,
        errors::ERR_NOTE_BAD_OCTAVE,
    ),
    Setting::choice(
        file_format::SetlistWords::OCTAVE_LABELS,
        &[
            Plain::Text(file_format::OctaveLabelsWords::LIVE),
            Plain::Text(file_format::OctaveLabelsWords::LLAMATRON),
        ],
        errors::ERR_SONG_BAD_OCTAVE_LABELS,
    ),
    Setting::choice(
        file_format::SetlistWords::DEFAULT_FOLLOW_ACTION,
        &[
            Plain::Text(file_format::FollowActionWords::WITH_SCENE),
            Plain::Text(file_format::FollowActionWords::NEXT),
            Plain::Text(file_format::FollowActionWords::OFF),
        ],
        errors::ERR_BAD_DEFAULT_FOLLOW_ACTION,
    ),
    Setting::flag(file_format::SetlistWords::REAL_TIME, errors::ERR_REAL_TIME_NOT_TRUE_OR_FALSE),
    Setting::checked(file_format::SetlistWords::VISUALIZER, Check::Anything),
    Setting::checked(file_format::SetlistWords::HIDDEN_VISUALIZERS, Check::Anything),
    Setting::checked(file_format::SetlistWords::GENERATOR_ORDER, Check::Anything),
    Setting::flag(file_format::SetlistWords::PROTECTED, errors::ERR_PROTECTED_NOT_TRUE_OR_FALSE),
];

pub static SONG: &[Setting] = &[
    Setting::checked(file_format::SongWords::TEMPO, Check::Number),
    Setting::checked(file_format::SongWords::TIME_SIGNATURE, Check::TimeSignature),
    Setting {
        name: file_format::SongWords::ENTRY_SIZE,
        described: Described::TimeLength { most: (4, 1), blank_allowed: true },
    },
    Setting::checked_in_song(file_format::SongWords::SCALE, Check::SongScaleName),
    Setting::checked_in_song(file_format::SongWords::GROOVE, Check::SongGrooveName),
    Setting::checked(file_format::SongWords::GENRE, Check::Anything),
    Setting::checked(file_format::SongWords::SUBGENRE, Check::Anything),
    Setting::choice(
        file_format::SongWords::LIVE_RESPONSIVENESS,
        &[
            Plain::Text(file_format::LiveResponsivenessWords::NEXT_BAR),
            Plain::Text(file_format::LiveResponsivenessWords::CLIP_RESTART),
            Plain::Text(file_format::LiveResponsivenessWords::ASAP),
        ],
        errors::ERR_BAD_LIVE_RESPONSIVENESS,
    ),
    Setting::checked(file_format::SongWords::VISUALIZER, Check::Anything),
    Setting::checked_in_song(file_format::SongWords::PREVIEW_INSTRUMENT, Check::PreviewInstrument),
    Setting::checked(file_format::SongWords::WIZARD, Check::WizardChoices),
    Setting::checked(file_format::SongWords::MIXERS, Check::Mixers),
    Setting::checked(file_format::SongWords::MASTER, Check::Mixer),
];

pub static TRACK: &[Setting] = &[
    Setting::flag(file_format::TrackWords::DRUM, errors::ERR_TRACK_NOT_TRUE_OR_FALSE),
    Setting::flag(file_format::TrackWords::KIT, errors::ERR_TRACK_NOT_TRUE_OR_FALSE),
    Setting::flag(file_format::TrackWords::MUTE, errors::ERR_TRACK_NOT_TRUE_OR_FALSE),
    Setting::flag(file_format::TrackWords::SOLO, errors::ERR_TRACK_NOT_TRUE_OR_FALSE),
    Setting::whole(
        file_format::TrackWords::TRANSPOSE,
        -limits::MAX_TRANSPOSE,
        limits::MAX_TRANSPOSE,
        errors::ERR_BAD_TRANSPOSE,
    ),
    Setting::whole(
        file_format::TrackWords::LOWEST_OCTAVE,
        limits::MIN_OCTAVE,
        limits::MAX_OCTAVE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::TrackWords::HIGHEST_OCTAVE,
        limits::MIN_OCTAVE,
        limits::MAX_OCTAVE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::checked(file_format::TrackWords::CC, Check::CcNumbers),
    Setting::checked_in_song(file_format::TrackWords::GROOVE, Check::GrooveChoice),
    Setting::whole(
        file_format::TrackWords::DEFAULT_VELOCITY,
        MIN_VELOCITY,
        MAX_VELOCITY,
        errors::ERR_BAD_DEFAULT_VELOCITY,
    ),
    Setting::whole(file_format::TrackWords::ACCENT, 0, MAX_VELOCITY, errors::ERR_BAD_ACCENT),
    Setting::whole(
        file_format::TrackWords::VELOCITY,
        limits::MIN_VELOCITY_PERCENT,
        limits::MAX_VELOCITY_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::checked_in_song(file_format::TrackWords::CHAINS, Check::ChainNames),
    Setting::checked(file_format::TrackWords::BUILT_IN, Check::BuiltIns),
];

pub static ARP_SETTINGS: &[Setting] = &[
    Setting::flag(file_format::GENERATOR_ENABLED, errors::ERR_GENERATOR_ENABLED_NOT_TRUE_OR_FALSE),
    Setting::checked(generators::STEP, Check::TimeLength),
    Setting::choice(
        generators::ORDER,
        &[
            Plain::Text(generators::DOWN),
            Plain::Text(file_format::StrumDirection::DOWN_UP),
            Plain::Text(file_format::StepDirectionWords::RANDOM),
            Plain::Text(generators::UP),
            Plain::Text(generators::UP_DOWN),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::whole(generators::OCTAVE_RANGE, 1, limits::MAX_OCTAVE_RANGE, errors::ERR_BAD_VALUE),
    Setting::choice(
        generators::OCTAVE_JUMP,
        &[Plain::Text(generators::AFTER_CHORD), Plain::Text(generators::AFTER_EACH_NOTE)],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting {
        name: generators::OFFSETS,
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
            Plain::Text(file_format::GeneratorRestart::EveryClip.word()),
            Plain::Text(file_format::GeneratorRestart::OnNewScene.word()),
            Plain::Text(file_format::GeneratorRestart::WholeSong.word()),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
];

pub static CHORDS_SETTINGS: &[Setting] = &[
    Setting::flag(file_format::GENERATOR_ENABLED, errors::ERR_GENERATOR_ENABLED_NOT_TRUE_OR_FALSE),
    Setting::choice(
        generators::MODE,
        &[
            Plain::Text(generators::VOICING),
            Plain::Text(generators::PROGRESSION),
            Plain::Text(generators::FOLLOW_PROGRESSION),
            Plain::Text(generators::AUTO_CHORD),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::checked(generators::EVERY, Check::TimeLength),
    Setting::checked(generators::CHORDS, Check::ProgressionChords),
    Setting {
        name: generators::ACCIDENTALS,
        described: Described::Checked {
            check: Check::ProgressionRow,
            arguments: &[
                Plain::List(&[
                    Plain::Text(file_format::Accidental::SHARP),
                    Plain::Text(file_format::Accidental::FLAT),
                ]),
                Plain::Text(generators::ACCIDENTALS),
            ],
            needs_song: false,
            nearest: None,
        },
    },
    Setting {
        name: generators::INVERSIONS,
        described: Described::Checked {
            check: Check::ProgressionRow,
            arguments: &[
                Plain::List(&[Plain::Whole(1), Plain::Whole(2)]),
                Plain::Text(generators::INVERSIONS),
            ],
            needs_song: false,
            nearest: None,
        },
    },
    Setting {
        name: file_format::SetSectionWords::SCALES,
        described: Described::Checked {
            check: Check::ProgressionRow,
            arguments: &[
                Plain::List(&[
                    Plain::Text(scales::ScaleTypeWords::ALTERED),
                    Plain::Text(scales::ScaleTypeWords::AUGMENTED),
                    Plain::Text(scales::ScaleTypeWords::BEBOP_DOMINANT),
                    Plain::Text(scales::ScaleTypeWords::BEBOP_MAJOR),
                    Plain::Text(scales::ScaleTypeWords::BLUES),
                    Plain::Text(scales::ScaleTypeWords::CHROMATIC),
                    Plain::Text(scales::ScaleTypeWords::DORIAN),
                    Plain::Text(scales::ScaleTypeWords::DORIAN_FLAT2),
                    Plain::Text(scales::ScaleTypeWords::DOUBLE_HARMONIC),
                    Plain::Text(scales::ScaleTypeWords::EGYPTIAN),
                    Plain::Text(scales::ScaleTypeWords::ENIGMATIC),
                    Plain::Text(scales::ScaleTypeWords::HALF_WHOLE_DIMINISHED),
                    Plain::Text(scales::ScaleTypeWords::HARMONIC_MAJOR),
                    Plain::Text(scales::ScaleTypeWords::HARMONIC_MINOR),
                    Plain::Text(scales::ScaleTypeWords::HIRAJOSHI),
                    Plain::Text(scales::ScaleTypeWords::HUNGARIAN_MAJOR),
                    Plain::Text(scales::ScaleTypeWords::HUNGARIAN_MINOR),
                    Plain::Text(scales::ScaleTypeWords::IN_SEN),
                    Plain::Text(scales::ScaleTypeWords::IWATO),
                    Plain::Text(scales::ScaleTypeWords::KUMOI),
                    Plain::Text(scales::ScaleTypeWords::LOCRIAN),
                    Plain::Text(scales::ScaleTypeWords::LOCRIAN_NATURAL2),
                    Plain::Text(scales::ScaleTypeWords::LYDIAN),
                    Plain::Text(scales::ScaleTypeWords::LYDIAN_AUGMENTED),
                    Plain::Text(scales::ScaleTypeWords::LYDIAN_DOMINANT),
                    Plain::Text(scales::ScaleTypeWords::MAJOR),
                    Plain::Text(scales::ScaleTypeWords::MAJOR),
                    Plain::Text(scales::ScaleTypeWords::MAJOR_BLUES),
                    Plain::Text(scales::ScaleTypeWords::MAJOR_PENTATONIC),
                    Plain::Text(scales::ScaleTypeWords::MARWA),
                    Plain::Text(scales::ScaleTypeWords::MELODIC_MINOR),
                    Plain::Text(scales::ScaleTypeWords::MINOR),
                    Plain::Text(scales::ScaleTypeWords::MINOR),
                    Plain::Text(scales::ScaleTypeWords::MINOR),
                    Plain::Text(scales::ScaleTypeWords::MINOR_PENTATONIC),
                    Plain::Text(scales::ScaleTypeWords::MIXOLYDIAN),
                    Plain::Text(scales::ScaleTypeWords::MIXOLYDIAN_FLAT6),
                    Plain::Text(scales::ScaleTypeWords::NEAPOLITAN_MAJOR),
                    Plain::Text(scales::ScaleTypeWords::NEAPOLITAN_MINOR),
                    Plain::Text(scales::ScaleTypeWords::PERSIAN),
                    Plain::Text(scales::ScaleTypeWords::PHRYGIAN),
                    Plain::Text(scales::ScaleTypeWords::PHRYGIAN_DOMINANT),
                    Plain::Text(scales::ScaleTypeWords::PROMETHEUS),
                    Plain::Text(scales::ScaleTypeWords::PURVI),
                    Plain::Text(scales::ScaleTypeWords::RYUKYU),
                    Plain::Text(scales::ScaleTypeWords::TODI),
                    Plain::Text(scales::ScaleTypeWords::UKRAINIAN_DORIAN),
                    Plain::Text(scales::ScaleTypeWords::WHOLE_HALF_DIMINISHED),
                    Plain::Text(scales::ScaleTypeWords::WHOLE_TONE),
                    Plain::Text(scales::ScaleTypeWords::YO),
                ]),
                Plain::Text(file_format::SetSectionWords::SCALES),
            ],
            needs_song: false,
            nearest: None,
        },
    },
    Setting {
        name: generators::QUALITIES,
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
                Plain::Text(generators::QUALITIES),
            ],
            needs_song: false,
            nearest: None,
        },
    },
    Setting::checked(generators::TENSIONS, Check::TensionsRow),
    Setting::text(generators::CHORDS_FROM, errors::ERR_NOT_TEXT),
    Setting::choice(
        file_format::PatternRowWords::CHORD,
        &[
            Plain::Text(generators::FROM_SCALE),
            Plain::Text(file_format::ChordQualityWords::MAJOR),
            Plain::Text(file_format::NamedProgressionWords::MINOR),
            Plain::Text(file_format::ChordQualityWords::AUGMENTED),
            Plain::Text(file_format::ChordQualityWords::DIMINISHED),
            Plain::Text(generators::POWER),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::flag(generators::NOTE_ON_TOP, errors::ERR_NOTE_ON_TOP_NOT_TRUE_OR_FALSE),
    Setting::flag(generators::VOICE_LEADING, errors::ERR_VOICE_LEADING_NOT_TRUE_OR_FALSE),
    Setting::whole(
        file_format::TrackWords::LOWEST_OCTAVE,
        limits::MIN_OCTAVE,
        limits::MAX_OCTAVE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::TrackWords::HIGHEST_OCTAVE,
        limits::MIN_OCTAVE,
        limits::MAX_OCTAVE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::flag(generators::ROOT_IN_BASS, errors::ERR_ROOT_IN_BASS_NOT_TRUE_OR_FALSE),
    Setting::choice(
        file_format::GENERATOR_RESTART,
        &[
            Plain::Text(file_format::GeneratorRestart::EveryClip.word()),
            Plain::Text(file_format::GeneratorRestart::OnNewScene.word()),
            Plain::Text(file_format::GeneratorRestart::WholeSong.word()),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
];

pub static DRIFT_SETTINGS: &[Setting] = &[
    Setting::flag(file_format::GENERATOR_ENABLED, errors::ERR_GENERATOR_ENABLED_NOT_TRUE_OR_FALSE),
    Setting::checked(generators::EVERY, Check::TimeLength),
    Setting::whole(generators::STEPS_TO_B, 1, limits::MAX_DRIFT_STEPS, errors::ERR_BAD_VALUE),
    Setting::choice(
        file_format::ClipSlotWords::DIRECTION,
        &[
            Plain::Text(file_format::DriftDirection::FORWARD),
            Plain::Text(file_format::DriftDirection::LOOP),
            Plain::Text(file_format::DriftDirection::PENDULUM),
            Plain::Text(file_format::DriftDirection::BROWNIAN),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::whole(generators::A_VELOCITY, -MAX_VELOCITY, MAX_VELOCITY, errors::ERR_BAD_VALUE),
    Setting::whole(
        generators::A_PROBABILITY,
        -limits::MAX_PERCENT,
        limits::MAX_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        generators::A_DEGREE,
        -limits::MAX_DRIFT_DEGREE,
        limits::MAX_DRIFT_DEGREE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(generators::A_DEGREE_RANDOM, 0, limits::MAX_DRIFT_DEGREE, errors::ERR_BAD_VALUE),
    Setting::checked(generators::A_SCALE, Check::DriftScaleName),
    Setting::whole(
        generators::A_SCALE_PROBABILITY,
        limits::MIN_PROBABILITY,
        limits::MAX_PROBABILITY,
        errors::ERR_BAD_VALUE,
    ),
    Setting::checked(generators::A_ROOT, Check::DriftRoot),
    Setting::whole(
        generators::A_ROOT_PROBABILITY,
        limits::MIN_PROBABILITY,
        limits::MAX_PROBABILITY,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(generators::B_VELOCITY, -MAX_VELOCITY, MAX_VELOCITY, errors::ERR_BAD_VALUE),
    Setting::whole(
        generators::B_PROBABILITY,
        -limits::MAX_PERCENT,
        limits::MAX_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        generators::B_DEGREE,
        -limits::MAX_DRIFT_DEGREE,
        limits::MAX_DRIFT_DEGREE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(generators::B_DEGREE_RANDOM, 0, limits::MAX_DRIFT_DEGREE, errors::ERR_BAD_VALUE),
    Setting::checked(generators::B_SCALE, Check::DriftScaleName),
    Setting::whole(
        generators::B_SCALE_PROBABILITY,
        limits::MIN_PROBABILITY,
        limits::MAX_PROBABILITY,
        errors::ERR_BAD_VALUE,
    ),
    Setting::checked(generators::B_ROOT, Check::DriftRoot),
    Setting::whole(
        generators::B_ROOT_PROBABILITY,
        limits::MIN_PROBABILITY,
        limits::MAX_PROBABILITY,
        errors::ERR_BAD_VALUE,
    ),
    Setting::choice(
        file_format::GENERATOR_RESTART,
        &[
            Plain::Text(file_format::GeneratorRestart::EveryClip.word()),
            Plain::Text(file_format::GeneratorRestart::OnNewScene.word()),
            Plain::Text(file_format::GeneratorRestart::WholeSong.word()),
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
    Plain::Text(AccompanimentStyle::QuarterNoteChords.word()),
    Plain::Text(AccompanimentStyle::ShortBeatChords.word()),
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
    Setting::flag(file_format::GENERATOR_ENABLED, errors::ERR_GENERATOR_ENABLED_NOT_TRUE_OR_FALSE),
    Setting::choice(
        file_format::AccompanimentWords::MODE,
        &[
            Plain::Text(generators::GUITAR),
            Plain::Text(generators::STRUM),
            Plain::Text(generators::KEYS_BAND),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::choice(
        file_format::AccompanimentWords::STYLE,
        &ACCOMPANIMENT_STYLES,
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::text(generators::CHORDS_FROM, errors::ERR_NOT_TEXT),
    Setting::choice(
        file_format::AccompanimentWords::DIRECTION,
        &[
            Plain::Text(file_format::StrumDirection::BY_THE_BEAT),
            Plain::Text(file_format::StrumDirection::DOWN),
            Plain::Text(file_format::StrumDirection::UP),
            Plain::Text(file_format::StrumDirection::DOWN_UP),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::flag(file_format::AccompanimentWords::SHAPE, errors::ERR_SHAPE_NOT_TRUE_OR_FALSE),
    Setting::choice(
        file_format::AccompanimentWords::TUNING,
        &[
            Plain::Text(file_format::TuningWords::STANDARD),
            Plain::Text(file_format::TuningWords::DROP_D),
            Plain::Text(file_format::TuningWords::OPEN_G),
            Plain::Text(file_format::TuningWords::OPEN_D),
            Plain::Text(file_format::TuningWords::DADGAD),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::whole(
        file_format::AccompanimentWords::POSITION,
        0,
        limits::MAX_FRET,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::AccompanimentWords::CAPO,
        0,
        limits::MAX_FRET,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::AccompanimentWords::STRINGS,
        limits::MIN_GUITAR_STRINGS,
        limits::MAX_GUITAR_STRINGS,
        errors::ERR_BAD_VALUE,
    ),
    Setting::choice(
        file_format::AccompanimentWords::SINGLE_NOTES,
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
        file_format::AccompanimentWords::COLOR,
        &[
            Plain::Text(file_format::ChordColor::AS_WRITTEN),
            Plain::Text(file_format::ChordColor::ADD_9),
            Plain::Text(file_format::ChordColor::SUS_2),
            Plain::Text(file_format::ChordColor::SUS_4),
            Plain::Text(file_format::ChordColor::NO_THIRD),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::flag(file_format::AccompanimentWords::STROKES, errors::ERR_STROKES_NOT_TRUE_OR_FALSE),
    Setting::checked(file_format::AccompanimentWords::BAR, Check::GuitarBar),
    Setting::checked(file_format::AccompanimentWords::ACCENTS, Check::GuitarAccents),
    Setting::checked(file_format::AccompanimentWords::CELL, Check::TimeLength),
    Setting::flag(
        file_format::AccompanimentWords::LET_RING,
        errors::ERR_LET_RING_NOT_TRUE_OR_FALSE,
    ),
    Setting::whole(
        file_format::AccompanimentWords::SPREAD,
        0,
        limits::MAX_STRUM_SPREAD,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::AccompanimentWords::FADE,
        0,
        limits::MAX_STRUM_FADE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::AccompanimentWords::LOOSE_TIMING,
        0,
        limits::MAX_LOOSE_TIMING,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::AccompanimentWords::UPSTROKE,
        0,
        limits::MAX_GUITAR_STRINGS,
        errors::ERR_BAD_VALUE,
    ),
    Setting::choice(
        file_format::AccompanimentWords::APPROACH,
        &[
            Plain::Text(file_format::Approach::OFF),
            Plain::Text(file_format::Approach::FROM_BELOW),
            Plain::Text(file_format::Approach::FROM_ABOVE),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::choice(
        file_format::AccompanimentWords::RESTART,
        &[
            Plain::Text(file_format::GeneratorRestart::EveryClip.word()),
            Plain::Text(file_format::GeneratorRestart::OnNewScene.word()),
            Plain::Text(file_format::GeneratorRestart::WholeSong.word()),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
];

pub static HOCKET_SETTINGS: &[Setting] = &[
    Setting::flag(file_format::GENERATOR_ENABLED, errors::ERR_GENERATOR_ENABLED_NOT_TRUE_OR_FALSE),
    Setting::text(generators::SOURCE, errors::ERR_NOT_TEXT),
    Setting::choice(
        file_format::GENERATOR_RESTART,
        &[
            Plain::Text(file_format::GeneratorRestart::EveryClip.word()),
            Plain::Text(file_format::GeneratorRestart::OnNewScene.word()),
            Plain::Text(file_format::GeneratorRestart::WholeSong.word()),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
];

pub static MUSICIAN_SETTINGS: &[Setting] = &[
    Setting::flag(file_format::GENERATOR_ENABLED, errors::ERR_GENERATOR_ENABLED_NOT_TRUE_OR_FALSE),
    Setting::choice(
        file_format::TrackWords::INSTRUMENT,
        &[
            Plain::Text(generators::RHYTHM_GUITARIST),
            Plain::Text(generators::BASSIST),
            Plain::Text(generators::DRUMMER),
            Plain::Text(generators::BACKING_PIANO),
            Plain::Text(generators::BACKING_ORGAN),
            Plain::Text(generators::BACKING_SYNTH),
            Plain::Text(generators::LEAD_GUITARIST),
            Plain::Text(generators::LEAD_ORGAN),
            Plain::Text(generators::LEAD_PIANO),
            Plain::Text(generators::LEAD_SYNTH),
            Plain::Text(generators::ANSWERING_PLAYER),
            Plain::Text(generators::BACKUP_SINGERS),
            Plain::Text(generators::HORN_SECTION),
            Plain::Text(generators::STRING_SECTION),
            Plain::Text(generators::PERCUSSIONIST),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::text(generators::CHORDS_FROM, errors::ERR_NOT_TEXT),
    Setting::text(generators::TUNE_FROM, errors::ERR_NOT_TEXT),
    Setting::choice(
        generators::ACTIVITY,
        &[
            Plain::Text(generators::SPARSE),
            Plain::Text(generators::LIGHT),
            Plain::Text(generators::AS_WRITTEN),
            Plain::Text(generators::BUSY),
            Plain::Text(generators::VERY_BUSY),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::whole(
        generators::LOUDNESS,
        -limits::MAX_LOUDNESS,
        limits::MAX_LOUDNESS,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(generators::LOOSENESS, 0, limits::MAX_LOOSENESS, errors::ERR_BAD_VALUE),
    Setting::choice(
        generators::GIVES_WAY,
        &[
            Plain::Text(generators::NONE),
            Plain::Text(generators::SOME),
            Plain::Text(generators::OFTEN),
            Plain::Text(generators::PLAYS_IN_THE_GAPS),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::choice(
        file_format::AccompanimentWords::ACCENTS,
        &[
            Plain::Text(generators::NONE),
            Plain::Text(generators::DOWNBEAT),
            Plain::Text(file_format::ReadyBarWords::BACKBEAT),
            Plain::Text(generators::OFFBEATS),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::choice(
        file_format::SetlistWords::NOTES,
        &[
            Plain::Text(generators::AS_WRITTEN),
            Plain::Text(generators::HELD),
            Plain::Text(generators::SHORT),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::choice(
        generators::RANGE,
        &[
            Plain::Text(generators::LOW),
            Plain::Text(generators::AS_WRITTEN),
            Plain::Text(generators::HIGH),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::checked(generators::BY_SECTION, Check::MusicianBySection),
];

pub static PHRASING_SETTINGS: &[Setting] = &[
    Setting::flag(file_format::GENERATOR_ENABLED, errors::ERR_GENERATOR_ENABLED_NOT_TRUE_OR_FALSE),
    Setting::choice(
        generators::LINE_BARS,
        &[Plain::Whole(1), Plain::Whole(2), Plain::Whole(4)],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::choice(
        generators::BREATH,
        &[
            Plain::Text(generators::NONE),
            Plain::Text(generators::QUICK),
            Plain::Text(generators::DEEP),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::choice(
        generators::RISE_AND_FALL,
        &[
            Plain::Text(generators::NONE),
            Plain::Text(generators::A_LITTLE),
            Plain::Text(generators::A_LOT),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::choice(
        file_format::SetlistWords::NOTES,
        &[
            Plain::Text(generators::CHOPPY),
            Plain::Text(generators::AS_WRITTEN),
            Plain::Text(generators::FLOWING),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
];

pub static SHAPES_SETTINGS: &[Setting] = &[
    Setting::flag(file_format::GENERATOR_ENABLED, errors::ERR_GENERATOR_ENABLED_NOT_TRUE_OR_FALSE),
    Setting::whole(
        file_format::SceneWords::DENSITY_START,
        0,
        limits::MAX_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::SceneWords::DENSITY_END,
        0,
        limits::MAX_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::checked(file_format::SceneWords::DENSITY_OVER, Check::TimeLength),
    Setting::choice(
        file_format::SceneWords::DENSITY_THEN,
        &[
            Plain::Text(file_format::ShapeThen::HOLD),
            Plain::Text(file_format::ShapeThen::REPEAT),
            Plain::Text(file_format::ShapeThen::BOUNCE),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::whole(
        generators::SWELL_START,
        limits::MIN_VELOCITY_PERCENT,
        limits::MAX_VELOCITY_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        generators::SWELL_END,
        limits::MIN_VELOCITY_PERCENT,
        limits::MAX_VELOCITY_PERCENT,
        errors::ERR_BAD_VALUE,
    ),
    Setting::checked(generators::SWELL_OVER, Check::TimeLength),
    Setting::choice(
        generators::SWELL_THEN,
        &[
            Plain::Text(file_format::ShapeThen::HOLD),
            Plain::Text(file_format::ShapeThen::REPEAT),
            Plain::Text(file_format::ShapeThen::BOUNCE),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::whole(
        file_format::SceneWords::ARTICULATE_START,
        limits::MIN_ARTICULATE,
        limits::MAX_ARTICULATE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::whole(
        file_format::SceneWords::ARTICULATE_END,
        limits::MIN_ARTICULATE,
        limits::MAX_ARTICULATE,
        errors::ERR_BAD_VALUE,
    ),
    Setting::checked(file_format::SceneWords::ARTICULATE_OVER, Check::TimeLength),
    Setting::choice(
        file_format::SceneWords::ARTICULATE_THEN,
        &[
            Plain::Text(file_format::ShapeThen::HOLD),
            Plain::Text(file_format::ShapeThen::REPEAT),
            Plain::Text(file_format::ShapeThen::BOUNCE),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
    Setting::whole(generators::SWELL_ACCENT, 0, limits::MAX_SWELL_ACCENT, errors::ERR_BAD_VALUE),
    Setting::choice(
        file_format::GENERATOR_RESTART,
        &[
            Plain::Text(file_format::GeneratorRestart::EveryClip.word()),
            Plain::Text(file_format::GeneratorRestart::OnNewScene.word()),
            Plain::Text(file_format::GeneratorRestart::WholeSong.word()),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
];

pub static TIMING_SETTINGS: &[Setting] = &[
    Setting::flag(file_format::GENERATOR_ENABLED, errors::ERR_GENERATOR_ENABLED_NOT_TRUE_OR_FALSE),
    Setting::checked(generators::RUSH_STEPS, Check::StepRow),
    Setting::checked(generators::RUSH_STEP, Check::TimeLength),
    Setting::whole(generators::RUSH_AMOUNT, 0, limits::MAX_TIMING_AMOUNT, errors::ERR_BAD_VALUE),
    Setting::checked(generators::DRAG_STEPS, Check::StepRow),
    Setting::checked(generators::DRAG_STEP, Check::TimeLength),
    Setting::whole(generators::DRAG_AMOUNT, 0, limits::MAX_TIMING_AMOUNT, errors::ERR_BAD_VALUE),
    Setting::checked(generators::SHORTEN_STEPS, Check::StepRow),
    Setting::checked(generators::SHORTEN_STEP, Check::TimeLength),
    Setting::whole(
        generators::SHORTEN_AMOUNT,
        limits::MIN_SHORTEN,
        limits::MAX_SHORTEN,
        errors::ERR_BAD_VALUE,
    ),
    Setting::checked(generators::GLIDE_STEPS, Check::StepRow),
    Setting::checked(generators::GLIDE_STEP, Check::TimeLength),
    Setting::checked(generators::GLIDE_AMOUNT, Check::Glide),
    Setting::choice(
        file_format::GENERATOR_RESTART,
        &[
            Plain::Text(file_format::GeneratorRestart::EveryClip.word()),
            Plain::Text(file_format::GeneratorRestart::OnNewScene.word()),
            Plain::Text(file_format::GeneratorRestart::WholeSong.word()),
        ],
        errors::ERR_NOT_A_CHOICE,
    ),
];
