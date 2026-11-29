---
paths:
  - "src/tracker/**"
---

# Drawing Details

The exact layouts and colors of the tracker, read when drawing or changing these; the rules they serve are in
`.claude/rules/UX.md`.

## The main screen

One block of buttons, the same size on every console, at the top left, never stretched. Arrange is a bar across the top, as wide
as the three columns under it, a regular button with no details. Then three rows of three, in the order a song is made: Songs,
the Wizard, Patterns; Scales, Generators, Draws; Grooves, Instruments, Instruments spanning two cells until the Bus page takes the second. Then a blank line and one bar as wide
as the grid with the file's six actions in two rows on the grid's columns: Open over Save, Import over Export, File/Global over
Quit, each column's keys under the keys of the buttons above and its names starting at one place. Every bar and row ends at one
place on the right. All four arrows move by the geometry drawn; Down from Arrange returns to the button the cursor came from. The
selected button alone has the double-lined box and a bold name; the bar's selected action is in reverse video inside the bar's
double box; every key label is bold and reversed; each list page's button has a count. The status line is empty but for a refusal
or warning; the theme stripe carries no caption; while a song plays the header's second line shows `▶ 0:22 / 3:00`. Open, Export
and Import (Load MIDI) answer to the plain letters `O`, `X` and `L` here alone; Save stays Ctrl+S since `S` is Songs.

## Cursors on grids

The pattern and groove editors reverse the cursor's cell. The offsets editor marks the cursor's column at both ends, `<<4>>` and
`<+7▲>`, in reverse video. The piano roll stands the cursor's cell between two double bars, shading a note under it
(`▓▓▓▓▓`) or reversing an empty cell's blank, the rule beside the cursor's row meeting the bars in double-armed joints; a note an
inversion plays an octave up is hollow (`░░░░░`, `▒▒▒▒▒` under the cursor). Arrange boxes the clip, scene, track or `+` under the
cursor, since reverse video would hide its bars.

## Flyouts and cascades

A flyout (`Dialog.flyout_lines`, `FLYOUT_SHIFT`) is as large as its dialog, two cells down and right, covering what lies under it;
the row whose choice was made shows it after `▸` (`[ Common ▸ Major ]`). Space or ENTER opens it, Up and Down move, ENTER picks,
ESC or Left closes it unchanged. The Chord dialog's categories of scale types were the first.

## The Chord dialog's keyboard

One blank line under its sentences: the scale's keys outlined (`▒▒▒`, cyan), the chord's filled (`███`, green), the rest hatched
and dim, the root's name in brackets, following the cursor. Shown only where every use of the pattern plays it under one scale and
the console has the lines; it takes no key.

## The header

Two lines over the rule or theme stripe. Line one: the crumbs at the left, llamatron centered, the open set and the save mark at the
right. Line two: the current song and the length at the right. Set and song are one left-justified block just left of the save mark
and length, so llamatron stays centered, giving way when needed. Save marks: `● unsaved` (no file), `● unsaved changes`, `○ saved`.
The stripe carries the caption, black on a light theme and white on a dark one: `PATTERNS`, `EDITING PATTERN: tune`. The version is
shown by F3 alone. F3's About shows the cow, version and build date, links, a quote and the license.

## Colors

The tracker draws with bold, dim, reverse video, box characters and `▶`. Color is allowed only here:

1. Real-time lights: the red `■` on a playing clip, the green `●` after a sounding track's name (`Style::PLAYING`, `Style::SOUNDING`);
   the shapes change too.
2. The title card (`src/tracker/src/screens/title_card.rs`), all blue; the scrolling `DEMO:` name light orange.
3. Arrange: the grid's lines light blue, always (`Style::DETAILS_DIVIDER`), and its frame green (`Style::GRID_FRAME`): the scene names' double line, the rule under the track names and the double line between the main and drum tracks; in the details view (`D`) chains and generators green (`Style::DETAILS_GENERATOR`), a
   Tab-locked cell's box green (`Style::DETAILS_LOCKED`), `stock` red (`Style::DETAILS_STOCK`).
4. Scene View: each track's notes a color of its own, two in a shared cell, its legend in the tracks' colors, its Inset Window
   purple for patterns as written and the splash's blue as played.
5. Each page's theme stripe, by kind; the main screen's white.
6. The status line: a refusal in amber (`Page.refuse`, `Style::REFUSAL`); a delete question's title red (`Style::DELETE_TITLE`).
7. The piano roll's read head light yellow (`Style::READ_HEAD`), never over a note's bar.
8. The Chord dialog's keyboard.
9. The piano roll's keyswitch light `◆`, magenta (`Style::KEYSWITCH_LIGHT`), in the top pitch row on screen, over a bar if one is
   there.
10. In a recording nobody performs (`Launch.boxes_playing_scene`), a blue double box around the playing scene's name
    (`Style::PLAYING_SCENE`) and none around the cursor; with `--announce` (`Launch.announce`), `SCENE: verse`
    (`MSG_SCENE_ANNOUNCED`) in reverse video for `NAME_SECONDS` (`src/tracker/src/screens/arrange/arrange_page/mod.rs`).
11. The Patterns page's `[ New Pattern ]` and `[ New Pattern Group ]` in the Patterns theme color; a group heading bold.
12. The Draws page's theme and a draw's slot lit while playing, bright violet (`themes.DRAWS`, `Style::DRAW_LIGHT`).

Also colored: the piano roll's chord ghosts green (`Style::CHORD_NOTE`); the song wizard's tree selection bold in the wizard's
theme color (`WizardPage.name_style`); the visualizer (`src/tracker/src/visualizers/`), which never strobes or flashes brightly,
rises and falls gently and is held down by a limiter.

## Inset Window

The Inset Window (`src/tracker/src/screens/arrange/scene_view.rs` today): `INSET` (4) cells in from every edge, a solid band of the view's color drawn as
spaces on that background, outlined in white one cell further out, the closing key's name reversed in the band's bottom corner,
the title reversed inside, the view one cell in. The opening key or ESC closes it; the page's legend lists its keys. Scene View is
the first; list previews will come with `P`.
