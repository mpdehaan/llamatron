// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later

// The documentation website's sidebar, built from the guide's own tables of chapters, in their order, so that the guide
// stays the one place a chapter is added. The front page comes first. A table under a heading GROUPED does not name
// lists pages of their own; the tables under a heading it names make a group of that name that opens and closes, which
// opens the page of the same name when the group's first chapter is it. A ### heading inside such a group makes a group
// within it, and a #### heading a group within that; a group within one that holds only the page of its own name is
// that page alone. Every group starts closed.

// The guide's headings whose tables make a group of the sidebar, rather than pages of their own.
export const GROUPED = [
  'Intro',
  'Demo Songs',
  'Demos (Synth)',
  'Mashup Demos',
  'Model',
  'Generators',
  'Song Wizard',
  'File Operations',
  'MIDI & Performance',
  'Synthesizers',
  'Advanced',
]

const CHAPTER_LINK = /\[([^\]]+)\]\(([A-Za-z0-9_/]+)\.md\)/g
const HEADING = /^## (.+)$/
const SUBHEADING = /^### (.+)$/
const INNER_HEADING = /^#### (.+)$/
const TABLE_ROW = '|'
const TABLE_RULE = '| ---'
const FRONT_PAGE = { text: 'Home', link: '/' }

// A group of the sidebar, closed, holding nothing yet.
function group(text) {
  return { text, collapsed: true, items: [] }
}

// Put a chapter in the innermost group open: as the group's own page where the group is named for it and holds
// nothing yet, otherwise as an item.
function place(chapter, into) {
  if (chapter.text === into.text && into.items.length === 0 && !('link' in into)) {
    into.link = chapter.link
  } else {
    into.items.push(chapter)
  }
}

// An entry with every group inside it that holds only the page of its own name made that page alone.
function withSinglePages(entry) {
  if (!('items' in entry)) {
    return entry
  }
  const items = entry.items.map(withSinglePages).map((item) =>
    'items' in item && item.items.length === 0 && 'link' in item ? { text: item.text, link: item.link } : item,
  )
  return { ...entry, items }
}

// The sidebar of the guide's text.
export function sidebar(guideText) {
  const entries = [FRONT_PAGE]
  const seen = new Set()
  let top = null
  let middle = null
  let innermost = null
  for (const line of guideText.split('\n')) {
    const heading = HEADING.exec(line)
    if (heading) {
      top = GROUPED.includes(heading[1]) ? group(heading[1]) : null
      middle = null
      innermost = null
      if (top) entries.push(top)
      continue
    }
    const subheading = SUBHEADING.exec(line)
    if (subheading && top) {
      middle = group(subheading[1])
      innermost = middle
      top.items.push(middle)
      continue
    }
    const inner = INNER_HEADING.exec(line)
    if (inner && middle) {
      innermost = group(inner[1])
      middle.items.push(innermost)
      continue
    }
    if (!line.startsWith(TABLE_ROW) || line.startsWith(TABLE_RULE)) {
      continue
    }
    for (const [, text, name] of line.matchAll(CHAPTER_LINK)) {
      if (seen.has(name)) continue
      seen.add(name)
      const chapter = { text, link: `/${name}` }
      if (!top) entries.push(chapter)
      else place(chapter, innermost ?? top)
    }
  }
  return entries.map(withSinglePages)
}
