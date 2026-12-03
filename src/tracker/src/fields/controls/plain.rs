// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row whose value is worked out by its page.

use llamatron_strings::legends;

use crate::fields::controls::Control;
use crate::fields::field::Enter;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EnterTarget {
    Nothing,
    PageOrPrompt,
    Picker,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StepKeys {
    Off,
    On,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct PlainControl {
    enter_target: EnterTarget,
    step_keys: StepKeys,
}

impl PlainControl {
    pub(crate) fn fixed() -> PlainControl {
        PlainControl {
            enter_target: EnterTarget::Nothing,
            step_keys: StepKeys::Off,
        }
    }

    pub(crate) fn opener() -> PlainControl {
        PlainControl {
            enter_target: EnterTarget::PageOrPrompt,
            step_keys: StepKeys::Off,
        }
    }

    pub(crate) fn picker() -> PlainControl {
        PlainControl {
            enter_target: EnterTarget::Picker,
            step_keys: StepKeys::Off,
        }
    }

    pub(crate) fn stepped_picker() -> PlainControl {
        PlainControl {
            enter_target: EnterTarget::Picker,
            step_keys: StepKeys::On,
        }
    }

    pub(crate) fn stepped_prompt() -> PlainControl {
        PlainControl {
            enter_target: EnterTarget::PageOrPrompt,
            step_keys: StepKeys::On,
        }
    }
}

impl Control for PlainControl {
    fn cloned(&self) -> Box<dyn Control> {
        Box::new(*self)
    }

    fn is_steppable(&self) -> bool {
        self.step_keys == StepKeys::On
    }

    fn enter(&self) -> Option<Enter> {
        match self.enter_target {
            EnterTarget::Nothing => None,
            EnterTarget::PageOrPrompt => Enter::with_legend(legends::What::EDIT),
            EnterTarget::Picker => Some(Enter::OpensPicker),
        }
    }
}
