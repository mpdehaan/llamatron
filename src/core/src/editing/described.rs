// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An object that lists its settings' keys once, in its page's and its file's order: reading it from data, writing it
//! back and its page's rows all come from that one list, written here once for every such object.

use crate::data::Data;
use crate::editing::band::Band;
use crate::editing::column::Column;
use crate::editing::key::Key;
use crate::editing::kind::Kind;
use crate::editing::plain::Plain;
use crate::editing::refusal::Refusal;
use crate::editing::row::{Line, Row};
use crate::editing::settings::Settings;
use crate::editing::shown::Shown;
use crate::editing::tab::Tab;
use crate::editing::value::Value;

pub trait Described: Clone + 'static {
    fn settings(&self) -> &Settings;

    fn settings_mut(&mut self) -> &mut Settings;

    /// The object set to these settings.
    fn of(settings: Settings) -> Self;

    /// Its settings' keys, in its page's and its file's order.
    fn layout() -> Layout<Self>;

    /// What its data starts with that is no setting, such as a part's type.
    fn heading() -> Vec<(&'static str, Data)> {
        Vec::new()
    }

    /// Its settings' words in the file, in its layout's order.
    fn names() -> Vec<&'static str> {
        Self::layout().entries().map(|entry| entry.name).collect()
    }

    fn get<K: Kind>(&self, key: &Key<K>) -> K::Value {
        self.settings().get(key)
    }

    /// Stores a value the key takes, None taking the setting out; otherwise the key's refusal.
    fn set<K: Kind>(&mut self, key: &Key<K>, value: Option<K::Value>) -> Result<(), Refusal> {
        self.settings_mut().set(key, value)
    }
}

type BuildRow<O> = Box<dyn Fn() -> Row<O, ()>>;
type Written = Box<dyn Fn(&Settings) -> Option<Data>>;

/// Where a setting's key stands on its object, with what depends on the object.
pub struct Entry<O> {
    name: &'static str,
    row: BuildRow<O>,
    written: Written,
}

impl<O: Described> Entry<O> {
    pub fn of<K: Kind>(key: &'static Key<K>) -> Entry<O> {
        Entry::through(key, |object: &mut O, value| object.set(key, value))
    }

    /// A key whose value is stored through a method of the object that does more than store it.
    pub fn through<K: Kind>(
        key: &'static Key<K>,
        set: impl Fn(&mut O, Option<K::Value>) -> Result<(), Refusal> + Clone + 'static,
    ) -> Entry<O> {
        let row = move || key_row(key, set.clone());
        let written = move |settings: &Settings| written_value(settings, key);
        Entry { name: key.name(), row: Box::new(row), written: Box::new(written) }
    }

    /// The entry, shown only while the object says so.
    pub fn when(self, shows: fn(&O) -> bool) -> Entry<O> {
        let Entry { name, row, written } = self;
        let shown_row = move || Row { shown: Shown::when(shows), ..row() };
        Entry { name, row: Box::new(shown_row), written }
    }

    /// The entry, drawn as a cell of a line beside the other entries of its line.
    pub fn in_line(self, line: Line) -> Entry<O> {
        let Entry { name, row, written } = self;
        let lined_row = move || Row { line: Some(line), ..row() };
        Entry { name, row: Box::new(lined_row), written }
    }
}

/// A key's row: its labels, its value read and stored through the object's store, what its kind allows, and how it
/// is drawn.
fn key_row<O: Described, K: Kind>(
    key: &'static Key<K>,
    set: impl Fn(&mut O, Option<K::Value>) -> Result<(), Refusal> + 'static,
) -> Row<O, ()> {
    let own = move |object: &O| plain_of(key, object.settings().own(key));
    let played = move |object: &O| key.kind().to_plain(&object.get(key));
    let store = move |object: &mut O, plain: &Plain| set(object, typed_value(key, plain)?);
    Row {
        label: key.label(),
        short_label: key.short_label(),
        setting: Some(key.name()),
        line: None,
        number: None,
        value: Value::plain(own, store, played),
        allowed: key.kind().allowed(),
        control: key.control(),
        format: key.format(),
        measured: None,
        prompt: None,
        shown: Shown::Always,
        locked: None,
        above: None,
    }
}

fn plain_of<K: Kind>(key: &Key<K>, value: Option<K::Value>) -> Plain {
    value.map_or(Plain::Nothing, |value| key.kind().to_plain(&value))
}

/// The typed value a plain value stands for, None for nothing; refused where it is of another kind.
fn typed_value<K: Kind>(key: &Key<K>, plain: &Plain) -> Result<Option<K::Value>, Refusal> {
    if *plain == Plain::Nothing {
        return Ok(None);
    }
    key.kind().value_of(plain).map(Some).ok_or_else(Refusal::wrong_kind)
}

/// The value a key is set to, as data, where it differs from the key's start; a value at its start is left out.
fn written_value<K: Kind>(settings: &Settings, key: &Key<K>) -> Option<Data> {
    let own = settings.own(key)?;
    (own != key.start()).then(|| key.kind().written(&own))
}

/// An object's entries in one tab, in columns side by side, each headed or not.
pub struct Layout<O> {
    label: &'static str,
    columns: Vec<(Option<&'static str>, Vec<Entry<O>>)>,
}

impl<O: Described> Layout<O> {
    pub fn column(label: &'static str, entries: Vec<Entry<O>>) -> Layout<O> {
        Layout { label, columns: vec![(None, entries)] }
    }

    pub fn columns(
        label: &'static str,
        columns: Vec<(Option<&'static str>, Vec<Entry<O>>)>,
    ) -> Layout<O> {
        Layout { label, columns }
    }

    fn entries(&self) -> impl Iterator<Item = &Entry<O>> {
        self.columns.iter().flat_map(|(_, entries)| entries)
    }

    /// The object read from its data, each entry's setting as the data writes it.
    pub(crate) fn read(&self, data: &Data) -> O {
        O::of(Settings::read(data, self.entries().map(|entry| entry.name)))
    }

    /// The object's data: its heading, then each setting set to other than its start, in the entries' order.
    pub(crate) fn written(&self, object: &O) -> Data {
        let mut pairs = O::heading();
        pairs.extend(
            self.entries()
                .filter_map(|entry| Some((entry.name, (entry.written)(object.settings())?))),
        );
        Data::map_of(pairs)
    }

    pub(crate) fn tabs(&self) -> Vec<Tab<O, ()>> {
        let columns = self.columns.iter().map(|(heading, entries)| Column {
            heading: heading.map(str::to_string),
            groups: vec![entries.iter().map(|entry| (entry.row)()).collect()],
        });
        vec![Tab { label: self.label, bands: vec![Band { columns: columns.collect() }] }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editing::edited::{Edited, Editor};
    use crate::editing::kinds::flag::Flag;
    use crate::editing::kinds::whole::Whole;

    const LEVEL_START: i64 = 5;
    const LEVEL_HIGHEST: i64 = 10;
    const PANEL_LABEL: &str = "Panel";
    const LEVEL_LABEL: &str = "Level";
    const ON_LABEL: &str = "On";
    const DEPTH_LABEL: &str = "Depth";

    /// The made-up object's words in its data.
    mod test_names {
        pub(super) const LEVEL_NAME: &str = "level";
        pub(super) const ON_NAME: &str = "on";
        pub(super) const DEPTH_NAME: &str = "depth";
    }
    use test_names::{DEPTH_NAME, LEVEL_NAME, ON_NAME};

    static LEVEL: Key<Whole> =
        Key::new(LEVEL_NAME, LEVEL_LABEL, Whole::between(0, LEVEL_HIGHEST)).starting(LEVEL_START);
    static ON: Key<Flag> = Key::new(ON_NAME, ON_LABEL, Flag);
    static DEPTH: Key<Whole> = Key::new(DEPTH_NAME, DEPTH_LABEL, Whole::between(0, LEVEL_HIGHEST));

    /// A made-up object with a level, a switch, and a depth shown only while it is on.
    #[derive(Clone)]
    struct Panel {
        settings: Settings,
    }

    impl Panel {
        fn is_on(&self) -> bool {
            self.get(&ON)
        }
    }

    impl Described for Panel {
        fn settings(&self) -> &Settings {
            &self.settings
        }

        fn settings_mut(&mut self) -> &mut Settings {
            &mut self.settings
        }

        fn of(settings: Settings) -> Panel {
            Panel { settings }
        }

        fn layout() -> Layout<Panel> {
            let depth = Entry::of(&DEPTH).when(Panel::is_on);
            Layout::column(PANEL_LABEL, vec![Entry::of(&LEVEL), Entry::of(&ON), depth])
        }
    }

    fn panel_of(pairs: Vec<(&str, Data)>) -> Panel {
        Panel::from_data(&Data::map_of(pairs))
    }

    fn labels_shown(data: &Data) -> Vec<&'static str> {
        let columns = (Editor::of::<Panel>().columns)(data);
        columns.into_iter().flat_map(|column| column.rows).map(|row| row.facts.label).collect()
    }

    #[test]
    fn a_setting_left_out_plays_its_start_and_is_not_written() {
        let panel = panel_of(Vec::new());
        assert_eq!(panel.get(&LEVEL), LEVEL_START);
        assert!(!panel.get(&ON));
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
    fn a_value_past_its_keys_limits_is_refused_and_the_object_keeps_its_value() {
        let mut panel = panel_of(Vec::new());
        assert!(panel.set(&LEVEL, Some(LEVEL_HIGHEST + 1)).is_err());
        assert_eq!(panel.get(&LEVEL), LEVEL_START);
    }

    #[test]
    fn data_of_another_kind_or_past_its_limits_plays_the_start() {
        let wrong_kind = panel_of(vec![(LEVEL.name(), Data::text(LEVEL_LABEL))]);
        assert_eq!(wrong_kind.get(&LEVEL), LEVEL_START);
        let too_high = panel_of(vec![(LEVEL.name(), Data::whole(LEVEL_HIGHEST + 1))]);
        assert_eq!(too_high.get(&LEVEL), LEVEL_START);
    }

    #[test]
    fn a_row_shown_by_its_objects_state_shows_only_in_that_state() {
        let off = Data::map_of(Vec::new());
        assert_eq!(labels_shown(&off), [LEVEL_LABEL, ON_LABEL]);
        let on = Data::map_of(vec![(ON.name(), Data::Bool(true))]);
        assert_eq!(labels_shown(&on), [LEVEL_LABEL, ON_LABEL, DEPTH_LABEL]);
    }

    #[test]
    fn a_value_stored_through_a_row_is_checked_by_its_key() {
        let editor = Editor::of::<Panel>();
        let data = Data::map_of(Vec::new());
        let columns = (editor.columns)(&data);
        let level = columns.into_iter().flat_map(|column| column.rows).next();
        let level = level.map(|row| row.key).expect("a Level row first");
        assert!((editor.store)(&data, level, &Plain::Whole(LEVEL_HIGHEST + 1)).is_err());
        let stored = (editor.store)(&data, level, &Plain::Whole(LEVEL_HIGHEST));
        let written = Data::map_of(vec![(LEVEL.name(), Data::whole(LEVEL_HIGHEST))]);
        assert_eq!(stored.ok(), Some(written));
    }
}
