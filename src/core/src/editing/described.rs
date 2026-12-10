// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An object that lists its settings' keys once, in its file's order, and places them on its page's tabs: reading it
//! from data, strictly or not, writing it back, its corrections and its page's rows all come from that one list, written
//! here once for every such object. An object whose rows depend on where it stands, such as a scene in its song, names
//! that context; a synth part names none.

use crate::data::Data;
use crate::editing::above::{Above, Source};
use crate::editing::allowed::{Allowed, Choice, Offered};
use crate::editing::band::Band;
use crate::editing::column::Column;
use crate::editing::control::Control;
use crate::editing::format::Format;
use crate::editing::key::{Key, KeyId};
use crate::editing::kind::Kind;
use crate::editing::plain::Plain;
use crate::editing::refusal::{Refusal, Refused};
use crate::editing::row::{Line, Row};
use crate::editing::settings::Settings;
use crate::editing::shown::Shown;
use crate::editing::tab::Tab;
use crate::editing::value::Value;

pub trait Described<C = ()>: Clone + 'static {
    fn settings(&self) -> &Settings;

    fn settings_mut(&mut self) -> &mut Settings;

    /// The object set to these settings.
    fn of(settings: Settings) -> Self;

    /// Its settings' keys in its file's order, and where its page places them.
    fn layout() -> Layout<Self, C>;

    /// What its data starts with that is no setting, such as a part's type.
    fn heading() -> Vec<(&'static str, Data)> {
        Vec::new()
    }

    /// Its settings' words in the file, in its file's order.
    fn names() -> Vec<&'static str> {
        Self::layout().entries.iter().map(|entry| entry.name).collect()
    }

    /// What plays: its own value, else the key's start.
    fn get<K: Kind>(&self, key: &Key<K>) -> K::Value {
        self.settings().get(key)
    }

    /// The value the object holds; None where it leaves the setting out.
    fn own<K: Kind>(&self, key: &Key<K>) -> Option<K::Value> {
        self.settings().own(key)
    }

    /// Stores a value the key takes, None taking the setting out; otherwise the key's refusal.
    fn set<K: Kind>(&mut self, key: &Key<K>, value: Option<K::Value>) -> Result<(), Refusal> {
        self.settings_mut().set(key, value)
    }
}

type BuildValue<O> = Box<dyn Fn() -> Value<O>>;
type Written = Box<dyn Fn(&Settings) -> Option<Data>>;
type Taken = Box<dyn Fn(&Data) -> Result<(), Refused>>;
/// Where a setting's value comes from when the object leaves it out, and how it is read there.
type FromAbove<O, C> = (Source, fn(&O, &C) -> Plain);
/// A column of entries, headed or not.
pub type EntryColumn<O, C> = (Option<&'static str>, Vec<Entry<O, C>>);

/// Where a setting's key stands on its object: what its key says of it, and what depends on the object and where it
/// stands.
pub struct Entry<O, C = ()> {
    id: KeyId,
    name: &'static str,
    label: &'static str,
    short_label: Option<&'static str>,
    offered: Offered,
    control: Control,
    format: Format,
    value: BuildValue<O>,
    written: Written,
    taken: Taken,
    shows: Option<fn(&O) -> bool>,
    line: Option<Line>,
    offering: Option<fn(&O, &C) -> Vec<Choice>>,
    above: Option<FromAbove<O, C>>,
}

impl<O: Described<C>, C> Entry<O, C> {
    pub fn of<K: Kind>(key: &'static Key<K>) -> Entry<O, C> {
        Entry::through(key, |object: &mut O, value| object.set(key, value))
    }

    /// A key whose value is stored through a method of the object that does more than store it.
    pub fn through<K: Kind>(
        key: &'static Key<K>,
        set: impl Fn(&mut O, Option<K::Value>) -> Result<(), Refusal> + Clone + 'static,
    ) -> Entry<O, C> {
        Entry {
            id: key.id(),
            name: key.name(),
            label: key.label(),
            short_label: key.short_label(),
            offered: key.kind().offered(),
            control: key.control(),
            format: key.format(),
            value: Box::new(move || key_value(key, set.clone())),
            written: Box::new(move |settings| written_value(settings, key)),
            taken: Box::new(move |data| key.taken(data).map(|_| ())),
            shows: None,
            line: None,
            offering: None,
            above: None,
        }
    }

    /// The entry, shown only while the object says so.
    pub fn when(self, shows: fn(&O) -> bool) -> Entry<O, C> {
        Entry { shows: Some(shows), ..self }
    }

    /// The entry, drawn as a cell of a line beside the other entries of its line.
    pub fn in_line(self, line: Line) -> Entry<O, C> {
        Entry { line: Some(line), ..self }
    }

    /// The entry, offering choices that depend on where the object stands, such as the scales of its set.
    pub fn offering(self, choices: fn(&O, &C) -> Vec<Choice>) -> Entry<O, C> {
        Entry { offering: Some(choices), ..self }
    }

    /// The entry, taking its value from above where the object leaves it out, such as a scene's scale from its song.
    pub fn from_above(self, source: Source, value: fn(&O, &C) -> Plain) -> Entry<O, C> {
        Entry { above: Some((source, value)), ..self }
    }

    /// The entry's row, as a front end reads it.
    fn row(&self) -> Row<O, C> {
        let allowed = self.offering.map_or_else(|| self.offered.clone().into(), Allowed::OneOf);
        let shown = self.shows.map_or(Shown::Always, Shown::when);
        Row {
            label: self.label,
            short_label: self.short_label,
            setting: Some(self.name),
            line: self.line,
            number: None,
            value: (self.value)(),
            allowed,
            control: self.control,
            format: self.format,
            measured: None,
            prompt: None,
            shown,
            locked: None,
            above: self.above.map(|(source, value)| Above { source, value }),
        }
    }
}

/// A key's value, read and stored through the object's store, the value the object holds being the one it plays where
/// the key is optional.
fn key_value<O: Described<C>, C, K: Kind>(
    key: &'static Key<K>,
    set: impl Fn(&mut O, Option<K::Value>) -> Result<(), Refusal> + 'static,
) -> Value<O> {
    let own = move |object: &O| plain_of(key, object.own(key));
    let played = move |object: &O| match key.is_optional() {
        true => plain_of(key, object.own(key)),
        false => key.kind().to_plain(&object.get(key)),
    };
    let store = move |object: &mut O, plain: &Plain| set(object, typed_value(key, plain)?);
    Value::plain(own, store, played)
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

/// A setting's value as the data writes it, where the object holds one the key takes; left out where it is the
/// key's start, unless the key is optional and plays nothing of its own when left out.
fn written_value<K: Kind>(settings: &Settings, key: &Key<K>) -> Option<Data> {
    let held = settings.held(key.name())?;
    let own = key.taken(held).ok()?;
    (key.is_optional() || own != key.start()).then(|| held.clone())
}

/// A value of the data that its setting does not take: the setting's word, the value as found, and the value nearest it
/// the setting takes, None where the setting is best left out.
#[derive(Clone, Debug, PartialEq)]
pub struct Fault {
    pub name: &'static str,
    pub found: Data,
    pub nearest: Option<Data>,
}

/// A page's tab as its keys are placed: its label, and its columns, each headed or not, of the keys it shows.
pub type TabPlacing = (&'static str, Vec<(Option<&'static str>, Vec<KeyId>)>);

/// A page's tab: its label, and its columns, each headed or not, of the keys it shows.
struct TabPlace {
    label: &'static str,
    columns: Vec<(Option<&'static str>, Vec<KeyId>)>,
}

/// An object's entries in its file's order, and the tabs its page places them on.
pub struct Layout<O, C = ()> {
    entries: Vec<Entry<O, C>>,
    tabs: Vec<TabPlace>,
}

impl<O: Described<C>, C> Layout<O, C> {
    /// One tab of one column, its entries in the file's order.
    pub fn column(label: &'static str, entries: Vec<Entry<O, C>>) -> Layout<O, C> {
        Layout::columns(label, vec![(None, entries)])
    }

    /// One tab of columns side by side, each headed or not, the file writing them column after column.
    pub fn columns(label: &'static str, columns: Vec<EntryColumn<O, C>>) -> Layout<O, C> {
        let mut layout = Layout { entries: Vec::new(), tabs: Vec::new() };
        let mut placed = Vec::new();
        for (heading, entries) in columns {
            placed.push((heading, entries.iter().map(|entry| entry.id).collect()));
            layout.entries.extend(entries);
        }
        layout.tab(label, placed)
    }

    /// The entries in the file's order, placed on no tab yet, for an object whose page shows them in another order.
    pub fn filed(entries: Vec<Entry<O, C>>) -> Layout<O, C> {
        Layout { entries, tabs: Vec::new() }
    }

    /// The layout with a tab more, its columns of keys each headed or not.
    pub fn tab(
        mut self,
        label: &'static str,
        columns: Vec<(Option<&'static str>, Vec<KeyId>)>,
    ) -> Layout<O, C> {
        self.tabs.push(TabPlace { label, columns });
        self
    }

    /// The object read from its data, each entry's setting as the data writes it, a value its key does not take
    /// playing the key's start.
    pub(crate) fn read(&self, data: &Data) -> O {
        O::of(Settings::read(data, self.entries.iter().map(|entry| entry.name)))
    }

    /// The object's settings read from its data, each value in the data's order checked by its key; the first value
    /// its key does not take is refused, with its setting's word.
    pub fn read_checked(&self, data: &Data) -> Result<Settings, (&'static str, Refused)> {
        for (word, value) in data.as_map().unwrap_or(&[]) {
            let entry = self.entries.iter().find(|entry| word.as_str() == Some(entry.name));
            let Some(entry) = entry.filter(|_| !value.is_null()) else { continue };
            (entry.taken)(value).map_err(|refused| (entry.name, refused))?;
        }
        Ok(Settings::read(data, self.entries.iter().map(|entry| entry.name)))
    }

    /// Every value of the data its key does not take, in the data's order, with the value nearest it each key takes.
    pub fn faults(&self, data: &Data) -> Vec<Fault> {
        let mut faults = Vec::new();
        for (word, value) in data.as_map().unwrap_or(&[]) {
            let entry = self.entries.iter().find(|entry| word.as_str() == Some(entry.name));
            let Some(entry) = entry.filter(|_| !value.is_null()) else { continue };
            if let Err(refused) = (entry.taken)(value) {
                faults.push(Fault {
                    name: entry.name,
                    found: value.clone(),
                    nearest: refused.nearest,
                });
            }
        }
        faults
    }

    /// The object's settings as its data writes them, in the file's order: each set to other than its start, an
    /// optional one whenever set.
    pub fn written(&self, settings: &Settings) -> Vec<(&'static str, Data)> {
        let written = |entry: &Entry<O, C>| Some((entry.name, (entry.written)(settings)?));
        self.entries.iter().filter_map(written).collect()
    }

    /// The object's data: its heading, then its settings in the file's order.
    pub(crate) fn data_of(&self, object: &O) -> Data {
        let mut pairs = O::heading();
        pairs.extend(self.written(object.settings()));
        Data::map_of(pairs)
    }

    /// Each tab's label, and its columns, each headed or not, of the keys it shows.
    pub fn placed(&self) -> Vec<TabPlacing> {
        self.tabs.iter().map(|tab| (tab.label, tab.columns.clone())).collect()
    }

    /// Every entry's row, in the file's order.
    pub fn rows(&self) -> Vec<Row<O, C>> {
        self.entries.iter().map(Entry::row).collect()
    }

    /// The row of a key, wherever its page places it.
    pub fn row(&self, id: KeyId) -> Option<Row<O, C>> {
        self.entries.iter().find(|entry| entry.id == id).map(Entry::row)
    }

    /// The page's tabs, each column's rows in the order the tab places its keys.
    pub fn tabs(&self) -> Vec<Tab<O, C>> {
        let rows_of = |ids: &[KeyId]| ids.iter().filter_map(|id| self.row(*id)).collect();
        let tab = |place: &TabPlace| {
            let columns = place.columns.iter().map(|(heading, ids)| Column {
                heading: heading.map(str::to_string),
                groups: vec![rows_of(ids)],
            });
            Tab { label: place.label, bands: vec![Band { columns: columns.collect() }] }
        };
        self.tabs.iter().map(tab).collect()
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
    const REFUSED_LEVEL: &str = "the level is out";
    const FROM_ABOVE: i64 = 7;
    const LEVELS_OFFERED: [i64; 2] = [1, 2];

    /// The made-up objects' words in their data.
    mod test_names {
        pub(super) const LEVEL_NAME: &str = "level";
        pub(super) const ON_NAME: &str = "on";
        pub(super) const DEPTH_NAME: &str = "depth";
    }
    use test_names::{DEPTH_NAME, LEVEL_NAME, ON_NAME};

    static LEVEL: Key<Whole> = Key::new(LEVEL_NAME, LEVEL_LABEL, Whole::between(0, LEVEL_HIGHEST))
        .starting(LEVEL_START)
        .refused_with(REFUSED_LEVEL);
    static ON: Key<Flag> = Key::new(ON_NAME, ON_LABEL, Flag);
    static DEPTH: Key<Whole> =
        Key::optional(DEPTH_NAME, DEPTH_LABEL, Whole::between(0, LEVEL_HIGHEST));

    /// A made-up object with a level, a switch, and a depth that plays nothing when left out, shown only while it is
    /// on; it writes its depth first and shows it last.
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
            Layout::filed(vec![depth, Entry::of(&LEVEL), Entry::of(&ON)])
                .tab(PANEL_LABEL, vec![(None, vec![LEVEL.id(), ON.id(), DEPTH.id()])])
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

    impl Described<Around> for PlacedPanel {
        fn settings(&self) -> &Settings {
            &self.settings
        }

        fn settings_mut(&mut self) -> &mut Settings {
            &mut self.settings
        }

        fn of(settings: Settings) -> PlacedPanel {
            PlacedPanel { settings }
        }

        fn layout() -> Layout<PlacedPanel, Around> {
            let level = Entry::of(&LEVEL).offering(|_, around: &Around| {
                let choice =
                    |level: &i64| Choice { value: Plain::Whole(*level), shown: level.to_string() };
                around.levels.iter().map(choice).collect()
            });
            let depth = Entry::of(&DEPTH)
                .from_above(Source::Song, |_, around: &Around| Plain::Whole(around.depth));
            Layout::column(PANEL_LABEL, vec![level, depth])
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
            panel.to_data().as_map().unwrap_or(&[]).iter().map(|(name, _)| name.clone()).collect();
        let names = [DEPTH.name(), LEVEL.name(), ON.name()].map(Data::text);
        assert_eq!(written, names);
        assert_eq!(labels_shown(&panel.to_data()), [LEVEL_LABEL, ON_LABEL, DEPTH_LABEL]);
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
    fn strict_reading_refuses_in_the_keys_own_text_and_a_fault_has_its_nearest() {
        let data = Data::map_of(vec![(LEVEL.name(), Data::whole(LEVEL_HIGHEST + 1))]);
        let refused = Panel::layout().read_checked(&data).err();
        let (name, refused) = refused.expect("a level past its limits is refused");
        assert_eq!(name, LEVEL.name());
        assert_eq!(refused.refusal.into_message(), REFUSED_LEVEL);
        let faults = Panel::layout().faults(&data);
        assert_eq!(
            faults.first().and_then(|fault| fault.nearest.clone()),
            Some(Data::whole(LEVEL_HIGHEST))
        );
    }

    #[test]
    fn a_row_shown_by_its_objects_state_shows_only_in_that_state() {
        let off = Data::map_of(Vec::new());
        assert_eq!(labels_shown(&off), [LEVEL_LABEL, ON_LABEL]);
        let on = Data::map_of(vec![(ON.name(), Data::Bool(true))]);
        assert_eq!(labels_shown(&on), [LEVEL_LABEL, ON_LABEL, DEPTH_LABEL]);
    }

    #[test]
    fn a_rows_choices_and_value_from_above_come_from_where_its_object_stands() {
        let around = Around { depth: FROM_ABOVE, levels: LEVELS_OFFERED.to_vec() };
        let panel = PlacedPanel { settings: Settings::default() };
        let layout = PlacedPanel::layout();
        let level = layout.row(LEVEL.id()).expect("a Level row");
        assert_eq!(level.allowed.choices(&panel, &around).len(), around.levels.len());
        let depth = layout.row(DEPTH.id()).expect("a Depth row");
        let above = depth.above.map(|above| above.value_for(&panel, &around));
        assert_eq!(above, Some(Plain::Whole(FROM_ABOVE)));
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
