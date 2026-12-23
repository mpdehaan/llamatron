// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Punk, as rough presets read from the retired rock template's row: an overdriven guitar downpicking every eighth,
//! palm-muted in the verse and open in the chorus, opening out to full chords at the top, roots in eighths on the
//! bass, the hats in eighths and the kick on one, three and the and of three, no solo, at 155 to 185 beats a minute,
//! in major keys. The research note (genres/ROCK.md, "Punk" and "Pop punk") gives fast, everyone at once, few fills,
//! no ghost notes, a hard stop, hardly a solo, and power chords downpicked, muted in verses and opened in choruses;
//! the shares, the drummer's states and the tempo band are judgment, the band narrowed from the retired template's 170
//! to 200 toward mid-tempo pop punk.

use llamatron_model::file::constants::file_format::AccompanimentStyle;
use llamatron_model::objects::choices::musician::{GivingWay, NoteLength};
use llamatron_model::objects::song::constants::genres::{PUNK, ROCK};
use llamatron_music_theory::numeral::{KeyScale, FLAT_III, FLAT_VII, I, IV, V, VI};
use llamatron_strings::song_wizard::{MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK};

use crate::band::{BarRouting, GuitarStyle, KeysBandStyle, MemberStyle, MemberType, PlayerRole};
use crate::chart::SectionKind;
use crate::chorus_methods::phrase_structures::PhraseStructure;
use crate::chorus_methods::twelve_bar::TwelveBarForm;
use crate::chorus_methods::MelodyMethod;
use crate::contrast::{ContrastStrengths, PreChorusShare, Strength};
use crate::drums::{DrumBar, DrumFeel, DrumStyle, FillStyle, KitPieceKind};
use crate::energy::{EnergyCurve, SectionEnergy};
use crate::form::{section, Form, FormSection};
use crate::genres::keys::GUITAR_KEYS;
use crate::genres::strokes::{EIGHTH_DOWNS, ONE_STRUM, PALM_MUTED};
use crate::genres::ways::{
    POWER_RINGING, ROOT_EIGHTHS, ROOT_EIGHTHS_TO_OCTAVE, ROOT_HELD, ROOT_QUARTERS, TRIAD_HELD,
};
use crate::grid::RhythmGrid;
use crate::last_chorus::LiftAllowed;
use crate::pre_chorus_styles::POP_PUNK;
use crate::shares::{share, Weighted, WeightedChoices};
use crate::solo::SoloStyle;
use crate::song_type::SongType;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoLimits};
use crate::swing::Swing;
use crate::touch::{L, N, P, S};
use crate::verse_tune::VerseLink;

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const OVERDRIVEN_GUITAR: i64 = 30;
const FINGERED_BASS: i64 = 34;
/// The clean electric guitar that plays the tune, since llamatron has no singers (SW22).
const TUNE_GUITAR: i64 = 28;
/// The octaves each player's ways are written in, from the retired template's roles.
const GUITAR_OCTAVE: i64 = 3;
const BASS_OCTAVE: i64 = 2;

/// The retired template's "three chord", "one and four", "flat three climb" and "one five six four".
static VERSE: [Weighted<ChordLoop>; 4] = [
    share(&[I, IV, I, V], 40.0),
    share(&[I, IV, I, IV], 20.0),
    share(&[I, FLAT_III, IV, I], 20.0),
    share(&[I, IV, VI, V], 20.0),
];

static PRE_CHORUS: [Weighted<ChordLoop>; 1] = [share(&[IV, IV, V, V], 100.0)];

static CHORUS: [Weighted<ChordLoop>; 4] = [
    share(&[IV, V, I, I], 40.0),
    share(&[IV, I, V, I], 20.0),
    share(&[I, FLAT_VII, IV, IV], 20.0),
    share(&[I, V, VI, IV], 20.0),
];

static BRIDGE: [Weighted<ChordLoop>; 3] =
    [share(&[IV, I, IV, V], 50.0), share(&[V, IV, V, IV], 25.0), share(&[VI, IV, I, V], 25.0)];

static HARMONY: [Weighted<ScaleHarmony>; 1] = [share(
    ScaleHarmony {
        scale: KeyScale::Major,
        verse: WeightedChoices::new(&VERSE),
        pre_chorus: WeightedChoices::new(&PRE_CHORUS),
        chorus: WeightedChoices::new(&CHORUS),
        bridge: WeightedChoices::new(&BRIDGE),
        approach: V,
    },
    100.0,
)];

/// The retired template's two forms without a solo, with its sixteen-bar verse; its form with a short solo is left
/// out, since its row plays no solo.
static WITH_A_BRIDGE: [FormSection; 9] = [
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

static SHORT: [FormSection; 7] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Verse, 16),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Chorus, 8),
    section(SectionKind::Ending, 2),
];

static FORMS: [Weighted<Form>; 2] = [share(&WITH_A_BRIDGE, 55.0), share(&SHORT, 45.0)];

static ENERGY_CURVES: [Weighted<EnergyCurve>; 2] =
    [share(EnergyCurve::HighEnergyChoruses, 60.0), share(EnergyCurve::Steady, 40.0)];

/// The drummer: the hats in quarters with the kick on one and three, then the template's hats in eighths and kick,
/// then the two-beat (the kick on every beat, the snare on every and) over loose half-open hats, then the same harder
/// (the drumming research, verified: punk's two-beat groove; the drumming styles: half-open hats, not closed).
/// General MIDI has no half-open hat: the open hat stands for it.
const DRUMS: DrumStyle = DrumStyle {
    bars: [
        DrumBar {
            kick: &[L, N, N, N, L, N, N, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::ClosedHat,
            cymbal_beats: &[L, N, P, N, L, N, P, N],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, P, N, L, N, P, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: KitPieceKind::OpenHat,
            cymbal_beats: &[P, S, P, S, P, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, L, N, L, N, L, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, L, N, L, N, L, N, L],
            cymbal: KitPieceKind::OpenHat,
            cymbal_beats: &[P, S, P, S, P, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, L, N, L, N, L, N],
            backbeat: KitPieceKind::Snare,
            backbeat_beats: &[N, L, N, L, N, L, N, L],
            cymbal: KitPieceKind::OpenHat,
            cymbal_beats: &[L, P, L, P, L, P, L, P],
            others: &[],
        },
    ],
    enters: [1, 5, 7, 9],
    gives_way: GivingWay::None,
    feel: DrumFeel::Pushed,
    second_bar: &[],
    fills: FillStyle::DownTheKit,
};

/// The guitarist: one chord rung, then palm-muted eighths, then open downstrokes on power chords, then open
/// downstrokes on full chords. The retired rock rhythm player's first level: tight.
static GUITAR: GuitarStyle = GuitarStyle {
    bars: [Some(ONE_STRUM), Some(PALM_MUTED), Some(EIGHTH_DOWNS), Some(EIGHTH_DOWNS)],
    spread: 4,
    loose_timing: 0,
};

/// The bass: the root in eighths as written, then pumping eighths that lead into each next root (catalog 30).
static BASS_FIGURES: KeysBandStyle =
    KeysBandStyle { styles: [None, None, Some(AccompanimentStyle::PumpingEighths), None] };

static PLAYERS: [MemberStyle; 2] = [
    MemberStyle {
        role: PlayerRole::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: OVERDRIVEN_GUITAR,
        gives_way: GivingWay::None,
        notes: NoteLength::AsWritten,
        player_type: MemberType::Anchors,
        octave: GUITAR_OCTAVE,
        ways: [Some(&POWER_RINGING), Some(&POWER_RINGING), Some(&POWER_RINGING), Some(&TRIAD_HELD)],
        enters: [1, 4, 8, 9],
        accompaniment: BarRouting::Guitar(&GUITAR),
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
            Some(&ROOT_QUARTERS),
            Some(&ROOT_EIGHTHS),
            Some(&ROOT_HELD),
            Some(&ROOT_EIGHTHS_TO_OCTAVE),
        ],
        enters: [1, 4, 7, 9],
        accompaniment: BarRouting::KeysBand(&BASS_FIGURES),
    },
];

/// The types of song the style's songs are, with shares (judgment, from the subgenre research).
static SONG_TYPES: [Weighted<SongType>; 2] = [
    share(SongType::ContrastingVerseAndChorus, 60.0),
    share(SongType::VerseAndChorusOneProgression, 40.0),
];

/// The structures of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_STRUCTURES: [Weighted<PhraseStructure>; 3] = [
    share(PhraseStructure::Aaaa, 50.0),
    share(PhraseStructure::Aabb, 30.0),
    share(PhraseStructure::Aaba, 20.0),
];

/// The structures of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::EndsOnRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Weighted<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The structures of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_STRUCTURES: [Weighted<PhraseStructure>; 1] =
    [share(PhraseStructure::VerseAabb, 100.0)];

pub(crate) static PUNK_PRESETS: Subgenre = Subgenre {
    genre: ROCK,
    name: PUNK,
    tempo: TempoLimits { slowest: 155, fastest: 185 },
    keys: WeightedChoices::new(&GUITAR_KEYS),
    harmony: WeightedChoices::new(&HARMONY),
    song_types: WeightedChoices::new(&SONG_TYPES),
    melody_method: MelodyMethod::PhraseBased,
    chorus_structures: WeightedChoices::new(&CHORUS_STRUCTURES),
    refrain_structures: WeightedChoices::new(&REFRAIN_STRUCTURES),
    verse_structures: WeightedChoices::new(&VERSE_STRUCTURES),
    verse_link: VerseLink::Nothing,
    pre_chorus_tune: Some(&POP_PUNK),
    contrast: ContrastStrengths {
        register: Strength::High,
        note_density: Strength::None,
        sustained_notes: Strength::High,
        instrumentation: Strength::Medium,
    },
    pre_chorus_share: PreChorusShare::Often,
    grid: RhythmGrid::Sixteenths,
    key_change: LiftAllowed::Never,
    swing: Swing::Straight,
    solo: SoloStyle::Rock,
    twelve_bar_forms: WeightedChoices::new(&TWELVE_BAR_FORMS),
    riff: None,
    forms: WeightedChoices::new(&FORMS),
    energy: SectionEnergy {
        intro: 7,
        verse: 7,
        pre_chorus: 8,
        chorus: 9,
        bridge: 6,
        solo: 8,
        ending: 9,
        peak: 9,
    },
    energy_curves: WeightedChoices::new(&ENERGY_CURVES),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: TUNE_GUITAR,
};
