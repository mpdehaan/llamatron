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

use llamatron_music_theory::numeral::{KeyScale, FLAT_III, FLAT_VII, I, IV, V, VI};
use llamatron_names::file_format::AccompanimentStyle;
use llamatron_names::generator_names::{BASSIST, RHYTHM_GUITARIST};
use llamatron_names::genre_names::{PUNK, ROCK};
use llamatron_strings::song_wizard::{MSG_WIZARD_BASS_TRACK, MSG_WIZARD_GUITAR_TRACK};

use crate::band::{Accompaniment, GuitarStyle, Job, KeysBandStyle, PlayerStyle, PlayerType};
use crate::chart::Part;
use crate::chorus_methods::plans::LinePlan;
use crate::chorus_methods::twelve_bar::TwelveBarForm;
use crate::chorus_methods::ChorusWriter;
use crate::contrast::{ContrastStrengths, PreChorusShare, Strength};
use crate::drums::{Drum, DrumBar, DrumFeel, DrumStyle, FillStyle};
use crate::energy::{Arc, PartEnergy};
use crate::form::{section, Form, FormSection};
use crate::genres::keys::GUITAR_KEYS;
use crate::genres::strokes::{EIGHTH_DOWNS, ONE_STRUM, PALM_MUTED};
use crate::genres::ways::{
    POWER_RINGING, ROOT_EIGHTHS, ROOT_EIGHTHS_TO_OCTAVE, ROOT_HELD, ROOT_QUARTERS, TRIAD_HELD,
};
use crate::grid::Grid;
use crate::last_chorus::KeyChange;
use crate::pre_chorus_styles::POP_PUNK;
use crate::shares::{share, Share, Shares};
use crate::solo::SoloStyle;
use crate::song_kind::SongKind;
use crate::subgenre::{ChordLoop, ScaleHarmony, Subgenre, TempoBand};
use crate::swing::Swing;
use crate::touch::{L, N, P, S};
use crate::verse_tune::Thread;

/// The General MIDI sounds of the retired template's sounds map, counted from 1.
const OVERDRIVEN_GUITAR: i64 = 30;
const FINGERED_BASS: i64 = 34;
/// The clean electric guitar that plays the tune, since llamatron has no singers (SW22).
const TUNE_GUITAR: i64 = 28;
/// The octaves each player's ways are written in, from the retired template's roles.
const GUITAR_OCTAVE: i64 = 3;
const BASS_OCTAVE: i64 = 2;

/// The retired template's "three chord", "one and four", "flat three climb" and "one five six four".
static VERSE: [Share<ChordLoop>; 4] = [
    share(&[I, IV, I, V], 40.0),
    share(&[I, IV, I, IV], 20.0),
    share(&[I, FLAT_III, IV, I], 20.0),
    share(&[I, IV, VI, V], 20.0),
];

static PRE_CHORUS: [Share<ChordLoop>; 1] = [share(&[IV, IV, V, V], 100.0)];

static CHORUS: [Share<ChordLoop>; 4] = [
    share(&[IV, V, I, I], 40.0),
    share(&[IV, I, V, I], 20.0),
    share(&[I, FLAT_VII, IV, IV], 20.0),
    share(&[I, V, VI, IV], 20.0),
];

static BRIDGE: [Share<ChordLoop>; 3] = [
    share(&[IV, I, IV, V], 50.0),
    share(&[V, IV, V, IV], 25.0),
    share(&[VI, IV, I, V], 25.0),
];

static HARMONY: [Share<ScaleHarmony>; 1] = [share(
    ScaleHarmony {
        scale: KeyScale::Major,
        verse: Shares::new(&VERSE),
        pre_chorus: Shares::new(&PRE_CHORUS),
        chorus: Shares::new(&CHORUS),
        bridge: Shares::new(&BRIDGE),
        approach: V,
    },
    100.0,
)];

/// The retired template's two forms without a solo, with its sixteen-bar verse; its form with a short solo is left
/// out, since its row plays no solo.
static WITH_A_BRIDGE: [FormSection; 9] = [
    section(Part::Intro, 4),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Bridge, 8),
    section(Part::Chorus, 8),
    section(Part::Chorus, 8),
    section(Part::Ending, 2),
];

static SHORT: [FormSection; 7] = [
    section(Part::Intro, 4),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Verse, 16),
    section(Part::Chorus, 8),
    section(Part::Chorus, 8),
    section(Part::Ending, 2),
];

static FORMS: [Share<Form>; 2] = [share(&WITH_A_BRIDGE, 55.0), share(&SHORT, 45.0)];

static ARCS: [Share<Arc>; 2] = [share(Arc::LoudChoruses, 60.0), share(Arc::Level, 40.0)];

/// The drummer: the hats in quarters with the kick on one and three, then the template's hats in eighths and kick,
/// then the two-beat (the kick on every beat, the snare on every and) over loose half-open hats, then the same harder
/// (the drumming research, verified: punk's two-beat groove; the drumming styles: half-open hats, not closed).
/// General MIDI has no half-open hat: the open hat stands for it.
const DRUMS: DrumStyle = DrumStyle {
    bars: [
        DrumBar {
            kick: &[L, N, N, N, L, N, N, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::ClosedHat,
            cymbal_beats: &[L, N, P, N, L, N, P, N],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, P, N, L, N, P, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, N, L, N, N, N, L, N],
            cymbal: Drum::OpenHat,
            cymbal_beats: &[P, S, P, S, P, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, L, N, L, N, L, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, L, N, L, N, L, N, L],
            cymbal: Drum::OpenHat,
            cymbal_beats: &[P, S, P, S, P, S, P, S],
            others: &[],
        },
        DrumBar {
            kick: &[L, N, L, N, L, N, L, N],
            backbeat: Drum::Snare,
            backbeat_beats: &[N, L, N, L, N, L, N, L],
            cymbal: Drum::OpenHat,
            cymbal_beats: &[L, P, L, P, L, P, L, P],
            others: &[],
        },
    ],
    enters: [1, 5, 7, 9],
    feel: DrumFeel::Pushed,
    second_bar: &[],
    fills: FillStyle::DownTheKit,
};

/// The guitarist: one chord rung, then palm-muted eighths, then open downstrokes on power chords, then open
/// downstrokes on full chords. The retired rock rhythm player's first level: tight.
static GUITAR: GuitarStyle = GuitarStyle {
    bars: [
        Some(ONE_STRUM),
        Some(PALM_MUTED),
        Some(EIGHTH_DOWNS),
        Some(EIGHTH_DOWNS),
    ],
    spread: 4,
    loose_timing: 0,
};

/// The bass: the root in eighths as written, then pumping eighths that lead into each next root (catalog 30).
static BASS_FIGURES: KeysBandStyle = KeysBandStyle {
    styles: [None, None, Some(AccompanimentStyle::PumpingEighths), None],
};

static PLAYERS: [PlayerStyle; 2] = [
    PlayerStyle {
        job: Job::Chords,
        track: MSG_WIZARD_GUITAR_TRACK,
        sound: OVERDRIVEN_GUITAR,
        musician: RHYTHM_GUITARIST,
        player_type: PlayerType::Anchors,
        octave: GUITAR_OCTAVE,
        ways: [
            Some(&POWER_RINGING),
            Some(&POWER_RINGING),
            Some(&POWER_RINGING),
            Some(&TRIAD_HELD),
        ],
        enters: [1, 4, 8, 9],
        accompaniment: Accompaniment::Guitar(&GUITAR),
    },
    PlayerStyle {
        job: Job::Bass,
        track: MSG_WIZARD_BASS_TRACK,
        sound: FINGERED_BASS,
        musician: BASSIST,
        player_type: PlayerType::Anchors,
        octave: BASS_OCTAVE,
        ways: [
            Some(&ROOT_QUARTERS),
            Some(&ROOT_EIGHTHS),
            Some(&ROOT_HELD),
            Some(&ROOT_EIGHTHS_TO_OCTAVE),
        ],
        enters: [1, 4, 7, 9],
        accompaniment: Accompaniment::KeysBand(&BASS_FIGURES),
    },
];

/// The kinds of song the style's songs are, with shares (judgment, from the subgenre research).
static KINDS: [Share<SongKind>; 2] = [
    share(SongKind::ContrastingVerseAndChorus, 60.0),
    share(SongKind::VerseAndChorusOnOneLoop, 40.0),
];

/// The plans of the style's choruses, with shares (judgment, from the subgenre research).
static CHORUS_PLANS: [Share<LinePlan>; 3] = [
    share(LinePlan::HookEveryLine, 50.0),
    share(LinePlan::TwoPairs, 30.0),
    share(LinePlan::StatementRestatementDepartureReturn, 20.0),
];

/// The plans of the style's verses that carry a refrain, with shares (judgment, from the subgenre research).
static REFRAIN_PLANS: [Share<LinePlan>; 1] = [share(LinePlan::VerseWithRefrain, 100.0)];

/// The forms of the style's twelve-bar choruses, with shares (judgment, from the subgenre research).
static TWELVE_BAR_FORMS: [Share<TwelveBarForm>; 1] = [share(TwelveBarForm::SungLines, 100.0)];

/// The plans of the style's verses, with shares (judgment, from the subgenre research).
static VERSE_PLANS: [Share<LinePlan>; 1] = [share(LinePlan::VerseTwoPairs, 100.0)];

pub static PUNK_PRESETS: Subgenre = Subgenre {
    genre: ROCK,
    name: PUNK,
    tempo: TempoBand {
        slowest: 155,
        fastest: 185,
    },
    keys: Shares::new(&GUITAR_KEYS),
    harmony: Shares::new(&HARMONY),
    kinds: Shares::new(&KINDS),
    chorus_writer: ChorusWriter::StockFigures,
    chorus_plans: Shares::new(&CHORUS_PLANS),
    refrain_plans: Shares::new(&REFRAIN_PLANS),
    verse_plans: Shares::new(&VERSE_PLANS),
    thread: Thread::Nothing,
    pre_chorus_tune: Some(&POP_PUNK),
    contrast: ContrastStrengths {
        height: Strength::Strong,
        busyness: Strength::None,
        long_notes: Strength::Strong,
        band: Strength::Clear,
    },
    pre_chorus_share: PreChorusShare::Often,
    grid: Grid::Sixteenths,
    key_change: KeyChange::Never,
    swing: Swing::Straight,
    solo: SoloStyle::Rock,
    twelve_bar_forms: Shares::new(&TWELVE_BAR_FORMS),
    riff: None,
    forms: Shares::new(&FORMS),
    energy: PartEnergy {
        intro: 7,
        verse: 7,
        pre_chorus: 8,
        chorus: 9,
        bridge: 6,
        solo: 8,
        ending: 9,
        peak: 9,
    },
    arcs: Shares::new(&ARCS),
    drums: DRUMS,
    players: &PLAYERS,
    tune_sound: TUNE_GUITAR,
};
