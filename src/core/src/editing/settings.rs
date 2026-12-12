// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An object's settings: the one store of the values an object is set to, a private field of its object, read and
//! written only through each setting's key. A store may stand on values other than its keys' defaults, such as a synth
//! part's in its engine's part config: a setting it leaves out then plays the value given.

use crate::data::Data;
use crate::editing::kind::ValueKind;
use crate::editing::refusal::Refusal;
use crate::editing::setting_declaration::SettingDeclaration;

/// The values an object is set to, each under its key's word in the file, as the set's data writes it, in the order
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
    let held_in_two = |name: &str| two.iter().find(|(held, _)| *held == name).map(|(_, data)| data);
    one.len() == two.len() && one.iter().all(|(name, data)| held_in_two(name) == Some(data))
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
        let pairs = data.as_map().unwrap_or_default();
        Settings { values: pairs.iter().filter_map(named).collect(), starts: Vec::new() }
    }

    /// The store standing on another's values, such as a part's in its engine's part config: a setting it leaves out plays
    /// the value the other holds, and a value equal to that is the one its file leaves out.
    pub(crate) fn over(self, starts: Settings) -> Settings {
        Settings { starts: starts.values, ..self }
    }

    /// The value as the data writes it, under a setting's word; None where the setting is left out.
    pub fn held(&self, name: &str) -> Option<&Data> {
        self.values.iter().find(|(held, _)| *held == name).map(|(_, data)| data)
    }

    /// The value the object is set to; None where the setting is left out, or set to what its key does not take.
    pub(crate) fn own<K: ValueKind>(&self, setting: &SettingDeclaration<K>) -> Option<K::Value> {
        setting.taken(self.held(setting.name())?).ok()
    }

    /// What plays: the value the object is set to, else its start.
    pub fn get<K: ValueKind>(&self, setting: &SettingDeclaration<K>) -> K::Value {
        self.own(setting).unwrap_or_else(|| self.start(setting))
    }

    /// What plays where the setting is left out: the value the store stands on, else the key's default.
    pub(crate) fn start<K: ValueKind>(&self, setting: &SettingDeclaration<K>) -> K::Value {
        let given = self.starts.iter().find(|(name, _)| *name == setting.name());
        let taken = given.and_then(|(_, data)| setting.taken(data).ok());
        taken.unwrap_or_else(|| setting.default_value())
    }

    /// Sets a value the key takes, in its place where the setting is held, last where it is not; None takes the
    /// setting out.
    pub fn set<K: ValueKind>(
        &mut self,
        setting: &SettingDeclaration<K>,
        value: Option<K::Value>,
    ) -> Result<(), Refusal> {
        let checked = value.map(|value| setting.checked(&value)).transpose()?;
        let written = checked.map(|value| setting.kind().written(&value));
        let held = self.values.iter().position(|(name, _)| *name == setting.name());
        match (written, held) {
            (Some(written), Some(place)) => self.values[place].1 = written,
            (Some(written), None) => self.values.push((setting.name(), written)),
            (None, Some(place)) => {
                self.values.remove(place);
            }
            (None, None) => {}
        }
        Ok(())
    }

    /// Every value held, as the data writes it, in the order the values were read and set.
    pub fn to_data(&self) -> Data {
        Data::map_of(self.values.iter().map(|(name, data)| (*name, data.clone())).collect())
    }

    /// Changes a setting's value as the data writes it, in place, where the object holds one, such as a name renamed
    /// wherever it stands in the value.
    pub fn change<K: ValueKind>(
        &mut self,
        setting: &SettingDeclaration<K>,
        change: impl FnOnce(&mut Data),
    ) {
        if let Some((_, data)) = self.values.iter_mut().find(|(held, _)| *held == setting.name()) {
            change(data);
        }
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

    static LEVEL: SettingDeclaration<WholeKind> =
        SettingDeclaration::new(LEVEL_NAME, LEVEL_NAME, WholeKind::between(0, LEVEL_HIGHEST))
            .defaulting_to(LEVEL_DEFAULT);

    fn names() -> impl Iterator<Item = &'static str> {
        [LEVEL_NAME, DEPTH_NAME].into_iter()
    }

    /// A store standing on a part config plays the part config's value where it leaves the setting out, and keeps as its own a
    /// value equal to its key's default where the part config's differs.
    #[test]
    fn a_store_over_a_part_config_plays_the_part_config_and_keeps_a_value_equal_to_the_default() {
        let part_config = Data::map_of(vec![(LEVEL_NAME, Data::whole(LEVEL_IN_PART_CONFIG))]);
        let empty = Data::map_of(Vec::new());
        let mut settings =
            Settings::read(&empty, names()).over(Settings::read(&part_config, names()));
        assert_eq!(settings.get(&LEVEL), LEVEL_IN_PART_CONFIG);
        assert_eq!(settings.set(&LEVEL, Some(LEVEL_DEFAULT)), Ok(()));
        assert_eq!(settings.own(&LEVEL), Some(LEVEL_DEFAULT));
        assert_eq!(settings.start(&LEVEL), LEVEL_IN_PART_CONFIG);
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
