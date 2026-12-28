// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The list of dead code (`make -f Makefile.dev check-dead-code`): reads the code indexes `rust-analyzer scip` writes of the
//! workspace and lists, by crate, the program's items that nothing uses and those only tests reach (each such item moves into
//! its own file's test module, 1599 A); the tests' own code and its helpers are not listed, nor a trait implementation's items, whose
//! uses the index files under the trait's own item. The index cannot see every use, so an item it finds unused is
//! listed apart where the reason may be the index's: a trait's own item (reached through the trait, as a trait
//! object), a program's entry point or build script, a Tauri command, a name
//! serde reads or writes, and a name written elsewhere in the program where the index saw no use of it (a registry's
//! field shorthand, an inline format argument, a macro's tokens).
//!
//! Run with the index files as its arguments, from the repository's top folder. It fails where an item nothing uses
//! is not listed apart and neither `legacy_uses.txt` nor `unused_exceptions.txt` lists it, where a line of
//! `unused_exceptions.txt` names no such item, and where an index breaks off, defines nothing in the repository or
//! names a file that cannot be read; what only tests reach, and what is listed apart, are for a person to read.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::RangeInclusive;
use std::path::Path;
use std::process::ExitCode;

use syn::spanned::Spanned;
use syn::visit::Visit;
use syn::{
    Attribute, ImplItemFn, ItemConst, ItemEnum, ItemFn, ItemImpl, ItemMod, ItemStatic, ItemStruct,
    ItemTrait, Variant,
};

use crate::scip::{read_index, Index};
use crate::test_modules::TestModules;
use crate::unused_items::{count_program_names, LEGACY_USES};
use crate::{
    is_test_file, is_test_item, listed_items, read_tree, rust_names, FAILED, REPORTED, RUST_SUFFIX,
    UNREADABLE,
};

/// The address an index gives its project root by; a crate's build script.
const FILE_ADDRESS: &str = "file://";
const BUILD_SCRIPT: &str = "build.rs";
/// The marks that end a symbol's descriptor, and those between its parts, around the item's own name.
const DESCRIPTOR_ENDS: [char; 6] = ['(', ')', '.', '#', '/', '!'];
const DESCRIPTOR_PARTS: [char; 4] = ['.', '#', '/', ':'];
/// The parts of a symbol before its descriptor: its scheme, manager, package and version.
const SYMBOL_PARTS: usize = 5;
/// The mark between the type and the trait of a trait's implementation in a descriptor, as `impl#[Song][HasSettings]`.
const TRAIT_IMPLEMENTATION: &str = "][";
/// The descriptor of a program's entry point, and what the descriptor of a program's root module has before and after the
/// program's name, as `bin/llamatron/`.
const ENTRY_POINT: &str = "main().";
const PROGRAM_START: &str = "bin/";
const MODULE_END: char = '/';
/// The derives by which serde reads or writes a type.
const SERDE_DERIVES: [&str; 2] = ["Serialize", "Deserialize"];
/// How many places a report names of the tests that reach an item.
const PLACES_SHOWN: usize = 3;
const PLACE_SEPARATOR: &str = ", ";
/// What the report says: a crate's heading, and of each item.
const CRATE_HEADING: &str = "==";
const UNUSED: &str = "nothing uses it";
const TESTS_ONLY: &str = "to move into the tests: only tests reach it, from";
const APART: &str = "apart, the index may miss its use:";
const REMOVE: &str =
    "items nothing uses: remove each, or list it with its reason in unused_exceptions.txt";
const STALE_EXCEPTION: &str =
    "is not an item nothing uses: take its line out of unused_exceptions.txt";
/// What is said of an index file that breaks off, and of indexes that define nothing in the repository.
const BROKEN_INDEX: &str = "breaks off: make the index again";
const EMPTY_INDEX: &str =
    "the code index defines nothing in this repository: make it again, from the top folder";
/// The items nothing uses that are kept, each with its reason.
const EXCEPTIONS: &str = include_str!("unused_exceptions.txt");
/// The mark that ends a type's name before its item's, in a descriptor's last part, as `[Song]name`.
const TYPE_END: char = ']';

/// Why the index may miss an item's use, so that it is listed apart.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Unseen {
    TraitItem,
    EntryPoint,
    TauriCommand,
    SerdeName,
    Conversion,
    NamedElsewhere,
}

impl Unseen {
    fn label(self) -> &'static str {
        match self {
            Unseen::TraitItem => "a trait's item, reached through the trait",
            Unseen::EntryPoint => "an entry point or build script",
            Unseen::TauriCommand => "a Tauri command",
            Unseen::SerdeName => "a name serde reads or writes",
            Unseen::Conversion => "an error's variant made by a conversion, as `?` makes it",
            Unseen::NamedElsewhere => "its name is written elsewhere in the program",
        }
    }
}

/// What a file's lines are: test code, or code whose uses the index may miss, each over its first to last line; and
/// the modules it declares, held in files of their own, that are compiled only for the tests.
#[derive(Default)]
struct FileRegions {
    tests: Vec<RangeInclusive<usize>>,
    unseen: Vec<(RangeInclusive<usize>, Unseen)>,
    test_modules: Vec<String>,
}

impl FileRegions {
    fn lines(spanned: &impl Spanned) -> RangeInclusive<usize> {
        let span = spanned.span();
        span.start().line..=span.end().line
    }

    /// Whether an item is compiled only for the tests or is a test, its lines then put among the tests'.
    fn is_tests(&mut self, attributes: &[Attribute], spanned: &impl Spanned) -> bool {
        let is_tests = is_test_item(attributes);
        if is_tests {
            self.tests.push(FileRegions::lines(spanned));
        }
        is_tests
    }

    fn is_test_line(&self, line: usize) -> bool {
        self.tests.iter().any(|lines| lines.contains(&line))
    }

    fn unseen_at(&self, line: usize) -> Option<Unseen> {
        self.unseen
            .iter()
            .find(|(lines, _)| lines.contains(&line))
            .map(|(_, unseen)| *unseen)
    }
}

/// Whether an attribute's path ends in a name, as `tauri::command` ends in `command`.
fn ends_in(attribute: &Attribute, name: &str) -> bool {
    attribute
        .path()
        .segments
        .last()
        .is_some_and(|segment| segment.ident == name)
}

/// Whether a variant of an error is made by a conversion from its field's type, as thiserror's `#[from]` declares, which
/// `?` calls where the code index sees no use.
fn is_converted_to(variant: &Variant) -> bool {
    let attributes = variant.fields.iter().flat_map(|field| &field.attrs);
    attributes
        .into_iter()
        .any(|attribute| ends_in(attribute, rust_names::FROM))
}

/// Whether a type derives what serde reads or writes it by.
fn is_serde(attributes: &[Attribute]) -> bool {
    attributes
        .iter()
        .filter(|attribute| ends_in(attribute, rust_names::DERIVE))
        .any(|attribute| {
            let derives = attribute
                .meta
                .require_list()
                .map(|list| list.tokens.to_string());
            derives.is_ok_and(|derives| SERDE_DERIVES.iter().any(|name| derives.contains(name)))
        })
}

impl<'tree> Visit<'tree> for FileRegions {
    fn visit_item_mod(&mut self, item: &'tree ItemMod) {
        if !self.is_tests(&item.attrs, item) {
            syn::visit::visit_item_mod(self, item);
        } else if item.content.is_none() {
            self.test_modules.push(item.ident.to_string());
        }
    }

    fn visit_item_fn(&mut self, item: &'tree ItemFn) {
        if self.is_tests(&item.attrs, item) {
            return;
        }
        if item
            .attrs
            .iter()
            .any(|attribute| ends_in(attribute, rust_names::COMMAND))
        {
            self.unseen
                .push((FileRegions::lines(item), Unseen::TauriCommand));
        }
    }

    fn visit_item_impl(&mut self, item: &'tree ItemImpl) {
        if !self.is_tests(&item.attrs, item) {
            syn::visit::visit_item_impl(self, item);
        }
    }

    fn visit_impl_item_fn(&mut self, item: &'tree ImplItemFn) {
        self.is_tests(&item.attrs, item);
    }

    fn visit_item_static(&mut self, item: &'tree ItemStatic) {
        self.is_tests(&item.attrs, item);
    }

    fn visit_item_const(&mut self, item: &'tree ItemConst) {
        self.is_tests(&item.attrs, item);
    }

    fn visit_item_trait(&mut self, item: &'tree ItemTrait) {
        self.unseen
            .push((FileRegions::lines(item), Unseen::TraitItem));
    }

    fn visit_item_struct(&mut self, item: &'tree ItemStruct) {
        if is_serde(&item.attrs) {
            self.unseen
                .push((FileRegions::lines(item), Unseen::SerdeName));
        }
    }

    fn visit_item_enum(&mut self, item: &'tree ItemEnum) {
        if is_serde(&item.attrs) {
            self.unseen
                .push((FileRegions::lines(item), Unseen::SerdeName));
        }
        for variant in item
            .variants
            .iter()
            .filter(|variant| is_converted_to(variant))
        {
            self.unseen
                .push((FileRegions::lines(variant), Unseen::Conversion));
        }
    }
}

/// A place in the code: a file's path from the repository's top folder, and a line.
type Place = (String, usize);

/// What the indexes hold, read together: each symbol's definition, the places that use it, and the symbols that
/// implement a trait's item.
#[derive(Default)]
struct Symbols {
    definitions: BTreeMap<String, Place>,
    uses: BTreeMap<String, Vec<Place>>,
    implementations: BTreeSet<String>,
    files: BTreeSet<String>,
}

impl Symbols {
    /// What the index files named hold, or why the list cannot be read from them.
    fn read(paths: &[String], top: &Path) -> Result<Symbols, String> {
        let mut symbols = Symbols::default();
        for path in paths {
            let bytes = std::fs::read(path).map_err(|_| format!("{path}: {UNREADABLE}"))?;
            let index = read_index(&bytes).ok_or_else(|| format!("{path}: {BROKEN_INDEX}"))?;
            symbols.add(index, top);
        }
        if symbols.definitions.is_empty() {
            return Err(EMPTY_INDEX.to_string());
        }
        Ok(symbols)
    }

    /// Add an index's files, each path made relative to the repository's top folder, a file read once.
    fn add(&mut self, index: Index, top: &Path) {
        let root = index
            .project_root
            .trim_start_matches(FILE_ADDRESS)
            .to_string();
        for document in index.documents {
            let full = Path::new(&root).join(&document.path);
            let Ok(path) = full
                .strip_prefix(top)
                .map(|path| path.display().to_string())
            else {
                continue;
            };
            if !self.files.insert(path.clone()) {
                continue;
            }
            self.implementations.extend(document.implementations);
            for occurrence in document.occurrences {
                let place = (path.clone(), occurrence.line);
                if occurrence.is_definition {
                    self.definitions.entry(occurrence.symbol).or_insert(place);
                } else {
                    self.uses.entry(occurrence.symbol).or_default().push(place);
                }
            }
        }
    }
}

/// The repository's code as the list reads it: each file's regions, how often each name is written in the program's
/// own code, and the modules compiled only for the tests.
#[derive(Default)]
struct Code {
    regions: BTreeMap<String, FileRegions>,
    names: BTreeMap<String, usize>,
    test_modules: TestModules,
}

impl Code {
    /// Read every Rust file the indexes hold, or say which cannot be read.
    fn read(files: &BTreeSet<String>) -> Result<Code, String> {
        let mut code = Code::default();
        for path in files.iter().filter(|path| path.ends_with(RUST_SUFFIX)) {
            let tree = read_tree(path)?;
            let mut regions = FileRegions::default();
            regions.visit_file(&tree);
            if !is_test_file(path) {
                count_program_names(&tree, &mut code.names);
            }
            for name in &regions.test_modules {
                code.test_modules.add(path, name);
            }
            code.regions.insert(path.clone(), regions);
        }
        Ok(code)
    }

    /// Whether a place is the tests' code: a file of tests, a module compiled only for the tests, a test or a
    /// `#[cfg(test)]` item.
    fn is_tests(&self, (path, line): &Place) -> bool {
        is_test_file(path)
            || self.test_modules.has_file(path)
            || self
                .regions
                .get(path)
                .is_some_and(|regions| regions.is_test_line(*line))
    }

    /// Why the index may miss the use of a symbol defined at a place, if it may.
    fn unseen(&self, symbol: &str, (path, line): &Place) -> Option<Unseen> {
        let descriptor = descriptor(symbol);
        if is_entry_point(descriptor) || path.ends_with(BUILD_SCRIPT) {
            return Some(Unseen::EntryPoint);
        }
        let regions = self.regions.get(path)?;
        let named = self.names.get(item_name(descriptor)).copied().unwrap_or(0);
        regions
            .unseen_at(*line)
            .or((named > 1).then_some(Unseen::NamedElsewhere))
    }
}

/// Whether a symbol is an item of a trait's implementation, whose uses the index files under the trait's own item.
fn is_trait_implementation(symbol: &str, symbols: &Symbols) -> bool {
    symbols.implementations.contains(symbol) || descriptor(symbol).contains(TRAIT_IMPLEMENTATION)
}

/// A symbol's descriptor, the path of the item inside its crate.
fn descriptor(symbol: &str) -> &str {
    symbol.splitn(SYMBOL_PARTS, ' ').last().unwrap_or(symbol)
}

/// Whether a descriptor is where a program starts, which nothing in its code need name: its main function or its root
/// module.
fn is_entry_point(descriptor: &str) -> bool {
    let program = descriptor.strip_prefix(PROGRAM_START);
    let is_root = program
        .and_then(|program| program.strip_suffix(MODULE_END))
        .is_some_and(|name| !name.contains(MODULE_END));
    is_root || descriptor.ends_with(ENTRY_POINT)
}

/// The item's own name, the last part of its descriptor.
fn item_name(descriptor: &str) -> &str {
    let trimmed = descriptor.trim_end_matches(DESCRIPTOR_ENDS);
    trimmed.rsplit(DESCRIPTOR_PARTS).next().unwrap_or(trimmed)
}

/// The folder of the crate a file belongs to, the nearest above it holding a crate's file.
fn crate_of(path: &str) -> String {
    Path::new(path)
        .ancestors()
        .skip(1)
        .find(|folder| folder.join(rust_names::MANIFEST).is_file())
        .map_or_else(|| path.to_string(), |folder| folder.display().to_string())
}

/// Whether nothing uses an item, or only tests reach it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Dead {
    Unused,
    TestsOnly,
}

/// What the report says of one item, whether nothing uses it or only tests do, and why the index may miss its use,
/// if it may.
struct Finding {
    said: String,
    dead: Dead,
    unseen: Option<Unseen>,
}

impl Finding {
    /// Whether the item fails the list: nothing uses it, and the index sees every use it could have.
    fn is_failing(&self) -> bool {
        self.dead == Dead::Unused && self.unseen.is_none()
    }
}

/// An item's own name, its type's left out, as `name` of `[Song]name`.
fn own_name(descriptor: &str) -> &str {
    let name = item_name(descriptor);
    name.rsplit(TYPE_END).next().unwrap_or(name)
}

/// What the report says of an item: nothing, where the program uses it.
fn finding(symbol: &str, place: &Place, symbols: &Symbols, code: &Code) -> Option<Finding> {
    let uses: Vec<&Place> = symbols
        .uses
        .get(symbol)
        .map(|uses| uses.iter().filter(|used| *used != place).collect())
        .unwrap_or_default();
    let (said, dead) = if uses.is_empty() {
        (UNUSED.to_string(), Dead::Unused)
    } else if uses.iter().all(|used| code.is_tests(used)) {
        let files: BTreeSet<&str> = uses.iter().map(|(path, _)| path.as_str()).collect();
        let shown: Vec<&str> = files.into_iter().take(PLACES_SHOWN).collect();
        (
            format!("{TESTS_ONLY} {}", shown.join(PLACE_SEPARATOR)),
            Dead::TestsOnly,
        )
    } else {
        return None;
    };
    let unseen = code.unseen(symbol, place);
    let said = match unseen {
        Some(unseen) => format!("{said}; {APART} {}", unseen.label()),
        None => said,
    };
    Some(Finding { said, dead, unseen })
}

/// List each crate's program items that nothing uses or only tests reach, those the index may miss listed apart, and
/// fail where an item nothing uses is kept by no table, or a line of the exceptions table keeps no such item.
pub fn run(arguments: &[String], report: &mut Vec<String>) -> ExitCode {
    let Ok(top) = std::env::current_dir() else {
        return ExitCode::from(FAILED);
    };
    let read = Symbols::read(arguments, &top)
        .and_then(|symbols| Code::read(&symbols.files).map(|code| (symbols, code)));
    let (symbols, code) = match read {
        Ok(read) => read,
        Err(problem) => {
            eprintln!("{problem}");
            return ExitCode::from(FAILED);
        }
    };
    let mut by_crate: BTreeMap<String, BTreeMap<(Option<Unseen>, Place), String>> = BTreeMap::new();
    let mut gate = Gate::new();
    for (symbol, place) in &symbols.definitions {
        let is_program = code.regions.contains_key(&place.0)
            && !code.is_tests(place)
            && !is_trait_implementation(symbol, &symbols);
        let found = is_program.then(|| finding(symbol, place, &symbols, &code));
        let Some(finding) = found.flatten() else {
            continue;
        };
        let line = format!(
            "{}:{}: {}: {}",
            place.0,
            place.1,
            descriptor(symbol),
            finding.said
        );
        if finding.is_failing() {
            gate.weigh(place, descriptor(symbol), &line);
        }
        by_crate
            .entry(crate_of(&place.0))
            .or_default()
            .insert((finding.unseen, place.clone()), line);
    }
    for (crate_folder, lines) in by_crate {
        report.push(format!("{CRATE_HEADING} {crate_folder} {CRATE_HEADING}"));
        report.extend(lines.into_values());
    }
    gate.report(&symbols.files, report)
}

/// The items that fail the list: those nothing uses that no table keeps, and the lines of the exceptions table that
/// keep no such item.
struct Gate {
    kept: Vec<(String, String)>,
    failing: Vec<String>,
    matched: BTreeSet<(String, String)>,
}

impl Gate {
    fn new() -> Gate {
        let mut kept = listed_items(EXCEPTIONS);
        kept.extend(listed_items(LEGACY_USES));
        Gate {
            kept,
            failing: Vec::new(),
            matched: BTreeSet::new(),
        }
    }

    /// Weigh an item nothing uses: kept where a table lists it, else failing with its line of the report.
    fn weigh(&mut self, (path, _): &Place, descriptor: &str, line: &str) {
        let listed = (path.clone(), own_name(descriptor).to_string());
        if self.kept.contains(&listed) {
            self.matched.insert(listed);
        } else {
            self.failing.push(line.to_string());
        }
    }

    /// Add the failing items and the exceptions of the files indexed that keep nothing to the report, and say whether
    /// the list fails.
    fn report(&self, files: &BTreeSet<String>, report: &mut Vec<String>) -> ExitCode {
        let exceptions = listed_items(EXCEPTIONS);
        let stale: Vec<&(String, String)> = exceptions
            .iter()
            .filter(|listed| files.contains(&listed.0) && !self.matched.contains(*listed))
            .collect();
        for (path, name) in &stale {
            report.push(format!("{path}: {name} {STALE_EXCEPTION}"));
        }
        if !self.failing.is_empty() {
            report.push(format!("{} {REMOVE}:", self.failing.len()));
            report.extend(self.failing.iter().cloned());
        }
        if stale.is_empty() && self.failing.is_empty() {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(REPORTED)
        }
    }
}
