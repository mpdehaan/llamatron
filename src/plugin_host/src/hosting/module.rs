// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A plugin's bundle opened, and its factory of classes.
//!
//! On macOS a VST3 plugin is a bundle: it is opened with Core Foundation, its `bundleEntry` called with the bundle,
//! its factory taken from `GetPluginFactory`, and `bundleExit` called once the factory is released, as Ardour's
//! `libs/ardour/vst3_module.cc` (GPL-2.0-or-later) does.

#![expect(
    unsafe_code,
    reason = "a plugin's bundle is entered and its factory called through VST3's C interfaces, each block saying why it is sound"
)]

use std::ffi::{c_void, CStr};
use std::mem::ManuallyDrop;
use std::path::Path;

use core_foundation::base::TCFType;
use core_foundation::bundle::{CFBundle, CFBundleRef};
use core_foundation::string::CFString;
use core_foundation::url::CFURL;
use llamatron_plugin_host::commands::{ClassId, PluginRole};
use llamatron_plugin_host::constants::BUNDLE_IS_FOLDER;
use vst3::ComPtr;
use vst3::Steinberg::{
    kResultOk, IPluginFactory, IPluginFactory2, IPluginFactory2Trait, IPluginFactoryTrait,
    PClassInfo, PClassInfo2,
};

use super::HostingError;
use crate::hosting::constants::{
    BUNDLE_ENTRY, BUNDLE_EXIT, GET_PLUGIN_FACTORY, SUB_CATEGORY_SEPARATOR,
};

type BundleEntry = unsafe extern "C" fn(CFBundleRef) -> bool;
type BundleExit = unsafe extern "C" fn() -> bool;
type GetPluginFactory = unsafe extern "C" fn() -> *mut IPluginFactory;

/// What the factory says of one class: its ID, category and sub-categories.
pub(crate) struct ClassFacts {
    pub(crate) id: ClassId,
    pub(crate) category: String,
    pub(crate) sub_categories: String,
}

impl ClassFacts {
    /// Whether the class plays in a role: a synth (3984), or an effect.
    pub(crate) fn is_of(&self, role: PluginRole) -> bool {
        llamatron_plugin_host::found::is_class_of(
            role,
            &self.category,
            self.sub_categories.split(SUB_CATEGORY_SEPARATOR),
        )
    }
}

/// A bundle opened and its factory, released and exited in that order when dropped.
pub(crate) struct PluginModule {
    factory: ManuallyDrop<ComPtr<IPluginFactory>>,
    exit: Option<BundleExit>,
    _bundle: CFBundle,
}

impl PluginModule {
    /// Open a plugin's `.vst3` folder.
    pub(crate) fn open(path: &Path) -> Result<PluginModule, HostingError> {
        let url = CFURL::from_path(path, BUNDLE_IS_FOLDER).ok_or(HostingError::NoBundle)?;
        let bundle = CFBundle::new(url).ok_or(HostingError::NoBundle)?;
        let entry = bundle.function_pointer_for_name(CFString::new(BUNDLE_ENTRY));
        let exit = bundle.function_pointer_for_name(CFString::new(BUNDLE_EXIT));
        let factory = bundle.function_pointer_for_name(CFString::new(GET_PLUGIN_FACTORY));
        if factory.is_null() {
            return Err(HostingError::NoFactory);
        }
        // SAFETY: each pointer, where not null, is the bundle's exported function of the type VST3's module
        // interface gives that name; the bundle stays loaded while the module lives.
        let (entry, exit, factory) = unsafe {
            (
                (!entry.is_null())
                    .then(|| std::mem::transmute::<*const c_void, BundleEntry>(entry)),
                (!exit.is_null()).then(|| std::mem::transmute::<*const c_void, BundleExit>(exit)),
                std::mem::transmute::<*const c_void, GetPluginFactory>(factory),
            )
        };
        // SAFETY: bundleEntry is called once, with the bundle it belongs to, before anything else of the plugin.
        if entry.is_some_and(|entry| !unsafe { entry(bundle.as_concrete_TypeRef()) }) {
            return Err(HostingError::NoFactory);
        }
        // SAFETY: the factory call takes nothing and returns an owned reference, or null.
        let factory = unsafe { ComPtr::from_raw(factory()) }.ok_or(HostingError::NoFactory)?;
        Ok(PluginModule { factory: ManuallyDrop::new(factory), exit, _bundle: bundle })
    }

    pub(crate) fn factory(&self) -> &ComPtr<IPluginFactory> {
        &self.factory
    }

    /// What the factory says of each of its classes.
    pub(crate) fn classes(&self) -> Vec<ClassFacts> {
        let factory = self.factory();
        let newer = factory.cast::<IPluginFactory2>();
        // SAFETY: the factory is live; each info is written by the factory into a zeroed structure of its own type.
        unsafe {
            (0..factory.countClasses())
                .filter_map(|index| class_facts(factory, newer.as_ref(), index))
                .collect()
        }
    }
}

/// One class's facts, read from the newer info where the factory has it.
///
/// # Safety
/// The factories must be live.
unsafe fn class_facts(
    factory: &ComPtr<IPluginFactory>,
    newer: Option<&ComPtr<IPluginFactory2>>,
    index: i32,
) -> Option<ClassFacts> {
    if let Some(newer) = newer {
        // SAFETY: PClassInfo2 is plain data, valid zeroed, and the factory writes it whole.
        let mut info: PClassInfo2 = unsafe { std::mem::zeroed() };
        // SAFETY: as the caller promises, the factory is live.
        if unsafe { newer.getClassInfo2(index, &mut info) } == kResultOk {
            return Some(ClassFacts {
                id: info.cid.map(|byte| byte as u8),
                category: text_of(&info.category),
                sub_categories: text_of(&info.subCategories),
            });
        }
    }
    // SAFETY: PClassInfo is plain data, valid zeroed, and the factory writes it whole.
    let mut info: PClassInfo = unsafe { std::mem::zeroed() };
    // SAFETY: as the caller promises, the factory is live.
    (unsafe { factory.getClassInfo(index, &mut info) } == kResultOk).then(|| ClassFacts {
        id: info.cid.map(|byte| byte as u8),
        category: text_of(&info.category),
        sub_categories: String::new(),
    })
}

/// A fixed field of C characters as text, to its first zero.
fn text_of(field: &[std::ffi::c_char]) -> String {
    let bytes: Vec<u8> = field.iter().map(|character| *character as u8).chain([0]).collect();
    CStr::from_bytes_until_nul(&bytes)
        .map(|text| text.to_string_lossy().into_owned())
        .unwrap_or_default()
}

impl Drop for PluginModule {
    fn drop(&mut self) {
        // SAFETY: the factory is released once, here, and never used after.
        unsafe { ManuallyDrop::drop(&mut self.factory) };
        if let Some(exit) = self.exit {
            // SAFETY: bundleExit is called once, after every object of the plugin and its factory is released.
            unsafe {
                exit();
            }
        }
    }
}
