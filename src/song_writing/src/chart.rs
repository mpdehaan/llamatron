// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The chart: one plan of the song that every player reads (WIZ-56). It is written in one order, each step reading only
//! the steps before it: the scale and the form, the loops of each kind of section, the hook over the chorus's first
//! chords, the key chosen for the hook's peak, each section's Energy from the energy curve, then each section with its
//! chords, a chord to a bar, and its tune, and last the band and the tempo.

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_model::file::constants::file_format::SectionKindWords;
use llamatron_model::objects::choices::root_name::RootName;
use llamatron_model::objects::choices::scene_section::SceneSection;
use llamatron_model::values::scale::ScaleType;
use llamatron_music_theory::numeral::{KeyScale, Numeral};
use llamatron_music_theory::tune::TuneNote;
use llamatron_strings::song_wizard::MSG_WIZARD_SCENE;
use llamatron_strings::text::fill;
use llamatron_strings::{labels, named};

use crate::band::{Intensity, PlayerRole, RhythmPlayer, STATES};
use crate::band_choices::{BandDrummer, BandMember};
use crate::choices::composition::TuneNode;
use crate::choices::played_rows::PlayedRow;
use crate::choices::section::{self, ChosenSection};
use crate::choices::{
    drummer, ChosenLift, WizardChoices, CONTRAST, KEY, KEY_CHANGE, SONG_TYPE, TEMPO,
};
use crate::chorus_tune::{ChorusTune, CHORUS_TUNE_BARS};
use crate::constants::draw_sources::DrawSource;
use crate::draws::SeededPicks;
use crate::energy::{EnergyCurve, EnergyDirection, EnergyInputs};
use crate::entries::{EntryBand, EntrySection, SectionEntries};
use crate::form::{refrain_form, with_pre_choruses, FormSection};
use crate::grid::RhythmGrid;
use crate::harmony::{chords_of, chorus_fit, pre_chorus_fit, verse_fit, LoopPick, Loops};
use crate::hook::{choose_hook, Hook};
use crate::key_choice::{place_peak, KeyChoiceInputs, KeyPlacement};
use crate::last_chorus::{
    fitting_double, last_chorus_place, whole_step_above, LeadDouble, LeadLine, Pitches,
};
use crate::melody::{solo_line, tune_of, verse_fills, SectionPlan, SectionTuneInputs};
use crate::own_chords::ChosenChords;
use crate::pre_chorus_tune::PreChorusTune;
use crate::returns::{VerseLength, VerseReturns};
use crate::riff::{Riff, RIFF_PARTS};
use crate::solo::SoloInputs;
use crate::song_tunes::{song_tunes, TuneInputs};
use crate::song_type::{PresetGroup, SongType};
use crate::subgenre::{ScaleHarmony, Subgenre, TICKS_IN_A_BAR};
use crate::swing::Swing;
use crate::verse_tune::VerseTune;
use crate::writing::fills::SectionTransition;
use crate::writing::section_drums::DrumShape;

/// The bars the hook spans.
const HOOK_BARS: usize = 2;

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

/// Every fade, in the order a person picks among them, each by the name a person sees.
impl ClosedSet for Fade {
    const ALL: &'static [Fade] = &[Fade::Not, Fade::In, Fade::Out];
    const WORDS: &'static [&'static str] =
        &[labels::MSG_WIZARD_FADE_NONE, labels::MSG_WIZARD_FADE_IN, labels::MSG_WIZARD_FADE_OUT];
    const ORDER: PickerOrder = PickerOrder::ByNameAfter(labels::MSG_WIZARD_FADE_NONE);
}

/// The kinds of section a person may give a section, in the order a song meets them, each by the kind of section a
/// scene of it is marked as, which is the name a person sees.
impl ClosedSet for SectionKind {
    const ALL: &'static [SectionKind] = &[
        SectionKind::Intro,
        SectionKind::Verse,
        SectionKind::PreChorus,
        SectionKind::Chorus,
        SectionKind::Bridge,
        SectionKind::Solo,
        SectionKind::Ending,
    ];
    const WORDS: &'static [&'static str] = &[
        SectionKindWords::INTRO,
        SectionKindWords::VERSE,
        SectionKindWords::PRE_CHORUS,
        SectionKindWords::CHORUS,
        SectionKindWords::BRIDGE,
        SectionKindWords::SOLO,
        SectionKindWords::ENDING,
    ];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

impl SectionKind {
    /// The kind of section a scene of it is marked as.
    pub(crate) fn scene_section(self) -> SceneSection {
        match self {
            SectionKind::Intro => SceneSection::Intro,
            SectionKind::Verse => SceneSection::Verse,
            SectionKind::PreChorus => SceneSection::PreChorus,
            SectionKind::Chorus => SceneSection::Chorus,
            SectionKind::Bridge => SceneSection::Bridge,
            SectionKind::Solo => SceneSection::Solo,
            SectionKind::Ending => SceneSection::Ending,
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
    /// The Energy the energy curve gives the section, which a person's own replaces.
    pub(crate) curve_energy: i64,
    /// Who plays here, in which state and from which bar.
    pub entries: SectionEntries,
    /// For each player of the band, in the band's order, then for the drummer, a person's choice of whether the player
    /// plays here.
    pub plays: Vec<Option<bool>>,
    /// How a person chose that the drums shape the section, where chosen.
    pub drums: Option<DrumShape>,
    /// The transition into the section a person chose, where chosen.
    pub transition: Option<SectionTransition>,
    /// Whether the section fades.
    pub fade: Fade,
    /// Whether the band's loudness rises or falls through the section.
    pub(crate) direction: EnergyDirection,
}

impl Section {
    pub fn bars(&self) -> usize {
        self.chords.len()
    }

    /// The section's name in a list of the song's, and its scene's: its kind's, and which of its kind it is, such as
    /// "verse 2".
    pub(crate) fn numbered_name(&self) -> String {
        named(
            MSG_WIZARD_SCENE,
            &[(fill::PART, self.part.word().into()), (fill::NUMBER, self.number.into())],
        )
    }

    /// Whether a player plays here where a person chooses nothing for it.
    pub(crate) fn is_in_by_energy(&self, playing: RhythmPlayer) -> bool {
        self.entries.by_energy.contains(&playing)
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
        if draws.from(DrawSource::DRUM_DROP).random() < DRUM_DROP_CHANCE {
            PreChorusDrums::DropThenBuild
        } else {
            PreChorusDrums::Build
        }
    }
}

/// How the song's drummer and band play: the grid and the swing, a person's where chosen, else the subgenre's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RhythmFeel {
    pub(crate) grid: RhythmGrid,
    pub(crate) swing: Swing,
}

impl RhythmFeel {
    fn of(choices: &WizardChoices) -> RhythmFeel {
        let (chosen, subgenre) = (choices.drummer(), choices.subgenre());
        RhythmFeel {
            grid: chosen.own(&drummer::GRID).unwrap_or(subgenre.grid),
            swing: chosen.own(&drummer::SWING).unwrap_or(subgenre.swing),
        }
    }
}

/// What the subgenre draws for the song where a person chooses nothing: the song's type, whether its last chorus
/// rises and how the drums start its pre-choruses. A page marks these as the subgenre's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubgenrePicks {
    pub(crate) song_type: SongType,
    pub(crate) key_change: ChosenLift,
    pub pre_chorus_drums: PreChorusDrums,
}

/// The type of song the subgenre draws by its types' shares.
fn drawn_song_type(choices: &WizardChoices, draws: &SeededPicks) -> SongType {
    *choices.subgenre().song_types.draw(&mut draws.from(DrawSource::SONG_TYPE))
}

impl SubgenrePicks {
    fn of(choices: &WizardChoices, key: &'static str, draws: &SeededPicks) -> SubgenrePicks {
        let subgenre = choices.subgenre();
        let rises = subgenre.key_change.drawn(key, draws).is_some();
        SubgenrePicks {
            song_type: drawn_song_type(choices, draws),
            pre_chorus_drums: PreChorusDrums::drawn(draws),
            key_change: if rises { ChosenLift::Rises } else { ChosenLift::Kept },
        }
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
    pub(crate) drummer: RhythmFeel,
    pub scale: KeyScale,
    pub(crate) chosen_scale: Option<ScaleType>,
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
    /// The type of song this one is: a person's where chosen, else drawn from the subgenre's types by their shares.
    pub song_type: SongType,
    /// The song's one chorus tune, in the scale's steps before the key places it, where its type has a chorus.
    pub chorus: Option<ChorusTune>,
    /// The song's riff, written first, where its style's first hook is a riff or a groove.
    pub(crate) riff: Option<Riff>,
    /// The song's verse tune, written against its chorus tune, where the song has a chorus apart from its verse.
    pub verse: Option<VerseTune>,
    /// The song's pre-chorus tune, written from its verse and chorus tunes, where a pre-chorus leads into its chorus.
    pub pre_chorus: Option<PreChorusTune>,
    pub frame: TempoAndKey,
    /// The scale steps the key's placement moved every tune by, so that notes read back from the song can be put back
    /// in the steps the tunes are written in.
    pub placed_by: i64,
    pub hook: Hook,
    pub sections: Vec<Section>,
    /// The band as the song plays it, in the subgenre's order.
    pub band: Vec<BandMember>,
    /// The drummer as the song plays it.
    pub drummer: BandDrummer,
    /// What the subgenre drew where a person chose nothing.
    pub subgenre_draws: SubgenrePicks,
    /// The variations each returning verse takes, as drawn and as a person chose.
    pub(crate) verse_returns: VerseReturns,
}

impl Chart {
    /// The song's main tune where it is a tune of four lines, as the chain's main tune node shows it.
    pub fn main_tune(&self) -> Option<&ChorusTune> {
        self.chorus.as_ref().filter(|tune| tune.plan.bars == CHORUS_TUNE_BARS)
    }

    /// The node of the chain the main tune is: the verse's where the verse carries it, else the chorus's.
    pub fn main_tune_node(&self) -> Option<TuneNode> {
        self.main_tune().map(|tune| match tune.plan.part {
            SectionKind::Verse => TuneNode::Verse,
            _ => TuneNode::Chorus,
        })
    }

    /// Whether a node of the chain writes a tune of the song: the hook always, the verse where it carries the main
    /// tune or has one of its own, the others where the song has theirs.
    pub(crate) fn has_tune(&self, node: TuneNode) -> bool {
        let has_own = match node {
            TuneNode::Hook => true,
            TuneNode::Chorus => false,
            TuneNode::Verse => self.verse.is_some(),
            TuneNode::PreChorus => self.pre_chorus.is_some(),
        };
        has_own || self.main_tune_node() == Some(node)
    }

    /// The chart of a song, written from the choices: the same choices give the same chart.
    pub fn write(choices: &WizardChoices) -> Chart {
        let draws = SeededPicks::new(choices.seeds());
        let SongOutline { scale, song_type, loops, form } = SongOutline::new(choices, &draws);
        let song = TuneInputs::new(choices, &form.sections, scale, song_type);
        let tunes = song_tunes(&song, &loops, &draws);
        let written = hook_of(tunes.chorus.as_ref(), &loops, &draws);
        let hook_for_key = hook_for_key(choices, &draws);
        let placement = placement_of(&song, (&hook_for_key, &written), &draws);
        let context = SectionTuneInputs::new(&written, &draws, &tunes, &form.plan);
        let picks = SubgenrePicks::of(choices, placement.key, &draws);
        Chart {
            subgenre: choices.subgenre(),
            song_type,
            chorus: tunes.chorus.clone(),
            riff: tunes.riff.clone(),
            verse: tunes.verse.clone(),
            pre_chorus: tunes.pre_chorus.clone(),
            frame: frame_of(choices, scale, placement.key, &draws),
            placed_by: placement.steps(),
            hook: placed_hook(&written, placement.steps()),
            sections: song_sections(&song, &loops, &context),
            band: band_of(choices),
            drummer: drummer_of(choices),
            subgenre_draws: picks,
            verse_returns: form.plan.returns.clone(),
        }
        .completed(choices)
    }

    /// The chart with what follows from the whole of it: its tunes where the hook's peak is placed, and who plays in
    /// each section.
    fn completed(mut self, choices: &WizardChoices) -> Chart {
        place_tunes(&mut self.sections, self.placed_by);
        self.enter_players(choices);
        self
    }

    /// Writes who plays in each section, by the song's energy curve and order of entry and a person's choices.
    fn enter_players(&mut self, choices: &WizardChoices) {
        let curve = choices.energy_curve();
        let band = EntryBand {
            members: &self.band,
            drummer: &self.drummer,
            order: choices.entry_order(),
            first_entries: self.subgenre.first_entries,
        };
        let places = 0..self.sections.len();
        let sections: Vec<EntrySection<'_>> =
            places.map(|place| self.entry_section(place, curve)).collect();
        let entries = band.entries(&sections);
        for (section, entries) in self.sections.iter_mut().zip(entries) {
            section.entries = entries;
        }
    }

    /// A section as the players' entries are worked out for it.
    fn entry_section(&self, place: usize, curve: EnergyCurve) -> EntrySection<'_> {
        let section = &self.sections[place];
        let peak = last_chorus_place(&self.sections).filter(|_| curve.peaks_at_the_last_chorus());
        let carriers = (0..self.band.len()).filter(|member| self.carries_a_line(*member, section));
        EntrySection {
            part: section.part,
            number: section.number,
            bars: section.bars(),
            energy: section.energy,
            carriers: carriers.map(RhythmPlayer::Member).collect(),
            without_room: self.without_room(section),
            breaks_down: curve.breaks_down(section.part),
            is_before_the_peak: peak == Some(place + 1),
            chosen: &section.plays,
            has_chosen_drums: section.drums.is_some(),
        }
    }

    /// Whether a member that is in the band plays a line of the section's own there: the riff, or the lead's.
    fn carries_a_line(&self, place: usize, section: &Section) -> bool {
        self.band[place].is_in
            && (self.plays_riff(place, section) || self.lead_line(place, section).is_some())
    }

    /// The members whose part has no room beside a section's tune, each with the state it has none in.
    fn without_room(&self, section: &Section) -> Vec<(RhythmPlayer, Intensity)> {
        let states = |place: usize| STATES.map(|state| (place, state));
        let is_crowded = |(place, state): &(usize, Intensity)| {
            !self.band[*place].has_room(*state, &section.tune, section.bars())
        };
        let crowded = (0..self.band.len()).flat_map(states).filter(is_crowded);
        crowded.map(|(place, state)| (RhythmPlayer::Member(place), state)).collect()
    }

    /// The song's last chorus, where the chorus returns: the chorus the song dresses.
    fn last_chorus(&self) -> Option<&Section> {
        last_chorus_place(&self.sections).and_then(|place| self.sections.get(place))
    }

    /// Whether a section is the song's last chorus, where the chorus returns.
    pub(crate) fn is_last_chorus(&self, section: &Section) -> bool {
        let is_it = |last: &Section| (last.part, last.number) == (section.part, section.number);
        self.last_chorus().is_some_and(is_it)
    }

    /// How a member's instrument doubles the tune of a section in the key the section plays in, as it is heard.
    pub(crate) fn fitting_double(&self, member: &BandMember, section: &Section) -> LeadDouble {
        let key = self.frame.raised_key.unwrap_or(self.frame.key);
        let pitches = Pitches::of(key, self.frame.shape());
        fitting_double(&section.tune, member.sound, &pitches)
    }

    /// How the lead at a place doubles the last chorus where a person chooses nothing; None where the song has no
    /// last chorus.
    pub(crate) fn subgenre_double(&self, place: usize) -> Option<LeadDouble> {
        let member = self.band.get(place)?;
        Some(self.fitting_double(member, self.last_chorus()?))
    }

    /// What the lead plays of its own in a section: its double of the tune in the last chorus, a person's where chosen,
    /// else its solo or its answers; None for any other player, or where the section gives the lead no line.
    pub(crate) fn lead_line(&self, place: usize, section: &Section) -> Option<LeadLine> {
        let member = self.band.get(place)?;
        if member.style.role != PlayerRole::LeadFills {
            return None;
        }
        if self.is_last_chorus(section) {
            let double = member.double.unwrap_or_else(|| self.fitting_double(member, section));
            return (double != LeadDouble::Off).then_some(LeadLine::Double(double));
        }
        (!section.solo.is_empty()).then_some(LeadLine::Solo)
    }

    /// The shape of a section's drums: a person's where chosen, else the subgenre's.
    pub(crate) fn drum_shape(&self, section: &Section) -> DrumShape {
        DrumShape::of(section, self.subgenre_draws.pre_chorus_drums)
    }

    /// The section the song peaks in: the last of those of its highest Energy.
    pub(crate) fn peak(&self) -> Option<&Section> {
        self.sections.iter().max_by_key(|section| section.energy)
    }

    /// The song's length in bars.
    pub fn bars(&self) -> usize {
        self.sections.iter().map(Section::bars).sum()
    }

    /// The riff a member of the band plays: the song's riff, where the member is the first of the role the style gives
    /// its riff to.
    pub fn riff_of(&self, place: usize) -> Option<&Riff> {
        let style = self.subgenre.riff?;
        let carrier = self.band.iter().position(|member| member.style.role == style.role)?;
        (carrier == place).then_some(self.riff.as_ref()?)
    }

    /// Whether a member plays the song's riff in a section, in place of its way of playing.
    pub fn plays_riff(&self, place: usize, section: &Section) -> bool {
        self.riff_of(place).is_some() && RIFF_PARTS.contains(&section.part)
    }

    /// Whether a player of the band plays in a section.
    pub fn plays(&self, player: usize, section: &Section) -> bool {
        self.level(player, section).is_some()
    }

    /// The state a player of the band plays a section in; None where it sits the section out.
    pub fn level(&self, player: usize, section: &Section) -> Option<Intensity> {
        self.level_of(RhythmPlayer::Member(player), section)
    }

    /// The state a player of the band or the drummer plays a section in; None where it sits the section out.
    pub fn level_of(&self, playing: RhythmPlayer, section: &Section) -> Option<Intensity> {
        section.entries.of(playing).map(|entry| entry.state)
    }

    /// The state a section's Energy gives a player of the band or the drummer; None under a player's first state.
    pub(crate) fn state_by_energy(
        &self,
        playing: RhythmPlayer,
        section: &Section,
    ) -> Option<Intensity> {
        match playing {
            RhythmPlayer::Member(place) => self.band.get(place)?.style.state_at(section.energy),
            RhythmPlayer::Drummer => self.drummer.style.state_at(section.energy),
        }
    }

    /// The name of each kind of section with one that a player plays at a level, in the song's order, its last chorus
    /// told apart from its others.
    pub(crate) fn sections_at(&self, playing: RhythmPlayer, level: Intensity) -> Vec<&'static str> {
        let at_level = |section: &&Section| self.level_of(playing, section) == Some(level);
        let sections = self.sections.iter().filter(at_level);
        let names: Vec<&'static str> = sections.map(|section| self.section_name(section)).collect();
        let is_first = |place: &usize| !names[..*place].contains(&names[*place]);
        (0..names.len()).filter(is_first).map(|place| names[place]).collect()
    }

    /// A section's name in a list of the song's: its kind's, the last chorus told apart from the others.
    fn section_name(&self, section: &Section) -> &'static str {
        if self.is_last_chorus(section) {
            return labels::MSG_WIZARD_LAST_CHORUS;
        }
        section.part.word()
    }

    /// The name of a player of the band, its track's, or of the drummer.
    pub(crate) fn player_name(&self, playing: RhythmPlayer) -> &'static str {
        match playing {
            RhythmPlayer::Member(place) => self.band.get(place).map_or("", |each| each.style.track),
            RhythmPlayer::Drummer => labels::MSG_WIZARD_DRUMS_NODE,
        }
    }

    /// What a row of a player's or the drummer's traits plays, by its place in the table of their rows; None for one
    /// the player does not have.
    pub(crate) fn played_row(&self, playing: RhythmPlayer, place: usize) -> Option<&PlayedRow> {
        let rows = match playing {
            RhythmPlayer::Member(member) => &self.band.get(member)?.rows,
            RhythmPlayer::Drummer => &self.drummer.rows,
        };
        rows.get(place)?.as_ref()
    }
}

/// The chords for the scale a person chose: the style's loops for the nearest of its scales (minor loops for a scale
/// with a minor third, major loops otherwise), else any of its scales drawn by its share, so that any scale may be
/// chosen for any style (SW20); and with no choice, a scale drawn by its share.
fn harmony_of(choices: &WizardChoices, draws: &SeededPicks) -> &'static ScaleHarmony {
    let subgenre = choices.subgenre();
    choices
        .scale()
        .and_then(|chosen| subgenre.harmony_in(nearest_family(chosen)))
        .unwrap_or_else(|| subgenre.harmony.draw(&mut draws.from(DrawSource::SCALE)))
}

/// A drawn form, given a pre-chorus before each chorus that follows a verse as often as the subgenre's share says,
/// where the song has a chorus of its own, the style writes a pre-chorus's tune, and the form has none.
fn pre_choruses_given(
    subgenre: &Subgenre,
    song_type: SongType,
    drawn: &[FormSection],
    draws: &SeededPicks,
) -> Vec<FormSection> {
    let has_one = drawn.iter().any(|each| each.part == SectionKind::PreChorus);
    let presets = &subgenre.by_type;
    let writes_one = presets.chorus.as_ref().is_some_and(|chorus| chorus.pre_chorus_tune.is_some());
    let may_have_one = song_type.reads(PresetGroup::PreChorusShare) && writes_one && !has_one;
    let is_drawn = presets
        .pre_chorus_share
        .is_some_and(|share| draws.from(DrawSource::PRE_CHORUS_CHANCE).random() < share.chance());
    if may_have_one && is_drawn {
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
/// length; with the variations each returning verse takes.
fn form_of(
    choices: &WizardChoices,
    song_type: SongType,
    scale: KeyScale,
    draws: &SeededPicks,
) -> PlannedForm {
    let subgenre = choices.subgenre();
    let solo = SoloInputs { style: subgenre.solo, grid: RhythmFeel::of(choices).grid, scale };
    if let Some(own) = choices.form() {
        let returns = VerseReturns::drawn(own, VerseLength::Kept, draws);
        return PlannedForm { sections: own.to_vec(), plan: SectionPlan { returns, solo } };
    }
    let drawn = subgenre.forms.draw(&mut draws.from(DrawSource::FORM));
    let (sections, length) = if song_type.has_refrain() {
        (refrain_form(drawn), VerseLength::Kept)
    } else {
        let given = pre_choruses_given(subgenre, song_type, drawn, draws);
        (given, VerseLength::MayHalve)
    };
    let sections: Vec<ChosenSection> = sections.into_iter().map(ChosenSection::of_form).collect();
    let returns = VerseReturns::drawn(&sections, length, draws);
    PlannedForm { sections: returns.shortened(sections), plan: SectionPlan { returns, solo } }
}

/// What a song has before its tunes are written: its scale, its type, each kind of section's chords, and its form.
struct SongOutline {
    scale: KeyScale,
    song_type: SongType,
    loops: Loops,
    form: PlannedForm,
}

impl SongOutline {
    fn new(choices: &WizardChoices, draws: &SeededPicks) -> SongOutline {
        let harmony = harmony_of(choices, draws);
        let song_type = choices.own(&SONG_TYPE).unwrap_or(drawn_song_type(choices, draws));
        SongOutline {
            scale: harmony.scale,
            song_type,
            loops: loops_of(harmony, song_type, draws, choices.chords()),
            form: form_of(choices, song_type, harmony.scale, draws),
        }
    }
}

/// A song's form, and how its sections are written beyond their tunes.
struct PlannedForm {
    sections: Vec<ChosenSection>,
    plan: SectionPlan,
}

/// The Energy the energy curve gives each section.
fn curve_energies(choices: &WizardChoices, form: &[ChosenSection]) -> Vec<i64> {
    let sections: Vec<FormSection> = form.iter().map(ChosenSection::section).collect();
    let plan = EnergyInputs {
        form: &sections,
        levels: &choices.subgenre().energy,
        energy_curve: choices.energy_curve(),
        contrast: choices.own(&CONTRAST).unwrap_or(choices.contrast_strengths().energy_contrast()),
    };
    plan.energies()
}

/// The hook the song's key is chosen for: the one drawn from the settings' seed.
fn hook_for_key(choices: &WizardChoices, draws: &SeededPicks) -> Hook {
    let draws = draws.of_the_settings();
    let SongOutline { scale, song_type, loops, form } = SongOutline::new(choices, &draws);
    let song = TuneInputs::new(choices, &form.sections, scale, song_type);
    let tunes = song_tunes(&song, &loops, &draws);
    hook_of(tunes.chorus.as_ref(), &loops, &draws)
}

/// The key that puts the peak of one hook in the singer's high window, and the octaves the song's own hook moves by in
/// that key, in the scale a person chose, else the one drawn.
fn placement_of(
    song: &TuneInputs<'_>,
    (hook_for_key, written): (&Hook, &Hook),
    draws: &SeededPicks,
) -> KeyPlacement {
    let choices = song.choices;
    let peak_of = |hook: &Hook| hook.notes.iter().map(|note| note.step).max().unwrap_or(0);
    let search = KeyChoiceInputs {
        subgenre: choices.subgenre(),
        chosen: choices.own(&KEY).map(RootName::word),
        peak_for_key: peak_of(hook_for_key),
        peak: peak_of(written),
        shape: choices.scale().map_or(song.scale.shape(), |chosen| chosen.shape()),
    };
    place_peak(&search, &mut draws.from(DrawSource::KEY))
}

/// The loops of each kind of section, drawn from the scale's, and the chord that sets a chorus up. In a song with a
/// chorus of its own, the verse's, pre-chorus's and chorus's loops are drawn by how well each fits its section's job
/// and the chorus takes the verse's in a song of one progression; in other types of song each loop has its own
/// weights.
fn loops_of(
    harmony: &'static ScaleHarmony,
    song_type: SongType,
    draws: &SeededPicks,
    own: &ChosenChords,
) -> Loops {
    let drawn = LoopPick::for_song_type(song_type);
    let verse = harmony.verse.draw_by_fit(
        |chords| drawn.fit(verse_fit, chords),
        &mut draws.from(DrawSource::VERSE_LOOP),
    );
    let pre_chorus = harmony.pre_chorus.draw_by_fit(
        |chords| drawn.fit(pre_chorus_fit, chords),
        &mut draws.from(DrawSource::PRE_CHORUS_LOOP),
    );
    let chorus = match song_type.shares_chords() {
        true => verse,
        false => harmony.chorus.draw_by_fit(
            |chords| drawn.fit(chorus_fit, chords),
            &mut draws.from(DrawSource::CHORUS_LOOP),
        ),
    };
    let bridge = harmony.bridge.draw(&mut draws.from(DrawSource::BRIDGE_LOOP));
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
    let band = &choices.subgenre().tempo;
    choices.own(&TEMPO).unwrap_or_else(|| {
        let drawn = draws
            .from(DrawSource::TEMPO)
            .randint(i128::from(band.slowest), i128::from(band.fastest));
        drawn as i64
    })
}

/// The band: each of the subgenre's players with the person's choices laid over it.
fn band_of(choices: &WizardChoices) -> Vec<BandMember> {
    let grid = RhythmFeel::of(choices).grid;
    choices
        .subgenre()
        .players
        .iter()
        .zip(choices.players())
        .map(|(style, choice)| BandMember::of(style, choice, grid))
        .collect()
}

/// The drummer: the subgenre's with the person's choices laid over it.
fn drummer_of(choices: &WizardChoices) -> BandDrummer {
    let grid = RhythmFeel::of(choices).grid;
    BandDrummer::of(&choices.subgenre().drums, choices.drummer(), grid)
}

/// Notes moved by a number of scale steps.
fn moved(notes: &[TuneNote], steps: i64) -> Vec<TuneNote> {
    notes.iter().map(|note| TuneNote { step: note.step + steps, ..*note }).collect()
}

/// The hook as written, moved by the steps that place its peak.
fn placed_hook(written: &Hook, steps: i64) -> Hook {
    Hook { notes: moved(&written.notes, steps) }
}

/// The song's sections: the form's, each with its chords, tune and Energy.
fn song_sections(
    song: &TuneInputs<'_>,
    loops: &Loops,
    context: &SectionTuneInputs<'_>,
) -> Vec<Section> {
    let mut sections = sections_of(song.form, loops, context);
    let energies = curve_energies(song.choices, song.form);
    for ((section, own), curve) in sections.iter_mut().zip(song.form).zip(energies) {
        section.curve_energy = curve;
        section.energy = own.own(&section::ENERGY).unwrap_or(curve);
    }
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
        chosen_scale: choices.scale(),
    }
}

/// The key the last chorus rises to: a whole step up where a person chose that it rises, none where a person chose
/// that it keeps the key, else as the subgenre draws.
fn raised_key_of(
    choices: &WizardChoices,
    key: &'static str,
    draws: &SeededPicks,
) -> Option<&'static str> {
    match choices.own(&KEY_CHANGE) {
        Some(ChosenLift::Rises) => whole_step_above(key),
        Some(ChosenLift::Kept) => None,
        None => choices.subgenre().key_change.drawn(key, draws),
    }
}

/// The song's hook: the chorus tune's where the song has one, else one chosen over the chorus's first two chords.
fn hook_of(chorus: Option<&ChorusTune>, loops: &Loops, draws: &SeededPicks) -> Hook {
    match chorus {
        Some(tune) => Hook { notes: tune.plan.hook.clone() },
        None => choose_hook(&loops.chorus[..HOOK_BARS], draws),
    }
}

/// Each section's tune and solo moved by the steps that place the hook's peak.
fn place_tunes(sections: &mut [Section], steps: i64) {
    for section in sections {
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
        let FormSection { part, bars } = own.section();
        let next = form.get(place + 1).map(|next| next.get(&section::KIND));
        let chords = chords_of(part, bars, next, loops);
        let number = number_of(&sections, part);
        let (tune, solo) = lines_of(part, number, &chords, context);
        sections.push(Section {
            part,
            number,
            tune,
            solo,
            chords,
            energy: 0,
            curve_energy: 0,
            entries: SectionEntries::default(),
            plays: own.plays(),
            drums: own.own(&section::DRUMS),
            transition: own.own(&section::TRANSITION),
            fade: own.get(&section::FADE),
            direction: own.direction(),
        });
    }
    sections
}

/// A section's tune, and the line its lead plays.
fn lines_of(
    part: SectionKind,
    number: i64,
    chords: &[Numeral],
    context: &SectionTuneInputs<'_>,
) -> (Vec<TuneNote>, Vec<TuneNote>) {
    let end = chords.len() * TICKS_IN_A_BAR;
    let tune = cut_at(&tune_of(part, number, chords, context), end);
    let mut solo = lead_line_of(part, chords, context);
    solo.extend(verse_fills(part, number, &tune, context));
    let solo = cut_at(&solo, end);
    (tune, solo)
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
            .filter(|tune| tune.plan.part == SectionKind::Chorus)
            .map(|tune| tune.answers_over_bars(chords.len()))
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}
