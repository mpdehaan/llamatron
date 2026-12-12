// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Musician generator's settings, each declared once and reached through its declaration
//! (`musician.get(&ACTIVITY)`): the player it is, the track whose tune it hears, how busy, loud and loose it plays, its
//! accents, its range, how it gives way and joins its notes, and whether and how it plays in each kind of section; and
//! its layout, in its file's order. What reads more than one setting stays a function here: how the player gives way and
//! joins its notes where the Musician leaves that out, whether it plays pitches, and its settings by kind of section.

use llamatron_core::data::Data;
use llamatron_core::editing::above::InheritedFrom;
use llamatron_core::editing::control::{ControlKind, Gauge, Strides};
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::edited::SavedObject;
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::one_of::WordListKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::listing::{NamedObject, ObjectList};
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::setting_declaration::{SettingDeclaration, SettingId};
use llamatron_core::editing::settings::Settings;
use llamatron_strings::utils::pairs::put;

use crate::file::constants::file_format::{
    AccompanimentWords, ReadyBarWords, SetlistWords, TrackWords,
};
use crate::kinds::checked::CheckedDataKind;
use crate::objects::generators::constants::generators;
use crate::objects::generators::{
    enabled_entry, GeneratorSettings, GeneratorSettingsContext, CHORDS_FROM,
};
use crate::schema::tables::limits::{MAX_LOOSENESS, MAX_LOUDNESS};
use crate::schema::tables::settings::Check;

pub const MSG_LABEL: &str = "Musician";
pub const MSG_CAPTION_WORD: &str = "musician";
pub const MSG_CHANGED_WORD: &str = "Musician";
pub const MSG_TAB_LABEL: &str = "Musician";
pub const MSG_PLAYER_HEADING: &str = "Player";
pub const MSG_INSTRUMENT_LABEL: &str = "Instrument";
pub const MSG_TUNE_FROM_LABEL: &str = "Tune from";
pub const MSG_ACTIVITY_LABEL: &str = "Activity";
pub const MSG_TOUCH_HEADING: &str = "Touch";
pub const MSG_LOUDNESS_LABEL: &str = "Loudness";
pub const MSG_LOOSENESS_LABEL: &str = "Looseness";
pub const MSG_GIVES_WAY_LABEL: &str = "Gives way";
pub const MSG_INSTRUMENT_CHOICE: &str = "(instrument)";
pub const MSG_ACCENTS_LABEL: &str = "Accents";
pub const MSG_NOTES_LABEL: &str = "Notes";
pub const MSG_RANGE_LABEL: &str = "Range";
pub const MSG_SECTIONS_CAPTION: &str = "Sections";
pub const MSG_PLAYS_LABEL: &str = "Plays";
pub const MSG_PLAYED_LABEL: &str = "Played";

/// The players a Musician may be, a rhythm guitarist where it names none.
const PLAYERS: &[&str] = &[
    generators::RHYTHM_GUITARIST,
    generators::BASSIST,
    generators::DRUMMER,
    generators::BACKING_PIANO,
    generators::BACKING_ORGAN,
    generators::BACKING_SYNTH,
    generators::LEAD_GUITARIST,
    generators::LEAD_ORGAN,
    generators::LEAD_PIANO,
    generators::LEAD_SYNTH,
    generators::ANSWERING_PLAYER,
    generators::BACKUP_SINGERS,
    generators::HORN_SECTION,
    generators::STRING_SECTION,
    generators::PERCUSSIONIST,
];
/// How busy it may play.
const ACTIVITIES: &[&str] = &[
    generators::SPARSE,
    generators::LIGHT,
    generators::AS_WRITTEN,
    generators::BUSY,
    generators::VERY_BUSY,
];
/// How it may give way to the tune.
const WAYS_OF_GIVING_WAY: &[&str] =
    &[generators::NONE, generators::SOME, generators::OFTEN, generators::PLAYS_IN_THE_GAPS];
/// The beats it may accent.
const ACCENTED_BEATS: &[&str] =
    &[generators::NONE, generators::DOWNBEAT, ReadyBarWords::BACKBEAT, generators::OFFBEATS];
/// How it may join its notes.
const NOTE_LENGTHS: &[&str] = &[generators::AS_WRITTEN, generators::HELD, generators::SHORT];
/// The ranges it may play in.
const RANGES: &[&str] = &[generators::LOW, generators::AS_WRITTEN, generators::HIGH];
/// How it may play in a kind of section, the whole of its part where the section says nothing.
pub const SECTION_FORMS: &[&str] = &[
    generators::WHOLE,
    generators::SOFTER,
    generators::THINNED,
    generators::HEAD_ONLY,
    generators::MUTED,
    generators::HITS,
];
/// A small number drawn as a bar, stepped by one.
const GAUGE: ControlKind = ControlKind::Gauge(Gauge::even(Strides::ONES));

/// The player it is, as written; a rhythm guitarist where left out.
pub static PLAYER: SettingDeclaration<WordListKind> = SettingDeclaration::new(
    TrackWords::INSTRUMENT,
    MSG_INSTRUMENT_LABEL,
    WordListKind::as_written(PLAYERS),
)
.defaulting_to(generators::RHYTHM_GUITARIST);
/// The track whose tune it hears; left out, none.
pub static TUNE_FROM: SettingDeclaration<TypedTextKind> =
    SettingDeclaration::optional(generators::TUNE_FROM, MSG_TUNE_FROM_LABEL, TypedTextKind);
/// How busy it plays; as written where left out.
pub static ACTIVITY: SettingDeclaration<WordListKind> = SettingDeclaration::new(
    generators::ACTIVITY,
    MSG_ACTIVITY_LABEL,
    WordListKind::as_written(ACTIVITIES),
)
.defaulting_to(generators::AS_WRITTEN);
/// How much louder or softer it plays; neither where left out.
pub static LOUDNESS: SettingDeclaration<WholeKind> = SettingDeclaration::new(
    generators::LOUDNESS,
    MSG_LOUDNESS_LABEL,
    WholeKind::between(-MAX_LOUDNESS, MAX_LOUDNESS),
)
.drawn(GAUGE);
/// How loosely it plays against the beat; not at all where left out.
pub static LOOSENESS: SettingDeclaration<WholeKind> = SettingDeclaration::new(
    generators::LOOSENESS,
    MSG_LOOSENESS_LABEL,
    WholeKind::between(0, MAX_LOOSENESS),
)
.drawn(GAUGE);
/// How it gives way to the tune; left out, as its player does.
pub static GIVES_WAY: SettingDeclaration<WordListKind> = SettingDeclaration::optional(
    generators::GIVES_WAY,
    MSG_GIVES_WAY_LABEL,
    WordListKind::as_written(WAYS_OF_GIVING_WAY),
);
/// The beats it accents; none where left out.
pub static ACCENTS: SettingDeclaration<WordListKind> = SettingDeclaration::new(
    AccompanimentWords::ACCENTS,
    MSG_ACCENTS_LABEL,
    WordListKind::as_written(ACCENTED_BEATS),
)
.defaulting_to(generators::NONE);
/// How it joins its notes; left out, as its player does.
pub static NOTES: SettingDeclaration<WordListKind> = SettingDeclaration::optional(
    SetlistWords::NOTES,
    MSG_NOTES_LABEL,
    WordListKind::as_written(NOTE_LENGTHS),
);
/// The range it plays in; as written where left out.
pub static RANGE: SettingDeclaration<WordListKind> =
    SettingDeclaration::new(generators::RANGE, MSG_RANGE_LABEL, WordListKind::as_written(RANGES))
        .defaulting_to(generators::AS_WRITTEN);
/// Whether and how it plays in each kind of section, by the section's kind; left out, whole in every one.
pub static BY_SECTION: SettingDeclaration<CheckedDataKind> = SettingDeclaration::optional(
    generators::BY_SECTION,
    MSG_SECTIONS_CAPTION,
    CheckedDataKind::by(Check::MusicianBySection),
);
/// Whether it plays in a kind of section; it plays where left out.
pub static PLAYS: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(generators::PLAYS, MSG_PLAYS_LABEL, FlagKind).defaulting_to(true);
/// How it plays in a kind of section; the whole of its part where left out.
pub static PLAYED: SettingDeclaration<WordListKind> = SettingDeclaration::new(
    generators::PLAYED,
    MSG_PLAYED_LABEL,
    WordListKind::as_written(SECTION_FORMS),
)
.defaulting_to(generators::WHOLE);

/// The settings of its touch, which a song wizard's player sets over what its type sets, in its page's order.
pub const TOUCH_SETTINGS: [SettingId; 7] = [
    ACTIVITY.id(),
    LOUDNESS.id(),
    LOOSENESS.id(),
    GIVES_WAY.id(),
    ACCENTS.id(),
    NOTES.id(),
    RANGE.id(),
];

/// Whether a player plays pitches: every player but a drummer and a percussionist does.
fn player_plays_pitches(player: &str) -> bool {
    !matches!(player, generators::DRUMMER | generators::PERCUSSIONIST)
}

/// How a player gives way to the tune where its Musician leaves that out.
fn players_way_of_giving_way(player: &str) -> &'static str {
    match player {
        generators::BASSIST | generators::DRUMMER | generators::PERCUSSIONIST => generators::NONE,
        generators::LEAD_GUITARIST
        | generators::LEAD_ORGAN
        | generators::LEAD_PIANO
        | generators::LEAD_SYNTH
        | generators::ANSWERING_PLAYER => generators::PLAYS_IN_THE_GAPS,
        _ => generators::SOME,
    }
}

/// How a player joins its notes where its Musician leaves that out.
fn players_note_length(player: &str) -> &'static str {
    match player {
        generators::BACKING_ORGAN
        | generators::BACKING_SYNTH
        | generators::LEAD_ORGAN
        | generators::BACKUP_SINGERS
        | generators::STRING_SECTION => generators::HELD,
        generators::HORN_SECTION => generators::SHORT,
        _ => generators::AS_WRITTEN,
    }
}

/// Whether its player plays pitches.
pub fn plays_pitches(musician: &GeneratorSettings) -> bool {
    player_plays_pitches(musician.get(&PLAYER))
}

/// Whether it names a track whose tune it hears.
fn names_a_tune(musician: &GeneratorSettings) -> bool {
    musician.own(&TUNE_FROM).is_some()
}

/// How it gives way to the tune: as set, else as its player does.
pub fn gives_way(musician: &GeneratorSettings) -> &'static str {
    musician.own(&GIVES_WAY).unwrap_or_else(|| players_way_of_giving_way(musician.get(&PLAYER)))
}

/// How it joins its notes: as set, else as its player does.
pub fn note_length(musician: &GeneratorSettings) -> &'static str {
    musician.own(&NOTES).unwrap_or_else(|| players_note_length(musician.get(&PLAYER)))
}

/// How its player gives way, which it plays where it leaves that out.
fn players_giving_way(musician: &GeneratorSettings, _: &GeneratorSettingsContext) -> PlainValue {
    PlainValue::Text(players_way_of_giving_way(musician.get(&PLAYER)).to_string())
}

/// How its player joins its notes, which it plays where it leaves that out.
fn players_notes(musician: &GeneratorSettings, _: &GeneratorSettingsContext) -> PlainValue {
    PlainValue::Text(players_note_length(musician.get(&PLAYER)).to_string())
}

/// One kind of section as a Musician names it: whether it plays there, and how.
#[derive(Clone, Debug, PartialEq)]
pub struct MusicianSection {
    settings: Settings,
}

impl HasSettings for MusicianSection {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for MusicianSection {
    fn of(settings: Settings) -> MusicianSection {
        MusicianSection { settings }
    }

    /// Whether it plays there, then how, in its file's order.
    fn layout() -> ObjectLayout<MusicianSection> {
        ObjectLayout::filed(vec![ObjectSetting::of(&PLAYS), ObjectSetting::of(&PLAYED)])
    }
}

/// The kinds of section it names, each by its kind's word, in its file's order.
pub fn sections(musician: &GeneratorSettings) -> ObjectList<MusicianSection> {
    let by_section = musician.own(&BY_SECTION);
    let named = by_section.as_ref().and_then(Data::as_map).unwrap_or_default();
    let listed = |(kind, data): &(Data, Data)| NamedObject {
        name: kind.as_written(),
        object: MusicianSection::from_data(data),
    };
    ObjectList { heading: Some(MSG_SECTIONS_CAPTION), items: named.iter().map(listed).collect() }
}

/// A kind of section as it names it; where it names none, one it plays the whole of its part in.
pub fn section(musician: &GeneratorSettings, kind: &str) -> MusicianSection {
    let named = sections(musician).items.into_iter().find(|item| item.name == kind);
    named.map_or_else(|| MusicianSection::from_data(&Data::Null), |item| item.object)
}

/// Stores a kind of section where it stood, else after the rest; a kind left with nothing of its own is taken out, and
/// its By section once no kind is left.
pub fn set_section(
    musician: &mut GeneratorSettings,
    kind: &str,
    section: &MusicianSection,
) -> Result<(), Refusal> {
    let by_section = musician.own(&BY_SECTION);
    let mut sections: Vec<(Data, Data)> = by_section
        .as_ref()
        .and_then(Data::as_map)
        .map(<[(Data, Data)]>::to_vec)
        .unwrap_or_default();
    put(&mut sections, Data::text(kind), section.to_data());
    sections.retain(|(_, kind)| kind.as_map().is_some_and(|pairs| !pairs.is_empty()));
    musician.set(&BY_SECTION, (!sections.is_empty()).then_some(Data::Map(sections)))
}

/// A Musician's settings in its file's order; its page showing its player, then its touch, its tracks and range only
/// where they apply, then its sections.
pub(crate) fn layout() -> ObjectLayout<GeneratorSettings, GeneratorSettingsContext> {
    let player = vec![PLAYER.id(), CHORDS_FROM.id(), TUNE_FROM.id(), ACTIVITY.id()];
    let touch =
        vec![LOUDNESS.id(), LOOSENESS.id(), GIVES_WAY.id(), ACCENTS.id(), NOTES.id(), RANGE.id()];
    ObjectLayout::filed(vec![
        enabled_entry(),
        ObjectSetting::of(&PLAYER),
        ObjectSetting::of(&CHORDS_FROM).when(plays_pitches),
        ObjectSetting::of(&TUNE_FROM),
        ObjectSetting::of(&ACTIVITY),
        ObjectSetting::of(&LOUDNESS),
        ObjectSetting::of(&LOOSENESS),
        ObjectSetting::of(&GIVES_WAY)
            .when(names_a_tune)
            .from_above(InheritedFrom::Instrument, players_giving_way),
        ObjectSetting::of(&ACCENTS),
        ObjectSetting::of(&NOTES).from_above(InheritedFrom::Instrument, players_notes),
        ObjectSetting::of(&RANGE).when(plays_pitches),
        ObjectSetting::of(&BY_SECTION),
    ])
    .tab(
        MSG_TAB_LABEL,
        vec![
            (Some(MSG_PLAYER_HEADING), player),
            (Some(MSG_TOUCH_HEADING), touch),
            (None, vec![BY_SECTION.id()]),
        ],
    )
}
