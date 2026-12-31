// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An object's settings: the one store of the values an object is set to, a private field of its object, read and
//! written only through each setting's declaration. A store may stand on values other than its settings' defaults,
//! such as a synth
//! part's in its engine's part config: a setting it leaves out then plays the value given.

use llamatron_strings::utils::pairs::lookup;

use crate::data::Data;
use crate::editing::kind::{TakesEveryValue, ValueKind};
use crate::editing::setting::Setting;
use crate::editing::value_error::ValueError;

/// The values an object is set to, each under its setting's word in the file, as the set's data writes it, in the order
/// they were read and set; and the values it stands on, which play where it leaves a setting out.
#[derive(Clone, Debug, Default)]
pub struct Settings {
    values: Vec<(&'static str, Data)>,
    starts: Vec<(&'static str, Data)>,
}

/// Two stores are equal where they hold the same values and stand on the same, whatever order the values were set in.
impl PartialEq for Settings {
    fn eq(&self, other: &Settings) -> bool {
        same_values(&self.values, &other.values) && same_values(&self.starts, &other.starts)
    }
}

/// Whether two lists of values hold the same value under each word, in any order.
fn same_values(one: &[(&'static str, Data)], two: &[(&'static str, Data)]) -> bool {
    one.len() == two.len() && one.iter().all(|(name, data)| lookup(two, name) == Some(data))
}

impl Settings {
    /// The values some data gives the settings of the words named, each as the data writes it, in the data's order; a
    /// value written as nothing is left out.
    pub fn read(data: &Data, names: impl Iterator<Item = &'static str>) -> Settings {
        let names: Vec<&'static str> = names.collect();
        let named = |(word, value): &(Data, Data)| {
            let name = names.iter().find(|name| word.as_str() == Some(**name))?;
            (!value.is_null()).then(|| (*name, value.clone()))
        };
        Settings { values: data.pairs().iter().filter_map(named).collect(), starts: Vec::new() }
    }

    /// The store standing on another's values, such as a part's in its engine's part config: a setting it leaves out plays
    /// the value the other holds, and a value equal to that is the one its file leaves out.
    pub(crate) fn over(self, starts: Settings) -> Settings {
        Settings { starts: starts.values, ..self }
    }

    /// Sets the value that plays where a setting is left out, in place of the setting's default, such as the tuning that
    /// a playing style takes from its instrument.
    pub fn set_start<K: ValueKind>(&mut self, setting: &Setting<K>, value: &K::Value) {
        self.starts.retain(|(name, _)| *name != setting.name());
        self.starts.push((setting.name(), setting.kind().written(value)));
    }

    /// The value as the data writes it, under a setting's word; None where the setting is left out.
    pub fn held(&self, name: &str) -> Option<&Data> {
        lookup(&self.values, &name)
    }

    /// The value the object is set to under a setting, as the data writes it, for a kind of the model's to read without
    /// copying it; None where the setting is left out.
    pub fn written<K: ValueKind>(&self, setting: &Setting<K>) -> Option<&Data> {
        self.held(setting.name())
    }

    /// The value the object is set to; None where the setting is left out, or set to what it does not take.
    pub(crate) fn own<K: ValueKind>(&self, setting: &Setting<K>) -> Option<K::Value> {
        setting.taken(self.held(setting.name())?).ok()
    }

    /// What plays: the value the object is set to, else its start.
    pub fn get<K: ValueKind>(&self, setting: &Setting<K>) -> K::Value {
        self.own(setting).unwrap_or_else(|| self.default_value(setting))
    }

    /// What plays where the setting is left out: the value the store stands on, else the setting's default.
    pub(crate) fn default_value<K: ValueKind>(&self, setting: &Setting<K>) -> K::Value {
        let given = lookup(&self.starts, &setting.name());
        let taken = given.and_then(|data| setting.taken(data).ok());
        taken.unwrap_or_else(|| setting.default_value())
    }

    /// Sets a value the setting takes, in its place where the setting is held, last where it is not; None takes the
    /// setting out.
    pub fn set<K: ValueKind>(
        &mut self,
        setting: &Setting<K>,
        value: Option<K::Value>,
    ) -> Result<(), ValueError> {
        let checked = value.map(|value| setting.checked(&value)).transpose()?;
        self.store_taken(setting, checked);
        Ok(())
    }

    /// Sets a value of a kind that takes every value of its type, as `set` does, which is never refused.
    pub fn put<K: TakesEveryValue>(&mut self, setting: &Setting<K>, value: Option<K::Value>) {
        self.store_taken(setting, value);
    }

    /// Stores a value the setting takes, None taking it out.
    fn store_taken<K: ValueKind>(&mut self, setting: &Setting<K>, value: Option<K::Value>) {
        let Some(value) = value else {
            return self.unset(setting);
        };
        let written = setting.kind().written(&value);
        match self.values.iter().position(|(name, _)| *name == setting.name()) {
            Some(place) => self.values[place].1 = written,
            None => self.values.push((setting.name(), written)),
        }
    }

    /// Takes the setting out, which is never refused.
    pub fn unset<K: ValueKind>(&mut self, setting: &Setting<K>) {
        self.values.retain(|(name, _)| *name != setting.name());
    }

    pub(crate) fn without(mut self, names: &[&str]) -> Settings {
        self.values.retain(|(name, _)| !names.contains(name));
        self
    }

    /// The store with another's values it does not hold standing after its own, in the other's order.
    pub fn followed_by(mut self, other: Settings) -> Settings {
        let more: Vec<_> =
            other.values.into_iter().filter(|(name, _)| self.held(name).is_none()).collect();
        self.values.extend(more);
        self
    }

    /// Every value held, as the data writes it, in the order the values were read and set.
    pub fn to_data(&self) -> Data {
        Data::map_of(self.values.iter().map(|(name, data)| (*name, data.clone())).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editing::kinds::whole::WholeKind;

    const LEVEL_DEFAULT: i64 = 5;
    const LEVEL_IN_PART_CONFIG: i64 = 2;
    const LEVEL_HIGHEST: i64 = 10;

    /// The made-up settings' words in their data.
    mod test_names {
        pub(super) const LEVEL_NAME: &str = "level";
        pub(super) const DEPTH_NAME: &str = "depth";
    }
    use test_names::{DEPTH_NAME, LEVEL_NAME};

    static LEVEL: Setting<WholeKind> =
        Setting::new(LEVEL_NAME, LEVEL_NAME, WholeKind::between(0, LEVEL_HIGHEST))
            .defaulting_to(LEVEL_DEFAULT);

    fn names() -> impl Iterator<Item = &'static str> {
        [LEVEL_NAME, DEPTH_NAME].into_iter()
    }

    /// A store standing on a part config plays the part config's value where it leaves the setting out, and keeps as its own a
    /// value equal to its setting's default where the part config's differs.
    #[test]
    fn a_store_over_a_part_config_plays_the_part_config_and_keeps_a_value_equal_to_the_default() {
        let part_config = Data::map_of(vec![(LEVEL_NAME, Data::whole(LEVEL_IN_PART_CONFIG))]);
        let empty = Data::map_of(Vec::new());
        let mut settings =
            Settings::read(&empty, names()).over(Settings::read(&part_config, names()));
        assert_eq!(settings.get(&LEVEL), LEVEL_IN_PART_CONFIG);
        assert_eq!(settings.set(&LEVEL, Some(LEVEL_DEFAULT)), Ok(()));
        assert_eq!(settings.own(&LEVEL), Some(LEVEL_DEFAULT));
        assert_eq!(settings.default_value(&LEVEL), LEVEL_IN_PART_CONFIG);
    }

    /// A setting left out plays the start last set for it, which the file does not save.
    #[test]
    fn a_setting_left_out_plays_the_start_last_set_and_saves_nothing() {
        let mut settings = Settings::default();
        settings.set_start(&LEVEL, &LEVEL_HIGHEST);
        settings.set_start(&LEVEL, &LEVEL_IN_PART_CONFIG);
        assert_eq!(settings.get(&LEVEL), LEVEL_IN_PART_CONFIG);
        assert_eq!(settings.own(&LEVEL), None);
        assert_eq!(settings.to_data(), Data::map_of(Vec::new()));
    }

    /// A store keeps the order its data wrote its values in, and a value set again stays in its place.
    #[test]
    fn a_store_keeps_its_datas_order_and_sets_a_value_in_its_place() {
        let data = Data::map_of(vec![(DEPTH_NAME, Data::whole(1)), (LEVEL_NAME, Data::whole(1))]);
        let mut settings = Settings::read(&data, names());
        assert_eq!(settings.set(&LEVEL, Some(LEVEL_HIGHEST)), Ok(()));
        let written = Data::map_of(vec![
            (DEPTH_NAME, Data::whole(1)),
            (LEVEL_NAME, Data::whole(LEVEL_HIGHEST)),
        ]);
        assert_eq!(settings.to_data(), written);
    }
}
