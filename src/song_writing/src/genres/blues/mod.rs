// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The blues subgenres the song wizard writes, a file each, and what they share: their type of song, the forms of the
//! two slow ones, and their chords, the retired blues template's twelve-bar progressions, a chord to a bar. Where the
//! template splits the last two bars into two chords each, the loop keeps the home chord in the eleventh bar and the
//! turn's last chord, the five, in the twelfth. A twelve-bar section is a chorus, as blues players count one time
//! through the twelve bars.

pub(crate) mod jump_blues;
pub(crate) mod minor_blues;
pub(crate) mod slow_blues;

use llamatron_music_theory::numeral::{Numeral, I, II, IV, V, VI};

use crate::chart::SectionKind;
use crate::chorus_methods::twelve_bar::TwelveBarForm;
use crate::form::{section, Form, FormSection};
use crate::shares::{share, Weighted};
use crate::song_type::SongType;
use crate::subgenre::ChordLoop;

/// The retired template's "twelve bar".
pub(crate) const TWELVE_BAR: ChordLoop = &[I, I, I, I, IV, IV, I, I, V, IV, I, I];
/// The retired template's "twelve bar quick change": the four chord in the second bar.
pub(crate) const QUICK_CHANGE: ChordLoop = &[I, IV, I, I, IV, IV, I, I, V, IV, I, V];
/// The retired template's "twelve bar slow change": the home chord for four bars, the turn to the five at the end.
pub(crate) const SLOW_CHANGE: ChordLoop = &[I, I, I, I, IV, IV, I, I, V, IV, I, V];
/// The retired template's "twelve bar with two five": the six, the two and the five leading home.
pub(crate) const TWO_FIVE: ChordLoop = &[I, IV, I, I, IV, IV, I, VI, II, V, I, V];
/// The retired template's "minor twelve bar", each numeral the minor scale's own chord.
pub(crate) const MINOR_TWELVE_BAR: ChordLoop = &[I, I, I, I, IV, IV, I, I, VI, V, I, V];

/// A section that climbs toward a chorus where a person adds one: the four chord, then the five.
pub(crate) static PRE_CHORUS: [Weighted<ChordLoop>; 1] = [share(&[IV, IV, V, V], 100.0)];

/// A bridge where a person adds one: the four chord, home, the four chord and the five.
pub(crate) static BRIDGE: [Weighted<ChordLoop>; 1] = [share(&[IV, IV, I, I, IV, IV, V, V], 100.0)];

/// The chord a solo or the intro ends on, so that the next chorus arrives at home.
pub(crate) const APPROACH: Numeral = V;

/// The type of song every blues is, with its share (judgment, from the subgenre research).
pub(crate) static SONG_TYPES: [Weighted<SongType>; 1] = [share(SongType::TwelveBar, 100.0)];

/// The form of a slow twelve-bar chorus, with its share (judgment, from the subgenre research).
pub(crate) static SUNG_LINES: [Weighted<TwelveBarForm>; 1] =
    [share(TwelveBarForm::SungLines, 100.0)];

/// The retired template's forms of a slow blues, every chorus and solo twelve bars.
static ONE_SOLO: [FormSection; 6] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Ending, 2),
];

static TWO_SOLOS_TOGETHER: [FormSection; 7] = [
    section(SectionKind::Intro, 4),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Solo, 12),
    section(SectionKind::Chorus, 12),
    section(SectionKind::Ending, 2),
];

pub(crate) static SLOW_FORMS: [Weighted<Form>; 2] =
    [share(&ONE_SOLO, 50.0), share(&TWO_SOLOS_TOGETHER, 50.0)];
