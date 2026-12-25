// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The finding of the plugins installed, as the Plugin field's picker lists them: every VST3 folder by its name, at
//! once, none loaded, an effect that says so left out of a synth's list.
#![cfg(all(test, target_os = "macos"))]

use std::fs;

use llamatron_plugin_host::found::{PluginFinder, PluginKind};
use llamatron_test_plugins::{make_bundle, test_folder, ModuleInfo, TestPluginKind};

#[test]
fn every_vst3_folder_is_listed_by_its_name_in_order() {
    let folder = test_folder();
    let names = ["surge", "Zebra Pad", "Arp One"];
    let in_order = ["Arp One", "surge", "Zebra Pad"];
    let not_a_plugin = "not a plugin";
    for name in names {
        fs::create_dir_all(folder.join(format!("{name}.vst3"))).unwrap();
    }
    fs::create_dir_all(folder.join(not_a_plugin)).unwrap();
    let mut finder = PluginFinder::new(vec![folder]);
    let listed: Vec<&str> = finder.plugins().iter().map(|plugin| plugin.name()).collect();
    assert_eq!(listed, in_order);
}

#[test]
fn five_hundred_plugins_are_listed_without_loading_any() {
    let folder = test_folder();
    let count = 500;
    for index in 0..count {
        // Folders with no library in them: listing them loads nothing.
        fs::create_dir_all(folder.join(format!("Plugin {index:03}.vst3"))).unwrap();
    }
    let mut finder = PluginFinder::new(vec![folder]);
    assert_eq!(finder.plugins().len(), count);
    assert!(finder.plugins().iter().all(|plugin| plugin.kind() == PluginKind::Unknown));
}

#[test]
fn an_effect_whose_module_info_says_so_is_left_out_of_a_synths_list() {
    let folder = test_folder();
    make_bundle(&folder, TestPluginKind::Effect, ModuleInfo::Written);
    make_bundle(&folder, TestPluginKind::Synth, ModuleInfo::Written);
    let mut finder = PluginFinder::new(vec![folder]);
    let synths: Vec<&str> = finder
        .plugins()
        .iter()
        .filter(|plugin| plugin.can_be_a_synth())
        .map(|plugin| plugin.name())
        .collect();
    assert_eq!(synths, [TestPluginKind::Synth.name()]);
}

#[test]
fn an_effect_with_no_module_info_is_listed_until_it_is_loaded() {
    let folder = test_folder();
    make_bundle(&folder, TestPluginKind::Effect, ModuleInfo::Absent);
    let mut finder = PluginFinder::new(vec![folder]);
    assert!(finder.plugins()[0].can_be_a_synth());
}

#[test]
fn a_plugin_installed_while_the_program_runs_is_found() {
    let folder = test_folder();
    let mut finder = PluginFinder::new(vec![folder.clone()]);
    assert!(finder.plugins().is_empty());
    // A folder's modification time is stored in whole seconds on some file systems.
    let past_a_second = 1100;
    std::thread::sleep(std::time::Duration::from_millis(past_a_second));
    make_bundle(&folder, TestPluginKind::Synth, ModuleInfo::Absent);
    assert_eq!(finder.plugins().len(), 1);
}
