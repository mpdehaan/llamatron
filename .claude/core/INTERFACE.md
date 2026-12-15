# How Every Front End Behaves

The conventions every page, dialog and message follows in every front end: the window, and the text UI until it is deleted (1654 A). What one page or widget does is held by its code and its tests, not here. What only the text UI does is in `.claude/rules/TRACKER.md`.

## The whole

A person who never reads the manual can still get around: one key, one meaning; one way of moving, choosing and confirming; buttons and on-screen choices before remembered keys. A new thing of an existing kind is that kind: it is defined where its kind is defined, so it looks and behaves as every other thing of its kind. A composing screen arrives filled with choices that sound good untouched and still lets a person choose anything; an option never makes the plain case harder.

## Keys

A key doing the same job on many pages is written once, with its legend word, and every page uses that entry. A key that works everywhere is a Ctrl+ key or a function key, never a letter.

On every page listing named things, `N` renames and does nothing else anywhere, `C` copies, `Bksp` deletes, `A` adds, and ENTER opens or chooses; a letter *may* mean something else only with the user's yes. `P` is the one key for looking inside things. Wherever a value steps, `[` steps it down and `]` up, and on a row of choices they cycle. PgUp and PgDn go between tabs inside a tab box and between section headings elsewhere. Space and ENTER do the same on a true-or-false setting. ESC closes the topmost thing, one layer at a time, and never quits.

Every page with rows has a cursor that Up and Down move and ENTER follows. A cursor stops at every edge, never wrapping without the user's yes; a short fixed cycle *may* wrap.

## Legends

The footer shows only the page's own keys, and only those that act where the cursor is. A legend calls every cursor motion by one word.

## Marks and looks

A chosen or edited value is marked only by the cursor's mark, in the cursor's color. A mark that only reports never looks like a toggle. The names of answers and of the ENTER and ESC keys are capitals everywhere. A page's colored strip names the page, and the header never repeats it. A page keeps its height in every state. Live drawing moves at a calm rate, nothing strobing or flashing.

## Lists and pickers

Every list a page adds to ends in a new-item row, where ENTER does what `A` does. A picker sorts its entries by name, ignoring case, unless the set has an order of its own; stepping a field goes in the same order. A picker never changes the list's order, opens on the current choice, and leaves out a choice that would mean nothing. Lists and pickers search as a person types. A name is at most 30 characters, compared without regard to case and kept as typed; the model's naming (`src/model/src/objects/naming.rs`) makes every name a front end makes.

## Dialogs

A dialog asks one thing, titled as its question; its answers are buttons, Left and Right moving between them; ENTER answers, ESC refuses, and nothing changes until it is answered. Text under the title says only what the title does not. A dialog never opens over a dialog. The program refuses to delete anything in use, listing its uses, and otherwise confirms the deletion. It asks before saving and before quitting with unsaved changes, never saves or exports unasked, and never changes a file by opening it. What needs an answer or must not be missed is a dialog.

## Wording

Text uses the program's own words for things, has no filler words and no sentence that repeats the title; never chatty, never leaning on assumed knowledge, never addressing the reader. A status message is a lower-case fragment with no full stop; a dialog message is a sentence; a raised error is a lower-case fragment with its place in front. A bad value's text says what the value must be and what was got, listing choices only for a fixed set. A message shows a name in parentheses, never in quotes. Mockups and proposed wording follow the same rules.

## Settings pages

A settings page groups its fields in tabs and columns. Up and Down pick a field, `[` and `]` step its value, ENTER types or chooses, `Bksp` clears, and its legend says what the field then shows. Left and Right never step a value: they only move along a row of cells, buttons or tabs. A tab box has its tallest tab's height and its columns the room of their widest possible value, so nothing moves as tabs or values change. A field taking its value from above shows the value and its source; that value is first in its picker, marked, and picking it gives the field back to the level above. A field whose ENTER opens a picker shows a mark after its value. Action rows are buttons below the settings; only what is pressed often *should* keep a letter.
