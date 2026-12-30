// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests made of the functions that check them: one of a function, or one of a function for each item of a list.

use std::any::type_name;

use libtest_mimic::Trial;

/// The test that a function checks, named by the function's modules and its name.
pub(crate) fn test<Check: Fn() + Send + 'static>(check: Check) -> Trial {
    let check_and_pass = move || {
        check();
        Ok(())
    };
    Trial::test(function_path::<Check>(), check_and_pass)
}

/// A test for each item of a list, all checked by one function: named by the function's modules, its name and the item's.
pub(crate) fn test_of_each<Item, Check>(
    items: Vec<Item>,
    item_name: impl Fn(&Item) -> String,
    check: Check,
) -> Vec<Trial>
where
    Item: Send + 'static,
    Check: Fn(&Item) + Copy + Send + 'static,
{
    let test_of = |item: Item| {
        let name = format!("{}::{}", function_path::<Check>(), without_spaces(&item_name(&item)));
        let check_and_pass = move || {
            check(&item);
            Ok(())
        };
        Trial::test(name, check_and_pass)
    };
    items.into_iter().map(test_of).collect()
}

/// A function's modules and its name, without its crate's.
fn function_path<Function>() -> &'static str {
    let path = type_name::<Function>();
    path.split_once("::").map_or(path, |(_, in_crate)| in_crate)
}

/// A name with each mark and space that is no letter and no digit as an underscore, so that a tool that divides a line
/// at its spaces reads the name whole.
fn without_spaces(name: &str) -> String {
    name.chars().map(|letter| if letter.is_alphanumeric() { letter } else { '_' }).collect()
}
