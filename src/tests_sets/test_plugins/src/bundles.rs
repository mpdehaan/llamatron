// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The making of a test plugin's bundle: a link to the test plugins' library at `NAME.vst3/Contents/MacOS/NAME`, with its
//! Info.plist and, where asked, its moduleinfo.json. Every bundle links to the one library that cargo built, since macOS
//! takes much longer over the first load of a new file than over all the rest of a plugin's start.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use crate::constants::{
    BUILD, BUILT, BUNDLE_EXTENSION, DEPENDENCIES, FOLDER_MARK, INTEL_BUILDS, LIBRARY_START,
    TEST_PATH_MARK,
};
use crate::plugin::{EFFECT_NAME, SYNTH_NAME};

/// The end of the test plugins' library's name, and its package's name.
const LIBRARY_END: &str = ".dylib";
const PACKAGE: &str = "llamatron-test-plugins";
/// How many folders above a test program its build folder may be.
const FOLDERS_ABOVE: usize = 5;
const PLIST: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<plist version=\"1.0\"><dict>\
<key>CFBundleExecutable</key><string>{name}</string>\
<key>CFBundleIdentifier</key><string>org.llamatron.test-plugins</string>\
<key>CFBundlePackageType</key><string>BNDL</string></dict></plist>\n";
const SYNTH_INFO: &str = "{ \"Classes\": [ { \"Category\": \"Audio Module Class\", \"Sub Categories\": [\"Instrument\", \"Synth\"], }, ], }";
const EFFECT_INFO: &str =
    "{ \"Classes\": [ { \"Category\": \"Audio Module Class\", \"Sub Categories\": [\"Fx\"] } ] }";

/// Which of the test plugins' two plugins a bundle is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TestPluginKind {
    Synth,
    Effect,
}

/// Whether the bundle says what it is in a moduleinfo.json, as many do and some installed plugins do not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModuleInfo {
    Written,
    Absent,
}

impl TestPluginKind {
    /// The plugin's name, its bundle's.
    pub fn name(self) -> &'static str {
        match self {
            TestPluginKind::Synth => SYNTH_NAME,
            TestPluginKind::Effect => EFFECT_NAME,
        }
    }
}

/// An empty folder of the running test's own for its bundles, under the system's temporary folder, named for the test
/// program and the test.
pub fn test_folder() -> PathBuf {
    let program = std::env::current_exe().unwrap_or_default();
    let program_name = program.file_stem().unwrap_or_default().to_os_string();
    let test =
        std::thread::current().name().unwrap_or_default().replace(TEST_PATH_MARK, FOLDER_MARK);
    let folder = std::env::temp_dir().join(PACKAGE).join(program_name).join(test);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("a test folder can be written");
    folder
}

/// Make a bundle of one of the test plugins' plugins in a folder; its path.
pub fn make_bundle(folder: &Path, kind: TestPluginKind, info: ModuleInfo) -> PathBuf {
    make_bundle_of(&library(), folder, (kind, info))
}

/// Make a bundle, built for Intel alone, of one of the test plugins' plugins in a folder; its path.
pub fn make_intel_bundle(folder: &Path, kind: TestPluginKind, info: ModuleInfo) -> PathBuf {
    make_bundle_of(&intel_library(), folder, (kind, info))
}

/// Make a bundle in a folder of one of the plugins of a build of the test plugins' library; its path.
fn make_bundle_of(
    library: &Path,
    folder: &Path,
    (kind, info): (TestPluginKind, ModuleInfo),
) -> PathBuf {
    let name = kind.name();
    let bundle = folder.join(format!("{name}.{BUNDLE_EXTENSION}"));
    let contents = bundle.join("Contents");
    fs::create_dir_all(contents.join("MacOS")).expect("a test folder can be written");
    symlink(library, contents.join("MacOS").join(name))
        .expect("the test plugins' library can be linked");
    fs::write(contents.join("Info.plist"), PLIST.replace("{name}", name))
        .expect("a test folder can be written");
    if info == ModuleInfo::Written {
        fs::create_dir_all(contents.join("Resources")).expect("a test folder can be written");
        let text = match kind {
            TestPluginKind::Synth => SYNTH_INFO,
            TestPluginKind::Effect => EFFECT_INFO,
        };
        fs::write(contents.join("Resources").join("moduleinfo.json"), text)
            .expect("a test folder can be written");
    }
    bundle
}

/// The test plugins' library, built in the same build folder as the test program that runs: the newest of its copies in
/// the folders above the program, their `deps`, and the test plugins' own build folders under their `build`.
fn library() -> PathBuf {
    let program = std::env::current_exe().expect("a test knows its own program");
    let above = program.ancestors().skip(1).take(FOLDERS_ABOVE);
    let folders: Vec<PathBuf> = above.flat_map(build_folders).collect();
    let files = folders.iter().filter_map(|folder| fs::read_dir(folder).ok()).flatten();
    let libraries = files.filter_map(Result::ok).filter(is_library);
    libraries
        .max_by_key(|entry| entry.metadata().and_then(|facts| facts.modified()).ok())
        .map(|entry| entry.path())
        .expect("the test plugins' library is built beside the tests that depend on it")
}

/// The test plugins' library built for Intel, in the folder of the builds for Intel beside the build folder of the test
/// program that runs, under that folder's name.
fn intel_library() -> PathBuf {
    let program = std::env::current_exe().expect("a test knows its own program");
    let above = program.ancestors().skip(1).take(FOLDERS_ABOVE);
    let mut libraries = above.filter_map(|folder| {
        let builds = folder.parent()?.join(INTEL_BUILDS).join(folder.file_name()?);
        Some(builds.join(format!("{LIBRARY_START}{LIBRARY_END}")))
    });
    libraries.find(|library| library.is_file()).expect(
        "the test plugins are built for Intel by development/scripts/build_intel_plugin_host.sh",
    )
}

/// The folders of a build folder where cargo may have put the test plugins' library: the folder, its `deps`, and the
/// test plugins' own build folders under its `build`.
fn build_folders(folder: &Path) -> Vec<PathBuf> {
    let builds = fs::read_dir(folder.join(BUILD).join(PACKAGE)).into_iter().flatten();
    let outputs = builds.filter_map(Result::ok).map(|build| build.path().join(BUILT));
    [folder.to_path_buf(), folder.join(DEPENDENCIES)].into_iter().chain(outputs).collect()
}

/// Whether a file is a build of the test plugins' library.
fn is_library(entry: &fs::DirEntry) -> bool {
    let name = entry.file_name().to_string_lossy().into_owned();
    name.starts_with(LIBRARY_START) && name.ends_with(LIBRARY_END)
}
