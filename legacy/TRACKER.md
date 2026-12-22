---
paths:
  - "src/tracker/**"
  - "docs/HOTKEYS.md"
---

# How the Tracker Behaves, and Drawing

What only the text UI does. The conventions of every front end are in `.claude/rules/INTERFACE.md`, which holds here too. What one page or widget does is held by its code and its tests, not here. `docs/HOTKEYS.md` tells people these conventions, and a change here changes it too.

## Keys

Every binding is in the one table, `src/tracker/src/keys/bindings/`, a class for each page, dialog and component. No binding uses Shift, nor Ctrl or Shift with an arrow; a new key is a plain letter or an unshifted mark. On every page listing named things, `M` moves and `S` sorts. Tab moves between the parts of a page and nothing else takes it.

## Legends and F1

Every key is in the legend or in F1, each screen listing its keys once. F1 lists the everywhere keys, then the page's keys, nothing else; no page has a help text, and F1 does nothing inside a dialog. A legend calls the arrows of Move mode by a word of their own.

## Marks and looks

Reverse video is only for what acts: key labels and buttons. The tracker draws with bold, dim, reverse video, box characters and the cursor's mark, because terminal backgrounds differ; color only where the user asks.

## Lists

A list page shows its items in the file's order; `S` sorts them for good. `M` picks up a row, the arrows carry it, and ENTER, ESC or `M` drop it; only those keys work meanwhile, and one move is one undo step.

## The status line

The status line is one dim line above the legend: what the last key did where not obvious, or why a key did nothing; the next key clears it.

## Drawing and widgets

Every page and dialog is built only from standard widgets (`WIDGET_MODEL.md` in the designs folder), never building a field, list or button by hand. Take the first that fits: an existing widget as it is; an existing widget extended so every page gains it; a new widget, proposed first with a drawing, the nearest existing widget and why it cannot grow to it, and built with unit tests before a page uses it. Two near-copies make a widget. A body no standard widget shows is a widget of its own, drawing through the shared canvas, frame and viewport.

A page is a tree of widgets: it says what to show, draws only inside its area, holds no function deciding what a key does to a field, and never pads, centers, measures or cuts text or writes a box character. Drawing stores nothing the keys read. Every box character comes from the junction function, frame or grid builder, and every crossing is checked by rendering it before the user sees it. A widget names what each piece it draws is, and the one theme table gives each role its style. Every page passes the layout tests and fits 80x24; a failing page is fixed, never exempted without the user's yes.
