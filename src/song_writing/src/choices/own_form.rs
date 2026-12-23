// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A person's own form as a list of sections: what the Form tab's list of sections can do, when the form refuses it,
//! and the one door each action is done through.

use llamatron_core::editing::listing::{move_in_list, ListAction, ListActionKind};
use llamatron_core::editing::value_error::ValueError;
use llamatron_strings::errors;

use crate::chart::Chart;
use crate::choices::section::ChosenSection;
use crate::choices::WizardChoices;

/// An action asked of a form's sections: what is done, to the section at which place (for an added one, the section
/// it is like), and how far a move carries the section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SectionRequest {
    pub(crate) kind: ListActionKind,
    pub(crate) place: usize,
    pub(crate) offset: i64,
}

impl SectionRequest {
    /// An action on the section at a place, which carries it nowhere.
    pub fn at(kind: ListActionKind, place: usize) -> SectionRequest {
        SectionRequest { kind, place, offset: 0 }
    }

    /// The section at a place carried up or down by an offset.
    pub fn carrying(place: usize, offset: i64) -> SectionRequest {
        SectionRequest { kind: ListActionKind::Move, place, offset }
    }
}

/// A form's actions: the song's only section is never deleted, because the wizard writes no song without one.
static FORM_ACTIONS: [ListAction<[ChosenSection]>; 4] = [
    ListAction::allowed(ListActionKind::Add),
    ListAction::allowed(ListActionKind::Copy),
    ListAction { kind: ListActionKind::Delete, refused: only_section },
    ListAction::allowed(ListActionKind::Move),
];

fn only_section(form: &[ChosenSection], _section: Option<&str>) -> Option<ValueError> {
    (form.len() <= 1).then(|| ValueError::new(errors::ERR_WIZARD_LAST_SECTION.to_string()))
}

fn refusal_of(form: &[ChosenSection], kind: ListActionKind) -> Option<ValueError> {
    let action = FORM_ACTIONS.iter().find(|action| action.kind == kind)?;
    (action.refused)(form, None)
}

/// Adds a section at the end of a form, of the kind and bars of the section at a place, or of the last past it, its
/// Energy and its players left to the energy curve.
fn add_like(form: &mut Vec<ChosenSection>, like: usize) -> Option<usize> {
    let model = form.get(like.min(form.len().checked_sub(1)?))?;
    form.push(ChosenSection::of_form(model.section()));
    Some(form.len() - 1)
}

/// Copies the section at a place, with every choice made for it, to just after it.
fn copy_at(form: &mut Vec<ChosenSection>, place: usize) -> Option<usize> {
    form.insert(place + 1, form.get(place)?.clone());
    Some(place + 1)
}

impl WizardChoices {
    /// The form as a person's own: the one already made, or the chart's as it stands.
    pub fn own_form(&self, chart: &Chart) -> Vec<ChosenSection> {
        match self.form() {
            Some(own) => own.to_vec(),
            None => chart
                .sections
                .iter()
                .map(|section| ChosenSection::as_written(section, chart))
                .collect(),
        }
    }

    /// Why the form, as a chart shows it, refuses an action; none where it takes it.
    pub fn form_refusal(&self, chart: &Chart, kind: ListActionKind) -> Option<ValueError> {
        refusal_of(&self.own_form(chart), kind)
    }

    /// Does an action on the form's sections, which makes the form a person's own; the place of the section the
    /// action leaves, none where it changed nothing.
    pub fn perform_on_form(
        &mut self,
        chart: &Chart,
        request: SectionRequest,
    ) -> Result<Option<usize>, ValueError> {
        let mut form = self.own_form(chart);
        if let Some(refusal) = refusal_of(&form, request.kind) {
            return Err(refusal);
        }
        let place = request.place;
        let left = match request.kind {
            ListActionKind::Add => add_like(&mut form, place),
            ListActionKind::Copy => copy_at(&mut form, place),
            ListActionKind::Delete => {
                (place < form.len()).then(|| form.remove(place)).map(|_| place)
            }
            ListActionKind::Move => move_in_list(&mut form, place, request.offset)
                .then(|| place.saturating_add_signed(request.offset as isize)),
            ListActionKind::Rename | ListActionKind::Sort => None,
        };
        if left.is_some() {
            self.set_form(Some(form));
        }
        Ok(left)
    }
}

#[cfg(test)]
mod tests {
    use llamatron_model::objects::song::constants::genres::{ARENA_ROCK, ROCK};

    use super::*;
    use crate::chart::SectionKind;
    use crate::form::section;
    use crate::genres::presets_of;

    const SEED: i64 = 3;
    const BARS: usize = 8;
    /// The places of the form's intro and verse, and of a third section after them.
    const INTRO: usize = 0;
    const VERSE: usize = 1;
    const THIRD: usize = 2;
    /// One place down the form.
    const DOWN: i64 = 1;

    /// Arena rock's choices with a person's own form of an intro then a verse.
    fn intro_then_verse() -> WizardChoices {
        let subgenre = presets_of(ROCK, ARENA_ROCK).expect("the wizard writes arena rock");
        let mut choices = WizardChoices::new(subgenre, SEED);
        let kinds = [SectionKind::Intro, SectionKind::Verse];
        let form = kinds.map(|kind| ChosenSection::of_form(section(kind, BARS))).to_vec();
        choices.set_form(Some(form));
        choices
    }

    fn kinds(choices: &WizardChoices) -> Vec<SectionKind> {
        let form = choices.form().unwrap_or_default();
        form.iter().map(|section| section.section().part).collect()
    }

    #[test]
    fn a_section_is_deleted_but_the_songs_only_section_is_refused() {
        let mut choices = intro_then_verse();
        let chart = Chart::write(&choices);
        let delete_first = SectionRequest::at(ListActionKind::Delete, INTRO);
        assert_eq!(choices.perform_on_form(&chart, delete_first), Ok(Some(INTRO)));
        assert_eq!(kinds(&choices), [SectionKind::Verse]);
        let chart = Chart::write(&choices);
        assert!(choices.form_refusal(&chart, ListActionKind::Delete).is_some());
        assert!(choices.perform_on_form(&chart, delete_first).is_err());
        assert_eq!(kinds(&choices), [SectionKind::Verse]);
    }

    #[test]
    fn a_section_carried_down_moves_and_past_the_end_stays() {
        let mut choices = intro_then_verse();
        let chart = Chart::write(&choices);
        let down = SectionRequest::carrying(INTRO, DOWN);
        assert_eq!(choices.perform_on_form(&chart, down), Ok(Some(VERSE)));
        assert_eq!(kinds(&choices), [SectionKind::Verse, SectionKind::Intro]);
        let past_the_end = SectionRequest::carrying(VERSE, DOWN);
        assert_eq!(choices.perform_on_form(&chart, past_the_end), Ok(None));
        assert_eq!(kinds(&choices), [SectionKind::Verse, SectionKind::Intro]);
    }

    #[test]
    fn an_added_section_is_like_the_one_asked_and_a_copy_follows_its_section() {
        let mut choices = intro_then_verse();
        let chart = Chart::write(&choices);
        let add_like_intro = SectionRequest::at(ListActionKind::Add, INTRO);
        assert_eq!(choices.perform_on_form(&chart, add_like_intro), Ok(Some(THIRD)));
        let copy_verse = SectionRequest::at(ListActionKind::Copy, VERSE);
        assert_eq!(choices.perform_on_form(&chart, copy_verse), Ok(Some(THIRD)));
        let expected =
            [SectionKind::Intro, SectionKind::Verse, SectionKind::Verse, SectionKind::Intro];
        assert_eq!(kinds(&choices), expected);
    }
}
