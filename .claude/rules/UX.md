# How the Tracker Behaves

The conventions every page, dialog and message follows. `docs/GETTING_STARTED.md` ("Keyboard Control") tells people
the same conventions; a change here changes it too. The detail of settings pages, pickers, names and drawing is in
`.claude/rules/UX_DRAWING.md`, read before a mockup or a page's design.

| Id | Rule | |
| --- | --- | --- |
| U1 | Nothing hidden | Nothing acts or is connected where a person cannot see it and undo it: one thing moves or changes another only through a setting shown on its page, with its way out shown there too. A new fixed connection, hidden adjustment or automatic behavior needs the user's yes. |
| U2 | Alike | A new thing looks and behaves like the existing thing it is most like. |

## Keys

| Id | Rule | |
| --- | --- | --- |
| K1 | Everywhere keys | Ctrl+ or function keys, never letters (each page's in `.claude/reference/KEYMAP.md`). A page's footer shows only its own keys. |
| K2 | F1 | Lists the everywhere keys in capitals (SAVE, OPEN, HELP), a blank line, then the page's keys, in two columns, and nothing else: no page has a help text. ENTER, ESC or F1 closes it. F1 and F3 do nothing inside a dialog. |
| K3 | One letter, one action | `N` rename, `C` copy, `M` move, `S` sort, `Bksp` delete, `A` add, ENTER open or choose, on every page listing named things. A new item is added with `A` and placed with `M`. A letter means something else only on a kind of page where that meaning alone is on screen, with the user's yes. ENTER on a Name field reads `rename`; `edit` is for what opens an editor. |
| K4 | No Shift | No Shift, and no Ctrl or Shift with an arrow; new keys are plain letters or unshifted marks. Shift+Tab in a grid picker is the one exception. |
| K5 | `[` dec, `]` inc | Wherever a value steps, as two legend entries. `-`, `+` and `=` also step, off the legend. On a row of choices they cycle them. |
| K6 | Tab | Moves between the parts of a page, and from the last part back to the first; nothing else takes it. |
| K7 | PgUp, PgDn | Inside a tab box, the previous and next tab, keeping the cursor's column where they can; elsewhere, between section headings. |
| K8 | Nobody needs to know a key | Every page with rows has a cursor moved by Up and Down, followed by ENTER, with the cursor's azure `❯` on the selected row. Every key is in the legend or, if left off it, in F1; each screen lists its keys once. |
| K9 | Edges | Cursors stop at every edge and MUST NOT wrap without asking the user. Stepping a short fixed cycle MAY wrap; any long list stops at both ends. |
| K10 | True or false | Space and ENTER alike, one legend entry `Space/ENTER`. |
| K11 | ESC | Closes the topmost thing, one layer at a time, and never quits: a dialog, an Inset Window, a locked cell, then the page. |
| K12 | Looking inside | `P` is the one key for looking inside things. |

## Legends and marks

| Id | Rule | |
| --- | --- | --- |
| G1 | `move` | Every cursor motion is `move` in the legend, whichever arrows do it; where all four move, one `←↑↓→ move`. Move mode's arrows `carry`, since they move a thing, not the cursor. |
| G2 | Order | ESC, the arrows, the keys the page has in all modes, then the rest. A key acting on a step says so in full: `insert step`, `remove step`, `insert cell`, `remove cell`. A legend lists only the keys that do something where the cursor is. Every legend and F1's list fits 80x24. |
| G3 | Reverse video | Only for things that act: key labels, buttons. An edited or chosen value is marked only with the cursor's `❯`; where lists stand side by side, as on the Chord dialog, each list's chosen value is marked `•` where the cursor is in another list, the mark and the value's text in the cursor's azure wherever the cursor is. |
| G4 | Capitals | OK, YES, NO, CANCEL, ENTER and ESC, everywhere: buttons, legends, help, messages, documents. |
| G5 | Marks | An on toggle is `▣`, an off one `□`; a step grid's off cell is blank. A mark that only reports (`● unsaved`) never looks like a toggle. `■` is the stop mark and `▶` the play mark, never the cursor's. A cell that cannot take a value is a light `/`. Bars are block characters. |
| G6 | Crumbs | Say where ESC goes back to; a page reached two ways shows two trails (`PATTERNS › tune`, `ARRANGE › pattern: tune`). A page that jumps elsewhere gives the opened page its crumbs. |

## Lists and Move mode

| Id | Rule | |
| --- | --- | --- |
| LS1 | `+ (New)` | Every list a page adds to has a `+ (New)` row at the bottom, where ENTER does what `A` does. |
| LS2 | Move mode | `M` picks up a list row; arrows carry it; ENTER, ESC or `M` drops it; one move is one undo step. A carried name is drawn between `<` and `>` in place of its spaces. Only those keys work meanwhile. |
| LS3 | Order | A list page shows items in the file's order; `S` sorts for good; a picker never changes the order. |
| LS4 | Search | A list page searches with `/`: the status shows `/ba`; Bksp erases; Tab completes; ENTER keeps the cursor and shows all again; ESC puts it back; F1 lists it. |

## Dialogs and the status line

| Id | Rule | |
| --- | --- | --- |
| DG1 | One question | A dialog asks one thing; ENTER answers, ESC cancels, nothing changes until answered. Its title is its question ("Delete pattern (tune)?"); the text under it says only what the title does not, or nothing. A dialog asking for a name is titled "New" and the kind, or "Rename" or "Copy", the kind and the name in parentheses: "Rename pattern (tune)". |
| DG2 | Buttons | Answers are boxed buttons, the selected one double-lined: Left and Right move, ENTER presses the selected one, ESC is NO or CANCEL. A dialog of OK, YES and NO, or OK and CANCEL, with nothing else to do, has no letter keys, and its buttons show their names alone. A dialog of fields reaches its buttons with Down. The key line under the buttons lists only keys no button shows. |
| DG3 | Deleting | Anything in use is refused with up to five uses listed; otherwise it confirms. What a song cannot be without is refused in a dialog. |
| DG4 | Saving | Saving, and quitting with unsaved changes, ask first; nothing is saved or exported unasked. |
| DG5 | Opening | Opening a file never changes it. A file with values out of range opens only after a dialog lists what each becomes, and YES opens it unsaved; the command line refuses to export such a file without `--force`. |
| DG6 | The status line | One dim line above the legend: what the last key did when not obvious, where a save or export went, what an undo undid, why a key did nothing; the next key clears it. A refusal is amber. What needs an answer, or must not be missed, is a dialog. |

## Wording

| Id | Rule | |
| --- | --- | --- |
| W1 | Message shapes | A status message is a lower-case fragment with no full stop (`saved to first.yml`), keeping only typed names' and key names' capitals. A dialog message is a sentence. A raised error is a lower-case fragment, with its place in front of it. |
| W2 | Bad values | `x must be ..., got value`; a wrong type: `expected a Note, got value`; only the value after `got` keeps its repr. Choices are listed only for fixed sets (`expected one of: AX, BX, CX, DX`). Lists are joined with commas. |
| W3 | Names in parentheses | `no pattern called (tune)`, never quotes. |
| W4 | Words | Say `integer`, `true or false`, `directory`, `scale type`, `clip`, `export`, `cannot`; never `like` (use `such as 1/8`). An empty field shows `(none)`; a sentence says `no scale`. Counts are numbers. |
| W5 | Tone | Formal, exact and as short as it can be while obvious: no chatty phrasing, no caption repeating a title, no word leaning on assumed knowledge ("usual", "go back to"). Choices read the plainest way a person says them ("only this section", "going forward"). Mockups and proposed wording follow the same rules and the tracker's existing style. |
| W6 | No "you" | Text never addresses the reader. A place or a value is a label and what it is: `config file: ~/.llamatron/settings.yml`. |
| W7 | Makers and products | `N4` in `.claude/COMPLIANCE.md`. |
