// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A plain row: a label and a value that its page works out, which no key changes, or which ENTER opens something for
//! and `[` and `]` may step.

use llamatron_strings::legends;

use crate::fields::controls::Control;
use crate::fields::field::Enter;

/// What ENTER opens on a plain row: nothing, a page or a prompt, or a picker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Opens {
    Nothing,
    PageOrPrompt,
    Picker,
}

/// Whether `[` and `]` step a plain row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stepping {
    Off,
    On,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct PlainControl {
    opens: Opens,
    stepping: Stepping,
}

impl PlainControl {
    /// A row that no key changes.
    pub(crate) fn fixed() -> PlainControl {
        PlainControl {
            opens: Opens::Nothing,
            stepping: Stepping::Off,
        }
    }

    /// A row that ENTER opens a page or a prompt for.
    pub(crate) fn opener() -> PlainControl {
        PlainControl {
            opens: Opens::PageOrPrompt,
            stepping: Stepping::Off,
        }
    }

    /// A row that ENTER opens a picker for.
    pub(crate) fn picker() -> PlainControl {
        PlainControl {
            opens: Opens::Picker,
            stepping: Stepping::Off,
        }
    }

    /// A row that `[` and `]` step and ENTER opens a picker for.
    pub(crate) fn stepped_picker() -> PlainControl {
        PlainControl {
            opens: Opens::Picker,
            stepping: Stepping::On,
        }
    }

    /// A row that `[` and `]` step and ENTER opens a prompt for.
    pub(crate) fn stepped_prompt() -> PlainControl {
        PlainControl {
            opens: Opens::PageOrPrompt,
            stepping: Stepping::On,
        }
    }
}

impl Control for PlainControl {
    fn cloned(&self) -> Box<dyn Control> {
        Box::new(*self)
    }

    fn is_steppable(&self) -> bool {
        self.stepping == Stepping::On
    }

    fn enter(&self) -> Option<Enter> {
        match self.opens {
            Opens::Nothing => None,
            Opens::PageOrPrompt => Enter::with_legend(legends::What::EDIT),
            Opens::Picker => Some(Enter::OpensPicker),
        }
    }
}
