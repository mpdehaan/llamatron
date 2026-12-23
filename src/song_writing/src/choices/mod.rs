// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person chose in the song wizard, or left to the subgenre: the song's own choices, each a declared setting
//! reached through its declaration (`choices.own(&TEMPO)`, `choices.set(&ENERGY_CURVE, value)`), left out where the
//! subgenre's stands; and the choices of its form's sections, its players, its drummer and its composition, each an
//! object of its own. Nothing here is written to a file.

pub mod composition;
pub mod drummer;
pub(crate) mod level_starts;
pub mod member;
pub mod own_form;
pub mod played_rows;
pub mod section;
pub mod section_player;
#[cfg(test)]
mod tests;
pub mod trait_choice;

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::{ControlKind, Gauge, Strides};
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::inherited::InheritedFrom;
use llamatron_core::editing::kind::ValueKind as _;
use llamatron_core::editing::kinds::choice::ChoiceKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value::ValueAccess;
use llamatron_core::editing::value_error::ValueError;
use llamatron_core::editing::word::ClosedSet;
use llamatron_model::kinds::checked::CheckedKind;
use llamatron_model::objects::choices::root_name::RootName;
use llamatron_model::objects::song::settings::{MAX_TEMPO, MIN_TEMPO};
use llamatron_model::values::scale::{ScaleType, SCALE_TYPE_KIND};
use llamatron_strings::text::fill;
use llamatron_strings::{labels, named};

use crate::band::RhythmPlayer;
use crate::chart::{Chart, Section, SectionKind};
use crate::choices::composition::{Composition, TuneNode};
use crate::choices::drummer::DrummerChoices;
use crate::choices::member::MemberChoices;
use crate::choices::played_rows::PlayedRow;
use crate::choices::section::ChosenSection;
use crate::choices::trait_choice::TraitChoices;
use crate::constants::tabs::{FORM_TAB, GENRE_TAB};
use crate::constants::wizard::ChoiceWord;
use crate::contrast::{ContrastStrengths, Strength};
use crate::draws::SongSeeds;
use crate::energy::{EnergyCurve, LEAST_CONTRAST, MOST_CONTRAST};
use crate::entries::EntryOrder;
use crate::genres::{presets_of, SUBGENRES};
use crate::own_chords::{BarChord, ChosenChords};
use crate::song_type::SongType;
use crate::subgenre::Subgenre;

/// Whether a person chose that the last chorus rises a whole step, or keeps the song's key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChosenLift {
    Rises,
    Kept,
}

/// Each choice of the last chorus's key, by the name a person sees.
impl ClosedSet for ChosenLift {
    const ALL: &'static [ChosenLift] = &[ChosenLift::Rises, ChosenLift::Kept];
    const WORDS: &'static [&'static str] =
        &[labels::MSG_WIZARD_KEY_RISES, labels::MSG_WIZARD_KEY_KEPT];
    const ORDER: PickerOrder = PickerOrder::ByNameAfter(labels::MSG_WIZARD_KEY_KEPT);
}

/// A number the wizard draws as a gauge, stepped one at a time.
pub(crate) const GAUGED: ControlKind = ControlKind::Gauge(Gauge::even(Strides::ONES));

/// The genre the song is written in; choosing another starts every choice again from its first subgenre.
pub(crate) static GENRE: Setting<TypedTextKind> =
    Setting::optional(ChoiceWord::GENRE, labels::MSG_GENRE_LABEL, TypedTextKind)
        .drawn(ControlKind::Chosen);
/// The subgenre whose presets the song is written from; choosing another starts every choice again.
pub(crate) static SUBGENRE: Setting<TypedTextKind> =
    Setting::optional(ChoiceWord::SUBGENRE, labels::MSG_SUBGENRE_LABEL, TypedTextKind)
        .drawn(ControlKind::Chosen);
/// The key the song is in, by its root; the subgenre's draw where it is left out.
pub static KEY: Setting<ChoiceKind<RootName>> =
    Setting::optional(ChoiceWord::KEY, labels::MSG_WIZARD_KEY_LABEL, ChoiceKind::as_written());
/// The song's tempo, in beats a minute.
pub(crate) static TEMPO: Setting<WholeKind> = Setting::optional(
    ChoiceWord::TEMPO,
    labels::MSG_TEMPO_LABEL,
    WholeKind::between(MIN_TEMPO, MAX_TEMPO),
);
/// The scale the song is played in, by its type's name: any type of seven notes, whatever the subgenre's (SW20).
pub static SCALE: Setting<CheckedKind<String>> =
    Setting::optional(ChoiceWord::SCALE, labels::MSG_SCALE_LABEL, SCALE_TYPE_KIND);
/// The shape of the song's Energy.
pub static ENERGY_CURVE: Setting<ChoiceKind<EnergyCurve>> = Setting::optional(
    ChoiceWord::ENERGY_CURVE,
    labels::MSG_WIZARD_ENERGY_CURVE_LABEL,
    ChoiceKind::as_written(),
);
/// The order the players come in by.
pub static ENTRY_ORDER: Setting<ChoiceKind<EntryOrder>> = Setting::optional(
    ChoiceWord::ENTRY_ORDER,
    labels::MSG_WIZARD_ENTRY_ORDER_LABEL,
    ChoiceKind::as_written(),
);
/// How far the energy curve's steps move each section from the level the subgenre writes for it.
pub static CONTRAST: Setting<WholeKind> = Setting::optional(
    ChoiceWord::CONTRAST,
    labels::MSG_WIZARD_CONTRAST_LABEL,
    WholeKind::between(LEAST_CONTRAST, MOST_CONTRAST),
)
.drawn(GAUGED);
/// The type of song.
pub(crate) static SONG_TYPE: Setting<ChoiceKind<SongType>> = Setting::optional(
    ChoiceWord::SONG_TYPE,
    labels::MSG_WIZARD_SONG_TYPE_LABEL,
    ChoiceKind::as_written(),
);
/// Whether the last chorus rises a whole step.
pub(crate) static KEY_CHANGE: Setting<ChoiceKind<ChosenLift>> = Setting::optional(
    ChoiceWord::KEY_CHANGE,
    labels::MSG_WIZARD_KEY_CHANGE_LABEL,
    ChoiceKind::as_written(),
);
/// How far the chorus's tune stands above the verse's.
pub(crate) static REGISTER: Setting<ChoiceKind<Strength>> = Setting::optional(
    ChoiceWord::REGISTER,
    labels::MSG_WIZARD_REGISTER_LABEL,
    ChoiceKind::as_written(),
);
/// How much busier the verse's tune is than the chorus's.
pub(crate) static NOTE_DENSITY: Setting<ChoiceKind<Strength>> = Setting::optional(
    ChoiceWord::NOTE_DENSITY,
    labels::MSG_WIZARD_NOTE_DENSITY_LABEL,
    ChoiceKind::as_written(),
);
/// How much more the chorus's tune holds long notes.
pub(crate) static SUSTAINED_NOTES: Setting<ChoiceKind<Strength>> = Setting::optional(
    ChoiceWord::SUSTAINED_NOTES,
    labels::MSG_WIZARD_SUSTAINED_NOTES_LABEL,
    ChoiceKind::as_written(),
);
/// How much more of the band plays in the chorus.
pub(crate) static INSTRUMENTATION: Setting<ChoiceKind<Strength>> = Setting::optional(
    ChoiceWord::INSTRUMENTATION,
    labels::MSG_WIZARD_INSTRUMENTATION_LABEL,
    ChoiceKind::as_written(),
);

/// Where the wizard's choices stand: the song as written from them, the songs the subgenre would write for the key and
/// tempo and for the scale where a person leaves each to it, the song it would write for the composition's melody
/// method and structures, the place of the section or player a row is of, the player it is of, the node of the chain a
/// composition's row is of, and the row of traits a trait's row is.
pub struct WizardChoicesContext<'a> {
    pub chart: &'a Chart,
    pub drawn_key: &'a Chart,
    pub drawn_scale: &'a Chart,
    pub drawn_composition: &'a Chart,
    pub place: usize,
    pub playing: Option<RhythmPlayer>,
    pub node: Option<TuneNode>,
    pub row: Option<TraitsRow<'a>>,
}

/// A row of a player's or the drummer's traits: who plays it, and what it plays in the song.
#[derive(Clone, Copy, Debug)]
pub struct TraitsRow<'a> {
    pub(crate) playing: RhythmPlayer,
    pub(crate) played: &'a PlayedRow,
}

/// What a person chose, or left to the subgenre: the subgenre, the seeds, the song's own choices, and the choices of
/// its form, its players, its drummer, its composition and its chords.
#[derive(Clone)]
pub struct WizardChoices {
    subgenre: &'static Subgenre,
    seeds: SongSeeds,
    settings: Settings,
    form: Option<Vec<ChosenSection>>,
    players: Vec<MemberChoices>,
    drummer: DrummerChoices,
    composition: Composition,
    chords: ChosenChords,
}

/// One of the song's own choices, as its layout lists it.
type SongChoice<'a> = ObjectSetting<WizardChoices, WizardChoicesContext<'a>>;

impl HasSettings for WizardChoices {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl<'a> HasLayout<WizardChoicesContext<'a>> for WizardChoices {
    /// Choices of these settings, everything else left to the first subgenre.
    fn of(settings: Settings) -> WizardChoices {
        WizardChoices { settings, ..WizardChoices::new(SUBGENRES[0], 0) }
    }

    /// The song's choices: those of its style, its key and its tempo on the Genre tab, and those of its song as a whole
    /// on the Form tab, in groups under headings.
    fn layout() -> ObjectLayout<WizardChoices, WizardChoicesContext<'a>> {
        let mut entries = style_entries();
        entries.push(
            ObjectSetting::of(&TEMPO)
                .inherited_from(InheritedFrom::Subgenre, drawn_tempo)
                .remarked_by(|choices, _| tempo_range(choices)),
        );
        let style = entries.iter().map(ObjectSetting::id).collect();
        let mut groups = Vec::new();
        for (heading, group) in song_groups() {
            groups.push((Some(heading), group.iter().map(ObjectSetting::id).collect()));
            entries.extend(group);
        }
        ObjectLayout::filed(entries)
            .tab(GENRE_TAB, vec![(Some(labels::MSG_WIZARD_GENRE_HEADING), style)])
            .tab(FORM_TAB, groups)
    }
}

/// The choices that decide the music's style and key.
fn style_entries<'a>() -> Vec<SongChoice<'a>> {
    vec![
        ObjectSetting::with_access(&GENRE, genre_access).offering(genres),
        ObjectSetting::with_access(&SUBGENRE, subgenre_access).offering(subgenres),
        ObjectSetting::of(&SCALE)
            .offering(seven_note_scales)
            .inherited_from(InheritedFrom::Subgenre, drawn_scale),
        ObjectSetting::of(&KEY).inherited_from(InheritedFrom::Subgenre, drawn_key),
    ]
}

/// The choices of the song as a whole in their groups, each under its heading.
fn song_groups<'a>() -> Vec<(&'static str, Vec<SongChoice<'a>>)> {
    vec![
        (labels::MSG_WIZARD_SONG_STRUCTURE_HEADING, structure_entries()),
        (labels::MSG_WIZARD_SONG_ENERGY_HEADING, energy_entries()),
        (labels::MSG_WIZARD_VERSE_AGAINST_CHORUS_HEADING, contrast_entries()),
        (labels::MSG_WIZARD_ARRANGEMENT_HEADING, arrangement_entries()),
    ]
}

/// The choice of the song's type, which gives it its sections.
fn structure_entries<'a>() -> Vec<SongChoice<'a>> {
    vec![ObjectSetting::of(&SONG_TYPE)
        .offering(subgenre_song_types)
        .inherited_from(InheritedFrom::Subgenre, |_, at| {
            SONG_TYPE.kind().to_plain(&at.chart.subgenre_draws.song_type)
        })]
}

/// The choices of the song's Energy: its curve, with the section it peaks in under it, and Contrast.
fn energy_entries<'a>() -> Vec<SongChoice<'a>> {
    vec![
        ObjectSetting::of(&ENERGY_CURVE)
            .inherited_from(InheritedFrom::Subgenre, |choices: &WizardChoices, _| {
                ENERGY_CURVE.kind().to_plain(choices.subgenre.energy_curves.usual())
            })
            .remarked_by(|_, at: &WizardChoicesContext<'a>| peak_text(at.chart)),
        ObjectSetting::of(&CONTRAST).inherited_from(InheritedFrom::Subgenre, |choices, _| {
            PlainValue::Whole(choices.contrast_strengths().energy_contrast())
        }),
    ]
}

/// The section a song peaks in, as the line under its energy curve says it.
fn peak_text(chart: &Chart) -> String {
    let name = chart.peak().map(Section::numbered_name).unwrap_or_default();
    named(labels::MSG_WIZARD_PEAK_SUMMARY, &[(fill::NAME, name.as_str().into())])
}

/// The choices of the order the song's players come in by and of its key change.
fn arrangement_entries<'a>() -> Vec<SongChoice<'a>> {
    vec![
        ObjectSetting::of(&ENTRY_ORDER).inherited_from(InheritedFrom::Subgenre, |choices, _| {
            ENTRY_ORDER.kind().to_plain(choices.subgenre.entry_orders.usual())
        }),
        ObjectSetting::of(&KEY_CHANGE).inherited_from(InheritedFrom::Subgenre, |_, at| {
            KEY_CHANGE.kind().to_plain(&at.chart.subgenre_draws.key_change)
        }),
    ]
}

/// The four strengths of contrast between verse and chorus.
fn contrast_entries<'a>() -> Vec<SongChoice<'a>> {
    vec![
        ObjectSetting::of(&REGISTER).inherited_from(InheritedFrom::Subgenre, |choices, _| {
            REGISTER.kind().to_plain(&choices.subgenre.contrast.register)
        }),
        ObjectSetting::of(&NOTE_DENSITY).inherited_from(InheritedFrom::Subgenre, |choices, _| {
            NOTE_DENSITY.kind().to_plain(&choices.subgenre.contrast.note_density)
        }),
        ObjectSetting::of(&SUSTAINED_NOTES).inherited_from(
            InheritedFrom::Subgenre,
            |choices, _| {
                SUSTAINED_NOTES.kind().to_plain(&choices.subgenre.contrast.sustained_notes)
            },
        ),
        ObjectSetting::of(&INSTRUMENTATION).inherited_from(
            InheritedFrom::Subgenre,
            |choices, _| {
                INSTRUMENTATION.kind().to_plain(&choices.subgenre.contrast.instrumentation)
            },
        ),
    ]
}

/// The song's genre, read from its subgenre and stored by starting the choices again.
fn genre_access() -> ValueAccess<WizardChoices> {
    let genre = |choices: &WizardChoices| PlainValue::Text(choices.subgenre.genre.to_string());
    ValueAccess::plain(
        genre,
        |choices, plain| choices.set_genre(plain.choice_text().as_deref()),
        genre,
    )
}

/// The song's subgenre, by its name, stored by starting the choices again.
fn subgenre_access() -> ValueAccess<WizardChoices> {
    let subgenre = |choices: &WizardChoices| PlainValue::Text(choices.subgenre.name.to_string());
    ValueAccess::plain(
        subgenre,
        |choices, plain| choices.set_subgenre(plain.choice_text()),
        subgenre,
    )
}

/// Every genre the wizard writes, in the order its subgenres are registered.
fn genres(_: &WizardChoices, _: &WizardChoicesContext<'_>) -> Vec<LabeledChoice> {
    let mut genres: Vec<&str> = Vec::new();
    for subgenre in SUBGENRES {
        if !genres.contains(&subgenre.genre) {
            genres.push(subgenre.genre);
        }
    }
    genres.into_iter().map(|genre| LabeledChoice::word(genre, genre.to_string())).collect()
}

/// The subgenres of the song's genre, in their registered order.
fn subgenres(choices: &WizardChoices, _: &WizardChoicesContext<'_>) -> Vec<LabeledChoice> {
    let of_genre = SUBGENRES.iter().filter(|subgenre| subgenre.genre == choices.subgenre.genre);
    of_genre.map(|subgenre| LabeledChoice::word(subgenre.name, subgenre.name.to_string())).collect()
}

/// Every scale of seven notes, whatever the subgenre's (SW20).
fn seven_note_scales(_: &WizardChoices, _: &WizardChoicesContext<'_>) -> Vec<LabeledChoice> {
    let scale = |scale: ScaleType| {
        let name = scale.file_name();
        LabeledChoice::word(&name, ScaleType::shown_name_of(&name))
    };
    ScaleType::seven_note_types().into_iter().map(scale).collect()
}

/// The types of song the subgenre writes.
fn subgenre_song_types(
    choices: &WizardChoices,
    _: &WizardChoicesContext<'_>,
) -> Vec<LabeledChoice> {
    let song_types = choices.subgenre.song_types.entries().iter().map(|share| share.value);
    song_types
        .map(|song_type| LabeledChoice::word(song_type.word(), song_type.word().to_string()))
        .collect()
}

/// A closed set's value as a row takes it, by its word; nothing for none.
fn word_or_nothing<W: ClosedSet>(value: Option<W>) -> PlainValue {
    value.map_or(PlainValue::Nothing, |value| PlainValue::Text(value.word().to_string()))
}

fn drawn_scale(_: &WizardChoices, at: &WizardChoicesContext<'_>) -> PlainValue {
    PlainValue::Text(at.drawn_scale.frame.scale.kind().to_string())
}

fn drawn_key(_: &WizardChoices, at: &WizardChoicesContext<'_>) -> PlainValue {
    PlainValue::Text(at.drawn_key.frame.key.to_string())
}

fn drawn_tempo(_: &WizardChoices, at: &WizardChoicesContext<'_>) -> PlainValue {
    PlainValue::Whole(at.drawn_key.frame.tempo)
}

/// The tempos the subgenre draws from, as the line under Tempo says them.
fn tempo_range(choices: &WizardChoices) -> String {
    let tempo = &choices.subgenre.tempo;
    named(
        labels::MSG_WIZARD_TEMPO_RANGE,
        &[(fill::LOWEST, tempo.slowest.into()), (fill::HIGHEST, tempo.fastest.into())],
    )
}

impl WizardChoices {
    /// Choices that leave everything to the subgenre, the song's settings and its tunes drawn from one seed.
    pub fn new(subgenre: &'static Subgenre, seed: i64) -> WizardChoices {
        WizardChoices::from_seeds(subgenre, SongSeeds::from_one(seed))
    }

    /// Choices that leave everything to the subgenre.
    pub(crate) fn from_seeds(subgenre: &'static Subgenre, seeds: SongSeeds) -> WizardChoices {
        WizardChoices {
            subgenre,
            seeds,
            settings: Settings::default(),
            form: None,
            players: vec![MemberChoices::default(); subgenre.players.len()],
            drummer: DrummerChoices::default(),
            composition: Composition::default(),
            chords: ChosenChords::default(),
        }
    }

    pub fn subgenre(&self) -> &'static Subgenre {
        self.subgenre
    }

    pub(crate) fn seeds(&self) -> SongSeeds {
        self.seeds
    }

    /// Starts every choice again from the first subgenre of a genre, the first genre's for None; nothing changes where
    /// the genre is the song's already.
    fn set_genre(&mut self, genre: Option<&str>) -> Result<(), ValueError> {
        let genre = genre.unwrap_or(SUBGENRES[0].genre);
        if genre == self.subgenre.genre {
            return Ok(());
        }
        let first = SUBGENRES.iter().find(|subgenre| subgenre.genre == genre);
        self.start_again(first.copied().ok_or_else(ValueError::wrong_kind)?);
        Ok(())
    }

    /// Starts every choice again from a subgenre of the song's genre, by its name, its first for None; nothing changes
    /// where the subgenre is the song's already.
    fn set_subgenre(&mut self, name: Option<String>) -> Result<(), ValueError> {
        let genre = self.subgenre.genre;
        let named = match name {
            Some(name) => presets_of(genre, &name),
            None => SUBGENRES.iter().copied().find(|subgenre| subgenre.genre == genre),
        };
        let subgenre = named.ok_or_else(ValueError::wrong_kind)?;
        if subgenre.name != self.subgenre.name {
            self.start_again(subgenre);
        }
        Ok(())
    }

    /// Leaves everything to another subgenre, which has other tunes and chords than the one before it.
    fn start_again(&mut self, subgenre: &'static Subgenre) {
        *self = WizardChoices::from_seeds(subgenre, self.seeds.for_subgenre(subgenre.name));
    }

    /// The scale a person chose, as its type.
    pub(crate) fn scale(&self) -> Option<ScaleType> {
        self.own(&SCALE).and_then(|name| ScaleType::named(&name))
    }

    /// A person's own form, where one was made.
    pub(crate) fn form(&self) -> Option<&[ChosenSection]> {
        self.form.as_deref()
    }

    pub fn set_form(&mut self, form: Option<Vec<ChosenSection>>) {
        self.form = form;
    }

    /// Whether other choices are the same but for the form's sections.
    pub(crate) fn differs_in_form_alone(&self, other: &WizardChoices) -> bool {
        (self.subgenre.genre, self.subgenre.name, self.seeds)
            == (other.subgenre.genre, other.subgenre.name, other.seeds)
            && self.settings == other.settings
            && self.players == other.players
            && self.drummer == other.drummer
            && self.composition == other.composition
            && self.chords == other.chords
    }

    /// A person's choices about each player of the subgenre's band, in the band's order.
    pub fn players(&self) -> &[MemberChoices] {
        &self.players
    }

    /// The choices about one player, to change.
    pub fn player_mut(&mut self, place: usize) -> Option<&mut MemberChoices> {
        self.players.get_mut(place)
    }

    /// A person's choices about the drummer.
    pub fn drummer(&self) -> &DrummerChoices {
        &self.drummer
    }

    pub fn drummer_mut(&mut self) -> &mut DrummerChoices {
        &mut self.drummer
    }

    /// The choices for the rows of traits of a player or of the drummer, to change; None for a player the band has not.
    pub fn traits_mut(&mut self, playing: RhythmPlayer) -> Option<&mut TraitChoices> {
        match playing {
            RhythmPlayer::Member(place) => Some(self.player_mut(place)?.traits_mut()),
            RhythmPlayer::Drummer => Some(self.drummer.traits_mut()),
        }
    }

    /// The Composition tab's choices.
    pub fn composition(&self) -> &Composition {
        &self.composition
    }

    pub fn composition_mut(&mut self) -> &mut Composition {
        &mut self.composition
    }

    /// The song's energy curve: a person's where chosen, else the subgenre's usual one.
    pub(crate) fn energy_curve(&self) -> EnergyCurve {
        self.own(&ENERGY_CURVE).unwrap_or(*self.subgenre.energy_curves.usual())
    }

    /// The order the song's players come in by: a person's where chosen, else the subgenre's usual one.
    pub(crate) fn entry_order(&self) -> EntryOrder {
        self.own(&ENTRY_ORDER).unwrap_or(*self.subgenre.entry_orders.usual())
    }

    /// The song's four strengths of contrast: a person's where chosen, else the subgenre's.
    pub(crate) fn contrast_strengths(&self) -> ContrastStrengths {
        let given = self.subgenre.contrast;
        ContrastStrengths {
            register: self.own(&REGISTER).unwrap_or(given.register),
            note_density: self.own(&NOTE_DENSITY).unwrap_or(given.note_density),
            sustained_notes: self.own(&SUSTAINED_NOTES).unwrap_or(given.sustained_notes),
            instrumentation: self.own(&INSTRUMENTATION).unwrap_or(given.instrumentation),
        }
    }

    /// The chords a person chose for each kind of section.
    pub fn chords(&self) -> &ChosenChords {
        &self.chords
    }

    /// A bar's chord for every section of a kind, or None to give the bar back to the style; a list of chords the
    /// kind's chords refuse changes nothing.
    pub fn set_chord(
        &mut self,
        part: SectionKind,
        bar: usize,
        chord: Option<BarChord>,
    ) -> Result<(), ValueError> {
        self.chords.set(part, bar, chord)
    }
}
