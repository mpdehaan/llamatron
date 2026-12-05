---
paths:
  - "src/tracker/**"
---

# Pages in Detail, and Drawing

Claude MUST read this file before a mockup or a page's design. The conventions these rules serve are in
`.claude/rules/UX.md`.

## Settings pages

| Id | Rule | |
| --- | --- | --- |
| SP1 | Keys | On a settings page, Up and Down MUST pick a field, `[` and `]` MUST step its value, ENTER MUST type or choose, and `Bksp` MUST clear. Left and Right MUST NOT step a value: they MUST only move, along a row of cells, the buttons or the row of tabs. A settings page's buttons MUST be reached with Down. In a one-row editor, Up and Down MUST also step. A value with its own list of choices MUST open a picker with a letter. A gate MUST be stepped or typed, and MUST NOT be doubled or halved. |
| SP2 | `Bksp`'s legend | The legend for `Bksp` MUST say what the key brings back, as the field then shows it: `from song` (or scene, pattern, instrument) for a value from above, `(none)`, or the default value itself (`127`). The legend MUST say `clear` only where the field then shows nothing. |
| SP3 | Inside a tab box | Left and Right MUST go to the field beside the cursor in the next column, the nearest by line (a shorter column's last), and MUST stop at the sides. Up and Down MUST keep to a column. Up at the head of a column MUST go to the row of tabs. Down at the foot of a column MUST go to a footer under the row (a button for the whole tab), or out of the box to what is under it. Up from under the box MUST come in at the foot of the box's first column. |
| SP4 | A tab box's width | A tab box MUST show its columns in one row, and MUST NOT wrap them into two, so that what stands under the box stays on screen. A tab box wider than its room MUST show as many columns as fit, always including the cursor's, and MUST scroll sideways as Left and Right move on. Its bottom edge MUST say in dim text how many columns are hidden on each side (`└─ ◀ 1 more ──── 3 more ▶ ─┘`). A table's row that says what it does MUST say it in the same edge while the cursor is on it. One blank line MUST stand between the box and the buttons under it. |
| SP5 | A tab box's height | A tab box MUST have the height of its tallest tab, so that changing tab never moves what is under it. A tab box taller than the page has room for MUST be cut to fit, and MUST NOT be cut to fewer than three rows. Its bottom edge MUST always be drawn. Its rows MUST scroll to keep the cursor's row in sight, and the bottom edge MUST say in dim text how many rows are hidden above and below (`└─ ▲ 2 more  1 more ▼ ───┘`). |
| SP6 | Tables | A table's cells MUST carry no padding: a value, ` ▾` after a picker's value, one space apart. Each column MUST have the room of its heading or of its widest possible value, every choice included, so that columns never move. |
| SP7 | Spacing | A blank line MUST stand above the first setting, after a starting Name, and above the first section. On a page with a tab box, the Name MUST stand at the top of the first tab, so that every tab has the rows it would take above the box, and rename MUST be offered on that tab. A list that every tab acts on, as the clip page's Patterns, MUST stay above the box. Labels MUST take the width of the longest field, shown or not, so that opening a section never moves values. |
| SP8 | Tabs or sections | A settings page MUST group its fields in tabs and columns. Accordion sections MAY stay only on long scrolling pages of rows. An accordion section MUST show `+ Name` when closed and `- Name` when open; Space or ENTER MUST toggle it; PgUp and PgDn MUST jump between sections. A section MUST be closed until opened, and MUST be remembered by name for the session. A closed heading that holds a value MUST show `(set)`. |
| SP9 | Buttons | Action rows MUST be `Button`s after one blank line below the settings, each drawn as its key reversed and then its name. The buttons MUST stand in one row where they fit, and otherwise one per line in brackets, reached with Up and Down. A button deep in a page MAY have no key; only what is pressed often SHOULD keep a letter. |
| SP10 | A value from above | A field that takes its value from above MUST show the value and where it comes from: `A Minor (from scene)`, `With Scene (from set)`. A field's values MUST be one list in their order, with the value from above marked in it (`middle (from genre)`) and first in its picker. Picking the marked value MUST give the field back to the level above. A value identical in effect to the marked one MUST be left out. A percentage of the song's tempo, which says the song's tempo in its own text, MUST NOT add the mark. |
| SP11 | Pickers shown | A field whose ENTER opens a picker (`enter_what` is `legends::What::CHOOSE`) MUST show a dim `▾` after its value. |
| SP13 | Tab groups | A row of tabs MUST set unlike groups apart with a gap of one cell, as the dividers of a file drawer do: the tabs' top and names break there, and the box's top edge runs on under the gap. Left, Right, PgUp and PgDn MUST step across a gap as if it were not there. |
| SP12 | Gauges | On the built-in synths' pages, every number that has a fixed lowest and highest value and whose values run continuously MUST be a horizontal gauge, stepped with `[` and `]` and typed with ENTER. A count or a CC's number MUST stay a plain number. A share MUST be shown from 0 to 100 percent, never from 0 to 10, and its gauge MUST step by 5%, a value between steps moving to the next step in the direction pressed; the stored value MUST keep its whole-percent precision, and the sound MUST read it smoothly. |

## Pickers and windows

| Id | Rule | |
| --- | --- | --- |
| PK1 | Order | A picker MUST sort its entries by name, ignoring case, and stepping a field MUST go in the same order. Entries that are not names (`(none)`, `off`) MUST come first, in a fixed order. A fixed set with its own order (step sizes, directions, export kinds) MUST keep that order. Every Mode field, a generator's or a synth part's, MUST list its choices by shown name: a generator's page MUST sort its Mode itself, and a test MUST hold every part's Mode in that order. |
| PK2 | Headings | A list's first heading MUST say what choosing picks, and MUST NOT be `NAME`: `SELECT PATTERN`, `SELECT CHAIN`, `SELECT FILE`. |
| PK3 | Opening | A picker MUST open on the current choice. A picker MUST leave out a choice that would mean nothing (the pattern itself in Load over). |
| PK4 | Search | A picker MUST search as a person types, showing `search: ba`. Bksp MUST erase; Tab MUST complete as far as all matches agree; ENTER MUST pick; ESC MUST cancel. |
| PK5 | Name widths | A name MUST be at most 30 characters. A list MUST keep 30 cells for names, and the next column MUST start there. A longer name from an older file MUST stay, shown cut with an ellipsis. |
| PK6 | Flyouts | A flyout is a box that a dialog draws over itself for a row drawn as a button (`[ Common ]`). A flyout MUST be used for a second level, and a dialog MUST NOT open over a dialog. A flyout MUST be as large as its dialog and MUST stand two cells down and right. The chosen row MUST show its choice after `▸` (`[ Common ▸ Major ]`). Space or ENTER MUST open the flyout; Up and Down MUST move; ENTER MUST pick; ESC or Left MUST close it unchanged. |
| PK7 | Windows | Windows stacked several deep MUST cascade down and to the right. A window MUST leave a blank line above its bottom edge. An Inset Window is a read-only window over a page; its key or ESC MUST close it, and its keys MUST be in the page's legend. |

## Names the tracker makes

The model's naming (`src/model/src/objects/naming.rs`) MUST make all of these names.

| Id | Rule | |
| --- | --- | --- |
| NM1 | Form | A made name MUST be lowercase, with underscores for spaces (`c_major`). A note's name inside a scale's name MUST keep its capital (`C_major`, `F#_harmonic_minor`). |
| NM2 | A new thing | A new thing's name MUST be its kind's word, a dash and one more than the highest number in use: `pattern-1`, `scene-1`. |
| NM3 | A copy or clash | A copy's name MUST count up: `foo` gives `foo-2`, and MUST NOT give `foo-1`. A name ending in a number MUST count up and keep its joiner (`bass-2` to `bass-3`, `name1` to `name2`, `bass 2` to `bass 3`). A made name MUST NOT put a number after a number. |
| NM4 | Comparing | Names MUST be compared without regard to case, and MUST be kept as typed. A file that holds both spellings MUST still open. A name MUST count as taken when it could be confused with an existing name. Existing names in a file MUST stay as written. |

## Drawing

| Id | Rule | |
| --- | --- | --- |
| DR1 | Widgets draw | Only its widget MAY draw a setting line, a row of cells, a table row, a heading, a tab box, a button row, a list row, a picker's list, a dialog's frame, a legend, a step grid, a frame or rule, or a search. A page MUST say what to show, and the widget MUST decide how. A page MUST NOT pad, center, measure or cut text for layout, and MUST NOT write a box character, outside a widget. |
| DR2 | Widths | A width MUST be measured in terminal cells, by the one cell-width function. Code MUST NOT measure a width by a count of characters or by a format width. Held by `check-page-drawing`. |
| DR3 | Joints | Every box character MUST come from the junction function, a frame or a grid builder: it is worked out, and MUST NOT be chosen by hand. Where lines cross or meet, the joint MUST have the right arms and MUST break neither line (a plain beat edge crossing a dim rule meets it in a plain joint). Claude MUST check every crossing by rendering it before the user is shown. |
| DR4 | Bespoke bodies are widgets | A body that no standard widget shows (Arrange's grid, the pattern editor's grids, the main screen, the visualizers, the title card) MUST be made a widget of its own. Such a widget MUST be given its area, MUST draw through the shared canvas, frame and viewport, and MUST report where each thing that takes the cursor is drawn. |
| DR5 | New widgets | Claude MUST propose a new widget, or a new kind of one, before building it, with a drawing, the existing widget nearest to it, and why that widget cannot grow to it. Claude MUST build the widget with unit tests of its widths and joints before a page uses it. Two near-copies make a widget: Claude MUST move the first into a shared widget, and MUST NOT copy it. |
| DR6 | Inside its area | A page MUST draw only inside the area it is given, and MUST NOT read the height of the screen, the header or the legend. Drawing MUST NOT store anything that the keys read. The layout MUST work out what the keys need, and MUST keep it until the width or what is shown changes. |
| DR7 | Layout checks | Every page MUST pass the layout checks at 80x24 and at 160x50 (`T21`). Claude MUST fix a page that fails, and MUST NOT exempt it without the user's yes. Everything MUST fit 80x24. |
| DR8 | Means | The tracker MUST draw with bold, dim, reverse video, box characters and the cursor's `❯`, because terminal backgrounds differ. Color MUST be used only where the user asks for it. The cursor's mark and a list's chosen value MUST be azure, `rgb(30,120,230)`, a middling brightness that reads alike on white and black terminals, given by the theme table's cursor role. A double-lined box MUST NOT be bold, because many fonts draw bold double-line characters short of the corners; what the box holds MAY be bold (`drawing::Style::SELECTED_EDGE`). |
| DR9 | Motion | A page's live drawing MUST move at a calm rate that is easy to watch. Nothing MAY strobe or flash. A drawing of what a module or an envelope is doing MUST wait until the user agrees a rate. |
| DR10 | Theme stripe | A page's theme stripe, chosen by the page's kind, MUST stand in place of the header's rule. |
| DR11 | Every page is widgets | Every page and dialog MUST be built only from the standard widgets (`~/Devel/llamatron_designs/WIDGET_MODEL.md`). Each widget MUST be one type in its own file under the one widget trait; it MUST measure itself, draw itself, handle its own keys and report its value and its cursor, so that a widget looks and behaves the same everywhere. A bigger widget MUST hold smaller widgets, and MUST NOT copy them. Claude MUST move every existing page onto the widgets, and MUST build a new page, the song wizard's included, on them from its first line. For all new work (every page, dialog and part of one), Claude MUST take the first of these that fits: (1) an existing widget as it is; (2) an existing widget extended or improved, so that every page using it gains the change; (3) a new widget, proposed as `DR5` says, where neither makes sense. A page MUST NOT draw anything by hand instead. A control bound to a setting MUST declare nothing: the library shows, steps, asks for, clears and stores the setting. Only a control that does something other than store its setting MAY say what it does. A page MUST be a tree of widgets, and MUST NOT hold a function that decides what a key does to a field. |
| DR12 | Styles by role | A widget MUST name what each piece it draws is (a label, a value, a heading, a box edge, a refusal, a key). The one theme table MUST give each role its style, so that a look changes in one place for the whole program. |
