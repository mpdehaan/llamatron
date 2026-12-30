// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tells a program's options from its other arguments.

use crate::constants::allowed_programs::OPTION_START;
use crate::constants::worktrees::OPTIONS_END;

/// The letters of an option of one letter or of a group of them, such as `-i` or `-Ei`; none of another word.
pub(super) fn letters_of(word: &str) -> &str {
    let letters = word.strip_prefix(OPTION_START).unwrap_or_default();
    if letters.starts_with(char::is_alphabetic) {
        letters
    } else {
        ""
    }
}

/// Whether an option is among the arguments, alone, with its value after a `=`, or, where it is one letter, in a group.
pub(super) fn has_option(arguments: &[String], option: &str) -> bool {
    let letter = Some(letters_of(option)).filter(|letters| letters.len() == 1);
    arguments.iter().any(|argument| {
        let name = argument.split('=').next().unwrap_or_default();
        name == option || letter.is_some_and(|letter| letters_of(argument).contains(letter))
    })
}

/// Whether an option takes the word after it as its value: it is one of those that do, or a group of letters that ends
/// with one, such as the `-euo` of `bash -euo pipefail`.
fn takes_value(option: &str, value_options: &[&str]) -> bool {
    value_options.iter().any(|value_option| {
        let letter = letters_of(value_option);
        option == *value_option || (letter.len() == 1 && letters_of(option).ends_with(letter))
    })
}

/// A program's arguments up to its first word that is no option, each option that takes a value with that value, and
/// the arguments from that word on. `-` alone is no option, since it names standard input.
pub(super) fn split_options<'arguments>(
    arguments: &'arguments [String],
    value_options: &[&str],
) -> (&'arguments [String], &'arguments [String]) {
    let mut count = 0;
    while let Some(option) = arguments.get(count) {
        let is_option = option.len() > 1 && option.starts_with(OPTION_START);
        if !is_option {
            break;
        }
        count += 1 + usize::from(takes_value(option, value_options));
        if option == OPTIONS_END {
            break;
        }
    }
    arguments.split_at(count.min(arguments.len()))
}

/// The word after an option.
pub(super) fn value_of<'arguments>(
    arguments: &'arguments [String],
    option: &str,
) -> Option<&'arguments str> {
    let at = arguments.iter().position(|word| word == option)?;
    arguments.get(at + 1).map(String::as_str)
}

/// The arguments that are no option and no value of one, and every one after `--`.
pub(super) fn plain_arguments<'arguments>(
    arguments: &'arguments [String],
    value_options: &[&str],
) -> Vec<&'arguments str> {
    let mut plain = Vec::new();
    let mut rest = arguments;
    while !rest.is_empty() {
        let (options, after) = split_options(rest, value_options);
        if options.last().is_some_and(|option| option == OPTIONS_END) {
            plain.extend(after.iter().map(String::as_str));
            break;
        }
        let Some((first, others)) = after.split_first() else {
            break;
        };
        plain.push(first.as_str());
        rest = others;
    }
    plain
}
