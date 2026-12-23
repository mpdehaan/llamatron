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

use crate::band::{
    hit, BarRouting, GuitarStyle, HitTone, MemberStyle, MemberType, PlayerRole, Way,
};
use crate::chart::SectionKind;
use crate::chorus_methods::phrase_structures::PhraseStructure;
use crate::chorus_methods::twelve_bar::TwelveBarForm;
use crate::chorus_methods::MelodyMethod;
use crate::contrast::{ContrastStrengths, PreChorusShare, Strength};
use crate::drums::{DrumBar, DrumFeel, DrumStyle, FillStyle, KitPieceKind};
use crate::energy::{EnergyCurve, SectionEnergy};
use crate::form::{section, Form, FormSection};
use crate::genres::keys::GUITAR_KEYS;
use crate::genres::soul_funk::{
    PRE_CHORUS, THREE_CHORD, THREE_CHORD_BRIDGE, TWO_CHORD_BRIDGE, TWO_CHORD_VAMP,
};
use crate::genres::strokes::{MUTED_UPBEATS, ONE_STRUM, SCRATCH, SCRATCH_SPARSE};
use crate::genres::ways::{
    ANSWER_AT_THE_END, ANSWER_RISING, EIGHTH, FOUR, FOUR_AND, HORN_ANSWER_LATE, HORN_PUSH_TO_THREE,
    HORN_STAB_ON_ONE, MELODIC_BUSY_HIGH, ONE, ONE_AND, ROOT_HELD, ROOT_WITH_THE_KICK, THREE,
    THREE_AND, TRIAD_HELD, TRIAD_OFFBEATS, TWO_AND,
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
use crate::touch::{Touch, G, L, N, P, S};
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

/// The clavinet's riff: the root, the octave at once, then a burst late in the bar, the template's "clavinet riff"
/// folded onto eighths, its flat third and seventh left out.
static CLAV_RIFF: Way = Way {
    hits: &[
        hit(ONE, EIGHTH, HitTone::Root, Touch::Accent),
        hit(ONE_AND, EIGHTH, HitTone::Octave, Touch::Plain),
        hit(THREE_AND, EIGHTH, HitTone::Root, Touch::Plain),
        hit(FOUR, EIGHTH, HitTone::Third, Touch::Soft),
        hit(FOUR_AND, EIGHTH, HitTone::Fifth, Touch::Plain),
    ],
};

/// The clavinet's riff answered by a chord on the last and.
static CLAV_RIFF_ANSWERED: Way = Way {
    hits: &[
        hit(ONE, EIGHTH, HitTone::Root, Touch::Accent),
        hit(ONE_AND, EIGHTH, HitTone::Octave, Touch::Plain),
        hit(TWO_AND, EIGHTH, HitTone::Root, Touch::Soft),
        hit(THREE_AND, EIGHTH, HitTone::Root, Touch::Plain),
        hit(FOUR_AND, EIGHTH, HitTone::Triad, Touch::Accent),
    ],
};

/// The root hit hard on the one, then a root off the beat, the octave on three and the fifth late: the template's
/// "on the one then syncopated" folded onto eighths, its flat seventh left out.
static ONE_THEN_SYNCOPATED: Way = Way {
    hits: &[
        hit(ONE, EIGHTH, HitTone::Root, Touch::Accent),
        hit(TWO_AND, EIGHTH, HitTone::Root, Touch::Plain),
        hit(THREE, EIGHTH, HitTone::Octave, Touch::Plain),
        hit(FOUR_AND, EIGHTH, HitTone::Fifth, Touch::Soft),
    ],
};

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
    bars: [
        DrumBar {
            kick: &[L, N, N, N, P, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, N, P, N, L, N, P, N],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, P, N, N, N, P, N, N, N, N, N, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, N, N, L, N, N, N, N, N, N, N, L, N, N, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S, L, S, P, S, L, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, P, N, N, N, P, N, N, N, N, N, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, G, N, N, L, N, N, G, N, G, N, N, L, N, N, G],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, S, P, S, L, S, P, S, L, S, P, S, L, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, N, P, N, N, N, P, N, N, P, P, N, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, G, N, N, L, N, N, G, N, G, N, N, L, N, N, G],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, S, P, N, L, S, P, S, L, S, P, N, L, S, P, S],
            others: &[(KitPieceKind::OpenHat, &[N, N, N, P, N, N, N, N, N, N, N, P, N, N, N, N])],
        },
    ],
    enters: [1, 3, 6, 8],
    gives_way: GivingWay::None,
    feel: DrumFeel::OnTheBeat,
    second_bar: &[],
    fills: FillStyle::OneBeatSnare,
};

/// The muted guitarist: one chord rung, then scratches on the ands, then muting on the beat and sounding up on the
/// and, then the template's scratching. The retired soul rhythm player's third level: tight.
static GUITAR_STROKES: GuitarStyle = GuitarStyle {
    bars: [Some(ONE_STRUM), Some(SCRATCH_SPARSE), Some(MUTED_UPBEATS), Some(SCRATCH)],
    spread: 6,
    loose_timing: 0,
};

static PLAYERS: [MemberStyle; 5] = [
    MemberStyle {
        role: PlayerRole::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: MUTED_GUITAR,
        gives_way: GivingWay::None,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Busy,
        octave: GUITAR_OCTAVE,
        ways: [Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD), Some(&TRIAD_HELD)],
        enters: [1, 4, 7, 10],
        accompaniment: BarRouting::Guitar(&GUITAR_STROKES),
    },
    MemberStyle {
        role: PlayerRole::Chords,
        track: MSG_WIZARD_KEYS_TRACK,
        sound: CLAVINET,
        gives_way: GivingWay::Some,
        notes: NoteLength::AsWritten,
        player_type: MemberType::LeavesMostOut,
        octave: CLAVINET_OCTAVE,
        ways: [
            Some(&HORN_STAB_ON_ONE),
            Some(&TRIAD_OFFBEATS),
            Some(&CLAV_RIFF),
            Some(&CLAV_RIFF_ANSWERED),
        ],
        enters: [1, 5, 7, 9],
        accompaniment: BarRouting::AsWritten,
    },
    MemberStyle {
        role: PlayerRole::Texture,
        track: MSG_WIZARD_HORNS_TRACK,
        sound: HORNS,
        gives_way: GivingWay::Some,
        notes: NoteLength::Short,
        player_type: MemberType::LeavesMostOut,
        octave: HORNS_OCTAVE,
        ways: [None, Some(&HORN_STAB_ON_ONE), Some(&HORN_ANSWER_LATE), Some(&HORN_PUSH_TO_THREE)],
        enters: [6, 6, 7, 9],
        accompaniment: BarRouting::AsWritten,
    },
    MemberStyle {
        role: PlayerRole::LeadFills,
        track: MSG_WIZARD_LEAD_TRACK,
        sound: SAXOPHONE,
        gives_way: GivingWay::PlaysInTheGaps,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Melodic,
        octave: LEAD_OCTAVE,
        ways: [None, None, Some(&ANSWER_AT_THE_END), Some(&ANSWER_RISING)],
        enters: [1, 3, 6, 9],
        accompaniment: BarRouting::AsWritten,
    },
    MemberStyle {
        role: PlayerRole::Bass,
        track: MSG_WIZARD_BASS_TRACK,
        sound: FINGERED_BASS,
        gives_way: GivingWay::None,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Anchors,
        octave: BASS_OCTAVE,
        ways: [
            Some(&ROOT_HELD),
            Some(&ROOT_WITH_THE_KICK),
            Some(&ONE_THEN_SYNCOPATED),
            Some(&MELODIC_BUSY_HIGH),
        ],
        enters: [1, 5, 7, 10],
        accompaniment: BarRouting::AsWritten,
    },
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
    tune_sound: TUNE_GUITAR,
};
