// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Chains written as JSON, their windows inline: each work counted, with the keys its stretches were heard in and how
//! many figures it has, then for each family and width how many windows there are, how many of them offer a choice,
//! and every window with what follows it, the most used first. The figures themselves are never written, only what
//! follows what.

use llamatron_math::Rational;
use llamatron_model::file::data::json::{json, json_with_inline_lists};
use llamatron_model::file::data::Data;

use crate::chains::{Chain, Element, FamilyChains, Value};
use crate::figures::{Figure, Figures};
use crate::names::{
    CHAINS, CHOICES, COUNT, FAMILIES, FAMILY, FROM, KEY, KEYS, NEXT, TO, WIDTH, WIDTHS, WINDOW,
    WINDOWS, WORK, WORKS,
};

/// One score read: its name, from its file's, and its figures.
pub(crate) struct Work {
    pub(crate) name: String,
    pub(crate) figures: Figures,
}

/// What chains are written from: the works they were counted from and their chains, added together.
pub(crate) struct Dumped<'a> {
    pub(crate) works: &'a [Work],
    pub(crate) families: &'a [FamilyChains],
}

/// The chains as a JSON document: each work with the keys its stretches were heard in and how many figures it has,
/// then the chains.
pub(crate) fn dump_chains(dumped: &Dumped<'_>) -> String {
    let works = dumped.works.iter().map(work_data);
    let families = dumped.families.iter().map(family_data);
    json_with_inline_lists(&Data::Map(vec![
        (text(WORKS), Data::List(works.collect())),
        (text(FAMILIES), Data::List(families.collect())),
    ]))
}

fn work_data(work: &Work) -> Data {
    let keys = work.figures.keys.iter().map(|stretch| {
        map(vec![
            (FROM, number(stretch.from)),
            (TO, number(stretch.to)),
            (
                KEY,
                Data::List(vec![text(&stretch.key.root), text(&stretch.key.kind)]),
            ),
        ])
    });
    map(vec![
        (WORK, text(&work.name)),
        (KEYS, Data::List(keys.collect())),
        (COUNT, whole(work.figures.figures.len())),
    ])
}

/// The figures, one bar a line, each line the bar's number and its figures inline, for checking a reading against the
/// score.
pub(crate) fn figures_by_bar(figures: &[Figure]) -> Vec<(i128, String)> {
    let mut bars: Vec<(i128, Vec<Data>)> = Vec::new();
    for figure in figures {
        let data = Data::List(vec![
            text(&figure.chord),
            text(&figure.key_degree),
            number(figure.length),
            number(figure.step),
        ]);
        match bars.last_mut() {
            Some((bar, list)) if *bar == figure.bar => list.push(data),
            _ => bars.push((figure.bar, vec![data])),
        }
    }
    bars.into_iter()
        .map(|(bar, list)| (bar, json(&Data::List(list))))
        .collect()
}

fn family_data(family: &FamilyChains) -> Data {
    map(vec![
        (FAMILY, text(family.family.word())),
        (
            WIDTHS,
            Data::List(family.chains.iter().map(chain_data).collect()),
        ),
    ])
}

fn chain_data(chain: &Chain) -> Data {
    let windows = chain
        .windows_by_use()
        .into_iter()
        .map(|(window, followers)| {
            let next = followers
                .iter()
                .map(|(element, count)| Data::List(vec![element_data(element), whole(*count)]));
            map(vec![
                (
                    WINDOW,
                    Data::List(window.iter().map(element_data).collect()),
                ),
                (NEXT, Data::List(next.collect())),
            ])
        });
    map(vec![
        (WIDTH, whole(chain.width)),
        (WINDOWS, whole(chain.windows.len())),
        (CHOICES, whole(chain.choice_count())),
        (CHAINS, Data::List(windows.collect())),
    ])
}

fn element_data(element: &Element) -> Data {
    Data::List(element.iter().map(value_data).collect())
}

fn value_data(value: &Value) -> Data {
    match value {
        Value::Text(value) => text(value),
        Value::Number(value) => number(*value),
    }
}

fn map(pairs: Vec<(&str, Data)>) -> Data {
    Data::Map(
        pairs
            .into_iter()
            .map(|(key, value)| (text(key), value))
            .collect(),
    )
}

fn text(value: &str) -> Data {
    Data::Text(value.to_string())
}

fn whole(value: usize) -> Data {
    Data::Whole(value as i128)
}

/// A number as a whole number where it is one, and as its fraction's text, such as 1/2, where it is not.
fn number(value: Rational) -> Data {
    if value.is_whole() {
        Data::Whole(value.numerator())
    } else {
        text(&value.to_string())
    }
}
