// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A subgenre's presets: one style's tempos, keys, the chord loops of each kind of section in each scale it uses,
//! its forms, its Energy and arcs, its drummer and its band, each list with its shares. A subgenre has no variants
//! inside it; two styles that differ are two subgenres (WIZ-63.12).

use llamatron_music_theory::numeral::{KeyScale, Numeral};
use llamatron_music_theory::tune::eighths;

use crate::band::PlayerStyle;
use crate::chorus_methods::plans::LinePlan;
use crate::chorus_methods::twelve_bar::TwelveBarForm;
use crate::chorus_methods::ChorusWriter;
use crate::contrast::{ContrastStrengths, PreChorusShare};
use crate::drums::DrumStyle;
use crate::energy::{Arc, PartEnergy};
use crate::form::Form;
use crate::grid::Grid;
use crate::last_chorus::KeyChange;
use crate::pre_chorus_tune::PreChorusStyle;
use crate::riff::RiffStyle;
use crate::shares::Shares;
use crate::song_kind::SongKind;
use crate::swing::Swing;
use crate::verse_tune::Thread;

/// The bars of a phrase: every chord loop is a whole number of phrases, four bars in most styles and twelve in the
/// blues.
pub const LOOP_BARS: usize = 4;
/// The eighth notes of a bar in four, the grid of a drum bar and of every one-bar way of playing.
pub const EIGHTHS_IN_A_BAR: usize = 8;
/// The ticks of a bar in four, the grid a tune's notes are counted on.
pub const TICKS_IN_A_BAR: usize = eighths(EIGHTHS_IN_A_BAR);

/// A loop of chords, a chord to a bar.
pub type ChordLoop = &'static [Numeral];

/// The slowest and fastest tempos of a style, in beats a minute. Each subgenre's band is judgment, most read from the
/// retired templates, as each subgenre's file says, until a trait test holds it.
pub struct TempoBand {
    pub slowest: i64,
    pub fastest: i64,
}

/// The chords of each kind of section in one scale: the loops each draws from, and the chord a section ends on to
/// lead into a chorus that starts at home.
pub struct ScaleHarmony {
    pub scale: KeyScale,
    pub verse: Shares<ChordLoop>,
    pub pre_chorus: Shares<ChordLoop>,
    pub chorus: Shares<ChordLoop>,
    pub bridge: Shares<ChordLoop>,
    pub approach: Numeral,
}

/// One subgenre's presets.
pub struct Subgenre {
    pub genre: &'static str,
    pub name: &'static str,
    pub tempo: TempoBand,
    pub keys: Shares<&'static str>,
    /// The scales the style's songs are in, each with its chords, shared by how often each is used.
    pub harmony: Shares<ScaleHarmony>,
    /// The kinds of song the style's songs are, shared by how often each is (WIZ-59.51).
    pub kinds: Shares<SongKind>,
    /// The writer of the style's choruses, and the plans of their lines, shared by how often each is used.
    pub chorus_writer: ChorusWriter,
    pub chorus_plans: Shares<LinePlan>,
    /// The plans of the style's verses that carry a refrain, where a song is a verse with a refrain.
    pub refrain_plans: Shares<LinePlan>,
    /// The plans of the style's verses written against a chorus, and the one thread a verse borrows from the hook.
    pub verse_plans: Shares<LinePlan>,
    pub thread: Thread,
    /// How the style writes a pre-chorus's tune, where its songs have one.
    pub pre_chorus_tune: Option<&'static PreChorusStyle>,
    /// How strongly the style's chorus stands apart from its verse, and how often a pre-chorus comes before it.
    pub contrast: ContrastStrengths,
    pub pre_chorus_share: PreChorusShare,
    /// The grid its band and drums play on.
    pub grid: Grid,
    /// Whether its songs may rise a whole step for the last chorus.
    pub key_change: KeyChange,
    /// How much its songs swing.
    pub swing: Swing,
    /// The forms of the style's twelve-bar choruses, where a song is a twelve-bar.
    pub twelve_bar_forms: Shares<TwelveBarForm>,
    /// The style's riff, where its first hook is a riff or a groove written first (WIZ-59.54).
    pub riff: Option<RiffStyle>,
    pub forms: Shares<Form>,
    pub energy: PartEnergy,
    pub arcs: Shares<Arc>,
    pub drums: DrumStyle,
    /// The melodic players, in the order their tracks stand: the chords first, then the lead and the backing, then
    /// the bass (SW11).
    pub players: &'static [PlayerStyle],
    /// The General MIDI sound that plays the tune, counted from 1.
    pub tune_sound: i64,
    /// How many scale steps the tune's track moves the tune, on its Transpose: an octave up where the tune plays on
    /// a guitar the band's own guitars would cover.
    pub tune_transpose: i64,
}

impl Subgenre {
    /// The chords of a scale, where the style uses it.
    pub fn harmony_in(&self, scale: KeyScale) -> Option<&'static ScaleHarmony> {
        self.harmony
            .entries()
            .iter()
            .map(|share| &share.value)
            .find(|harmony| harmony.scale == scale)
    }

    /// The scales the style's songs may be in, the commonest first.
    pub fn scales(&self) -> Vec<KeyScale> {
        let mut shares: Vec<_> = self.harmony.entries().iter().collect();
        shares.sort_by(|one, other| other.weight.total_cmp(&one.weight));
        shares.iter().map(|share| share.value.scale).collect()
    }

    /// The commonest arc of the style.
    pub fn usual_arc(&self) -> Arc {
        self.arcs
            .entries()
            .iter()
            .max_by(|one, other| one.weight.total_cmp(&other.weight))
            .map_or(Arc::RisingInSteps, |share| share.value)
    }
}
