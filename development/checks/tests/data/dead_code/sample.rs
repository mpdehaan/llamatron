// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The list of dead code's sample, whose code index its test writes; the lines' numbers are the index's.
pub fn unused() {}
pub fn used_by_tests() {}
pub fn used() {}
pub fn caller() {
    used();
}
pub trait Shape {
    fn area(&self);
}
#[cfg(test)]
mod tests {
    fn reach() {
        super::used_by_tests();
    }
}
pub enum SampleError {
    Converted(#[from] std::io::Error),
}
