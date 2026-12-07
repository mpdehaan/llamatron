# How the Tracker Behaves

The conventions that every page, dialog and message MUST follow. `docs/GETTING_STARTED.md` ("Keyboard Control")
tells people the same conventions; a change here MUST change it too. The detail of settings pages, pickers, names
and drawing is in `.claude/rules/UX_DRAWING.md`, which Claude MUST read before a mockup or a page's design.

| Id | Rule | |
| --- | --- | --- |
| U2 | Alike | A new thing MUST look and behave like the existing thing it is most like. |

## Keys

| Id | Rule | |
| --- | --- | --- |
| K1 | Everywhere keys | A key that works everywhere MUST be a Ctrl+ key or a function key, and MUST NOT be a letter (each page's are in `.claude/reference/KEYMAP.md`). A page's footer MUST show only the page's own keys. |
| K2 | F1 | F1 MUST list the everywhere keys in capitals (SAVE, OPEN, HELP), then a blank line, then the page's keys, in two columns, and nothing else. A page MUST NOT have a help text. ENTER, ESC or F1 MUST close the list. F1 and F3 MUST do nothing inside a dialog. |
| K3 | One letter, one action | On every page and dialog where something can be renamed, `N` MUST rename it, and `N` MUST NOT do anything else anywhere; no other key MAY rename. On every page that lists named things, `C` MUST copy, `M` move, `S` sort, `Bksp` delete, `A` add, and ENTER open or choose. A new item MUST be added with `A` and placed with `M`. A letter MAY mean something else only on a kind of page where that meaning alone is on screen, and only with the user's yes. The legend for ENTER on a Name field MUST read `rename`; `edit` MUST be used only for what opens an editor. |
| K4 | No Shift | A binding MUST NOT use Shift, and MUST NOT use Ctrl or Shift with an arrow. A new key MUST be a plain letter or an unshifted mark. Shift+Tab in a grid picker is the one exception. |
| K5 | `[` dec, `]` inc | Wherever a value steps, `[` MUST step it down and `]` up, shown as two legend entries. `-`, `+` and `=` MUST also step, and MUST stay off the legend. On a row of choices these keys MUST cycle the choices. |
| K6 | Tab | Tab MUST move between the parts of a page, and from the last part back to the first. Nothing else MAY take Tab. |
| K7 | PgUp, PgDn | Inside a tab box, PgUp and PgDn MUST go to the previous and the next tab, and SHOULD keep the cursor's column where they can. Elsewhere they MUST move between section headings. |
| K8 | Nobody needs to know a key | Every page with rows MUST have a cursor that Up and Down move and that ENTER follows, and MUST show the cursor's azure `❯` on the selected row. Every key MUST be in the legend or, if it is left off the legend, in F1. Each screen MUST list its keys once. |
| K9 | Edges | A cursor MUST stop at every edge. Claude MUST NOT make a cursor wrap without asking the user. Stepping a short fixed cycle MAY wrap. Any long list MUST stop at both ends. |
| K10 | True or false | Space and ENTER MUST do the same on a true-or-false setting, and MUST share one legend entry, `Space/ENTER`. |
| K11 | ESC | ESC MUST close the topmost thing, one layer at a time: a dialog, an Inset Window, a locked cell, then the page. ESC MUST NOT quit. |
| K12 | Looking inside | `P` MUST be the one key for looking inside things. |

## Legends and marks

| Id | Rule | |
| --- | --- | --- |
| G1 | `move` | The legend MUST call every cursor motion `move`, whichever arrows do it. Where all four arrows move, the legend MUST show one entry, `←↑↓→ move`. In Move mode the legend MUST call the arrows `carry`, because they move a thing and not the cursor. |
| G2 | Order | A legend MUST list ESC, then the arrows, then the keys the page has in all modes, then the rest. A key that acts on a step MUST say so in full: `insert step`, `remove step`, `insert cell`, `remove cell`. A legend MUST list only the keys that do something where the cursor is. Every legend and F1's list MUST fit 80x24. |
| G3 | Reverse video | Reverse video MUST be used only for things that act: key labels and buttons. An edited or chosen value MUST be marked only with the cursor's `❯`. Where lists stand side by side, as on the Chord dialog, each list's chosen value MUST be marked `•` while the cursor is in another list. The mark and the value's text MUST be in the cursor's azure wherever the cursor is. |
| G4 | Capitals | OK, YES, NO, CANCEL, ENTER and ESC MUST be written in capitals everywhere: buttons, legends, help, messages, documents. |
| G5 | Marks | An on toggle MUST be `▣` and an off toggle `□`. A step grid's off cell MUST be blank. A mark that only reports (`● unsaved`) MUST NOT look like a toggle. `■` MUST be the stop mark and `▶` the play mark; neither MAY be the cursor's mark. A cell that cannot take a value MUST show a light `/`. Bars MUST be drawn with block characters. |
| G6 | The page's name | A page's colored strip MUST name the page, in a color that reads against the strip's. The header's first line MUST NOT repeat the page's name. |
| G7 | Legend height | A page whose legend takes a second row in any state MUST keep room for two rows in every state, so that the page never changes height. One row SHOULD be preferred. |

## Lists and Move mode

| Id | Rule | |
| --- | --- | --- |
| LS1 | `+ (New)` | Every list that a page adds to MUST have a `+ (New)` row at the bottom, where ENTER does what `A` does. |
| LS2 | Move mode | `M` MUST pick up a list row; the arrows MUST carry it; ENTER, ESC or `M` MUST drop it. One move MUST be one undo step. A carried name MUST be drawn between `<` and `>` in place of its spaces. Only those keys MAY work during Move mode. |
| LS3 | Order | A list page MUST show items in the file's order. `S` MUST sort the items for good. A picker MUST NOT change the order. |
| LS4 | Search | A list page MUST search with `/`. The status line MUST show the search as `/ba`. Bksp MUST erase; Tab MUST complete; ENTER MUST keep the cursor and show all rows again; ESC MUST put the cursor back. F1 MUST list the search. |

## Dialogs and the status line

| Id | Rule | |
| --- | --- | --- |
| DG1 | One question | A dialog MUST ask one thing. ENTER MUST answer and ESC MUST cancel, and nothing MAY change until the dialog is answered. The dialog's title MUST be its question ("Delete pattern (tune)?"). The text under the title MUST say only what the title does not, or nothing. A dialog that asks for a name MUST be titled "New" and the kind, or "Rename" or "Copy" with the kind and the name in parentheses: "Rename pattern (tune)". |
| DG2 | Buttons | A dialog's answers MUST be boxed buttons, and the selected one MUST be double-lined. Left and Right MUST move between them, ENTER MUST press the selected one, and ESC MUST be NO or CANCEL. A dialog of OK, YES and NO, or of OK and CANCEL, with nothing else to do, MUST NOT have letter keys, and its buttons MUST show their names alone. A dialog of fields MUST reach its buttons with Down. The key line under the buttons MUST list only the keys that no button shows. |
| DG3 | Deleting | The program MUST refuse to delete anything in use, and MUST list up to five of its uses. Otherwise the program MUST confirm the deletion. The program MUST refuse, in a dialog, to delete what a song cannot be without. |
| DG4 | Saving | The program MUST ask before saving, and before quitting with unsaved changes. The program MUST NOT save or export anything unasked. |
| DG5 | Opening | Opening a file MUST NOT change it. A file with values out of range MUST open only after a dialog lists what each value becomes, and YES MUST open it unsaved. The command line MUST refuse to export such a file without `--force`. |
| DG6 | The status line | The status line MUST be one dim line above the legend. It MUST say what the last key did when that is not obvious, where a save or export went, what an undo undid, or why a key did nothing. The next key MUST clear it. A refusal MUST be amber. What needs an answer, or must not be missed, MUST be a dialog and not a status message. |

## Wording

| Id | Rule | |
| --- | --- | --- |
| W1 | Message shapes | A status message MUST be a lower-case fragment with no full stop (`saved to first.yml`), and MUST keep only the capitals of typed names and key names. A dialog message MUST be a sentence. A raised error MUST be a lower-case fragment, with its place in front of it. |
| W2 | Bad values | A message about a bad value MUST read `x must be ..., got value`. A message about a wrong type MUST read `expected a Note, got value`. Only the value after `got` MAY keep its repr. A message MUST list the choices only for a fixed set (`expected one of: AX, BX, CX, DX`). A list in a message MUST be joined with commas. |
| W3 | Names in parentheses | A message MUST show a name in parentheses, as in `no pattern called (tune)`, and MUST NOT use quotes. |
| W4 | Words | A text MUST say `integer`, `true or false`, `directory`, `scale type`, `clip`, `export` and `cannot`. A text MUST NOT say `like`; it MUST say `such as 1/8`. An empty field MUST show `(none)`; a sentence MUST say `no scale`. A count MUST be written as a number. |
| W5 | Tone | A text MUST be formal, exact and as short as it can be while it stays obvious. A text MUST NOT use chatty phrasing, MUST NOT repeat a title in a caption, and MUST NOT lean on assumed knowledge ("usual", "go back to"). A choice MUST read the plainest way a person says it ("only this section", "going forward"). Mockups and proposed wording MUST follow the same rules and the tracker's existing style. |
| W6 | No "you" | A text MUST NOT address the reader. A place or a value MUST be shown as a label and what it is: `config file: ~/.llamatron/settings.yml`. |
| W7 | Makers and products | A text MUST follow `N4` in `.claude/COMPLIANCE.md`. |
| W8 | Modifiers first | A name of a choice or a value MUST put what describes it before the noun, as a hyphenated compound modifier (`one-bar fill`, `octave below`), and MUST NOT describe it in a phrase after the noun (`a fill of one bar`). A count in a compound modifier MUST keep its unit singular (`two-beat fill`). A choice's name MUST NOT start with an article. |
