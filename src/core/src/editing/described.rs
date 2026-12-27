// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An object that lists its settings once, in its file's order, and places them on its page's tabs: reading it
//! from data, writing it back and its page's rows all come from that one list, written here once for every such object. An object whose rows depend on where it stands, such as a scene in its song, names
//! that context; a synth part names none.

use std::ops::RangeInclusive;

use crate::data::Data;
use crate::editing::allowed::{AllowedValues, KindValues, LabeledChoice};
use crate::editing::column::{Column, ColumnHeading, HeadingBy};
use crate::editing::column_group::ColumnGroup;
use crate::editing::control::ControlKind;
use crate::editing::format::Format;
use crate::editing::inherited::{InheritedFrom, InheritedValue, ValueOfRow};
use crate::editing::kind::{TakesEveryValue, ValueKind};
use crate::editing::kinds::whole_list::NumberList;
use crate::editing::picker::{EmptyPicker, PickerOrder, PickerPage, PickerText, ResetChoice};
use crate::editing::plain::PlainValue;
use crate::editing::refused::Refused;
use crate::editing::row::{CellLine, Readout};
use crate::editing::setting::{Setting, SettingId};
use crate::editing::settings::Settings;
use crate::editing::tab::Tab;
use crate::editing::tab_name::TabName;
use crate::editing::text_limit::TextLimit;
use crate::editing::value::ValueAccess;
use crate::editing::value_error::{NearestValueError, ValueError};
use crate::editing::visibility::{LockRule, UnsetText, Visibility};
use crate::editing::word::DescribedSet;

/// An object holding its settings in a store, reached by declared setting.
pub trait HasSettings: Clone + 'static {
    fn settings(&self) -> &Settings;

    fn settings_mut(&mut self) -> &mut Settings;

    /// What plays: its own value, else the setting's start.
    fn get<K: ValueKind>(&self, setting: &Setting<K>) -> K::Value {
        self.settings().get(setting)
    }

    /// The value the object holds; None where it leaves the setting out.
    fn own<K: ValueKind>(&self, setting: &Setting<K>) -> Option<K::Value> {
        self.settings().own(setting)
    }

    /// Stores a value the setting takes, None taking it out; otherwise the setting's refusal.
    fn set<K: ValueKind>(
        &mut self,
        setting: &Setting<K>,
        value: Option<K::Value>,
    ) -> Result<(), ValueError> {
        self.settings_mut().set(setting, value)
    }

    /// Takes the setting out, which is never refused: the object then plays its start.
    fn unset<K: ValueKind>(&mut self, setting: &Setting<K>) {
        self.settings_mut().unset(setting);
    }

    /// Stores a value of a kind that takes every value of its type, None taking the setting out, which is never
    /// refused.
    fn put<K: TakesEveryValue>(&mut self, setting: &Setting<K>, value: Option<K::Value>) {
        self.settings_mut().put(setting, value);
    }

    /// Changes the value the object holds, where it holds one, such as a name renamed wherever it stands in the value;
    /// otherwise the setting's refusal of the changed value.
    fn change<K: ValueKind>(
        &mut self,
        setting: &Setting<K>,
        change: impl FnOnce(K::Value) -> K::Value,
    ) -> Result<(), ValueError> {
        match self.own(setting) {
            Some(value) => self.set(setting, Some(change(value))),
            None => Ok(()),
        }
    }
}

/// An object with settings that also lists them once, in its file's order, and places them on its page's tabs.
pub trait HasLayout<C = ()>: HasSettings {
    /// The object set to these settings.
    fn of(settings: Settings) -> Self;

    /// Its settings in its file's order, and where its page places them.
    fn layout() -> ObjectLayout<Self, C>;

    /// What its data starts with that is no setting, such as a part's type.
    fn heading() -> Vec<(&'static str, Data)> {
        Vec::new()
    }

    /// Its settings' words in the file, in its file's order.
    fn names() -> Vec<&'static str> {
        Self::layout().names()
    }
}

type MakeValueAccess<O> = Box<dyn Fn() -> ValueAccess<O>>;
/// What a kind offers, worked out only for the row a page asks for, since a list of choices may be long.
type OfferedValues = Box<dyn Fn() -> KindValues>;
type WriteSetting = Box<dyn Fn(&Settings) -> Option<Data>>;
type CheckData = Box<dyn Fn(&Data) -> Result<(), NearestValueError>>;
/// Why a value cannot be stored where the object stands; None where it can.
type Refusal<O, C> = fn(&O, &C, &PlainValue) -> Option<Refused>;
/// The choices offered around the value an object stores, nothing where it stores none.
type OfferedAround = fn(&PlainValue) -> Vec<LabeledChoice>;
/// A column of entries under a heading.
pub(crate) type ObjectSettingColumn<O, C> = (&'static str, Vec<ObjectSetting<O, C>>);

/// Where a setting stands on its object: what its declaration says of it, and what depends on the object and where it
/// stands. A page reads it as one of its rows.
pub struct ObjectSetting<O, C = ()> {
    id: SettingId,
    name: &'static str,
    /// Its full label, filled with `number` where the row is one item's of several, such as "Osc 1 Wave".
    pub(crate) label: &'static str,
    /// The label worked out from the object where it stands, for an object whose one setting stands on rows of several
    /// labels, such as a trait of the song wizard; None where fixed.
    pub(crate) label_by: Option<fn(&O, &C) -> &'static str>,
    /// The shorter label its column shows beside the value, where it has one.
    pub(crate) short_label: Option<&'static str>,
    /// The line shown directly under its field, where it has one.
    pub(crate) remark: Option<&'static str>,
    pub(crate) remark_by: Option<fn(&O, &C) -> String>,
    offered: OfferedValues,
    pub(crate) control: ControlKind,
    /// How a page shows the value where it is a whole number.
    pub(crate) format: Format,
    value: MakeValueAccess<O>,
    written: WriteSetting,
    taken: CheckData,
    pub(crate) visibility: Visibility<O, C>,
    /// The line of cells the row is drawn in; None for a row drawn as a field of its own.
    pub(crate) line: Option<CellLine>,
    /// The measure the format's second field shows, worked out from the object where it stands, such as the hertz of an
    /// LFO's Rate.
    pub(crate) measured: Option<Readout<O, C>>,
    /// The title of the prompt or picker the row opens; None where it opens under its label.
    pub(crate) title: Option<String>,
    /// The title worked out from the object where it stands, such as a scale's Kind naming its root; None where fixed.
    pub(crate) title_by: Option<fn(&O, &C) -> String>,
    pub(crate) picker: PickerText,
    /// The title over the list of its choices, worked out from the object where it stands; None for a list with none.
    pub(crate) list_title_by: Option<fn(&O, &C) -> String>,
    /// The text under the list for the choice the cursor is on, worked out from the object and the choice's key; None
    /// for a list with none.
    pub(crate) footnote_by: Option<fn(&O, &C, &str) -> String>,
    /// The setting whose field stands beside this one's on its line, where the object, as it stands, has one there.
    pub(crate) second_field_by: Option<fn(&O, &C) -> Option<SettingId>>,
    /// The text beside each choice in its picker, worked out from the object where it stands, such as the notes each
    /// kind of scale gives from the scale's root; None where the choices stand alone.
    pub(crate) choice_details: Option<fn(&O, &C, &str) -> String>,
    /// How the value is shown, worked out from the object where it stands, such as the generators a scene lists by
    /// their kinds; None where its value shows as itself.
    pub(crate) shown_by: Option<fn(&O, &C) -> String>,
    /// Why a value cannot be stored where the object stands, such as a track unmuted with FluidSynth's channels
    /// full; None where every value the setting takes can be.
    refusal: Option<Refusal<O, C>>,
    offering: Option<fn(&O, &C) -> Vec<LabeledChoice>>,
    /// The choices offered around the key of the value the object holds, such as the lengths a ramp's Over steps
    /// through with a typed length among them; None where the choices do not depend on it.
    pub(crate) offering_around: Option<OfferedAround>,
    range: Option<fn(&O, &C) -> RangeInclusive<i64>>,
    /// Where the row stands fixed showing a text in place of its value; None for a row always free.
    pub(crate) locked: Option<LockRule<O, C>>,
    /// The text the row shows in place of a value the object leaves out; None where it shows what it then plays.
    pub(crate) unset_text: Option<UnsetText<O, C>>,
    /// What a typed text may hold where the object stands, such as a dialog's box asking a name; None where its
    /// control says it.
    pub(crate) text_limit_by: Option<fn(&O, &C) -> TextLimit>,
    /// The choices that cannot be taken where the object stands, such as an engine with no channel left; None where
    /// every choice can.
    pub(crate) unavailable: Option<fn(&O, &C) -> Vec<PlainValue>>,
    /// Whether Bksp puts the setting back to what it plays when left out; false for a row whose every value is a choice
    /// of its own, such as an instrument's Engine.
    pub(crate) can_clear: bool,
    /// Whether `[` and `]` pressed one after another on the row are one undo step, as for an instrument's Preset.
    pub(crate) joins_steps: bool,
    /// Where the value comes from when the object leaves the setting out, the nearest place above first, the first that
    /// gives a value giving it; empty where it then plays its default.
    pub(crate) inherited: Vec<InheritedValue<O, C>>,
    /// The number of the item the row is one of, counted from 1; None for a row of the object itself.
    pub(crate) number: Option<usize>,
    /// The value the object plays where it leaves the setting out, worked out from the object where it stands, such as a
    /// switch on in one mode alone; None where that is the setting's own.
    pub(crate) default_by: Option<fn(&O, &C) -> PlainValue>,
    /// What an optional setting shows and steps from while the object leaves it out; None where it names nothing.
    pub(crate) unset_value: Option<PlainValue>,
    /// The section of the set, by its file word, whose items the setting names, so that an item dragged onto the
    /// object sets it, such as a scene's scale; None for a setting that names no item.
    items: Option<&'static str>,
    /// What follows the setting's word in each word the object's data saves its value under, its kind's.
    saved_suffixes: &'static [&'static str],
}

impl<O: HasSettings, C> ObjectSetting<O, C> {
    pub fn of<K: ValueKind>(setting: &'static Setting<K>) -> ObjectSetting<O, C> {
        ObjectSetting::through(setting, |object: &mut O, value| object.set(setting, value))
    }

    /// A setting whose value is stored through a method of the object that does more than store it.
    pub fn through<K: ValueKind>(
        setting: &'static Setting<K>,
        set: impl Fn(&mut O, Option<K::Value>) -> Result<(), ValueError> + Clone + 'static,
    ) -> ObjectSetting<O, C> {
        ObjectSetting {
            id: setting.id(),
            name: setting.name(),
            label: setting.label(),
            label_by: None,
            short_label: setting.short_label(),
            remark: setting.remark(),
            remark_by: None,
            offered: Box::new(move || setting.kind().offered()),
            control: setting.control(),
            format: setting.format(),
            value: Box::new(move || key_value(setting, set.clone())),
            written: Box::new(move |settings| written_value(settings, setting)),
            taken: Box::new(move |data| setting.taken(data).map(|_| ())),
            visibility: Visibility::Always,
            line: None,
            measured: None,
            title: None,
            title_by: None,
            list_title_by: None,
            footnote_by: None,
            second_field_by: None,
            choice_details: None,
            shown_by: None,
            refusal: None,
            picker: PickerText { order: setting.kind().order(), ..PickerText::default() },
            offering: None,
            offering_around: setting.kind().offered_around(),
            range: None,
            locked: None,
            unset_text: None,
            text_limit_by: None,
            unavailable: None,
            can_clear: true,
            joins_steps: false,
            inherited: Vec::new(),
            number: None,
            default_by: None,
            unset_value: setting
                .unset_value()
                .map(|unset_value| setting.kind().to_plain(&unset_value)),
            items: None,
            saved_suffixes: setting.kind().saved_suffixes(),
        }
    }

    /// A setting whose value the object reads and stores its own way, such as a switch shown the other way round from how
    /// it is stored.
    pub fn with_access<K: ValueKind>(
        setting: &'static Setting<K>,
        value: impl Fn() -> ValueAccess<O> + 'static,
    ) -> ObjectSetting<O, C> {
        ObjectSetting { value: Box::new(value), ..ObjectSetting::of(setting) }
    }

    /// The entry of one place of a list setting, counted from 0, reading and storing that place alone, such as one of a
    /// drum's knobs or a track's CC lanes.
    pub fn index<K: NumberList>(setting: &'static Setting<K>, place: usize) -> ObjectSetting<O, C> {
        ObjectSetting {
            id: setting.id().at(place),
            value: Box::new(move || index_value(setting, place)),
            ..ObjectSetting::of(setting)
        }
    }

    /// The entry, under a label of its own in place of its setting's, such as a knob's.
    pub fn labeled(self, label: &'static str) -> ObjectSetting<O, C> {
        ObjectSetting { label, ..self }
    }

    /// The entry, under a label worked out from the object where it stands.
    pub fn labeled_by(self, label: fn(&O, &C) -> &'static str) -> ObjectSetting<O, C> {
        ObjectSetting { label_by: Some(label), ..self }
    }

    /// The entry, shown only while the object says so.
    pub fn when(self, shows: fn(&O) -> bool) -> ObjectSetting<O, C> {
        ObjectSetting { visibility: Visibility::When(shows), ..self }
    }

    /// The entry, shown only while the object, where it stands, says so, such as a sound that means nothing on a drum
    /// track.
    pub fn when_in(self, shows: fn(&O, &C) -> bool) -> ObjectSetting<O, C> {
        ObjectSetting { visibility: Visibility::WhenIn(shows), ..self }
    }

    /// The entry standing a second time on the object's page, apart from its first and shown and locked by rules of its
    /// own, such as a channel shown fixed on a tab of its own.
    pub fn again(self) -> ObjectSetting<O, C> {
        ObjectSetting { id: self.id.again(), ..self }
    }

    /// The entry, its value shown in a format of its own in place of its setting's, such as a number standing for part
    /// of a word.
    pub fn formatted_as(self, format: Format) -> ObjectSetting<O, C> {
        ObjectSetting { format, ..self }
    }

    /// The entry, drawn as a cell of a line beside the other entries of its line.
    pub fn in_line(self, line: CellLine) -> ObjectSetting<O, C> {
        ObjectSetting { line: Some(line), ..self }
    }

    /// The entry, its format's measure beside its value worked out from the object where it stands, such as the hertz an
    /// LFO's Rate gives at its Speed, or the tempo a scene's percent comes to.
    pub fn measured(self, measure: Readout<O, C>) -> ObjectSetting<O, C> {
        ObjectSetting { measured: Some(measure), ..self }
    }

    /// The entry, its prompt or picker under a title of its own, such as an arpeggio's steps or a scene's Scale.
    pub fn titled(self, title: String) -> ObjectSetting<O, C> {
        ObjectSetting { title: Some(title), ..self }
    }

    /// The entry, the line under its field worked out from the object where it stands.
    pub fn remarked_by(self, remark: fn(&O, &C) -> String) -> ObjectSetting<O, C> {
        ObjectSetting { remark_by: Some(remark), ..self }
    }

    /// The entry, its prompt or picker under a title worked out from the object where it stands.
    pub fn titled_by(self, title: fn(&O, &C) -> String) -> ObjectSetting<O, C> {
        ObjectSetting { title_by: Some(title), ..self }
    }

    /// The entry, a title over the list of its choices worked out from the object where it stands.
    pub fn list_titled_by(self, title: fn(&O, &C) -> String) -> ObjectSetting<O, C> {
        ObjectSetting { list_title_by: Some(title), ..self }
    }

    /// The entry, a text under the list of its choices saying what the one the cursor is on is, by its key, or why it
    /// cannot be taken.
    pub fn footnoted_by(self, footnote: fn(&O, &C, &str) -> String) -> ObjectSetting<O, C> {
        ObjectSetting { footnote_by: Some(footnote), ..self }
    }

    /// The entry, the field of another of the object's settings beside its own on its line, where the object has one
    /// there as it stands.
    pub fn beside(self, second: fn(&O, &C) -> Option<SettingId>) -> ObjectSetting<O, C> {
        ObjectSetting { second_field_by: Some(second), ..self }
    }

    /// The entry, its picker laid out on pages of grouped choices.
    pub fn grouped(self, pages: fn() -> Vec<PickerPage>) -> ObjectSetting<O, C> {
        ObjectSetting { picker: PickerText { pages: Some(pages), ..self.picker }, ..self }
    }

    /// The entry, each choice of its picker shown with a text worked out from the object and the choice's key.
    pub fn detailed_by(self, details: fn(&O, &C, &str) -> String) -> ObjectSetting<O, C> {
        ObjectSetting { choice_details: Some(details), ..self }
    }

    /// The entry, its value shown as the object where it stands words it.
    pub fn shown_by(self, shown: fn(&O, &C) -> String) -> ObjectSetting<O, C> {
        ObjectSetting { shown_by: Some(shown), ..self }
    }

    /// The entry, refusing a value that cannot be stored where the object stands, saying why.
    pub fn refusing(self, refusal: Refusal<O, C>) -> ObjectSetting<O, C> {
        ObjectSetting { refusal: Some(refusal), ..self }
    }

    /// Why a value cannot be stored where the object stands; None where it can.
    pub fn refusal(&self, object: &O, context: &C, value: &PlainValue) -> Option<Refused> {
        self.refusal.and_then(|refusal| refusal(object, context, value))
    }

    /// The entry, its picker's first choice giving the setting back to where it comes from when left out.
    pub fn resetting(self, reset: ResetChoice) -> ObjectSetting<O, C> {
        ObjectSetting { picker: PickerText { reset: Some(reset), ..self.picker }, ..self }
    }

    /// The entry, each choice of its picker explained by what its set says the choice does, beside it.
    pub fn described_by<T: DescribedSet>(self) -> ObjectSetting<O, C> {
        let picker = PickerText { descriptions: Some(T::description_of), ..self.picker };
        ObjectSetting { picker, ..self }
    }

    /// The entry, its choice of no value showing by a word of its own, such as a shape's whole span.
    pub fn none_labeled(self, label: &'static str) -> ObjectSetting<O, C> {
        ObjectSetting { picker: PickerText { none_label: Some(label), ..self.picker }, ..self }
    }

    /// The entry, its picker saying what is wrong where there is nothing to pick.
    pub fn when_empty(self, empty: EmptyPicker) -> ObjectSetting<O, C> {
        ObjectSetting { picker: PickerText { empty: Some(empty), ..self.picker }, ..self }
    }

    /// The entry, its picker listing its choices by name, such as the set's scales.
    pub fn in_name_order(self) -> ObjectSetting<O, C> {
        ObjectSetting { picker: PickerText { order: PickerOrder::ByName, ..self.picker }, ..self }
    }

    /// The entry, offering choices that depend on where the object stands, such as the scales of its set.
    pub fn offering(self, choices: fn(&O, &C) -> Vec<LabeledChoice>) -> ObjectSetting<O, C> {
        ObjectSetting { offering: Some(choices), ..self }
    }

    /// The entry, offering choices around the key of the value the object holds.
    pub fn offering_around(self, choices: OfferedAround) -> ObjectSetting<O, C> {
        ObjectSetting { offering_around: Some(choices), ..self }
    }

    /// The entry, its numbers between bounds that depend on the object, such as an octave that may not pass the other
    /// end of its range.
    pub fn ranged(self, range: fn(&O, &C) -> RangeInclusive<i64>) -> ObjectSetting<O, C> {
        ObjectSetting { range: Some(range), ..self }
    }

    /// The entry, standing fixed under the text the object gives where it stands, such as a transposition on a drum
    /// track.
    pub fn locked(self, text: LockRule<O, C>) -> ObjectSetting<O, C> {
        ObjectSetting { locked: Some(text), ..self }
    }

    /// The entry, showing the text the object gives where it stands in place of a value it leaves out, such as a clip
    /// of several patterns playing each pattern's own direction.
    pub fn unset_label(self, text: UnsetText<O, C>) -> ObjectSetting<O, C> {
        ObjectSetting { unset_text: Some(text), ..self }
    }

    /// The entry, its typed text held to the limit the object gives where it stands.
    pub fn text_limited_by(self, limit: fn(&O, &C) -> TextLimit) -> ObjectSetting<O, C> {
        ObjectSetting { text_limit_by: Some(limit), ..self }
    }

    /// The entry, naming the choices that cannot be taken where the object stands, which a page draws dim and steps
    /// over.
    pub fn unavailable(self, choices: fn(&O, &C) -> Vec<PlainValue>) -> ObjectSetting<O, C> {
        ObjectSetting { unavailable: Some(choices), ..self }
    }

    /// The entry, naming an item of a section of the set, by the section's file word, so that an item of it dragged onto
    /// the object sets it.
    pub fn naming(self, section: &'static str) -> ObjectSetting<O, C> {
        ObjectSetting { items: Some(section), ..self }
    }

    /// The entry, refusing Bksp though it has a default, for a setting whose every value is a choice of its own.
    pub fn not_cleared(self) -> ObjectSetting<O, C> {
        ObjectSetting { can_clear: false, ..self }
    }

    /// The entry, the steps a person takes through its values one after another being one undo step.
    pub fn joining_steps(self) -> ObjectSetting<O, C> {
        ObjectSetting { joins_steps: true, ..self }
    }

    /// The entry, taking its value from above where the object leaves it out, such as a scene's scale from its song;
    /// asked again, from the next place above where every one before gives nothing.
    pub fn inherited_from(
        mut self,
        source: InheritedFrom,
        value: fn(&O, &C) -> PlainValue,
    ) -> ObjectSetting<O, C> {
        self.inherited.push(InheritedValue::Of(source, value));
        self
    }

    /// The entry, taking its value from another row of the page where the object leaves it out and stands under one, by
    /// that row's label.
    pub fn inherited_from_row(mut self, value: ValueOfRow<O, C>) -> ObjectSetting<O, C> {
        self.inherited.push(InheritedValue::OfRow(value));
        self
    }

    /// The entry, one item's of several, its labels filled with the item's number, counted from 1.
    pub fn numbered(self, number: usize) -> ObjectSetting<O, C> {
        ObjectSetting { number: Some(number), ..self }
    }

    /// The entry of one of several parts the object holds of one setting, such as each part of a sound's type: named
    /// apart from the others by the part's number, counted from 1.
    pub fn for_part(self, number: usize) -> ObjectSetting<O, C> {
        ObjectSetting { id: self.id.at(number), ..self.numbered(number) }
    }

    /// The entry, playing a value the object works out where it stands when it leaves the setting out, such as a switch
    /// whose default depends on the object's mode or on what holds it.
    pub fn defaulting_by(self, default: fn(&O, &C) -> PlainValue) -> ObjectSetting<O, C> {
        ObjectSetting { default_by: Some(default), ..self }
    }
}

impl<O, C> ObjectSetting<O, C> {
    /// The setting's id where the entry stands, by which a tab places it.
    pub fn id(&self) -> SettingId {
        self.id
    }

    /// The setting's file key, by which a write finds it, since rows of several items can share one label.
    pub fn file_key(&self) -> &'static str {
        self.name
    }

    /// Each word the object's data saves the setting's value under, in order.
    fn saved_words(&self) -> impl Iterator<Item = String> + '_ {
        self.saved_suffixes.iter().map(|suffix| format!("{}{suffix}", self.name))
    }

    /// The value as the store holds it, from an object's data: the data under the setting's word, or, for a value saved
    /// under several words, the list of their data in order; None where the data leaves the setting out.
    fn gathered(&self, data: &Data) -> Option<Data> {
        let value = data.get(self.name).filter(|value| !value.is_null())?;
        if self.saved_suffixes.len() == 1 {
            return Some(value.clone());
        }
        let part = |word: String| data.get(&word).cloned().unwrap_or(Data::Null);
        Some(Data::List(self.saved_words().map(part).collect()))
    }

    /// The pairs of word and data an object's data saves a value the store holds under: the value under the setting's
    /// word, or each of a list's items under its own word.
    fn saved(&self, stored: Data) -> Vec<(Data, Data)> {
        if self.saved_suffixes.len() == 1 {
            return vec![(Data::text(self.name), stored)];
        }
        let words = self.saved_words().map(Data::Text);
        words.zip(stored.items().iter().cloned()).collect()
    }

    /// How a page draws the setting's field.
    #[cfg(any(test, feature = "testing"))]
    pub fn control(&self) -> ControlKind {
        self.control
    }

    /// The setting's full label on its page.
    #[cfg(any(test, feature = "testing"))]
    pub fn label(&self) -> &'static str {
        self.label
    }

    /// Whether the setting names an item of a section of the set, by the section's file word.
    pub fn is_naming(&self, section: &str) -> bool {
        self.items == Some(section)
    }

    /// The setting's value, read and stored through the object.
    pub fn value(&self) -> ValueAccess<O> {
        (self.value)()
    }

    /// Whether the setting's row shows for the object as it is, where it stands.
    pub fn is_visible(&self, object: &O, context: &C) -> bool {
        self.visibility.is_visible(object, context)
    }

    /// Whether the setting's row shows whatever the object's settings are and wherever the object is.
    pub fn is_always_visible(&self) -> bool {
        self.visibility.is_always()
    }

    /// What a text typed into the row's box may hold: the limit the object gives where it stands, else its control's.
    pub(crate) fn text_limit(&self, object: &O, context: &C) -> TextLimit {
        self.text_limit_by
            .map_or_else(|| TextLimit::from_control(self.control), |limit| limit(object, context))
    }

    /// The values the setting allows where the object stands: its own choices or range where the object works them
    /// out, else those its kind offers.
    pub fn allowed(&self) -> AllowedValues<O, C> {
        match (self.offering, self.range) {
            (Some(choices), _) => AllowedValues::OneOf(choices),
            (None, Some(range)) => AllowedValues::Range(range),
            (None, None) => (self.offered)().into(),
        }
    }
}

/// A setting's value, read and stored through the object's store, the value the object holds being the one it plays
/// where the setting is optional.
fn key_value<O: HasSettings, K: ValueKind>(
    setting: &'static Setting<K>,
    set: impl Fn(&mut O, Option<K::Value>) -> Result<(), ValueError> + 'static,
) -> ValueAccess<O> {
    let own = move |object: &O| plain_of(setting, object.own(setting));
    let effective = move |object: &O| match setting.is_optional() {
        true => plain_of(setting, object.own(setting)),
        false => setting.kind().to_plain(&object.get(setting)),
    };
    let store = move |object: &mut O, plain: &PlainValue| set(object, typed_value(setting, plain)?);
    let kind = *setting.kind();
    let reading = move |text: &str| kind.typed(text).map(|value| kind.to_plain(&value));
    ValueAccess::plain(own, store, effective).read_typed_by(reading)
}

/// One place of a list setting's value, read and stored through the object's store: storing it keeps the list's other
/// places, and nothing puts the place back to its default.
fn index_value<O: HasSettings, K: NumberList>(
    setting: &'static Setting<K>,
    place: usize,
) -> ValueAccess<O> {
    let kind = setting.kind();
    let own = move |object: &O| object.own(setting).map(|list| kind.number_at(&list, place));
    let effective = move |object: &O| kind.number_at(&object.get(setting), place);
    let store = move |object: &mut O, value: Option<Option<i64>>| {
        let mut list = object.get(setting);
        let unset = || kind.number_at(&setting.default_value(), place);
        kind.put_number(&mut list, place, value.flatten().or_else(unset));
        object.set(setting, Some(list))
    };
    ValueAccess::of(own, store, effective)
}

fn plain_of<K: ValueKind>(setting: &Setting<K>, value: Option<K::Value>) -> PlainValue {
    value.map_or(PlainValue::Nothing, |value| setting.kind().to_plain(&value))
}

/// The typed value a plain value stands for, None for nothing; refused where it is of another kind.
fn typed_value<K: ValueKind>(
    setting: &Setting<K>,
    plain: &PlainValue,
) -> Result<Option<K::Value>, ValueError> {
    if *plain == PlainValue::Nothing {
        return Ok(None);
    }
    setting.kind().value_of(plain).map(Some).ok_or_else(ValueError::wrong_kind)
}

/// A setting's value as the data writes it, where the object holds one the setting takes; left out where it is what plays
/// with the setting left out, unless the setting is optional and plays nothing of its own when left out.
fn written_value<K: ValueKind>(settings: &Settings, setting: &Setting<K>) -> Option<Data> {
    let held = settings.held(setting.name())?;
    let own = setting.taken(held).ok()?;
    (setting.is_optional() || own != settings.default_value(setting)).then(|| held.clone())
}

/// A column a tab places: what it is under, and the settings it shows, top to bottom.
pub type PlacedColumn = (ColumnHeading, Vec<SettingId>);

/// A page's tab as its settings are placed: its name, the sentence that tells a person what the tab is for, where it has
/// one, the settings it shows above its columns, its column groups, each a row of columns side by side and each after the
/// first starting a new row under the one before, and its remarks, the lines under them.
#[derive(Clone)]
pub struct SettingsTab {
    pub name: TabName,
    pub info: Option<&'static str>,
    pub top: Vec<SettingId>,
    pub column_groups: Vec<Vec<PlacedColumn>>,
    pub remarks: &'static [&'static str],
}

impl SettingsTab {
    /// A tab of one column group, each column under a heading of its own, with nothing above it and no remarks.
    pub fn new(name: TabName, columns: Vec<(&'static str, Vec<SettingId>)>) -> SettingsTab {
        let placed = |(heading, settings): (&'static str, _)| {
            (ColumnHeading::Own(heading.to_string()), settings)
        };
        let column_groups = vec![columns.into_iter().map(placed).collect()];
        SettingsTab { name, info: None, top: Vec::new(), column_groups, remarks: &[] }
    }

    /// The tab with the sentence that tells a person what it is for.
    pub fn with_info(self, info: &'static str) -> SettingsTab {
        SettingsTab { info: Some(info), ..self }
    }

    /// A tab of one column under the heading of the place that shows the object.
    pub fn of_place(name: TabName, settings: Vec<SettingId>) -> SettingsTab {
        let column_groups = vec![vec![(ColumnHeading::OfPlace, settings)]];
        SettingsTab { column_groups, ..SettingsTab::new(name, Vec::new()) }
    }

    /// Every column of the tab, its column groups one after another.
    pub fn columns(&self) -> impl Iterator<Item = &PlacedColumn> {
        self.column_groups.iter().flatten()
    }

    /// Every column of the tab, its column groups one after another, to change.
    pub fn columns_mut(&mut self) -> impl Iterator<Item = &mut PlacedColumn> {
        self.column_groups.iter_mut().flatten()
    }
}

/// An object's entries in its file's order, the tabs its page places them on, and the headings of its columns worked
/// out from the object, each by the column's own heading, such as the Guitar's first column named by its mode.
pub struct ObjectLayout<O, C = ()> {
    entries: Vec<ObjectSetting<O, C>>,
    tabs: Vec<SettingsTab>,
    headings_by: Vec<(&'static str, HeadingBy<O, C>)>,
}

impl<O: HasSettings, C> ObjectLayout<O, C> {
    /// One tab of one column, its entries in the file's order, under the heading of the place that shows the object.
    pub fn column(name: TabName, entries: Vec<ObjectSetting<O, C>>) -> ObjectLayout<O, C> {
        let tab = SettingsTab::of_place(name, entries.iter().map(|entry| entry.id).collect());
        ObjectLayout::filed(entries).with_tab(tab)
    }

    /// One tab of columns side by side, each under its heading, the file writing them column after column.
    pub fn columns(name: TabName, columns: Vec<ObjectSettingColumn<O, C>>) -> ObjectLayout<O, C> {
        let mut layout = ObjectLayout::filed(Vec::new());
        let mut tab_placements = Vec::new();
        for (heading, entries) in columns {
            tab_placements.push((heading, entries.iter().map(|entry| entry.id).collect()));
            layout.entries.extend(entries);
        }
        layout.tab(name, tab_placements)
    }

    /// The entries in the file's order, placed on no tab yet, for an object whose page shows them in another order.
    pub fn filed(entries: Vec<ObjectSetting<O, C>>) -> ObjectLayout<O, C> {
        ObjectLayout { entries, tabs: Vec::new(), headings_by: Vec::new() }
    }

    /// The layout with a tab more, its columns of settings each under its heading.
    pub fn tab(
        self,
        name: TabName,
        columns: Vec<(&'static str, Vec<SettingId>)>,
    ) -> ObjectLayout<O, C> {
        self.with_tab(SettingsTab::new(name, columns))
    }

    /// The layout with the column under a heading of its own showing, in its place, the heading worked out from the
    /// object.
    pub fn with_heading_by(
        mut self,
        heading: &'static str,
        by: HeadingBy<O, C>,
    ) -> ObjectLayout<O, C> {
        self.headings_by.push((heading, by));
        self
    }

    /// The layout with a tab more, placed as another object's same tab is, such as the loudness a scene and a clip
    /// share.
    pub fn with_tab(mut self, tab: SettingsTab) -> ObjectLayout<O, C> {
        self.tabs.push(tab);
        self
    }

    /// The object's settings read from its data, each as its words in the data save it; a value its setting does not
    /// take takes the setting's nearest value, such as a number past its range its range's end, or is left out to play
    /// its start.
    pub fn settings_of(&self, data: &Data) -> Settings {
        let mut taken = Vec::new();
        for entry in self.filed_entries() {
            let Some(value) = entry.gathered(data) else {
                continue;
            };
            let used = match (entry.taken)(&value) {
                Ok(()) => Some(value),
                Err(refused) => refused.nearest,
            };
            taken.extend(used.map(|used| (entry.name, used)));
        }
        Settings::read(&Data::map_of(taken), self.filed_entries().map(|entry| entry.name))
    }

    /// Whether the object's data saves one of its settings under a word, such as a time setting's unit under its word
    /// with the unit's suffix.
    pub fn saves_under(&self, word: &str) -> bool {
        self.filed_entries().any(|entry| entry.saved_words().any(|saved| saved == word))
    }

    /// Each entry that reads and writes its setting in the file: the first of the entries sharing its word, such as the
    /// places of one list.
    fn filed_entries(&self) -> impl Iterator<Item = &ObjectSetting<O, C>> {
        let first = |(at, entry): &(usize, &ObjectSetting<O, C>)| {
            self.entries[..*at].iter().all(|earlier| earlier.name != entry.name)
        };
        self.entries.iter().enumerate().filter(first).map(|(_, entry)| entry)
    }

    /// The object's settings as its data saves them, each under its words, in the file's order: each set to other than
    /// its start, an optional one whenever set.
    pub fn written(&self, settings: &Settings) -> Vec<(Data, Data)> {
        let written = |entry: &ObjectSetting<O, C>| Some(entry.saved((entry.written)(settings)?));
        self.filed_entries().filter_map(written).flatten().collect()
    }

    /// Its settings' words in the file, in its file's order.
    pub fn names(&self) -> Vec<&'static str> {
        self.filed_entries().map(|entry| entry.name).collect()
    }

    /// Each tab's name, and its columns of the settings it shows.
    pub fn tab_placements(&self) -> Vec<SettingsTab> {
        self.tabs.clone()
    }

    /// Every entry, in the file's order.
    pub fn into_settings(self) -> Vec<ObjectSetting<O, C>> {
        self.entries
    }

    /// The entry of a setting, wherever its page places it.
    pub fn setting(&self, id: SettingId) -> Option<&ObjectSetting<O, C>> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    /// The entry of a setting, wherever its page places it, taken from the layout.
    pub fn into_setting(self, id: SettingId) -> Option<ObjectSetting<O, C>> {
        self.entries.into_iter().find(|entry| entry.id == id)
    }

    /// The page's tabs, each column's entries in the order the tab places its settings, the settings above its columns a
    /// column group of their own first, on a line of their own, its first group of columns starting a row under them;
    /// each entry moves to the one place its page puts it.
    pub(crate) fn into_tabs(self) -> Vec<Tab<O, C>> {
        let mut entries: Vec<Option<ObjectSetting<O, C>>> =
            self.entries.into_iter().map(Some).collect();
        let mut tabs = Vec::new();
        for place in &self.tabs {
            let mut column_groups = Vec::new();
            let has_top = !place.top.is_empty();
            if has_top {
                let groups = vec![take_placed(&mut entries, &place.top)];
                let columns = vec![Column { heading: None, heading_by: None, groups }];
                column_groups.push(ColumnGroup { columns, is_row_start: false });
            }
            for (at, placed) in place.column_groups.iter().enumerate() {
                let columns = placed.iter().map(|(heading, ids)| Column {
                    heading: Some(heading.clone()),
                    heading_by: heading_by(&self.headings_by, heading),
                    groups: vec![take_placed(&mut entries, ids)],
                });
                column_groups.push(ColumnGroup {
                    columns: columns.collect(),
                    is_row_start: at > 0 || has_top,
                });
            }
            tabs.push(Tab { column_groups });
        }
        tabs
    }
}

/// The heading worked out from the object that a column under a heading of its own shows in its place, where the
/// layout gives one.
fn heading_by<O, C>(
    headings_by: &[(&'static str, HeadingBy<O, C>)],
    heading: &ColumnHeading,
) -> Option<HeadingBy<O, C>> {
    let is_its = |(own, _): &&(&'static str, HeadingBy<O, C>)| {
        *heading == ColumnHeading::Own((*own).to_string())
    };
    headings_by.iter().find(is_its).map(|(_, by)| *by)
}

/// The entries a column places, taken from those not yet placed, in the column's order.
fn take_placed<O, C>(
    entries: &mut [Option<ObjectSetting<O, C>>],
    ids: &[SettingId],
) -> Vec<ObjectSetting<O, C>> {
    let mut take = |id: &SettingId| {
        let found =
            entries.iter_mut().find(|entry| entry.as_ref().is_some_and(|entry| entry.id == *id));
        found.and_then(Option::take)
    };
    ids.iter().filter_map(&mut take).collect()
}

impl<O: HasLayout<C>, C> ObjectLayout<O, C> {
    /// The object read from its data, standing on the values other data gives, such as its engine's part config's; nothing
    /// for none.
    pub(crate) fn read(&self, data: &Data, starts: &Data) -> O {
        O::of(self.settings_of(data).over(self.settings_of(starts)))
    }

    /// The object's data: its heading, then its settings in the file's order.
    pub(crate) fn data_of(&self, object: &O) -> Data {
        let heading = O::heading().into_iter().map(|(word, value)| (Data::text(word), value));
        Data::Map(heading.chain(self.written(object.settings())).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editing::edited::{SavedObject, SavedObjectAccess};
    use crate::editing::facts::ResolvedRow;
    use crate::editing::kinds::flag::FlagKind;
    use crate::editing::kinds::optional_list::OptionalListKind;
    use crate::editing::kinds::whole::WholeKind;
    use crate::editing::kinds::whole_list::WholeListKind;

    const LEVEL_START: i64 = 5;
    /// The heading of a made-up panel's column.
    const PANEL_HEADING: &str = "Panel heading";
    /// The heading the made-up panel's column shows while it is on.
    const ON_HEADING: &str = "Panel on";
    const LEVEL_HIGHEST: i64 = 10;
    const PANEL_LABEL: &str = "Panel";
    const PANEL_TAB: TabName = TabName::new(PANEL_NAME, PANEL_LABEL);
    const LEVEL_LABEL: &str = "Level";
    const ON_LABEL: &str = "On";
    const DEPTH_LABEL: &str = "Depth";
    const REFUSED_LEVEL: &str = "the level is out";
    const FROM_ABOVE: i64 = 7;
    const LEVELS_OFFERED: [i64; 2] = [1, 2];

    /// The made-up objects' words in their data.
    mod test_names {
        pub(super) const LEVEL_NAME: &str = "level";
        pub(super) const ON_NAME: &str = "on";
        pub(super) const DEPTH_NAME: &str = "depth";
        pub(super) const PANEL_NAME: &str = "panel";
    }
    use test_names::{DEPTH_NAME, LEVEL_NAME, ON_NAME, PANEL_NAME};

    static LEVEL: Setting<WholeKind> =
        Setting::new(LEVEL_NAME, LEVEL_LABEL, WholeKind::between(0, LEVEL_HIGHEST))
            .defaulting_to(LEVEL_START)
            .error_text(REFUSED_LEVEL);
    static ON: Setting<FlagKind> = Setting::new(ON_NAME, ON_LABEL, FlagKind);
    static DEPTH: Setting<WholeKind> =
        Setting::optional(DEPTH_NAME, DEPTH_LABEL, WholeKind::between(0, LEVEL_HIGHEST));

    /// A made-up object with a level, a switch, and a depth that plays nothing when left out, shown only while it is
    /// on; it writes its depth first and shows it last.
    #[derive(Clone)]
    struct LevelAndDepthPanel {
        settings: Settings,
    }

    impl LevelAndDepthPanel {
        fn is_on(&self) -> bool {
            self.get(&ON)
        }
    }

    impl HasSettings for LevelAndDepthPanel {
        fn settings(&self) -> &Settings {
            &self.settings
        }

        fn settings_mut(&mut self) -> &mut Settings {
            &mut self.settings
        }
    }

    impl HasLayout for LevelAndDepthPanel {
        fn of(settings: Settings) -> LevelAndDepthPanel {
            LevelAndDepthPanel { settings }
        }

        fn layout() -> ObjectLayout<LevelAndDepthPanel> {
            let depth = ObjectSetting::of(&DEPTH).when(LevelAndDepthPanel::is_on);
            ObjectLayout::filed(vec![depth, ObjectSetting::of(&LEVEL), ObjectSetting::of(&ON)])
                .tab(PANEL_TAB, vec![(PANEL_HEADING, vec![LEVEL.id(), ON.id(), DEPTH.id()])])
                .with_heading_by(PANEL_HEADING, LevelAndDepthPanel::heading_shown)
        }
    }

    impl LevelAndDepthPanel {
        /// The heading its column shows: its own while on.
        fn heading_shown(&self, _: &()) -> &'static str {
            if self.is_on() {
                ON_HEADING
            } else {
                PANEL_HEADING
            }
        }
    }

    /// Where a made-up panel stands: the depth above it, and the levels it may choose.
    struct Around {
        depth: i64,
        levels: Vec<i64>,
    }

    /// The same made-up panel, standing somewhere.
    #[derive(Clone)]
    struct PlacedPanel {
        settings: Settings,
    }

    impl HasSettings for PlacedPanel {
        fn settings(&self) -> &Settings {
            &self.settings
        }

        fn settings_mut(&mut self) -> &mut Settings {
            &mut self.settings
        }
    }

    impl HasLayout<Around> for PlacedPanel {
        fn of(settings: Settings) -> PlacedPanel {
            PlacedPanel { settings }
        }

        fn layout() -> ObjectLayout<PlacedPanel, Around> {
            let level = ObjectSetting::of(&LEVEL).offering(|_, around: &Around| {
                let choice =
                    |level: &i64| LabeledChoice::of(PlainValue::Whole(*level), level.to_string());
                around.levels.iter().map(choice).collect()
            });
            let depth = ObjectSetting::of(&DEPTH)
                .inherited_from(InheritedFrom::Song, |_, around: &Around| {
                    PlainValue::Whole(around.depth)
                });
            ObjectLayout::column(PANEL_TAB, vec![level, depth])
        }
    }

    fn panel_of(pairs: Vec<(&str, Data)>) -> LevelAndDepthPanel {
        LevelAndDepthPanel::from_data(&Data::map_of(pairs))
    }

    fn labels_shown(data: &Data) -> Vec<&'static str> {
        let columns = (SavedObjectAccess::of::<LevelAndDepthPanel>().columns)(data, &Data::Null);
        columns.into_iter().flat_map(|column| column.rows).map(|row| row.facts.label).collect()
    }

    #[test]
    fn a_column_shows_the_heading_its_object_works_out_where_it_is() {
        let heading = |pairs: Vec<(&str, Data)>| {
            let data = Data::map_of(pairs);
            let columns =
                (SavedObjectAccess::of::<LevelAndDepthPanel>().columns)(&data, &Data::Null);
            columns.into_iter().next().and_then(|column| column.heading)
        };
        let own = |text: &str| Some(ColumnHeading::Own(text.to_string()));
        assert_eq!(heading(Vec::new()), own(PANEL_HEADING));
        assert_eq!(heading(vec![(ON_NAME, Data::Bool(true))]), own(ON_HEADING));
    }

    #[test]
    fn a_setting_left_out_plays_its_start_and_is_not_written() {
        let panel = panel_of(Vec::new());
        assert_eq!(panel.get(&LEVEL), LEVEL_START);
        assert!(!panel.get(&ON));
        assert_eq!(panel.own(&DEPTH), None);
        assert_eq!(panel.to_data(), Data::map_of(Vec::new()));
    }

    #[test]
    fn a_setting_set_is_written_and_one_set_back_to_its_start_is_left_out() {
        let mut panel = panel_of(Vec::new());
        let louder = LEVEL_START + 1;
        assert!(panel.set(&LEVEL, Some(louder)).is_ok());
        assert_eq!(panel.to_data(), Data::map_of(vec![(LEVEL.name(), Data::whole(louder))]));
        assert!(panel.set(&LEVEL, Some(LEVEL_START)).is_ok());
        assert_eq!(panel.to_data(), Data::map_of(Vec::new()));
    }

    #[test]
    fn an_optional_setting_is_written_whenever_set_even_at_zero() {
        let mut panel = panel_of(Vec::new());
        assert!(panel.set(&DEPTH, Some(0)).is_ok());
        assert_eq!(panel.to_data(), Data::map_of(vec![(DEPTH.name(), Data::whole(0))]));
    }

    #[test]
    fn settings_are_written_in_the_files_order_and_shown_in_the_tabs() {
        let mut panel = panel_of(vec![(ON.name(), Data::Bool(true))]);
        assert!(panel.set(&LEVEL, Some(LEVEL_HIGHEST)).is_ok());
        assert!(panel.set(&DEPTH, Some(1)).is_ok());
        let written: Vec<Data> =
            panel.to_data().pairs().iter().map(|(name, _)| name.clone()).collect();
        let names = [DEPTH.name(), LEVEL.name(), ON.name()].map(Data::text);
        assert_eq!(written, names);
        assert_eq!(labels_shown(&panel.to_data()), [LEVEL_LABEL, ON_LABEL, DEPTH_LABEL]);
    }

    #[test]
    fn a_value_set_past_its_keys_limits_is_refused_in_its_text_and_the_object_keeps_its_value() {
        let mut panel = panel_of(Vec::new());
        let refused = panel.set(&LEVEL, Some(LEVEL_HIGHEST + 1)).err();
        assert_eq!(refused.map(ValueError::into_message).as_deref(), Some(REFUSED_LEVEL));
        assert_eq!(panel.get(&LEVEL), LEVEL_START);
    }

    #[test]
    fn data_of_another_kind_plays_the_start_and_a_number_past_its_range_takes_its_end() {
        let wrong_kind = panel_of(vec![(LEVEL.name(), Data::text(LEVEL_LABEL))]);
        assert_eq!(wrong_kind.get(&LEVEL), LEVEL_START);
        assert_eq!(wrong_kind.to_data(), Data::map_of(Vec::new()));
        let too_high = panel_of(vec![(LEVEL.name(), Data::whole(LEVEL_HIGHEST + 1))]);
        assert_eq!(too_high.get(&LEVEL), LEVEL_HIGHEST);
    }

    #[test]
    fn a_row_shown_by_its_objects_state_shows_only_in_that_state() {
        let off = Data::map_of(Vec::new());
        assert_eq!(labels_shown(&off), [LEVEL_LABEL, ON_LABEL]);
        let on = Data::map_of(vec![(ON.name(), Data::Bool(true))]);
        assert_eq!(labels_shown(&on), [LEVEL_LABEL, ON_LABEL, DEPTH_LABEL]);
    }

    #[test]
    fn a_measured_rows_measure_is_worked_out_from_its_object() {
        let entry = ObjectSetting::<LevelAndDepthPanel>::of(&LEVEL)
            .measured(|panel, _| (panel.get(&LEVEL) * LEVEL_HIGHEST) as f64);
        let panel = panel_of(vec![(LEVEL.name(), Data::whole(LEVEL_HIGHEST))]);
        let measure = entry.measured.map(|measure| measure(&panel, &()));
        assert_eq!(measure, Some((LEVEL_HIGHEST * LEVEL_HIGHEST) as f64));
    }

    #[test]
    fn a_row_defaulting_by_its_object_plays_what_the_object_works_out_until_it_is_set() {
        let depth = ObjectSetting::<LevelAndDepthPanel>::of(&DEPTH)
            .defaulting_by(|panel, _| PlainValue::Whole(panel.get(&LEVEL)));
        let mut panel = panel_of(vec![(LEVEL.name(), Data::whole(LEVEL_HIGHEST))]);
        let resolved = |panel: &LevelAndDepthPanel| ResolvedRow::of(&depth, panel, &(), panel);
        assert_eq!(resolved(&panel).default, Some(PlainValue::Whole(LEVEL_HIGHEST)));
        assert_eq!(
            resolved(&panel).effective,
            PlainValue::Whole(LEVEL_HIGHEST),
            "it shows what it plays"
        );
        assert!(depth.value().store(&mut panel, &PlainValue::Whole(1)).is_ok());
        assert_eq!(resolved(&panel).effective, PlainValue::Whole(1));
        assert_eq!(resolved(&panel).default, Some(PlainValue::Whole(LEVEL_HIGHEST)));
    }

    #[test]
    fn a_prompted_rows_prompt_carries_its_title_and_a_row_not_prompted_has_none() {
        let level = ObjectSetting::<LevelAndDepthPanel>::of(&LEVEL);
        assert_eq!(level.title, None);
        let prompted = level.titled(PANEL_LABEL.to_string());
        assert_eq!(prompted.title.as_deref(), Some(PANEL_LABEL));
    }

    #[test]
    fn a_place_of_a_list_stores_that_place_alone_under_its_own_label_and_refuses_past_its_limits() {
        const COUNT: usize = 3;
        static LEVELS: Setting<WholeListKind> =
            Setting::new(LEVEL_NAME, LEVEL_LABEL, WholeListKind::of(COUNT, 0, LEVEL_HIGHEST))
                .defaulting_to(&[LEVEL_START; COUNT]);
        let second = ObjectSetting::<LevelAndDepthPanel>::index(&LEVELS, 1).labeled(DEPTH_LABEL);
        assert_eq!(second.label, DEPTH_LABEL);
        let (value, mut panel) = (second.value(), panel_of(Vec::new()));
        assert!(value.store(&mut panel, &PlainValue::Whole(LEVEL_HIGHEST)).is_ok());
        assert_eq!(panel.get(&LEVELS), [LEVEL_START, LEVEL_HIGHEST, LEVEL_START]);
        assert!(value.store(&mut panel, &PlainValue::Whole(LEVEL_HIGHEST + 1)).is_err());
        assert!(value.store(&mut panel, &PlainValue::Nothing).is_ok());
        assert_eq!(panel.get(&LEVELS), [LEVEL_START; COUNT]);
    }

    #[test]
    fn a_place_of_a_slot_list_stores_that_slot_alone_and_clearing_it_leaves_it_blank() {
        const COUNT: usize = 3;
        static SLOTS: Setting<OptionalListKind<WholeKind>> = Setting::new(
            LEVEL_NAME,
            LEVEL_LABEL,
            OptionalListKind::counted(WholeKind::between(0, LEVEL_HIGHEST), (COUNT, COUNT)),
        );
        let second = ObjectSetting::<LevelAndDepthPanel>::index(&SLOTS, 1).value();
        let mut panel = panel_of(Vec::new());
        assert!(second.store(&mut panel, &PlainValue::Whole(LEVEL_HIGHEST)).is_ok());
        assert_eq!(panel.get(&SLOTS), [None, Some(LEVEL_HIGHEST), None]);
        assert!(second.store(&mut panel, &PlainValue::Whole(LEVEL_HIGHEST + 1)).is_err());
        assert!(second.store(&mut panel, &PlainValue::Nothing).is_ok());
        assert_eq!(panel.get(&SLOTS), [None; COUNT]);
    }

    #[test]
    fn a_rows_choices_and_value_from_above_come_from_where_its_object_stands() {
        let around = Around { depth: FROM_ABOVE, levels: LEVELS_OFFERED.to_vec() };
        let panel = PlacedPanel { settings: Settings::default() };
        let level = PlacedPanel::layout().into_setting(LEVEL.id()).expect("a Level row");
        assert_eq!(level.allowed().choices(&panel, &around).len(), around.levels.len());
        let depth = PlacedPanel::layout().into_setting(DEPTH.id()).expect("a Depth row");
        let inherited = depth.inherited.first().and_then(|above| above.value_for(&panel, &around));
        assert_eq!(inherited, Some((InheritedFrom::Song, PlainValue::Whole(FROM_ABOVE))));
    }

    #[test]
    fn where_its_object_stands_shows_a_row_locks_it_and_puts_its_choices_out_of_reach() {
        let resolved = |entry: ObjectSetting<PlacedPanel, Around>, around: &Around| {
            let panel = PlacedPanel { settings: Settings::default() };
            ResolvedRow::of(&entry, &panel, around, &panel)
        };
        let depth = || ObjectSetting::of(&DEPTH).when_in(|_, around: &Around| around.depth > 0);
        let level = || {
            ObjectSetting::of(&LEVEL)
                .locked(|_, around: &Around| (around.depth == FROM_ABOVE).then_some(PANEL_LABEL))
                .unavailable(|_, around: &Around| {
                    around.levels.iter().map(|level| PlainValue::Whole(*level)).collect()
                })
                .not_cleared()
        };
        let shallow = Around { depth: 0, levels: Vec::new() };
        assert!(!resolved(depth(), &shallow).is_visible);
        let free = resolved(level(), &shallow);
        assert_eq!((free.locked, free.unavailable.len(), free.can_clear), (None, 0, false));
        let deep = Around { depth: FROM_ABOVE, levels: LEVELS_OFFERED.to_vec() };
        assert!(resolved(depth(), &deep).is_visible);
        let locked = resolved(level(), &deep);
        assert_eq!(locked.locked, Some(PANEL_LABEL));
        assert_eq!(locked.unavailable, LEVELS_OFFERED.map(PlainValue::Whole));
        assert!(ObjectSetting::<PlacedPanel, Around>::of(&LEVEL).can_clear);
    }

    #[test]
    fn a_value_stored_through_a_row_is_checked_by_its_key() {
        let editor = SavedObjectAccess::of::<LevelAndDepthPanel>();
        let data = Data::map_of(Vec::new());
        let columns = (editor.columns)(&data, &Data::Null);
        let level = columns.into_iter().flat_map(|column| column.rows).next();
        let level = level.map(|row| row.key).expect("a Level row first");
        assert!((editor.store)(&data, &Data::Null, level, &PlainValue::Whole(LEVEL_HIGHEST + 1))
            .is_err());
        let stored = (editor.store)(&data, &Data::Null, level, &PlainValue::Whole(LEVEL_HIGHEST));
        let written = Data::map_of(vec![(LEVEL.name(), Data::whole(LEVEL_HIGHEST))]);
        assert_eq!(stored.ok(), Some(written));
    }
}
