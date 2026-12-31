// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tabs of the generators built into a track or a clip. Generators whose tabs have the same name share one tab.

use llamatron_core::editing::tab_name::TabName;

use crate::addresses::generator_address::GeneratorAddress;
use crate::addresses::scope::ReadScope;
use crate::pages::page_object::PageObject;
use crate::pages::page_tab::PageTab;

pub(crate) struct GeneratorTab {
    pub(crate) name: TabName,
    generators: Vec<GeneratorAddress>,
}

impl GeneratorTab {
    pub(crate) fn all_of(object: &PageObject, scope: ReadScope<'_>) -> Vec<GeneratorTab> {
        let mut tabs: Vec<GeneratorTab> = Vec::new();
        for generator in object.generators(scope) {
            let Some(name) = generator.tab_name() else { continue };
            match tabs.iter_mut().find(|tab| tab.name == name) {
                Some(shared) => shared.generators.push(generator),
                None => tabs.push(GeneratorTab { name, generators: vec![generator] }),
            }
        }
        tabs
    }

    /// Working out which settings can show takes long, so this is called only for a tab that is shown.
    pub(crate) fn page_tab(&self, scope: ReadScope<'_>) -> PageTab {
        let mut tabs = self.generators.iter().filter_map(|generator| generator.tab(scope));
        let mut shared = tabs.next().unwrap_or_else(|| PageTab::new(self.name));
        shared.columns.extend(tabs.flat_map(|tab| tab.columns));
        shared
    }

    pub(crate) fn is_on(&self, scope: ReadScope<'_>) -> bool {
        self.generators.iter().any(|generator| generator.is_on(scope))
    }
}
