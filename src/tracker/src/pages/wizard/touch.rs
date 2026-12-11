// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A player's Musician touch settings on the Band tab's player panel, read from the Musician's own rows: each shows the
//! value the player's type sets, marked as coming from the type, until a person sets it, and Bksp gives it back. The
//! settings that say what plays and what it reads (the instrument, the tracks it follows, the sections table) are the
//! wizard's own and are left out.

use llamatron_core::editing::above::InheritedFrom;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting_declaration::SettingId;
use llamatron_model::objects::generators::constants::generators::MUSICIAN;
use llamatron_model::objects::generators::musician::TOUCH_SETTINGS;
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_song_writing::band_choices::TouchSetting;
use llamatron_song_writing::choices::member::MemberChoices;
use llamatron_strings::generator_texts::musician;

use super::names::from;
use super::SharedState;
use crate::fields::field::{ChoiceField, Clearing, Edit, Field, NumberField};
use crate::fields::gauges::{bounded_gauge_text, BoundedNumber};
use crate::fields::marked_choice::MarkedChoice;
use crate::widgets::controls::horizontal_gauge::GaugeLayout;

/// One touch setting as a Musician's row describes it on a Musician with nothing set.
struct TouchView {
    setting: SettingId,
    facts: ResolvedRow,
}

impl TouchView {
    /// The range of a setting drawn as a gauge; None for a setting chosen from a list.
    fn gauge_range(&self) -> Option<(i64, i64)> {
        let is_gauge = matches!(self.facts.control, ControlKind::Gauge(_));
        self.facts.range.filter(|_| is_gauge)
    }

    /// The choice a field shows where nothing sets it: the player's own, for a setting its player gives, else its
    /// default.
    fn unset_choice(&self) -> String {
        match (&self.facts.above, &self.facts.default) {
            (Some(_), _) => musician::MSG_INSTRUMENT_CHOICE.to_string(),
            (None, Some(default)) => shown_value(default),
            (None, None) => String::new(),
        }
    }

    /// The number a gauge shows where nothing sets it.
    fn unset_number(&self) -> i64 {
        self.facts.default.as_ref().and_then(whole_of).unwrap_or_default()
    }
}

/// Every touch setting of a Musician, in its page's order.
fn touch_views() -> Vec<TouchView> {
    let Some(musician) = GeneratorSettings::of_kind(MUSICIAN) else {
        return Vec::new();
    };
    let Some(layout) = musician.layout() else {
        return Vec::new();
    };
    let view = |setting: &SettingId| {
        let row = layout.row(*setting)?;
        Some(TouchView {
            setting: *setting,
            facts: ResolvedRow::of(&row, &musician, &(), &musician),
        })
    };
    TOUCH_SETTINGS.iter().filter_map(view).collect()
}

/// A setting's value in a list of settings.
fn value_in(settings: &[TouchSetting], setting: SettingId) -> Option<PlainValue> {
    settings.iter().find(|(each, _)| *each == setting).map(|(_, value)| value.clone())
}

/// A plain value as a field shows it: a word as it is, a number in digits.
fn shown_value(value: &PlainValue) -> String {
    match value {
        PlainValue::Text(text) => text.clone(),
        PlainValue::Whole(whole) => whole.to_string(),
        _ => String::new(),
    }
}

/// A plain value's whole number; None for a value that is not one.
fn whole_of(value: &PlainValue) -> Option<i64> {
    match value {
        PlainValue::Whole(whole) => Some(*whole),
        _ => None,
    }
}

/// One player and where its touch settings come from: the page's state, the player's place, a person's choices and
/// what the player's type sets.
pub(super) struct MemberTouch<'a> {
    pub(super) state: &'a SharedState,
    pub(super) player: usize,
    pub(super) choice: &'a MemberChoices,
    pub(super) from_type: &'a [TouchSetting],
}

impl MemberTouch<'_> {
    pub(super) fn fields(&self) -> Vec<Field> {
        touch_views().iter().map(|view| self.field(view)).collect()
    }

    fn field(&self, view: &TouchView) -> Field {
        let typed = value_in(self.from_type, view.setting);
        let field = match view.gauge_range() {
            Some(range) => self.gauge_field(view, range, typed.as_ref()),
            None => self.choice_field(view, typed.as_ref()),
        };
        let (state, player, setting) = (self.state.clone(), self.player, view.setting);
        let field = field.on_clear(move |_| set_touch(&state, player, setting, None));
        if self.choice.touch_of(view.setting).is_none() {
            return field;
        }
        field.with_clear(Clearing::Reset)
    }

    fn choice_field(&self, view: &TouchView, typed: Option<&PlainValue>) -> Field {
        let chosen = self.choice.touch_of(view.setting).map(shown_value);
        let words = view.facts.choice_values().unwrap_or_default();
        let field = match typed {
            Some(typed) => MarkedChoice {
                label: view.facts.label,
                above: InheritedFrom::Type,
                given: shown_value(typed),
                given_name: shown_value(typed),
                chosen,
                values: words.into_iter().map(|word| (word.clone(), word)).collect(),
            }
            .field(),
            None => {
                let current = chosen.unwrap_or_else(|| view.unset_choice());
                Field::choice(ChoiceField {
                    label: view.facts.label,
                    choices: words,
                    current: &current,
                    ..ChoiceField::default()
                })
            }
        };
        let (state, player, setting) = (self.state.clone(), self.player, view.setting);
        field.on_change(move |_, edit| choose_touch(&state, player, setting, edit))
    }

    fn gauge_field(
        &self,
        view: &TouchView,
        (lowest, highest): (i64, i64),
        typed: Option<&PlainValue>,
    ) -> Field {
        let chosen = self.choice.touch_of(view.setting).and_then(whole_of);
        let from_type = typed.and_then(whole_of);
        let number = chosen.or(from_type).unwrap_or_else(|| view.unset_number());
        let value = if chosen.is_none() && from_type.is_some() {
            from(InheritedFrom::Type, &number.to_string())
        } else {
            number.to_string()
        };
        let steps = (highest - lowest).max(1) as usize;
        let shown = bounded_gauge_text(&BoundedNumber {
            number,
            lowest,
            highest,
            value: &value,
            layout: GaugeLayout::Bare(steps),
        });
        let (state, player, setting) = (self.state.clone(), self.player, view.setting);
        Field::number(NumberField {
            label: view.facts.label,
            number: Some(number),
            lowest: Some(lowest),
            highest: Some(highest),
            start: number,
            shown: Some(shown),
            ..NumberField::default()
        })
        .on_change(move |_, edit| choose_touch(&state, player, setting, edit))
    }
}

fn set_touch(state: &SharedState, player: usize, setting: SettingId, value: Option<PlainValue>) {
    state.borrow_mut().change_player(player, |own| {
        own.set_touch(setting, value);
        Ok(())
    });
}

fn choose_touch(state: &SharedState, player: usize, setting: SettingId, edit: &Edit) {
    let value = match edit {
        Edit::Choice(chosen) => PlainValue::Text(chosen.clone()),
        Edit::Number(number) => PlainValue::Whole(*number),
        _ => return,
    };
    set_touch(state, player, setting, Some(value));
}
