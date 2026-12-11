// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// Every icon the page draws, from the free solid set, each named for the place that draws it; only the icons named
// here are built into the page. An icon is drawn in the color of the text around it.
import { faTriangleExclamation, type IconDefinition } from '@fortawesome/free-solid-svg-icons';

export const ICONS = {
  refusal: faTriangleExclamation,
} as const;

export function Icon({ icon }: { icon: IconDefinition }) {
  const [width, height, , , paths] = icon.icon;
  return (
    <svg class="icon" viewBox={`0 0 ${width} ${height}`} aria-hidden="true">
      {(Array.isArray(paths) ? paths : [paths]).map((path) => (
        <path d={path} />
      ))}
    </svg>
  );
}
