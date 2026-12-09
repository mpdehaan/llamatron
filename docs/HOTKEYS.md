# Hotkeys

Every page works with the same keys. The legend at the bottom of the screen
lists the keys for the page and for what is under the cursor, and `F1` lists
every key that works on the page.

## Global Keys

These keys work on every page.

| Key | What it does |
| --- | --- |
| `Ctrl+S` | Saves the set. |
| `Ctrl+O` | Opens another set. |
| `Ctrl+X` | Exports the current song ([Exporting](EXPORTING.md)). |
| `Ctrl+T` | Emergency stop. Stops playback and silences every connected MIDI device that the set uses. Use it when a note is stuck. |
| `Ctrl+Z`, `Ctrl+Y` | Undo and redo changes to the set. |
| `F1` | Lists every key that works on the page. |
| `N` | Renames what the page shows or what the cursor is on. `N` does nothing else anywhere. |
| `F3` | Shows the version, build time, location and license. |
| `Ctrl+C` | Quits at once, without asking about unsaved changes. |

On a Mac, hold `Fn` with `F1` and `F3`, unless System Settings makes the
function keys standard keys.

## Keyboard Control

- `ESC` goes back one page, or cancels a dialog. It never quits.
- `Q` on the main screen quits. It asks first when there are unsaved changes.
- `[` lowers a value and `]` raises it. On the piano roll they shorten and
  lengthen the note under the cursor. `-`, `+` and `=` do the same.
- `Space` or `ENTER` turns a setting on or off.
- Upper and lower case letters are the same key. So are `Bksp` and `Delete`.
- Nothing is saved or exported until asked.

### Lists

Move with Up and Down. To add an item, press `A`, or press `ENTER` on the
`+ (New)` row at the bottom.

Press `/` to search, and type part of a name. `Tab` completes the name,
`ENTER` goes to it and `ESC` shows the whole list again.

A list page shows items in the file's order. Press `S` to sort them by name
permanently. Lists to choose from are always sorted.

An item that is in use cannot be deleted. A dialog shows what uses it.

### Settings Pages

Move to a setting with Up and Down. `[` and `]` change its value. `ENTER`
types a value or opens a list of choices. `Bksp` clears it, and the legend
shows what it will go back to, such as `from song`, `(none)` or the default.

Settings are grouped in tabs on most pages:

- `Tab` moves between the row of tabs and the settings.
- Left and Right choose a tab when the cursor is on the row of tabs.
- `PgUp` and `PgDn` change tab from anywhere in the box.
- Left and Right move between columns inside a tab. They never change a value.

Other pages group settings in sections. `+ Density` is closed and `- Density`
is open. Press `Space` or `ENTER` to open or close one. `PgUp` and `PgDn` jump
between headings. A closed heading shows `(set)` when a setting inside it has
a value. Sections are closed by default, and stay as they were left until
llamatron quits.

### Dialogs

| Dialog | Keys |
| --- | --- |
| List | Type to search, `Tab` completes, `ENTER` chooses and `ESC` cancels. |
| Text | Left and Right move the cursor, `Bksp` erases, `ENTER` accepts and `ESC` cancels. |
| Question | Left and Right move between the buttons, `ENTER` presses one and `ESC` answers no. |
