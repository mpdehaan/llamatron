# Glossary

What the user says, what the tracker shows for it, and what the code calls it, read when a word is unclear.
Explanations to the user use the middle column, the words on screen. Where one word could mean two things, the row
says which, and a reply says which too. The user's words are for talking with the user, never a source of names in
code; code names follow `CLAUDE.md`'s naming rules.

In the code, these words keep one sense each: `move_cursor` (an arrow moves a cursor), `pick_up` (the row under the
cursor enters Move mode), `carry` (moves the row), `put_down` (leaves it), `advance` (time moves on), `remove_step` and
`insert_step`, `step_count` (a count) and `steps` (the steps), `remarks` (a settings page's lines under its settings),
`notes` (only music, or the set's Notes), `toggle` (a true or false changes). A refusal is a text or nothing.

The user's words that differ most from what to say: accumulators, draws → Draws (`AD` to `HD`; rows `Note+=`, `Vel+=`,
`Reset`) · the setlist, the file → the set, named by its file in the header · render → export, always (render is only
the code's word for playing a song into clips) · the rows, the editor, the grid → the pattern editor's rows view · a
branch of the wizard → a wizard panel · the support folder → `development/scripts/`.

| The user says | The tracker shows | The code calls it |
| --- | --- | --- |
| accumulators, draws | Draws, `AD` to `HD`, and the rows `Note+=`, `Vel+=` and `Reset` | `DrawName`, `draws`, `RegisterRow` |
| the set, the file, the setlist | the set, named by its file in the crumbs | `Setlist`, held by `Document` in the tracker |
| song | a song of the set, one of which is current | `Song`, `document.song()` |
| scene, track | a row and a column of Arrange | `Scene`, `Track`. Rendered, a `ClipRow` and a `ClipColumn` |
| clip | a clip on Arrange | `ClipSlot` is what a track plays in a scene, as the file stores it. `Clip` is the finished notes in the grid. Messages always say clip |
| pattern | a pattern, shared by every song | `Pattern` |
| LPG, low-pass gate | the type "Low-pass gate", which the Filter and the Amp both offer: one part that is both a filter and the amp's envelope, opened by what its Trigger field chooses. Always "low-pass gate" or "LPG" in full when speaking to the user, never "gate" alone, which reads as how long a note sounds | `low_pass_gate`, `CompiledGate`, `IN_FILTER` and `IN_AMP` |
| landing | a work lane moving its finished commits onto main through `make -f Makefile.dev land`, which takes the landing lock, rebases onto main, runs every test, moves main forward only if no other lane landed meanwhile and builds the release; it runs only on a branch other than main (1744 A) | `development/scripts/land.sh` |
| step | one step of a pattern, as long as the pattern's step size (else the set's); "one step", "two steps". Never "whole step" or "half step" for it: those are intervals in music (two semitones, one semitone) | a step of `Pattern`, `STEP_SIZE` |
| sample | a recorded sound, or one value of an audio signal. Never a profiler's measurement: a profile's results are given as a share of the time or in seconds ("40% of the test's time went to allocating memory") | the sampler's `SampledNote`, an audio buffer's values |
| gate, gate length | how long a note sounds, a step's Gate; and the Trigger choice "Gate", holding the low-pass gate open while the key is held. Never the low-pass gate | `gate` of a step |
| toggle, toggle light | a toggle, drawn `▣` on and `□` off, such as To Amp and To Filter at the foot of Env 1's and Env 2's columns. Always "toggle" when speaking to the user; "light" never means a toggle, nor what opens a low-pass gate, which is its Trigger | `Field::toggle`, `Write::Connection` |
| Structured | the song wizard that knows song structure (genres, sections, players), the original design | the song wizard; nothing in the Rust yet |
| Markov | the second wizard (WIZ-71), which builds music from the Markov chains of public-domain works | nothing in the Rust yet; its chains come from `development/chains` |
| a wizard panel | one part of the song wizard's tree, such as Genre, Band, a player, Composition, Chords, a section or Apply, with the fields shown at its right. Always "wizard panel" when speaking to the user, never "branch", which reads as a git branch | nothing in the Rust yet |
| the main screen, the main menu | the grid of cells the tracker opens on | `MainPage` |
| the pattern editor | the page that edits one pattern, in either view | `PatternEditor` |
| the roll, the piano roll | the pattern editor's piano roll view | `PianoRoll`, `RollRow`, `RollCell`, the model's `Roll` (`objects::pattern::roll`) |
| the rows, the editor, the grid | the pattern editor's rows view, which Tab's legend calls `to editor` | `PatternRows`, `PatternShown::Steps`, `pages::pattern_rows` (its keys `rows_view`) |
| sections, the accordion | the headings `+ Basics` to `+ Mute When` in the rows view | `SectionRow`, `SECTIONS` |
| the pinned rows | Degree and Octave, which stay at the top of the rows view | `PINNED_ROWS` |
| the Degree gauge | the vertical Degree gauge in the rows view, a bar on each step rising to the step's degree | `DegreeRow` |
| the offsets gauge | the vertical offsets gauge in the offsets editor, a bar on each step rising or falling from the zero line | `OffsetsEditor` |
| the length bars | the horizontal length bars on Arrange, as long as a scene or a clip plays | `LengthBar` |
| the box, the frame | the double-lined box around what Arrange's cursor is on | the `cursor` class Arrange's `marked` gives (`src/ux/tauri/web/src/looks/Arrange.tsx`) |
| the triangle, the mark | `▶` at the left of the selected row | `SELECTED_MARK`, `cursor_mark` |
| the slash, a blocked cell | a dim `/` in a cell that can't take a value | `MSG_BLOCKED_CELL`, `PatternRow::blocked` |
| a toggle, the dot | `▣` in a cell that's on, the cell left blank when off | `ToggleRow`, `MSG_TOGGLE_ON` |
| the pencil, the knife, the eraser | Space, `K` and `Bksp` on the piano roll | `PLACE`, `KNIFE` and `ERASE` of `keybindings::PianoRoll` |
| ghosts | the thin dim lines of a chord's other notes on the piano roll | `ghost_pitches` |
| entry size | Entry size, how long a note drawn on the piano roll lasts | `entry_size` |
| grab | the Grab row of a pattern and the Grab track of a clip | `grab`, `grab_track`, `GrabRow` |
| munge | Munge, `M` in the pattern editor | `Munge`, `munge_groups`, and `Pattern`'s methods that rearrange, copy, clear and smooth its steps |
| generators, arps | Generators, one list by name with each one's kind | `Arp` |
| groove, swing | Grooves, with the factory grooves first | `Groove`, `FACTORY_GROOVES` |
| kind, of a scale | Kind on the Scale page, and scale type in a message | `ScaleType` |
| export, render | export, always. Render is the code's word for playing a song into clips | `SongRealizer` renders, and each module of `src/exporters/src/` writes its file, such as `live::live_set` |
| Live, Ableton | Ableton Live set, in the export dialog | `live::live_set` |
| the legend, the footer | the keys listed at the bottom of a page | the keys a page offers, each class's `IN_LEGEND` in `legacy/tracker/src/keys/bindings/` |
| a key binding, a hotkey | a key with its name in the legend and what the key does | a `Binding` in the page's class of `legacy/tracker/src/keys/bindings/` |
| the everywhere keys | the Ctrl+ and function keys every page answers to (`legacy/TRACKER.md`) | `everywhere_keys`, `EVERYWHERE_KEYS` in `legacy/tracker/src/main/tracker.rs` |
| the status line | the dim line above the legend | `StatusLine`, `Page::say` |
| the crumbs | the path at the left of every header | `Crumb`, `crumbs` |
| a picker | a dialog with a list of choices | `PickerDialog`, `GridPickerDialog` |
| a settings page, a list page | a page of fields, and a page of rows with a `+` row at the bottom | `FieldPage` with `Field` and `Button`, and `ListPage` |
| protected | the Protected toggle on the File/Global page | `protected`, `file_is_protected` |
| the demos, the examples | the sets in `examples/` | every set in `examples/` |
| the ideas files | the `*_IDEAS.md` files of `../llamatron_designs/`, one a topic | |
| the support folder | nothing on screen: `development/scripts/`, the folder of development tools and scripts | `development/scripts/` |
| follow action, advance | Follow action on the clip page, "With Scene", "Next" or "Off", and Default follow action on the File/Global page | `FollowActionWords`, `ClipSlotWords::FOLLOW_ACTION`, `follow_action_field` |
| launch together, advance together | Launch together on the Scene page, and `┆` after a scene's name on Arrange when off | `SceneWords::LAUNCH_TOGETHER`, `Scene::launches_together` |
| an instrument, a device | a track's Instrument side, with its Device and Channel; a song plays in real time once a track's instrument can sound | `Instrument`, `TrackWords::INSTRUMENT`, `Song::plays_in_real_time` |
| the sender | nothing on screen: the backend's thread that sends every event of real-time playback at its moment | `daemon::sending`, `sender` |
| the player | nothing on screen: what launches scenes and clips and follows the follow actions | `Player`, on a `PlayableSong` |
| the Realizer | nothing on screen: the part of llamatron that plays a song into clips, draws the draws and tests the statements as it evaluates the patterns and the other objects | `SongRealizer`, with a `ClipSlotPlayer` and a `PatternPlayer` for each clip |
| the transport | nothing on screen: the tracker's side of real-time playback, which every page asks what plays | `Transport`, `app::transport` |
| play, stop, the corner | Space on Arrange, the `▶ song` and `■ song` cell over the scene names, the `▶` and `■` beside each clip | `ArrangePage::play_song`, `play_scene`, `Transport::play_clips`, `stop_all`, `stop_clip`, `on_corner` |
| listen, preview | `L` (Listen) on the clip page and in the pattern editor, and the clip page's Play and Stop buttons | `listen`, `listen_to_pattern` in `legacy/tracker/src/pages/listening/mod.rs` |
| the lights | the red `■`, the green `●` after a track's name, the scene bar and each playing clip's bar filling as read heads, the clock `▶ 0:22 / 3:00` | `Style::PLAYING`, `Style::SOUNDING`, `LengthBar`, `MSG_PLAYING_CLOCK` |
| silence, the emergency stop, Ctrl+T | Ctrl+T on every page, `SILENCE` in the F1 dialog | `Page::SILENCE`, `Transport::silence_everything`, `AudioEngine::silence` |
