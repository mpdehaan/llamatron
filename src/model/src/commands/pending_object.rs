// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An object a person fills in before it changes the set, such as a MIDI file's import or a new song: its settings
//! shown as a page of tabs, as a tab of an instrument's page or as a dialog, stored on the object alone while the set
//! stays as it is, and the change of the set it makes once answered; the operations that answer one, and name what one
//! makes.

use std::any::{Any, TypeId};
use std::fmt::Debug;
use std::ops::Deref;
use std::sync::Arc;

use llamatron_core::data::Data;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::tab_name::TabName;
use llamatron_core::editing::value_error::ValueError;
use llamatron_strings::text::window::ActionTitle;

use crate::addresses::addressed::{SettingRows as _, SharedRows};
use crate::addresses::pending_rows::{PendingField, PendingPart, PendingRows};
use crate::addresses::rows_address::RowsAddress;
use crate::addresses::scope::{EditScope, ReadScope};
use crate::commands::command::Command;
use crate::commands::dialog::Dialog;
use crate::commands::operation::{store_field, Change, Operation, Target};
use crate::commands::outcome::Outcome;
use crate::commands::pending_items::PendingItemEdit;
use crate::pages::own_editors::EditedSetting;
use crate::pages::page::Caption;
use crate::pages::page_tab::{PageRow, PageTab, PlacedRow, TabItemId};
use crate::pages::tab_builder::{TabBuilder, WantedTabs};

/// Whether a remark is one of the dialog's main lines, or a detail drawn dim, as the text UI drew what a dialog only
/// mentions beside its main lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemarkWeight {
    Main,
    Detail,
}

/// One remark of a settings dialog: its text and its weight.
#[derive(Clone, Debug, PartialEq)]
pub struct Remark {
    pub text: String,
    pub weight: RemarkWeight,
}

impl Remark {
    pub fn new(text: String, weight: RemarkWeight) -> Remark {
        Remark { text, weight }
    }
}

/// The lines a settings dialog shows above its settings and below them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DialogRemarks {
    pub above: Vec<Remark>,
    pub below: Vec<Remark>,
}

/// The titles of a dialog's two answer buttons: the one that does what the dialog is for, then the one that refuses it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AnswerTitles {
    pub accept: &'static str,
    pub refuse: &'static str,
}

/// OK and Cancel, the answers of a dialog that titles them no other way.
impl Default for AnswerTitles {
    fn default() -> AnswerTitles {
        AnswerTitles { accept: ActionTitle::OK, refuse: ActionTitle::CANCEL }
    }
}

/// The rows of each part of a pending object, which its tabs place.
pub type PartRows<'a> = &'a dyn Fn(PendingPart) -> SharedRows;

/// A field of a pending object where its page places it: the tab it stands on, the item of the tab whose columns hold
/// it, where one does, and itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlacedField {
    pub tab: TabName,
    pub item: Option<TabItemId>,
    pub field: PendingField,
}

/// What differs between two copies of a pending object: an item of a list only one contains, or that is elsewhere
/// there, by where the cursor goes to show it; a field, by where it is placed; or the name of what it makes, which is
/// on no tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PendingChange {
    Item(TabItemId),
    Field(PlacedField),
    Name,
}

/// What an object holds of its own in a field, by the field's row: its value, and whether it sets one.
fn own_value(row: Option<&ResolvedRow>) -> (&PlainValue, bool) {
    row.map_or((&PlainValue::Nothing, false), |row| (&row.own, row.is_set))
}

/// An object a person fills in before it changes the set: its caption and tabs, the rows of its parts and the values
/// stored through them, and what answering it does to the set. It goes with the session to the thread that serves it.
pub trait PendingObject: Any + Debug + Send + Sync {
    /// The caption of its page, which titles its dialog.
    fn caption(&self, scope: ReadScope<'_>) -> Caption;

    /// Adds the tabs of its page, the first of which its dialog shows, each row read and changed through the rows given
    /// for a part of the object.
    fn add_tabs(&self, tabs: &mut TabBuilder, rows_of: PartRows<'_>, scope: ReadScope<'_>);

    /// The facts of a field's row; None where the object has no such part or setting.
    fn row(&self, field: PendingField, scope: ReadScope<'_>) -> Option<ResolvedRow>;

    /// A value stored in a field, for the set the object will change; refused, and nothing changed, where the row or
    /// the part refuses it.
    fn write(
        &mut self,
        field: PendingField,
        value: Option<&Data>,
        scope: ReadScope<'_>,
    ) -> Result<(), Refused>;

    /// The set changed as the object says, with the outcome to show; refused, and nothing changed, where the set
    /// refuses it.
    fn answer(&self, edited: &mut EditScope<'_>) -> Result<Outcome, Refused>;

    /// Whether the object edits something that its dialog can delete.
    fn can_be_deleted(&self) -> bool {
        false
    }

    /// What the object edits deleted, with the outcome to show; refused, and nothing changed, where it cannot be deleted.
    fn delete(&self, _edited: &mut EditScope<'_>) -> Result<Outcome, Refused> {
        Ok(Outcome::default())
    }

    /// The command of the button beside a setting's field in the object's dialog, where it has one.
    fn command_beside(&self, _setting: SettingId) -> Option<Command> {
        None
    }

    /// Whether the object edits something whose latency can be measured, as it is now.
    fn can_be_measured(&self) -> bool {
        false
    }

    /// A copy of the object.
    fn clone_box(&self) -> Box<dyn PendingObject>;

    /// The lines its dialog shows above its settings and below them, as its settings now stand.
    fn remarks(&self) -> DialogRemarks {
        DialogRemarks::default()
    }

    /// The titles of its dialog's two answer buttons.
    fn answer_titles(&self) -> AnswerTitles {
        AnswerTitles::default()
    }

    /// The field that names what it makes, which its page's rename opens; none for one that names nothing.
    fn name_field(&self) -> Option<PendingField> {
        None
    }

    /// The place of an item its tabs list among those a person adds, copies, moves and deletes, such as a new song's
    /// sections; none for any other item.
    fn item_place(&self, _item: &TabItemId) -> Option<usize> {
        None
    }

    /// The scene of the song it makes that such an item is, by its place among the song's; none for an object that makes
    /// no song and for an item of none of its scenes.
    fn item_scene(&self, _item: &TabItemId) -> Option<usize> {
        None
    }

    /// The words for such an item in a question, such as "section (verse 2)".
    fn item_words(&self, _item: &TabItemId) -> Option<String> {
        None
    }

    /// Why such an item cannot be deleted; none where it can.
    fn item_deletion_refusal(&self, _item: &TabItemId) -> Option<ValueError> {
        None
    }

    /// An edit of its list of such items at one of them, with what to say and where the cursor goes; refused, and
    /// nothing changed, where the list refuses it.
    fn edit_item(
        &mut self,
        _item: &TabItemId,
        _edit: PendingItemEdit<'_>,
    ) -> Result<Outcome, Refused> {
        Ok(Outcome::default())
    }

    /// The first such item that is elsewhere in another object of the same kind, or nowhere, where their lists
    /// differ in more than what one item is set to; none where they do not.
    fn changed_item(&self, _other: &SharedPending) -> Option<TabItemId> {
        None
    }

    /// What a person is asked before its page closes unanswered; none where closing it loses nothing of theirs.
    fn closing_question(&self) -> Option<&'static str> {
        None
    }
}

/// A pending object shared by the page or dialog that shows it and the rows its fields are changed through. Each change
/// makes a changed copy, so that two are equal only where nothing changed between them.
#[derive(Clone, Debug)]
pub struct SharedPending(Arc<dyn PendingObject>);

impl PartialEq for SharedPending {
    fn eq(&self, other: &SharedPending) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for SharedPending {}

impl Deref for SharedPending {
    type Target = dyn PendingObject;

    fn deref(&self) -> &Self::Target {
        self.0.as_ref()
    }
}

impl SharedPending {
    pub fn new(object: impl PendingObject) -> SharedPending {
        SharedPending(Arc::new(object))
    }

    /// The object with a change made on a copy of it; a refusal, and no copy, where the change is refused.
    pub fn changed(
        &self,
        change: impl FnOnce(&mut dyn PendingObject) -> Result<(), Refused>,
    ) -> Result<SharedPending, Refused> {
        let mut copy = self.0.clone_box();
        change(copy.as_mut())?;
        Ok(SharedPending(Arc::from(copy)))
    }

    /// Adds the object's tabs, each of its rows reading and changing the object as it is now.
    pub(crate) fn add_page_tabs(&self, tabs: &mut TabBuilder, scope: ReadScope<'_>) {
        let rows_of = |part| PendingRows { object: self.clone(), part }.shared();
        self.add_tabs(tabs, &rows_of, scope);
    }

    /// The tabs wanted of the object's.
    pub fn page_tabs(&self, wanted: WantedTabs, scope: ReadScope<'_>) -> Vec<PageTab> {
        let mut tabs = TabBuilder::new(wanted);
        self.add_page_tabs(&mut tabs, scope);
        tabs.into_tabs()
    }

    /// What differs in another copy of the object: an item of a list, else the first field, as its tabs place
    /// them, else the name of what it makes; none where the two have the same lists, fields and name.
    pub fn first_change(
        &self,
        other: &SharedPending,
        scope: ReadScope<'_>,
    ) -> Option<PendingChange> {
        if self == other {
            return None;
        }
        self.changed_item(other)
            .map(PendingChange::Item)
            .or_else(|| self.changed_field(other, scope))
            .or_else(|| self.changed_name(other, scope))
    }

    /// The first field, as its tabs place them, whose value differs in another copy of the object.
    fn changed_field(&self, other: &SharedPending, scope: ReadScope<'_>) -> Option<PendingChange> {
        let mut fields = [self, other].into_iter().flat_map(|object| object.placed_fields(scope));
        fields.find(|placed| self.differs_in(other, placed.field, scope)).map(PendingChange::Field)
    }

    /// The name of what the object makes, where another copy of it names that differently.
    fn changed_name(&self, other: &SharedPending, scope: ReadScope<'_>) -> Option<PendingChange> {
        self.differs_in(other, self.name_field()?, scope).then_some(PendingChange::Name)
    }

    /// Whether the value of a field differs in another copy of the object.
    fn differs_in(&self, other: &SharedPending, field: PendingField, scope: ReadScope<'_>) -> bool {
        let (row, others) = (self.row(field, scope), other.row(field, scope));
        own_value(row.as_ref()) != own_value(others.as_ref())
    }

    /// Every field of the object's tabs, in order.
    fn placed_fields(&self, scope: ReadScope<'_>) -> Vec<PlacedField> {
        let tabs = self.page_tabs(WantedTabs::Every, scope);
        let rows = tabs.iter().flat_map(|tab| tab.placed_rows().map(move |row| (tab.name, row)));
        rows.flat_map(|(tab, row)| self.fields_of_row(tab, &row, scope)).collect()
    }

    /// The fields of a row of a tab: its setting's, and the one beside it on its line where one stands there; none for a
    /// row of no setting of the object's.
    fn fields_of_row(
        &self,
        tab: TabName,
        placed: &PlacedRow<'_>,
        scope: ReadScope<'_>,
    ) -> Vec<PlacedField> {
        let PageRow::Setting { rows, setting } = placed.row else { return Vec::new() };
        let RowsAddress::Pending(part) = rows.address() else { return Vec::new() };
        let first = PendingField { part, setting: *setting };
        let second = self.row(first, scope).and_then(|row| row.second_field);
        let second = second.map(|setting| PendingField { part, setting });
        let field = |field| PlacedField { tab, item: placed.item.cloned(), field };
        std::iter::once(first).chain(second).map(field).collect()
    }

    /// The setting that names what the object makes, with the rows it is read and changed through; none for one that
    /// names nothing.
    pub fn name_setting(&self) -> Option<EditedSetting> {
        let PendingField { part, setting } = self.name_field()?;
        Some(EditedSetting { rows: PendingRows { object: self.clone(), part }.shared(), setting })
    }

    /// Whether another object is of the same kind, such as two new songs.
    pub fn is_same_kind(&self, other: &SharedPending) -> bool {
        self.kind() == other.kind()
    }

    /// The object as one of a type; none where it is of another.
    pub fn downcast<T: PendingObject>(&self) -> Option<&T> {
        let object: &dyn Any = &*self.0;
        object.downcast_ref()
    }

    /// The object's own type.
    fn kind(&self) -> TypeId {
        let object: &dyn Any = &*self.0;
        object.type_id()
    }
}

/// Answer the object pending: the set changed as it says, and the object pending no more.
pub static ANSWER_PENDING: Operation = Operation::immediate(
    ActionTitle::APPLY,
    Change::Edit(|edited, request, _| match &request.target {
        Target::Pending(object) => {
            let outcome = object.answer(edited)?;
            edited.pending = None;
            Ok(outcome)
        }
        _ => Ok(Outcome::default()),
    }),
)
.closing_pages();

/// Delete what the object pending edits.
pub static DELETE_PENDING: Operation = Operation::immediate(
    ActionTitle::DELETE,
    Change::Edit(|edited, request, _| match &request.target {
        Target::Pending(object) => object.delete(edited),
        _ => Ok(Outcome::default()),
    }),
);

/// Name what an object pending makes (`SharedPending::name_setting`): the setting asked as its field asks it, and
/// stored as its field stores it.
pub static NAME_PENDING: Operation = Operation::asks_once(
    ActionTitle::RENAME,
    |scope, target| {
        let Target::Edited(EditedSetting { rows, setting }) = target else { return Ok(None) };
        let row = rows.row(scope, *setting);
        Ok(row.map(|row| Dialog::field(*setting, &row)))
    },
    Change::Edit(|edited, request, _| match &request.target {
        Target::Edited(name) => store_field(edited, request, name.setting),
        _ => Ok(Outcome::default()),
    }),
);
