// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Energy each state of a player or of the drummer starts at, as a person chooses it: a row a state, the
//! subgenre's where it is left out.

use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::described::{HasSettings, ObjectLayout, ObjectSetting, SettingsTab};
use llamatron_core::editing::inherited::InheritedFrom;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::Setting;
use llamatron_strings::labels;

use crate::band::{Intensity, RhythmPlayer, STATES, STATE_COUNT};
use crate::choices::WizardChoicesContext;
use crate::constants::tabs::BAND_TAB;
use crate::constants::wizard::ChoiceWord;
use crate::energy::{LEAST_ENERGY, MOST_ENERGY};

/// Each state's index among the starts.
const QUIET: usize = 0;
const MAIN: usize = 1;
const STRONG: usize = 2;
const PEAK: usize = 3;

/// The Energy a state starts at, quiet to peak, each a gauge.
static STARTS: [Setting<WholeKind>; STATE_COUNT] = [
    start(ChoiceWord::QUIET_START, labels::MSG_WIZARD_QUIET_START_LABEL),
    start(ChoiceWord::MAIN_START, labels::MSG_WIZARD_MAIN_START_LABEL),
    start(ChoiceWord::STRONG_START, labels::MSG_WIZARD_STRONG_START_LABEL),
    start(ChoiceWord::PEAK_START, labels::MSG_WIZARD_PEAK_START_LABEL),
];

const fn start(key: &'static str, label: &'static str) -> Setting<WholeKind> {
    Setting::optional(key, label, WholeKind::between(LEAST_ENERGY, MOST_ENERGY))
        .drawn(ControlKind::GAUGE)
}

/// A player's choices on the Band tab: its own above the column of the Energy its states start at.
pub(crate) fn with_starts<'a, O: HasSettings>(
    mut entries: Vec<ObjectSetting<O, WizardChoicesContext<'a>>>,
) -> ObjectLayout<O, WizardChoicesContext<'a>> {
    let own = entries.iter().map(ObjectSetting::id).collect();
    entries.extend(start_entries());
    let starts = STARTS.iter().map(Setting::id).collect();
    let tab = SettingsTab::new(BAND_TAB, vec![(labels::MSG_WIZARD_STARTS_HEADING, starts)]);
    ObjectLayout::filed(entries).with_tab(SettingsTab { top: own, ..tab })
}

/// The rows, each shown where the player plays something in its state.
fn start_entries<'a, O: HasSettings>() -> Vec<ObjectSetting<O, WizardChoicesContext<'a>>> {
    vec![entry::<O, QUIET>(), entry::<O, MAIN>(), entry::<O, STRONG>(), entry::<O, PEAK>()]
}

fn entry<'a, O: HasSettings, const STATE: usize>() -> ObjectSetting<O, WizardChoicesContext<'a>> {
    ObjectSetting::of(&STARTS[STATE])
        .when_in(|_, at: &WizardChoicesContext<'a>| at.has_part_in(STATES[STATE]))
        .inherited_from(InheritedFrom::Subgenre, |_, at: &WizardChoicesContext<'a>| {
            at.subgenre_starts()
                .map_or(PlainValue::Nothing, |starts| PlainValue::Whole(starts[STATE]))
        })
}

/// The Energy each state starts at: a person's where chosen, else as given.
pub(crate) fn starts_over(
    choices: &impl HasSettings,
    given: [i64; STATE_COUNT],
) -> [i64; STATE_COUNT] {
    std::array::from_fn(|state| choices.own(&STARTS[state]).unwrap_or(given[state]))
}

impl WizardChoicesContext<'_> {
    /// Whether the player whose rows these are plays something in a state; the drummer always does.
    fn has_part_in(&self, state: Intensity) -> bool {
        match self.playing {
            Some(RhythmPlayer::Member(place)) => {
                let member = self.chart.band.get(place);
                member.is_some_and(|member| member.style.way_in(state).is_some())
            }
            Some(RhythmPlayer::Drummer) => true,
            None => false,
        }
    }

    /// The Energy each state of the player starts at in the subgenre.
    fn subgenre_starts(&self) -> Option<[i64; STATE_COUNT]> {
        let subgenre = self.chart.subgenre;
        match self.playing? {
            RhythmPlayer::Member(place) => Some(subgenre.players.get(place)?.enters),
            RhythmPlayer::Drummer => Some(subgenre.drums.enters),
        }
    }
}
