// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialog of an export under way, drawn on the glass: how much of its sound is made, a gauge of it, and Cancel.

use llamatron_model::commands::bars::PROGRESS_BUTTONS;
use llamatron_model::commands::pending_object::{Remark, RemarkWeight};
use llamatron_model::pages::page::PageGroup;
use llamatron_session::exporting::ProgressDialog;
use llamatron_session::navigation::focus::FieldId;
use llamatron_strings::messages::MSG_EXPORT_TITLE;
use llamatron_strings::{fill, marks, named};

use crate::description::button_bar::enabled_buttons;
use crate::description::details::{
    UiColumnFrame, UiColumnGroupDescription, UiDetailsDescription, UiFieldDescription,
    UiFieldSubject,
};
use crate::description::page::UiPageDescription;
use crate::description::subwindow::{UiSubwindowDescription, UiSubwindowStyle};
use crate::looks::details::{column_of, percent_gauge};
use crate::looks::remarks::remarks_grid;
use crate::window::targets::{UiTargetId, UiTargetRange};

/// An export's progress: the dialog's title over the line of its times and the gauge of its percentage, and Cancel. A
/// click beside it does not close it.
pub fn progress_subwindow(progress: &ProgressDialog) -> UiSubwindowDescription {
    let shown = |percent: i64| named(marks::MSG_PERCENT_SHOWN, &[(fill::PERCENT, percent.into())]);
    let gauge = UiFieldDescription::edited(
        UiTargetId(UiTargetRange::DialogFields.first()),
        String::new(),
        percent_gauge(progress.percent(), shown),
        UiFieldSubject::of(FieldId::Fixed(MSG_EXPORT_TITLE)),
    )
    .with_value(shown(progress.percent()));
    let look = UiDetailsDescription {
        opening: Some(remarks_grid(&[Remark::new(progress.line(), RemarkWeight::Main)])),
        groups: vec![UiColumnGroupDescription::new(vec![column_of(
            None,
            vec![gauge],
            UiColumnFrame::Unboxed,
        )])],
        ..UiDetailsDescription::new(PageGroup::Set)
    };
    UiSubwindowDescription::dialog(
        &progress.title(),
        UiSubwindowStyle::Plain,
        UiPageDescription::Details(Box::new(look)),
        enabled_buttons(PROGRESS_BUTTONS),
    )
    .closed_by_buttons_alone()
}
