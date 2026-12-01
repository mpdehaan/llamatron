// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Constants kept by hand, in the layout a generator first wrote them in.

use llamatron_model::schema::tables::settings::Plain;
use llamatron_names::{file_format, spec, words};

/// A choice of a setting's values: its setting and label, its choices, its default, and the names its choices show
/// by, where the view names them.
#[derive(Debug)]
pub struct ChoiceView {
    pub setting: &'static str,
    pub label: &'static str,
    pub choices: &'static [Plain],
    pub default: Plain,
    pub names: Option<&'static [(Plain, &'static str)]>,
}

/// A number within its setting's bounds: its setting and label, its default, how it is shown, and how nothing is.
#[derive(Debug)]
pub struct NumberView {
    pub setting: &'static str,
    pub label: &'static str,
    pub default: Option<Plain>,
    pub shown: Option<&'static str>,
    pub zero_shown: Option<&'static str>,
}

/// An on or off setting: its setting and label, its default, and its default by mode where the mode decides it.
#[derive(Debug)]
pub struct ToggleView {
    pub setting: &'static str,
    pub label: &'static str,
    pub default: bool,
    pub by_mode: Option<&'static [(Plain, bool)]>,
}

/// A choice whose first entry takes the value from above: its setting and label, its choices, and the entry that
/// takes from above, shown with what it takes.
#[derive(Debug)]
pub struct InheritedChoiceView {
    pub setting: &'static str,
    pub label: &'static str,
    pub choices: &'static [Plain],
    pub inherited_choice: &'static str,
    pub inherited_shown: &'static str,
    pub inherited_what: &'static str,
}

/// A number drawn as a gauge: its setting and label, its lowest and highest, and its default.
#[derive(Debug)]
pub struct GaugeView {
    pub setting: &'static str,
    pub label: &'static str,
    pub lowest: i64,
    pub highest: i64,
    pub default: i64,
}

/// An end of a range of octaves: its setting and label, and its default.
#[derive(Debug)]
pub struct OctaveView {
    pub setting: &'static str,
    pub label: &'static str,
    pub default: i64,
}

/// A track of the song chosen by name, or none: its setting and label.
#[derive(Debug)]
pub struct TrackView {
    pub setting: &'static str,
    pub label: &'static str,
}

/// A chord progression, edited in its own editor.
#[derive(Debug)]
pub struct ProgressionView {
    pub label: &'static str,
}

/// A bar of a guitar's strums, edited in its own editor.
#[derive(Debug)]
pub struct GuitarBarView {
    pub label: &'static str,
}

/// A row of offsets, edited in its own editor: its setting and label.
#[derive(Debug)]
pub struct OffsetsView {
    pub setting: &'static str,
    pub label: &'static str,
}

/// A drift's table of values.
#[derive(Debug)]
pub struct DriftValuesView;

/// A view shown only when a condition holds.
#[derive(Debug)]
pub struct WhenView {
    pub view: &'static SettingView,
    pub when: &'static str,
}

/// A musician's table of the song's kinds of section: whether it plays in each, and how much.
#[derive(Debug)]
pub struct SectionsView {
    pub caption: &'static str,
    pub plays: &'static str,
    pub plays_label: &'static str,
    pub played: &'static str,
    pub played_label: &'static str,
    pub played_choices: &'static [Plain],
    pub defaults: &'static [(&'static str, Plain)],
}

/// A length of time chosen from the plain lengths: its setting and label, and its first choice, which stands for
/// none of its own.
#[derive(Debug)]
pub struct TimeView {
    pub setting: &'static str,
    pub label: &'static str,
    pub first: Option<&'static str>,
}

/// A row of steps, edited in its own editor.
#[derive(Debug)]
pub struct StepsView {
    pub setting: &'static str,
    pub row: &'static str,
    pub label: &'static str,
    pub row_name: &'static str,
    pub note: &'static str,
}

/// A shape's fields.
#[derive(Debug)]
pub struct ShapeView {
    pub shape: &'static str,
}

/// When the generator starts again.
#[derive(Debug)]
pub struct RestartView;

/// A section of settings under a heading.
#[derive(Debug)]
pub struct SectionView {
    pub heading: &'static str,
    pub settings: &'static [SettingView],
}

/// What one setting shows on a generator's page, each kind a type of its own.
#[derive(Debug)]
pub enum SettingView {
    Choice(ChoiceView),
    Number(NumberView),
    Toggle(ToggleView),
    Octave(OctaveView),
    Track(TrackView),
    Progression(ProgressionView),
    GuitarBar(GuitarBarView),
    Offsets(OffsetsView),
    DriftValues(DriftValuesView),
    When(WhenView),
    InheritedChoice(InheritedChoiceView),
    Gauge(GaugeView),
    Sections(SectionsView),
    Time(TimeView),
    Steps(StepsView),
    Shape(ShapeView),
    Restart(RestartView),
    Section(SectionView),
}

/// A column of a generator's page: its heading, its settings, the modes it shows in, and whether it starts a band of its own.
#[derive(Debug)]
pub struct ColumnView {
    pub heading: Option<&'static str>,
    pub settings: &'static [SettingView],
    pub modes: &'static [Plain],
    pub under: bool,
}

/// A generator's page: its columns, and the setting that chooses its mode, where it has one.
#[derive(Debug)]
pub struct GeneratorView {
    pub columns: &'static [ColumnView],
    pub mode: Option<&'static SettingView>,
}

impl GeneratorView {
    /// Every setting the view shows, its mode's first, then each column's, a section's settings in its place.
    pub fn every_setting(&self) -> Vec<&'static SettingView> {
        let mut every: Vec<&'static SettingView> = self.mode.into_iter().collect();
        for column in self.columns {
            for setting in column.settings {
                every.extend(setting.with_inside());
            }
        }
        every
    }
}

impl SettingView {
    /// The view itself, or a section's settings where it is one.
    fn with_inside(&'static self) -> Vec<&'static SettingView> {
        match self {
            SettingView::Section(SectionView { settings, .. }) => settings.iter().collect(),
            _ => vec![self],
        }
    }
}

/// The view of a kind of generator, where one describes it.
pub fn view_of(kind: &str) -> Option<&'static GeneratorView> {
    VIEWS
        .iter()
        .find(|(name, _)| *name == kind)
        .map(|(_, view)| *view)
}

pub static ARP: GeneratorView = GeneratorView {
    columns: &[ColumnView {
        heading: Some("Notes"),
        settings: &[
            SettingView::Time(TimeView {
                setting: words::STEP,
                label: "Step",
                first: None,
            }),
            SettingView::Choice(ChoiceView {
                setting: words::ORDER,
                label: "Order",
                choices: &[
                    Plain::Text(file_format::ChipDirection::UP),
                    Plain::Text(file_format::ChipDirection::DOWN),
                    Plain::Text(words::UP_DOWN),
                    Plain::Text(file_format::StrumDirection::DOWN_UP),
                    Plain::Text(file_format::Direction::RANDOM),
                ],
                default: Plain::Text(file_format::ChipDirection::UP),
                names: None,
            }),
            SettingView::Number(NumberView {
                setting: words::OCTAVE_RANGE,
                label: "Octave range",
                default: Some(Plain::Whole(1)),
                shown: None,
                zero_shown: None,
            }),
            SettingView::Choice(ChoiceView {
                setting: words::OCTAVE_JUMP,
                label: "Octave jump",
                choices: &[
                    Plain::Text(words::AFTER_CHORD),
                    Plain::Text(words::AFTER_EACH_NOTE),
                ],
                default: Plain::Text(words::AFTER_CHORD),
                names: Some(&[
                    (Plain::Text(words::AFTER_CHORD), "after chord"),
                    (Plain::Text(words::AFTER_EACH_NOTE), "after each note"),
                ]),
            }),
            SettingView::Offsets(OffsetsView {
                setting: words::OFFSETS,
                label: "Offsets",
            }),
            SettingView::Restart(RestartView),
        ],
        modes: &[],
        under: false,
    }],
    mode: None,
};
pub static CHORDS: GeneratorView = GeneratorView {
    columns: &[
        ColumnView {
            heading: Some("Progression"),
            settings: &[
                SettingView::Time(TimeView {
                    setting: words::EVERY,
                    label: "Every",
                    first: Some("1 bar"),
                }),
                SettingView::Progression(ProgressionView { label: "Chords" }),
            ],
            modes: &[Plain::Text(words::PROGRESSION)],
            under: false,
        },
        ColumnView {
            heading: Some("Follow"),
            settings: &[SettingView::Track(TrackView {
                setting: words::CHORDS_FROM,
                label: "Chords from",
            })],
            modes: &[Plain::Text(words::FOLLOW_PROGRESSION)],
            under: false,
        },
        ColumnView {
            heading: Some("AutoChord"),
            settings: &[
                SettingView::Choice(ChoiceView {
                    setting: file_format::Row::CHORD,
                    label: "Chord",
                    choices: &[
                        Plain::Text(words::FROM_SCALE),
                        Plain::Text(file_format::Quality::MAJOR),
                        Plain::Text(file_format::NamedProgression::MINOR),
                        Plain::Text(file_format::Quality::AUGMENTED),
                        Plain::Text(file_format::Quality::DIMINISHED),
                        Plain::Text(words::POWER),
                    ],
                    default: Plain::Text(words::FROM_SCALE),
                    names: Some(&[
                        (Plain::Text(words::FROM_SCALE), "From scale"),
                        (Plain::Text(file_format::Quality::MAJOR), "Major"),
                        (Plain::Text(file_format::NamedProgression::MINOR), "Minor"),
                        (Plain::Text(file_format::Quality::AUGMENTED), "Augmented"),
                        (Plain::Text(file_format::Quality::DIMINISHED), "Diminished"),
                        (Plain::Text(words::POWER), "Power"),
                    ]),
                }),
                SettingView::Toggle(ToggleView {
                    setting: words::NOTE_ON_TOP,
                    label: "Note on top",
                    default: false,
                    by_mode: None,
                }),
            ],
            modes: &[Plain::Text(words::AUTO_CHORD)],
            under: false,
        },
        ColumnView {
            heading: Some("Voicing"),
            settings: &[
                SettingView::Toggle(ToggleView {
                    setting: words::VOICE_LEADING,
                    label: "Voice leading",
                    default: false,
                    by_mode: Some(&[(Plain::Text(words::VOICING), true)]),
                }),
                SettingView::Octave(OctaveView {
                    setting: file_format::TrackSetting::LOWEST_OCTAVE,
                    label: "Lowest octave",
                    default: 4,
                }),
                SettingView::Octave(OctaveView {
                    setting: file_format::TrackSetting::HIGHEST_OCTAVE,
                    label: "Highest octave",
                    default: 6,
                }),
                SettingView::Toggle(ToggleView {
                    setting: words::ROOT_IN_BASS,
                    label: "Keep the root in the bass",
                    default: false,
                    by_mode: None,
                }),
                SettingView::Restart(RestartView),
            ],
            modes: &[],
            under: false,
        },
    ],
    mode: Some(&SettingView::Choice(ChoiceView {
        setting: file_format::PartSetting::MODE,
        label: "Mode",
        choices: &[
            Plain::Text(words::VOICING),
            Plain::Text(words::PROGRESSION),
            Plain::Text(words::FOLLOW_PROGRESSION),
            Plain::Text(words::AUTO_CHORD),
        ],
        default: Plain::Text(words::VOICING),
        names: Some(&[
            (Plain::Text(words::VOICING), "Voicing"),
            (Plain::Text(words::PROGRESSION), "Progression"),
            (Plain::Text(words::FOLLOW_PROGRESSION), "Follow Progression"),
            (Plain::Text(words::AUTO_CHORD), "AutoChord"),
        ]),
    })),
};
pub static DRIFT: GeneratorView = GeneratorView {
    columns: &[ColumnView {
        heading: None,
        settings: &[
            SettingView::Time(TimeView {
                setting: words::EVERY,
                label: "Every",
                first: Some("1 bar"),
            }),
            SettingView::Number(NumberView {
                setting: words::STEPS_TO_B,
                label: "Steps to B",
                default: Some(Plain::Whole(16)),
                shown: None,
                zero_shown: None,
            }),
            SettingView::Choice(ChoiceView {
                setting: file_format::ClipSlotSetting::DIRECTION,
                label: "Direction",
                choices: &[
                    Plain::Text(file_format::Direction::FORWARD),
                    Plain::Text(file_format::ClipSlotSetting::LOOP),
                    Plain::Text(file_format::Direction::PENDULUM),
                    Plain::Text(file_format::Direction::BROWNIAN),
                ],
                default: Plain::Text(file_format::Direction::FORWARD),
                names: None,
            }),
            SettingView::Restart(RestartView),
            SettingView::DriftValues(DriftValuesView),
        ],
        modes: &[],
        under: false,
    }],
    mode: None,
};
pub static GUITARIFY: GeneratorView = GeneratorView {
    columns: &[
        ColumnView {
            heading: Some("Strum"),
            settings: &[
                SettingView::Choice(ChoiceView {
                    setting: file_format::ClipSlotSetting::DIRECTION,
                    label: "Direction",
                    choices: &[
                        Plain::Text(file_format::StrumDirection::BY_THE_BEAT),
                        Plain::Text(file_format::ChipDirection::DOWN),
                        Plain::Text(file_format::ChipDirection::UP),
                        Plain::Text(file_format::StrumDirection::DOWN_UP),
                    ],
                    default: Plain::Text(file_format::StrumDirection::BY_THE_BEAT),
                    names: Some(&[
                        (
                            Plain::Text(file_format::StrumDirection::BY_THE_BEAT),
                            "by the beat",
                        ),
                        (
                            Plain::Text(file_format::ChipDirection::DOWN),
                            file_format::ChipDirection::DOWN,
                        ),
                        (
                            Plain::Text(file_format::ChipDirection::UP),
                            file_format::ChipDirection::UP,
                        ),
                        (Plain::Text(file_format::StrumDirection::DOWN_UP), "down up"),
                    ]),
                }),
                SettingView::Number(NumberView {
                    setting: file_format::GuitarifySetting::SPREAD,
                    label: "Spread",
                    default: Some(Plain::Whole(8)),
                    shown: Some("{number} ms"),
                    zero_shown: None,
                }),
                SettingView::Number(NumberView {
                    setting: file_format::GuitarifySetting::FADE,
                    label: "Fade",
                    default: Some(Plain::Whole(20)),
                    shown: None,
                    zero_shown: None,
                }),
                SettingView::Number(NumberView {
                    setting: file_format::GuitarifySetting::LOOSE_TIMING,
                    label: "Loose timing",
                    default: Some(Plain::Whole(10)),
                    shown: None,
                    zero_shown: None,
                }),
                SettingView::Number(NumberView {
                    setting: file_format::GuitarifySetting::UPSTROKE,
                    label: "Upstroke strings",
                    default: Some(Plain::Whole(4)),
                    shown: None,
                    zero_shown: Some(words::ALL),
                }),
            ],
            modes: &[Plain::Text(words::STRUM)],
            under: false,
        },
        ColumnView {
            heading: Some("Left Hand"),
            settings: &[
                SettingView::Toggle(ToggleView {
                    setting: file_format::LfoSetting::SHAPE,
                    label: "Shape chords",
                    default: true,
                    by_mode: None,
                }),
                SettingView::Choice(ChoiceView {
                    setting: file_format::PartSetting::TUNING,
                    label: "Tuning",
                    choices: &[
                        Plain::Text(file_format::Tuning::STANDARD),
                        Plain::Text(file_format::Tuning::DROP_D),
                        Plain::Text(file_format::Tuning::OPEN_G),
                        Plain::Text(file_format::Tuning::OPEN_D),
                        Plain::Text(file_format::Tuning::DADGAD),
                    ],
                    default: Plain::Text(file_format::Tuning::STANDARD),
                    names: Some(&[
                        (
                            Plain::Text(file_format::Tuning::STANDARD),
                            file_format::Tuning::STANDARD,
                        ),
                        (Plain::Text(file_format::Tuning::DROP_D), "drop D"),
                        (Plain::Text(file_format::Tuning::OPEN_G), "open G"),
                        (Plain::Text(file_format::Tuning::OPEN_D), "open D"),
                        (Plain::Text(file_format::Tuning::DADGAD), "DADGAD"),
                    ]),
                }),
                SettingView::Number(NumberView {
                    setting: file_format::GuitarifySetting::POSITION,
                    label: "Position",
                    default: Some(Plain::Whole(0)),
                    shown: Some("fret {number}"),
                    zero_shown: Some(file_format::PartSetting::OPEN),
                }),
                SettingView::Number(NumberView {
                    setting: file_format::GuitarifySetting::CAPO,
                    label: "Capo",
                    default: Some(Plain::Whole(0)),
                    shown: Some("fret {number}"),
                    zero_shown: Some("(none)"),
                }),
                SettingView::Number(NumberView {
                    setting: file_format::GuitarifySetting::STRINGS,
                    label: "Strings",
                    default: Some(Plain::Whole(6)),
                    shown: None,
                    zero_shown: None,
                }),
                SettingView::Choice(ChoiceView {
                    setting: file_format::GuitarifySetting::SINGLE_NOTES,
                    label: "Single notes",
                    choices: &[
                        Plain::Text(file_format::SingleNotes::LEAVE),
                        Plain::Text(file_format::SingleNotes::POWER_CHORD),
                        Plain::Text(file_format::SingleNotes::SCALE_CHORD),
                        Plain::Text(file_format::Row::OCTAVE),
                        Plain::Text(file_format::SingleNotes::THIRD_ABOVE),
                        Plain::Text(file_format::SingleNotes::DOUBLE_STOP),
                    ],
                    default: Plain::Text(file_format::SingleNotes::LEAVE),
                    names: Some(&[
                        (
                            Plain::Text(file_format::SingleNotes::LEAVE),
                            file_format::SingleNotes::LEAVE,
                        ),
                        (
                            Plain::Text(file_format::SingleNotes::POWER_CHORD),
                            "power chord",
                        ),
                        (
                            Plain::Text(file_format::SingleNotes::SCALE_CHORD),
                            "scale chord",
                        ),
                        (
                            Plain::Text(file_format::Row::OCTAVE),
                            file_format::Row::OCTAVE,
                        ),
                        (
                            Plain::Text(file_format::SingleNotes::THIRD_ABOVE),
                            "third above",
                        ),
                        (
                            Plain::Text(file_format::SingleNotes::DOUBLE_STOP),
                            "double stop",
                        ),
                    ]),
                }),
                SettingView::Choice(ChoiceView {
                    setting: file_format::GuitarifySetting::COLOR,
                    label: "Color",
                    choices: &[
                        Plain::Text(file_format::ChordColor::AS_WRITTEN),
                        Plain::Text(file_format::ChordColor::ADD_9),
                        Plain::Text(file_format::ChordColor::SUS_2),
                        Plain::Text(file_format::ChordColor::SUS_4),
                        Plain::Text(file_format::ChordColor::NO_THIRD),
                    ],
                    default: Plain::Text(file_format::ChordColor::AS_WRITTEN),
                    names: Some(&[
                        (
                            Plain::Text(file_format::ChordColor::AS_WRITTEN),
                            "as written",
                        ),
                        (Plain::Text(file_format::ChordColor::ADD_9), "add 9"),
                        (Plain::Text(file_format::ChordColor::SUS_2), "sus 2"),
                        (Plain::Text(file_format::ChordColor::SUS_4), "sus 4"),
                        (Plain::Text(file_format::ChordColor::NO_THIRD), "no third"),
                    ]),
                }),
            ],
            modes: &[Plain::Text(words::GUITAR)],
            under: false,
        },
        ColumnView {
            heading: Some("Right Hand"),
            settings: &[
                SettingView::Toggle(ToggleView {
                    setting: file_format::GuitarifySetting::STROKES,
                    label: "Play strokes",
                    default: true,
                    by_mode: None,
                }),
                SettingView::GuitarBar(GuitarBarView { label: "Bar" }),
                SettingView::Toggle(ToggleView {
                    setting: file_format::GuitarifySetting::LET_RING,
                    label: "Let ring",
                    default: false,
                    by_mode: None,
                }),
                SettingView::Number(NumberView {
                    setting: file_format::GuitarifySetting::SPREAD,
                    label: "Spread",
                    default: Some(Plain::Whole(8)),
                    shown: Some("{number} ms"),
                    zero_shown: None,
                }),
                SettingView::Number(NumberView {
                    setting: file_format::GuitarifySetting::FADE,
                    label: "Fade",
                    default: Some(Plain::Whole(20)),
                    shown: None,
                    zero_shown: None,
                }),
                SettingView::Number(NumberView {
                    setting: file_format::GuitarifySetting::LOOSE_TIMING,
                    label: "Loose timing",
                    default: Some(Plain::Whole(10)),
                    shown: None,
                    zero_shown: None,
                }),
                SettingView::Number(NumberView {
                    setting: file_format::GuitarifySetting::UPSTROKE,
                    label: "Upstroke strings",
                    default: Some(Plain::Whole(4)),
                    shown: None,
                    zero_shown: Some(words::ALL),
                }),
                SettingView::Choice(ChoiceView {
                    setting: file_format::GuitarifySetting::APPROACH,
                    label: "Approach",
                    choices: &[
                        Plain::Text(file_format::InstrumentKind::OFF),
                        Plain::Text(file_format::Approach::FROM_BELOW),
                        Plain::Text(file_format::Approach::FROM_ABOVE),
                    ],
                    default: Plain::Text(file_format::InstrumentKind::OFF),
                    names: Some(&[
                        (
                            Plain::Text(file_format::InstrumentKind::OFF),
                            file_format::InstrumentKind::OFF,
                        ),
                        (Plain::Text(file_format::Approach::FROM_BELOW), "from below"),
                        (Plain::Text(file_format::Approach::FROM_ABOVE), "from above"),
                    ]),
                }),
            ],
            modes: &[Plain::Text(words::GUITAR)],
            under: false,
        },
        ColumnView {
            heading: None,
            settings: &[SettingView::Restart(RestartView)],
            modes: &[],
            under: true,
        },
    ],
    mode: Some(&SettingView::Choice(ChoiceView {
        setting: file_format::PartSetting::MODE,
        label: "Mode",
        choices: &[Plain::Text(words::GUITAR), Plain::Text(words::STRUM)],
        default: Plain::Text(words::GUITAR),
        names: Some(&[
            (Plain::Text(words::GUITAR), "Guitar"),
            (Plain::Text(words::STRUM), "Strum"),
        ]),
    })),
};
pub static HOCKET: GeneratorView = GeneratorView {
    columns: &[ColumnView {
        heading: None,
        settings: &[
            SettingView::Track(TrackView {
                setting: file_format::MatrixSetting::SOURCE,
                label: "Source track",
            }),
            SettingView::Restart(RestartView),
        ],
        modes: &[],
        under: false,
    }],
    mode: None,
};
pub static MUSICIAN: GeneratorView = GeneratorView {
    columns: &[
        ColumnView {
            heading: Some("Player"),
            settings: &[
                SettingView::Choice(ChoiceView {
                    setting: file_format::TrackSetting::INSTRUMENT,
                    label: "Instrument",
                    choices: &[
                        Plain::Text("rhythm guitarist"),
                        Plain::Text(words::BASSIST),
                        Plain::Text(words::DRUMMER),
                        Plain::Text("backing piano"),
                        Plain::Text("backing organ"),
                        Plain::Text("backing synth"),
                        Plain::Text("lead guitarist"),
                        Plain::Text("lead organ"),
                        Plain::Text("lead piano"),
                        Plain::Text("lead synth"),
                        Plain::Text("answering player"),
                        Plain::Text("backup singers"),
                        Plain::Text("horn section"),
                        Plain::Text("string section"),
                        Plain::Text(words::PERCUSSIONIST),
                    ],
                    default: Plain::Text("rhythm guitarist"),
                    names: None,
                }),
                SettingView::When(WhenView {
                    view: &SettingView::Track(TrackView {
                        setting: words::CHORDS_FROM,
                        label: "Chords from",
                    }),
                    when: words::PLAYS_PITCHES,
                }),
                SettingView::Track(TrackView {
                    setting: words::TUNE_FROM,
                    label: "Tune from",
                }),
                SettingView::Choice(ChoiceView {
                    setting: words::ACTIVITY,
                    label: "Activity",
                    choices: &[
                        Plain::Text(words::SPARSE),
                        Plain::Text(words::LIGHT),
                        Plain::Text("as written"),
                        Plain::Text(words::BUSY),
                        Plain::Text("very busy"),
                    ],
                    default: Plain::Text("as written"),
                    names: None,
                }),
            ],
            modes: &[],
            under: false,
        },
        ColumnView {
            heading: Some("Touch"),
            settings: &[
                SettingView::Gauge(GaugeView {
                    setting: words::LOUDNESS,
                    label: "Loudness",
                    lowest: -3,
                    highest: 3,
                    default: 0,
                }),
                SettingView::Gauge(GaugeView {
                    setting: words::LOOSENESS,
                    label: "Looseness",
                    lowest: 0,
                    highest: 3,
                    default: 0,
                }),
                SettingView::When(WhenView {
                    view: &SettingView::InheritedChoice(InheritedChoiceView {
                        setting: words::GIVES_WAY,
                        label: "Gives way",
                        choices: &[
                            Plain::Text(file_format::MatrixSource::NONE),
                            Plain::Text(words::SOME),
                            Plain::Text(words::OFTEN),
                            Plain::Text("plays in the gaps"),
                        ],
                        inherited_choice: "(instrument)",
                        inherited_shown: "{value} (from instrument)",
                        inherited_what: "from instrument",
                    }),
                    when: words::NAMES_A_TUNE,
                }),
                SettingView::Choice(ChoiceView {
                    setting: file_format::GuitarifySetting::ACCENTS,
                    label: "Accents",
                    choices: &[
                        Plain::Text(file_format::MatrixSource::NONE),
                        Plain::Text(words::DOWNBEAT),
                        Plain::Text(file_format::ReadyBar::BACKBEAT),
                        Plain::Text(words::OFFBEATS),
                    ],
                    default: Plain::Text(file_format::MatrixSource::NONE),
                    names: None,
                }),
                SettingView::InheritedChoice(InheritedChoiceView {
                    setting: file_format::SetlistSetting::NOTES,
                    label: "Notes",
                    choices: &[
                        Plain::Text("as written"),
                        Plain::Text(file_format::ReadyBar::HELD),
                        Plain::Text(file_format::Noise::SHORT),
                    ],
                    inherited_choice: "(instrument)",
                    inherited_shown: "{value} (from instrument)",
                    inherited_what: "from instrument",
                }),
                SettingView::When(WhenView {
                    view: &SettingView::Choice(ChoiceView {
                        setting: spec::RANGE,
                        label: "Range",
                        choices: &[
                            Plain::Text(file_format::FilterMode::LOW),
                            Plain::Text("as written"),
                            Plain::Text(file_format::FilterMode::HIGH),
                        ],
                        default: Plain::Text("as written"),
                        names: None,
                    }),
                    when: words::PLAYS_PITCHES,
                }),
            ],
            modes: &[],
            under: false,
        },
        ColumnView {
            heading: None,
            settings: &[SettingView::Sections(SectionsView {
                caption: "Sections",
                plays: words::PLAYS,
                plays_label: "Plays",
                played: words::PLAYED,
                played_label: "Played",
                played_choices: &[
                    Plain::Text(words::WHOLE),
                    Plain::Text(words::SOFTER),
                    Plain::Text(words::THINNED),
                    Plain::Text("head only"),
                    Plain::Text(words::MUTED),
                    Plain::Text(words::HITS),
                ],
                defaults: &[
                    (words::PLAYS, Plain::Flag(true)),
                    (words::PLAYED, Plain::Text(words::WHOLE)),
                ],
            })],
            modes: &[],
            under: false,
        },
    ],
    mode: None,
};
pub static PHRASING: GeneratorView = GeneratorView {
    columns: &[ColumnView {
        heading: None,
        settings: &[
            SettingView::Choice(ChoiceView {
                setting: words::LINE_BARS,
                label: "Line",
                choices: &[Plain::Whole(1), Plain::Whole(2), Plain::Whole(4)],
                default: Plain::Whole(2),
                names: Some(&[
                    (Plain::Whole(1), "1 bar"),
                    (Plain::Whole(2), "2 bars"),
                    (Plain::Whole(4), "4 bars"),
                ]),
            }),
            SettingView::Choice(ChoiceView {
                setting: words::BREATH,
                label: "Breath",
                choices: &[
                    Plain::Text(file_format::MatrixSource::NONE),
                    Plain::Text(words::QUICK),
                    Plain::Text(words::DEEP),
                ],
                default: Plain::Text(words::QUICK),
                names: None,
            }),
            SettingView::Choice(ChoiceView {
                setting: words::RISE_AND_FALL,
                label: "Rise and fall",
                choices: &[
                    Plain::Text(file_format::MatrixSource::NONE),
                    Plain::Text("a little"),
                    Plain::Text("a lot"),
                ],
                default: Plain::Text("a little"),
                names: None,
            }),
            SettingView::Choice(ChoiceView {
                setting: file_format::SetlistSetting::NOTES,
                label: "Notes",
                choices: &[
                    Plain::Text(words::CHOPPY),
                    Plain::Text("as written"),
                    Plain::Text(words::FLOWING),
                ],
                default: Plain::Text("as written"),
                names: None,
            }),
        ],
        modes: &[],
        under: false,
    }],
    mode: None,
};
pub static SHAPES: GeneratorView = GeneratorView {
    columns: &[ColumnView {
        heading: None,
        settings: &[
            SettingView::Shape(ShapeView {
                shape: file_format::Shape::DENSITY,
            }),
            SettingView::Shape(ShapeView {
                shape: file_format::Shape::SWELL,
            }),
            SettingView::Number(NumberView {
                setting: words::SWELL_ACCENT,
                label: "Swell accent",
                default: None,
                shown: None,
                zero_shown: None,
            }),
            SettingView::Shape(ShapeView {
                shape: file_format::Shape::ARTICULATE,
            }),
            SettingView::Restart(RestartView),
        ],
        modes: &[],
        under: false,
    }],
    mode: None,
};
pub static TIMING: GeneratorView = GeneratorView {
    columns: &[ColumnView {
        heading: None,
        settings: &[
            SettingView::Section(SectionView {
                heading: "Rush",
                settings: &[
                    SettingView::Time(TimeView {
                        setting: words::RUSH_STEP,
                        label: "Rush step",
                        first: None,
                    }),
                    SettingView::Number(NumberView {
                        setting: words::RUSH_AMOUNT,
                        label: "Rush amount",
                        default: Some(Plain::Whole(15)),
                        shown: None,
                        zero_shown: None,
                    }),
                    SettingView::Steps(StepsView {
                        setting: words::RUSH_STEPS,
                        row: words::RUSH,
                        label: "Rush steps",
                        row_name: "Rush",
                        note: "a note starting on a step that is on plays early",
                    }),
                ],
            }),
            SettingView::Section(SectionView {
                heading: "Drag",
                settings: &[
                    SettingView::Time(TimeView {
                        setting: words::DRAG_STEP,
                        label: "Drag step",
                        first: None,
                    }),
                    SettingView::Number(NumberView {
                        setting: words::DRAG_AMOUNT,
                        label: "Drag amount",
                        default: Some(Plain::Whole(20)),
                        shown: None,
                        zero_shown: None,
                    }),
                    SettingView::Steps(StepsView {
                        setting: words::DRAG_STEPS,
                        row: words::DRAG,
                        label: "Drag steps",
                        row_name: "Drag",
                        note: "a note starting on a step that is on plays late",
                    }),
                ],
            }),
            SettingView::Section(SectionView {
                heading: "Shorten",
                settings: &[
                    SettingView::Time(TimeView {
                        setting: words::SHORTEN_STEP,
                        label: "Shorten step",
                        first: None,
                    }),
                    SettingView::Number(NumberView {
                        setting: words::SHORTEN_AMOUNT,
                        label: "Shorten amount",
                        default: Some(Plain::Whole(70)),
                        shown: None,
                        zero_shown: None,
                    }),
                    SettingView::Steps(StepsView {
                        setting: words::SHORTEN_STEPS,
                        row: words::SHORTEN,
                        label: "Shorten steps",
                        row_name: "Shorten",
                        note: "a note starting on a step that is on plays short",
                    }),
                ],
            }),
            SettingView::Section(SectionView {
                heading: "Glide",
                settings: &[
                    SettingView::Time(TimeView {
                        setting: words::GLIDE_STEP,
                        label: "Glide step",
                        first: None,
                    }),
                    SettingView::Choice(ChoiceView {
                        setting: words::GLIDE_AMOUNT,
                        label: "Glide amount",
                        choices: &[
                            Plain::Text("1/256"),
                            Plain::Text("1/128"),
                            Plain::Text("1/64"),
                            Plain::Text("1/32"),
                            Plain::Text("1/16"),
                        ],
                        default: Plain::Text("1/128"),
                        names: None,
                    }),
                    SettingView::Steps(StepsView {
                        setting: words::GLIDE_STEPS,
                        row: file_format::Row::GLIDE,
                        label: "Glide steps",
                        row_name: "Glide",
                        note: "a note starting on a step that is on glides into the next note",
                    }),
                ],
            }),
            SettingView::Restart(RestartView),
        ],
        modes: &[],
        under: false,
    }],
    mode: None,
};

/// Each plugin's view by the plugin's name.
pub static VIEWS: &[(&str, &GeneratorView)] = &[
    (words::ARP, &ARP),
    (words::CHORDS, &CHORDS),
    (spec::DRIFT, &DRIFT),
    (words::GUITARIFY, &GUITARIFY),
    (words::HOCKET, &HOCKET),
    (words::MUSICIAN, &MUSICIAN),
    (words::PHRASING, &PHRASING),
    (words::SHAPES, &SHAPES),
    (words::TIMING, &TIMING),
];
