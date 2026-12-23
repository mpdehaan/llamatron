// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A measure the page's code reads from its style sheets, where the Rust writes it (generated/measures.css).

/** A number a token of the style sheets stands for. */
export const tokenOf = (name: string) => Number(getComputedStyle(document.documentElement).getPropertyValue(name));
