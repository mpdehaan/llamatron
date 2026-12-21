# Glossary

What the user says and what the tracker shows for it, read when a word is unclear. Explanations to the user use the
second column, the words on screen. Where one word could mean two things, the row says which, and a reply says which
too. The user's words are for talking with the user, never a source of names in code; code names follow `CLAUDE.md`'s
naming rules, and the code shows its own names (3527 A).

In the code, these words keep one sense each: `move_cursor` (an arrow moves a cursor), `pick_up` (the row under the
cursor enters Move mode), `carry` (moves the row), `put_down` (leaves it), `advance` (time moves on), `remove_step` and
`insert_step`, `step_count` (a count) and `steps` (the steps), `remarks` (a settings page's lines under its settings),
`notes` (only music, or the set's Notes), `toggle` (a true or false changes). A refusal is a text or nothing.

The user's words that differ most from what to say: accumulators, draws → Draws (`AD` to `HD`; rows `Note+=`, `Vel+=`,
`Reset`) · the setlist, the file → the set, named by its file in the header · render → export, always (render is only
the code's word for playing a song into clips) · the rows, the editor, the grid → the pattern editor's rows view · a
branch of the wizard → a wizard panel · the support folder → `development/scripts/`.

| The user says | The tracker shows |
| --- | --- |
| accumulators, draws | Draws, `AD` to `HD`, and the rows `Note+=`, `Vel+=` and `Reset` |
| the set, the file, the setlist | the set, named by its file in the crumbs |
| song | a song of the set, one of which is current |
| scene, track | a row and a column of Arrange |
| clip | a clip on Arrange; messages always say clip |
| pattern | a pattern, shared by every song |
| LPG, low-pass gate | the type "Low-pass gate", which the Filter and the Amp both offer: one part that is both a filter and the amp's envelope, opened by what its Trigger field chooses. Always "low-pass gate" or "LPG" in full to the user, never "gate" alone, which reads as how long a note sounds |
| landing | a work lane moving its finished commits onto main through `make -f Makefile.dev land` (1744 A) |
| step | one step of a pattern, as long as the pattern's step size (else the set's). Never "whole step" or "half step" for it: those are intervals in music |
| sample | a recorded sound, or one value of an audio signal; never a profiler's measurement, whose results are given as a share of the time or in seconds |
| gate, gate length | how long a note sounds, a step's Gate; and the Trigger choice "Gate". Never the low-pass gate |
| toggle, toggle light | a toggle, drawn `▣` on and `□` off. Always "toggle" to the user; "light" never means a toggle, nor what opens a low-pass gate, which is its Trigger |
| Structured | the song wizard that knows song structure (genres, sections, players) |
| Markov | the second wizard (WIZ-71), building music from the Markov chains of public-domain works |
| a wizard panel | one part of the song wizard's tree (Genre, Band, a player, Composition, Chords, a section, Apply). Always "wizard panel", never "branch", which reads as a git branch |
| the main screen, the main menu | the grid of cells the tracker opens on |
| the pattern editor | the page that edits one pattern, in either view |
| the roll, the piano roll | the pattern editor's piano roll view |
| the rows, the editor, the grid | the pattern editor's rows view |
| sections, the accordion | the headings `+ Basics` to `+ Mute When` in the rows view |
| the pinned rows | Degree and Octave, which stay at the top of the rows view |
| the Degree gauge | the vertical gauge in the rows view, a bar on each step rising to its degree |
| the offsets gauge | the vertical gauge in the offsets editor, a bar on each step rising or falling from the zero line |
| the length bars | the horizontal bars on Arrange, as long as a scene or a clip plays |
| the box, the frame | the double-lined box around what Arrange's cursor is on |
| the triangle, the mark | `▶` at the left of the selected row |
| the slash, a blocked cell | a dim `/` in a cell that can't take a value |
| a toggle, the dot | `▣` in a cell that's on, blank when off |
| the pencil, the knife, the eraser | Space, `K` and `Bksp` on the piano roll |
| ghosts | the thin dim lines of a chord's other notes on the piano roll |
| entry size | Entry size, how long a note drawn on the piano roll lasts |
| grab | the Grab row of a pattern and the Grab track of a clip |
| munge | Munge, `M` in the pattern editor |
| generators, arps | Generators, one list by name with each one's kind |
| groove, swing | Grooves, with the factory grooves first |
| kind, of a scale | Kind on the Scale page, and scale type in a message |
| export, render | export, always |
| Live, Ableton | Ableton Live set, in the export dialog |
| the legend, the footer | the keys listed at the bottom of a page |
| a key binding, a hotkey | a key with its name in the legend and what it does |
| the everywhere keys | the Ctrl+ and function keys every page answers to |
| the status line | the dim line above the legend |
| the crumbs | the path at the left of every header |
| a picker | a dialog with a list of choices |
| a settings page, a list page | a page of fields, and a page of rows with a `+` row at the bottom |
| protected | the Protected toggle on the Set tab of the Global/File Settings page |
| the demos, the examples | the sets in `examples/` |
| the ideas files | the `*_IDEAS.md` files of `../llamatron_designs/`, one a topic |
| follow action, advance | Follow action on the clip page ("With Scene", "Next" or "Off"), and Default follow action on the Set tab of the Global/File Settings page |
| launch together, advance together | Launch together on the Scene page, and `┆` after a scene's name on Arrange when off |
| an instrument, a device | a track's Instrument side, with its Device and Channel |
| the sender | nothing on screen: the backend's thread that sends every event of real-time playback at its moment |
| the player | nothing on screen: what launches scenes and clips and follows the follow actions |
| the Realizer | nothing on screen: what plays a song into clips, drawing the draws and testing the statements |
| the transport | nothing on screen: the program's side of real-time playback, which every page asks what plays |
| play, stop, the corner | Space on Arrange, the `▶ song` and `■ song` cell over the scene names, the `▶` and `■` beside each clip |
| listen, preview | `L` (Listen) on the clip page and in the pattern editor, and the clip page's Play and Stop buttons |
| the lights | the red `■`, the green `●` after a track's name, the scene bar and each playing clip's bar filling as read heads, the clock `▶ 0:22 / 3:00` |
| silence, the emergency stop, Ctrl+T | Ctrl+T on every page, `SILENCE` in the F1 dialog |
