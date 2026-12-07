// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The chart: one plan of the song that every player reads (WIZ-56). It is written in one order, each step reading only
//! the steps before it: the scale and the form, the loops of each kind of section, the main idea over the chorus's
//! first chords, the key chosen for the main idea's peak, each section's Energy from the arc, then each section with
//! its chords, a chord to a bar, and its tune, and last the band and the tempo.

use llamatron_model::values::scale::ScaleType;
use llamatron_music_theory::numeral::{KeyScale, Numeral};
use llamatron_music_theory::tune::TuneNote;
use llamatron_names::file_format::SectionKind;

use crate::band_choices::{BandMember, PlayerChoice};
use crate::chorus_tune::ChorusTune;
use crate::composition::Composition;
use crate::contrast::{ContrastStrengths, Strength};
use crate::draws::{Draws, Source};
use crate::drums::{DrumFeel, FillStyle};
use crate::energy::{Arc, EnergyPlan};
use crate::form::{refrain_form, with_pre_choruses, FormSection};
use crate::grid::Grid;
use crate::harmony::{chords_of, chorus_fit, pre_chorus_fit, verse_fit, LoopDraw, Loops};
use crate::key_choice::{place_peak, PeakSearch, Placement};
use crate::last_chorus::{fitting_double, whole_step_above, LeadDouble, Pitches};
use crate::main_idea::{choose_main_idea, MainIdea};
use crate::melody::{solo_line, tune_of, verse_fills, SectionPlan, TuneContext};
use crate::own_chords::OwnChords;
use crate::pre_chorus_tune::PreChorusTune;
use crate::returns::{ChosenChanges, VerseChange, VerseLength, VerseReturns};
use crate::riff::{Riff, RIFF_PARTS};
use crate::solo::SoloSetting;
use crate::song_kind::SongKind;
use crate::song_tunes::{song_tunes, SongForm};
use crate::subgenre::{ScaleHarmony, Subgenre, TICKS_IN_A_BAR};
use crate::swing::Swing;
use crate::verse_tune::VerseTune;
use crate::writing::fills::Entry;
use crate::writing::section_drums::DrumShape;

/// The bars the main idea spans.
const MAIN_IDEA_BARS: usize = 2;

/// The kind of a section of the song, which says the section's job.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Intro,
    Verse,
    PreChorus,
    Chorus,
    Bridge,
    Solo,
    Ending,
}

/// Whether a section fades: not at all, in from quiet over its bars, or out to quiet over its bars.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fade {
    #[default]
    Not,
    In,
    Out,
}

/// Every fade, in the order a person picks among them.
pub const FADES: [Fade; 3] = [Fade::Not, Fade::In, Fade::Out];

/// The kinds of section a person may give a section, in the order a song meets them.
pub const PARTS: [Part; 7] = [
    Part::Intro,
    Part::Verse,
    Part::PreChorus,
    Part::Chorus,
    Part::Bridge,
    Part::Solo,
    Part::Ending,
];

impl Part {
    /// The kind of section a scene of this part is marked as.
    pub fn section_kind(self) -> &'static str {
        match self {
            Part::Intro => SectionKind::INTRO,
            Part::Verse => SectionKind::VERSE,
            Part::PreChorus => SectionKind::PRE_CHORUS,
            Part::Chorus => SectionKind::CHORUS,
            Part::Bridge => SectionKind::BRIDGE,
            Part::Solo => SectionKind::SOLO,
            Part::Ending => SectionKind::ENDING,
        }
    }
}

/// A section of the song: its part, which statement of that part it is (counted from 1), its chords, a bar each, its
/// tune, its Energy, and whether each player of the band plays in it.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub part: Part,
    pub number: i64,
    pub chords: Vec<Numeral>,
    /// The section's tune, each note placed from the section's start.
    pub tune: Vec<TuneNote>,
    /// The lead's own line, placed as the tune is: its solo in a solo, its answers in a twelve-bar chorus that leaves
    /// room for them; empty elsewhere.
    pub solo: Vec<TuneNote>,
    pub energy: i64,
    /// For each player of the band, in the band's order, a person's choice of whether the player plays here.
    pub plays: Vec<Option<bool>>,
    /// How a person chose that the drums shape the section, where chosen.
    pub drums: Option<DrumShape>,
    /// How a person chose that the band enters the section, where chosen.
    pub enters: Option<Entry>,
    /// Whether the section fades.
    pub fade: Fade,
}

impl Section {
    pub fn bars(&self) -> usize {
        self.chords.len()
    }
}

/// How the drums start a song's pre-choruses: building from the first bar, or out for the first half and then
/// building, as about 15% of songs with a pre-chorus do (Geary 2024, WIZ-26.25).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreChorusDrums {
    Build,
    DropThenBuild,
}

/// The chance that a song's pre-choruses start with the drums out.
const DRUM_DROP_CHANCE: f64 = 0.15;

impl PreChorusDrums {
    fn drawn(draws: &Draws) -> PreChorusDrums {
        if draws.from(Source::DrumDrop).random() < DRUM_DROP_CHANCE {
            PreChorusDrums::DropThenBuild
        } else {
            PreChorusDrums::Build
        }
    }
}

/// A section of a person's own form: its kind and bars, and its Energy and its players where a person chose them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnSection {
    pub section: FormSection,
    pub energy: Option<i64>,
    pub plays: Vec<Option<bool>>,
    /// How a person chose that the drums shape the section, where chosen.
    pub drums: Option<DrumShape>,
    /// How a person chose that the section changes as a verse returns.
    pub changes: ChosenChanges,
    /// How a person chose that the band enters the section, where chosen.
    pub enters: Option<Entry>,
    /// Whether the section fades.
    pub fade: Fade,
    /// The changes the wizard drew for the section as a returning verse when the form became a person's, kept so that
    /// the song does not change under an edit elsewhere; empty where the wizard draws them.
    pub drawn_changes: Vec<VerseChange>,
}

impl OwnSection {
    pub fn of(section: FormSection) -> OwnSection {
        OwnSection {
            section,
            energy: None,
            plays: Vec::new(),
            drums: None,
            changes: ChosenChanges::default(),
            drawn_changes: Vec::new(),
            enters: None,
            fade: Fade::Not,
        }
    }
}

/// What a person chose, or left to the subgenre: the subgenre, the seed, and each choice where made.
#[derive(Clone)]
pub struct Choices {
    subgenre: &'static Subgenre,
    seed: i64,
    key: Option<&'static str>,
    tempo: Option<i64>,
    scale: Option<ScaleType>,
    form: Option<Vec<OwnSection>>,
    arc: Option<Arc>,
    contrast: Option<i64>,
    players: Vec<PlayerChoice>,
    composition: Composition,
    chords: OwnChords,
    drummer: DrummerChoice,
    kind: Option<SongKind>,
    key_change: Option<KeyChanges>,
    contrast_strengths: ContrastChoice,
}

/// Whether a person chose that the last chorus rises a whole step, or keeps the song's key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyChanges {
    Rises,
    Kept,
}

/// A person's choice of each of the four strengths of contrast, None where the subgenre's stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContrastChoice {
    pub height: Option<Strength>,
    pub busyness: Option<Strength>,
    pub long_notes: Option<Strength>,
    pub band: Option<Strength>,
}

/// A person's choices about the drummer, each None where the subgenre's stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrummerChoice {
    pub grid: Option<Grid>,
    pub swing: Option<Swing>,
    pub feel: Option<DrumFeel>,
    pub fills: Option<FillStyle>,
}

/// How the song's drummer and band play: the grid, the swing, the drummer's feel and fill style, a person's where
/// chosen, else the subgenre's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Drummer {
    pub grid: Grid,
    pub swing: Swing,
    pub feel: DrumFeel,
    pub fills: FillStyle,
}

impl Drummer {
    fn of(choices: &Choices) -> Drummer {
        let (chosen, subgenre) = (choices.drummer, choices.subgenre);
        Drummer {
            grid: chosen.grid.unwrap_or(subgenre.grid),
            swing: chosen.swing.unwrap_or(subgenre.swing),
            feel: chosen.feel.unwrap_or(subgenre.drums.feel),
            fills: chosen.fills.unwrap_or(subgenre.drums.fills),
        }
    }
}

/// What the subgenre draws for the song where a person chooses nothing: the kind of song, whether its last chorus
/// rises, and how the drums start its pre-choruses. A page marks these as the subgenre's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubgenreDraws {
    pub kind: SongKind,
    pub key_change: KeyChanges,
    pub pre_chorus_drums: PreChorusDrums,
}

/// The kind of song the subgenre draws by its kinds' shares.
fn drawn_kind(choices: &Choices, draws: &Draws) -> SongKind {
    *choices.subgenre.kinds.draw(&mut draws.from(Source::Kind))
}

impl SubgenreDraws {
    fn of(choices: &Choices, key: &'static str, draws: &Draws) -> SubgenreDraws {
        let rises = choices.subgenre.key_change.drawn(key, draws).is_some();
        SubgenreDraws {
            kind: drawn_kind(choices, draws),
            pre_chorus_drums: PreChorusDrums::drawn(draws),
            key_change: if rises {
                KeyChanges::Rises
            } else {
                KeyChanges::Kept
            },
        }
    }
}

impl Choices {
    /// Choices that leave everything to the subgenre.
    pub fn new(subgenre: &'static Subgenre, seed: i64) -> Choices {
        Choices {
            subgenre,
            seed,
            key: None,
            tempo: None,
            scale: None,
            form: None,
            arc: None,
            contrast: None,
            players: vec![PlayerChoice::default(); subgenre.players.len()],
            composition: Composition::default(),
            chords: OwnChords::default(),
            drummer: DrummerChoice::default(),
            kind: None,
            key_change: None,
            contrast_strengths: ContrastChoice::default(),
        }
    }

    pub fn subgenre(&self) -> &'static Subgenre {
        self.subgenre
    }

    pub fn seed(&self) -> i64 {
        self.seed
    }

    pub fn key(&self) -> Option<&'static str> {
        self.key
    }

    pub fn set_key(&mut self, key: Option<&'static str>) {
        self.key = key;
    }

    pub fn tempo(&self) -> Option<i64> {
        self.tempo
    }

    pub fn set_tempo(&mut self, tempo: Option<i64>) {
        self.tempo = tempo;
    }

    /// The scale a person chose: any scale type of seven notes, whatever the subgenre's (SW20).
    pub fn scale(&self) -> Option<ScaleType> {
        self.scale
    }

    pub fn set_scale(&mut self, scale: Option<ScaleType>) {
        self.scale = scale;
    }

    /// A person's own form, where one was made.
    pub fn form(&self) -> Option<&[OwnSection]> {
        self.form.as_deref()
    }

    pub fn set_form(&mut self, form: Option<Vec<OwnSection>>) {
        self.form = form;
    }

    pub fn arc(&self) -> Option<Arc> {
        self.arc
    }

    pub fn set_arc(&mut self, arc: Option<Arc>) {
        self.arc = arc;
    }

    pub fn contrast(&self) -> Option<i64> {
        self.contrast
    }

    pub fn set_contrast(&mut self, contrast: Option<i64>) {
        self.contrast = contrast;
    }

    /// A person's choices about each player of the subgenre's band, in the band's order.
    pub fn players(&self) -> &[PlayerChoice] {
        &self.players
    }

    /// The choices about one player, to change.
    pub fn player_mut(&mut self, place: usize) -> Option<&mut PlayerChoice> {
        self.players.get_mut(place)
    }

    /// The Composition tab's choices.
    pub fn composition(&self) -> &Composition {
        &self.composition
    }

    pub fn set_composition(&mut self, composition: Composition) {
        self.composition = composition;
    }

    /// The kind of song a person chose, where chosen.
    pub fn kind(&self) -> Option<SongKind> {
        self.kind
    }

    pub fn set_kind(&mut self, kind: Option<SongKind>) {
        self.kind = kind;
    }

    /// Whether a person chose that the last chorus rises or keeps the key, where chosen.
    pub fn key_change(&self) -> Option<KeyChanges> {
        self.key_change
    }

    pub fn set_key_change(&mut self, key_change: Option<KeyChanges>) {
        self.key_change = key_change;
    }

    /// A person's choices of the four strengths of contrast.
    pub fn contrast_choice(&self) -> ContrastChoice {
        self.contrast_strengths
    }

    pub fn set_contrast_choice(&mut self, choice: ContrastChoice) {
        self.contrast_strengths = choice;
    }

    /// The song's four strengths of contrast: a person's where chosen, else the subgenre's.
    pub fn contrast_strengths(&self) -> ContrastStrengths {
        let (chosen, given) = (self.contrast_strengths, self.subgenre.contrast);
        ContrastStrengths {
            height: chosen.height.unwrap_or(given.height),
            busyness: chosen.busyness.unwrap_or(given.busyness),
            long_notes: chosen.long_notes.unwrap_or(given.long_notes),
            band: chosen.band.unwrap_or(given.band),
        }
    }

    /// A person's choices about the drummer.
    pub fn drummer(&self) -> DrummerChoice {
        self.drummer
    }

    pub fn set_drummer(&mut self, drummer: DrummerChoice) {
        self.drummer = drummer;
    }

    /// The chords a person chose for each kind of section.
    pub fn chords(&self) -> &OwnChords {
        &self.chords
    }

    /// A bar's chord for every section of a kind, or None to give the bar back to the style.
    pub fn set_chord(&mut self, part: Part, bar: usize, chord: Option<Numeral>) {
        self.chords.set(part, bar, chord);
    }
}

/// The tempo, key and scale the whole song keeps: the scale whose loops its chords come from, and the scale a person
/// chose to play them in, where it differs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    pub tempo: i64,
    pub key: &'static str,
    /// The key the last chorus rises to, where the song changes key.
    pub raised_key: Option<&'static str>,
    /// How the drummer and band play.
    pub drummer: Drummer,
    pub scale: KeyScale,
    pub chosen_scale: Option<ScaleType>,
}

impl Frame {
    /// The song's scale type as a set file writes it.
    pub fn scale_kind(&self) -> String {
        match self.chosen_scale {
            Some(chosen) => chosen.file_name(),
            None => self.scale.kind().to_string(),
        }
    }

    /// The half steps each degree of the song's scale stands above its key.
    pub fn shape(&self) -> &'static [i64] {
        match self.chosen_scale {
            Some(chosen) => chosen.shape(),
            None => self.scale.shape(),
        }
    }
}

/// The song's plan.
pub struct Chart {
    pub subgenre: &'static Subgenre,
    /// The kind of song this one is: a person's where chosen, else drawn from the subgenre's kinds by their shares.
    pub kind: SongKind,
    /// The song's one chorus tune, in the scale's steps before the key places it, where its kind has a chorus.
    pub chorus: Option<ChorusTune>,
    /// The song's riff, written first, where its style's first hook is a riff or a groove.
    pub riff: Option<Riff>,
    /// The song's verse tune, written against its chorus tune, where the song has a chorus apart from its verse.
    pub verse: Option<VerseTune>,
    /// The song's pre-chorus tune, written from its verse and chorus tunes, where a pre-chorus leads into its chorus.
    pub pre_chorus: Option<PreChorusTune>,
    pub frame: Frame,
    /// The scale steps the key's placement moved every tune by, so that notes read back from the song can be put back
    /// in the steps the tunes are written in.
    pub placed_by: i64,
    pub main_idea: MainIdea,
    pub sections: Vec<Section>,
    /// The band as the song plays it, in the subgenre's order.
    pub band: Vec<BandMember>,
    /// What the subgenre drew where a person chose nothing.
    pub subgenre_draws: SubgenreDraws,
    /// The changes each returning verse takes, as drawn and as a person chose.
    pub verse_returns: VerseReturns,
}

impl Chart {
    /// The chart of a song, written from the choices: the same choices give the same chart.
    pub fn write(choices: &Choices) -> Chart {
        let draws = Draws::new(choices.seed);
        let harmony = harmony_of(choices, &draws);
        let kind = choices.kind.unwrap_or(drawn_kind(choices, &draws));
        let loops = loops_of(harmony, kind, &draws, &choices.chords);
        let form = form_of(choices, kind, harmony.scale, &draws);
        let song = SongForm::new(choices, &form.sections, harmony.scale, kind);
        let tunes = song_tunes(&song, &loops, &draws);
        let written = main_idea_of(tunes.chorus.as_ref(), &loops, &draws);
        let placement = placement_of(choices, harmony.scale, &written, &draws);
        let context = TuneContext::new(&written, &draws, &tunes, &form.plan);
        Chart {
            subgenre: choices.subgenre,
            kind,
            chorus: tunes.chorus.clone(),
            riff: tunes.riff.clone(),
            verse: tunes.verse.clone(),
            pre_chorus: tunes.pre_chorus.clone(),
            frame: frame_of(choices, harmony.scale, placement.key, &draws),
            placed_by: placement.steps(),
            main_idea: placed_main_idea(&written, placement.steps()),
            sections: song_sections(&song, &loops, &context, placement),
            band: band_of(choices),
            subgenre_draws: SubgenreDraws::of(choices, placement.key, &draws),
            verse_returns: form.plan.returns.clone(),
        }
    }

    /// Whether a section is the song's last chorus, where the chorus returns: the chorus the song dresses.
    pub fn is_last_chorus(&self, section: &Section) -> bool {
        let choruses = self
            .sections
            .iter()
            .filter(|each| each.part == Part::Chorus)
            .count() as i64;
        section.part == Part::Chorus && choruses > 1 && section.number == choruses
    }

    /// How a member's instrument doubles the tune of a section in the key the section plays in.
    pub fn fitting_double(&self, member: &BandMember, section: &Section) -> LeadDouble {
        let key = self.frame.raised_key.unwrap_or(self.frame.key);
        let pitches = Pitches::of(key, self.frame.shape());
        fitting_double(&section.tune, member.sound, &pitches)
    }

    /// How the lead at a place doubles the last chorus where a person chooses nothing; None where the song has no
    /// last chorus.
    pub fn subgenre_double(&self, place: usize) -> Option<LeadDouble> {
        let member = self.band.get(place)?;
        let last = self
            .sections
            .iter()
            .find(|section| self.is_last_chorus(section))?;
        Some(self.fitting_double(member, last))
    }

    /// The song's length in bars.
    pub fn bars(&self) -> usize {
        self.sections.iter().map(Section::bars).sum()
    }

    /// The riff a member of the band plays: the song's riff, where the member is the first of the job the style gives
    /// its riff to.
    pub fn riff_of(&self, place: usize) -> Option<&Riff> {
        let style = self.subgenre.riff?;
        let carrier = self
            .band
            .iter()
            .position(|member| member.style.job == style.job)?;
        (carrier == place).then_some(self.riff.as_ref()?)
    }

    /// Whether a member plays the song's riff in a section, in place of its way of playing.
    pub fn plays_riff(&self, place: usize, section: &Section) -> bool {
        self.riff_of(place).is_some() && RIFF_PARTS.contains(&section.part)
    }

    /// Whether a player of the band plays in a section: a person's choice for the section where made, else the
    /// player's own, and then only where the section's Energy reaches the player's first state.
    pub fn plays(&self, player: usize, section: &Section) -> bool {
        let Some(member) = self.band.get(player) else {
            return false;
        };
        match section.plays.get(player).copied().flatten() {
            Some(chosen) => chosen,
            None => member.is_in && member.style.state_at(section.energy).is_some(),
        }
    }
}

/// The chords for the scale a person chose: the style's loops for the nearest of its scales (minor loops for a scale
/// with a minor third, major loops otherwise), else any of its scales drawn by its share, so that any scale may be
/// chosen for any style (SW20); and with no choice, a scale drawn by its share.
fn harmony_of(choices: &Choices, draws: &Draws) -> &'static ScaleHarmony {
    let subgenre = choices.subgenre;
    choices
        .scale
        .and_then(|chosen| subgenre.harmony_in(nearest_family(chosen)))
        .unwrap_or_else(|| subgenre.harmony.draw(&mut draws.from(Source::Scale)))
}

/// A drawn form, given a pre-chorus before each chorus that follows a verse as often as the subgenre's share says,
/// where the song has a chorus of its own, the style writes a pre-chorus's tune, and the form has none.
fn pre_choruses_given(
    subgenre: &Subgenre,
    kind: SongKind,
    drawn: &[FormSection],
    draws: &Draws,
) -> Vec<FormSection> {
    let has_one = drawn.iter().any(|each| each.part == Part::PreChorus);
    let may_have_one = kind.has_chorus() && subgenre.pre_chorus_tune.is_some() && !has_one;
    let drawn_one =
        draws.from(Source::PreChorusChance).random() < subgenre.pre_chorus_share.chance();
    if may_have_one && drawn_one {
        return with_pre_choruses(drawn);
    }
    drawn.to_vec()
}

/// The scale whose loops suit a scale type: minor where its third is minor, else major.
fn nearest_family(scale: ScaleType) -> KeyScale {
    if scale.has_minor_third() {
        return KeyScale::Minor;
    }
    KeyScale::Major
}

/// A person's own form, else one of the subgenre's drawn by its share and shortened where a verse returns at half
/// length; with the changes each returning verse takes.
fn form_of(choices: &Choices, kind: SongKind, scale: KeyScale, draws: &Draws) -> SongSections {
    let solo = SoloSetting {
        style: choices.subgenre.solo,
        grid: Drummer::of(choices).grid,
        scale,
    };
    if let Some(own) = &choices.form {
        let returns = VerseReturns::drawn(own, VerseLength::Kept, draws);
        return SongSections {
            sections: own.clone(),
            plan: SectionPlan { returns, solo },
        };
    }
    let drawn = choices.subgenre.forms.draw(&mut draws.from(Source::Form));
    let (sections, length) = if kind.has_refrain() {
        (refrain_form(drawn), VerseLength::Kept)
    } else {
        let given = pre_choruses_given(choices.subgenre, kind, drawn, draws);
        (given, VerseLength::MayHalve)
    };
    let sections: Vec<OwnSection> = sections.into_iter().map(OwnSection::of).collect();
    let returns = VerseReturns::drawn(&sections, length, draws);
    SongSections {
        sections: returns.shortened(sections),
        plan: SectionPlan { returns, solo },
    }
}

/// A song's form, and how its sections are written beyond their tunes.
struct SongSections {
    sections: Vec<OwnSection>,
    plan: SectionPlan,
}

/// Each section's Energy: a person's where chosen, else the arc's.
fn energies_of(choices: &Choices, form: &[OwnSection]) -> Vec<i64> {
    let subgenre = choices.subgenre;
    let sections: Vec<FormSection> = form.iter().map(|own| own.section).collect();
    let plan = EnergyPlan {
        form: &sections,
        levels: &subgenre.energy,
        arc: choices.arc.unwrap_or_else(|| subgenre.usual_arc()),
        contrast: choices
            .contrast
            .unwrap_or(choices.contrast_strengths().energy_contrast()),
    };
    plan.energies()
        .into_iter()
        .zip(form)
        .map(|(planned, own)| own.energy.unwrap_or(planned))
        .collect()
}

/// The key, and the octaves the tune moves by, that put the main idea's peak in the singer's high window, in the
/// scale a person chose, else the one drawn.
fn placement_of(
    choices: &Choices,
    drawn_scale: KeyScale,
    written: &MainIdea,
    draws: &Draws,
) -> Placement {
    let shape = choices
        .scale
        .map_or(drawn_scale.shape(), |chosen| chosen.shape());
    let peak = written
        .notes
        .iter()
        .map(|note| note.step)
        .max()
        .unwrap_or(0);
    let search = PeakSearch {
        subgenre: choices.subgenre,
        chosen: choices.key,
        peak,
        shape,
    };
    place_peak(&search, &mut draws.from(Source::Key))
}

/// The loops of each kind of section, drawn from the scale's, and the chord that sets a chorus up. In a song with a
/// chorus of its own, the verse's, pre-chorus's and chorus's loops are drawn by how well each fits its section's job
/// (WIZ-59.60); other kinds of song keep their loops' own weights.
fn loops_of(
    harmony: &'static ScaleHarmony,
    kind: SongKind,
    draws: &Draws,
    own: &OwnChords,
) -> Loops {
    let drawn = LoopDraw::for_kind(kind);
    let verse = harmony.verse.draw_by_fit(
        |chords| drawn.fit(verse_fit, chords),
        &mut draws.from(Source::VerseLoop),
    );
    let pre_chorus = harmony.pre_chorus.draw_by_fit(
        |chords| drawn.fit(pre_chorus_fit, chords),
        &mut draws.from(Source::PreChorusLoop),
    );
    let chorus = harmony.chorus.draw_by_fit(
        |chords| drawn.fit(chorus_fit, chords),
        &mut draws.from(Source::ChorusLoop),
    );
    let bridge = harmony.bridge.draw(&mut draws.from(Source::BridgeLoop));
    Loops {
        verse: verse.to_vec(),
        pre_chorus: pre_chorus.to_vec(),
        chorus: chorus.to_vec(),
        bridge: bridge.to_vec(),
        approach: harmony.approach,
        own: own.clone(),
    }
}

/// The person's tempo where given, otherwise drawn from the subgenre's.
fn tempo_of(choices: &Choices, draws: &Draws) -> i64 {
    let band = &choices.subgenre.tempo;
    choices.tempo.unwrap_or_else(|| {
        let drawn = draws
            .from(Source::Tempo)
            .randint(i128::from(band.slowest), i128::from(band.fastest));
        drawn as i64
    })
}

/// The band: each of the subgenre's players with the person's choices laid over it.
fn band_of(choices: &Choices) -> Vec<BandMember> {
    choices
        .subgenre
        .players
        .iter()
        .zip(&choices.players)
        .map(|(style, choice)| BandMember::of(style, choice))
        .collect()
}

/// Notes moved by a number of scale steps.
fn moved(notes: &[TuneNote], steps: i64) -> Vec<TuneNote> {
    notes
        .iter()
        .map(|note| TuneNote {
            step: note.step + steps,
            ..*note
        })
        .collect()
}

/// The main idea as written, moved by the steps that place its peak.
fn placed_main_idea(written: &MainIdea, steps: i64) -> MainIdea {
    MainIdea {
        notes: moved(&written.notes, steps),
    }
}

/// The song's sections: the form's, each with its chords, tune and Energy, the tunes placed for the main idea's peak.
fn song_sections(
    song: &SongForm<'_>,
    loops: &Loops,
    context: &TuneContext<'_>,
    placement: Placement,
) -> Vec<Section> {
    let mut sections = sections_of(song.form, loops, context);
    place_sections(
        &mut sections,
        &energies_of(song.choices, song.form),
        placement.steps(),
    );
    sections
}

/// The song's tempo, key and scale.
fn frame_of(choices: &Choices, scale: KeyScale, key: &'static str, draws: &Draws) -> Frame {
    Frame {
        tempo: tempo_of(choices, draws),
        key,
        raised_key: raised_key_of(choices, key, draws),
        drummer: Drummer::of(choices),
        scale,
        chosen_scale: choices.scale,
    }
}

/// The key the last chorus rises to: a whole step up where a person chose that it rises, none where a person chose
/// that it keeps the key, else as the subgenre draws.
fn raised_key_of(choices: &Choices, key: &'static str, draws: &Draws) -> Option<&'static str> {
    match choices.key_change {
        Some(KeyChanges::Rises) => whole_step_above(key),
        Some(KeyChanges::Kept) => None,
        None => choices.subgenre.key_change.drawn(key, draws),
    }
}

/// The main idea: the chorus tune's hook where the song has one, else chosen over the chorus's first two chords.
fn main_idea_of(chorus: Option<&ChorusTune>, loops: &Loops, draws: &Draws) -> MainIdea {
    match chorus {
        Some(tune) => MainIdea {
            notes: tune.hook.clone(),
        },
        None => choose_main_idea(&loops.chorus[..MAIN_IDEA_BARS], draws),
    }
}

/// Each section given its Energy, and its tune and solo moved by the steps that place the main idea's peak.
fn place_sections(sections: &mut [Section], energies: &[i64], steps: i64) {
    for (section, energy) in sections.iter_mut().zip(energies) {
        section.energy = *energy;
        section.tune = moved(&section.tune, steps);
        section.solo = moved(&section.solo, steps);
    }
}

/// Every section of the form, in order, each numbered among its part's and given its chords and its tune.
fn sections_of(form: &[OwnSection], loops: &Loops, context: &TuneContext<'_>) -> Vec<Section> {
    let mut sections: Vec<Section> = Vec::new();
    for (place, own) in form.iter().enumerate() {
        let part = own.section.part;
        let next = form.get(place + 1).map(|next| next.section.part);
        let chords = chords_of(part, own.section.bars, next, loops);
        let number = number_of(&sections, part);
        let end = chords.len() * TICKS_IN_A_BAR;
        let tune = cut_at(&tune_of(part, number, &chords, context), end);
        let mut solo = lead_line_of(part, &chords, context);
        solo.extend(verse_fills(part, number, &tune, context));
        let solo = cut_at(&solo, end);
        sections.push(Section {
            part,
            number,
            tune,
            solo,
            chords,
            energy: 0,
            plays: own.plays.clone(),
            drums: own.drums,
            enters: own.enters,
            fade: own.fade,
        });
    }
    sections
}

/// Notes cut at a section's end, in ticks: a note that would sound past it ends there, and one that starts there or
/// later is left out, so that every section's notes stay inside it.
fn cut_at(notes: &[TuneNote], end: usize) -> Vec<TuneNote> {
    notes
        .iter()
        .filter(|note| note.start < end)
        .map(|note| TuneNote {
            length: note.length.min(end - note.start),
            ..*note
        })
        .collect()
}

/// Which statement of its part a section is, counted from 1, after the sections before it.
fn number_of(before: &[Section], part: Part) -> i64 {
    before.iter().filter(|section| section.part == part).count() as i64 + 1
}

/// The lead's line in a solo, and nothing in any other kind of section.
fn lead_line_of(part: Part, chords: &[Numeral], context: &TuneContext<'_>) -> Vec<TuneNote> {
    match part {
        Part::Solo => solo_line(chords, context),
        Part::Chorus => context
            .chorus
            .filter(|tune| tune.part == Part::Chorus)
            .map(|tune| tune.answers_over_bars(chords.len()))
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}
