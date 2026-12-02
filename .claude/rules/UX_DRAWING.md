---
paths:
  - "src/tracker/**"
---

# Pages in Detail, and Drawing

Read before a mockup or a page's design. The conventions these serve are in `.claude/rules/UX.md`.

## Settings pages

| Id | Rule | |
| --- | --- | --- |
| SP1 | Keys | Up and Down pick a field; `[` and `]` step; ENTER types or chooses; `Bksp` clears. Left and Right never step a value: they only move, along a row of cells, the buttons or the row of tabs. A settings page's buttons are reached with Down. In a one-row editor Up and Down also step. A value with its own list of choices opens a picker with a letter. A gate is stepped or typed, never doubled or halved. |
| SP2 | `Bksp`'s legend | Says what it brings back, as the field then shows it: `from song` (or scene, pattern, instrument) for a value from above, `(none)`, or the default value itself (`127`); `clear` only where the field then shows nothing. |
| SP3 | Inside a tab box | Left and Right go to the field beside in the next column, the nearest by line (a shorter column's last), stopping at the sides. Up and Down keep to a column: Up at its head goes to the row of tabs; Down at its foot goes to a footer under the row (a button for the whole tab) or out of the box to what is under it; Up from under the box comes in at the foot of its first column. |
| SP4 | A tab box's width | Its columns in one row, never two, so that what stands under it stays on screen. Wider than the box: it shows as many columns as fit, always the cursor's, scrolling sideways as Left and Right move on, the bottom edge saying in dim text how many are hidden each side (`└─ ◀ 1 more ──── 3 more ▶ ─┘`). A table's row that says what it does says it in the same edge while the cursor is on it. One blank line between the box and the buttons under it. |
| SP5 | A tab box's height | That of its tallest tab, so that changing tab never moves what is under it. Taller than the page has room for: cut to fit, never to fewer than three rows, its bottom edge always drawn, its rows scrolling to keep the cursor's in sight, the bottom edge saying in dim text how many rows are hidden above and below (`└─ ▲ 2 more  1 more ▼ ───┘`). |
| SP6 | Tables | Cells carry no padding: a value, ` ▾` after a picker's, one space apart. Each column has the room of its heading or its widest possible value, every choice included, so that columns never move. |
| SP7 | Spacing | A blank line above the first setting, after a starting Name, and above the first section. On a page with a tab box the Name stands at the top of the first tab, so that every tab has the rows it would take above the box, and rename is offered on that tab; a list every tab acts on, as the clip page's Patterns, stays above the box. Labels take the width of the longest field, shown or not, so that opening a section never moves values. |
| SP8 | Tabs or sections | Settings pages group their fields in tabs and columns. Accordion sections stay only on long scrolling pages of rows: `+ Name` closed, `- Name` open, Space or ENTER toggles, PgUp and PgDn jump, closed until opened and remembered by name for the session, `(set)` on a closed heading holding a value. |
| SP9 | Buttons | Action rows are `Button`s after one blank line below the settings, key reversed then name; in one row where it fits, otherwise one per line in brackets, reached with Up and Down. A button deep in a page needs no key; only what is pressed often keeps a letter. |
| SP10 | A value from above | Shows what it takes and where from: `A Minor (from scene)`, `With Scene (from set)`. A field's values are one list in their order, the value from above marked in it (`middle (from genre)`) and first in its picker; picking it gives the field back; a value identical in effect to the marked one is left out. |
| SP11 | Pickers shown | A field whose ENTER opens a picker (`enter_what` is `legends::What::CHOOSE`) shows a dim `▾` after its value. |
| SP12 | Gauges | On the built-in synths' pages, every number with a fixed lowest and highest value whose values run continuously is a horizontal gauge, stepped with `[` and `]` and typed with ENTER; a count or a CC's number stays a plain number. |

## Pickers and windows

| Id | Rule | |
| --- | --- | --- |
| PK1 | Order | Sorted by name ignoring case, and stepping a field goes in the same order. Non-name entries (`(none)`, `off`) come first, in fixed order. A fixed set with its own order (step sizes, directions, export kinds) keeps it. |
| PK2 | Headings | A list's first heading says what choosing picks, never `NAME`: `SELECT PATTERN`, `SELECT CHAIN`, `SELECT FILE`. |
| PK3 | Opening | On the current choice, leaving out what would mean nothing (the pattern itself in Load over). |
| PK4 | Search | As you type: `search: ba`; Bksp erases; Tab completes as far as all agree; ENTER picks; ESC cancels. |
| PK5 | Name widths | A name is at most 30 characters; lists keep 30 cells for names and the next column starts there. Longer names from older files stay, shown cut with an ellipsis. |
| PK6 | Flyouts | A box a dialog draws over itself for a row drawn as a button (`[ Common ]`), a second level without a dialog over a dialog, which is avoided: as large as its dialog, two cells down and right, the chosen row showing its choice after `▸` (`[ Common ▸ Major ]`). Space or ENTER opens it; Up and Down move; ENTER picks; ESC or Left closes it unchanged. |
| PK7 | Windows | Windows stacked several deep cascade down and to the right; a window leaves a blank line above its bottom edge. An Inset Window is a read-only window over a page, closed by its key or ESC, its keys in the page's legend. |

## Names the tracker makes

All made by the model's naming (`src/model/src/objects/naming.rs`).

| Id | Rule | |
| --- | --- | --- |
| NM1 | Form | Lowercase, underscores for spaces (`c_major`); a note's name in a scale's name keeps its capital (`C_major`, `F#_harmonic_minor`). |
| NM2 | A new thing | Its kind's word, a dash and one more than the highest number in use: `pattern-1`, `scene-1`. |
| NM3 | A copy or clash | Counts: `foo` gives `foo-2` (never `foo-1`); a name ending in a number counts up, keeping its joiner (`bass-2` to `bass-3`, `name1` to `name2`, `bass 2` to `bass 3`); never a number after a number. |
| NM4 | Comparing | Names compare without regard to case and are kept as typed; a file holding both still opens. Taken means anything it could be confused with. Existing names in a file stay as written. |

## Drawing

| Id | Rule | |
| --- | --- | --- |
| DR1 | Widgets draw | A setting line, a row of cells, a table row, a heading, a tab box, a button row, a list row, a picker's list, a dialog's frame, a legend, a step grid, a frame or rule and a search are drawn only by their widget. A page says what to show and the widget how; a page MUST NOT pad, center, measure or cut text for layout, nor write a box character, outside a widget. |
| DR2 | Widths | Are terminal cells, measured by the one cell-width function, never by a count of characters or a format width. Held by `check-page-drawing`. |
| DR3 | Joints | Every box character comes from the junction function, a frame or a grid builder: worked out, never chosen. Where lines cross or meet, the joint has the right arms and breaks neither line (a plain beat edge crossing a dim rule meets it in a plain joint). Every crossing is checked by rendering before the user is shown. |
| DR4 | Bespoke bodies are widgets | A body no standard widget shows (Arrange's grid, the pattern editor's grids, the main screen, the visualizers, the title card) is made a widget of its own, given its area, drawing through the shared canvas, frame and viewport, and reporting where each thing that takes the cursor is drawn. |
| DR5 | New widgets | A new widget, or a new kind of one, is proposed first, with a drawing, the existing widget nearest to it and why that one cannot grow to it; it is built with unit tests of its widths and joints before a page uses it. Two near-copies make a widget: the first is moved into a shared widget rather than copied. |
| DR6 | Inside its area | A page draws only inside the area it is given, never reading the screen's, the header's or the legend's height. Drawing stores nothing the keys read: the layout works out what the keys need and keeps it until the width or what is shown changes. |
| DR7 | Layout checks | Every page passes them at 80x24 and 160x50 (`T21`); a page that fails is fixed, never exempted without the user's yes. Everything fits 80x24. |
| DR8 | Means | Bold, dim, reverse video, box characters and the cursor's `❯`, because terminal backgrounds differ. Color only where the user asks for it: the cursor's mark and a list's chosen value are azure, `rgb(30,120,230)`, a middling brightness that reads alike on white and black terminals, given by the theme table's cursor role. A double-lined box is never bold, since many fonts draw bold double-line characters short of the corners; what it holds MAY be (`drawing::Style::SELECTED_EDGE`). |
| DR9 | Motion | A page's live drawing moves at a calm rate chosen to be easy to watch, never flashing; a drawing of what a module or an envelope is doing waits until a rate is agreed. Nothing strobes or flashes. |
| DR10 | Theme stripe | A page's theme stripe, by its kind, stands in place of the header's rule. |
| DR11 | Every page is widgets | Every page and dialog MUST be built only from the standard widgets (`.claude/notes/ui/WIDGET_MODEL.md`), each widget one type in its own file under one widget trait, which measures itself, draws itself, handles its own keys and reports its value and its cursor, so that a widget looks and behaves the same everywhere; a bigger widget holds smaller ones rather than copying them. Every existing page is moved onto them, and a new page, the song wizard's included, is built on them from its first line. All new work, every page, dialog and part of one, takes the first of these that fits: (1) an existing widget as it is; (2) an existing widget extended or improved, so that every page using it gains the change; (3) a new widget, proposed as `DR5` says, where neither makes sense. Nothing is drawn by hand in a page instead. A control bound to a setting declares nothing: the library shows, steps, asks for, clears and stores it. Only a control that does something other than store its setting says what it does. A page is a tree of widgets and holds no function deciding what a key does to a field. |
| DR12 | Styles by role | A widget names what each piece it draws is (a label, a value, a heading, a box edge, a refusal, a key), and one theme table gives each role its style, so that a look changes in one place for the whole program. |
