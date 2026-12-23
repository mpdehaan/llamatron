// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A subgenre's presets: one style's tempos, keys, the chord loops of each kind of section in each scale it uses, its
//! forms, its Energy and energy curves, its drummer and its band, each list with its shares. A subgenre has no variants
//! inside it; two styles that differ are two subgenres (WIZ-63.12).

use llamatron_music_theory::numeral::{KeyScale, Numeral};
use llamatron_music_theory::tune::eighths;

use crate::band::MemberStyle;
use crate::chorus_methods::phrase_structures::PhraseStructure;
use crate::chorus_methods::twelve_bar::TwelveBarForm;
use crate::chorus_methods::MelodyMethod;
use crate::contrast::{ContrastStrengths, PreChorusShare};
use crate::drums::DrumStyle;
use crate::energy::{EnergyCurve, SectionEnergy};
use crate::form::Form;
use crate::grid::RhythmGrid;
use crate::last_chorus::LiftAllowed;
use crate::pre_chorus_tune::PreChorusStyle;
use crate::riff::RiffStyle;
use crate::shares::WeightedChoices;
use crate::solo::SoloStyle;
use crate::song_type::{PresetGroup, SongType};
use crate::swing::Swing;
use crate::traits::Trait;
use crate::verse_tune::VerseLink;

/// The eighth notes of a bar in four, the grid of a drum bar and of every one-bar way of playing.
pub const EIGHTHS_IN_A_BAR: usize = 8;
/// The ticks of a bar in four, the grid a tune's notes are counted on.
pub const TICKS_IN_A_BAR: usize = eighths(EIGHTHS_IN_A_BAR);

/// A loop of chords, a chord to a bar.
pub type ChordLoop = &'static [Numeral];

/// The slowest and fastest tempos of a style, in beats a minute. Each subgenre's band is judgment, most read from the
/// retired templates, as each subgenre's file says, until a trait test holds it.
#[derive(Clone)]
pub struct TempoLimits {
    pub slowest: i64,
    pub fastest: i64,
}

/// The chords of each kind of section in one scale: the loops each draws from, and the chord a section ends on to
/// lead into a chorus that starts at home.
#[derive(Clone)]
pub struct ScaleHarmony {
    pub(crate) scale: KeyScale,
    pub verse: WeightedChoices<ChordLoop>,
    pub pre_chorus: WeightedChoices<ChordLoop>,
    pub chorus: WeightedChoices<ChordLoop>,
    pub bridge: WeightedChoices<ChordLoop>,
    pub(crate) approach: Numeral,
}

/// What a chorus's tune and those of the verse and the pre-chorus written against it are written from.
#[derive(Clone)]
pub struct ChorusPresets {
    /// The phrase structures of the style's choruses, shared by how often each is used.
    pub structures: WeightedChoices<PhraseStructure>,
    /// The phrase structures of the style's verses, and the one link a verse has to the hook.
    pub(crate) verse_structures: WeightedChoices<PhraseStructure>,
    pub(crate) verse_link: VerseLink,
    /// How the style writes a pre-chorus's tune, where its songs may have one.
    pub(crate) pre_chorus_tune: Option<&'static PreChorusStyle>,
}

/// The presets that only some types of song read, each group stated by a style with songs of a type that reads it, and
/// by no other.
#[derive(Clone)]
pub struct TypePresets {
    pub chorus: Option<ChorusPresets>,
    /// How often a pre-chorus comes before the chorus, where the form drawn has none.
    pub pre_chorus_share: Option<PreChorusShare>,
    /// The phrase structures of the style's verses that carry a refrain.
    pub(crate) refrain_structures: Option<WeightedChoices<PhraseStructure>>,
    /// The forms of the style's twelve-bar choruses.
    pub twelve_bar_forms: Option<WeightedChoices<TwelveBarForm>>,
}

impl TypePresets {
    /// The groups the style states, in the order of their table.
    pub fn stated(&self) -> Vec<PresetGroup> {
        let groups = [
            (PresetGroup::Chorus, self.chorus.is_some()),
            (PresetGroup::PreChorusShare, self.pre_chorus_share.is_some()),
            (PresetGroup::Refrain, self.refrain_structures.is_some()),
            (PresetGroup::TwelveBar, self.twelve_bar_forms.is_some()),
        ];
        groups.into_iter().filter(|(_, is_stated)| *is_stated).map(|(group, _)| group).collect()
    }
}

/// One subgenre's presets.
#[derive(Clone)]
pub struct Subgenre {
    pub genre: &'static str,
    pub name: &'static str,
    pub tempo: TempoLimits,
    pub keys: WeightedChoices<&'static str>,
    /// The scales the style's songs are in, each with its chords, shared by how often each is used.
    pub harmony: WeightedChoices<ScaleHarmony>,
    /// The types of song the style's songs are, shared by how often each is (WIZ-59.51).
    pub song_types: WeightedChoices<SongType>,
    /// What its songs are written from that not every type of song reads.
    pub by_type: TypePresets,
    /// The melody method the style's tunes are written by.
    pub melody_method: MelodyMethod,
    /// How strongly the style's chorus stands apart from its verse.
    pub contrast: ContrastStrengths,
    /// The grid its band and drums play on.
    pub(crate) grid: RhythmGrid,
    /// Whether its songs may rise a whole step for the last chorus.
    pub(crate) key_change: LiftAllowed,
    /// How much its songs swing.
    pub(crate) swing: Swing,
    /// How its lead solos.
    pub solo: SoloStyle,
    /// The style's riff, where its first hook is a riff or a groove written first (WIZ-59.54).
    pub(crate) riff: Option<RiffStyle>,
    pub forms: WeightedChoices<Form>,
    pub(crate) energy: SectionEnergy,
    pub energy_curves: WeightedChoices<EnergyCurve>,
    pub drums: DrumStyle,
    /// The melodic players, in the order their tracks stand: the chords first, then the lead and the backing, then
    /// the bass (SW11).
    pub players: &'static [MemberStyle],
    /// What else makes the style: the catalog's traits its other values play, or that nothing plays yet.
    pub traits: &'static [&'static Trait],
    /// The General MIDI sound that plays the tune, counted from 1.
    pub tune_sound: i64,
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

    /// The commonest energy curve of the style.
    pub(crate) fn usual_energy_curve(&self) -> EnergyCurve {
        self.energy_curves
            .entries()
            .iter()
            .max_by(|one, other| one.weight.total_cmp(&other.weight))
            .map_or(EnergyCurve::SteppedRise, |share| share.value)
    }
}
