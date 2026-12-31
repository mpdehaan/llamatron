# Phrasing

Phrasing plays a tune in lines, as a singer or horn player does. Each line
starts gently, grows to its most important note and falls away, and then there
is a breath. Pitches do not change, and no notes are left out.

## Applying the Generator

Turn on Phrasing on the clip that plays the tune. See
[Generators](../GENERATORS.md#using-a-generator).

Open `examples/learning/23_phrasing.yml` to hear each setting.

## Settings

![The window Phrasing of a track](../screenshots/phrasing.png)

| Setting | Choices | Default |
| --- | --- | --- |
| Line | "1 bar", "2 bars", "4 bars" | "2 bars" |
| Breath | "(none)", "1/64", "1/32", "1/16", "1/8", "1/4", "1/2" | "1/8" |
| Rise and fall | 0 to 60 | 18 |

**Line** is how long one line of the tune is, counted from the clip's start.

**Breath** is how long the silence after each line lasts. The last note of the
line ends sooner to make room for it, but never loses more than half of its
length. An eighth note is a quick breath, and a quarter note a deep one.

**Rise and fall** makes each line grow toward its main note, which is the
longest note on a strong beat in the line's second half. The notes after it
get softer. The number is how much louder, in steps of velocity, the main note
is than the softest note at the line's end. 18 is a little, 40 is a lot, and 0
plays the notes as loud as they are written.
