---
paths:
  - "src/ux/**"
  - "src/session/**"
  - "src/drawing/**"
  - "src/model/**"
---

# How the window looks and behaves

The conventions every page, dialog and message follows. What one page does is in its code and tests; the keys themselves are in the session's key table and `.claude/reference/KEYMAP.md`.

## Every page

**MUST**
- Each key MUST have one meaning, moving, choosing and confirming MUST each work one way, and a choice MUST be on screen before it is a remembered key.
- A composing screen MUST arrive filled with choices that sound good untouched.
- The window MUST offer only what can be done where the cursor is, and limit a value to its range.
- Each region MUST act on itself: the sidebar's buttons and keys on the sidebar's selection, a page's on what the page shows.
- A page, list or dialog that does not fit its area MUST scroll, with the cursor in view.
- When a person changes a value, the tabs, labels, values and buttons on the tab shown MUST stay where they are.
- A setting that is shown only for some values of another setting in its list MUST be at the end of that list, and its place MUST stay empty while it is hidden, so that no other setting moves.
- A column MUST be wide enough for its widest value.

**MUST NOT**
- An option MUST NOT make the plain case harder.

## The glass

**MUST**
- Everything on the glass MUST be drawn in the glass's own ink and tints, with the LCD's fine horizontal lines showing through all of it, buttons and boxes included; with square corners, one outline and one small shadow to a box, labels and headings in the label font, and values and lists in the number font; and no gradient, raised button or dimming, except a visual effect such as the play head or one the user suggests. Three things differ: a toggle switch has round ends and a round knob; a window of settings has a band of the plain color of the glass around its outline; and the page of a scene draws each track in a color of its own. A pattern's drawing MUST stand on the dot grid.
- Outside the pattern editors, a setting that says how much, within a range, MUST be drawn as a gauge with its value beside it; one that counts something or names a place, such as a repeat or an octave, stays a number.
- In a column of settings, dropdowns SHOULD come first, then gauges, then toggle switches. Settings that belong together stay together, such as an envelope's stages in the order they happen.
- Every box of settings MUST have a heading, except the box at the top of a page or tab that names the thing or chooses its type, and a box with a single setting, whose label names it.
- A block that is switched off MUST be drawn darker as a whole, with only its switch left bright.
- A dropdown MUST list its choices alphabetically, except:
  - Special choices come first: those in parentheses, such as (none) or (from pattern), then None or Off, then the choice that changes nothing.
  - Choices with an order of their own, such as amounts, note lengths, numbers or positions, go in that order.
  - A list in groups sorts the choices inside each group.
  - A list that a person arranges stays as they arranged it.
- The program sorts every list unless its declaration says which exception it is.
- Every value in a dropdown MUST be lowercase, the names of synths, effects, presets and sounds and abbreviations included. Only a name that the user typed, the letter of a note, a key or a chord, and a unit keep their capitals.
- The list of a combo box MUST be a box drawn on the glass, touching the combo box. A dialog, a window of settings and the Onscreen Keyboard MUST be centered on the window.
- Every bar of a kind MUST be drawn one way; a difference is a named style of the kind.

**MUST NOT**
- A page with one tab MUST NOT show a row of tabs.
- Drawing MUST NOT strobe or flash.

## Keys

**MUST**
- Every key MUST be in the one table of commands, a key that does one job on many pages written once.
- A key that works everywhere MUST be a Ctrl, Command or function key, since plain and Shift letters and digits type.
- ESC MUST close the topmost thing, one layer at a time, and never quit.

**MUST NOT**
- A cursor MUST NOT wrap at an edge, unless on a short fixed cycle.
- Left and Right MUST NOT step a value: they move along a row of cells, buttons or tabs.

## Lists, pickers and fields

**MUST**
- A list a page adds to MUST end in a new-item row, where ENTER does what `Ctrl+N` does.
- A picker MUST open with the cursor on the current choice.
- A picker with 10 or more choices MUST narrow its list as a person types. A picker with fewer MUST have no search.
- A picker MUST list every choice the program can use for that field. A default MUST NOT shorten the list.
- A picker of tracks or scenes MUST list them in Arrange's order. Any other picker MUST list its choices by name, ignoring case, unless the choices have an order of their own, such as note lengths.
- Sorting a picker MUST NOT change the order of the things in the set.
- The keys that step a field's value MUST follow the picker's order.
- Two things of a kind that share a name MUST each show their place among them ("bass (1)", "bass (2)").
- Every name the window makes MUST come from the model's naming (`src/model/src/objects/naming.rs`): at most 30 characters, compared without regard to case, stored as typed.
- A field taking its value from above MUST show the value and its source, and picking that value MUST give the field back to the level above.
- A field whose ENTER opens a picker MUST show a mark after its value.

## Dialogs

- Dialogs SHOULD look and work alike: a title that says what the dialog is for, its choices, and its buttons, with no legend inside it: the legend at the foot of the page lists its keys while it is open. ENTER presses the main button, and ESC closes the dialog without changing anything.
- A window of settings MUST have its name in the title bar and an X, and no other button. Each change applies at once. ESC, the X or a click outside closes it, and that click still does its own work.
- No dialog opens over another, except a question or a box for a name, which shows the dialog under it again when it closes.
- A question that deletes something MUST name it and have the buttons Delete and Cancel.
- A question asked before the program quits MUST be alone on a blank glass. Any other question MUST show over the page or the dialog that it was asked from.
- The window MUST save or export only when asked, ask before saving and before quitting with unsaved changes, and never change a file by opening it.

## Wording

**MUST**
- A text the window shows MUST be worded as the texts in `src/strings/src/text/` already are.

## Messages

- A message MUST say what is wrong in one short statement, using the names the window shows.
- A message MUST show in a small box at the bottom center, over no button, and go away at the next key, click or message.
- A message MUST follow the pattern for its kind:

| Kind | Pattern | Example |
| --- | --- | --- |
| Something is missing | X requires Y | Morph requires another pattern of the same kind |
| Nothing to act on | No X at Y | No note at the cursor |
| Wrong place | Invalid location for X | Invalid location for scale |
| Not allowed now | X cannot be done during Y | Tracks with clips cannot be deleted during playback |
| Over a limit | Maximum X exceeded: count (maximum N) | Maximum pattern length exceeded: 5000 steps (maximum 4096) |
| Already taken | X already in use: name | Name already in use: bass |

- A message that lists things MUST give their count first, as in "8 track(s) have a circular grab reference:", then the names on the lines below, separated by commas, on at most 3 lines of 60 characters, ending in "... (4 more)" where names are left out.
- A message MUST start with a capital letter and use "All" or a plural, not "every" or "each".
- A message MUST NOT address the person, give an order, start with "a", "an" or "the", end a sentence with a preposition, or use a contraction, a possessive apostrophe or an idiom.
- A message MUST NOT repeat its dialog's title or add a remark that does not help explain the problem.
