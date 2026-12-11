// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page's calls by their names, and the page's origin, which the program's capabilities are granted to.

pub(crate) const DESCRIBE: &str = "describe";
pub(crate) const PERFORM: &str = "perform";
pub(crate) const LIGHTS: &str = "lights";

/// The origin the system's web engine serves the page from.
#[cfg(any(target_os = "windows", target_os = "android"))]
pub(crate) const PAGE_ORIGIN: &str = "http://tauri.localhost";
#[cfg(not(any(target_os = "windows", target_os = "android")))]
pub(crate) const PAGE_ORIGIN: &str = "tauri://localhost";
