---
paths:
  - "src/tracker/**"
  - "docs/HOTKEYS.md"
---

# How the Tracker Behaves, and Drawing

The conventions every page, dialog and message follows. What one page or widget does is held by its code and its tests, not here. The rules for all code are in `CLAUDE.md`. Every statement is a must unless marked *should* or *may*.

## The whole

A person who never reads the manual can still get around: one key, one meaning; one way of moving, choosing and confirming; buttons and on-screen choices before remembered keys. A new thing looks and behaves like the existing thing it is most like. A composing screen arrives filled with choices that sound good untouched and still lets a person choose anything; an option never makes the plain case harder. `docs/HOTKEYS.md` tells people these conventions, and a change here changes it too.

## Keys

Every binding is in the one table, `src/tracker/src/keys/bindings/`, a class for each page, dialog and component; a key doing the same job on many pages is written once, with its legend word, and every page uses that entry. Each page's keys are in `.claude/reference/KEYMAP.md`, rewritten with `make -f Makefile.dev keymap` after a key changes.

A key that works everywhere is a Ctrl+ key or a function key, never a letter. No binding uses Shift, nor Ctrl or Shift with an arrow; a new key is a plain letter or an unshifted mark. On every page listing named things, `N` renames and does nothing else anywhere, `C` copies, `M` moves, `S` sorts, `Bksp` deletes, `A` adds, and ENTER opens or chooses; a letter *may* mean something else only with the user's yes. `P` is the one key for looking inside things. Wherever a value steps, `[` steps it down and `]` up, and on a row of choices they cycle. Tab moves between the parts of a page and nothing else takes it. PgUp and PgDn go between tabs inside a tab box and between section headings elsewhere. Space and ENTER do the same on a true-or-false setting. ESC closes the topmost thing, one layer at a time, and never quits.

Every page with rows has a cursor that Up and Down move and ENTER follows. A cursor stops at every edge, never wrapping without the user's yes; a short fixed cycle *may* wrap.

## Legends and F1

The footer shows only the page's own keys, and only those that act where the cursor is. Every key is in the legend or in F1, each screen listing its keys once; both fit 80x24. F1 lists the everywhere keys, then the page's keys, nothing else; no page has a help text, and F1 does nothing inside a dialog. A legend calls every cursor motion by one word and the arrows of Move mode by another.

## Marks and looks

Reverse video is only for what acts: key labels and buttons. A chosen or edited value is marked only by the cursor's mark, in the cursor's color. A mark that only reports never looks like a toggle. The names of answers and of the ENTER and ESC keys are capitals everywhere. A page's colored strip names the page, and the header never repeats it. A page keeps its height in every state. The tracker draws with bold, dim, reverse video, box characters and the cursor's mark, because terminal backgrounds differ; color only where the user asks. Live drawing moves at a calm rate, nothing strobing or flashing.

## Lists and pickers

A list page shows its items in the file's order; `S` sorts them for good. Every list a page adds to ends in a new-item row, where ENTER does what `A` does. `M` picks up a row, the arrows carry it, and ENTER, ESC or `M` drop it; only those keys work meanwhile, and one move is one undo step. A picker sorts its entries by name, ignoring case, unless the set has an order of its own; stepping a field goes in the same order; a picker never changes the list's order, opens on the current choice, and leaves out a choice that would mean nothing. Lists and pickers search as a person types. A name is at most 30 characters, compared without regard to case and kept as typed; the model's naming (`src/model/src/objects/naming.rs`) makes every name the tracker makes.

## Dialogs and the status line

A dialog asks one thing, titled as its question; its answers are buttons, Left and Right moving between them; ENTER answers, ESC refuses, and nothing changes until it is answered. Text under the title says only what the title does not. A dialog never opens over a dialog. The program refuses to delete anything in use, listing its uses, and otherwise confirms the deletion. It asks before saving and before quitting with unsaved changes, never saves or exports unasked, and never changes a file by opening it. The status line is one dim line above the legend: what the last key did where not obvious, or why a key did nothing; the next key clears it. What needs an answer or must not be missed is a dialog.

## Wording

Text is formal, exact and as short as it can be while obvious; never chatty, never repeating a title, never leaning on assumed knowledge, never addressing the reader, never naming a maker or product beyond the waivers. A status message is a lower-case fragment with no full stop; a dialog message is a sentence; a raised error is a lower-case fragment with its place in front. A bad value's text says what the value must be and what was got, listing choices only for a fixed set. A message shows a name in parentheses, never in quotes. Mockups and proposed wording follow the same rules.

## Settings pages

A settings page groups its fields in tabs and columns. Up and Down pick a field, `[` and `]` step its value, ENTER types or chooses, `Bksp` clears, and its legend says what the field then shows. Left and Right never step a value: they only move along a row of cells, buttons or tabs. A tab box has its tallest tab's height and its columns the room of their widest possible value, so nothing moves as tabs or values change. A field taking its value from above shows the value and its source; that value is first in its picker, marked, and picking it gives the field back to the level above. A field whose ENTER opens a picker shows a mark after its value. Action rows are buttons below the settings; only what is pressed often *should* keep a letter.

## Drawing and widgets

Every page and dialog is built only from standard widgets (`WIDGET_MODEL.md` in the designs folder), taking what it shows from objects' descriptions, never building a field, list or button by hand. Take the first that fits: an existing widget as it is; an existing widget extended so every page gains it; a new widget, proposed first with a drawing, the nearest existing widget and why it cannot grow to it, and built with unit tests before a page uses it. Two near-copies make a widget. A body no standard widget shows is a widget of its own, drawing through the shared canvas, frame and viewport.

A page is a tree of widgets: it says what to show, draws only inside its area, holds no function deciding what a key does to a field, and never pads, centers, measures or cuts text or writes a box character. Drawing stores nothing the keys read. Every box character comes from the junction function, frame or grid builder, and every crossing is checked by rendering it before the user sees it. A widget names what each piece it draws is, and the one theme table gives each role its style. Every page passes the layout tests and fits 80x24; a failing page is fixed, never exempted without the user's yes.
