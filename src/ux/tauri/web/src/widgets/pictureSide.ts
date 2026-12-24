// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The measures the drawings of an instrument's parts are placed by.
import { tokenOf } from './tokens';

/** A half: the middle of a box, a band or a line. */
export const HALF = 0.5;

/** The style sheet's token of the parts a drawing's width and its height are counted in, written from the Rust. */
const SIDE_TOKEN = '--part-picture-side';

/** The parts a drawing's width and its height are counted in. */
export const pictureSide = () => tokenOf(SIDE_TOKEN);
