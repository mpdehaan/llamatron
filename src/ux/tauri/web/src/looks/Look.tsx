// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// A page's description drawn in its look, wherever it stands: on the page's glass, with the drag under way, or in a
// subwindow.
import {
  type ClipPicture,
  type UiDragDescription,
  type UiPageDescription,
  UiPageDescriptionLooks,
} from '../generated/descriptions';
import { Arrange } from './Arrange';
import { Details } from './Details';
import { List } from './List';

/** No clip's picture, for a look that shows none. */
const NO_PICTURES: Record<string, ClipPicture> = {};

/** A page, the pictures of the patterns its clips show, by the patterns' names, and the drag under way. */
type UiLook = { page: UiPageDescription; pictures?: Record<string, ClipPicture>; drag?: UiDragDescription | null };

export function Look({ page, pictures = NO_PICTURES, drag = null }: UiLook) {
  switch (page.look) {
    case UiPageDescriptionLooks.Arrange:
      return <Arrange arrange={page} pictures={pictures} drag={drag} />;
    case UiPageDescriptionLooks.List:
      return <List list={page} />;
    case UiPageDescriptionLooks.Details:
      return <Details details={page} drag={drag} />;
  }
}
