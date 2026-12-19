# How the Window Looks and Behaves

The conventions every page, dialog and message of the window follows (1860 A). They stay at the level of conventions:
what one page does is held by its code and its tests, and a convention here changes only when the convention does.

## The whole

A person who never reads the manual can still get around: one key, one meaning; one way of moving, choosing and
confirming; buttons and on-screen choices before remembered keys. Every thing of a kind looks and behaves as every
other thing of its kind, defined once where the kind is defined. A composing screen arrives filled with choices that
sound good untouched and still lets a person choose anything; an option never makes the plain case harder. The window
prevents an error rather than refusing it: it offers only what can be done where the cursor is, and holds a value to
its range; a refusal is the exception. Each region acts on itself: the sidebar's buttons and keys act only on the
sidebar's selection, and the page's buttons and keys act only on what the page shows. Anything a page shows that can
be deleted, copied or renamed is done with an action in that page's own bar or a keyboard shortcut; it is not affected
by actions in the sidebar, and the sidebar's selection is not affected by the page's actions (3439).

## The glass

The glass is a graphic LCD: everything on it is drawn in its own ink and tints, snapped to its dot grid, with hard
edges and no gradients, shadows or rounded corners, except for visual effects like the playhead animation or when
otherwise suggested (3279); text is its monospace font (1542 A); dropdowns, dialogs and
pickers are boxes drawn on the glass, touching what opened them, with no raised buttons, textures, shadows, smooth
panels or dimming; raised calculator keys stand only outside the glass (1479 A). Every bar of a kind is drawn one way;
where two bars of a kind differ, the difference is a named style of the kind. A page keeps its height in every state,
and live drawing moves at a calm rate, nothing strobing or flashing. Whatever does not fit its area scrolls, the cursor
kept in view; nothing is cut off or hidden, however small the window (2932 A).

## Keys

Every key is in the one table of commands, a key doing the same job on many pages written once with its word for the
legend. A key that works everywhere is a Ctrl or Command key or a function key, never a plain or Shift letter or
digit, which type: `Ctrl+P` Patterns, `Ctrl+L` Scales, `Ctrl+M` Mixers, `Ctrl+D` Draws, `Ctrl+G` Generators, `Ctrl+V`
Grooves, `Ctrl+A` Arrange, `Ctrl+K` the next glass color (3104 A). On a list of named things `N` renames, `C` copies, `Bksp` deletes, `A` adds, and
ENTER opens or chooses. Wherever a value steps, `[`
steps it down and `]` up, and on a row of choices they cycle. Tab shows the next tab. Space and ENTER do the same on a
true-or-false setting. ESC closes the topmost thing, one layer at a time, and never quits. A cursor stops at every
edge, never wrapping, unless a short fixed cycle wraps.

## The mouse

A click puts the cursor on what it lands on; a double click opens it; one click on a field of choices opens its
picker. A drag carries an item, the place it would land drawn as it goes.

## Legends and the keys list

A page's legend shows only the keys that act where the cursor is, each motion by one word. The keys list shows every
key once.

## Lists and pickers

Every list a page adds to ends in a new-item row, where ENTER does what `A` does. A picker of things that have an order
of their own (tracks and scenes in Arrange's order) keeps it; any other sorts by name, ignoring case; stepping a field
goes in the same order. A picker never changes the list's order, opens on the current choice, and leaves out a choice
that would mean nothing. Lists and pickers search as a person types. Where two things of a kind share a name, each is
shown with its place among them ("bass (1)", "bass (2)"). A name is at most 30 characters, compared without regard to
case and kept as typed; the model's naming (`src/model/src/objects/naming.rs`) makes every name the window makes.

## Dialogs

An action's dialog is one of the prompt kinds: a YES or NO question, a choice among rows, a text to type, or a field,
each drawn one way. A dialog asks one thing, titled as its question; its answers are buttons, Left and Right moving
between them; ENTER answers, ESC refuses, and nothing changes until it is answered. Text under the title says only what
the title does not. A dialog never opens over a dialog. A refusal with a title is a dialog under that title. Anything
unused is deleted without a question (3456, the user; for a pattern, unused means not used in the current song and not
global). A pattern in use is deleted only after a question naming it, whose second line says how many clips use it
("Used in 3 clips"); YES also takes it out of those clips, as one undo step (3455 A). Anything else in use is refused,
listing its uses. It asks before saving
and before quitting with unsaved changes, never saves or exports unasked, and never changes a file by opening it.

## Wording

Text uses the program's own words for things, has no filler words and no sentence that repeats the title; never
chatty, never leaning on assumed knowledge, never addressing the reader. A dialog message is a sentence; a short
message is a lower-case fragment with no full stop; a raised error is a lower-case fragment with its place in front.
A bad value's text says what the value must be and what was got, listing choices only for a fixed set. A message shows
a name in parentheses, never in quotes. Mockups and proposed wording follow the same rules.

## Settings pages

A settings page groups its fields in tabs and columns. Up and Down pick a field, `[` and `]` step its value, ENTER
types or chooses, `Bksp` clears. Left and Right never step a value: they move along a row of cells, buttons or tabs. A
tab box has its tallest tab's height and its columns the room of their widest possible value, so nothing moves as tabs
or values change. A field taking its value from above shows the value and its source; that value is first in its
picker, marked, and picking it gives the field back to the level above. A field whose ENTER opens a picker shows a mark
after its value. Action rows are buttons below the settings.
