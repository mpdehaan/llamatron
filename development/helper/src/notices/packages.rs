// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the Mac app has built into it that is not llamatron's own: the crates its programs are compiled from, as cargo
//! names them from the lock file; Rust's own library; the packages of the window's page; and the page's fonts. Each has
//! its license expression, who made it and its license files.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

use serde_json::Value;

use super::NoticesError;
use crate::constants::notices::{keys, CARGO, CARGO_METADATA, FONTS, LICENSE_FILE_STARTS};

/// The workspace's programs in the Mac app.
const PROGRAMS: [&str; 2] = ["llamatron-ux-tauri", "llamatron-plugin-host"];
/// The window's page, its packages, and each package's manifest.
const PAGE: &str = "src/ux/tauri/web";
const PAGE_PACKAGES: &str = "src/ux/tauri/web/node_modules";
const PAGE_MANIFEST: &str = "package.json";
/// The page's folder of fonts, and the license of every one.
const FONTS_FOLDER: &str = "src/ux/tauri/web/fonts";
const FONT_LICENSE: &str = "OFL-1.1";
/// Rust's own library, which every Rust program has in it, with the copyright lines its notices name for the parts that
/// go into a Mac program.
const RUST_NAME: &str = "Rust's standard library";
const RUST_LICENSE: &str = "MIT";
const RUST_ADDRESS: &str = "https://github.com/rust-lang/rust";
const RUST_COPYRIGHTS: [&str; 4] = [
    "Copyright (c) The Rust Project Developers (see https://thanks.rust-lang.org)",
    "Copyright (c) 2014 Alex Crichton (its backtraces)",
    "Copyright (c) 2019 The Crossbeam Project Developers (its channels)",
    "Copyright (c) 1991-2024 Unicode, Inc. (its tables of characters, under the Unicode license below)",
];
/// How the name ends of a license file that only lists facts for tools.
const FACTS_FILE_END: &str = ".spdx";
/// The sign some license files have at the end of each line, before the line's end.
const CARRIAGE_RETURN: char = '\r';

/// One thing built into the app: its name and version, where its source is, its license expression, who made it where its
/// package says so, and the text of each of its license files.
pub(super) struct BuiltInPackage {
    pub(super) name: String,
    pub(super) version: String,
    pub(super) address: String,
    pub(super) license: String,
    pub(super) authors: Vec<String>,
    pub(super) files: Vec<String>,
}

/// Everything built into the app, the crates by name, then Rust's library, the page's packages and its fonts.
pub(super) fn built_in_packages() -> Result<Vec<BuiltInPackage>, NoticesError> {
    let mut packages = crates()?;
    packages.push(rust_library());
    packages.extend(page_packages()?);
    for (name, folder, address) in FONTS {
        packages.push(BuiltInPackage {
            name: name.to_string(),
            version: String::new(),
            address: address.to_string(),
            license: FONT_LICENSE.to_string(),
            authors: Vec::new(),
            files: license_files(&Path::new(FONTS_FOLDER).join(folder))?,
        });
    }
    Ok(packages)
}

/// Rust's own library, whose copyright lines replace a license file.
fn rust_library() -> BuiltInPackage {
    BuiltInPackage {
        name: RUST_NAME.to_string(),
        version: String::new(),
        address: RUST_ADDRESS.to_string(),
        license: RUST_LICENSE.to_string(),
        authors: RUST_COPYRIGHTS.map(String::from).to_vec(),
        files: Vec::new(),
    }
}

/// The crates that are not llamatron's own among those its programs are compiled from.
fn crates() -> Result<Vec<BuiltInPackage>, NoticesError> {
    let ran = Command::new(CARGO)
        .args(CARGO_METADATA)
        .output()
        .map_err(NoticesError::file(CARGO))?;
    if !ran.status.success() {
        return Err(NoticesError::Cargo(
            String::from_utf8_lossy(&ran.stderr).to_string(),
        ));
    }
    let described = read_json(CARGO, &ran.stdout)?;
    let built_in = built_in_ids(&described);
    let mut crates = Vec::new();
    for package in items(&described[keys::PACKAGES]) {
        // llamatron's own crates come from no registry.
        if built_in.contains(text(&package[keys::ID])) && package[keys::SOURCE].is_string() {
            crates.push(crate_package(package)?);
        }
    }
    crates.sort_by_key(|package| (package.name.to_lowercase(), package.version.clone()));
    Ok(crates)
}

/// The ids of the crates that llamatron's programs depend on to run, at any depth.
fn built_in_ids(described: &Value) -> BTreeSet<&str> {
    let nodes: BTreeMap<&str, &Value> = items(&described[keys::RESOLVE][keys::NODES])
        .map(|node| (text(&node[keys::ID]), node))
        .collect();
    let mut waiting: Vec<&str> = items(&described[keys::PACKAGES])
        .filter(|package| PROGRAMS.contains(&text(&package[keys::NAME])))
        .map(|package| text(&package[keys::ID]))
        .collect();
    let mut found = BTreeSet::new();
    while let Some(id) = waiting.pop() {
        if !found.insert(id) {
            continue;
        }
        let depended_on = nodes
            .get(id)
            .into_iter()
            .flat_map(|node| items(&node[keys::DEPS]));
        waiting.extend(
            depended_on
                .filter(|on| is_built_in(on))
                .map(|on| text(&on[keys::DEPENDED_ON])),
        );
    }
    found
}

/// Whether a crate is depended on by the program itself, not only by its tests or its building: cargo names no kind then.
fn is_built_in(depended_on: &Value) -> bool {
    items(&depended_on[keys::KINDS]).any(|kind| kind[keys::KIND].is_null())
}

/// A crate as cargo describes it, with the license files of its source.
fn crate_package(package: &Value) -> Result<BuiltInPackage, NoticesError> {
    let manifest = Path::new(text(&package[keys::MANIFEST_PATH]));
    Ok(BuiltInPackage {
        name: text(&package[keys::NAME]).to_string(),
        version: text(&package[keys::VERSION]).to_string(),
        address: text(&package[keys::REPOSITORY]).to_string(),
        license: text(&package[keys::LICENSE]).to_string(),
        authors: items(&package[keys::AUTHORS])
            .map(|author| text(author).to_string())
            .collect(),
        files: license_files(manifest.parent().unwrap_or(manifest))?,
    })
}

/// The packages the window's page is built from, and those they depend on in turn.
fn page_packages() -> Result<Vec<BuiltInPackage>, NoticesError> {
    let mut waiting = dependencies(&read_manifest(Path::new(PAGE))?);
    let mut found = BTreeMap::new();
    while let Some(name) = waiting.pop() {
        if found.contains_key(&name) {
            continue;
        }
        let folder = Path::new(PAGE_PACKAGES).join(&name);
        let manifest = read_manifest(&folder)?;
        waiting.extend(dependencies(&manifest));
        let package = BuiltInPackage {
            name: name.clone(),
            version: text(&manifest[keys::VERSION]).to_string(),
            address: text(&manifest[keys::HOMEPAGE]).to_string(),
            license: text(&manifest[keys::LICENSE]).to_string(),
            authors: Vec::new(),
            files: license_files(&folder)?,
        };
        found.insert(name, package);
    }
    Ok(found.into_values().collect())
}

/// The names of the packages a package's manifest says it needs to run.
fn dependencies(manifest: &Value) -> Vec<String> {
    let listed = manifest[keys::DEPENDENCIES].as_object();
    listed
        .into_iter()
        .flat_map(|names| names.keys().cloned())
        .collect()
}

fn read_manifest(folder: &Path) -> Result<Value, NoticesError> {
    let path = folder.join(PAGE_MANIFEST);
    let shown = path.display().to_string();
    let bytes = std::fs::read(&path).map_err(NoticesError::file(&shown))?;
    read_json(&shown, &bytes)
}

fn read_json(from: &str, bytes: &[u8]) -> Result<Value, NoticesError> {
    serde_json::from_slice(bytes).map_err(|problem| NoticesError::Json(from.to_string(), problem))
}

/// The text of each license file at the top of a package's folder, in the order of their names.
fn license_files(folder: &Path) -> Result<Vec<String>, NoticesError> {
    let shown = folder.display().to_string();
    let entries = std::fs::read_dir(folder).map_err(NoticesError::file(&shown))?;
    let mut paths: Vec<_> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| is_license_file(path))
        .collect();
    paths.sort();
    paths
        .iter()
        .map(|path| {
            std::fs::read(path)
                .map(|bytes| String::from_utf8_lossy(&bytes).replace(CARRIAGE_RETURN, ""))
        })
        .collect::<Result<_, _>>()
        .map_err(NoticesError::file(&shown))
}

/// Whether a file's name is one a license, a copyright or a notice is given in.
fn is_license_file(path: &Path) -> bool {
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase();
    LICENSE_FILE_STARTS
        .iter()
        .any(|start| name.starts_with(start))
        && !name.ends_with(FACTS_FILE_END)
        && path.is_file()
}

fn items(list: &Value) -> impl Iterator<Item = &Value> {
    list.as_array().into_iter().flatten()
}

/// A text of a description, empty where it has none.
fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}
