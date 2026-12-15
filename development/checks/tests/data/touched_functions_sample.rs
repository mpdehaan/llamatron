// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A sample of Rust for the test of the check of touched functions: each function the check must report has the comment
//! `flagged` on its first line.

fn four_parameters(first: i64, second: i64, third: i64, fourth: i64) -> i64 {
    first + second + third + fourth
}

fn five_parameters(first: i64, second: i64, third: i64, fourth: i64, fifth: i64) -> i64 { // flagged
    first + second + third + fourth + fifth
}

#[expect(clippy::too_many_arguments, reason = "a timing path's allowance, measured")]
fn five_parameters_allowed(first: i64, second: i64, third: i64, fourth: i64, fifth: i64) -> i64 {
    first + second + third + fourth + fifth
}

fn a_bare_yes(page: &Page) { // flagged
    page.draw(true);
}

fn a_variant_of_yes() -> Option<bool> {
    Some(true)
}

fn a_value_stored(flag: &AtomicBool, shown: &Cell<bool>) -> AtomicBool {
    flag.store(true, Ordering::Relaxed);
    shown.set(false);
    AtomicBool::new(false)
}

fn a_file_opened_to_add_to(options: &mut std::fs::OpenOptions) {
    options.create(true).append(true);
}

fn three_deep(rows: &[Vec<i64>]) -> i64 {
    let mut total = 0;
    for row in rows {
        for cell in row {
            if *cell > 0 {
                total += cell;
            }
        }
    }
    total
}

fn four_deep(rows: &[Vec<i64>]) -> i64 { // flagged
    let mut total = 0;
    for row in rows {
        for cell in row {
            if *cell > 0 {
                if *cell < 10 {
                    total += cell;
                }
            }
        }
    }
    total
}

fn an_else_if_chain_stays_level(value: i64) -> i64 {
    for _ in 0..1 {
        if value > 2 {
            if value > 3 {
                return 3;
            } else if value > 4 {
                return 4;
            } else if value > 5 {
                return 5;
            }
        }
    }
    0
}

fn a_yes_labelled_by_a_let(page: &Page) { // flagged
    let dim = true;
    page.draw(dim);
}

fn a_yes_worked_out(page: &Page, count: usize) {
    let dim = count > LIMIT;
    page.draw(dim);
}

fn three_working_steps(notes: &[Note]) -> Vec<String> {
    notes
        .iter()
        .filter(|note| note.is_loud())
        .map(|note| note.name())
        .filter(|name| !name.is_empty())
        .collect()
}

fn four_working_steps(notes: &[Note]) -> Vec<String> { // flagged
    notes
        .iter()
        .filter(|note| note.is_loud())
        .map(|note| note.name())
        .filter(|name| !name.is_empty())
        .map(|name| name.to_uppercase())
        .collect()
}

fn a_half_finished_chain(notes: &[Note]) -> usize { // flagged
    let entries = notes.iter();
    entries.count()
}

impl Sample {
    fn method_with_self_and_four(&self, first: i64, second: i64, third: i64, fourth: i64) -> i64 { // flagged
        first + second + third + fourth
    }
}
