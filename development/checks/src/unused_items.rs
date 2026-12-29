// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The check of public items that nothing uses (.claude/core/CODE.md, "The code"). The compiler warns of an unused item
//! only while the item is private to its crate; a `pub` constant, function or type that nothing uses passes it
//! silently. This check reads every Rust file of `src/` and `development/`, gathers each `pub` item (a constant, a
//! static, a function, a type, a trait, and an inherent impl's constant or function), and follows, item by item, the
//! names each item holds, inside macros and inline format arguments included, from the items always in use: every item
//! that is not public, a program's entry point, a macro, and the items of the tests.
//!
//! A public item is in use where an item in use names it, so that an item only an unused item names is unused too. A
//! name means the item of the file it is written in where that file defines an item of that name, and otherwise every
//! public item of that name; an item naming itself, as its own impl block does, keeps itself in use no longer; and a
//! function is named only where the name is not a path's segment, a field's name or a field read, so that a module or a
//! field sharing its name does not keep it in use. With files named, it reads only those, as its test does.
//!
//! Only the program's own code and the development tools keep a program's item in use: an item of a file of tests, or
//! of a `#[cfg(test)]` module of a program's file, keeps only the tests' own helpers in use, since what only tests use
//! is obsolete (BLD4).

use std::collections::{BTreeMap, BTreeSet};
use std::process::ExitCode;

use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens;
use syn::{ImplItem, Item, Visibility};

use crate::mentions::{imported, is_module_file, mentions_in, Mention, NameReach, OWNED};
use crate::{
    every_rust_file, is_test_file, is_test_only, rust_names, type_name, FAILED, REPORTED,
    RUST_SUFFIX, SAMPLES, UNPARSED, UNREADABLE,
};

/// What a report says of an item that nothing in use names.
const NAMED_NOWHERE: &str = "is named by nothing in use: remove it";

/// An item by its file and its name, an impl block's item's name written after its type's, as `Canvas::new`.
type ItemKey = (String, String);
/// The name an impl block's items call its type by.
pub(crate) const SELF_TYPE: &str = "Self";

/// An item's own name, its type's left out.
fn bare_name(name: &str) -> &str {
    name.rsplit(OWNED).next().unwrap_or(name)
}

/// An item whose names keep others in use: its file and name, whether it is test code, and the names it holds.
struct User {
    key: ItemKey,
    in_tests: bool,
    mentions: Vec<Mention>,
}

/// A public item: its line, whether it is a function, the type whose impl block holds it, where one does, and whether
/// it is built for the tests alone.
struct Definition {
    line: usize,
    is_function: bool,
    owner: Option<String>,
    in_tests: bool,
}

/// Whether an item is built for the tests alone, by a `cfg` of its own naming the tests: `#[cfg(test)]`, or
/// `#[cfg(any(test, feature = "testing"))]`. Only the item's own outer attributes are read, each a mark and its group,
/// before its body.
fn is_built_for_tests(tokens: &TokenStream) -> bool {
    let tokens: Vec<TokenTree> = tokens.clone().into_iter().collect();
    let attributes = tokens
        .iter()
        .take_while(|token| !matches!(token, TokenTree::Ident(_)));
    attributes
        .filter_map(|token| match token {
            TokenTree::Group(group) => Some(group.stream().to_string()),
            _ => None,
        })
        .any(|text| text.starts_with(rust_names::CFG) && text.contains(rust_names::TEST))
}

/// Everything read: the public items, the items that hold names, each file's own top-level names, the module each
/// file imports a name from, by the name, and the types each file imports under another name.
#[derive(Default)]
struct Workspace {
    definitions: BTreeMap<ItemKey, Definition>,
    users: Vec<User>,
    own_names: BTreeMap<String, BTreeSet<String>>,
    imports: BTreeMap<String, BTreeMap<String, String>>,
    aliases: BTreeMap<String, BTreeMap<String, String>>,
}

/// Each type a file imports under another name, as `use crate::drawn::Drawing as Picture;`, by that name: wherever the
/// `use` stands, in a function's body too. A cast, `as usize`, names no type of the program's and is passed over.
fn aliases_in(tokens: TokenStream, aliases: &mut BTreeMap<String, String>) {
    let tokens: Vec<TokenTree> = tokens.into_iter().collect();
    for (place, token) in tokens.iter().enumerate() {
        match token {
            TokenTree::Ident(word) if word == rust_names::AS => {
                aliases.extend(alias_at(&tokens, place));
            }
            TokenTree::Group(group) => aliases_in(group.stream(), aliases),
            _ => {}
        }
    }
}

/// The type a file imports under another name at an `as`, by that name; none for a cast.
fn alias_at(tokens: &[TokenTree], place: usize) -> Option<(String, String)> {
    let real = place.checked_sub(1).and_then(|at| tokens.get(at));
    match (real, tokens.get(place + 1)) {
        (Some(TokenTree::Ident(real)), Some(TokenTree::Ident(alias)))
            if alias.to_string().starts_with(char::is_uppercase) =>
        {
            Some((alias.to_string(), real.to_string()))
        }
        _ => None,
    }
}

/// The names in a stream of tokens, counted, for the list of dead code.
fn count_names(tokens: TokenStream, counts: &mut BTreeMap<String, usize>) {
    let mut mentions = Vec::new();
    mentions_in(tokens, &mut mentions);
    for mention in mentions {
        *counts.entry(mention.name).or_default() += 1;
    }
}

/// Count the names of a program's file, its `#[cfg(test)]` modules left out.
pub(crate) fn count_program_names(tree: &syn::File, counts: &mut BTreeMap<String, usize>) {
    for item in &tree.items {
        let is_tests = matches!(item, Item::Mod(module) if is_test_only(&module.attrs));
        if !is_tests {
            count_names(item.to_token_stream(), counts);
        }
    }
}

/// An item's name and whether it is public, for the items that are named: a constant, a static, a function, a type,
/// an enum, a type alias or a trait.
fn named_item(item: &Item) -> Option<(&syn::Ident, &Visibility, bool)> {
    match item {
        Item::Const(constant) => Some((&constant.ident, &constant.vis, false)),
        Item::Static(value) => Some((&value.ident, &value.vis, false)),
        Item::Fn(function) => Some((&function.sig.ident, &function.vis, true)),
        Item::Struct(structure) => Some((&structure.ident, &structure.vis, false)),
        Item::Enum(enumeration) => Some((&enumeration.ident, &enumeration.vis, false)),
        Item::Type(alias) => Some((&alias.ident, &alias.vis, false)),
        Item::Trait(definition) => Some((&definition.ident, &definition.vis, false)),
        _ => None,
    }
}

/// An impl block's constant or function: its name, whether it is public, and whether it is a function.
fn inherent_item(inner: &ImplItem) -> Option<(&syn::Ident, &Visibility, bool)> {
    match inner {
        ImplItem::Const(constant) => Some((&constant.ident, &constant.vis, false)),
        ImplItem::Fn(function) => Some((&function.sig.ident, &function.vis, true)),
        _ => None,
    }
}

/// Whether an item is one the check reads: public, and no program's entry point.
fn is_public_item(name: &syn::Ident, visibility: &Visibility) -> bool {
    matches!(visibility, Visibility::Public(_)) && name != rust_names::MAIN
}

impl Workspace {
    /// Add an item that holds names, under its own key.
    fn hold(&mut self, key: ItemKey, in_tests: bool, tokens: TokenStream) {
        let mut mentions = Vec::new();
        mentions_in(tokens, &mut mentions);
        self.users.push(User {
            key,
            in_tests,
            mentions,
        });
    }

    /// Read a file's items, a module's within it included.
    fn read_items(&mut self, path: &str, items: &[Item], in_tests: bool) {
        for item in items {
            self.read_item(path, item, in_tests);
        }
    }

    /// Read one item: what it defines, and the names it holds under the item they belong to.
    fn read_item(&mut self, path: &str, item: &Item, in_tests: bool) {
        let key = |name: String| (path.to_string(), name);
        let in_tests = in_tests || is_built_for_tests(&item.to_token_stream());
        if let Some((name, visibility, is_function)) = named_item(item) {
            let line = name.span().start().line;
            let definition = Definition {
                line,
                is_function,
                owner: None,
                in_tests,
            };
            if is_public_item(name, visibility) {
                self.definitions.insert(key(name.to_string()), definition);
            }
            self.own_names
                .entry(path.to_string())
                .or_default()
                .insert(name.to_string());
            self.hold(key(name.to_string()), in_tests, item.to_token_stream());
            return;
        }
        match item {
            Item::Mod(module) => {
                let tests = in_tests || is_test_only(&module.attrs);
                let inner = module
                    .content
                    .as_ref()
                    .map_or(&[][..], |(_, items)| items.as_slice());
                self.read_items(path, inner, tests);
            }
            Item::Impl(block) => self.read_impl(path, block, in_tests),
            Item::Use(used) => {
                imported(
                    &used.tree,
                    None,
                    self.imports.entry(path.to_string()).or_default(),
                );
            }
            Item::ExternCrate(_) => {}
            _ => self.hold(key(String::new()), in_tests, item.to_token_stream()),
        }
    }

    /// Read an impl block: an inherent one's public constants and functions each defined and holding its own names,
    /// the rest of the block's names held by the type it is for.
    fn read_impl(&mut self, path: &str, block: &syn::ItemImpl, in_tests: bool) {
        let type_name = type_name(&block.self_ty).unwrap_or_default();
        let owner = (path.to_string(), type_name.clone());
        let is_inherent = block.trait_.is_none();
        for inner in &block.items {
            let in_tests = in_tests || is_built_for_tests(&inner.to_token_stream());
            let holder = match inherent_item(inner).filter(|_| is_inherent) {
                Some((name, visibility, is_function)) if is_public_item(name, visibility) => {
                    let key = (
                        path.to_string(),
                        [type_name.as_str(), OWNED, &name.to_string()].concat(),
                    );
                    let line = name.span().start().line;
                    let owner = Some(type_name.clone());
                    let definition = Definition {
                        line,
                        is_function,
                        owner,
                        in_tests,
                    };
                    self.definitions.insert(key.clone(), definition);
                    key
                }
                _ => owner.clone(),
            };
            self.hold(holder, in_tests, inner.to_token_stream());
        }
        for bounds in [
            block.generics.to_token_stream(),
            block.generics.where_clause.to_token_stream(),
        ] {
            self.hold(owner.clone(), in_tests, bounds);
        }
        self.hold(owner, in_tests, block.self_ty.to_token_stream());
    }

    /// The public items a name in an item means, of those it can reach: a name reached
    /// plainly, the file's own where it defines one, else those of the module the file imports it from; a name reached
    /// by a path from a type, that type's own (`Self` the type of the item's impl block); from a module, those of the
    /// module; and where no item of that module has the name, or a method is called, every public item of the name.
    fn meant<'a>(
        &'a self,
        by_name: &'a BTreeMap<&str, Vec<&ItemKey>>,
        user: &'a ItemKey,
        mention: &'a Mention,
    ) -> Vec<&'a ItemKey> {
        let path = user.0.as_str();
        let self_type = user.1.split(OWNED).next().unwrap_or_default();
        let aliases = self.aliases.get(path);
        let real = |name: &'a str| -> &'a str {
            aliases
                .and_then(|names| names.get(name))
                .map_or(name, String::as_str)
        };
        let mention_name = real(mention.name.as_str());
        let named = by_name.get(mention_name).map_or(&[][..], Vec::as_slice);
        let candidates: Vec<&ItemKey> = named
            .iter()
            .copied()
            .filter(|key| self.is_reachable(key, mention))
            .collect();
        let is_own = self
            .own_names
            .get(path)
            .is_some_and(|names| names.contains(mention_name));
        let module = match &mention.reach {
            NameReach::Plain if is_own => {
                return candidates.into_iter().filter(|key| key.0 == path).collect();
            }
            NameReach::Plain => self
                .imports
                .get(path)
                .and_then(|names| names.get(mention_name))
                .map(String::as_str),
            NameReach::Path(qualifier) => qualifier.as_deref().map(real),
            NameReach::Method => None,
        };
        match module {
            None => candidates,
            Some(SELF_TYPE) => self.owned_by(candidates, self_type),
            Some(type_name) if type_name.starts_with(char::is_uppercase) => {
                self.owned_by(candidates, type_name)
            }
            Some(module) => self.of_module(candidates, module),
        }
    }

    /// Whether a name, as it is reached, can mean an item: an impl block's item only by a path or as a method, only a
    /// function as a method, and a function only where the name can be a function's.
    fn is_reachable(&self, key: &ItemKey, mention: &Mention) -> bool {
        let Some(item) = self.definitions.get(key) else {
            return false;
        };
        let reachable = match mention.reach {
            NameReach::Plain => item.owner.is_none(),
            NameReach::Method => item.owner.is_some() && item.is_function,
            NameReach::Path(_) => true,
        };
        reachable && (mention.is_callable || !item.is_function)
    }

    /// The items among some that a type's impl blocks hold.
    fn owned_by<'a>(&self, candidates: Vec<&'a ItemKey>, type_name: &str) -> Vec<&'a ItemKey> {
        let owner = |key: &&ItemKey| {
            self.definitions
                .get(*key)
                .and_then(|item| item.owner.as_deref())
        };
        candidates
            .into_iter()
            .filter(|key| owner(key) == Some(type_name))
            .collect()
    }

    /// The items among some that no impl block holds, those of a module's file where it has any.
    fn of_module<'a>(&self, candidates: Vec<&'a ItemKey>, module: &str) -> Vec<&'a ItemKey> {
        let is_free = |key: &&ItemKey| {
            self.definitions
                .get(*key)
                .is_some_and(|item| item.owner.is_none())
        };
        let free: Vec<&ItemKey> = candidates.into_iter().filter(is_free).collect();
        let in_module: Vec<&ItemKey> = free
            .iter()
            .copied()
            .filter(|key| is_module_file(&key.0, module))
            .collect();
        if in_module.is_empty() {
            free
        } else {
            in_module
        }
    }

    /// The public items in use: from the items always in use (each item not public, a test among them), each item an
    /// item in use names, but itself, a test's names keeping only the tests' own helpers in use.
    fn in_use(&self) -> BTreeSet<ItemKey> {
        let mut by_name: BTreeMap<&str, Vec<&ItemKey>> = BTreeMap::new();
        for key in self.definitions.keys() {
            by_name.entry(bare_name(&key.1)).or_default().push(key);
        }
        let mut users_of: BTreeMap<&ItemKey, Vec<&User>> = BTreeMap::new();
        for user in &self.users {
            users_of.entry(&user.key).or_default().push(user);
        }
        let mut alive: BTreeSet<ItemKey> = BTreeSet::new();
        let mut waiting: Vec<&User> = self
            .users
            .iter()
            .filter(|user| !self.definitions.contains_key(&user.key))
            .collect();
        while let Some(user) = waiting.pop() {
            for key in self.kept_in_use(&by_name, user) {
                if alive.insert(key.clone()) {
                    waiting.extend(users_of.get(key).into_iter().flatten().copied());
                }
            }
        }
        alive
    }

    /// The public items an item's names keep in use: each item a name means but the item itself, a test's names only
    /// the tests' own helpers.
    fn kept_in_use<'a>(
        &'a self,
        by_name: &'a BTreeMap<&str, Vec<&ItemKey>>,
        user: &'a User,
    ) -> Vec<&'a ItemKey> {
        let counts = |key: &&ItemKey| {
            **key != user.key && (!user.in_tests || self.definitions[*key].in_tests)
        };
        let meant = user
            .mentions
            .iter()
            .flat_map(|mention| self.meant(by_name, &user.key, mention));
        meant.filter(counts).collect()
    }
}

/// Read one file into the workspace.
fn read_file(path: &str, workspace: &mut Workspace) -> Result<(), String> {
    let text = std::fs::read_to_string(path).map_err(|_| format!("{path}: {UNREADABLE}"))?;
    let tree =
        syn::parse_file(&text).map_err(|problem| format!("{path}: {UNPARSED}: {problem}"))?;
    workspace.read_items(path, &tree.items, is_test_file(path));
    aliases_in(
        tree.to_token_stream(),
        workspace.aliases.entry(path.to_string()).or_default(),
    );
    Ok(())
}

/// Report every public item that nothing in use names, and fail where there is one or a file cannot be read.
pub fn run(arguments: &[String], report: &mut Vec<String>) -> ExitCode {
    let mut workspace = Workspace::default();
    let files: Vec<String> = if arguments.is_empty() {
        every_rust_file()
            .into_iter()
            .filter(|path| !path.starts_with(SAMPLES))
            .collect()
    } else {
        arguments.to_vec()
    };
    let mut unreadable = false;
    for path in files.iter().filter(|path| path.ends_with(RUST_SUFFIX)) {
        if let Err(problem) = read_file(path, &mut workspace) {
            eprintln!("{problem}");
            unreadable = true;
        }
    }
    let mut reported = false;
    let alive = workspace.in_use();
    for (key, definition) in &workspace.definitions {
        if !alive.contains(key) {
            report.push(format!(
                "{}:{}: {} {NAMED_NOWHERE}",
                key.0, definition.line, key.1
            ));
            reported = true;
        }
    }
    if unreadable {
        ExitCode::from(FAILED)
    } else if reported {
        ExitCode::from(REPORTED)
    } else {
        ExitCode::SUCCESS
    }
}
