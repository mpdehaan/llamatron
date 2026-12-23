// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A description Rust sends anew made of the very parts shown before wherever they are the same, so that the toolkit,
// which asks whether a part is the one it drew, draws again only what differs.

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null;
}

/** A value's part of a name, or an array's at a place. */
type UiParts = Record<string, unknown>;

/** A description with each of its parts that equals the one before in the same place replaced by that one; the whole of
 * the one before where nothing differs. */
export function withUnchangedParts<Description>(before: unknown, now: Description): Description {
  return joined(before, now) as Description;
}

function joined(before: unknown, now: unknown): unknown {
  if (Object.is(before, now) || !isRecord(before) || !isRecord(now)) {
    return now;
  }
  if (Array.isArray(before) !== Array.isArray(now)) {
    return now;
  }
  const names = Object.keys(now);
  const parts: UiParts = {};
  let isSame = names.length === Object.keys(before).length;
  for (const name of names) {
    parts[name] = joined(before[name], now[name]);
    isSame = isSame && Object.is(parts[name], before[name]);
  }
  if (isSame) {
    return before;
  }
  return Array.isArray(now) ? names.map((name) => parts[name]) : parts;
}
