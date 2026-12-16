# Phrasing

Phrasing plays a tune in lines, as a singer or horn player does. Each line
starts gently, grows to its most important note and falls away, and then there
is a breath. Pitches do not change, and no notes are left out.

## Applying the Generator

Turn on the Phrasing tab of the clip that plays the tune, or add Phrasing to its
Generators field.

Open `examples/learning/23_phrasing.yml` to hear each setting.

## Settings

![The Phrasing tab of a track](../screenshots/phrasing.png)

| Setting | Choices | Default |
| --- | --- | --- |
| Line | "1 bar", "2 bars", "4 bars" | "2 bars" |
| Breath | "none", "quick", "deep" | "quick" |
| Rise and fall | "none", "a little", "a lot" | "a little" |
| Notes | "choppy", "as written", "flowing" | "as written" |

**Line** is how long one line of the tune is, counted from the clip's start.

**Breath** shortens the last note of each line to leave a silence. "quick"
takes an eighth note and "deep" takes a quarter note, but never more than half
of the note.

**Rise and fall** makes each line grow toward its main note, which is the
longest note on a strong beat in the line's second half. The notes after it
get softer.

**Notes** sets how notes are joined. "choppy" leaves a space after each note.
"flowing" holds each note until the next one starts. A tune whose notes
already touch sounds the same with "flowing" as with "as written".
