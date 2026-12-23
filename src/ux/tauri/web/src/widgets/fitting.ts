// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// The fitting of what an element shows to the element's own size: once when it is drawn, and again only when its size or
// the glass's type has changed since.

/** The event of the document's fonts that a type has loaded. */
const TYPE_LOADED = 'loadingdone';

const isSameSize = (one: DOMRect, other: DOMRect) => one.width === other.width && one.height === other.height;

/** Fits an element to its size now, and again whenever its size changes or a type has loaded, until the answer is
 * called. The browser also reports a watched element's size once at the start, which fits nothing again where that is
 * the size just fitted. */
export function fitAndWatch(element: Element, fit: () => void): () => void {
  let fitted = element.getBoundingClientRect();
  fit();
  const watcher = new ResizeObserver(() => {
    const now = element.getBoundingClientRect();
    if (!isSameSize(now, fitted)) {
      fitted = now;
      fit();
    }
  });
  watcher.observe(element);
  document.fonts.addEventListener(TYPE_LOADED, fit);
  return () => {
    watcher.disconnect();
    document.fonts.removeEventListener(TYPE_LOADED, fit);
  };
}
