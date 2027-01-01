// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The facts of where the person is that the model's commands' availability reads, gathered from what the window
//! still holds until the session holds it (C2 to C5), and the session's dispatcher made of them.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::listing::ListActionKind;
use llamatron_model::addresses::listed_item::ListedItem;
use llamatron_model::commands::action::PlaybackRequest;
use llamatron_model::commands::availability::{Availability, CommandContext, Fact};
use llamatron_model::commands::bars::{Bar, ITEM_EDITS, PATTERNS_BUTTONS, SIDEBAR_FOOT};
use llamatron_model::commands::command::Command;
use llamatron_model::fields::field_edits::can_clear;
use llamatron_model::objects::global::legend::LEGEND;
use llamatron_model::objects::global::midi_input::AUDITION_NOTES;
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::commands::dispatcher::{CommandDispatcher, KeyScope};
use llamatron_session::file_dialog::FileDialog;
use llamatron_session::history::HistoryDirection;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::open_dialog::OpenDialog;
use llamatron_session::pattern_page::CursorGrid;
use llamatron_session::patterns_window::{PatternsPlace, PatternsWindow};
use llamatron_session::prompts::PromptState;
use llamatron_strings::text::window::MSG_NEW_PATTERN_BUTTON;

use crate::description::button_bar::{action_button, bar_buttons, grouped_buttons, UiBarButton};
use crate::description::details::{UiFieldControl, UiFieldDescription};
use crate::description::page::UiPageDescription;
use crate::subwindows::settings_dialog::field_under_cursor;
use crate::window::arrange_clipboard::UiEdit;
use crate::window::live_page::can_step;
use crate::window::UiWindow;

/// For a region's buttons that edit one item: whether the region's item takes an edit of a kind, which lights its
/// button, and whether the region offers that edit at all, which shows it.
struct UiItemEdits<'a> {
    takes: &'a dyn Fn(ListActionKind) -> bool,
    offers: &'a dyn Fn(ListActionKind) -> bool,
}

/// What the sidebar's foot's buttons are worked out from besides the set: the facts of where the person is and where
/// the keys go, any dialog open aside, the item under the list's cursor and the mode shown.
#[derive(Clone, PartialEq)]
pub(super) struct UiFootShown {
    context: CommandContext,
    keys_in: KeyScope,
    row: Option<ListedItem>,
    mode: SidebarMode,
}

/// A region's bars of buttons, from the facts of where the person is and where the keys go: each button that edits
/// the region's item shown only where the region offers its edit, and lit where that item takes it; the rest as the
/// facts say.
fn region_buttons(
    bars: &[Bar],
    (context, scope): (CommandContext, KeyScope),
    edits: &UiItemEdits<'_>,
) -> Vec<UiBarButton> {
    let context = ITEM_EDITS
        .iter()
        .fold(context, |context, edit| context.with(edit.fact, (edits.takes)(edit.kind)));
    let dispatcher = CommandDispatcher::new(context, scope);
    let is_offered = |button: &UiBarButton| {
        ITEM_EDITS.iter().all(|edit| edit.command != button.action || (edits.offers)(edit.kind))
    };
    bar_buttons(&dispatcher, bars).into_iter().filter(is_offered).collect()
}

/// The facts of the common editing keys, where a place takes some of them: the brackets, Backspace, and Space or ENTER.
pub(super) fn taken_facts(takes: impl Fn(Key) -> bool) -> Vec<(Fact, bool)> {
    vec![
        (Fact::CanAdjust, takes(Key::Character('[')) || takes(Key::Character(']'))),
        (Fact::CanClear, takes(Key::Backspace)),
        (Fact::CanEditCell, takes(Key::Space) || takes(Key::Enter)),
        (Fact::CanToggleCell, takes(Key::Space)),
        (Fact::CanOpenCell, takes(Key::Enter)),
    ]
}

/// The facts of the notes of a piano roll: whether they have lengths, and chords.
pub(super) fn note_facts(roll: Option<&Roll<'_>>) -> Vec<(Fact, bool)> {
    vec![
        (Fact::HasNoteLengths, roll.is_some_and(Roll::plays_lengths)),
        (Fact::HasChords, roll.is_some_and(Roll::has_chords)),
    ]
}

/// The facts for a region's buttons: as they are where the keys edit the region's items; elsewhere, where they edit
/// another region's, their keys reaching no button that adds, copies or deletes one.
fn region_context(context: CommandContext, edits_items: bool) -> CommandContext {
    let keys = [Fact::AddKeyReaches, Fact::CopyKeyReaches, Fact::DeleteKeyReaches];
    keys.into_iter().fold(context, |context, key| {
        let is_reached = edits_items && context.has(key);
        context.with(key, is_reached)
    })
}

impl UiWindow {
    /// The dispatcher where the person is.
    pub fn dispatcher(&self) -> CommandDispatcher {
        CommandDispatcher::new(self.context(), self.key_scope())
    }

    /// The facts of where the person is as if no dialog were open.
    pub(super) fn page_context(&self) -> CommandContext {
        // With no dialog open the values the context has are the page's already.
        let values = if self.has_subwindow() { self.page_values_facts() } else { Vec::new() };
        self.item_facts(self.page_key_scope())
            .into_iter()
            .chain(values)
            .chain([
                (Fact::KeysTaken, self.session.is_carrying_row()),
                (Fact::DialogOpen, false),
                (Fact::CanGoBack, self.can_go_back_on_page()),
            ])
            .fold(self.context(), |context, (fact, holds)| context.with(fact, holds))
    }

    /// The facts of adding, copying and deleting an item where the keys go: whether a new one is made there; whether
    /// the key that makes one reaches there, as it does on every place of Arrange; that the key that copies one does;
    /// whether the key that deletes one does, on a page only what Arrange's cursor is on; and whether the set refuses to
    /// delete the item that a dialog's cursor is on.
    fn item_facts(&self, keys_in: KeyScope) -> Vec<(Fact, bool)> {
        let can_add = self.adding(keys_in).is_some();
        let is_on_page = keys_in == KeyScope::Page;
        let is_on_arrange = is_on_page && *self.page_address() == PageAddress::Arrange;
        vec![
            (Fact::CanAdd, can_add),
            (Fact::AddKeyReaches, can_add || is_on_arrange),
            (Fact::CopyKeyReaches, true),
            (Fact::DeleteKeyReaches, !is_on_page || self.edit_acts_on_page(UiEdit::Delete)),
            (Fact::DeleteRefused, keys_in == KeyScope::Dialog && self.is_delete_refused()),
        ]
    }

    /// The sidebar's foot's buttons, which belong to its list: each that edits the row under the list's cursor is shown
    /// only in the modes whose list offers its edit, and lit, dimmed or hidden by that row wherever the keys are; the
    /// rest as where the person is.
    /// They are worked out once for the set's revision and what they are worked out from, as the regions' descriptions are.
    pub fn foot_buttons(&self) -> Vec<UiBarButton> {
        let region = self.session.navigation.region();
        let shown = UiFootShown {
            context: region_context(self.page_context(), region.edits_list_item()),
            keys_in: self.page_key_scope(),
            row: self.list_row_item(),
            mode: self.shown_mode(),
        };
        let revision = self.session.document.revision();
        let buttons = self.foot_buttons_cache.description(revision, &shown, || {
            let takes = |kind| self.offers_on(shown.row.clone(), kind);
            let list = shown.mode.list();
            let edits = UiItemEdits { takes: &takes, offers: &|kind| list.offers(kind) };
            let context = shown.context.clone().with(Fact::CanAdd, list.is_added_to);
            region_buttons(&[SIDEBAR_FOOT], (context, shown.keys_in), &edits)
        });
        Vec::clone(&buttons)
    }

    /// The page's own buttons under its tab box, which belong to the page: each that edits the page's item is shown
    /// only where that item takes its edit, and lit by that item wherever the keys are (3439); the rest as where the
    /// person is.
    pub(crate) fn page_buttons(&self) -> Vec<UiBarButton> {
        let takes = |kind| self.page_offers(kind);
        let edits = UiItemEdits { takes: &takes, offers: &takes };
        let region = self.session.navigation.region();
        let context = region_context(self.page_context(), region.edits_page_item());
        region_buttons(&self.page_bars(), (context, self.page_key_scope()), &edits)
    }

    /// The buttons under the window of the patterns. One whose command cannot act is shown dim, so that no button moves,
    /// but for the one that adds a pattern, left out of a window that adds none; with the cursor on a group, Delete
    /// deletes the group.
    pub(super) fn patterns_buttons(&self) -> Vec<UiBarButton> {
        let dispatcher = self.dispatcher();
        let is_on_group = self.session.group_in_window().is_some();
        let has_add = self.adds_pattern_in_window();
        grouped_buttons(PATTERNS_BUTTONS, |command| {
            if command == Command::Add && !has_add {
                return None;
            }
            let acting = match command {
                Command::Delete if is_on_group => Command::DeleteGroup,
                command => command,
            };
            let button = action_button(&dispatcher, acting)
                .unwrap_or_else(|| UiBarButton::of(command, Availability::Disabled));
            let title = match command {
                Command::Add => MSG_NEW_PATTERN_BUTTON,
                command => dispatcher.text(command),
            };
            Some(UiBarButton { title: title.to_string(), ..button })
        })
    }

    /// Whether a command can be used where the person is.
    pub fn availability(&self, command: Command) -> Availability {
        command.availability(&self.context())
    }

    /// Whether a command acts where the person is, so that its button or its item of the menu bar does what its key
    /// does, an active one included.
    pub fn can_act(&self, command: Command) -> bool {
        self.availability(command).can_act() && !command.is_behind_dialog(&self.context())
    }

    /// Where the keys go now: to the dialog open, else to the row picked up on the page, else to the region the keys are
    /// in.
    pub(crate) fn key_scope(&self) -> KeyScope {
        if self.has_subwindow() {
            KeyScope::Dialog
        } else {
            self.page_key_scope()
        }
    }

    /// Where the keys go with no dialog open: to the row picked up on the page, else to the region the keys are in.
    fn page_key_scope(&self) -> KeyScope {
        if self.session.is_carrying_row() {
            KeyScope::CarriedRow
        } else {
            KeyScope::of_region(self.session.navigation.region())
        }
    }

    /// The facts that hold where the person is: those gathered for the last description, while no input has changed
    /// the window since, else gathered now.
    fn context(&self) -> CommandContext {
        self.described_context.clone().unwrap_or_else(|| self.command_context())
    }

    /// Whether a dialog or a window of settings is open.
    fn is_dialog_open(&self) -> bool {
        self.has_subwindow() || self.has_page_window()
    }

    /// The facts gathered once for a description, which everything it describes and the menu bar's greying after it
    /// read, until the next input.
    pub(super) fn store_context(&mut self) {
        self.described_context = Some(self.command_context());
    }

    /// The facts gathered for the last description forgotten, as an input may change them.
    pub(super) fn forget_context(&mut self) {
        self.described_context = None;
    }

    /// The facts that hold where the person is.
    fn command_context(&self) -> CommandContext {
        CommandContext::of(
            [
                (Fact::CanUndo, self.session.takes_history_step(HistoryDirection::Undo)),
                (Fact::CanRedo, self.session.takes_history_step(HistoryDirection::Redo)),
                (Fact::KeysTaken, self.is_dialog_open() || self.session.is_carrying_row()),
                (Fact::DialogOpen, self.is_dialog_open()),
                (Fact::CarryingRow, self.session.is_carrying_row()),
                (Fact::OnMovableRow, self.session.is_on_movable_row()),
                (Fact::ManipulateKeyReaches, !self.has_key_that_moves_row()),
                (Fact::CanGoBack, self.can_go_back()),
                (Fact::LegendShown, self.session.document.global().get(&LEGEND)),
                (Fact::HasJump, self.jump_target().is_some()),
                (Fact::CanCut, self.can_edit_on_page(UiEdit::Cut)),
                (Fact::CanCopy, self.can_copy() || self.can_edit_on_page(UiEdit::Copy)),
                (Fact::CanPaste, self.can_edit_on_page(UiEdit::Paste)),
                (Fact::CanDelete, self.can_delete() || self.can_edit_on_page(UiEdit::Delete)),
                (Fact::OnToggle, self.toggle_under_cursor().is_some()),
                (Fact::OnTrack, self.cursor_track().is_some()),
                (Fact::OnTrackPage, self.session.is_on_track_page()),
                (Fact::HasOwnSound, self.session.has_own_sound()),
                (Fact::PlaysMidi, self.session.is_on_midi_instrument()),
                (Fact::PlaysMidiDevice, self.session.is_on_saved_device()),
                (Fact::CanSaveDevice, self.session.can_save_shown_device()),
                (Fact::HasAudioInput, self.session.has_shown_audio_input()),
                (Fact::SaysWords, self.session.has_preview_words()),
                (Fact::OnReset, self.reset_under_cursor().is_some()),
                (Fact::HasSections, self.has_sections()),
                (Fact::OnSection, self.section_under_cursor().is_some()),
                (Fact::OffersRename, self.offers(ListActionKind::Rename)),
            ]
            .into_iter()
            .chain(self.playback_facts())
            .chain(self.place_facts(self.session.navigation.trail().top().cursor.as_ref()))
            .chain(self.dialog_facts())
            .chain(self.paging_facts())
            .chain(self.item_facts(self.key_scope()))
            .chain(self.arrange_facts())
            .chain(self.steps_facts())
            .chain(self.values_facts()),
        )
        .with_open_mode(self.session.navigation.open_mode())
        .with_tab_windows(self.session.tab_windows())
        .with_file_asked_for(self.shown_file_dialog().map(|dialog| dialog.job().command))
    }

    /// Whether the key of Manipulate moves a row where the cursor is, or ends its move.
    fn has_key_that_moves_row(&self) -> bool {
        self.session.is_on_movable_row() || self.session.is_carrying_row()
    }

    /// The dialog of the session's own, open or under a question asked over it.
    pub(super) fn shown_dialog(&self) -> Option<&OpenDialog> {
        let asked_over = self.session.prompt().and_then(PromptState::asked_over);
        self.session.dialog().or(asked_over)
    }

    fn shown_file_dialog(&self) -> Option<&FileDialog> {
        match self.shown_dialog() {
            Some(OpenDialog::Files(dialog)) => Some(dialog),
            _ => None,
        }
    }

    /// The facts of what plays, and of what the page on the glass can play.
    fn playback_facts(&self) -> Vec<(Fact, bool)> {
        let on_glass = &self.session.navigation.trail().on_glass().address;
        let is_from_scene = matches!(on_glass, PageAddress::Arrange | PageAddress::Scene { .. })
            && self.session.patterns_window().is_none();
        let listens = match self.session.patterns_window() {
            Some(_) => self.session.pattern_in_window().is_some(),
            None => on_glass.is_listened_to(),
        };
        vec![
            (Fact::Listens, listens),
            (Fact::Listening, self.session.is_on(PlaybackRequest::Listen)),
            (Fact::Playing, self.session.is_on(PlaybackRequest::Play)),
            (Fact::PlayKeyReaches, is_from_scene && self.toggle_under_cursor().is_none()),
        ]
    }

    /// The facts that follow from the place the page's cursor is on, read for a place: the cursor's own, or a button's
    /// among a page's fields, which is available as its command is with the cursor on it.
    fn place_facts(&self, cursor: Option<&Focus>) -> Vec<(Fact, bool)> {
        vec![
            (Fact::PlaysPlugin, self.session.plays_plugin_at(cursor)),
            (Fact::PluginLoading, self.session.is_plugin_loading_at(cursor)),
            (Fact::PluginLoaded, self.session.is_plugin_loaded_at(cursor)),
        ]
    }

    /// The availability of a button among a page's fields: its command's, with the facts of its own place in place of
    /// the cursor's, shown dim where the command's table hides it, since its place on the page does not change.
    pub(super) fn field_button_availability(
        &self,
        command: Command,
        place: &FieldId,
    ) -> Availability {
        let focus = Focus::Field(place.clone());
        let facts = self.place_facts(Some(&focus));
        let context = facts
            .into_iter()
            .fold(self.context(), |context, (fact, holds)| context.with(fact, holds));
        match command.availability(&context) {
            Availability::Hidden => Availability::Disabled,
            availability => availability,
        }
    }

    /// The facts of what is open over the page: which kind of dialog, dropdown or picker, and what it takes.
    fn dialog_facts(&self) -> Vec<(Fact, bool)> {
        let dialog = self.session.dialog();
        let has_picker = self.session.picker().is_some();
        let is_on_page_in_window = !self.has_subwindow() && self.has_page_window();
        let takes_history = dialog.is_some_and(OpenDialog::takes_history_steps);
        let patterns = self.session.patterns_window();
        let is_on_pattern = self.session.pattern_in_window().is_some();
        vec![
            (
                Fact::CanMakeFolder,
                self.session.file_dialog().is_some_and(FileDialog::makes_folders),
            ),
            (Fact::HelpOpen, matches!(dialog, Some(OpenDialog::Help(_)))),
            (
                Fact::ListWindowOpen,
                matches!(dialog, Some(OpenDialog::Songs(_) | OpenDialog::Patterns(_))),
            ),
            (Fact::BrowsingPatterns, patterns.is_some_and(|window| !window.is_to_choose())),
            (Fact::ChoosingPattern, patterns.is_some_and(PatternsWindow::is_to_choose)),
            (
                Fact::CanTakePattern,
                matches!(
                    self.session.place_in_patterns_window(),
                    Some(PatternsPlace::Pattern(_) | PatternsPlace::NoPattern)
                ),
            ),
            (Fact::OnGroupHeading, self.session.group_in_window().is_some()),
            (Fact::CanAddGroup, patterns.is_some_and(PatternsWindow::has_add_group_row)),
            (Fact::KeyswitchMapOpen, matches!(dialog, Some(OpenDialog::KeyswitchMap(_)))),
            (Fact::DialogListens, is_on_pattern || self.session.sound_under_cursor().is_some()),
            (Fact::DialogAsks, self.has_answer()),
            (Fact::PickerOpen, has_picker),
            (Fact::CanCancel, has_picker || self.session.shown_progress().is_some()),
            (Fact::NoticeOpen, self.session.notice().is_some()),
            (Fact::OnDialogSettings, takes_history || is_on_page_in_window),
            (Fact::SettingsWindowOpen, self.session.has_settings_window()),
            (Fact::OnPageInWindow, is_on_page_in_window),
            (Fact::HasNextPart, self.session.has_next_part()),
            (Fact::KeyswitchSlotsOpen, self.is_on_keyswitch_slot()),
            (Fact::NotePickerOpen, dialog.is_some_and(OpenDialog::has_note_picker)),
        ]
    }

    /// The facts of Arrange: whether it is shown and what its cursor is on.
    pub(super) fn arrange_facts(&self) -> Vec<(Fact, bool)> {
        let place = self.arrange_place();
        vec![
            (Fact::OnArrange, *self.page_address() == PageAddress::Arrange),
            (
                Fact::OnSceneOrClip,
                matches!(place, Some(Focus::SceneHeader(_) | Focus::Clip { .. } | Focus::AddScene)),
            ),
            (Fact::OnTrackHeading, matches!(place, Some(Focus::TrackHeader { .. }))),
            (Fact::OnSceneHeading, matches!(place, Some(Focus::SceneHeader(_)))),
            (Fact::OnClip, self.is_on_clip() == Some(true)),
            (Fact::OnCorner, place == Some(Focus::Corner)),
            (Fact::OnEmptyCell, self.is_on_clip() == Some(false)),
            (
                Fact::OnLoopable,
                matches!(place, Some(Focus::Corner | Focus::SceneHeader(_)))
                    || self.is_on_clip() == Some(true),
            ),
            (Fact::OnClips, self.is_on_clips()),
            (Fact::OnAddTrack, matches!(place, Some(Focus::AddTrack { .. }))),
            (Fact::OnAddScene, place == Some(Focus::AddScene)),
        ]
    }

    /// The facts of a page of steps, a pattern's or a setting's own editor's: which it is, what its cursor is on, and
    /// what it offers.
    fn steps_facts(&self) -> Vec<(Fact, bool)> {
        let grid = self.cursor_grid();
        // A setting's own editor whose setting is locked, such as a factory groove's cells, offers none of its edits.
        let is_open = !self.is_own_editor_locked();
        [
            (Fact::OnPattern, self.shown_pattern().is_some()),
            (Fact::OnSteps, grid.is_some() || self.own_editor().is_some() && is_open),
            (Fact::OnRoll, grid == Some(CursorGrid::Roll)),
            (Fact::OnNote, grid == Some(CursorGrid::Roll) && self.is_on_note()),
            (Fact::OnKit, grid == Some(CursorGrid::Kit)),
            (Fact::CanRemoveStep, is_open && self.can_remove_step()),
            (Fact::HasCellLength, is_open && self.has_cell_length()),
            (Fact::HasReadyMade, is_open && self.offers_ready_made()),
            (Fact::RecordsKeys, self.records_keys()),
            (Fact::AuditionsNotes, self.session.document.global().get(&AUDITION_NOTES)),
        ]
        .into_iter()
        .chain(note_facts(self.shown_roll().as_ref()))
        .collect()
    }

    /// The facts of the values that the keys edit, those of the dialog open or else of the page, and of its tabs.
    fn values_facts(&self) -> Vec<(Fact, bool)> {
        if self.has_subwindow() {
            self.dialog_values_facts()
        } else {
            self.page_values_facts()
        }
    }

    /// The facts of the values of the dialog open: what the one under its cursor takes of the common editing keys, and
    /// what a click on it does of theirs.
    fn dialog_values_facts(&self) -> Vec<(Fact, bool)> {
        let document = &self.session.document;
        let field = match self.session.dialog() {
            Some(OpenDialog::Settings(dialog)) => field_under_cursor(dialog, document),
            _ => None,
        };
        let is_on_slot = self.is_on_keyswitch_slot();
        let can_adjust = field.as_ref().is_some_and(|(_, field)| can_step(field));
        let can_clear = is_on_slot || field.as_ref().is_some_and(|(row, _)| can_clear(row));
        let clear_gives_default =
            field.as_ref().is_some_and(|(row, _)| row.value_to_copy.is_some());
        let control = field.as_ref().map(|(_, field)| &field.control);
        vec![
            (Fact::ClearGivesDefault, clear_gives_default),
            (Fact::HasOtherTabs, self.session.has_dialog_tabs()),
            (Fact::HasValues, can_adjust || can_clear),
            (Fact::CanAdjust, can_adjust),
            (Fact::CanClear, can_clear),
            (Fact::CanEditCell, is_on_slot),
            (Fact::CanOpenCell, is_on_slot),
            (Fact::ClickAdjusts, control.is_some_and(UiFieldControl::is_adjusted_by_click)),
            (Fact::ClickClears, control.is_some_and(UiFieldControl::is_list)),
        ]
    }

    /// Whether the keys go to the slots of the Keyswitch Map, nothing open over them.
    fn is_on_keyswitch_slot(&self) -> bool {
        match self.session.dialog() {
            Some(OpenDialog::KeyswitchMap(map)) => map.is_table_shown(),
            _ => false,
        }
    }

    /// The facts of the values of the page: whether it has any, what the one under the cursor takes of the common
    /// editing keys, what a click on it does of theirs, whether the page names what it shows, whether it has other tabs
    /// than the one shown, and whether the cursor is off its tabs.
    fn page_values_facts(&self) -> Vec<(Fact, bool)> {
        let (_, page) = self.laid_out_page();
        let details = match &*page {
            UiPageDescription::Details(details) => Some(details),
            UiPageDescription::Arrange(_) | UiPageDescription::List(_) => None,
        };
        let under_cursor = self.field_under_cursor();
        let field = under_cursor.as_ref().map(|(_, field)| field);
        // Space and ENTER on a field are the field's own, which the legend does not name, but for a row of steps.
        let is_on_cell = field.is_none_or(|field| field.steps().is_some());
        let is_cells = |fact: &Fact| is_on_cell || *fact != Fact::CanEditCell;
        let has_fields = details.is_some_and(|details| details.fields().next().is_some());
        let has_name = self.has_name_field() || self.item_to_rename().is_some();
        let on_page = [
            (Fact::ClearGivesDefault, self.clear_gives_default(field)),
            (Fact::HasOtherTabs, self.has_other_tabs()),
            (Fact::HasValues, has_fields || has_name || self.own_editor().is_some()),
            (Fact::HasName, has_name),
            (Fact::ClickAdjusts, field.is_some_and(|field| field.control.is_adjusted_by_click())),
            (Fact::ClickClears, field.is_some_and(|field| field.control.is_list())),
            (Fact::UnderTabs, !matches!(self.page_cursor_place(), Some(Focus::Tab(_)))),
        ];
        taken_facts(|key| self.takes_key(field, key))
            .into_iter()
            .filter(|(fact, _)| is_cells(fact))
            .chain(on_page)
            .collect()
    }

    pub(super) fn has_name_field(&self) -> bool {
        let (_, page) = self.laid_out_page();
        matches!(&*page, UiPageDescription::Details(details) if details.field(&FieldId::Name).is_some())
    }

    /// Whether what the cursor is on takes a key: a cell of a pattern's drawing, a chord's lists, a step of a setting's own
    /// editor that is not locked, or a field.
    fn takes_key(&self, field: Option<&UiFieldDescription>, key: Key) -> bool {
        if self.cursor_grid().is_some() {
            return self.is_taken_by_cell(key);
        }
        if self.page_cursor_place() == Some(Focus::GridCell) {
            if let Some(lists) = self.session.chord_page() {
                return lists.is_edited_by(key);
            }
        }
        if self.own_editor().is_some() {
            return !self.is_own_editor_locked() && self.is_taken_by_step(key);
        }
        field.is_some_and(|field| match key {
            Key::Character('[' | ']') => can_step(field),
            Key::Backspace => self.can_clear_field(field),
            _ => false,
        })
    }

    /// Whether `Bksp` gives what the cursor is on, a cell of a pattern's drawing or a field, a value from above that a new
    /// object copies.
    fn clear_gives_default(&self, field: Option<&UiFieldDescription>) -> bool {
        if self.cursor_grid().is_some() {
            let shown = self.shown_pattern();
            return shown
                .is_some_and(|shown| shown.page(&self.session.document).clear_gives_default());
        }
        let row = field.and_then(|field| self.field_row(field.subject.as_ref()?));
        row.is_some_and(|row| row.value_to_copy.is_some())
    }

    /// Whether `Bksp` can clear a field: a setting whose row can be cleared, and a choice of what is behind a piano
    /// roll's notes.
    fn can_clear_field(&self, field: &UiFieldDescription) -> bool {
        match field.id() {
            Some(FieldId::Setting { .. }) => {
                let row = field.subject.as_ref().and_then(|edit| self.field_row(edit));
                row.is_some_and(|row| can_clear(&row))
            }
            Some(FieldId::RollSource(_)) => true,
            _ => false,
        }
    }

    /// The grid of a pattern's drawing that the cursor is in, so that the drawing's commands take their keys there alone
    /// and never from the pattern's fields over it, where `[` and `]` step a field; none elsewhere.
    fn cursor_grid(&self) -> Option<CursorGrid> {
        let shown = self.shown_pattern()?;
        let cursor = self.session.navigation.trail().top().cursor.as_ref();
        let is_in_drawing = cursor == Some(&Focus::GridCell);
        is_in_drawing.then(|| shown.page(&self.session.document).cursor_grid())
    }

    fn is_on_note(&self) -> bool {
        self.shown_pattern().is_some_and(|shown| {
            shown.page(&self.session.document).note_place().note_under_cursor.is_some()
        })
    }

    /// Whether the page shown has more than one tab.
    pub(super) fn has_other_tabs(&self) -> bool {
        let (_, page) = self.laid_out_page();
        matches!(&*page, UiPageDescription::Details(details) if details.tabs.labels.len() > 1)
    }

    /// What PgUp and PgDn do: scroll what is shown, the dialog open or the page where the keys are on it; in a pattern's
    /// drawing, go an octave up and down on the Roll, and to the voices and the lanes on the Kit.
    fn paging_facts(&self) -> Vec<(Fact, bool)> {
        let scope = self.key_scope();
        let grid = self.cursor_grid().filter(|_| scope == KeyScope::Page);
        let is_on_page = scope == KeyScope::Page && grid.is_none();
        vec![
            (Fact::Scrolls, scope == KeyScope::Dialog || is_on_page),
            (Fact::PagesOctaves, grid == Some(CursorGrid::Roll)),
            (Fact::PagesSections, grid == Some(CursorGrid::Kit)),
        ]
    }

    /// Whether what opens and closes shows: the buttons of the boxes under a pattern's notes, or the groups' headings of
    /// the sidebar's list.
    fn has_sections(&self) -> bool {
        let has_boxes = match &*self.laid_out_page().1 {
            UiPageDescription::Details(details) => !details.box_buttons.is_empty(),
            _ => false,
        };
        has_boxes || self.sidebar().list.rows.iter().any(|row| row.group.is_some())
    }
}
