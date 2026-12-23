// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Funk, as rough presets read from the retired soul and funk template's row: a muted guitar scratching, a clavinet
//! riffing in short bursts, horns stabbing, a saxophone taking the solo, a bass on the one then syncopated, the kick
//! off the beat with ghost notes on the snare, at 100 to 116 beats a minute, mostly on one chord, the Energy kept
//! level. The research note (genres/SOUL_FUNK.md, "Funk, More") gives every player a short part that leaves most of
//! the bar empty, all hitting the first beat hard, one chord with one move for the bridge. The template's sixteenths
//! are folded onto eighths and its swing is not written yet; its sixteen-bar verse sings the hook in its second and
//! fourth lines, and until the wizard writes refrain forms each such verse is written as a verse and a chorus twice,
//! four bars each. Every state and share is judgment.

use llamatron_model::objects::choices::musician::{GivingWay, NoteLength};
use llamatron_model::objects::song::constants::genres::{FUNK, FUNK_GENRE};
use llamatron_music_theory::numeral::{KeyScale, I, IV, V};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_HORNS_TRACK, MSG_WIZARD_KEYS_TRACK,
    MSG_WIZARD_LEAD_TRACK,
};

use crate::band::{GuitarMarks, MemberStyle, MemberType, PlayerRole};
use crate::chart::SectionKind;
use crate::chorus_methods::phrase_structures::PhraseStructure;
use crate::chorus_methods::twelve_bar::TwelveBarForm;
use crate::chorus_methods::MelodyMethod;
use crate::contrast::{ContrastStrengths, PreChorusShare, Strength};
use crate::drums::DrumStyle;
use crate::energy::{EnergyCurve, SectionEnergy};
use crate::form::{section, Form, FormSection};
use crate::genres::keys::GUITAR_KEYS;
use crate::genres::soul_funk::{
    PRE_CHORUS, THREE_CHORD, THREE_CHORD_BRIDGE, TWO_CHORD_BRIDGE, TWO_CHORD_VAMP,
};
use crate::grid::RhythmGrid;
use crate::last_chorus::LiftAllowed;
use crate::pre_chorus_styles::FUNK_AND_SOUL;
use crate::riff::{RiffKind, RiffStyle};
use crate::shares::{share, Weighted, WeightedChoices};
use crate::solo::SoloStyle;
use crate::song_type::SongType;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoLimits};
use crate::swing::Swing;
use crate::traits::{
    bass, chords, cymbals, drum_feel, feel, fills, guitar, horns, keyboard, kick, percussion,
    scale, second_lines, snare, sound, together, tune, Trait,
};
use crate::verse_tune::VerseLink;

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const MUTED_GUITAR: i64 = 29;
const CLAVINET: i64 = 8;
const HORNS: i64 = 62;
const SAXOPHONE: i64 = 67;
const FINGERED_BASS: i64 = 34;
/// The clean electric guitar that plays the tune, since llamatron has no singers (SW22).
const TUNE_GUITAR: i64 = 28;
/// The octaves each player's ways are written in.
const GUITAR_OCTAVE: i64 = 4;
const CLAVINET_OCTAVE: i64 = 4;
const HORNS_OCTAVE: i64 = 4;
const LEAD_OCTAVE: i64 = 5;
const BASS_OCTAVE: i64 = 2;
/// The bars of each half of a groove: a verse's line and its chorus's hook.
const GROOVE_BARS: usize = 4;

/// The retired template's "one chord", "two chord vamp" and "three chord"; the one chord moves to the four and the
/// five for its bridge.
static VERSE: [Weighted<ChordLoop>; 3] =
    [share(&[I, I, I, I], 55.0), share(TWO_CHORD_VAMP, 30.0), share(THREE_CHORD, 15.0)];

static BRIDGE: [Weighted<ChordLoop>; 3] = [
    share(&[IV, IV, IV, IV, V, V, V, V], 55.0),
    share(TWO_CHORD_BRIDGE, 30.0),
    share(THREE_CHORD_BRIDGE, 15.0),
];

/// The groove never leaves home to set a chorus up.
static HARMONY: [Weighted<ScaleHarmony>; 1] = [share(
    ScaleHarmony {
        scale: KeyScale::Major,
        verse: WeightedChoices::new(&VERSE),
        pre_chorus: WeightedChoices::new(&PRE_CHORUS),
        chorus: WeightedChoices::new(&VERSE),
        bridge: WeightedChoices::new(&BRIDGE),
        approach: I,
    },
    100.0,
)];

/// The retired template's "grooves with a bridge and a solo", each sixteen-bar verse written as a verse and a
/// chorus twice.
static GROOVES_WITH_A_BRIDGE_AND_A_SOLO: [FormSection; 24] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, GROOVE_BARS),
    section(SectionKind::Chorus, GROOVE_BARS),
    section(SectionKind::Verse, GROOVE_BARS),
    section(SectionKind::Chorus, GROOVE_BARS),
    section(SectionKind::Verse, GROOVE_BARS),
    section(SectionKind::Chorus, GROOVE_BARS),
    section(SectionKind::Verse, GROOVE_BARS),
    section(SectionKind::Chorus, GROOVE_BARS),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Verse, GROOVE_BARS),
    section(SectionKind::Chorus, GROOVE_BARS),
    section(SectionKind::Verse, GROOVE_BARS),
    section(SectionKind::Chorus, GROOVE_BARS),
    section(SectionKind::Solo, 8),
    section(SectionKind::Verse, GROOVE_BARS),
    section(SectionKind::Chorus, GROOVE_BARS),
    section(SectionKind::Verse, GROOVE_BARS),
    section(SectionKind::Chorus, GROOVE_BARS),
    section(SectionKind::Verse, GROOVE_BARS),
    section(SectionKind::Chorus, GROOVE_BARS),
    section(SectionKind::Verse, GROOVE_BARS),
    section(SectionKind::Chorus, GROOVE_BARS),
    section(SectionKind::Ending, 2),
];

static GROOVES_WITH_A_BRIDGE: [FormSection; 19] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, GROOVE_BARS),
    section(SectionKind::Chorus, GROOVE_BARS),
    section(SectionKind::Verse, GROOVE_BARS),
    section(SectionKind::Chorus, GROOVE_BARS),
    section(SectionKind::Verse, GROOVE_BARS),
    section(SectionKind::Chorus, GROOVE_BARS),
    section(SectionKind::Verse, GROOVE_BARS),
    section(SectionKind::Chorus, GROOVE_BARS),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Verse, GROOVE_BARS),
    section(SectionKind::Chorus, GROOVE_BARS),
    section(SectionKind::Verse, GROOVE_BARS),
    section(SectionKind::Chorus, GROOVE_BARS),
    section(SectionKind::Verse, GROOVE_BARS),
    section(SectionKind::Chorus, GROOVE_BARS),
    section(SectionKind::Verse, GROOVE_BARS),
    section(SectionKind::Chorus, GROOVE_BARS),
    section(SectionKind::Ending, 2),
];

static WITH_A_CHORUS: [FormSection; 9] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static FORMS: [Weighted<Form>; 3] = [
    share(&GROOVES_WITH_A_BRIDGE_AND_A_SOLO, 45.0),
    share(&GROOVES_WITH_A_BRIDGE, 35.0),
    share(&WITH_A_CHORUS, 20.0),
];

static ENERGY_CURVES: [Weighted<EnergyCurve>; 2] =
    [share(EnergyCurve::Steady, 55.0), share(EnergyCurve::LayeredBuild, 45.0)];

/// The drummer: the kick on one and three under the hats in quarters, in eighths; then, on sixteenths (WIZ-26.18,
/// after the drumming research), the kick on one and on the "a" of one and of two, the snare on two and four and the
/// hats in sixteenths, accented on the beat; then ghost notes on the snare's "e" and "a" around the backbeat; then the
/// hat opening on the "a" just before each backbeat and the kick adding the "and" of three.
const DRUMS: DrumStyle = DrumStyle {
    kick: [
        &kick::ONE_AND_PLAIN_THREE,
        &kick::OFF_THE_BEAT,
        &kick::OFF_THE_BEAT,
        &kick::OFF_THE_BEAT_BUSY,
    ],
    snare: [
        &snare::BACKBEAT,
        &snare::BACKBEAT,
        &snare::BACKBEAT_WITH_SIXTEENTH_GHOSTS,
        &snare::BACKBEAT_WITH_SIXTEENTH_GHOSTS,
    ],
    cymbals: [
        &cymbals::HATS_ON_THE_BEAT,
        &cymbals::HATS_IN_SIXTEENTHS,
        &cymbals::HATS_IN_SIXTEENTHS,
        &cymbals::HATS_IN_SIXTEENTHS_WITH_BREATHS,
    ],
    percussion: [
        &percussion::NO_PERCUSSION,
        &percussion::NO_PERCUSSION,
        &percussion::NO_PERCUSSION,
        &percussion::OPEN_HAT_BARKS,
    ],
    enters: [1, 3, 6, 8],
    gives_way: GivingWay::None,
    feel: &drum_feel::PLAYED_ON_THE_BEAT,
    fills: &fills::SNARE_FOR_A_BEAT,
};

static PLAYERS: [MemberStyle; 5] = [
    // The muted guitarist: one chord rung, then scratches on the ands, then muting on the beat and sounding up
    // on the and, then the template's scratching. The retired soul rhythm player's third level: tight.
    MemberStyle {
        role: PlayerRole::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: MUTED_GUITAR,
        gives_way: GivingWay::None,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Busy,
        octave: GUITAR_OCTAVE,
        part: [
            &guitar::ONE_STRUM,
            &guitar::SCRATCH_SPARSE,
            &guitar::MUTED_UPBEATS,
            &guitar::SCRATCH,
        ],
        guitar: Some(GuitarMarks {
            voicing: [&guitar::TRIAD_RINGING; 4],
            strum: &guitar::SPREAD_6_LOOSE_0,
        }),
        enters: [1, 4, 7, 10],
    },
    MemberStyle {
        role: PlayerRole::Chords,
        track: MSG_WIZARD_KEYS_TRACK,
        sound: CLAVINET,
        gives_way: GivingWay::Some,
        notes: NoteLength::AsWritten,
        player_type: MemberType::LeavesMostOut,
        octave: CLAVINET_OCTAVE,
        part: [
            &keyboard::CHORD_ON_ONE,
            &keyboard::TRIAD_OFFBEATS,
            &keyboard::CLAV_RIFF,
            &keyboard::CLAV_RIFF_ANSWERED,
        ],
        guitar: None,
        enters: [1, 5, 7, 9],
    },
    MemberStyle {
        role: PlayerRole::Texture,
        track: MSG_WIZARD_HORNS_TRACK,
        sound: HORNS,
        gives_way: GivingWay::Some,
        notes: NoteLength::Short,
        player_type: MemberType::LeavesMostOut,
        octave: HORNS_OCTAVE,
        part: [
            &horns::OUT,
            &horns::HORN_STAB_ON_ONE,
            &horns::HORN_ANSWER_LATE,
            &horns::HORN_PUSH_TO_THREE,
        ],
        guitar: None,
        enters: [6, 6, 7, 9],
    },
    MemberStyle {
        role: PlayerRole::LeadFills,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: SAXOPHONE,
        gives_way: GivingWay::PlaysInTheGaps,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Melodic,
        octave: LEAD_OCTAVE,
        part: [
            &second_lines::OUT,
            &second_lines::OUT,
            &second_lines::ANSWER_AT_THE_END,
            &second_lines::ANSWER_RISING,
        ],
        guitar: None,
        enters: [1, 3, 6, 9],
    },
    MemberStyle {
        role: PlayerRole::Bass,
        track: MSG_WIZARD_BASS_TRACK,
        sound: FINGERED_BASS,
        gives_way: GivingWay::None,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Anchors,
        octave: BASS_OCTAVE,
        part: [
            &bass::ROOT_HELD,
            &bass::ROOT_WITH_THE_KICK,
            &bass::ONE_THEN_SYNCOPATED,
            &bass::MELODIC_BUSY_HIGH,
        ],
        guitar: None,
        enters: [1, 5, 7, 10],
    },
];

/// What else makes the style, by the catalog's names.
static TRAITS: [&Trait; 16] = [
    &snare::GHOST_NOTES,
    &cymbals::OPEN_HAT_BARKS,
    &drum_feel::SNARE_BEHIND_THE_BEAT,
    &guitar::SMALL_CHORDS_ON_THE_TOP_STRINGS,
    &tune::TITLE_AND_ANSWER,
    &tune::PUSHED_HOOK,
    &tune::CHANT,
    &second_lines::HORNS_ANSWER,
    &scale::BLUE_NOTES,
    &chords::NINTH_CHORDS,
    &chords::ONE_CHORD,
    &feel::LIGHT_SWING_ON_THE_SIXTEENTHS,
    &sound::CLEAN_GUITAR,
    &sound::DRY_AND_SHORT,
    &together::PARTS_IN_EACH_OTHERS_GAPS,
    &together::EVERYONE_ON_BEAT_ONE,
];

/// The types of song the style's songs are, with shares (judgment, from the subgenre research).
static SONG_TYPES: [Weighted<SongType>; 1] = [share(SongType::GrooveAndChant, 100.0)];

/// The structures of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_STRUCTURES: [Weighted<PhraseStructure>; 1] = [share(PhraseStructure::Chant, 100.0)];

/// The structures of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_STRUCTURES: [Weighted<PhraseStructure>; 2] =
    [share(PhraseStructure::AlternatingRefrain, 60.0), share(PhraseStructure::EndsOnRefrain, 40.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Weighted<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The structures of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::VerseAaaaVariedEnding, 100.0)];

pub(crate) static FUNK_PRESETS: Subgenre = Subgenre {
    genre: FUNK_GENRE,
    name: FUNK,
    tempo: TempoLimits { slowest: 100, fastest: 116 },
    keys: WeightedChoices::new(&GUITAR_KEYS),
    harmony: WeightedChoices::new(&HARMONY),
    song_types: WeightedChoices::new(&SONG_TYPES),
    melody_method: MelodyMethod::PhraseBased,
    chorus_structures: WeightedChoices::new(&CHORUS_STRUCTURES),
    refrain_structures: WeightedChoices::new(&REFRAIN_STRUCTURES),
    verse_structures: WeightedChoices::new(&VERSE_STRUCTURES),
    verse_link: VerseLink::SimplifiedHook,
    pre_chorus_tune: Some(&FUNK_AND_SOUL),
    contrast: ContrastStrengths {
        register: Strength::None,
        note_density: Strength::Low,
        sustained_notes: Strength::None,
        instrumentation: Strength::Low,
    },
    pre_chorus_share: PreChorusShare::Never,
    grid: RhythmGrid::Sixteenths,
    key_change: LiftAllowed::Never,
    swing: Swing::Sixteenths(54),
    solo: SoloStyle::Soul,
    twelve_bar_forms: WeightedChoices::new(&TWELVE_BAR_FORMS),
    riff: Some(RiffStyle { role: PlayerRole::Bass, kind: RiffKind::BassGroove }),
    forms: WeightedChoices::new(&FORMS),
    energy: SectionEnergy {
        intro: 6,
        verse: 7,
        pre_chorus: 7,
        chorus: 7,
        bridge: 8,
        solo: 6,
        ending: 7,
        peak: 8,
    },
    energy_curves: WeightedChoices::new(&ENERGY_CURVES),
    drums: DRUMS,
    players: &PLAYERS,
    traits: &TRAITS,
    tune_sound: TUNE_GUITAR,
};
