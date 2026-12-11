// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The chart: one plan of the song that every player reads (WIZ-56). It is written in one order, each step reading only
//! the steps before it: the scale and the form, the loops of each kind of section, the main idea over the chorus's
//! first chords, the key chosen for the main idea's peak, each section's Energy from the arc, then each section with
//! its chords, a chord to a bar, and its tune, and last the band and the tempo.

use llamatron_model::file::constants::file_format::SectionKindWords;
use llamatron_model::values::scale::ScaleType;
use llamatron_music_theory::numeral::{KeyScale, Numeral};
use llamatron_music_theory::tune::TuneNote;

use crate::band_choices::{BandMember, MemberChoices};
use crate::chorus_tune::ChorusTune;
use crate::composition::Composition;
use crate::contrast::{ContrastStrengths, Strength};
use crate::draws::{DrawSource, SeededPicks};
use crate::drums::{DrumFeel, FillStyle};
use crate::energy::{Arc, EnergyInputs};
use crate::form::{refrain_form, with_pre_choruses, FormSection};
use crate::grid::RhythmGrid;
use crate::harmony::{chords_of, chorus_fit, pre_chorus_fit, verse_fit, LoopPick, Loops};
use crate::key_choice::{place_peak, KeyChoiceInputs, KeyPlacement};
use crate::last_chorus::{fitting_double, whole_step_above, LeadDouble, Pitches};
use crate::main_idea::{choose_main_idea, MainIdea};
use crate::melody::{solo_line, tune_of, verse_fills, SectionPlan, SectionTuneInputs};
use crate::own_chords::ChosenChords;
use crate::pre_chorus_tune::PreChorusTune;
use crate::returns::{ChosenChanges, VerseChange, VerseLength, VerseReturns};
use crate::riff::{Riff, RIFF_PARTS};
use crate::solo::SoloInputs;
use crate::song_kind::SongKind;
use crate::song_tunes::{song_tunes, TuneInputs};
use crate::subgenre::{ScaleHarmony, Subgenre, TICKS_IN_A_BAR};
use crate::swing::Swing;
use crate::verse_tune::VerseTune;
use crate::writing::fills::SectionEntry;
use crate::writing::section_drums::DrumShape;

/// The bars the main idea spans.
const MAIN_IDEA_BARS: usize = 2;

/// The kind of a section of the song, which says the section's job.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionKind {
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
pub const PARTS: [SectionKind; 7] = [
    SectionKind::Intro,
    SectionKind::Verse,
    SectionKind::PreChorus,
    SectionKind::Chorus,
    SectionKind::Bridge,
    SectionKind::Solo,
    SectionKind::Ending,
];

impl SectionKind {
    /// The kind of section a scene of this part is marked as.
    pub fn section_kind(self) -> &'static str {
        match self {
            SectionKind::Intro => SectionKindWords::INTRO,
            SectionKind::Verse => SectionKindWords::VERSE,
            SectionKind::PreChorus => SectionKindWords::PRE_CHORUS,
            SectionKind::Chorus => SectionKindWords::CHORUS,
            SectionKind::Bridge => SectionKindWords::BRIDGE,
            SectionKind::Solo => SectionKindWords::SOLO,
            SectionKind::Ending => SectionKindWords::ENDING,
        }
    }
}

/// A section of the song: its part, which statement of that part it is (counted from 1), its chords, a bar each, its
/// tune, its Energy, and whether each player of the band plays in it.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub part: SectionKind,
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
    pub enters: Option<SectionEntry>,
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
    fn drawn(draws: &SeededPicks) -> PreChorusDrums {
        if draws.from(DrawSource::DrumDrop).random() < DRUM_DROP_CHANCE {
            PreChorusDrums::DropThenBuild
        } else {
            PreChorusDrums::Build
        }
    }
}

/// A section of a person's own form: its kind and bars, and its Energy and its players where a person chose them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChosenSection {
    pub section: FormSection,
    pub energy: Option<i64>,
    pub plays: Vec<Option<bool>>,
    /// How a person chose that the drums shape the section, where chosen.
    pub drums: Option<DrumShape>,
    /// How a person chose that the section changes as a verse returns.
    pub changes: ChosenChanges,
    /// How a person chose that the band enters the section, where chosen.
    pub enters: Option<SectionEntry>,
    /// Whether the section fades.
    pub fade: Fade,
    /// The changes the wizard drew for the section as a returning verse when the form became a person's, kept so that
    /// the song does not change under an edit elsewhere; empty where the wizard draws them.
    pub drawn_changes: Vec<VerseChange>,
}

impl ChosenSection {
    pub fn of(section: FormSection) -> ChosenSection {
        ChosenSection {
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
pub struct WizardChoices {
    subgenre: &'static Subgenre,
    seed: i64,
    key: Option<&'static str>,
    tempo: Option<i64>,
    scale: Option<ScaleType>,
    form: Option<Vec<ChosenSection>>,
    arc: Option<Arc>,
    contrast: Option<i64>,
    players: Vec<MemberChoices>,
    composition: Composition,
    chords: ChosenChords,
    drummer: DrummerChoices,
    kind: Option<SongKind>,
    key_change: Option<ChosenLift>,
    contrast_strengths: ContrastChoices,
}

/// Whether a person chose that the last chorus rises a whole step, or keeps the song's key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChosenLift {
    Rises,
    Kept,
}

/// A person's choice of each of the four strengths of contrast, None where the subgenre's stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContrastChoices {
    pub height: Option<Strength>,
    pub busyness: Option<Strength>,
    pub long_notes: Option<Strength>,
    pub band: Option<Strength>,
}

/// A person's choices about the drummer, each None where the subgenre's stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrummerChoices {
    pub grid: Option<RhythmGrid>,
    pub swing: Option<Swing>,
    pub feel: Option<DrumFeel>,
    pub fills: Option<FillStyle>,
}

/// How the song's drummer and band play: the grid, the swing, the drummer's feel and fill style, a person's where
/// chosen, else the subgenre's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RhythmFeel {
    pub grid: RhythmGrid,
    pub swing: Swing,
    pub feel: DrumFeel,
    pub fills: FillStyle,
}

impl RhythmFeel {
    fn of(choices: &WizardChoices) -> RhythmFeel {
        let (chosen, subgenre) = (choices.drummer, choices.subgenre);
        RhythmFeel {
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
pub struct SubgenrePicks {
    pub kind: SongKind,
    pub key_change: ChosenLift,
    pub pre_chorus_drums: PreChorusDrums,
}

/// The kind of song the subgenre draws by its kinds' shares.
fn drawn_kind(choices: &WizardChoices, draws: &SeededPicks) -> SongKind {
    *choices.subgenre.kinds.draw(&mut draws.from(DrawSource::Kind))
}

impl SubgenrePicks {
    fn of(choices: &WizardChoices, key: &'static str, draws: &SeededPicks) -> SubgenrePicks {
        let rises = choices.subgenre.key_change.drawn(key, draws).is_some();
        SubgenrePicks {
            kind: drawn_kind(choices, draws),
            pre_chorus_drums: PreChorusDrums::drawn(draws),
            key_change: if rises { ChosenLift::Rises } else { ChosenLift::Kept },
        }
    }
}

impl WizardChoices {
    /// Choices that leave everything to the subgenre.
    pub fn new(subgenre: &'static Subgenre, seed: i64) -> WizardChoices {
        WizardChoices {
            subgenre,
            seed,
            key: None,
            tempo: None,
            scale: None,
            form: None,
            arc: None,
            contrast: None,
            players: vec![MemberChoices::default(); subgenre.players.len()],
            composition: Composition::default(),
            chords: ChosenChords::default(),
            drummer: DrummerChoices::default(),
            kind: None,
            key_change: None,
            contrast_strengths: ContrastChoices::default(),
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
    pub fn form(&self) -> Option<&[ChosenSection]> {
        self.form.as_deref()
    }

    pub fn set_form(&mut self, form: Option<Vec<ChosenSection>>) {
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
    pub fn players(&self) -> &[MemberChoices] {
        &self.players
    }

    /// The choices about one player, to change.
    pub fn player_mut(&mut self, place: usize) -> Option<&mut MemberChoices> {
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
    pub fn key_change(&self) -> Option<ChosenLift> {
        self.key_change
    }

    pub fn set_key_change(&mut self, key_change: Option<ChosenLift>) {
        self.key_change = key_change;
    }

    /// A person's choices of the four strengths of contrast.
    pub fn contrast_choice(&self) -> ContrastChoices {
        self.contrast_strengths
    }

    pub fn set_contrast_choice(&mut self, choice: ContrastChoices) {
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
    pub fn drummer(&self) -> DrummerChoices {
        self.drummer
    }

    pub fn set_drummer(&mut self, drummer: DrummerChoices) {
        self.drummer = drummer;
    }

    /// The chords a person chose for each kind of section.
    pub fn chords(&self) -> &ChosenChords {
        &self.chords
    }

    /// A bar's chord for every section of a kind, or None to give the bar back to the style.
    pub fn set_chord(&mut self, part: SectionKind, bar: usize, chord: Option<Numeral>) {
        self.chords.set(part, bar, chord);
    }
}

/// The tempo, key and scale the whole song keeps: the scale whose loops its chords come from, and the scale a person
/// chose to play them in, where it differs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TempoAndKey {
    pub tempo: i64,
    pub key: &'static str,
    /// The key the last chorus rises to, where the song changes key.
    pub raised_key: Option<&'static str>,
    /// How the drummer and band play.
    pub drummer: RhythmFeel,
    pub scale: KeyScale,
    pub chosen_scale: Option<ScaleType>,
}

impl TempoAndKey {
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
    pub frame: TempoAndKey,
    /// The scale steps the key's placement moved every tune by, so that notes read back from the song can be put back
    /// in the steps the tunes are written in.
    pub placed_by: i64,
    pub main_idea: MainIdea,
    pub sections: Vec<Section>,
    /// The band as the song plays it, in the subgenre's order.
    pub band: Vec<BandMember>,
    /// What the subgenre drew where a person chose nothing.
    pub subgenre_draws: SubgenrePicks,
    /// The changes each returning verse takes, as drawn and as a person chose.
    pub verse_returns: VerseReturns,
}

impl Chart {
    /// The chart of a song, written from the choices: the same choices give the same chart.
    pub fn write(choices: &WizardChoices) -> Chart {
        let draws = SeededPicks::new(choices.seed);
        let harmony = harmony_of(choices, &draws);
        let kind = choices.kind.unwrap_or(drawn_kind(choices, &draws));
        let loops = loops_of(harmony, kind, &draws, &choices.chords);
        let form = form_of(choices, kind, harmony.scale, &draws);
        let song = TuneInputs::new(choices, &form.sections, harmony.scale, kind);
        let tunes = song_tunes(&song, &loops, &draws);
        let written = main_idea_of(tunes.chorus.as_ref(), &loops, &draws);
        let placement = placement_of(choices, harmony.scale, &written, &draws);
        let context = SectionTuneInputs::new(&written, &draws, &tunes, &form.plan);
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
            subgenre_draws: SubgenrePicks::of(choices, placement.key, &draws),
            verse_returns: form.plan.returns.clone(),
        }
    }

    /// Whether a section is the song's last chorus, where the chorus returns: the chorus the song dresses.
    pub fn is_last_chorus(&self, section: &Section) -> bool {
        let choruses =
            self.sections.iter().filter(|each| each.part == SectionKind::Chorus).count() as i64;
        section.part == SectionKind::Chorus && choruses > 1 && section.number == choruses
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
        let last = self.sections.iter().find(|section| self.is_last_chorus(section))?;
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
        let carrier = self.band.iter().position(|member| member.style.job == style.job)?;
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
fn harmony_of(choices: &WizardChoices, draws: &SeededPicks) -> &'static ScaleHarmony {
    let subgenre = choices.subgenre;
    choices
        .scale
        .and_then(|chosen| subgenre.harmony_in(nearest_family(chosen)))
        .unwrap_or_else(|| subgenre.harmony.draw(&mut draws.from(DrawSource::Scale)))
}

/// A drawn form, given a pre-chorus before each chorus that follows a verse as often as the subgenre's share says,
/// where the song has a chorus of its own, the style writes a pre-chorus's tune, and the form has none.
fn pre_choruses_given(
    subgenre: &Subgenre,
    kind: SongKind,
    drawn: &[FormSection],
    draws: &SeededPicks,
) -> Vec<FormSection> {
    let has_one = drawn.iter().any(|each| each.part == SectionKind::PreChorus);
    let may_have_one = kind.has_chorus() && subgenre.pre_chorus_tune.is_some() && !has_one;
    let drawn_one =
        draws.from(DrawSource::PreChorusChance).random() < subgenre.pre_chorus_share.chance();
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
fn form_of(
    choices: &WizardChoices,
    kind: SongKind,
    scale: KeyScale,
    draws: &SeededPicks,
) -> PlannedForm {
    let solo =
        SoloInputs { style: choices.subgenre.solo, grid: RhythmFeel::of(choices).grid, scale };
    if let Some(own) = &choices.form {
        let returns = VerseReturns::drawn(own, VerseLength::Kept, draws);
        return PlannedForm { sections: own.clone(), plan: SectionPlan { returns, solo } };
    }
    let drawn = choices.subgenre.forms.draw(&mut draws.from(DrawSource::Form));
    let (sections, length) = if kind.has_refrain() {
        (refrain_form(drawn), VerseLength::Kept)
    } else {
        let given = pre_choruses_given(choices.subgenre, kind, drawn, draws);
        (given, VerseLength::MayHalve)
    };
    let sections: Vec<ChosenSection> = sections.into_iter().map(ChosenSection::of).collect();
    let returns = VerseReturns::drawn(&sections, length, draws);
    PlannedForm { sections: returns.shortened(sections), plan: SectionPlan { returns, solo } }
}

/// A song's form, and how its sections are written beyond their tunes.
struct PlannedForm {
    sections: Vec<ChosenSection>,
    plan: SectionPlan,
}

/// Each section's Energy: a person's where chosen, else the arc's.
fn energies_of(choices: &WizardChoices, form: &[ChosenSection]) -> Vec<i64> {
    let subgenre = choices.subgenre;
    let sections: Vec<FormSection> = form.iter().map(|own| own.section).collect();
    let plan = EnergyInputs {
        form: &sections,
        levels: &subgenre.energy,
        arc: choices.arc.unwrap_or_else(|| subgenre.usual_arc()),
        contrast: choices.contrast.unwrap_or(choices.contrast_strengths().energy_contrast()),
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
    choices: &WizardChoices,
    drawn_scale: KeyScale,
    written: &MainIdea,
    draws: &SeededPicks,
) -> KeyPlacement {
    let shape = choices.scale.map_or(drawn_scale.shape(), |chosen| chosen.shape());
    let peak = written.notes.iter().map(|note| note.step).max().unwrap_or(0);
    let search = KeyChoiceInputs { subgenre: choices.subgenre, chosen: choices.key, peak, shape };
    place_peak(&search, &mut draws.from(DrawSource::Key))
}

/// The loops of each kind of section, drawn from the scale's, and the chord that sets a chorus up. In a song with a
/// chorus of its own, the verse's, pre-chorus's and chorus's loops are drawn by how well each fits its section's job
/// (WIZ-59.60); other kinds of song keep their loops' own weights.
fn loops_of(
    harmony: &'static ScaleHarmony,
    kind: SongKind,
    draws: &SeededPicks,
    own: &ChosenChords,
) -> Loops {
    let drawn = LoopPick::for_kind(kind);
    let verse = harmony
        .verse
        .draw_by_fit(|chords| drawn.fit(verse_fit, chords), &mut draws.from(DrawSource::VerseLoop));
    let pre_chorus = harmony.pre_chorus.draw_by_fit(
        |chords| drawn.fit(pre_chorus_fit, chords),
        &mut draws.from(DrawSource::PreChorusLoop),
    );
    let chorus = harmony.chorus.draw_by_fit(
        |chords| drawn.fit(chorus_fit, chords),
        &mut draws.from(DrawSource::ChorusLoop),
    );
    let bridge = harmony.bridge.draw(&mut draws.from(DrawSource::BridgeLoop));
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
fn tempo_of(choices: &WizardChoices, draws: &SeededPicks) -> i64 {
    let band = &choices.subgenre.tempo;
    choices.tempo.unwrap_or_else(|| {
        let drawn = draws
            .from(DrawSource::Tempo)
            .randint(i128::from(band.slowest), i128::from(band.fastest));
        drawn as i64
    })
}

/// The band: each of the subgenre's players with the person's choices laid over it.
fn band_of(choices: &WizardChoices) -> Vec<BandMember> {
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
    notes.iter().map(|note| TuneNote { step: note.step + steps, ..*note }).collect()
}

/// The main idea as written, moved by the steps that place its peak.
fn placed_main_idea(written: &MainIdea, steps: i64) -> MainIdea {
    MainIdea { notes: moved(&written.notes, steps) }
}

/// The song's sections: the form's, each with its chords, tune and Energy, the tunes placed for the main idea's peak.
fn song_sections(
    song: &TuneInputs<'_>,
    loops: &Loops,
    context: &SectionTuneInputs<'_>,
    placement: KeyPlacement,
) -> Vec<Section> {
    let mut sections = sections_of(song.form, loops, context);
    place_sections(&mut sections, &energies_of(song.choices, song.form), placement.steps());
    sections
}

/// The song's tempo, key and scale.
fn frame_of(
    choices: &WizardChoices,
    scale: KeyScale,
    key: &'static str,
    draws: &SeededPicks,
) -> TempoAndKey {
    TempoAndKey {
        tempo: tempo_of(choices, draws),
        key,
        raised_key: raised_key_of(choices, key, draws),
        drummer: RhythmFeel::of(choices),
        scale,
        chosen_scale: choices.scale,
    }
}

/// The key the last chorus rises to: a whole step up where a person chose that it rises, none where a person chose
/// that it keeps the key, else as the subgenre draws.
fn raised_key_of(
    choices: &WizardChoices,
    key: &'static str,
    draws: &SeededPicks,
) -> Option<&'static str> {
    match choices.key_change {
        Some(ChosenLift::Rises) => whole_step_above(key),
        Some(ChosenLift::Kept) => None,
        None => choices.subgenre.key_change.drawn(key, draws),
    }
}

/// The main idea: the chorus tune's hook where the song has one, else chosen over the chorus's first two chords.
fn main_idea_of(chorus: Option<&ChorusTune>, loops: &Loops, draws: &SeededPicks) -> MainIdea {
    match chorus {
        Some(tune) => MainIdea { notes: tune.hook.clone() },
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
fn sections_of(
    form: &[ChosenSection],
    loops: &Loops,
    context: &SectionTuneInputs<'_>,
) -> Vec<Section> {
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
        .map(|note| TuneNote { length: note.length.min(end - note.start), ..*note })
        .collect()
}

/// Which statement of its part a section is, counted from 1, after the sections before it.
fn number_of(before: &[Section], part: SectionKind) -> i64 {
    before.iter().filter(|section| section.part == part).count() as i64 + 1
}

/// The lead's line in a solo, and nothing in any other kind of section.
fn lead_line_of(
    part: SectionKind,
    chords: &[Numeral],
    context: &SectionTuneInputs<'_>,
) -> Vec<TuneNote> {
    match part {
        SectionKind::Solo => solo_line(chords, context),
        SectionKind::Chorus => context
            .chorus
            .filter(|tune| tune.part == SectionKind::Chorus)
            .map(|tune| tune.answers_over_bars(chords.len()))
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}
