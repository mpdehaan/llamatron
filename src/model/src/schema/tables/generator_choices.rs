// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The choices of a generator's chosen fields, in the order its page lists them, and the names its page shows them by.
//! Constants kept by hand, in the layout a generator first wrote them in.

use llamatron_names::{file_format, generator_names};
use llamatron_strings::generator_texts::{accompaniment, arp, chords, phrasing};

use crate::schema::tables::settings::Plain;

/// The name each keys/band style shows by.
pub static STYLE_NAMES: [(Plain, &str); 17] = [
    (
        Plain::Text(file_format::AccompanimentStyle::AlbertiBass.word()),
        accompaniment::MSG_ALBERTI_BASS,
    ),
    (
        Plain::Text(file_format::AccompanimentStyle::ArpeggioDown.word()),
        accompaniment::MSG_ARPEGGIO_DOWN,
    ),
    (
        Plain::Text(file_format::AccompanimentStyle::ArpeggioUp.word()),
        accompaniment::MSG_ARPEGGIO_UP,
    ),
    (
        Plain::Text(file_format::AccompanimentStyle::ArpeggioUpAndDown.word()),
        accompaniment::MSG_ARPEGGIO_UP_AND_DOWN,
    ),
    (
        Plain::Text(file_format::AccompanimentStyle::QuarterNoteChords.word()),
        accompaniment::MSG_QUARTER_NOTE_CHORDS,
    ),
    (
        Plain::Text(file_format::AccompanimentStyle::ShortBeatChords.word()),
        accompaniment::MSG_SHORT_BEAT_CHORDS,
    ),
    (
        Plain::Text(file_format::AccompanimentStyle::BoomChick.word()),
        accompaniment::MSG_BOOM_CHICK,
    ),
    (
        Plain::Text(file_format::AccompanimentStyle::HammeredEighths.word()),
        accompaniment::MSG_HAMMERED_EIGHTHS,
    ),
    (
        Plain::Text(file_format::AccompanimentStyle::OctaveBass.word()),
        accompaniment::MSG_OCTAVE_BASS,
    ),
    (
        Plain::Text(file_format::AccompanimentStyle::OomPah.word()),
        accompaniment::MSG_OOM_PAH,
    ),
    (
        Plain::Text(file_format::AccompanimentStyle::Ostinato.word()),
        accompaniment::MSG_OSTINATO,
    ),
    (
        Plain::Text(file_format::AccompanimentStyle::PumpingEighths.word()),
        accompaniment::MSG_PUMPING_EIGHTHS,
    ),
    (
        Plain::Text(file_format::AccompanimentStyle::RockingBrokenChord.word()),
        accompaniment::MSG_ROCKING_BROKEN_CHORD,
    ),
    (
        Plain::Text(file_format::AccompanimentStyle::ShellVoicing.word()),
        accompaniment::MSG_SHELL_VOICING,
    ),
    (
        Plain::Text(file_format::AccompanimentStyle::Stride.word()),
        accompaniment::MSG_STRIDE,
    ),
    (
        Plain::Text(file_format::AccompanimentStyle::TwoFeel.word()),
        accompaniment::MSG_TWO_FEEL,
    ),
    (
        Plain::Text(file_format::AccompanimentStyle::WalkingBass.word()),
        accompaniment::MSG_WALKING_BASS,
    ),
];

/// The choices of the field StrumDirection.
pub static STRUM_DIRECTION_CHOICES: &[Plain] = &[
    Plain::Text(file_format::StrumDirection::BY_THE_BEAT),
    Plain::Text(file_format::ChipDirection::DOWN),
    Plain::Text(file_format::ChipDirection::UP),
    Plain::Text(file_format::StrumDirection::DOWN_UP),
];

/// The choices of the field Tuning.
pub static TUNING_CHOICES: &[Plain] = &[
    Plain::Text(file_format::Tuning::STANDARD),
    Plain::Text(file_format::Tuning::DROP_D),
    Plain::Text(file_format::Tuning::OPEN_G),
    Plain::Text(file_format::Tuning::OPEN_D),
    Plain::Text(file_format::Tuning::DADGAD),
];

/// The choices of the field SingleNotes.
pub static SINGLE_NOTES_CHOICES: &[Plain] = &[
    Plain::Text(file_format::SingleNotes::LEAVE),
    Plain::Text(file_format::SingleNotes::POWER_CHORD),
    Plain::Text(file_format::SingleNotes::SCALE_CHORD),
    Plain::Text(file_format::Row::OCTAVE),
    Plain::Text(file_format::SingleNotes::THIRD_ABOVE),
    Plain::Text(file_format::SingleNotes::DOUBLE_STOP),
];

/// The choices of the field Color.
pub static COLOR_CHOICES: &[Plain] = &[
    Plain::Text(file_format::ChordColor::AS_WRITTEN),
    Plain::Text(file_format::ChordColor::ADD_9),
    Plain::Text(file_format::ChordColor::SUS_2),
    Plain::Text(file_format::ChordColor::SUS_4),
    Plain::Text(file_format::ChordColor::NO_THIRD),
];

/// The choices of the field Approach.
pub static APPROACH_CHOICES: &[Plain] = &[
    Plain::Text(file_format::InstrumentKind::OFF),
    Plain::Text(file_format::Approach::FROM_BELOW),
    Plain::Text(file_format::Approach::FROM_ABOVE),
];

/// The choices of the field AccompanimentMode.
pub static ACCOMPANIMENT_MODE_CHOICES: &[Plain] = &[
    Plain::Text(generator_names::GUITAR),
    Plain::Text(generator_names::STRUM),
    Plain::Text(generator_names::KEYS_BAND),
];

/// The choices of the field ArpOrder.
pub static ARP_ORDER_CHOICES: &[Plain] = &[
    Plain::Text(file_format::ChipDirection::UP),
    Plain::Text(file_format::ChipDirection::DOWN),
    Plain::Text(generator_names::UP_DOWN),
    Plain::Text(file_format::StrumDirection::DOWN_UP),
    Plain::Text(file_format::Direction::RANDOM),
];

/// The choices of the field OctaveJump.
pub static OCTAVE_JUMP_CHOICES: &[Plain] = &[
    Plain::Text(generator_names::AFTER_CHORD),
    Plain::Text(generator_names::AFTER_EACH_NOTE),
];

/// The choices of the field AutoChord.
pub static AUTO_CHORD_CHOICES: &[Plain] = &[
    Plain::Text(generator_names::FROM_SCALE),
    Plain::Text(file_format::Quality::MAJOR),
    Plain::Text(file_format::NamedProgression::MINOR),
    Plain::Text(file_format::Quality::AUGMENTED),
    Plain::Text(file_format::Quality::DIMINISHED),
    Plain::Text(generator_names::POWER),
];

/// The choices of the field ChordsMode.
pub static CHORDS_MODE_CHOICES: &[Plain] = &[
    Plain::Text(generator_names::VOICING),
    Plain::Text(generator_names::PROGRESSION),
    Plain::Text(generator_names::FOLLOW_PROGRESSION),
    Plain::Text(generator_names::AUTO_CHORD),
];

/// The choices of the field DriftPath.
pub static DRIFT_PATH_CHOICES: &[Plain] = &[
    Plain::Text(file_format::Direction::FORWARD),
    Plain::Text(file_format::ClipSlotSetting::LOOP),
    Plain::Text(file_format::Direction::PENDULUM),
    Plain::Text(file_format::Direction::BROWNIAN),
];

/// The choices of the field Player.
pub static PLAYER_CHOICES: &[Plain] = &[
    Plain::Text("rhythm guitarist"),
    Plain::Text(generator_names::BASSIST),
    Plain::Text(generator_names::DRUMMER),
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
    Plain::Text(generator_names::PERCUSSIONIST),
];

/// The choices of the field Activity.
pub static ACTIVITY_CHOICES: &[Plain] = &[
    Plain::Text(generator_names::SPARSE),
    Plain::Text(generator_names::LIGHT),
    Plain::Text("as written"),
    Plain::Text(generator_names::BUSY),
    Plain::Text("very busy"),
];

/// The choices of the field GivesWay.
pub static GIVES_WAY_CHOICES: &[Plain] = &[
    Plain::Text(file_format::MatrixSource::NONE),
    Plain::Text(generator_names::SOME),
    Plain::Text(generator_names::OFTEN),
    Plain::Text("plays in the gaps"),
];

/// The choices of the field MusicianAccents.
pub static MUSICIAN_ACCENTS_CHOICES: &[Plain] = &[
    Plain::Text(file_format::MatrixSource::NONE),
    Plain::Text(generator_names::DOWNBEAT),
    Plain::Text(file_format::ReadyBar::BACKBEAT),
    Plain::Text(generator_names::OFFBEATS),
];

/// The choices of the field MusicianNotes.
pub static MUSICIAN_NOTES_CHOICES: &[Plain] = &[
    Plain::Text("as written"),
    Plain::Text(file_format::ReadyBar::HELD),
    Plain::Text(file_format::Noise::SHORT),
];

/// The choices of the field Range.
pub static RANGE_CHOICES: &[Plain] = &[
    Plain::Text(file_format::FilterMode::LOW),
    Plain::Text("as written"),
    Plain::Text(file_format::FilterMode::HIGH),
];

/// The choices of the field LineBars.
pub static LINE_BARS_CHOICES: &[Plain] = &[Plain::Whole(1), Plain::Whole(2), Plain::Whole(4)];

/// The choices of the field Breath.
pub static BREATH_CHOICES: &[Plain] = &[
    Plain::Text(file_format::MatrixSource::NONE),
    Plain::Text(generator_names::QUICK),
    Plain::Text(generator_names::DEEP),
];

/// The choices of the field RiseAndFall.
pub static RISE_AND_FALL_CHOICES: &[Plain] = &[
    Plain::Text(file_format::MatrixSource::NONE),
    Plain::Text("a little"),
    Plain::Text("a lot"),
];

/// The choices of the field NoteJoin.
pub static NOTE_JOIN_CHOICES: &[Plain] = &[
    Plain::Text(generator_names::CHOPPY),
    Plain::Text("as written"),
    Plain::Text(generator_names::FLOWING),
];

/// The choices of the field GlideAmount.
pub static GLIDE_AMOUNT_CHOICES: &[Plain] = &[
    Plain::Text("1/256"),
    Plain::Text("1/128"),
    Plain::Text("1/64"),
    Plain::Text("1/32"),
    Plain::Text("1/16"),
];

/// The names of the field StrumDirection.
pub static STRUM_DIRECTION_NAMES: &[(Plain, &str)] = &[
    (
        Plain::Text(file_format::StrumDirection::BY_THE_BEAT),
        accompaniment::MSG_BY_THE_BEAT_NAME,
    ),
    (
        Plain::Text(file_format::ChipDirection::DOWN),
        file_format::ChipDirection::DOWN,
    ),
    (
        Plain::Text(file_format::ChipDirection::UP),
        file_format::ChipDirection::UP,
    ),
    (
        Plain::Text(file_format::StrumDirection::DOWN_UP),
        accompaniment::MSG_DOWN_UP_NAME,
    ),
];

/// The names of the field Tuning.
pub static TUNING_NAMES: &[(Plain, &str)] = &[
    (
        Plain::Text(file_format::Tuning::STANDARD),
        file_format::Tuning::STANDARD,
    ),
    (
        Plain::Text(file_format::Tuning::DROP_D),
        accompaniment::MSG_DROP_D_NAME,
    ),
    (
        Plain::Text(file_format::Tuning::OPEN_G),
        accompaniment::MSG_OPEN_G_NAME,
    ),
    (
        Plain::Text(file_format::Tuning::OPEN_D),
        accompaniment::MSG_OPEN_D_NAME,
    ),
    (
        Plain::Text(file_format::Tuning::DADGAD),
        accompaniment::MSG_DADGAD_NAME,
    ),
];

/// The names of the field SingleNotes.
pub static SINGLE_NOTES_NAMES: &[(Plain, &str)] = &[
    (
        Plain::Text(file_format::SingleNotes::LEAVE),
        file_format::SingleNotes::LEAVE,
    ),
    (
        Plain::Text(file_format::SingleNotes::POWER_CHORD),
        accompaniment::MSG_POWER_CHORD_NAME,
    ),
    (
        Plain::Text(file_format::SingleNotes::SCALE_CHORD),
        accompaniment::MSG_SCALE_CHORD_NAME,
    ),
    (
        Plain::Text(file_format::Row::OCTAVE),
        file_format::Row::OCTAVE,
    ),
    (
        Plain::Text(file_format::SingleNotes::THIRD_ABOVE),
        accompaniment::MSG_THIRD_ABOVE_NAME,
    ),
    (
        Plain::Text(file_format::SingleNotes::DOUBLE_STOP),
        accompaniment::MSG_DOUBLE_STOP_NAME,
    ),
];

/// The names of the field Color.
pub static COLOR_NAMES: &[(Plain, &str)] = &[
    (
        Plain::Text(file_format::ChordColor::AS_WRITTEN),
        accompaniment::MSG_AS_WRITTEN_NAME,
    ),
    (
        Plain::Text(file_format::ChordColor::ADD_9),
        accompaniment::MSG_ADD_9_NAME,
    ),
    (
        Plain::Text(file_format::ChordColor::SUS_2),
        accompaniment::MSG_SUS_2_NAME,
    ),
    (
        Plain::Text(file_format::ChordColor::SUS_4),
        accompaniment::MSG_SUS_4_NAME,
    ),
    (
        Plain::Text(file_format::ChordColor::NO_THIRD),
        accompaniment::MSG_NO_THIRD_NAME,
    ),
];

/// The names of the field Approach.
pub static APPROACH_NAMES: &[(Plain, &str)] = &[
    (
        Plain::Text(file_format::InstrumentKind::OFF),
        file_format::InstrumentKind::OFF,
    ),
    (
        Plain::Text(file_format::Approach::FROM_BELOW),
        accompaniment::MSG_FROM_BELOW_NAME,
    ),
    (
        Plain::Text(file_format::Approach::FROM_ABOVE),
        accompaniment::MSG_FROM_ABOVE_NAME,
    ),
];

/// The names of the field AccompanimentMode.
pub static ACCOMPANIMENT_MODE_NAMES: &[(Plain, &str)] = &[
    (
        Plain::Text(generator_names::GUITAR),
        accompaniment::MSG_GUITAR,
    ),
    (
        Plain::Text(generator_names::STRUM),
        accompaniment::MSG_STRUM,
    ),
    (
        Plain::Text(generator_names::KEYS_BAND),
        accompaniment::MSG_KEYS_BAND,
    ),
];

/// The names of the field OctaveJump.
pub static OCTAVE_JUMP_NAMES: &[(Plain, &str)] = &[
    (
        Plain::Text(generator_names::AFTER_CHORD),
        arp::MSG_AFTER_CHORD_NAME,
    ),
    (
        Plain::Text(generator_names::AFTER_EACH_NOTE),
        arp::MSG_AFTER_EACH_NOTE_NAME,
    ),
];

/// The names of the field AutoChord.
pub static AUTO_CHORD_NAMES: &[(Plain, &str)] = &[
    (
        Plain::Text(generator_names::FROM_SCALE),
        chords::MSG_FROM_SCALE_NAME,
    ),
    (
        Plain::Text(file_format::Quality::MAJOR),
        chords::MSG_MAJOR_NAME,
    ),
    (
        Plain::Text(file_format::NamedProgression::MINOR),
        chords::MSG_MINOR_NAME,
    ),
    (
        Plain::Text(file_format::Quality::AUGMENTED),
        chords::MSG_AUGMENTED_NAME,
    ),
    (
        Plain::Text(file_format::Quality::DIMINISHED),
        chords::MSG_DIMINISHED_NAME,
    ),
    (Plain::Text(generator_names::POWER), chords::MSG_POWER_NAME),
];

/// The names of the field ChordsMode.
pub static CHORDS_MODE_NAMES: &[(Plain, &str)] = &[
    (
        Plain::Text(generator_names::VOICING),
        chords::MSG_VOICING_NAME,
    ),
    (
        Plain::Text(generator_names::PROGRESSION),
        chords::MSG_PROGRESSION_NAME,
    ),
    (
        Plain::Text(generator_names::FOLLOW_PROGRESSION),
        chords::MSG_FOLLOW_PROGRESSION_NAME,
    ),
    (
        Plain::Text(generator_names::AUTO_CHORD),
        chords::MSG_AUTOCHORD_NAME,
    ),
];

/// The names of the field LineBars.
pub static LINE_BARS_NAMES: &[(Plain, &str)] = &[
    (Plain::Whole(1), phrasing::MSG_N_1_BAR_NAME),
    (Plain::Whole(2), phrasing::MSG_N_2_BARS_NAME),
    (Plain::Whole(4), phrasing::MSG_N_4_BARS_NAME),
];
