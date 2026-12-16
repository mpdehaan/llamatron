// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The facts of where the person is that the model's commands' availability reads, gathered from what the window
//! still holds until the session holds it (C2 to C5), and the session's dispatcher made of them.

use llamatron_core::editing::listing::ListActionKind;
use llamatron_model::commands::availability::{Availability, CommandContext, Fact};
use llamatron_model::commands::command::Command;
use llamatron_model::constants::tabs;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::commands::dispatcher::{CommandDispatcher, KeyScope};
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::page_address::PageAddress;

use crate::description::page::UiPageDescription;
use crate::window::arrange_clipboard::UiEdit;
use crate::window::UiWindow;

impl UiWindow {
    /// The dispatcher where the person is.
    pub fn dispatcher(&self) -> CommandDispatcher {
        CommandDispatcher::new(self.command_context(), self.key_scope())
    }

    /// Whether a command can be used where the person is.
    pub fn availability(&self, command: Command) -> Availability {
        command.availability(&self.command_context())
    }

    /// Whether a command is enabled where the person is, so that choosing it from the menu bar does it.
    pub fn is_enabled(&self, command: Command) -> bool {
        self.availability(command) == Availability::Enabled
    }

    /// Where the keys go now: to the dialog open, else to the region the keys are in.
    pub(crate) fn key_scope(&self) -> KeyScope {
        KeyScope::of(self.session.navigation.region(), self.has_subwindow())
    }

    /// The facts that hold where the person is.
    fn command_context(&self) -> CommandContext {
        let place = self.arrange_place();
        let address = self.page_address();
        let mode = self.shown_mode();
        CommandContext::of([
            (Fact::DialogAsks, self.has_answer()),
            (Fact::PickerOpen, self.has_picker_dialog()),
            (Fact::CanGoBack, self.can_go_back()),
            (Fact::HasJump, self.jump_target().is_some()),
            (Fact::CanCut, self.can_edit_on_page(UiEdit::Cut)),
            (Fact::CanCopy, self.can_copy() || self.can_edit_on_page(UiEdit::Copy)),
            (Fact::CanPaste, self.can_edit_on_page(UiEdit::Paste)),
            (Fact::CanDelete, self.can_delete() || self.can_edit_on_page(UiEdit::Delete)),
            (
                Fact::DeleteKeyReaches,
                self.key_scope() != KeyScope::Page || self.can_edit_on_page(UiEdit::Delete),
            ),
            (Fact::OnToggle, self.toggle_under_cursor().is_some()),
            (Fact::Listens, self.is_listened_to()),
            (Fact::Playing, self.is_playing()),
            (Fact::FromScene, matches!(address, PageAddress::Arrange | PageAddress::Scene { .. })),
            (Fact::ModeDigitsFree, self.can_choose_mode_by_digit()),
            (Fact::OnArrange, *address == PageAddress::Arrange),
            (
                Fact::OnSceneOrClip,
                matches!(place, Some(Focus::SceneHeader(_) | Focus::Clip { .. } | Focus::AddScene)),
            ),
            (Fact::OnTrackHeading, matches!(place, Some(Focus::TrackHeader(_)))),
            (Fact::OnSceneHeading, matches!(place, Some(Focus::SceneHeader(_)))),
            (Fact::OnEmptyCell, self.is_on_clip() == Some(false)),
            (Fact::OnAddTrack, matches!(place, Some(Focus::AddTrack { .. }))),
            (Fact::OnAddScene, place == Some(Focus::AddScene)),
            (Fact::OnTrack, self.cursor_track().is_some()),
            (Fact::OnInstrumentSide, self.is_on_instrument_side()),
            (Fact::OnReset, self.reset_under_cursor().is_some()),
            (Fact::OnPattern, address.is_pattern()),
            (Fact::OnGrid, self.pattern_tab() == Some(tabs::GRID) || self.own_editor().is_some()),
            (Fact::OnRoll, self.pattern_tab() == Some(tabs::ROLL)),
            (Fact::OnKit, self.pattern_tab() == Some(tabs::KIT)),
            (Fact::CanRemoveStep, self.can_remove_step()),
            (Fact::HasKitInstrument, self.has_kit_instrument()),
            (Fact::HasSections, self.has_sections()),
            (Fact::OnSection, matches!(self.page_cursor(), Some(Focus::Section(_)))),
            (Fact::ListAddedTo, mode.list().is_added_to),
            (Fact::InPatternsMode, mode == SidebarMode::Patterns),
            (Fact::OnPatternRow, self.is_on_pattern_row()),
            (Fact::OnModeIcons, self.is_on_mode_icons()),
            (Fact::OffersRename, self.offers(ListActionKind::Rename)),
            (Fact::OnGroupName, self.is_on_group_name()),
        ])
    }

    /// Where the page's cursor is, as the page is described.
    fn page_cursor(&self) -> Option<Focus> {
        self.describe_page().cursor_place()
    }

    /// Whether the page shown is a track's, on its Instrument side; no other page is described to tell.
    pub(crate) fn is_on_instrument_side(&self) -> bool {
        if !matches!(self.page_address(), PageAddress::Track { .. }) {
            return false;
        }
        let UiPageDescription::Details(details) = &*self.describe_page() else {
            return false;
        };
        details.sides.iter().any(|side| {
            side.is_chosen && side.name.is_some_and(|name| name.is_named(tabs::INSTRUMENT_SIDE))
        })
    }

    /// Whether the page shown has sections that open and close, which only a pattern's page has; no other page is
    /// described to tell.
    fn has_sections(&self) -> bool {
        self.page_address().is_pattern()
            && matches!(&*self.describe_page(), UiPageDescription::Details(details) if !details.sections.is_empty())
    }
}
