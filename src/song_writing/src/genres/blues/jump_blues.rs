// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Jump blues, as rough presets read from the retired blues template's row: twelve-bar choruses with the six, two and
//! five leading home, horns riffing behind the singer, a saxophone answering and taking the solos in pairs, a walking
//! bass, the drums on a swing ride, at 160 to 180 beats a minute, in major keys. The research note (genres/BLUES.md)
//! gives fast, swung, horns riffing behind the singer. The band and the drums play on triplets, swung; the
//! turnaround's two chords a bar are not written yet. Every state and share is judgment.

use llamatron_model::objects::choices::musician::{GivingWay, NoteLength};
use llamatron_model::objects::song::constants::genres::{BLUES, JUMP_BLUES};
use llamatron_music_theory::numeral::KeyScale;
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_HORNS_TRACK, MSG_WIZARD_LEAD_TRACK,
};

use crate::band::{MemberStyle, MemberType, PlayerRole};
use crate::chart::SectionKind;
use crate::chorus_methods::phrase_structures::PhraseStructure;
use crate::chorus_methods::twelve_bar::TwelveBarForm;
use crate::chorus_methods::MelodyMethod;
use crate::contrast::{ContrastStrengths, PreChorusShare, Strength};
use crate::drums::DrumStyle;
use crate::energy::{EnergyCurve, SectionEnergy};
use crate::form::{section, Form, FormSection};
use crate::genres::blues::{APPROACH, BRIDGE, PRE_CHORUS, QUICK_CHANGE, TWO_FIVE};
use crate::genres::keys::HORN_KEYS;
use crate::grid::RhythmGrid;
use crate::last_chorus::LiftAllowed;
use crate::shares::{share, Weighted, WeightedChoices};
use crate::solo::SoloStyle;
use crate::song_type::SongType;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoLimits};
use crate::swing::Swing;
use crate::traits::{
    bass, chords, cymbals, drum_feel, feel, fills, guitar, horns, keyboard, kick, percussion,
    scale, second_lines, snare, solos, sound, tune, Trait,
};
use crate::verse_tune::VerseLink;

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const HORNS: i64 = 62;
const SAXOPHONE: i64 = 67;
const UPRIGHT_BASS: i64 = 33;
/// The clean electric guitar that plays the tune, since llamatron has no singers (SW22).
const TUNE_GUITAR: i64 = 28;
/// The octaves each player's ways are written in.
const HORNS_OCTAVE: i64 = 4;
const LEAD_OCTAVE: i64 = 5;
const BASS_OCTAVE: i64 = 2;

static CHORUSES: [Weighted<ChordLoop>; 2] = [share(TWO_FIVE, 65.0), share(QUICK_CHANGE, 35.0)];

static HARMONY: [Weighted<ScaleHarmony>; 1] = [share(
    ScaleHarmony {
        scale: KeyScale::Major,
        verse: WeightedChoices::new(&CHORUSES),
        pre_chorus: WeightedChoices::new(&PRE_CHORUS),
        chorus: WeightedChoices::new(&CHORUSES),
        bridge: WeightedChoices::new(&BRIDGE),
        approach: APPROACH,
    },
    100.0,
)];

/// The retired template's forms, every chorus and solo twelve bars.
static TWO_PAIRS_OF_SOLOS: [FormSection; 11] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Ending, 2),
];

static TWO_SOLOS_TOGETHER: [FormSection; 8] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Ending, 2),
];

static FORMS: [Weighted<Form>; 2] =
    [share(&TWO_PAIRS_OF_SOLOS, 55.0), share(&TWO_SOLOS_TOGETHER, 45.0)];

static ENERGY_CURVES: [Weighted<EnergyCurve>; 2] =
    [share(EnergyCurve::SteppedRise, 60.0), share(EnergyCurve::HighEnergyChoruses, 40.0)];

/// The drummer: the template's swing ride over a feathered kick, then the snare on two and four, then the snare
/// harder with the kick firm, then the hats half open in place of the ride.
const DRUMS: DrumStyle = DrumStyle {
    kick: [
        &kick::FEATHERED_LEANING_ON_ONE_AND_THREE,
        &kick::FEATHERED_LEANING_ON_ONE_AND_THREE,
        &kick::FOUR_LEANING_ON_ONE_AND_THREE,
        &kick::FOUR_LEANING_ON_ONE_AND_THREE,
    ],
    snare: [
        &snare::SIDE_STICK_SOFT,
        &snare::BACKBEAT_EVEN,
        &snare::BACKBEAT_WITH_A_NOTE_BEFORE_FOUR,
        &snare::BACKBEAT_WITH_A_NOTE_BEFORE_FOUR,
    ],
    cymbals: [
        &cymbals::SWUNG_RIDE,
        &cymbals::SWUNG_RIDE,
        &cymbals::SWUNG_RIDE_LOUDER,
        &cymbals::SWUNG_OPEN_HAT,
    ],
    percussion: [&percussion::NO_PERCUSSION; 4],
    enters: [1, 4, 6, 8],
    gives_way: GivingWay::None,
    feel: &drum_feel::LAID_BACK,
    fills: &fills::DOWN_THE_KIT,
};

static PLAYERS: [MemberStyle; 3] = [
    MemberStyle {
        role: PlayerRole::Chords,
        track: MSG_WIZARD_HORNS_TRACK,
        sound: HORNS,
        gives_way: GivingWay::Some,
        notes: NoteLength::Short,
        player_type: MemberType::Anchors,
        octave: HORNS_OCTAVE,
        part: [
            &horns::TRIAD_HELD,
            &horns::HORN_RIFF,
            &horns::HORN_ANSWER_LATE,
            &horns::HORN_PUSH_TO_THREE,
        ],
        guitar: None,
        enters: [1, 4, 6, 8],
    },
    MemberStyle {
        role: PlayerRole::LeadFills,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: SAXOPHONE,
        gives_way: GivingWay::PlaysInTheGaps,
        notes: NoteLength::AsWritten,
        player_type: MemberType::ShowsOff,
        octave: LEAD_OCTAVE,
        part: [
            &second_lines::OUT,
            &second_lines::ANSWER_AT_THE_END,
            &second_lines::ANSWER_FALLING,
            &second_lines::ANSWER_RISING,
        ],
        guitar: None,
        enters: [1, 3, 6, 9],
    },
    // The bass: the two-feel while light, then a walking line into each next root, then the walk down and the
    // boogie as written (catalog: walking, 29).
    MemberStyle {
        role: PlayerRole::Bass,
        track: MSG_WIZARD_BASS_TRACK,
        sound: UPRIGHT_BASS,
        gives_way: GivingWay::None,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Anchors,
        octave: BASS_OCTAVE,
        part: [
            &bass::TWO_FEEL,
            &bass::WALKING_TO_EACH_CHORD,
            &bass::WALKING_DOWN,
            &bass::BOOGIE_UP_AND_BACK,
        ],
        guitar: None,
        enters: [1, 4, 6, 9],
    },
];

/// What else makes the style, by the catalog's names.
static TRAITS: [&Trait; 16] = [
    &fills::FILLS_IN_TRIPLETS,
    &bass::LEAD_IN_NOTES,
    &guitar::FOUR_TO_THE_BAR,
    &keyboard::ANSWERING_CHORDS,
    &keyboard::BOOGIE_PIANO,
    &tune::TWELVE_BAR_CALL,
    &tune::TITLE_AND_ANSWER,
    &second_lines::LEAD_ANSWERS,
    &second_lines::HORNS_ANSWER,
    &solos::ONE_LICK_REPEATED,
    &solos::TWO_PLAYERS_TRADE,
    &scale::MAJOR_FIVE_NOTE_SCALE,
    &chords::SEVENTH_CHORDS,
    &chords::CHAIN_OF_DOMINANTS,
    &feel::SWING,
    &sound::CLEAN_GUITAR,
];

/// The types of song the style's songs are, with shares (judgment, from the subgenre research).
static SONG_TYPES: [Weighted<SongType>; 1] = [share(SongType::TwelveBar, 100.0)];

/// The structures of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_STRUCTURES: [Weighted<PhraseStructure>; 1] = [share(PhraseStructure::Aaba, 100.0)];

/// The structures of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::EndsOnRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Weighted<TwelveBarForm>; 2] =
    [share(TwelveBarForm::RiffChorus, 60.0), share(TwelveBarForm::StopTimeRefrain, 40.0)];

/// The structures of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::VerseAbab, 100.0)];

pub(crate) static JUMP_BLUES_PRESETS: Subgenre = Subgenre {
    genre: BLUES,
    name: JUMP_BLUES,
    tempo: TempoLimits { slowest: 160, fastest: 180 },
    keys: WeightedChoices::new(&HORN_KEYS),
    harmony: WeightedChoices::new(&HARMONY),
    song_types: WeightedChoices::new(&SONG_TYPES),
    melody_method: MelodyMethod::PhraseBased,
    chorus_structures: WeightedChoices::new(&CHORUS_STRUCTURES),
    refrain_structures: WeightedChoices::new(&REFRAIN_STRUCTURES),
    verse_structures: WeightedChoices::new(&VERSE_STRUCTURES),
    verse_link: VerseLink::SimplifiedHook,
    pre_chorus_tune: None,
    contrast: ContrastStrengths {
        register: Strength::None,
        note_density: Strength::None,
        sustained_notes: Strength::None,
        instrumentation: Strength::Low,
    },
    pre_chorus_share: PreChorusShare::Never,
    grid: RhythmGrid::Triplets,
    key_change: LiftAllowed::Never,
    swing: Swing::Straight,
    solo: SoloStyle::Blues,
    twelve_bar_forms: WeightedChoices::new(&TWELVE_BAR_FORMS),
    riff: None,
    forms: WeightedChoices::new(&FORMS),
    energy: SectionEnergy {
        intro: 5,
        verse: 5,
        pre_chorus: 5,
        chorus: 5,
        bridge: 5,
        solo: 6,
        ending: 8,
        peak: 9,
    },
    energy_curves: WeightedChoices::new(&ENERGY_CURVES),
    drums: DRUMS,
    players: &PLAYERS,
    traits: &TRAITS,
    tune_sound: TUNE_GUITAR,
};
