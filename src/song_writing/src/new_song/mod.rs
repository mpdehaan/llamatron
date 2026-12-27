// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song a person makes in the song wizard before it is in the set: its choices and its name, filled in on the
//! wizard's tabs, and the song written from them and added to the set once applied.

mod form_tab;
mod name;
mod parts;
mod section_list;
mod song_charts;
mod tabs;

use std::fmt;

use llamatron_core::data::Data;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::value_error::ValueError;
use llamatron_model::addresses::pending_rows::PendingField;
use llamatron_model::addresses::scope::{EditScope, ReadScope};
use llamatron_model::commands::outcome::{FocusAfter, Outcome, Status};
use llamatron_model::commands::pending_items::PendingItemEdit;
use llamatron_model::commands::pending_object::{PartRows, PendingObject, SharedPending};
use llamatron_model::fields::field_edits::{object_row, store_value};
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::pages::page::Caption;
use llamatron_model::pages::page_tab::TabItemId;
use llamatron_model::pages::tab_builder::TabBuilder;
use llamatron_strings::text::fill;
use llamatron_strings::{labels, messages, named};

use crate::choices::section::ChosenSection;
use crate::choices::{WizardChoices, WizardChoicesContext};
use crate::draws::SongSeeds;
use crate::genres::SUBGENRES;
use crate::make_song;
use crate::new_song::name::{SongName, SongNameContext, NAME};
use crate::new_song::parts::SongPart;
use crate::new_song::song_charts::SongCharts;
use crate::new_song::tabs::add_song_tabs;

/// Stores a setting of a section of the form, or of a player in it.
fn store_in_section(
    section: &mut ChosenSection,
    part: SongPart,
    context: &WizardChoicesContext<'_>,
    (setting, value): (SettingId, Option<&Data>),
) -> Result<(), Refused> {
    match part {
        SongPart::SectionPlayer { player, .. } => {
            store_value(section.player_mut(player), context, setting, value)
        }
        _ => store_value(section, context, setting, value),
    }
}

/// The seed of the settings of a set's first song; each song the set has already gives the next.
const FIRST_SEED: i64 = 1;

/// The song as filled in so far: its choices, its name, the charts written from the choices, and whether a person has
/// changed anything.
#[derive(Clone)]
pub struct NewSong {
    choices: WizardChoices,
    name: SongName,
    charts: SongCharts,
    is_changed: bool,
}

impl NewSong {
    /// A new song of some choices, which a person has not changed.
    pub fn new(choices: WizardChoices) -> NewSong {
        let charts = SongCharts::new(&choices);
        NewSong { choices, name: SongName::default(), charts, is_changed: false }
    }

    /// A new song for a set: of the first subgenre, everything else left to it, its tunes and chords drawn from a seed
    /// of their own.
    pub fn from_set(setlist: &Setlist, tunes_seed: i64) -> NewSong {
        let songs = i64::try_from(setlist.song_names().len()).unwrap_or_default();
        let seeds = SongSeeds { settings: FIRST_SEED + songs, tunes: tunes_seed };
        NewSong::new(WizardChoices::from_seeds(SUBGENRES[0], seeds))
    }

    /// The charts written again from the choices, which a person has changed.
    fn write_charts(&mut self) {
        self.charts = SongCharts::new(&self.choices);
        self.is_changed = true;
    }

    /// The form made a person's own with the section at a place changed; a refusal, and nothing changed, where the change
    /// is refused.
    fn change_section(
        &mut self,
        place: usize,
        change: impl FnOnce(&mut ChosenSection, &SongCharts) -> Result<(), Refused>,
    ) -> Result<(), Refused> {
        let mut form = self.charts.form().to_vec();
        if let Some(section) = form.get_mut(place) {
            change(section, &self.charts)?;
            self.choices.set_form(Some(form));
        }
        Ok(())
    }

    /// The names the song's own is chosen among in a set.
    fn names<'a>(&self, setlist: &'a Setlist) -> SongNameContext<'a> {
        SongNameContext { setlist, wanted: self.choices.subgenre().name }
    }

    /// The song's name in a set: the one typed, else one free in the set made from its subgenre's.
    fn song_name(&self, setlist: &Setlist) -> String {
        self.name.in_set(&self.names(setlist))
    }
}

impl fmt::Debug for NewSong {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct(std::any::type_name::<Self>()).finish_non_exhaustive()
    }
}

impl PendingObject for NewSong {
    fn caption(&self, scope: ReadScope<'_>) -> Caption {
        Caption::new(labels::MSG_WIZARD_CAPTION, self.song_name(scope.setlist()))
    }

    fn add_tabs(&self, tabs: &mut TabBuilder, rows_of: PartRows<'_>, scope: ReadScope<'_>) {
        add_song_tabs(tabs, self.charts.chosen(), || self.song_name(scope.setlist()), rows_of);
    }

    fn row(&self, field: PendingField, scope: ReadScope<'_>) -> Option<ResolvedRow> {
        let part = SongPart::from_part(field.part)?;
        let setting = field.setting;
        let context = self.charts.context(part);
        match part {
            SongPart::Choices => object_row(&self.choices, &context, setting),
            SongPart::Name => object_row(&self.name, &self.names(scope.setlist()), setting),
            SongPart::Section(place) => {
                object_row(self.charts.form().get(place)?, &context, setting)
            }
            SongPart::SectionPlayer { section, player } => {
                object_row(&self.charts.form().get(section)?.player(player), &context, setting)
            }
            SongPart::Player(place) => {
                object_row(self.choices.players().get(place)?, &context, setting)
            }
            SongPart::Drummer => object_row(self.choices.drummer(), &context, setting),
            SongPart::Traits(..) => object_row(&context.row?.played.choice, &context, setting),
            SongPart::Tune(_) => object_row(self.choices.composition(), &context, setting),
        }
    }

    /// The value stored, and the charts of the song written again from what was chosen.
    fn write(
        &mut self,
        field: PendingField,
        value: Option<&Data>,
        scope: ReadScope<'_>,
    ) -> Result<(), Refused> {
        let Some(part) = SongPart::from_part(field.part) else { return Ok(()) };
        let setting = field.setting;
        let names = self.names(scope.setlist());
        let context = self.charts.context(part);
        let choices = &mut self.choices;
        match part {
            SongPart::Choices => store_value(choices, &context, setting, value),
            SongPart::Name => store_value(&mut self.name, &names, setting, value),
            SongPart::Section(place) | SongPart::SectionPlayer { section: place, .. } => self
                .change_section(place, |section, charts| {
                    store_in_section(section, part, &charts.context(part), (setting, value))
                }),
            SongPart::Player(place) => match choices.player_mut(place) {
                Some(player) => store_value(player, &context, setting, value),
                None => Ok(()),
            },
            SongPart::Drummer => store_value(choices.drummer_mut(), &context, setting, value),
            SongPart::Traits(playing, row) => match choices.traits_mut(playing) {
                Some(traits) => store_value(traits.at_mut(row), &context, setting, value),
                None => Ok(()),
            },
            SongPart::Tune(_) => store_value(choices.composition_mut(), &context, setting, value),
        }?;
        self.write_charts();
        Ok(())
    }

    fn item_place(&self, item: &TabItemId) -> Option<usize> {
        self.section_place(item)
    }

    /// A section's scene is at the section's place.
    fn item_scene(&self, item: &TabItemId) -> Option<usize> {
        self.section_place(item)
    }

    fn item_words(&self, item: &TabItemId) -> Option<String> {
        self.section_words(self.section_place(item)?)
    }

    fn item_deletion_refusal(&self, _: &TabItemId) -> Option<ValueError> {
        self.section_deletion_refusal()
    }

    fn edit_item(
        &mut self,
        item: &TabItemId,
        edit: PendingItemEdit<'_>,
    ) -> Result<Outcome, Refused> {
        self.edit_sections(item, edit)
    }

    fn changed_item(&self, other: &SharedPending) -> Option<TabItemId> {
        self.changed_section(other.downcast()?)
    }

    /// The song written into the set and made current, Arrange shown on it.
    fn answer(&self, edited: &mut EditScope<'_>) -> Result<Outcome, Refused> {
        let name = self.song_name(edited.setlist);
        *edited.setlist = make_song(edited.setlist, &self.choices, &name)?;
        let added = named(messages::MSG_WIZARD_SONG_ADDED, &[(fill::NAME, name.as_str().into())]);
        edited.song = name;
        Ok(Outcome { status: Some(Status::Told(added)), ..Outcome::at(FocusAfter::Arrange) })
    }

    fn clone_box(&self) -> Box<dyn PendingObject> {
        Box::new(self.clone())
    }

    fn name_field(&self) -> Option<PendingField> {
        Some(PendingField { part: SongPart::Name.to_part(), setting: NAME.id() })
    }

    fn closing_question(&self) -> Option<&'static str> {
        self.is_changed.then_some(messages::MSG_WIZARD_CLOSE_QUESTION)
    }
}
