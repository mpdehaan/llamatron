// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The list look on the glass: one table, its cursor the list's own.
import type { ListDescription } from '../generated/descriptions';
import { GlassTable } from '../widgets/GlassTable';

export function List({ list }: { list: ListDescription }) {
  return <GlassTable list={list} cursor={list.cursor} />;
}
