// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arena rock: a big chorus built to be sung back, over distorted power chords that are palm-muted in the verse and
//! ring open in the chorus, an organ filling the middle once the song lifts, a bass locked to the kick and then
//! pumping eighths, a melodic guitar solo, backing voices only at the peak, and a pre-chorus that climbs into each
//! chorus, at 110 to 145 beats a minute, in a major key three songs in four. Every list is a recipe from the subgenre
//! research note (genres/ROCK.md, "Arena Rock"), its shares and its tempo band judgment until measured.

use llamatron_model::objects::choices::musician::{GivingWay, NoteLength};
use llamatron_model::objects::song::constants::genres::{ARENA_ROCK, ROCK};
use llamatron_model::values::tables::note::NoteName;
use llamatron_music_theory::numeral::{KeyScale, FLAT_VI, FLAT_VII, I, II, III, IV, V, VI, VII};
use llamatron_strings::song_wizard::{
    MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK, MSG_WIZARD_LEAD_TRACK, MSG_WIZARD_ORGAN_TRACK,
    MSG_WIZARD_VOICES_TRACK,
};

use crate::band::{GuitarMarks, MemberStyle, MemberType, PlayerRole};
use crate::chart::SectionKind;
use crate::chorus_methods::phrase_structures::PhraseStructure;
use crate::chorus_methods::MelodyMethod;
use crate::contrast::{ContrastStrengths, PreChorusShare, Strength};
use crate::drums::DrumStyle;
use crate::energy::{EnergyCurve, SectionEnergy};
use crate::entries::{EntryOrder, FirstEntry};
use crate::form::{section, Form, FormSection};
use crate::grid::RhythmGrid;
use crate::last_chorus::LiftAllowed;
use crate::pre_chorus_styles::ROCK_ANTHEM;
use crate::shares::{share, Weighted, WeightedChoices};
use crate::solo::SoloStyle;
use crate::song_type::SongType;
use crate::subgenre::{ChordLoop, ChorusPresets, ScaleHarmony, Subgenre, TempoLimits, TypePresets};
use crate::swing::Swing;
use crate::traits::{
    bass, chords, cymbals, drum_feel, feel, fills, guitar, horns, keyboard, kick, percussion,
    scale, second_lines, snare, solos, sound, together, tune, Trait,
};
use crate::verse_tune::VerseLink;

/// The General MIDI sounds of the band, counted from 1.
const DISTORTION_GUITAR: i64 = 31;
const OVERDRIVEN_GUITAR: i64 = 30;
const ROCK_ORGAN: i64 = 19;
const VOICE_OOHS: i64 = 54;
const PICKED_BASS: i64 = 35;
/// The octaves each player's ways are written in, as llamatron counts octaves: the power chords low, the organ
/// and the voices in the middle, the lead above the tune's peak, the bass at the bottom.
const GUITAR_OCTAVE: i64 = 3;
const ORGAN_OCTAVE: i64 = 4;
const LEAD_OCTAVE: i64 = 5;
const VOICES_OCTAVE: i64 = 4;
const BASS_OCTAVE: i64 = 2;

static KEYS: [Weighted<&str>; 5] = [
    Weighted { value: NoteName::E, weight: 30.0 },
    Weighted { value: NoteName::A, weight: 25.0 },
    Weighted { value: NoteName::D, weight: 20.0 },
    Weighted { value: NoteName::G, weight: 15.0 },
    Weighted { value: NoteName::C, weight: 10.0 },
];

static MAJOR_VERSE: [Weighted<ChordLoop>; 4] = [
    Weighted { value: &[I, FLAT_VII, IV, I], weight: 30.0 },
    Weighted { value: &[I, V, VI, IV], weight: 20.0 },
    Weighted { value: &[VI, IV, I, V], weight: 25.0 },
    Weighted { value: &[I, IV, VI, V], weight: 25.0 },
];

static MAJOR_PRE_CHORUS: [Weighted<ChordLoop>; 4] = [
    Weighted { value: &[IV, V, IV, V], weight: 35.0 },
    Weighted { value: &[II, II, V, V], weight: 20.0 },
    Weighted { value: &[VI, IV, V, V], weight: 25.0 },
    Weighted { value: &[IV, IV, V, V], weight: 20.0 },
];

static MAJOR_CHORUS: [Weighted<ChordLoop>; 4] = [
    Weighted { value: &[I, V, VI, IV], weight: 30.0 },
    Weighted { value: &[I, FLAT_VII, IV, I], weight: 25.0 },
    Weighted { value: &[IV, I, V, VI], weight: 20.0 },
    Weighted { value: &[I, IV, VI, V], weight: 25.0 },
];

static MAJOR_BRIDGE: [Weighted<ChordLoop>; 3] = [
    Weighted { value: &[VI, IV, I, V], weight: 35.0 },
    Weighted { value: &[FLAT_VI, FLAT_VII, I, I], weight: 30.0 },
    Weighted { value: &[VI, V, IV, V], weight: 35.0 },
];

/// In a minor key every numeral is the minor scale's own chord: VI and VII are the major chords a step and a
/// half and a whole step under the home chord.
static MINOR_VERSE: [Weighted<ChordLoop>; 4] = [
    Weighted { value: &[I, VI, VII, I], weight: 35.0 },
    Weighted { value: &[I, VII, VI, VII], weight: 25.0 },
    Weighted { value: &[VI, VII, I, I], weight: 20.0 },
    Weighted { value: &[I, IV, VI, VII], weight: 20.0 },
];

static MINOR_PRE_CHORUS: [Weighted<ChordLoop>; 3] = [
    Weighted { value: &[VI, VII, VI, VII], weight: 40.0 },
    Weighted { value: &[IV, IV, VII, VII], weight: 30.0 },
    Weighted { value: &[IV, VI, VII, VII], weight: 30.0 },
];

static MINOR_CHORUS: [Weighted<ChordLoop>; 3] = [
    Weighted { value: &[I, VII, VI, VII], weight: 30.0 },
    Weighted { value: &[VI, VII, I, I], weight: 30.0 },
    Weighted { value: &[I, VI, III, VII], weight: 40.0 },
];

static MINOR_BRIDGE: [Weighted<ChordLoop>; 2] = [
    Weighted { value: &[IV, VI, VII, VII], weight: 50.0 },
    Weighted { value: &[VI, III, VII, VII], weight: 50.0 },
];

static HARMONY: [Weighted<ScaleHarmony>; 2] = [
    Weighted {
        value: ScaleHarmony {
            scale: KeyScale::Major,
            verse: WeightedChoices::new(&MAJOR_VERSE),
            pre_chorus: WeightedChoices::new(&MAJOR_PRE_CHORUS),
            chorus: WeightedChoices::new(&MAJOR_CHORUS),
            bridge: WeightedChoices::new(&MAJOR_BRIDGE),
            approach: V,
        },
        weight: 75.0,
    },
    Weighted {
        value: ScaleHarmony {
            scale: KeyScale::Minor,
            verse: WeightedChoices::new(&MINOR_VERSE),
            pre_chorus: WeightedChoices::new(&MINOR_PRE_CHORUS),
            chorus: WeightedChoices::new(&MINOR_CHORUS),
            bridge: WeightedChoices::new(&MINOR_BRIDGE),
            approach: VII,
        },
        weight: 25.0,
    },
];

/// The intro states the hook; a pre-chorus climbs into each chorus; the middle is a solo or a bridge; the last
/// chorus is doubled; the ending holds the last chord.
static WITH_A_SOLO: [FormSection; 11] = [
    section(SectionKind::Intro, 8),
    section(SectionKind::Verse, 16),
    section(SectionKind::PreChorus, 4),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 16),
    section(SectionKind::PreChorus, 4),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Solo, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static WITH_A_BRIDGE: [FormSection; 11] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 8),
    section(SectionKind::PreChorus, 4),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 8),
    section(SectionKind::PreChorus, 4),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Bridge, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static WITHOUT_A_PRE_CHORUS: [FormSection; 9] = [
    section(SectionKind::Intro, 8),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Solo, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static FORMS: [Weighted<Form>; 3] = [
    Weighted { value: &WITH_A_SOLO, weight: 40.0 },
    Weighted { value: &WITH_A_BRIDGE, weight: 35.0 },
    Weighted { value: &WITHOUT_A_PRE_CHORUS, weight: 25.0 },
];

static ENERGY_CURVES: [Weighted<EnergyCurve>; 3] = [
    Weighted { value: EnergyCurve::SteppedRise, weight: 60.0 },
    Weighted { value: EnergyCurve::HighEnergyChoruses, weight: 25.0 },
    Weighted { value: EnergyCurve::GradualBuild, weight: 15.0 },
];

/// The drummer: the hats closed in quarters, then in eighths, then the ride, then the hats half open on every beat;
/// the snare loud on two and four from the verse on; the kick pushing more as the song lifts.
const DRUMS: DrumStyle = DrumStyle {
    kick: [
        &kick::ONE_AND_PLAIN_THREE,
        &kick::PUSHED_AFTER_THREE,
        &kick::PUSHED_BEFORE_AND_AFTER_THREE,
        &kick::PUSHED_THREE_TIMES,
    ],
    snare: [&snare::BACKBEAT_SOFT, &snare::BACKBEAT, &snare::BACKBEAT, &snare::BACKBEAT],
    cymbals: [
        &cymbals::HATS_ON_THE_BEAT_SOFT,
        &cymbals::HATS_IN_EIGHTHS_EVEN,
        &cymbals::RIDE_IN_EIGHTHS,
        &cymbals::OPEN_HAT_ON_THE_BEAT,
    ],
    percussion: [&percussion::NO_PERCUSSION; 4],
    enters: [1, 3, 6, 8],
    gives_way: GivingWay::None,
    feel: &drum_feel::PLAYED_ON_THE_BEAT,
    fills: &fills::DOWN_THE_KIT,
};

static PLAYERS: [MemberStyle; 5] = [
    // The guitarist's strokes over the held power chord: one chord rung through the bar; palm-muted eighths,
    // the first struck open; downstrokes on every beat, ringing; and the chord pushed ahead of three, ringing.
    MemberStyle {
        role: PlayerRole::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: DISTORTION_GUITAR,
        gives_way: GivingWay::None,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Anchors,
        octave: GUITAR_OCTAVE,
        part: [
            &guitar::ONE_STRUM,
            &guitar::PALM_MUTED,
            &guitar::QUARTER_DOWNS,
            &guitar::PUSHED_DOWNS,
        ],
        guitar: Some(GuitarMarks {
            voicing: [&guitar::POWER_RINGING; 4],
            strum: &guitar::SPREAD_2_LOOSE_6,
        }),
        enters: [1, 2, 5, 8],
    },
    // The organ: out in the verses and the bridge, a pad held in the intro, quarter-note chords in the
    // pre-chorus, short beat chords in the choruses, the solo and the ending, and hammered eighths at the peak
    // (catalog: 12 and 13).
    MemberStyle {
        role: PlayerRole::Texture,
        track: MSG_WIZARD_ORGAN_TRACK,
        sound: ROCK_ORGAN,
        gives_way: GivingWay::None,
        notes: NoteLength::Held,
        player_type: MemberType::Anchors,
        octave: ORGAN_OCTAVE,
        part: [
            &keyboard::TRIAD_HELD,
            &keyboard::QUARTER_NOTE_CHORDS,
            &keyboard::SHORT_BEAT_CHORDS,
            &keyboard::HAMMERED_EIGHTHS,
        ],
        guitar: None,
        enters: [5, 6, 7, 9],
    },
    MemberStyle {
        role: PlayerRole::LeadFills,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: OVERDRIVEN_GUITAR,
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
        enters: [7, 7, 8, 9],
    },
    MemberStyle {
        role: PlayerRole::BackingHarmony,
        track: MSG_WIZARD_VOICES_TRACK,
        sound: VOICE_OOHS,
        gives_way: GivingWay::Some,
        notes: NoteLength::Held,
        player_type: MemberType::Anchors,
        octave: VOICES_OCTAVE,
        part: [&horns::OUT, &horns::OUT, &horns::OUT, &horns::HIGH_TRIAD_HELD],
        guitar: None,
        enters: [9, 9, 9, 9],
    },
    // The bass: pumping eighths that lead into each next root once the song is strong (catalog 30).
    MemberStyle {
        role: PlayerRole::Bass,
        track: MSG_WIZARD_BASS_TRACK,
        sound: PICKED_BASS,
        gives_way: GivingWay::None,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Anchors,
        octave: BASS_OCTAVE,
        part: [
            &bass::ROOT_HELD,
            &bass::ROOT_WITH_THE_KICK,
            &bass::PUMPING_EIGHTHS,
            &bass::ROOT_EIGHTHS_TO_OCTAVE,
        ],
        guitar: None,
        enters: [1, 3, 5, 7],
    },
];

/// What else makes the style, by the catalog's names.
static TRAITS: [&Trait; 16] = [
    &cymbals::CRASH_WHERE_A_SECTION_LIFTS,
    &tune::LONG_NOTES_OVER_A_FAST_BAND,
    &tune::PUSHED_HOOK,
    &tune::LOW_VERSE_HIGH_CHORUS,
    &second_lines::LEAD_ANSWERS,
    &second_lines::TUNE_IN_OCTAVES,
    &solos::SOLO_THAT_SINGS,
    &scale::MAJOR_FIVE_NOTE_SCALE,
    &chords::FLAT_SIDE_CHORDS,
    &chords::FOUR_CHORD_LOOP,
    &feel::STRAIGHT_EIGHTHS,
    &sound::DRIVEN_GUITARS,
    &sound::ORGAN_THROUGH_A_TURNING_SPEAKER,
    &sound::ECHO_ON_THE_LEAD,
    &sound::SYNTH_STRINGS_AT_THE_PEAK,
    &together::TUNES_OCTAVE_LEFT_CLEAR,
];

/// The types of song the style's songs are, with shares (judgment, from the subgenre research).
static SONG_TYPES: [Weighted<SongType>; 2] = [
    share(SongType::ContrastingVerseAndChorus, 60.0),
    share(SongType::VerseAndChorusOneProgression, 40.0),
];

/// The structures of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_STRUCTURES: [Weighted<PhraseStructure>; 3] = [
    share(PhraseStructure::Aaab, 50.0),
    share(PhraseStructure::Aaaa, 30.0),
    share(PhraseStructure::Aaba, 20.0),
];

/// The structures of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_STRUCTURES: [Weighted<PhraseStructure>; 2] =
    [share(PhraseStructure::VerseAbab, 60.0), share(PhraseStructure::VerseAaaaVariedEnding, 40.0)];

/// The orders the players come in by, with shares (judgment, from the arranging notes).
static ENTRY_ORDERS: [Weighted<EntryOrder>; 2] =
    [share(EntryOrder::ChordsBassDrums, 70.0), share(EntryOrder::ChordsDrumsBass, 30.0)];

/// The first section each player that is saved for later comes in at.
static FIRST_ENTRIES: [FirstEntry; 1] =
    [FirstEntry { track: MSG_WIZARD_LEAD_TRACK, part: SectionKind::Chorus, number: 2 }];

pub(crate) static ARENA_ROCK_PRESETS: Subgenre = Subgenre {
    genre: ROCK,
    name: ARENA_ROCK,
    tempo: TempoLimits { slowest: 110, fastest: 145 },
    keys: WeightedChoices::new(&KEYS),
    harmony: WeightedChoices::new(&HARMONY),
    song_types: WeightedChoices::new(&SONG_TYPES),
    by_type: TypePresets {
        chorus: Some(ChorusPresets {
            structures: WeightedChoices::new(&CHORUS_STRUCTURES),
            verse_structures: WeightedChoices::new(&VERSE_STRUCTURES),
            verse_link: VerseLink::Nothing,
            pre_chorus_tune: Some(&ROCK_ANTHEM),
        }),
        pre_chorus_share: Some(PreChorusShare::Usual),
        refrain_structures: None,
        twelve_bar_forms: None,
    },
    melody_method: MelodyMethod::Mixed,
    contrast: ContrastStrengths {
        register: Strength::High,
        note_density: Strength::Medium,
        sustained_notes: Strength::High,
        instrumentation: Strength::Medium,
    },
    grid: RhythmGrid::Sixteenths,
    key_change: LiftAllowed::HalfTheSongs,
    swing: Swing::Straight,
    solo: SoloStyle::Rock,
    riff: None,
    forms: WeightedChoices::new(&FORMS),
    energy: SectionEnergy {
        intro: 5,
        verse: 4,
        pre_chorus: 6,
        chorus: 7,
        bridge: 4,
        solo: 8,
        ending: 7,
        peak: 10,
    },
    energy_curves: WeightedChoices::new(&ENERGY_CURVES),
    entry_orders: WeightedChoices::new(&ENTRY_ORDERS),
    first_entries: &FIRST_ENTRIES,
    drums: DRUMS,
    players: &PLAYERS,
    traits: &TRAITS,
    tune_sound: OVERDRIVEN_GUITAR,
};
