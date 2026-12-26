// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names the notices are gathered by: how cargo is asked, the names in cargo's and npm's descriptions of a package,
//! the page's fonts, and the words a license file is known by.

/// How cargo is asked for the crates of the Mac app.
pub(crate) const CARGO: &str = "cargo";
pub(crate) const CARGO_METADATA: [&str; 7] = [
    "metadata",
    "--format-version=1",
    "--manifest-path",
    "src/Cargo.toml",
    "--locked",
    "--filter-platform",
    "aarch64-apple-darwin",
];

/// The page's fonts: each one's name, its folder in the page's folder of fonts, and its address.
pub(crate) const FONTS: [(&str, &str, &str); 3] = [
    ("Inter", "labels", "https://github.com/rsms/inter"),
    (
        "JetBrains Mono",
        "numbers",
        "https://github.com/JetBrains/JetBrainsMono",
    ),
    ("VT323", "glass", "https://github.com/phoikoi/VT323"),
];

/// How the name of a license file starts, in small letters.
pub(crate) const LICENSE_FILE_STARTS: [&str; 7] = [
    "license",
    "licence",
    "unlicense",
    "copying",
    "copyright",
    "notice",
    "ofl",
];
/// How a line that is a copyright notice shows it, besides naming a year.
pub(crate) const COPYRIGHT_SIGNS: [&str; 3] = ["copyright", "(c)", "©"];
/// The word every license's title has.
pub(crate) const TITLE_WORD: &str = "license";
/// The two ways an address in a license starts, which change nothing in the license.
pub(crate) const HTTPS: &str = "https";
pub(crate) const HTTP: &str = "http";

/// The names cargo's and npm's descriptions give what is read from them.
pub(crate) mod keys {
    pub(crate) const PACKAGES: &str = "packages";
    pub(crate) const RESOLVE: &str = "resolve";
    pub(crate) const NODES: &str = "nodes";
    pub(crate) const ID: &str = "id";
    pub(crate) const DEPS: &str = "deps";
    pub(crate) const DEPENDED_ON: &str = "pkg";
    pub(crate) const KINDS: &str = "dep_kinds";
    pub(crate) const KIND: &str = "kind";
    pub(crate) const NAME: &str = "name";
    pub(crate) const VERSION: &str = "version";
    pub(crate) const LICENSE: &str = "license";
    pub(crate) const SOURCE: &str = "source";
    pub(crate) const AUTHORS: &str = "authors";
    pub(crate) const REPOSITORY: &str = "repository";
    pub(crate) const HOMEPAGE: &str = "homepage";
    pub(crate) const MANIFEST_PATH: &str = "manifest_path";
    pub(crate) const DEPENDENCIES: &str = "dependencies";
}
