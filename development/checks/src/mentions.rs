// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The names some code holds and how each is reached, by which a check tells which item of which file a name means:
//! plainly, by a path from a module or a type, or as a method, with the module each file imports a name from.

use std::collections::BTreeMap;

use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};

use crate::{rust_names, RUST_SUFFIX};

/// The marks around an inline format argument's name, as in `"{name}"` or `"{name:>4}"`.
const ARGUMENT_OPEN: char = '{';
const ARGUMENT_ENDS: [char; 2] = ['}', ':'];
/// The marks around a name that say it is no function's: a path's separator or a field's type after it, a field read
/// before it; and the turbofish's mark after a path's separator, where it is a function's after all.
const PATH_MARK: char = ':';
const FIELD_READ: char = '.';
const TURBOFISH: char = '<';
/// The mark between the names of a path, and between a type's name and its item's in a check's keys.
pub(crate) const OWNED: &str = "::";

/// How a name is reached: plainly; by a path, from the module or type written before it where one is; or as a method.
pub(crate) enum NameReach {
    Plain,
    Path(Option<String>),
    Method,
}

/// One name an item holds, whether it can be a function's (no path's segment, field's name or field read), and how
/// it is reached.
pub(crate) struct Mention {
    pub(crate) name: String,
    pub(crate) is_callable: bool,
    pub(crate) reach: NameReach,
}

/// How the name at a place is reached: by a path after `::`, its module or type the name before that; as a method
/// after `.`; else plainly.
fn reach_at(tokens: &[TokenTree], place: usize) -> NameReach {
    let before = |back: usize| place.checked_sub(back);
    if follows_a_dot(tokens, place) {
        return NameReach::Method;
    }
    if !before(1).is_some_and(|at| is_punct_at(tokens, at, PATH_MARK)) {
        return NameReach::Plain;
    }
    let qualifier = before(OWNED.len() + 1).and_then(|at| match tokens.get(at) {
        Some(TokenTree::Ident(name)) => Some(name.to_string()),
        _ => None,
    });
    NameReach::Path(qualifier)
}

/// Whether a file is a module of a name: `name.rs`, or `name/mod.rs`.
pub(crate) fn is_module_file(path: &str, module: &str) -> bool {
    let separator = std::path::MAIN_SEPARATOR_STR;
    path.ends_with(&[separator, module, RUST_SUFFIX].concat())
        || path.ends_with(&[separator, module, separator, rust_names::MOD_FILE].concat())
}

/// Each name a `use` tree imports, by the module or type it is imported from.
pub(crate) fn imported(
    tree: &syn::UseTree,
    from: Option<String>,
    names: &mut BTreeMap<String, String>,
) {
    match tree {
        syn::UseTree::Path(path) => imported(&path.tree, Some(path.ident.to_string()), names),
        syn::UseTree::Name(name) => {
            if let Some(from) = from {
                names.insert(name.ident.to_string(), from);
            }
        }
        syn::UseTree::Group(group) => {
            for each in &group.items {
                imported(each, from.clone(), names);
            }
        }
        syn::UseTree::Rename(_) | syn::UseTree::Glob(_) => {}
    }
}

/// Each name a stream of tokens holds, its groups' and its string literals' format arguments included.
pub(crate) fn mentions_in(tokens: TokenStream, mentions: &mut Vec<Mention>) {
    let tokens: Vec<TokenTree> = tokens.into_iter().collect();
    for (place, token) in tokens.iter().enumerate() {
        match token {
            TokenTree::Ident(name) => mentions.push(Mention {
                name: name.to_string(),
                is_callable: is_callable_at(&tokens, place),
                reach: reach_at(&tokens, place),
            }),
            TokenTree::Group(group) => mentions_in(group.stream(), mentions),
            TokenTree::Literal(literal) => arguments_in(&literal.to_string(), mentions),
            TokenTree::Punct(_) => {}
        }
    }
}

/// Whether the name at a place can be a function's: not followed by a path's separator (but for a turbofish) or a
/// field's type, nor a field read that no call follows, a call's turbofish before it or not.
fn is_callable_at(tokens: &[TokenTree], place: usize) -> bool {
    let is_punct = |at: usize, mark: char| is_punct_at(tokens, at, mark);
    let is_called = matches!(tokens.get(place + 1), Some(TokenTree::Group(group))
        if group.delimiter() == Delimiter::Parenthesis);
    let names_types = is_punct(place + 1, PATH_MARK) && is_turbofish(tokens, place + 1);
    let before_path = is_punct(place + 1, PATH_MARK) && !names_types;
    let field_read = follows_a_dot(tokens, place) && !is_called && !names_types;
    !before_path && !field_read
}

/// Whether the name at a place follows a dot that reads a field or calls a method, not the last dot of a range or of
/// the value a struct takes its other fields from, `..BASE`.
fn follows_a_dot(tokens: &[TokenTree], place: usize) -> bool {
    let dots = (0..place)
        .rev()
        .take_while(|at| is_punct_at(tokens, *at, FIELD_READ));
    dots.count() == 1
}

/// Whether the token at a place is a mark.
fn is_punct_at(tokens: &[TokenTree], place: usize, mark: char) -> bool {
    matches!(tokens.get(place), Some(TokenTree::Punct(punct)) if punct.as_char() == mark)
}

/// Whether a path's separator at a place opens a turbofish, `::<`.
fn is_turbofish(tokens: &[TokenTree], place: usize) -> bool {
    let joined = matches!(tokens.get(place), Some(TokenTree::Punct(punct)) if punct.spacing() == Spacing::Joint);
    let opens = matches!(tokens.get(place + OWNED.len()), Some(TokenTree::Punct(punct)) if punct.as_char() == TURBOFISH);
    joined && opens
}

/// Each inline format argument's name in a string literal, such as `name` in `"{name:>4}"`.
fn arguments_in(literal: &str, mentions: &mut Vec<Mention>) {
    for (at, _) in literal.match_indices(ARGUMENT_OPEN) {
        let rest = &literal[at + ARGUMENT_OPEN.len_utf8()..];
        let length = rest
            .find(|character: char| !(character.is_alphanumeric() || character == '_'))
            .unwrap_or(rest.len());
        if length > 0 && rest[length..].starts_with(ARGUMENT_ENDS) {
            let name = rest[..length].to_string();
            mentions.push(Mention {
                name,
                is_callable: true,
                reach: NameReach::Plain,
            });
        }
    }
}
