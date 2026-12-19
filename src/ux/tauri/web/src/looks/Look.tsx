// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A page's description drawn in its look, wherever it stands: on the page's glass, with the drag under way, or in a
// subwindow.
import { type UiDragDescription, type UiPageDescription, UiPageDescriptionLooks } from '../generated/descriptions';
import { Arrange } from './Arrange';
import { Details } from './Details';
import { List } from './List';

export function Look({ page, drag = null }: { page: UiPageDescription; drag?: UiDragDescription | null }) {
  switch (page.look) {
    case UiPageDescriptionLooks.Arrange:
      return <Arrange arrange={page} drag={drag} />;
    case UiPageDescriptionLooks.List:
      return <List list={page} />;
    case UiPageDescriptionLooks.Details:
      return <Details details={page} drag={drag} />;
  }
}
